//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `order_rank_items_inner`, called.
pub(super) unsafe extern "C" fn i34e5eebad725afc3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v41: bool;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v70: u64;
	let mut v72: u64;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v126: R<2>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v128: R<2>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v139: R<2>;
	let mut v144: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v155: u32;
	let mut v157: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: bool;
	let mut v166: u32;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v174: u32;
	let mut v170: u32;
	let mut v176: u32;
	v6 = k;
	v41 = false;
	v46 = 0u32;
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7680);
	v55 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7680), 176);
	v59 = (l64(v58)[first(&v6) & 7] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v62 = cne_r(a27, splat(0u32 as u32));
	v63 = and_r(v6, v62);
	v64 = bic_r(v6, v63);
	v65 = any(&v64);
	if v65 {
		'b7: {
			if ((v47 == 0u32)) {
				v70 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v54 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
				v72 = i8de33ad058794304(cx, fp.wrapping_add(27136), v64[0], v64[1], v70);
				if ((v72 != 0u64)) {
					(((v72.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v65 {
				if ((0u32 < v49)) {
					(v85, v86, v87) = (0u32, splat(v46 as u32), splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v126 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v122 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v124 = bsl_r(v64, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v126 = v124;
										break 'b19;
									}
								}
								v128 = bsl_r(v64, ceq_r(v126, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								v115 = v128;
								break 'b18;
							} else {
								v115 = splat(if v101 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v116 = v115;
							v117 = and_r(v64, v116);
							v118 = any(&v117);
							if v118 {
								v133 = v94.wrapping_add((((160u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
								v134 = (((v133 as u64)) as *const u32).read_unaligned();
								(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v139 = bic_r(v64, v116);
							if v118 {
								v144 = a1.wrapping_add((((v85.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
								v147 = a2.wrapping_add(((v85.wrapping_mul(v53) as u64)));
								v148 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v54 as u64) as *const u8, (v148 as u64) as *mut u8, 176);
								v150 = (fp as u64).wrapping_add(32512);
								v151 = (fp as u64).wrapping_add(52224);
								ifebb35423bcc784c(cx, fp.wrapping_add(37888), v117[0], v117[1], v148, v144, v147, v150.wrapping_sub(v151));
								v155 = (((v150.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
								v157 = ((((v150.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
								v158 = bsl_r(v117, splat(v155 as u32), v86);
								v159 = bsl_r(v117, splat(if v157 { u32::MAX } else { 0 }), v87);
								v161 = (((v144.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v162 = ifb64803d849ff25c(cx, fp.wrapping_add(37888), v117[0], v117[1], v148, v161);
								v163 = v157;
								if v163 {
									(v166, v167, v168) = (0u32, v158, v159);
									break 'b27;
								} else {
									v174 = v155;
									(v166, v167, v168) = (v174, v158, v159);
									break 'b27;
								}
							} else {
								(v166, v167, v168) = (v46, v86, v87);
								break 'b27;
							}
						}
						v170 = (words2(bsl_r(v139, splat(0u32 as u32), splat(v166 as u32)))[first(&v64) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v64[0], v64[1], v94, v170);
						if v65 {
							v176 = v85.wrapping_add(1u32);
							if v65 {
								if ((v176 < v49)) {
									(v85, v86, v87) = (v176, v167, v168);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v64[0], v64[1]);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_end_stated`, called.
pub(super) unsafe extern "C" fn i34f1a57bb1626b41(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v1 = k;
		v10 = i17325c1e72b3dfec(cx, fp.wrapping_add(1536), v1[0], v1[1], a0, a1, a2, a3);
		v11 = i756ab22554008e31(cx, fp.wrapping_add(3584), v1[0], v1[1], a0, a1, a2, a3);
		v12 = (v11 as u32);
		if ((v12 == 4294967295u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = i73fbbfa509459c92(cx, fp.wrapping_add(3584), v1[0], v1[1], a0, a1, a2, ((v11.wrapping_shr(32u64 as u32) as u32)), v12, 2u32, 3u32, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v10.wrapping_add(v20);
}

/// `ch_binds_var`, called.
pub(super) unsafe extern "C" fn i35042b0416157b7f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v17: bool;
	let mut v19: u32;
	let mut v20: R<4>;
	let mut v22: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v60: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	'b5: {
		v2 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v19 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v20 = i267563597462cdb0(cx, fp.wrapping_add(9728), v2[0], v2[1], a0, v19, a4[0], a4[1], 4u32);
		v22 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
		v25 = eq64(v20, splat64(((v22 as i64)) as u64));
		v26 = and_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i267563597462cdb0(cx, fp.wrapping_add(17408), v26[0], v26[1], a0, v19, a4[0], a4[1], 2u32);
				v30 = i267563597462cdb0(cx, fp.wrapping_add(17408), v26[0], v26[1], a0, v19, a4[0], a4[1], 3u32);
				v32 = i7817e522b359a521(cx, fp.wrapping_add(9728), v26[0], v26[1], a0, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], v29[0], v29[1], v29[2], v29[3], v30[0], v30[1], v30[2], v30[3], (((-1i64 as i32) as i64)));
				v33 = cne_r(v32, splat(4294967295u32 as u32));
				v34 = v33;
				v35 = and_r(v26, v34);
				v36 = any(&v35);
				if v36 {
					v44 = cat_w(v32, R([vdupq_n_u32(0); 2]));
					v45 = fla((fp as u64).wrapping_add(8448), 8);
					v46 = { let c0: R<4> = splat64(a0 as u64); if618431f8f56b4a1(cx, fp.wrapping_add(9728), v35[0], v35[1], c0[0], c0[1], c0[2], c0[3], a2[0], a2[1], a2[2], a2[3], v44[0], v44[1], v44[2], v44[3], v45[0], v45[1], v45[2], v45[3]) };
					v48 = bsl_r(v35, ceq_r(v46, splat(1u32 as u32)), v33);
					v51 = v48;
					break 'b6;
				} else {
					v51 = v33;
					break 'b6;
				}
			}
			v52 = v51;
			v53 = and_r(v26, v52);
			v54 = fla((fp as u64).wrapping_add(8448), 8);
			v55 = ld64n((fp as u64).wrapping_add(8448) as u64);
			v57 = and_r(v51, eq64(v55, a5));
			(v39, v40) = (v26, v57);
			break 'b5;
		} else {
			(v39, v40) = (v11, splat(if v17 { u32::MAX } else { 0 }));
			break 'b5;
		}
	}
	'b11: {
		v41 = bic_r(v2, v39);
		v42 = any(&v41);
		if v42 {
			'b12: {
				v60 = (((a1.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
				v62 = eq64(v20, splat64(((v60 as i64)) as u64));
				v63 = v62;
				v64 = and_r(v41, v63);
				v65 = any(&v64);
				if v65 {
					v70 = i3cf827938b1bc2d3(cx, fp.wrapping_add(9728), v64[0], v64[1], a0, a1, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a5[0], a5[1], a5[2], a5[3]);
					v71 = bsl_r(v64, v70, v62);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v62;
					break 'b12;
				}
			}
			v75 = bsl_r(v41, v74, v40);
			v68 = v75;
			break 'b11;
		} else {
			v68 = v40;
			break 'b11;
		}
	}
	return v68;
}

/// `wv_key_lowest`, called.
pub(super) unsafe extern "C" fn i35151a965473283d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32, a6_0: uint32x4_t, a6_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v37: R<2>;
	let mut v46: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v66: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: u64;
	let mut v143: u64;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v165: bool;
	let mut v107: bool;
	let mut v137: u32;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v167: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v168: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v190: R<2>;
	let mut v191: u32;
	let mut v192: R<2>;
	let mut v186: R<2>;
	let mut v193: bool;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v195: R<2>;
	let mut v289: R<2>;
	let mut v213: u32;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v232: R<4>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v249: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v272: bool;
	let mut v286: u32;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v283: R<2>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a6, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a2, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(splat(v40 as u32), v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = i72956fcfd1d38e18(cx, fp.wrapping_add(38912), v62[0], v62[1], v28, a3[0], a3[1], v40);
								v69 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v40)));
								v70 = add_r(a2, splat(v69 as u32));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = i7f04a39d10ff478d(cx, fp.wrapping_add(38912), v90[0], v90[1], a0, v28, a3[0], a3[1], a4[0], a4[1], a5, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 2]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v137 = v40.wrapping_add(1u32);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v137, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v140 = fla((fp as u64).wrapping_add(12288), 384);
					v141 = fla((fp as u64).wrapping_add(24576), 384);
					v142 = (fp as u64).wrapping_add(24576);
					v143 = (fp as u64).wrapping_add(57344);
					iff83f045f382973f(cx, fp.wrapping_add(38912), v32[0], v32[1], a0, a6[0], a6[1], v142.wrapping_sub(v143));
					cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(24576), &v32, 384);
					v147 = fla((fp as u64).wrapping_add(12592), 384);
					stj_u32(v32, v48, |j| (((fp as u64).wrapping_add(12592)).wrapping_add(j as u64 * 384)) as *mut u8);
					v149 = fla((fp as u64).wrapping_add(12568), 384);
					v150 = cat_w(v49, R([vdupq_n_u32(0); 2]));
					stj_u64(v32, orr_r(v150, shl64(cat_w(v50, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12568)).wrapping_add(j as u64 * 384)) as *mut u8);
					v155 = fla((fp as u64).wrapping_add(12552), 384);
					stj_u64(v32, v51, |j| (((fp as u64).wrapping_add(12552)).wrapping_add(j as u64 * 384)) as *mut u8);
					v157 = fla((fp as u64).wrapping_add(12560), 384);
					stj_u64(v32, v52, |j| (((fp as u64).wrapping_add(12560)).wrapping_add(j as u64 * 384)) as *mut u8);
					v159 = i287fc33d2de4e71c(cx, fp.wrapping_add(38912), v32[0], v32[1], v140[0], v140[1], v140[2], v140[3]);
					(v162, v163, v164) = (v32, v159, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v165 = any(&v162);
							if v165 {
								v171 = cne_r(v163, splat(4294967295u32 as u32));
								v172 = and_r(v162, v171);
								v173 = any(&v172);
								if v173 {
									'b32: {
										v177 = cge_r(v163, v164);
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v178);
										v180 = bic_r(v179, v31);
										v181 = any(&v180);
										if v181 {
											(v190, v191, v192) = (v180, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v193 = any(&v190);
													if v193 {
														v200 = add_r(a2, splat(8u32 as u32));
														v203 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v190, v200), 1);
														v206 = and_r(clt_r(splat(v191 as u32), v203), v192);
														v207 = and_r(v190, v206);
														v208 = any(&v207);
														if v208 {
															'b42: {
																v213 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v191)));
																v214 = add_r(a2, splat(v213 as u32));
																v217 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v207, v214), 1);
																v219 = ceq_r(v217, splat(3u32 as u32));
																v220 = and_r(v207, v219);
																v221 = bic_r(v207, v219);
																v222 = any(&v220);
																if v222 {
																	v225 = i61dc86e3e28ed613(cx, fp.wrapping_add(38912), v220[0], v220[1], a0, v28, a3[0], a3[1], a6[0], a6[1], v163[0], v163[1], v191);
																	v226 = add_r(v214, splat(4u32 as u32));
																	v229 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v220, v226), 1);
																	v232 = { let c0: R<2> = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v229.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)); i9176daa2b2179cbc(cx, fp.wrapping_add(38912), v220[0], v220[1], a0, v28, a3[0], a3[1], a6[0], a6[1], v163[0], v163[1], c0[0], c0[1]) };
																	v234 = bsl_r(v220, eq64(v225, v232), v192);
																	v237 = v234;
																	break 'b42;
																} else {
																	v237 = v192;
																	break 'b42;
																}
															}
															'b47: {
																v238 = any(&v221);
																if v238 {
																	'b48: {
																		v240 = ceq_r(v217, splat(4u32 as u32));
																		v243 = orr_r(v240, ceq_r(v217, splat(5u32 as u32)));
																		v244 = and_r(v221, v243);
																		v245 = bic_r(v221, v243);
																		v246 = any(&v244);
																		if v246 {
																			v253 = i61dc86e3e28ed613(cx, fp.wrapping_add(38912), v244[0], v244[1], a0, v28, a3[0], a3[1], a6[0], a6[1], v163[0], v163[1], v191);
																			v254 = add_r(v214, splat(8u32 as u32));
																			v257 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v254), 1);
																			v258 = cat_w(v257, R([vdupq_n_u32(0); 2]));
																			v259 = add_r(v214, splat(12u32 as u32));
																			v262 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v259), 1);
																			v268 = bsl_r(v244, eq64(v253, orr_r(v258, shl64(cat_w(v262, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v237);
																			v271 = v268;
																			break 'b48;
																		} else {
																			v271 = v237;
																			break 'b48;
																		}
																	}
																	v272 = any(&v245);
																	if v272 {
																		v275 = ceq_r(v217, splat(1u32 as u32));
																		v276 = and_r(v245, v275);
																		v277 = any(&v276);
																		if v277 {
																			v280 = i61dc86e3e28ed613(cx, fp.wrapping_add(38912), v276[0], v276[1], a0, v28, a3[0], a3[1], a6[0], a6[1], v163[0], v163[1], v191);
																			v281 = i7f04a39d10ff478d(cx, fp.wrapping_add(38912), v276[0], v276[1], a0, v28, a3[0], a3[1], a4[0], a4[1], a5, v191);
																			v283 = bsl_r(v276, eq64(v280, v281), v271);
																			v249 = v283;
																			break 'b47;
																		} else {
																			v249 = v271;
																			break 'b47;
																		}
																	} else {
																		v249 = v271;
																		break 'b47;
																	}
																} else {
																	v249 = v237;
																	break 'b47;
																}
															}
															v250 = bic_r(v207, v31);
															v251 = any(&v250);
															if v251 {
																v286 = v191.wrapping_add(1u32);
																(v190, v191, v192) = (v250, v286, v249);
																continue 'l31;
															} else {
																v195 = v249;
																break 'b39;
															}
														} else {
															v195 = v192;
															break 'b39;
														}
													} else {
														v195 = v192;
														break 'b39;
													}
												}
												v196 = v195;
												v197 = and_r(v180, v196);
												v198 = bsl_r(v197, v163, v164);
												v186 = v198;
												break 'b32;
											}
										} else {
											v186 = v164;
											break 'b32;
										}
									}
									v187 = bic_r(v172, v31);
									v188 = any(&v187);
									if v188 {
										v289 = i287fc33d2de4e71c(cx, fp.wrapping_add(38912), v187[0], v187[1], v140[0], v140[1], v140[2], v140[3]);
										(v162, v163, v164) = (v187, v289, v186);
										continue 'l17;
									} else {
										v167 = v186;
										break 'b27;
									}
								} else {
									v167 = v164;
									break 'b27;
								}
							} else {
								v167 = v164;
								break 'b27;
							}
						}
						v168 = bsl_r(v32, v167, splat(4294967295u32 as u32));
						v37 = v168;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `clif_f16_first_child`, called.
pub(super) unsafe extern "C" fn i3546d2720b19190f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v27: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v9 = cne_r(a3, splat(4294967295u32 as u32));
		v10 = v9;
		v11 = and_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v14 = i0873da9754c3a787(cx, fp.wrapping_add(1536), v11[0], v11[1], a0, a1, a2, a3[0], a3[1]);
			v16 = bsl_r(v11, cgt_r(v14, splat(1u32 as u32)), v9);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v9;
			break 'b3;
		}
	}
	v20 = v19;
	v21 = and_r(v0, v20);
	v22 = add_r(a3, splat(1u32 as u32));
	v27 = (((base_on(&v21, (a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
	v30 = and_r(v19, clt_r(v22, splat(v27 as u32)));
	v31 = bic_r(v0, v30);
	return bsl_r(v31, splat(4294967295u32 as u32), v22);
}

/// `ch_arity`, called.
pub(super) unsafe extern "C" fn i354aeb96f941d8c8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: i64) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v26: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla((fp as u64).wrapping_add(8192), 384);
			v18 = fla((fp as u64).wrapping_add(20480), 384);
			v19 = (fp as u64).wrapping_add(20480);
			v20 = (fp as u64).wrapping_add(65536);
			i2b9ec4c6a092bf0a(cx, fp.wrapping_add(33792), v0[0], v0[1], a0, v13, 0u32, a1[0], a1[1], a1[2], a1[3], 1u32, a2[0], a2[1], a2[2], a2[3], v19.wrapping_sub(v20));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v0, 384);
			v24 = i287fc33d2de4e71c(cx, fp.wrapping_add(33792), v0[0], v0[1], v17[0], v17[1], v17[2], v17[3]);
			(v28, v29, v30) = (v0, v24, splat(0u32 as u32));
			'l4: loop {
				v31 = any(&v28);
				if v31 {
					v34 = cne_r(v29, splat(4294967295u32 as u32));
					v35 = and_r(v28, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v39 = { let c0: R<2> = splat(v13 as u32); let c1: R<2> = splat(2u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(33792), v35[0], v35[1], a0, c0[0], c0[1], v29[0], v29[1], c1[0], c1[1]) };
							v40 = eq64(v39, a3);
							v41 = v40;
							v42 = and_r(v35, v41);
							v43 = any(&v42);
							if v43 {
								v46 = { let c0: R<2> = splat(v13 as u32); let c1: R<2> = splat(3u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(33792), v42[0], v42[1], a0, c0[0], c0[1], v29[0], v29[1], c1[0], c1[1]) };
								v48 = bsl_r(v42, eq64(v46, splat64(a4 as u64)), v40);
								v51 = v48;
								break 'b11;
							} else {
								v51 = v40;
								break 'b11;
							}
						}
						v52 = v51;
						v53 = and_r(v35, v52);
						v55 = bsl_r(v53, add_r(v30, splat(1u32 as u32)), v30);
						if v36 {
							v57 = i287fc33d2de4e71c(cx, fp.wrapping_add(33792), v35[0], v35[1], v17[0], v17[1], v17[2], v17[3]);
							(v28, v29, v30) = (v35, v57, v55);
							continue 'l4;
						} else {
							v26 = v55;
							break 'b3;
						}
					} else {
						v26 = v30;
						break 'b3;
					}
				} else {
					v26 = v30;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `k0_args`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i357705b12cb56d91(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v16: u32;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	v0 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v17 = add64(a0, splat64(8u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = add64(a0, splat64(40u64 as u64));
	v20 = lda_u64(v17, v0);
	v21 = ia95017a6ebd50c41(cx, fp.wrapping_add(4096), v0[0], v0[1], v18[0], v18[1], v18[2], v18[3], v19[0], v19[1], v19[2], v19[3], v20[0], v20[1], v20[2], v20[3], a5[0], a5[1]);
	(v23, v24, v25, v26, v27) = (v0, v21, v9, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = iea14d0a879f6f929(cx, fp.wrapping_add(3072), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], v24[0], v24[1]);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = lda_u64(add64(a0, splat64(184u64 as u64)), v46);
							v52 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v53 = sx64(a3);
							v54 = sx64(a4);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							{ let c0: R<4> = cat_w(v24, R([vdupq_n_u32(0); 2])); i71173c1646986a9b(cx, fp.wrapping_add(3072), v46[0], v46[1], a1[0], a1[1], a1[2], a1[3], 2u32, v51[0], v51[1], v51[2], v51[3], v52[0], v52[1], v52[2], v52[3], v53[0], v53[1], v53[2], v53[3], v54[0], v54[1], v54[2], v54[3], v57[0], v57[1], v57[2], v57[3], c0[0], c0[1], c0[2], c0[3]) };
							v60 = i2fc98c8c3669aadf(cx, fp.wrapping_add(3072), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v24[0], v24[1], a6[0], a6[1], a6[2], a6[3]);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = i445cd71769ad5813(cx, fp.wrapping_add(3072), v71[0], v71[1], a0[0], a0[1], a0[2], a0[3], a5[0], a5[1], v24[0], v24[1]);
						(v23, v24, v25, v26, v27) = (v71, v74, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `ch_insert_patterns`, called.
pub(super) unsafe extern "C" fn i35873d17618abf43(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: bool, a3: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v54: R<2>;
	let mut v40: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v47: u32;
	let mut v51: u32;
	let mut v58: R<2>;
	let mut v62: bool;
	let mut v59: bool;
	let mut v64: bool;
	let mut v421: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v79: bool;
	let mut v82: bool;
	let mut v84: u32;
	let mut v89: u32;
	let mut v93: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v105: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v119: u32;
	let mut v117: R<2>;
	let mut v413: u32;
	let mut v130: u32;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v135: u32;
	let mut v139: u32;
	let mut v142: u64;
	let mut v143: u32;
	let mut v147: u32;
	let mut v151: u32;
	let mut v159: u32;
	let mut v180: R<2>;
	let mut v163: R<4>;
	let mut v167: u32;
	let mut v169: R<4>;
	let mut v170: u32;
	let mut v176: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v276: R<4>;
	let mut v429: u64;
	let mut v277: R<4>;
	let mut v430: u64;
	let mut v278: R<4>;
	let mut v431: u64;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v289: u32;
	let mut v290: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v292: bool;
	let mut v295: bool;
	let mut v194: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v405: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: u32;
	let mut v212: u32;
	let mut v213: u32;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v222: R<2>;
	let mut v297: bool;
	let mut v300: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: u32;
	let mut v247: u32;
	let mut v248: bool;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v223: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v302: bool;
	let mut v305: bool;
	let mut v271: R<2>;
	let mut v308: bool;
	let mut v311: bool;
	let mut v313: bool;
	let mut v316: R<2>;
	let mut v322: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v325: R<2>;
	let mut v328: u32;
	let mut v329: bool;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v350: u32;
	let mut v339: u32;
	let mut v340: u32;
	let mut v347: u32;
	let mut v399: R<2>;
	let mut v403: u32;
	let mut v359: u32;
	let mut v369: u32;
	let mut v393: bool;
	let mut v371: u32;
	let mut v396: R<2>;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v30 = (((a0.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < a1)) {
			(v37, v38) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v40 = 2560u32.wrapping_add(24u32.wrapping_mul(v37));
					v42 = a0.wrapping_add(((v40 as u64)));
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v47 = (((a0.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v51 = (((a0.wrapping_add(((v40.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 != 0u32)) {
						v58 = v38;
						break 'b7;
					} else {
						v62 = any(&v4);
						if v62 {
							'b16: {
								v64 = (v47 > 0u32);
								if v64 {
									v67 = (((v42 as u64)) as *const u32).read_unaligned();
									v72 = (((a0.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v67)) as u64))) as u64)) as *const u32).read_unaligned();
									v73 = i4c8e0b4bb442d705(cx, fp.wrapping_add(10752), v4[0], v4[1], a0, v72);
									v77 = (((a0.wrapping_add(((v73.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v79 = (((v77 & 16777216u32)) != 0u32);
									v82 = v79;
									break 'b16;
								} else {
									v82 = v64;
									break 'b16;
								}
							}
							'b21: {
								if v64 {
									v84 = (((v42 as u64)) as *const u32).read_unaligned();
									v89 = (((a0.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v84)) as u64))) as u64)) as *const u32).read_unaligned();
									v93 = (((a0.wrapping_add(((v89.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v96 = v93;
									break 'b21;
								} else {
									v96 = 0u32;
									break 'b21;
								}
							}
							if v62 {
								if ((0u32 < v47)) {
									(v98, v99) = (0u32, v38);
									'l26: loop {
										'b32: {
											'b31: {
												v105 = (((a0.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v43.wrapping_add(v98))) as u64))) as u64)) as *const u32).read_unaligned();
												v109 = (((a0.wrapping_add(((v105.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
												v110 = v105.wrapping_add(48u32);
												if v82 {
													v119 = if436c06092e23b54(cx, fp.wrapping_add(9216), v4[0], v4[1], a0, v105);
													if ((v119 == 3u32)) {
														v117 = v99;
														break 'b32;
													} else {
														break 'b31;
													}
												} else {
													break 'b31;
												}
											}
											if v62 {
												ia06b21390dad35e1(cx, fp.wrapping_add(9216), v4[0], v4[1], a0, a1, v34, v96, v105, a2, a3);
												ie5ddcd91281e4523(cx, fp.wrapping_add(9216), v4[0], v4[1], a0, v105);
												if v62 {
													if ((0u32 < v109)) {
														(v130, v131, v132) = (v110, v99, 0u32);
														'l45: loop {
															'b50: {
																v135 = (((a0.wrapping_add(((v130 as u64))) as u64)) as *const u32).read_unaligned();
																v139 = (((a0.wrapping_add(((v130.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v142 = a0.wrapping_add(((v130.wrapping_add(8u32) as u64)));
																v143 = (((v142 as u64)) as *const u32).read_unaligned();
																v147 = (((a0.wrapping_add(((v130.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v151 = (((a0.wrapping_add(((v130.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v135 == 2u32)) {
																	v159 = (v147 & 33423360u32);
																	if ((v159 != 0u32)) {
																		v163 = fla((fp as u64).wrapping_add(6656), 4);
																		v167 = (((a0.wrapping_add(((v130.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																		{ let v = splat(v167 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6656)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6656)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																		v169 = fla((fp as u64).wrapping_add(6912), 4);
																		v170 = (((v142 as u64)) as *const u32).read_unaligned();
																		{ let v = splat(v130.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v170)))) as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																		v176 = fla((fp as u64).wrapping_add(7168), 4);
																		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																		(v182, v183, v184) = (v4, v131, v10);
																		'l51: loop {
																			v185 = any(&v182);
																			if v185 {
																				v187 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v189 = clt_r(v187, splat(8u32 as u32));
																				v190 = and_r(v182, v189);
																				v191 = any(&v190);
																				if v191 {
																					'b72: {
																						v194 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																						v199 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(v147 as u32).0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(add_r(splat(17u32 as u32), v194).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
																						v200 = and_r(v190, v199);
																						v201 = any(&v200);
																						if v201 {
																							'b76: {
																								v204 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v205 = add_r(v204, splat(28u32 as u32));
																								v208 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v200, v205), 1);
																								v209 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v210 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6656)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v211 = (((fp as u64).wrapping_add(6912).wrapping_add(first(&v200) as u64 * 4)) as *const u32).read_unaligned();
																								v212 = (((fp as u64).wrapping_add(6656).wrapping_add(first(&v200) as u64 * 4)) as *const u32).read_unaligned();
																								v213 = i0c6f143c30c4dfdc(cx, fp.wrapping_add(9216), v200[0], v200[1], a0, v211, v212, 1u32);
																								v215 = and_r(v208, splat(((!v213)) as u32));
																								v216 = cne_r(v215, splat(0u32 as u32));
																								v217 = v216;
																								v218 = and_r(v200, v217);
																								v219 = any(&v218);
																								if v219 {
																									v234 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v235 = add_r(v234, splat(4u32 as u32));
																									v238 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v218, v235), 1);
																									v239 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v240 = add_r(v239, splat(8u32 as u32));
																									v243 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v218, v240), 1);
																									v245 = orr_r(v243, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v215.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																									v246 = (words2(v238)[first(&v218) & 7] as u32);
																									v247 = (words2(v245)[first(&v218) & 7] as u32);
																									v248 = i30819898acc6f0ee(cx, fp.wrapping_add(9216), v218[0], v218[1], a0, v30, v32, v246, v247);
																									v249 = bsl_r(v218, splat(if v248 { u32::MAX } else { 0 }), v216);
																									v252 = v249;
																									break 'b76;
																								} else {
																									v252 = v216;
																									break 'b76;
																								}
																							}
																							v253 = v252;
																							v254 = and_r(v200, v253);
																							v256 = bsl_r(v254, add_r(v183, splat(1u32 as u32)), v183);
																							v222 = v256;
																							break 'b72;
																						} else {
																							v222 = v183;
																							break 'b72;
																						}
																					}
																					'b81: {
																						v223 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																						v228 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(v159 as u32).0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(add_r(add_r(splat(17u32 as u32), v223), splat(1u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(0u32 as u32));
																						v229 = and_r(v190, v228);
																						v230 = orr_r(v184, v229);
																						v231 = bic_r(v190, v230);
																						v232 = any(&v231);
																						if v232 {
																							v258 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v259 = add_r(v258, splat(8u32 as u32));
																							v262 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v231, v259), 1);
																							{ let v = add_r(v258, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v262)))); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v231, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							break 'b81;
																						} else {
																							break 'b81;
																						}
																					}
																					if v232 {
																						v271 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																						{ let v = add_r(v271, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v231, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																						(v182, v183, v184) = (v231, v222, v230);
																						continue 'l51;
																					} else {
																						v180 = v222;
																						break 'b50;
																					}
																				} else {
																					v180 = v183;
																					break 'b50;
																				}
																			} else {
																				v180 = v183;
																				break 'b50;
																			}
																		}
																	} else {
																		v180 = v131;
																		break 'b50;
																	}
																} else {
																	v180 = v131;
																	break 'b50;
																}
															}
															'b58: {
																if v62 {
																	'b61: {
																		v276 = fla((fp as u64).wrapping_add(6656), 4);
																		v429 = (fp as u64).wrapping_add(6656);
																		v277 = fla((fp as u64).wrapping_add(6912), 4);
																		v430 = (fp as u64).wrapping_add(6912);
																		v278 = fla((fp as u64).wrapping_add(7168), 4);
																		v431 = (fp as u64).wrapping_add(7168);
																		v279 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v130 as u32); iba502414155bfe6b(cx, fp.wrapping_add(9216), v4[0], v4[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v429, v430, v431) };
																		v280 = v279;
																		v281 = and_r(v4, v280);
																		v282 = bic_r(v4, v280);
																		v283 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v285 = bsl_r(v282, splat(0u32 as u32), add_r(v283, splat(1u32 as u32)));
																		v286 = (v135 != 5u32);
																		if v286 {
																			v292 = (v135 != 7u32);
																			v295 = v292;
																			break 'b61;
																		} else {
																			v295 = v286;
																			break 'b61;
																		}
																	}
																	'b73: {
																		if v295 {
																			v297 = (v135 != 9u32);
																			v300 = v297;
																			break 'b73;
																		} else {
																			v300 = v295;
																			break 'b73;
																		}
																	}
																	'b82: {
																		if v300 {
																			v302 = (v135 != 10u32);
																			v305 = v302;
																			break 'b82;
																		} else {
																			v305 = v300;
																			break 'b82;
																		}
																	}
																	'b87: {
																		if v305 {
																			v308 = (((v147 & 255u32)) == 255u32);
																			v311 = v308;
																			break 'b87;
																		} else {
																			v311 = v305;
																			break 'b87;
																		}
																	}
																	'b92: {
																		if v311 {
																			v313 = (v151 != 0u32);
																			if v313 {
																				v316 = splat(if v313 { u32::MAX } else { 0 });
																				break 'b92;
																			} else {
																				v322 = cne_r(v285, splat(0u32 as u32));
																				v316 = v322;
																				break 'b92;
																			}
																		} else {
																			v316 = splat(if v311 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b95: {
																		v317 = v316;
																		v318 = and_r(v4, v317);
																		v319 = any(&v318);
																		if v319 {
																			v325 = orr_r(splat(v143 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v285.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																			v328 = (words2(orr_r(v325, splat(v151.wrapping_shl(16u32 as u32) as u32)))[first(&v318) & 7] as u32);
																			v329 = i30819898acc6f0ee(cx, fp.wrapping_add(9216), v318[0], v318[1], a0, v30, v32, v139, v328);
																			v330 = bsl_r(v318, splat(if v329 { u32::MAX } else { 0 }), v316);
																			v333 = v330;
																			break 'b95;
																		} else {
																			v333 = v316;
																			break 'b95;
																		}
																	}
																	'b100: {
																		v334 = v333;
																		v335 = and_r(v4, v334);
																		v337 = bsl_r(v335, add_r(v180, splat(1u32 as u32)), v180);
																		if v62 {
																			if ((0u32 < v143)) {
																				(v339, v340) = (0u32, 0u32);
																				'l101: loop {
																					'b114: {
																						'b109: {
																							v347 = (((a0.wrapping_add(((v130.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v339)))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v347 == 1u32)) {
																								break 'b109;
																							} else {
																								if ((v347 == 4u32)) {
																									break 'b109;
																								} else {
																									if ((v347 == 5u32)) {
																										break 'b109;
																									} else {
																										v369 = v340;
																										break 'b114;
																									}
																								}
																							}
																						}
																						v359 = (v340 | 1u32.wrapping_shl(v339 as u32));
																						v369 = v359;
																						break 'b114;
																					}
																					if v62 {
																						v371 = v339.wrapping_add(1u32);
																						if v62 {
																							if ((v371 < v143)) {
																								(v339, v340) = (v371, v369);
																								continue 'l101;
																							} else {
																								v350 = v369;
																								break 'b100;
																							}
																						} else {
																							v350 = v369;
																							break 'b100;
																						}
																					} else {
																						v350 = v369;
																						break 'b100;
																					}
																				}
																			} else {
																				v350 = 0u32;
																				break 'b100;
																			}
																		} else {
																			v350 = 0u32;
																			break 'b100;
																		}
																	}
																	'b108: {
																		if ((v135 == 1u32)) {
																			if ((((v147.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
																				if ((((v147 & 255u32)) == 255u32)) {
																					if ((v350 != 0u32)) {
																						v393 = i30819898acc6f0ee(cx, fp.wrapping_add(9216), v4[0], v4[1], a0, v30, v32, v139, ((v143 | v350.wrapping_shl(16u32 as u32))));
																						if v393 {
																							v396 = add_r(v337, splat(1u32 as u32));
																							v399 = v396;
																							break 'b108;
																						} else {
																							v399 = v337;
																							break 'b108;
																						}
																					} else {
																						v399 = v337;
																						break 'b108;
																					}
																				} else {
																					v399 = v337;
																					break 'b108;
																				}
																			} else {
																				v399 = v337;
																				break 'b108;
																			}
																		} else {
																			v399 = v337;
																			break 'b108;
																		}
																	}
																	v403 = v130.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v143))));
																	(v289, v290) = (v403, v399);
																	break 'b58;
																} else {
																	(v289, v290) = (v130, v180);
																	break 'b58;
																}
															}
															if v62 {
																v405 = v132.wrapping_add(1u32);
																if v62 {
																	if ((v405 < v109)) {
																		(v130, v131, v132) = (v289, v290, v405);
																		continue 'l45;
																	} else {
																		v117 = v290;
																		break 'b32;
																	}
																} else {
																	v117 = v290;
																	break 'b32;
																}
															} else {
																v117 = v290;
																break 'b32;
															}
														}
													} else {
														v117 = v99;
														break 'b32;
													}
												} else {
													v117 = v99;
													break 'b32;
												}
											} else {
												v117 = v99;
												break 'b32;
											}
										}
										if v62 {
											v413 = v98.wrapping_add(1u32);
											if v62 {
												if ((v413 < v47)) {
													(v98, v99) = (v413, v117);
													continue 'l26;
												} else {
													v58 = v117;
													break 'b7;
												}
											} else {
												v58 = v117;
												break 'b7;
											}
										} else {
											v58 = v117;
											break 'b7;
										}
									}
								} else {
									v58 = v38;
									break 'b7;
								}
							} else {
								v58 = v38;
								break 'b7;
							}
						} else {
							v58 = v38;
							break 'b7;
						}
					}
				}
				v59 = any(&v4);
				if v59 {
					v421 = v37.wrapping_add(1u32);
					if v59 {
						if ((v421 < a1)) {
							(v37, v38) = (v421, v58);
							continue 'l3;
						} else {
							v54 = v58;
							break 'b4;
						}
					} else {
						v54 = v58;
						break 'b4;
					}
				} else {
					v54 = v58;
					break 'b4;
				}
			}
		} else {
			v54 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v54;
}

/// `merge_open_items_inner`, called.
pub(super) unsafe extern "C" fn i35ae7fb8f70a5a97(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v43.wrapping_sub(v44));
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
				v61 = i8de33ad058794304(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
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
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v81, v134);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}

/// `wv_compare`, called.
pub(super) unsafe extern "C" fn i35bf713ca057f294(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v35 = any(&v34);
				if v35 {
					v39 = ceq_r(a0, splat(3u32 as u32));
					v40 = and_r(v34, v39);
					v42 = bsl_r(v40, ge64s(a2, a1), v32);
					v43 = orr_r(v33, v40);
					v44 = bic_r(v34, v43);
					v46 = ceq_r(a0, splat(4u32 as u32));
					v47 = and_r(v44, v46);
					v49 = bsl_r(v47, lt64s(a2, a1), v42);
					v50 = orr_r(v43, v47);
					v51 = bic_r(v44, v50);
					v53 = bsl_r(v51, ge64s(a1, a2), v49);
					v26 = v53;
					break 'b5;
				} else {
					v26 = v32;
					break 'b5;
				}
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `merge_ranges_items_inner`, called.
pub(super) unsafe extern "C" fn i361ce67d62329cd2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
								v143 = i8a3af8b0687b9bb6(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `sk_sat_mul`, called.
pub(super) unsafe extern "C" fn i361fa68a319969e2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v37: R<4>;
	'b3: {
		v2 = k;
		v7 = shr64(a0, (32u64 as u32) % 64);
		v8 = and_r(a0, splat64(4294967295u64 as u64));
		v9 = shr64(a1, (32u64 as u32) % 64);
		v10 = and_r(a1, splat64(4294967295u64 as u64));
		v11 = ne64(v7, splat64(0u64 as u64));
		v14 = and_r(v11, ne64(v9, splat64(0u64 as u64)));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = mul64(v7, v10);
			v21 = add64(v19, mul64(v8, v9));
			v23 = lt64(splat64(4294967295u64 as u64), v21);
			v24 = and_r(v16, v23);
			v25 = orr_r(v15, v24);
			v26 = bic_r(v16, v25);
			v27 = mul64(v8, v10);
			v29 = add64(v27, shl64(v21, (32u64 as u32) % 64));
			v31 = lt64(v29, v27);
			v32 = bic_r(v26, v31);
			v34 = bsl_w(v26, bsl_w(v32, v29, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
			v37 = v34;
			break 'b3;
		} else {
			v37 = splat64(18446744073709551615u64 as u64);
			break 'b3;
		}
	}
	return v37;
}

/// `consolidate_ixplaces`'s chunk of every lane.
pub(super) unsafe fn i362eba3ccb93c35a(cx: Cx) {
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
	i56fc478509dd9daf(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wv_srow`, called.
pub(super) unsafe extern "C" fn i363949b2a571dcb0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v22: i64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: i64;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	'b5: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v22 = 0i64;
		v24 = (l64(a0)[first(&v3) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v3, v26);
		v28 = (l64(a1)[first(&v3) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v3) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v3, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a3)[first(&v3) & 7] as u64);
		v40 = eq64(a3, splat64(v38 as u64));
		v41 = bic_r(v3, v40);
		v42 = orr_r(v37, v41);
		v43 = any(&v42);
		if v43 {
			'b6: {
				v45 = and_r(a5, splat(255u32 as u32));
				v47 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
				v48 = add64(a3, splat64(324u64 as u64));
				v49 = lda_u32(v48, v3);
				v56 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v49, a4), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
				v57 = i633012d44a55716f(cx, fp.wrapping_add(8704), v3[0], v3[1], a1[0], a1[1], a1[2], a1[3], v56[0], v56[1], v45[0], v45[1]);
				v61 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v62 = id283bf94ed8b0df3(cx, fp.wrapping_add(8704), v3[0], v3[1], a2[0], a2[1], a2[2], a2[3], v61[0], v61[1]);
				v63 = add_r(splat(4u32 as u32), v45);
				v64 = lda_u32(v48, v3);
				v71 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v64, a4), v63))), R([vdupq_n_u32(0); 2]))), v3);
				v75 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v77 = cne_r(and_r(v75, splat(536870912u32 as u32)), splat(0u32 as u32));
				v81 = and_r(v77, cne_r(and_r(v71, splat(1073741824u32 as u32)), splat(0u32 as u32)));
				v82 = and_r(v3, v81);
				v83 = any(&v82);
				if v83 {
					v92 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v82);
					v94 = ceq_r(v47, sub_r(v92, splat(1u32 as u32)));
					v97 = orr_r(v94, ceq_r(v71, splat(2147483647u32 as u32)));
					v98 = and_r(v82, v97);
					v99 = bic_r(v82, v98);
					v101 = bsl_r(v99, and_r(v71, splat(1073741823u32 as u32)), v71);
					(v104, v105, v106) = (v98, v101, (0i64 as i64));
					break 'b6;
				} else {
					(v104, v105, v106) = (v10, v71, v22);
					break 'b6;
				}
			}
			v107 = bic_r(v3, v104);
			v108 = any(&v107);
			if v108 {
				v116 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v62), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v107);
				v117 = i07d23125b72c4fda(cx, fp.wrapping_add(8704), v107[0], v107[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v62[0], v62[1], v116[0], v116[1], v105[0], v105[1], v47[0], v47[1]);
				v118 = bsl_w(v107, v117, splat64(v106 as u64));
				v87 = v118;
				break 'b5;
			} else {
				v87 = splat64(v106 as u64);
				break 'b5;
			}
		} else {
			v85 = ia994caa6b7a34d60(cx, fp.wrapping_add(0), v3[0], v3[1], v24, v28, v33, v38, a4[0], a4[1], a5[0], a5[1]);
			v87 = v85;
			break 'b5;
		}
	}
	return v87;
}

/// `wave_head_size_inner`, called.
pub(super) unsafe extern "C" fn i365595453160e48c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v8: R<2>;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v63: R<4>;
	let mut v64: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v149: u64;
	let mut v150: u32;
	let mut v145: u32;
	let mut v146: u32;
	let mut v147: u32;
	let mut v129: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v141: u32;
	let mut v209: u32;
	let mut v206: u32;
	let mut v156: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v168: u32;
	let mut v169: u32;
	let mut v170: bool;
	let mut v173: u32;
	let mut v174: u32;
	let mut v175: u32;
	let mut v203: u32;
	let mut v177: u32;
	let mut v178: u32;
	let mut v204: u32;
	let mut v220: u32;
	let mut v223: u32;
	let mut v185: u32;
	let mut v194: u32;
	let mut v225: u32;
	let mut v226: u32;
	let mut v228: u32;
	let mut v233: bool;
	let mut v187: u32;
	let mut v197: u32;
	let mut v236: u32;
	let mut v237: u32;
	let mut v252: u32;
	let mut v253: u64;
	let mut v270: u32;
	let mut v262: u32;
	let mut v291: u32;
	let mut v276: u32;
	let mut v284: u32;
	let mut v297: u32;
	v8 = k;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (fp as u64).wrapping_add(7936);
	v60 = (fp as u64).wrapping_add(40448);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(23552), v8[0], v8[1], v59.wrapping_sub(v60));
	v63 = fla((fp as u64).wrapping_add(7936), 176);
	v64 = (l64(v63)[first(&v8) & 7] as u64);
	core::ptr::copy((v64 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v66 = i21caf6f2fed31640(cx, fp.wrapping_add(23552), v8[0], v8[1], a27);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v70 = i7ae4700ab417ae6a(cx, fp.wrapping_add(23552), v8[0], v8[1], v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v57) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v87 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v88 = (v87 != 0u32);
			if v88 {
				v95 = v88;
				break 'b5;
			} else {
				v92 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v93 = (v92 != 0u32);
				v95 = v93;
				break 'b5;
			}
		}
		if v95 {
			return ;
		} else {
			v100 = add_r(splat(a27.wrapping_sub(v70).wrapping_mul(8u32) as u32), a28);
			v105 = (((v84.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v107 = cge_r(v100, splat(v105 as u32));
			v108 = and_r(v8, v107);
			v109 = bic_r(v8, v108);
			v110 = any(&v109);
			if v110 {
				v113 = cne_r(v100, splat(0u32 as u32));
				v114 = and_r(v109, v113);
				v115 = orr_r(v108, v114);
				v116 = bic_r(v109, v115);
				v117 = any(&v116);
				if v117 {
					'b16: {
						v121 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v122 = ifb64803d849ff25c(cx, fp.wrapping_add(23552), v116[0], v116[1], v59, v121);
						v124 = (((v74.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v125 = ifb64803d849ff25c(cx, fp.wrapping_add(23552), v116[0], v116[1], v59, v124);
						v126 = (((v77 as u64)) as *const u32).read_unaligned();
						if v117 {
							v149 = v122.wrapping_add(320u64);
							v150 = (((v149 as u64)) as *const u32).read_unaligned();
							if ((0u32 < v150)) {
								(v129, v130, v131, v132) = (0u32, 0u32, 0u32, 0u32);
								'l17: loop {
									'b27: {
										v133 = v122.wrapping_add(324u64);
										v134 = (((v133 as u64)) as *const u32).read_unaligned();
										v141 = (((v122.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v134.wrapping_mul(v129).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										if ((v141.wrapping_shr(28u32 as u32) == 6u32)) {
											v156 = (((v133 as u64)) as *const u32).read_unaligned();
											v163 = (((v122.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v156.wrapping_mul(v129).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
											v164 = ib7895ca422e7f5ad(cx, fp.wrapping_add(23552), v116[0], v116[1], v125, v163, v126);
											v168 = (((v125.wrapping_add(((v164.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v169 = v130.wrapping_add(1u32);
											v170 = i3687063f21585c01(cx, fp.wrapping_add(23552), v116[0], v116[1], v125, v164);
											if v170 {
												'b42: {
													v177 = v131.wrapping_add(1u32);
													v178 = v168.wrapping_add(2u32);
													if ((v178 > v132)) {
														v185 = v178;
														break 'b42;
													} else {
														v185 = v132;
														break 'b42;
													}
												}
												v187 = v168.wrapping_sub(1u32).wrapping_add(11u32);
												if ((v187 > v185)) {
													(v173, v174, v175) = (v169, v177, v187);
													break 'b27;
												} else {
													(v173, v174, v175) = (v169, v177, v185);
													break 'b27;
												}
											} else {
												if ((v168 > v132)) {
													(v173, v174, v175) = (v169, v131, v168);
													break 'b27;
												} else {
													(v173, v174, v175) = (v169, v131, v132);
													break 'b27;
												}
											}
										} else {
											(v173, v174, v175) = (v130, v131, v132);
											break 'b27;
										}
									}
									if v117 {
										v194 = v129.wrapping_add(1u32);
										if v117 {
											v197 = (((v149 as u64)) as *const u32).read_unaligned();
											if ((v194 < v197)) {
												(v129, v130, v131, v132) = (v194, v173, v174, v175);
												continue 'l17;
											} else {
												(v145, v146, v147) = (v173, v174, v175);
												break 'b16;
											}
										} else {
											(v145, v146, v147) = (v173, v174, v175);
											break 'b16;
										}
									} else {
										(v145, v146, v147) = (v173, v174, v175);
										break 'b16;
									}
								}
							} else {
								(v145, v146, v147) = (0u32, 0u32, 0u32);
								break 'b16;
							}
						} else {
							(v145, v146, v147) = (0u32, 0u32, 0u32);
							break 'b16;
						}
					}
					'b24: {
						if v117 {
							v209 = 2u32.wrapping_mul(v145);
							if ((16u32 < v209)) {
								v203 = 16u32;
								'l28: loop {
									v204 = v203.wrapping_mul(2u32);
									if v117 {
										if ((v204 < v209)) {
											v203 = v204;
											continue 'l28;
										} else {
											v206 = v204;
											break 'b24;
										}
									} else {
										v206 = v204;
										break 'b24;
									}
								}
							} else {
								v206 = 16u32;
								break 'b24;
							}
						} else {
							v206 = 16u32;
							break 'b24;
						}
					}
					'b41: {
						if ((v146 > 0u32)) {
							v220 = 2u32.wrapping_mul(v146);
							if v117 {
								if ((16u32 < v220)) {
									v236 = 16u32;
									'l55: loop {
										v237 = v236.wrapping_mul(2u32);
										if v117 {
											if ((v237 < v220)) {
												v236 = v237;
												continue 'l55;
											} else {
												v223 = v237;
												break 'b41;
											}
										} else {
											v223 = v237;
											break 'b41;
										}
									}
								} else {
									v223 = 16u32;
									break 'b41;
								}
							} else {
								v223 = 16u32;
								break 'b41;
							}
						} else {
							v223 = 0u32;
							break 'b41;
						}
					}
					v225 = 384u32.wrapping_add(16u32.wrapping_mul(v206));
					v226 = 8u32.wrapping_mul(v147);
					v228 = v225.wrapping_add(v226.wrapping_mul(v206));
					v233 = i03eb0679bee478b4(cx, fp.wrapping_add(23552), v116[0], v116[1], v85, 4u32, ((v228.wrapping_add(v223.wrapping_mul(16u32.wrapping_add(v226))) as u64)));
					if ((!v233)) {
						return ;
					} else {
						if v117 {
							'b66: {
								v252 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v253 = ifb64803d849ff25c(cx, fp.wrapping_add(23552), v116[0], v116[1], v59, v252);
								(((v253.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v206);
								(((v253.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v147);
								(((v253.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v223);
								if v117 {
									v270 = 4u32.wrapping_mul(v206);
									if ((0u32 < v270)) {
										v262 = 0u32;
										'l67: loop {
											(((v253.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v262)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
											if v117 {
												v276 = v262.wrapping_add(1u32);
												if v117 {
													if ((v276 < v270)) {
														v262 = v276;
														continue 'l67;
													} else {
														break 'b66;
													}
												} else {
													break 'b66;
												}
											} else {
												break 'b66;
											}
										}
									} else {
										break 'b66;
									}
								} else {
									break 'b66;
								}
							}
							if v117 {
								v291 = 4u32.wrapping_mul(v223);
								if ((0u32 < v291)) {
									v284 = 0u32;
									'l76: loop {
										(((v253.wrapping_add(((v228.wrapping_add(4u32.wrapping_mul(v284)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v117 {
											v297 = v284.wrapping_add(1u32);
											if v117 {
												if ((v297 < v291)) {
													v284 = v297;
													continue 'l76;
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_encruns_items`'s chunk of every lane.
pub(super) unsafe fn i366699784f390879(cx: Cx) {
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
	i998a60587150cd4c(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_cemit`, called.
pub(super) unsafe extern "C" fn i3671753393f3b4f4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: bool, a5: u32, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8: u64, a9: u32, a10_0: uint32x4_t, a10_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let a10 = R([a10_0, a10_1]);
	let mut v0: R<2>;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: R<2>;
	let mut v37: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v74: R<2>;
	let mut v75: R<2>;
	'b3: {
		v0 = k;
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		if ((!a4)) {
			v24 = { let c0: R<2> = splat(a5 as u32); i518f5a2b8599bc23(cx, fp.wrapping_add(12800), v0[0], v0[1], a0, a1[0], a1[1], a2[0], a2[1], c0[0], c0[1], a6[0], a6[1], a8, a9, a10[0], a10[1]) };
			v37 = v24;
			break 'b3;
		} else {
			'b6: {
				v26 = add_r(a2, splat(8u32 as u32));
				v29 = ldg_u32_o((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v0, v26), 1);
				v30 = sub_r(v29, splat(1u32 as u32));
				v31 = i80f20ca77a1f885f(cx, fp.wrapping_add(12800), v0[0], v0[1], a0, a1[0], a1[1], a2[0], a2[1], v30[0], v30[1]);
				v32 = ceq_r(v31, R([vdupq_n_u32(0); 2]));
				v33 = v32;
				v34 = bic_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v39 = i4c0aded31a1fc2a6(cx, fp.wrapping_add(12800), v34[0], v34[1], a0, v21, a3[0], a3[1], a7[0], a7[1], a5, v30[0], v30[1]);
					v40 = ifdfc882df3471153(cx, fp.wrapping_add(12800), v34[0], v34[1], a0, a1[0], a1[1], a2[0], a2[1], v30[0], v30[1]);
					v42 = bsl_r(v34, eq64(v39, v40), v32);
					v45 = v42;
					break 'b6;
				} else {
					v45 = v32;
					break 'b6;
				}
			}
			'b9: {
				v46 = v45;
				v47 = and_r(v0, v46);
				v48 = any(&v47);
				if v48 {
					v50 = { let c0: R<2> = splat(a5 as u32); i518f5a2b8599bc23(cx, fp.wrapping_add(12800), v47[0], v47[1], a0, a1[0], a1[1], a2[0], a2[1], c0[0], c0[1], a6[0], a6[1], a8, a9, a10[0], a10[1]) };
					v51 = bsl_r(v47, v50, a10);
					v54 = v51;
					break 'b9;
				} else {
					v54 = a10;
					break 'b9;
				}
			}
			'b12: {
				v55 = if0605551193a0fdf(cx, fp.wrapping_add(12800), v0[0], v0[1], a0, a1[0], a1[1], a2[0], a2[1]);
				v56 = v55;
				v57 = and_r(v0, v56);
				v58 = any(&v57);
				if v58 {
					v61 = { let c0: R<2> = sub_r(R([vdupq_n_u32(0); 2]), a6); id1060d999097cdaa(cx, fp.wrapping_add(12800), v57[0], v57[1], a0, a1[0], a1[1], a3[0], a3[1], 2u32, c0[0], c0[1]) };
					v62 = i568c6d6961ced9e8(cx, fp.wrapping_add(12800), v57[0], v57[1], a0, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], v61[0], v61[1], a7[0], a7[1], a5);
					v64 = bsl_r(v57, ceq_r(v62, R([vdupq_n_u32(0); 2])), v55);
					v67 = v64;
					break 'b12;
				} else {
					v67 = v55;
					break 'b12;
				}
			}
			v68 = v67;
			v69 = and_r(v0, v68);
			v70 = any(&v69);
			if v70 {
				v72 = (a5 | 1073741824u32);
				v74 = { let c0: R<2> = splat(v72 as u32); let c1: R<2> = sub_r(R([vdupq_n_u32(0); 2]), a6); i518f5a2b8599bc23(cx, fp.wrapping_add(12800), v69[0], v69[1], a0, a1[0], a1[1], a2[0], a2[1], c0[0], c0[1], c1[0], c1[1], a8, a9, v54[0], v54[1]) };
				v75 = bsl_r(v69, v74, v54);
				v37 = v75;
				break 'b3;
			} else {
				v37 = v54;
				break 'b3;
			}
		}
	}
	return v37;
}

/// `st_windowed`, called.
pub(super) unsafe extern "C" fn i3687063f21585c01(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v12: bool;
	let mut v16: u64;
	let mut v17: u32;
	let mut v20: bool;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: bool;
	'b5: {
		v0 = k;
		v11 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v12 = (v11 == 6u32);
		if v12 {
			v16 = a0.wrapping_add(((a1.wrapping_add(12u32) as u64)));
			v17 = (((v16 as u64)) as *const u32).read_unaligned();
			v20 = ((((v17 & 234881024u32)).wrapping_shr(25u32 as u32)) == 3u32);
			if v20 {
				v23 = v20;
				break 'b5;
			} else {
				v26 = (((v16 as u64)) as *const u32).read_unaligned();
				v29 = ((((v26 & 234881024u32)).wrapping_shr(25u32 as u32)) == 4u32);
				v23 = v29;
				break 'b5;
			}
		} else {
			v23 = v12;
			break 'b5;
		}
	}
	return v23;
}

