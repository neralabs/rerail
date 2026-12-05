//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `semi_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf296d234bb8e15d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v15: i32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v34: u64;
	let mut v37: u64;
	let mut v41: u64;
	let mut v45: u64;
	let mut v49: u32;
	let mut v51: i32;
	let mut v52: u32;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: u32;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v91: R<1>;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v105: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v134: R<1>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: u32;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v15 = 0i32;
		v18 = (cx.fp as u64).wrapping_add(6656);
		v19 = (cx.fp as u64).wrapping_add(9984);
		core::ptr::write_bytes((v19 as u64) as *mut u8, 0, 8);
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v19 as u64)) as *mut u32).write_unaligned(((v21 as u32)));
		v24 = (cx.fp as u64).wrapping_add(9988);
		v26 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v24 as u64)) as *mut u32).write_unaligned(((v26 as u32)));
		v29 = (cx.fp as u64).wrapping_add(10240);
		core::ptr::copy((v19 as u64) as *const u8, (v29 as u64) as *mut u8, 8);
		v31 = (cx.fp as u64).wrapping_add(6912);
		core::ptr::copy((v29 as u64) as *const u8, (v31 as u64) as *mut u8, 8);
		core::ptr::copy((v31 as u64) as *const u8, (v18 as u64) as *mut u8, 8);
		v34 = (cx.fp as u64).wrapping_add(7168);
		core::ptr::write_bytes((v19 as u64) as *mut u8, 0, 8);
		v37 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v19 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v41 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v24 as u64)) as *mut u32).write_unaligned(((v41 as u32)));
		core::ptr::copy((v19 as u64) as *const u8, (v29 as u64) as *mut u8, 8);
		v45 = (cx.fp as u64).wrapping_add(7424);
		core::ptr::copy((v29 as u64) as *const u8, (v45 as u64) as *mut u8, 8);
		core::ptr::copy((v45 as u64) as *const u8, (v34 as u64) as *mut u8, 8);
		v49 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v51 = (((v49 != 0u32)) as i32);
		v52 = (((v18 as u64)) as *const u32).read_unaligned();
		v53 = iec7209e79656b63b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v52, a3);
		v54 = (cx.fp as u64).wrapping_add(6660);
		v55 = (((v54 as u64)) as *const u32).read_unaligned();
		v56 = iec7209e79656b63b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v55, a3);
		v59 = and_r(v53, ceq_r(v56, R([vdupq_n_u32(0); 1])));
		v60 = and_r(v0, v59);
		v61 = any(&v60);
		if v61 {
			'b6: {
				v63 = (((v18 as u64)) as *const u32).read_unaligned();
				sta_u32(a4, v60, splat(v63 as u32));
				v65 = (!a2);
				if v65 {
					v91 = splat(if v65 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v74 = (((v34 as u64)) as *const u32).read_unaligned();
					v76 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v77 = (((v18 as u64)) as *const u32).read_unaligned();
					v79 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v80 = i212108cf5a708271(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v60, a0, v77, a3);
					v81 = fla((cx.fp as u64).wrapping_add(16128), 80);
					if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v60, a0, v80);
					v83 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v60, 80);
					v85 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v60, v81, a3, splat(v79 as u32));
					v86 = ie726f2e5f7825fee(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v60, a0, v74, v76, v85);
					v89 = bsl_r(v60, cne_r(and_r(v86, splat(1)), splat(v51 as u32)), splat(if v65 { u32::MAX } else { 0 }));
					v91 = v89;
					break 'b6;
				}
			}
			v92 = v91;
			v93 = bic_r(v60, v92);
			v94 = bsl_r(v93, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v68, v69) = (v60, v94);
			break 'b5;
		} else {
			(v68, v69) = (v6, splat(v15 as u32));
			break 'b5;
		}
	}
	'b11: {
		v70 = bic_r(v0, v68);
		v71 = any(&v70);
		if v71 {
			'b14: {
				v96 = ceq_r(v53, R([vdupq_n_u32(0); 1]));
				v98 = and_r(v56, v96);
				v99 = and_r(v70, v98);
				v100 = any(&v99);
				if v100 {
					'b15: {
						v105 = (((v54 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v99, splat(v105 as u32));
						v107 = (!a2);
						if v107 {
							v134 = splat(if v107 { u32::MAX } else { 0 });
							break 'b15;
						} else {
							v116 = (cx.fp as u64).wrapping_add(7172);
							v117 = (((v116 as u64)) as *const u32).read_unaligned();
							v119 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v120 = (((v54 as u64)) as *const u32).read_unaligned();
							v122 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v123 = i212108cf5a708271(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v99, a0, v120, a3);
							v124 = fla((cx.fp as u64).wrapping_add(16128), 80);
							if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v99, a0, v123);
							v126 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v99, 80);
							v128 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v99, v124, a3, splat(v122 as u32));
							v129 = ie726f2e5f7825fee(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v99, a0, v117, v119, v128);
							v132 = bsl_r(v99, cne_r(and_r(v129, splat(1)), splat(v51 as u32)), splat(if v107 { u32::MAX } else { 0 }));
							v134 = v132;
							break 'b15;
						}
					}
					v135 = v134;
					v136 = bic_r(v99, v135);
					v138 = bsl_r(v99, bsl_r(v136, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v69);
					v139 = orr_r(v68, v99);
					(v110, v111) = (v139, v138);
					break 'b14;
				} else {
					(v110, v111) = (v68, v69);
					break 'b14;
				}
			}
			v112 = bic_r(v70, v110);
			v113 = any(&v112);
			if v113 {
				v143 = orr_r(v96, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v144 = and_r(v112, v143);
				v145 = bsl_r(v144, splat((0i64 as i32) as u32), v111);
				v146 = orr_r(v110, v144);
				v147 = bic_r(v112, v146);
				v148 = any(&v147);
				if v148 {
					v151 = (((v54 as u64)) as *const u32).read_unaligned();
					sta_u32(a4, v147, splat(v151 as u32));
					v153 = (((v54 as u64)) as *const u32).read_unaligned();
					v155 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v156 = i212108cf5a708271(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v147, a0, v153, a3);
					v157 = fla((cx.fp as u64).wrapping_add(16128), 80);
					if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v147, a0, v156);
					v159 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v147, 80);
					v161 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v147, v157, a3, splat(v155 as u32));
					v162 = (((v34 as u64)) as *const u32).read_unaligned();
					v163 = a1.wrapping_add(44u64);
					v164 = (((v163 as u64)) as *const u32).read_unaligned();
					v165 = ie726f2e5f7825fee(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v147, a0, v162, v164, v161);
					v166 = (cx.fp as u64).wrapping_add(7172);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					v168 = (((v163 as u64)) as *const u32).read_unaligned();
					v169 = ie726f2e5f7825fee(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v147, a0, v167, v168, v161);
					v170 = and_r(v169, splat(1));
					v173 = ceq_r(v170, and_r(v165, splat(1)));
					v174 = and_r(v147, v173);
					v175 = bsl_r(v174, splat((0i64 as i32) as u32), v145);
					v176 = orr_r(v146, v174);
					v177 = bic_r(v147, v176);
					v179 = cne_r(v170, splat(v51 as u32));
					v180 = bic_r(v177, v179);
					v182 = bsl_r(v177, bsl_r(v180, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v175);
					v103 = v182;
					break 'b11;
				} else {
					v103 = v145;
					break 'b11;
				}
			} else {
				v103 = v111;
				break 'b11;
			}
		} else {
			v103 = v69;
			break 'b11;
		}
	}
	return v103;
}

/// `house_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf61a3e8636f77ff(cx: Cx) {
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
	i9f0e480259ad8842(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `seq_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idff9b01daaa6b9e4(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v4: i64;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v4 = 0i64;
		v8 = i66d7b960f2e1e7c3(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
		v9 = lda_u32(a1, v0);
		v11 = ceq_r(v9, splat(0u32 as u32));
		v12 = and_r(v0, v11);
		v13 = bic_r(v0, v11);
		v14 = any(&v12);
		if v14 {
			v16 = add64(a1, splat64(8u64 as u64));
			v17 = lda_u32(v16, v12);
			v18 = lda_u32(v16, v12);
			v20 = i22fd29005136b5da(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v12, a0, a1, a2, cge_r(v18, splat(3u32 as u32)));
			v21 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v12, v17, v8, v20);
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat64(v4 as u64);
			break 'b3;
		}
	}
	return bsl_w(v13, v8, v24);
}

/// `runs_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie024c8655411b919(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v199: R<1>;
	let mut v235: R<1>;
	let mut v236: u32;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v243: bool;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v169: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v184: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v327: R<2>;
	let mut v329: R<1>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v346: R<1>;
	let mut v195: u32;
	let mut v287: R<1>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v298: R<1>;
	let mut v301: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v309: R<1>;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v320: R<1>;
	let mut v324: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v23 = 0u64;
	v24 = 0u32;
	v40 = (l64(a0)[first(&v18) & 7] as u64);
	v42 = eq64(a0, splat64(v40 as u64));
	v43 = bic_r(v18, v42);
	v44 = any(&v43);
	if v44 {
		v46 = i30fd948737d2d6e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
		v48 = lda_u64(add64(a0, splat64(616u64 as u64)), v18);
		v50 = add64(a0, v48);
		v52 = lda_u32(add64(a0, splat64(632u64 as u64)), v18);
		v54 = and_r((lo::<1, 2>(v46)), v52);
		(v58, v59, v60, v61, v62) = (v18, v54, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v22);
		'l3: loop {
			'b6: {
				v65 = add64(v50, mul64(cat_w(v59, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v66 = { let a = l64(v65); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v58); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
				v67 = bsl_r(v58, v66, v60);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v58, v69);
				v71 = any(&v70);
				if v71 {
					v74 = { let a = l64(v65); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v70); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					v75 = bsl_r(v70, v74, v67);
					v77 = ceq_r(v75, splat(0u32 as u32));
					v78 = and_r(v70, v77);
					v79 = bsl_r(v78, splat(if true { u32::MAX } else { 0 }), v61);
					v80 = orr_r(v62, v78);
					v81 = bic_r(v70, v80);
					v83 = ceq_r(v75, splat(4294967295u32 as u32));
					v84 = and_r(v81, v83);
					(v87, v88, v89, v90) = (v80, v84, v75, v79);
					break 'b6;
				} else {
					(v87, v88, v89, v90) = (v62, v22, v67, v61);
					break 'b6;
				}
			}
			'b9: {
				v91 = bic_r(v58, v87);
				v92 = bic_r(v91, v88);
				v93 = any(&v92);
				if v93 {
					v96 = i9c6141241f4d4a78(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v92, a0, sub_r(v89, splat(1u32 as u32)), a1);
					v97 = v96;
					v98 = and_r(v92, v97);
					v99 = orr_r(v87, v98);
					v100 = bic_r(v92, v99);
					v101 = bic_r(v100, v88);
					v104 = bsl_r(v101, and_r(add_r(v59, splat(1u32 as u32)), v52), v59);
					(v107, v108) = (v99, v104);
					break 'b9;
				} else {
					(v107, v108) = (v87, v59);
					break 'b9;
				}
			}
			v109 = bic_r(v58, v107);
			v110 = any(&v109);
			if v110 {
				(v58, v59, v60, v61, v62) = (v109, v108, v67, v90, v107);
				continue 'l3;
			} else {
				'b15: {
					v114 = lda_u64(add64(a0, splat64(608u64 as u64)), v18);
					v116 = cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]));
					sta_u32(add64(a0, add64(v114, v116)), v18, v108);
					v121 = v90;
					v122 = and_r(v18, v121);
					v123 = any(&v122);
					if v123 {
						v126 = lda_u32(add64(a0, splat64(344u64 as u64)), v122);
						(v134, v135, v136, v137, v138) = (v122, 0u32, splat(v24 as u32), splat(v24 as u32), splat64(v23 as u64));
						'l14: loop {
							v139 = any(&v134);
							if v139 {
								v142 = clt_r(splat(v135 as u32), v126);
								v143 = and_r(v134, v142);
								v144 = any(&v143);
								if v144 {
									'b30: {
										v151 = lda_u64(add64(a0, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v135)) as u64)) as u64)), v143);
										v153 = eq64(v151, splat64(0u64 as u64));
										v154 = and_r(v143, v153);
										v155 = bic_r(v143, v154);
										v156 = any(&v155);
										if v156 {
											v159 = v151;
											v160 = add64(a0, v159);
											v161 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v155, a0, a1, splat(v135 as u32));
											v169 = bsl_r(v155, and_r((lo::<1, 2>(shr64(mul64(v161, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v52), v136);
											v172 = add64(v160, mul64(cat_w(v169, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v174 = { let a = l64(v172); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v155); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v175 = bsl_r(v155, v174, v137);
											v176 = v159;
											v184 = bsl_w(v155, mul64(shr64(add64(add64(v176, mul64(splat64(4u64 as u64), add64(cat_w(v52, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v138);
											sta_u32(add64(a0, add64(v184, v116)), v155, v175);
											(v191, v192, v193) = (v169, v175, v184);
											break 'b30;
										} else {
											(v191, v192, v193) = (v136, v137, v138);
											break 'b30;
										}
									}
									if v144 {
										v195 = v135.wrapping_add(1u32);
										(v134, v135, v136, v137, v138) = (v143, v195, v191, v192, v193);
										continue 'l14;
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
					} else {
						break 'b15;
					}
				}
				'b23: {
					v130 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v131 = and_r(v18, v130);
					v132 = any(&v131);
					if v132 {
						v199 = lda_u32(add64(a0, splat64(344u64 as u64)), v131);
						(v235, v236, v237, v238, v239, v240, v241, v242) = (v131, 0u32, splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
						'l22: loop {
							v243 = any(&v235);
							if v243 {
								v246 = clt_r(splat(v236 as u32), v199);
								v247 = and_r(v235, v246);
								v248 = any(&v247);
								if v248 {
									'b38: {
										v251 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v247, a0, a1, splat(v236 as u32));
										v252 = v251;
										v256 = lda_u8(add64(a0, splat64(((376u32.wrapping_add(v236) as u64)) as u64)), v247);
										v258 = ceq_r(v256, splat(1u32 as u32));
										v259 = v252;
										v261 = eor_r(v259, splat64(9223372036854775808u64 as u64));
										v262 = v258;
										v263 = and_r(v247, v262);
										v264 = bic_r(v247, v262);
										v266 = bsl_r(v263, (lo::<1, 2>(v261)), v237);
										v270 = bsl_r(v264, eor_r(((lo::<1, 2>(v259))), splat(2147483648u32 as u32)), v266);
										v274 = bsl_r(v264, splat(0u32 as u32), bsl_r(v263, (lo::<1, 2>(shr64(v261, (32u64 as u32) % 64))), v238));
										v275 = add64(a0, splat64(776u64 as u64));
										v278 = add64(v275, splat64(((16u32.wrapping_mul(v236) as u64)) as u64));
										v279 = { let a = l64(v278); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v247); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v280 = bsl_r(v247, v279, v239);
										v282 = clt_r(v270, v280);
										v283 = and_r(v247, v282);
										v284 = any(&v283);
										if v284 {
											{ let a = l64(v278); let xs = words1(v270); let ys = [0; 8]; let b = bits(&v283); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b38;
										} else {
											break 'b38;
										}
									}
									'b41: {
										v290 = add64(v278, splat64(4u64 as u64));
										v291 = { let a = l64(v290); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v247); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v292 = bsl_r(v247, v291, v240);
										v294 = cgt_r(v270, v292);
										v295 = and_r(v247, v294);
										v296 = any(&v295);
										if v296 {
											{ let a = l64(v290); let xs = words1(v270); let ys = [0; 8]; let b = bits(&v295); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b41;
										} else {
											break 'b41;
										}
									}
									'b44: {
										v301 = add64(v278, splat64(8u64 as u64));
										v302 = { let a = l64(v301); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v247); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v303 = bsl_r(v247, v302, v241);
										v305 = clt_r(v274, v303);
										v306 = and_r(v247, v305);
										v307 = any(&v306);
										if v307 {
											{ let a = l64(v301); let xs = words1(v274); let ys = [0; 8]; let b = bits(&v306); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b44;
										} else {
											break 'b44;
										}
									}
									'b47: {
										v312 = add64(v278, splat64(12u64 as u64));
										v313 = { let a = l64(v312); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v247); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v314 = bsl_r(v247, v313, v242);
										v316 = cgt_r(v274, v314);
										v317 = and_r(v247, v316);
										v318 = any(&v317);
										if v318 {
											{ let a = l64(v312); let xs = words1(v274); let ys = [0; 8]; let b = bits(&v317); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b47;
										} else {
											break 'b47;
										}
									}
									if v248 {
										v324 = v236.wrapping_add(1u32);
										(v235, v236, v237, v238, v239, v240, v241, v242) = (v247, v324, v270, v274, v280, v292, v303, v314);
										continue 'l22;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
					} else {
						break 'b23;
					}
				}
				'b33: {
					v203 = lda_u64(add64(a0, splat64(624u64 as u64)), v18);
					v205 = add64(a0, v203);
					v208 = add64(v205, mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v210 = { let a = l64(v208); let xs = words1(a2); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v213 = v210;
					v214 = ceq_r(v213, splat((0i64 as i32) as u32));
					v217 = and_r(v214, cne_r(a2, splat((0i64 as i32) as u32)));
					v218 = bic_r(v18, v217);
					v219 = bsl_r(v218, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v220 = cne_r(v213, splat((0i64 as i32) as u32));
					v224 = and_r(v220, ceq_r(add_r(v213, a2), splat((0i64 as i32) as u32)));
					v225 = bic_r(v18, v224);
					v229 = sub_r(v219, bsl_r(v225, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v231 = cne_r(v229, splat((0i64 as i32) as u32));
					v232 = and_r(v18, v231);
					v233 = any(&v232);
					if v233 {
						v327 = add64(a0, splat64(644u64 as u64));
						{ let a = l64(v327); let xs = words1(v229); let ys = [0; 8]; let b = bits(&v232); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v333 = mul64(v46, sx64(a2));
				v334 = add64(a0, splat64(636u64 as u64));
				v335 = lo::<1, 2>(v333);
				v336 = { let a = l64(v334); let xs = words1(v335); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v339 = clt_r(add_r(v336, v335), v336);
				v340 = bic_r(v18, v339);
				v341 = bsl_r(v340, splat(0u32 as u32), splat(1u32 as u32));
				v342 = add64(a0, splat64(640u64 as u64));
				{ let a = l64(v342); let xs = words1(add_r((lo::<1, 2>(shr64(v333, (32u64 as u32) % 64))), v341)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			}
		}
	} else {
		i2e5f3ed2bbce7000(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v18, v40, a1, a2);
		return ;
	}
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie02b4facf359568c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1) & 7] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = mul_r(a4, v32);
			v34 = ic2f2ba72931e128d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
			v35 = add_r(v33, v34);
			if ((a3 == 0u32)) {
				v40 = v35;
				break 'b5;
			} else {
				v47 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
				v49 = sub_r(v47, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v51 = clt_r(v49, splat(1024u32 as u32));
				v52 = bic_r(v1, v51);
				v53 = bsl_r(v52, splat(1024u32 as u32), v49);
				v54 = ic2f2ba72931e128d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
				v56 = add_r(v35, mul_r(v53, v54));
				v40 = v56;
				break 'b5;
			}
		} else {
			v38 = i9db702c17d04c86a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, a3, a4);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `merge_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie03b6cc89975fb40(cx: Cx) {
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
	i07a95213d3f0c9f0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie04b4e1551d75c50(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie074fe1c48abb44c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i4e11b528e272a16f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(shr64(v24, (32u64 as u32) % 64));
			v28 = i3ec4894a4033e669(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v26, (lo::<1, 2>(v24)), 0u32, 1u32, a3);
			v30 = clt_r(v28, splat(1u32 as u32));
			v31 = bic_r(v1, v30);
			v32 = bsl_r(v31, v28, splat(1u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = i42fbd012cc59d9db(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, v17, a3);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `keys_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0a18485499b7a60(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v31: bool;
	let mut v39: bool;
	let mut v36: u32;
	let mut v40: bool;
	let mut v44: bool;
	let mut v48: u64;
	let mut v49: u32;
	let mut v53: u32;
	let mut v54: bool;
	let mut v55: bool;
	let mut v45: bool;
	let mut v73: bool;
	let mut v108: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v57: u32;
	let mut v69: bool;
	let mut v58: u32;
	let mut v61: u64;
	let mut v65: u32;
	let mut v66: bool;
	let mut v67: bool;
	let mut v128: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v77: u32;
	let mut v92: bool;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v217: u64;
	let mut v80: bool;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u64;
	let mut v100: u32;
	let mut v159: u32;
	let mut v83: bool;
	let mut v86: bool;
	let mut v186: u64;
	let mut v187: u32;
	let mut v192: u64;
	let mut v193: u32;
	let mut v196: u64;
	let mut v197: u64;
	let mut v198: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v223: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v231: u32;
	let mut v209: u32;
	let mut v225: u32;
	let mut v226: bool;
	let mut v270: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v245: bool;
	let mut v248: bool;
	let mut v249: u32;
	let mut v273: u64;
	let mut v251: u32;
	let mut v255: u32;
	let mut v253: u32;
	let mut v256: u32;
	let mut v260: u32;
	'b4: {
		v4 = k;
		v8 = 0u32;
		v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(6656);
		(((v22 as u64)) as *mut u32).write_unaligned(0u32);
		v25 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v21.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v28 = (0u32 < v27);
		if v28 {
			(v30, v31) = (0u32, false);
			'l3: loop {
				'b9: {
					v36 = (((v21.wrapping_add(((64u32.wrapping_add(v30.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v36 != 8u32)) {
						v44 = v31;
						break 'b9;
					} else {
						'b16: {
							v48 = v22.wrapping_add(56u64);
							v49 = (((v22 as u64)) as *const u32).read_unaligned();
							v53 = iea442454eaee5492(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v21, v30, v48.wrapping_add((((v49 as u64)).wrapping_mul(32u64))));
							v54 = (v53 == v25);
							v55 = (0u32 < v53);
							if v55 {
								v73 = v54;
								break 'b16;
							} else {
								v73 = v55;
								break 'b16;
							}
						}
						'b31: {
							if v73 {
								v57 = 0u32;
								'l30: loop {
									v58 = (((v22 as u64)) as *const u32).read_unaligned();
									v61 = v48.wrapping_add((((v58 as u64)).wrapping_mul(32u64)));
									v65 = (((v61.wrapping_add((((v57 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v66 = (v65 == v57);
									v67 = any(&v4);
									if v67 {
										v77 = v57.wrapping_add(1u32);
										if v67 {
											'b65: {
												v80 = (v77 < v53);
												if v80 {
													v83 = if any(&v4) { v66 } else { v80 };
													v86 = v83;
													break 'b65;
												} else {
													v86 = v80;
													break 'b65;
												}
											}
											if v86 {
												v57 = v77;
												continue 'l30;
											} else {
												v69 = v66;
												break 'b31;
											}
										} else {
											v69 = v66;
											break 'b31;
										}
									} else {
										v69 = v66;
										break 'b31;
									}
								}
							} else {
								v69 = v54;
								break 'b31;
							}
						}
						'b48: {
							if v31 {
								v92 = v31;
								break 'b48;
							} else {
								v92 = v69;
								break 'b48;
							}
						}
						v93 = v22.wrapping_add(36u64);
						v94 = (((v22 as u64)) as *const u32).read_unaligned();
						(((v93.wrapping_add((((v94 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
						v99 = v22.wrapping_add(16u64);
						v100 = (((v22 as u64)) as *const u32).read_unaligned();
						(((v22 as u64)) as *mut u32).write_unaligned(v100.wrapping_add(1u32));
						(((v99.wrapping_add((((v100 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v53);
						v44 = v92;
						break 'b9;
					}
				}
				v45 = any(&v4);
				if v45 {
					v108 = v30.wrapping_add(1u32);
					if v45 {
						if ((v108 < v27)) {
							(v30, v31) = (v108, v44);
							continue 'l3;
						} else {
							v39 = v44;
							break 'b4;
						}
					} else {
						v39 = v44;
						break 'b4;
					}
				} else {
					v39 = v44;
					break 'b4;
				}
			}
		} else {
			v39 = false;
			break 'b4;
		}
	}
	v40 = any(&v4);
	if v40 {
		'b19: {
			if ((v25 <= 8u32)) {
				if ((!v39)) {
					'b34: {
						if v40 {
							if ((0u32 < v25)) {
								v128 = 0u32;
								'l42: loop {
									v129 = v22.wrapping_add(56u64);
									v130 = (((v22 as u64)) as *const u32).read_unaligned();
									v133 = v129.wrapping_add((((v130 as u64)).wrapping_mul(32u64)));
									(((v133.wrapping_add((((v128 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v128);
									if v40 {
										v159 = v128.wrapping_add(1u32);
										if v40 {
											if ((v159 < v25)) {
												v128 = v159;
												continue 'l42;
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
							} else {
								break 'b34;
							}
						} else {
							break 'b34;
						}
					}
					v139 = v22.wrapping_add(36u64);
					v140 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v139.wrapping_add((((v140 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
					v145 = v22.wrapping_add(16u64);
					v146 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v22 as u64)) as *mut u32).write_unaligned(v146.wrapping_add(1u32));
					(((v145.wrapping_add((((v146 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v25);
					break 'b19;
				} else {
					break 'b19;
				}
			} else {
				break 'b19;
			}
		}
		'b37: {
			v124 = (cx.fp as u64).wrapping_add(6660);
			v125 = (((v22 as u64)) as *const u32).read_unaligned();
			(((v124 as u64)) as *mut u32).write_unaligned(v125);
			if v40 {
				if v28 {
					(v167, v168) = (0u32, v8);
					'l43: loop {
						'b59: {
							v173 = (((v21.wrapping_add(((64u32.wrapping_add(v167.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							v174 = if any(&v4) { v173 } else { v168 };
							if ((((v174 & 1u32)) == 0u32)) {
								break 'b59;
							} else {
								if v40 {
									v186 = v22.wrapping_add(36u64);
									v187 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v186.wrapping_add((((v187 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v174);
									v192 = v22.wrapping_add(16u64);
									v193 = (((v22 as u64)) as *const u32).read_unaligned();
									v196 = v192.wrapping_add((((v193 as u64)).wrapping_mul(4u64)));
									v197 = v22.wrapping_add(56u64);
									v198 = (((v22 as u64)) as *const u32).read_unaligned();
									v202 = iea442454eaee5492(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v21, v167, v197.wrapping_add((((v198 as u64)).wrapping_mul(32u64))));
									(((v196 as u64)) as *mut u32).write_unaligned(v202);
									v204 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v22 as u64)) as *mut u32).write_unaligned(v204.wrapping_add(1u32));
									break 'b59;
								} else {
									break 'b59;
								}
							}
						}
						if v40 {
							v209 = v167.wrapping_add(1u32);
							if v40 {
								if ((v209 < v27)) {
									(v167, v168) = (v209, v174);
									continue 'l43;
								} else {
									break 'b37;
								}
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
				} else {
					break 'b37;
				}
			} else {
				break 'b37;
			}
		}
		if v40 {
			'b64: {
				v217 = (cx.fp as u64).wrapping_add(6668);
				(((v217 as u64)) as *mut u32).write_unaligned(0u32);
				if v40 {
					if v28 {
						(v221, v222, v223) = (0u32, v8, v8);
						'l70: loop {
							'b82: {
								v225 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v226 = (v225 != 0u32);
								if v226 {
									v242 = (((v21.wrapping_add(((64u32.wrapping_add(v221.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v243 = if any(&v4) { v242 } else { v222 };
									v245 = if any(&v4) { ((v243 == 32u32)) } else { v226 };
									(v248, v249) = (v245, v243);
									break 'b82;
								} else {
									(v248, v249) = (v226, v222);
									break 'b82;
								}
							}
							'b85: {
								if v248 {
									v251 = if any(&v4) { 1u32 } else { v223 };
									v255 = v251;
									break 'b85;
								} else {
									v253 = if any(&v4) { 0u32 } else { v223 };
									v255 = v253;
									break 'b85;
								}
							}
							v256 = (((v217 as u64)) as *const u32).read_unaligned();
							(((v217 as u64)) as *mut u32).write_unaligned(v256.wrapping_add(v255));
							if v40 {
								v260 = v221.wrapping_add(1u32);
								if v40 {
									if ((v260 < v27)) {
										(v221, v222, v223) = (v260, v249, v255);
										continue 'l70;
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							} else {
								break 'b64;
							}
						}
					} else {
						break 'b64;
					}
				} else {
					break 'b64;
				}
			}
			'b79: {
				v228 = (cx.fp as u64).wrapping_add(6664);
				v229 = (((v217 as u64)) as *const u32).read_unaligned();
				v231 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v231 == 3u32)) {
					v270 = v25;
					break 'b79;
				} else {
					v270 = 0u32;
					break 'b79;
				}
			}
			(((v228 as u64)) as *mut u32).write_unaligned(v229.wrapping_add(v270));
			v273 = (cx.fp as u64).wrapping_add(15360);
			core::ptr::copy((v22 as u64) as *const u8, (v273 as u64) as *mut u8, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wave_gate_pick_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0afc8412175820e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v110: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v113: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u64;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v141: R<1>;
	v7 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(40960);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v7, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v7, v99);
		v101 = bic_r(v7, v100);
		v102 = any(&v101);
		if v102 {
			v113 = (cx.fp as u64).wrapping_add(19968);
			v115 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v54, v115);
			v118 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v120 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v121 = (cx.fp as u64).wrapping_add(21504);
			i16afd95ad9d3b1fa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v68, v116, 0u64, 2u32, v118, v120);
			v123 = (cx.fp as u64).wrapping_add(27136);
			core::ptr::copy((v123 as u64) as *const u8, (v121 as u64) as *mut u8, 48);
			core::ptr::copy((v121 as u64) as *const u8, (v113 as u64) as *mut u8, 48);
			v126 = icd57392b283eeafe(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v113, v82);
			v128 = ceq_r(v126, R([vdupq_n_u32(0); 1]));
			v129 = and_r(v101, v128);
			v130 = orr_r(v100, v129);
			v131 = bic_r(v101, v130);
			v132 = any(&v131);
			if v132 {
				v136 = (((v68.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v131, v54, v136);
				v139 = { let b = bits(&v131); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v137.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v141 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v139));
				{ let i = words1(v141); stj_u32(v131, v82, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ukl_stc_u32`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0fe530915cb73a6(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v25: bool;
	'b3: {
		v2 = k;
		v14 = ceq_r(and_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v14);
		v17 = any(&v15);
		if v17 {
			v20 = add64(splat64(a0 as u64), a1);
			sta_u32(v20, v15, (lo::<1, 2>(a2)));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v25 = any(&v16);
	if v25 {
		i6adc3ba4ddb672a6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v16, a0, a1, a2, 32u32);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_ranks_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie17f179bbd6c1981(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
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
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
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
								v143 = i72f39ccbb921f40f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_segments`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1e51c4c491bedf7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v76: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v135: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v139: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v131: R<1>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v26 != 0u32)) {
			v31 = v20;
			break 'b3;
		} else {
			v31 = v18;
			break 'b3;
		}
	}
	'b6: {
		v32 = cgt_r(a2, splat(0u32 as u32));
		v33 = v32;
		v34 = and_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			v39 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), sub_r(a2, splat(1u32 as u32))));
			v42 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v34, v39), 1);
			v44 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), a2));
			v47 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v34, v44), 1);
			v48 = i71d942c7739c074a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, v42, v47);
			v50 = bsl_r(v34, ceq_r(v48, splat((0i64 as i32) as u32)), v32);
			v53 = v50;
			break 'b6;
		} else {
			v53 = v32;
			break 'b6;
		}
	}
	'b9: {
		v54 = v53;
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v59 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), a2));
			{ let i = words1(v59); stj_u32(v55, splat((0i64 as i32) as u32), |j| ((0u64.wrapping_add((v16 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v65 = v55;
			break 'b9;
		} else {
			v65 = v7;
			break 'b9;
		}
	}
	v66 = bic_r(v1, v65);
	v67 = any(&v66);
	if v67 {
		(v71, v72, v73) = (v66, a2, splat((0i64 as i32) as u32));
		'l12: loop {
			'b17: {
				v74 = any(&v71);
				if v74 {
					'b20: {
						v84 = clt_r(v72, splat(v24 as u32));
						v85 = v84;
						v86 = and_r(v71, v85);
						v87 = any(&v86);
						if v87 {
							'b23: {
								v90 = ceq_r(v72, a2);
								v91 = v90;
								v92 = bic_r(v86, v91);
								v93 = any(&v92);
								if v93 {
									v102 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v72));
									v105 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v92, v102), 1);
									v107 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), a2));
									v110 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v92, v107), 1);
									v111 = ifbff8b6da790154a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v92, splat64(a0 as u64), v105, v110);
									v113 = bsl_r(v92, ceq_r(v111, splat((0i64 as i32) as u32)), v90);
									v116 = v113;
									break 'b23;
								} else {
									v116 = v90;
									break 'b23;
								}
							}
							v117 = bsl_r(v86, v116, v84);
							v96 = v117;
							break 'b20;
						} else {
							v96 = v84;
							break 'b20;
						}
					}
					v97 = v96;
					v98 = and_r(v71, v97);
					v99 = any(&v98);
					if v99 {
						v120 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v72));
						v123 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v98, v120), 1);
						v124 = i61ebf3a9b174963f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v98, splat64(a0 as u64), v123);
						v126 = bsl_r(v98, add_r(v73, v124), v73);
						v127 = bic_r(v98, v65);
						v128 = any(&v127);
						if v128 {
							v131 = add_r(v72, splat(1u32 as u32));
							(v71, v72, v73) = (v127, v131, v126);
							continue 'l12;
						} else {
							v76 = v126;
							break 'b17;
						}
					} else {
						v76 = v73;
						break 'b17;
					}
				} else {
					v76 = v73;
					break 'b17;
				}
			}
			'b26: {
				v77 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((-1i64 as i32) as u32).0[r]))));
				v78 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((1i64 as i32) as u32).0[r]))));
				v80 = orr_r(v77, v78);
				v81 = and_r(v66, v80);
				v82 = any(&v81);
				if v82 {
					{ let a = [(v16.wrapping_add(8u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v81); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					break 'b26;
				} else {
					break 'b26;
				}
			}
			v139 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), a2));
			v141 = add64(splat64(v16 as u64), cat_w(v139, R([vdupq_n_u32(0); 1])));
			v142 = v77;
			v143 = bic_r(v66, v142);
			v144 = v78;
			v145 = bic_r(v143, v144);
			{ let i = words1(v139); stj_u32(v66, bsl_r(v143, bsl_r(v145, v76, splat((1i64 as i32) as u32)), splat((-1i64 as i32) as u32)), |j| ((0u64.wrapping_add((v16 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `text_unicode`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie210f19d9fd215bd(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v1: R<1>;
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
			v24 = ib8c36cbeb915dd37(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v21, v19, 4u32);
			if ((v24 == 4294967295u32)) {
				v84 = 4294967295u32;
				break 'b11;
			} else {
				(v38, v39, v40) = (v21, v24, v24);
				break 'b12;
			}
		}
		v41 = i810047f1ee295a69(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v38, v39);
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
										v111 = ib8c36cbeb915dd37(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v110, v19, 4u32);
										if ((v111 == 4294967295u32)) {
											v120 = 4294967295u32;
											break 'b50;
										} else {
											v118 = i810047f1ee295a69(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v110, v111);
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

/// `atom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie224bebcea1ae74a(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v93: R<2>;
	let mut v57: R<1>;
	let mut v58: u32;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: u32;
	let mut v84: R<1>;
	v2 = k;
	v7 = 0u32;
	v13 = fla((cx.fp as u64).wrapping_add(1280), 4);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v15, |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v18, v19, v20, v21, v22) = (v2, splat(v7 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla((cx.fp as u64).wrapping_add(1536), 4);
				v32 = i8fff8069048bfda6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, v13, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, 0u32, v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(splat(v45 as u32), v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(1536)) as *const u32).add(8 * r))));
									v58 = 8u32.wrapping_mul(v45);
									v61 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32(-(((v58 as u32) % 32) as i32))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 1]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 1]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v82 = v45.wrapping_add(1u32);
									v84 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v82, v84, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v87 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, 0u64, 0u32, v22, v21);
				v88 = bsl_w(v28, v87, v22);
				v91 = v88;
				break 'b12;
			} else {
				v91 = v22;
				break 'b12;
			}
		}
		v93 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v91, cat_w(v20, R([vdupq_n_u32(0); 1])));
		return v93;
	}
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie228e1c5a79951ae(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
	let mut v42: u32;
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
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v143: R<1>;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v151: u32;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v157: u32;
	let mut v158: R<1>;
	let mut v159: u32;
	let mut v162: u32;
	let mut v208: u32;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v184: bool;
	let mut v219: u32;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v186: bool;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v225: u32;
	let mut v230: u64;
	let mut v231: bool;
	let mut v199: u32;
	let mut v191: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v240: u64;
	let mut v241: bool;
	let mut v248: u32;
	let mut v249: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v257: R<1>;
	let mut v258: u32;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: R<1>;
	let mut v270: u32;
	let mut v274: u32;
	let mut v275: R<1>;
	let mut v276: u32;
	let mut v279: u32;
	let mut v358: u64;
	let mut v359: R<2>;
	let mut v360: u64;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v303: bool;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v305: bool;
	let mut v342: u32;
	let mut v308: u32;
	let mut v309: R<1>;
	let mut v310: u32;
	let mut v314: u32;
	let mut v315: R<1>;
	let mut v316: u32;
	let mut v318: u64;
	let mut v323: R<1>;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v327: u32;
	let mut v331: u32;
	let mut v332: R<1>;
	let mut v333: u32;
	let mut v335: u64;
	let mut v340: R<1>;
	v12 = k;
	v42 = 0u32;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v68);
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
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				'b17: {
					v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
					v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
					v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v139 = 4u32.wrapping_add(v138);
					v140 = (((v79 as u64)) as *const u32).read_unaligned();
					if v126 {
						if ((0u32 < v136)) {
							(v143, v144, v145, v146, v147, v148, v149) = (v125, 0u32, splat(v42 as u32), splat(v42 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l18: loop {
								'b25: {
									v151 = (((base_on(&v143, (v134.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
									v152 = bsl_r(v143, splat(v151 as u32), v145);
									v153 = v151;
									v157 = 384u32.wrapping_add(4u32.wrapping_mul(v153.wrapping_mul(v144).wrapping_add(3u32)));
									v158 = bsl_r(v143, splat(v157 as u32), v146);
									v159 = v157;
									v162 = (((base_on(&v143, (v134.wrapping_add(((v159 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v162.wrapping_shr(28u32 as u32) != 3u32)) {
										(v177, v178, v179) = (v147, v148, v149);
										break 'b25;
									} else {
										v184 = any(&v143);
										if v184 {
											v186 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v143, v131, v134, v144, v140);
											if v186 {
												v191 = bsl_r(v143, add_r(v147, splat(((v162 & 268435455u32)) as u32)), v147);
												(v177, v178, v179) = (v191, v148, v149);
												break 'b25;
											} else {
												v195 = bsl_r(v143, add_r(v148, splat(((v162 & 268435455u32)) as u32)), v148);
												v197 = bsl_r(v143, add_r(v149, splat(1u32 as u32)), v149);
												(v177, v178, v179) = (v147, v195, v197);
												break 'b25;
											}
										} else {
											(v177, v178, v179) = (v147, v148, v149);
											break 'b25;
										}
									}
								}
								v180 = bic_r(v143, v124);
								v181 = any(&v180);
								if v181 {
									v199 = v144.wrapping_add(1u32);
									if v181 {
										if ((v199 < v136)) {
											(v143, v144, v145, v146, v147, v148, v149) = (v180, v199, v152, v158, v177, v178, v179);
											continue 'l18;
										} else {
											(v166, v167, v168) = (v178, v177, v179);
											break 'b17;
										}
									} else {
										(v166, v167, v168) = (v178, v177, v179);
										break 'b17;
									}
								} else {
									(v166, v167, v168) = (v178, v177, v179);
									break 'b17;
								}
							}
						} else {
							(v166, v167, v168) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b17;
						}
					} else {
						(v166, v167, v168) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b17;
					}
				}
				v169 = bic_r(v125, v124);
				v170 = any(&v169);
				if v170 {
					'b28: {
						v208 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v208 != 0u32)) {
							v219 = 0u32;
							break 'b28;
						} else {
							v214 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v62, v214);
							v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v219 = v217;
							break 'b28;
						}
					}
					v220 = v76.wrapping_add(28u64);
					v221 = (((v220 as u64)) as *const u32).read_unaligned();
					v222 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v62, v221);
					v224 = (((v222.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v225 = 4u32.wrapping_mul(v139);
					v230 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v219 as u32), v166))), R([vdupq_n_u32(0); 1])))[first(&v169) & 7] as u64);
					v231 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v87, 4u32, v230);
					if ((!v231)) {
						return ;
					} else {
						if v170 {
							v240 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v224 as u32), v167))), R([vdupq_n_u32(0); 1])))[first(&v169) & 7] as u64);
							v241 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v87, 7u32, v240);
							if ((!v241)) {
								return ;
							} else {
								if v170 {
									'b49: {
										v248 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v249 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v62, v248);
										v250 = (((v220 as u64)) as *const u32).read_unaligned();
										v251 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v62, v250);
										v253 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v254 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v62, v253);
										if v170 {
											if ((0u32 < v136)) {
												(v257, v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v169, 0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v224 as u32), splat(v42 as u32), splat(v42 as u32), splat(v219 as u32));
												'l50: loop {
													'b55: {
														v267 = v134.wrapping_add(324u64);
														v268 = (((base_on(&v257, (v267 as u64)) as u64)) as *const u32).read_unaligned();
														v269 = bsl_r(v257, splat(v268 as u32), v259);
														v270 = v268;
														v274 = 384u32.wrapping_add(4u32.wrapping_mul(v270.wrapping_mul(v258).wrapping_add(3u32)));
														v275 = bsl_r(v257, splat(v274 as u32), v260);
														v276 = v274;
														v279 = (((base_on(&v257, (v134.wrapping_add(((v276 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
														if ((v279.wrapping_shr(28u32 as u32) != 3u32)) {
															(v293, v294, v295, v296, v297, v298) = (v261, v262, v263, v264, v265, v266);
															break 'b55;
														} else {
															v303 = any(&v257);
															if v303 {
																v305 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v257, v131, v134, v258, v140);
																if v305 {
																	v308 = (((v267 as u64)) as *const u32).read_unaligned();
																	v309 = bsl_r(v257, splat(v308 as u32), v261);
																	v310 = v308;
																	v314 = 384u32.wrapping_add(4u32.wrapping_mul(v310.wrapping_mul(v258).wrapping_add(3u32)));
																	v315 = bsl_r(v257, splat(v314 as u32), v262);
																	v316 = v314;
																	v318 = v134.wrapping_add(((v316 as u64)));
																	(((v318 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(805306368u32 as u32), v263))[last(&v257)] as u32));
																	v323 = bsl_r(v257, add_r(v263, splat(((v279 & 268435455u32)) as u32)), v263);
																	(v293, v294, v295, v296, v297, v298) = (v309, v315, v323, v264, v265, v266);
																	break 'b55;
																} else {
																	v325 = (((v267 as u64)) as *const u32).read_unaligned();
																	v326 = bsl_r(v257, splat(v325 as u32), v264);
																	v327 = v325;
																	v331 = 384u32.wrapping_add(4u32.wrapping_mul(v327.wrapping_mul(v258).wrapping_add(3u32)));
																	v332 = bsl_r(v257, splat(v331 as u32), v265);
																	v333 = v331;
																	v335 = v134.wrapping_add(((v333 as u64)));
																	(((v335 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(805306368u32 as u32), v266))[last(&v257)] as u32));
																	v340 = bsl_r(v257, add_r(v266, splat(((v279 & 268435455u32)) as u32)), v266);
																	(v293, v294, v295, v296, v297, v298) = (v261, v262, v263, v326, v332, v340);
																	break 'b55;
																}
															} else {
																(v293, v294, v295, v296, v297, v298) = (v261, v262, v263, v264, v265, v266);
																break 'b55;
															}
														}
													}
													v299 = bic_r(v257, v124);
													v300 = any(&v299);
													if v300 {
														v342 = v258.wrapping_add(1u32);
														if v300 {
															if ((v342 < v136)) {
																(v257, v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v299, v342, v269, v275, v293, v294, v295, v296, v297, v298);
																continue 'l50;
															} else {
																(v283, v284) = (v298, v295);
																break 'b49;
															}
														} else {
															(v283, v284) = (v298, v295);
															break 'b49;
														}
													} else {
														(v283, v284) = (v298, v295);
														break 'b49;
													}
												}
											} else {
												(v283, v284) = (splat(v219 as u32), splat(v224 as u32));
												break 'b49;
											}
										} else {
											(v283, v284) = (splat(v219 as u32), splat(v224 as u32));
											break 'b49;
										}
									}
									v285 = bic_r(v169, v124);
									v286 = any(&v285);
									if v286 {
										(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v283)[last(&v285)] as u32));
										(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
										(((v251.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v284)[last(&v285)] as u32));
										(((v251.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
										v358 = v254.wrapping_add(336u64);
										v359 = cat_w(v168, R([vdupq_n_u32(0); 1]));
										v360 = (((v358 as u64)) as *const u64).read_unaligned();
										(((v358 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v360 as u64), v359))[last(&v285)] as u64));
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

/// `merge_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie237b5efc0671e98(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2aaa09841fb0879(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v29: u64;
	let mut v34: u32;
	v2 = k;
	v11 = (a3 as u64);
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = (v11.wrapping_mul(((v16 as u64))).wrapping_shr(35u64 as u32) as u32);
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = ((v25.wrapping_add(v20.wrapping_mul(64u32)) as u64)).wrapping_shl(32u64 as u32);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v29 | ((a3.wrapping_sub(v20.wrapping_mul(v34)) as u64))));
}

/// `sk_group_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2bdbc61a5707599(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: R<1>, a7: u32, a8: u64) {
	let mut v8: R<1>;
	let mut v19: u32;
	let mut v21: u64;
	let mut v30: i64;
	let mut v31: i32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v60: u32;
	let mut v63: u32;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: u64;
	let mut v109: R<2>;
	let mut v113: R<1>;
	let mut v116: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: u64;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v139: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v171: R<1>;
	let mut v187: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v195: u64;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v206: R<1>;
	let mut v211: R<1>;
	v8 = k;
	v19 = 0u32;
	v21 = 0u64;
	v30 = 0i64;
	v31 = 0i32;
	v34 = a4.wrapping_add(40u32);
	v38 = (((a3.wrapping_add(((v34.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((v38 == 0u32)) {
		return ;
	} else {
		v43 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		if ((v43 != 3u64)) {
			'b9: {
				v47 = ceq_r(a6, splat(0u32 as u32));
				v48 = and_r(v8, v47);
				v49 = any(&v48);
				if v49 {
					if6604dbecc0bd645(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v48, a0, a1, a2, a3, a4, a5, 0u32, v38);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			return ;
		} else {
			'b10: {
				v51 = (((a0 as u64)) as *const u64).read_unaligned();
				if ((v51 < ((v38 as u64)))) {
					v60 = (v51 as u32);
					v63 = v60;
					break 'b10;
				} else {
					v63 = v38;
					break 'b10;
				}
			}
			(v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76) = (v8, a6, splat64(v30 as u64), splat64(v30 as u64), splat64(v21 as u64), splat(v19 as u32), splat(v31 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
			'l11: loop {
				'b16: {
					v77 = any(&v65);
					if v77 {
						v86 = clt_r(v66, splat(v63 as u32));
						v87 = and_r(v65, v86);
						v88 = any(&v87);
						if v88 {
							v91 = i94836e6571dfd66a(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v87, a3, splat(v34 as u32), v66, splat(1u32 as u32));
							v93 = bsl_w(v87, v91, v67);
							v94 = lo::<1, 2>(v93);
							v95 = i212108cf5a708271(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v87, a1, a2, v94);
							v96 = fla((cx.fp as u64).wrapping_add(16128), 80);
							if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v87, a1, v95);
							v98 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v87, 80);
							v100 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v87, v96, v94, splat(a5 as u32));
							v101 = bsl_w(v87, v100, v68);
							v105 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v87, 0u64, 0u32, v101);
							v106 = bsl_w(v87, v105, v69);
							v107 = a0.wrapping_add(336u64);
							v109 = v106;
							v113 = bsl_r(v87, (lo::<1, 2>(and_r(shr64(v109, (8u64 as u32) % 64), splat64(255u64 as u64)))), v70);
							v116 = add64(splat64(v107 as u64), mul64(cat_w(v113, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v119 = eq64(and_r(v109, splat64(1u64 as u64)), splat64(0u64 as u64));
							v120 = and_r(v87, v119);
							v121 = bic_r(v87, v119);
							v123 = bsl_r(v121, splat((-1i64 as i32) as u32), bsl_r(v120, splat((1i64 as i32) as u32), v71));
							v124 = bsl_r(v87, v123, v72);
							{ let a = at(0u64.wrapping_add((v107 as u64)), v113, 4); let xs = words1(sub_r(R([vdupq_n_u32(0); 1]), v124)); let ys = [0; 8]; let b = bits(&v87); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v128 = a0.wrapping_add(51536u64);
							v131 = bsl_r(v87, (lo::<1, 2>(shr64(v109, (56u64 as u32) % 64))), v73);
							v133 = orr_r(shl64(v109, (8u64 as u32) % 64), splat64(128u64 as u64));
							(v136, v137, v138) = (v87, v133, splat(0u32 as u32));
							'l17: loop {
								'b25: {
									v139 = any(&v136);
									if v139 {
										v160 = eq64(and_r(v137, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
										v161 = and_r(v136, v160);
										v162 = any(&v161);
										if v162 {
											v166 = bsl_w(v161, shl64(v137, (1u64 as u32) % 64), v137);
											v168 = bsl_r(v161, add_r(v138, splat(1u32 as u32)), v138);
											(v136, v137, v138) = (v161, v166, v168);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v142 = bsl_r(v87, add_r(v138, splat(1u32 as u32)), v74);
								v143 = mul_r(v131, splat(32u32 as u32));
								v145 = clt_r(v142, splat(32u32 as u32));
								v146 = and_r(v87, v145);
								v147 = bic_r(v87, v145);
								v149 = bsl_r(v147, splat(32u32 as u32), bsl_r(v146, v142, v75));
								v152 = bsl_r(v87, sub_r(add_r(v143, v149), splat(1u32 as u32)), v76);
								i838255062e3e950c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v87, add64(splat64(v128 as u64), mul64(cat_w(v152, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));
								if v88 {
									v171 = add_r(v66, splat(a7 as u32));
									(v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76) = (v87, v171, v93, v101, v106, v113, v123, v124, v131, v142, v149, v152);
									continue 'l11;
								} else {
									break 'b16;
								}
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				'b22: {
					v81 = ceq_r(a6, splat(0u32 as u32));
					v82 = and_r(v8, v81);
					v83 = any(&v82);
					if v83 {
						(((a0 as u64)) as *mut u64).write_unaligned(v51.wrapping_sub(((v63 as u64))));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				'b31: {
					if ((v63 != 0u32)) {
						(v185, v186) = (v8, a6);
						'l30: loop {
							v187 = any(&v185);
							if v187 {
								v190 = clt_r(v186, splat(256u32 as u32));
								v191 = and_r(v185, v190);
								v192 = any(&v191);
								if v192 {
									'b38: {
										v195 = a0.wrapping_add(80u64);
										v197 = add64(splat64(v195 as u64), cat_w(v186, R([vdupq_n_u32(0); 1])));
										v198 = ld_u8((0u64.wrapping_add((v195 as u64))) as *const u8, ix_on(v191, v186), 1);
										v201 = cle_r(v198, splat(32u32 as u32));
										v202 = and_r(v191, v201);
										v203 = any(&v202);
										if v203 {
											v206 = i0909cf8202a14259(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v202, a0, v186);
											{ let i = words1(v186); stj_u8(v202, v206, |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b38;
										} else {
											break 'b38;
										}
									}
									if v192 {
										v211 = add_r(v186, splat(a7 as u32));
										(v185, v186) = (v191, v211);
										continue 'l30;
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
					} else {
						break 'b31;
					}
				}
				return ;
			}
		}
	}
}

/// `wave_join_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2d3e9c63153bd25(cx: Cx) {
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
	i9c652721d8c4a7b1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

