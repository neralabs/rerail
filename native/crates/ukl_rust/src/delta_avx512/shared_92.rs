//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `clif_rows_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea608c86bb6d0027(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v56: bool;
	let mut v66: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	'b5: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			'b8: {
				v21 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
				v25 = lda_u32(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
				v27 = and_r(clt_r(a2, v21), splat(1));
				v34 = cne_r(and_r(and_r(v27, and_r(clt_r(splat(a3 as u32), v25), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
				v35 = and_r(v3, v34);
				v36 = bic_r(v3, v34);
				v37 = any(&v35);
				if v37 {
					'b9: {
						v43 = if4f896c7e82efe25(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v35, a0, a1, a2, a3);
						v44 = bsl_r(v35, v43, splat(0u32 as u32));
						v45 = ie4d4d786bf72db8b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v35, a0, a1, a3);
						v49 = cne_r(and_r(ceq_r(v45, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v50 = and_r(v35, v49);
						v51 = bic_r(v35, v49);
						v52 = any(&v50);
						if v52 {
							v58 = lo::<1, 2>(a4);
							v59 = cat_w(v44, R([vdupq_n_u32(0); 1]));
							i8d33703a3d43d389(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v50, a0, v59, cat_w(v58, R([vdupq_n_u32(0); 1])));
							v62 = bsl_r(v50, splat(1u32 as u32), splat(0u32 as u32));
							v65 = v62;
							break 'b9;
						} else {
							v65 = splat(0u32 as u32);
							break 'b9;
						}
					}
					'b14: {
						v66 = any(&v51);
						if v66 {
							i0910280dc824f528(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v51, a0, cat_w(v44, R([vdupq_n_u32(0); 1])), a4);
							v70 = bsl_r(v51, splat(1u32 as u32), v65);
							v73 = v70;
							break 'b14;
						} else {
							v73 = v65;
							break 'b14;
						}
					}
					v74 = bsl_r(v35, v73, splat(0u32 as u32));
					v55 = v74;
					break 'b8;
				} else {
					v55 = splat(0u32 as u32);
					break 'b8;
				}
			}
			v56 = any(&v36);
			if v56 {
				v78 = i59c6c8d74d4a2f3d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v36, a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), 1u32);
				v79 = bsl_r(v36, splat(0u32 as u32), v55);
				v41 = v79;
				break 'b5;
			} else {
				v41 = v55;
				break 'b5;
			}
		} else {
			v39 = i9bad41e48e8d9ba8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3, a4);
			v41 = v39;
			break 'b5;
		}
	}
	return v41;
}

/// `sw_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea75c9095b1e2fb3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v9: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	'b3: {
		v9 = k;
		v28 = fla(cx.fp as u64 + 7168, 104);
		{ let i = words1(iota(0)); stj_u64(v9, a0, |j| (((cx.fp as u64 + 7168)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
		v30 = fla(cx.fp as u64 + 10496, 216);
		v31 = fla(cx.fp as u64 + 17408, 216);
		v32 = (l64(a1)[first(&v9)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v9, v34);
		v36 = any(&v35);
		if v36 {
			id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, a1);
			v39 = fla(cx.fp as u64 + 44544, 216);
			cpy(at((cx.fp as u64 + 17408), iota(0), 216), at((cx.fp as u64 + 44544), iota(0), 216), &v9, 216);
			break 'b3;
		} else {
			ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, v32);
			v43 = fla(cx.fp as u64 + 44544, 216);
			cpy(at((cx.fp as u64 + 17408), iota(0), 216), at((cx.fp as u64 + 44544), iota(0), 216), &v9, 216);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 10496), iota(0), 216), at((cx.fp as u64 + 17408), iota(0), 216), &v9, 216);
	v48 = lda_u32(add64(a1, splat64(204u64 as u64)), v9);
	v49 = ld_u32(((cx.fp as u64 + 10496)) as *const u8, iota(0), 216);
	v50 = fla(cx.fp as u64 + 10504, 216);
	v51 = ld_u32(((cx.fp as u64 + 10504)) as *const u8, iota(0), 216);
	v53 = mul_r(add_r(v49, v51), a2);
	v54 = (!63u32);
	v56 = ((383u32 & v54)).wrapping_add(4194304u32);
	v59 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v48, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v60 = fla(cx.fp as u64 + 7176, 104);
	{ let i = words1(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v65 = and_r(add_r(add_r(splat(v56 as u32), mul_r(splat(8u32 as u32), v48)), splat(63u32 as u32)), splat(v54 as u32));
	v66 = fla(cx.fp as u64 + 7180, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v65, |j| (((cx.fp as u64 + 7180)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = and_r(add_r(add_r(v65, mul_r(splat(8u32 as u32), add_r(v59, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v73 = fla(cx.fp as u64 + 7184, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v72, |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = and_r(add_r(add_r(v72, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v54 as u32));
	v82 = fla(cx.fp as u64 + 7188, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v81, |j| (((cx.fp as u64 + 7188)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v87 = and_r(add_r(add_r(v81, mul_r(splat(8u32 as u32), v53)), splat(63u32 as u32)), splat(v54 as u32));
	v88 = fla(cx.fp as u64 + 7192, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v87, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v90 = mul_r(splat(4u32 as u32), v53);
	v93 = and_r(add_r(add_r(v87, v90), splat(63u32 as u32)), splat(v54 as u32));
	v94 = fla(cx.fp as u64 + 7196, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v93, |j| (((cx.fp as u64 + 7196)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v98 = and_r(add_r(add_r(v93, v90), splat(63u32 as u32)), splat(v54 as u32));
	v99 = fla(cx.fp as u64 + 7232, 104);
	{ let i = words1(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64 + 7232)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v101 = fla(cx.fp as u64 + 7236, 104);
	v102 = add64(a1, splat64(184u64 as u64));
	v103 = lda_u64(v102, v9);
	v105 = lda_u32(add64(v103, splat64(0u64 as u64)), v9);
	{ let i = words1(iota(0)); stj_u32(v9, v105, |j| (((cx.fp as u64 + 7236)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla(cx.fp as u64 + 7240, 104);
	v108 = lda_u64(v102, v9);
	v110 = lda_u32(add64(v108, splat64(12u64 as u64)), v9);
	{ let i = words1(iota(0)); stj_u32(v9, v110, |j| (((cx.fp as u64 + 7240)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v112 = fla(cx.fp as u64 + 7244, 104);
	v113 = fla(cx.fp as u64 + 10508, 216);
	v114 = ld_u32(((cx.fp as u64 + 10508)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v114, |j| (((cx.fp as u64 + 7244)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v116 = fla(cx.fp as u64 + 7248, 104);
	v117 = ld_u32(((cx.fp as u64 + 10504)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v117, |j| (((cx.fp as u64 + 7248)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v119 = fla(cx.fp as u64 + 7252, 104);
	v120 = ld_u32(((cx.fp as u64 + 10496)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v120, |j| (((cx.fp as u64 + 7252)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v122 = fla(cx.fp as u64 + 7256, 104);
	v123 = add_r(a2, splat(128u32 as u32));
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v123, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7256)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v127 = fla(cx.fp as u64 + 7260, 104);
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v123.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7260)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v130 = fla(cx.fp as u64 + 7264, 104);
	v131 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v133 = ceq_r(v131, splat(2u32 as u32));
	v134 = bic_r(v9, v133);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v134, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64 + 7264)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v140 = fla(cx.fp as u64 + 7268, 104);
	v141 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v143 = ceq_r(v141, splat(0u32 as u32));
	v144 = bic_r(v9, v143);
	v145 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v146 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v144, add_r(v145, mul_r(splat(2u32 as u32), v146)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 7268)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v151 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v153 = ceq_r(v151, splat(2u32 as u32));
	v154 = and_r(v9, v153);
	v155 = bic_r(v9, v153);
	v156 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(2u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64 + 7264)) as *const u8, iota(0), 104);
	v159 = mul_r(v157, v158);
	v160 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v161 = mul_r(splat(4u32 as u32), v160);
	v162 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v165 = bsl_r(v155, add_r(v161, mul_r(splat(6u32 as u32), v162)), v159);
	v166 = fla(cx.fp as u64 + 7204, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v98, |j| (((cx.fp as u64 + 7204)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v168 = ld_u32(((cx.fp as u64 + 7268)) as *const u8, iota(0), 104);
	v169 = mul_r(splat(384u32 as u32), v168);
	v170 = ld_u32(((cx.fp as u64 + 7256)) as *const u8, iota(0), 104);
	v174 = and_r(add_r(add_r(v98, mul_r(v169, v170)), splat(63u32 as u32)), splat(v54 as u32));
	v175 = fla(cx.fp as u64 + 7208, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v174, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v177 = ld_u32(((cx.fp as u64 + 7268)) as *const u8, iota(0), 104);
	v178 = mul_r(splat(768u32 as u32), v177);
	v179 = ld_u32(((cx.fp as u64 + 7264)) as *const u8, iota(0), 104);
	v183 = and_r(add_r(add_r(v174, mul_r(v178, v179)), splat(63u32 as u32)), splat(v54 as u32));
	v184 = fla(cx.fp as u64 + 7212, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v183, |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v186 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v187 = mul_r(splat(128u32 as u32), v186);
	v188 = ld_u32(((cx.fp as u64 + 7260)) as *const u8, iota(0), 104);
	v192 = and_r(add_r(add_r(v183, mul_r(v187, v188)), splat(63u32 as u32)), splat(v54 as u32));
	v193 = fla(cx.fp as u64 + 7216, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v192, |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v195 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v199 = and_r(add_r(add_r(v192, mul_r(splat(256u32 as u32), v195)), splat(63u32 as u32)), splat(v54 as u32));
	v200 = fla(cx.fp as u64 + 7220, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v199, |j| (((cx.fp as u64 + 7220)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v202 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	v203 = mul_r(splat(4u32 as u32), v202);
	v208 = and_r(add_r(add_r(v199, mul_r(v203, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v209 = fla(cx.fp as u64 + 7224, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v208, |j| (((cx.fp as u64 + 7224)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v211 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	v216 = and_r(add_r(add_r(v208, mul_r(mul_r(splat(8u32 as u32), v211), a2)), splat(63u32 as u32)), splat(v54 as u32));
	v217 = fla(cx.fp as u64 + 7228, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v216, |j| (((cx.fp as u64 + 7228)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v219 = add_r(v216, splat(64u32 as u32));
	v223 = and_r(add_r(add_r(v219, mul_r(splat(32u32 as u32), v165)), splat(63u32 as u32)), splat(v54 as u32));
	v224 = fla(cx.fp as u64 + 7200, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v223, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v226 = fla(cx.fp as u64 + 25600, 104);
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 7168), iota(0), 104), &v9, 104);
	return ;
}

/// `merge_encwords_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieab93245edb3d3d6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i3b4c679161889940(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieadb872af0035341(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v34: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	'b3: {
		v1 = k;
		v6 = fla(cx.fp as u64 + 7424, 208);
		v7 = fla(cx.fp as u64 + 14080, 208);
		i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
		v9 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
		v12 = fla(cx.fp as u64 + 20736, 64);
		v13 = a1.wrapping_add(4u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v15 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v14 as u32));
		v16 = fla(cx.fp as u64 + 7628, 208);
		v17 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v18 = fla(cx.fp as u64 + 22784, 64);
		v19 = (l64(v15)[first(&v1)] as u64);
		v21 = eq64(v15, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
			v26 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v19, v17);
			v30 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
	v34 = (((v13 as u64)) as *const u32).read_unaligned();
	v35 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v34 as u32));
	v36 = fla(cx.fp as u64 + 20748, 64);
	v37 = ld_u32(((cx.fp as u64 + 20748)) as *const u8, iota(0), 64);
	return v37;
}

/// `wv_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieaf3097a8430c6e1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v104: R<1>;
	v2 = k;
	v10 = 0u32;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a2)[first(&v2)] as u64);
	v24 = eq64(a2, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		v29 = add64(a0, splat64(324u64 as u64));
		v30 = lda_u32(v29, v2);
		v32 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
		v36 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v32, a3), splat(0u32 as u32))));
		(v40, v41, v42, v43, v44) = (v2, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32), splat(v10 as u32));
		'l3: loop {
			'b8: {
				v45 = any(&v40);
				if v45 {
					v68 = clt_r(v41, v30);
					v69 = and_r(v40, v68);
					v70 = any(&v69);
					if v70 {
						'b13: {
							v76 = add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 1])));
							v78 = ceq_r(v41, splat(3u32 as u32));
							v79 = and_r(v69, v78);
							v80 = bic_r(v69, v78);
							v81 = bsl_r(v79, splat(0u32 as u32), v42);
							v82 = any(&v80);
							if v82 {
								v85 = lda_u32(v29, v80);
								v86 = bsl_r(v80, v85, v43);
								v91 = bsl_r(v80, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, a1), v41))), v44);
								v94 = lda_u32(add64(a0, cat_w(v91, R([vdupq_n_u32(0); 1]))), v80);
								v95 = bsl_r(v80, v94, v81);
								(v98, v99, v100) = (v95, v86, v91);
								break 'b13;
							} else {
								(v98, v99, v100) = (v81, v43, v44);
								break 'b13;
							}
						}
						sta_u32(v76, v69, v98);
						if v70 {
							v104 = bsl_r(v69, add_r(v41, splat(1u32 as u32)), v41);
							(v40, v41, v42, v43, v44) = (v69, v104, v98, v99, v100);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v49 = add64(a2, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
			v50 = lda_u32(v29, v2);
			v57 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v50, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			sta_u32(v49, v2, mul_r(v57, a4));
			v63 = cne_r(a5, splat(4294967295u32 as u32));
			v64 = and_r(v2, v63);
			v65 = any(&v64);
			if v65 {
				sta_u32(add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5))), R([vdupq_n_u32(0); 1]))), v64, a6);
				return ;
			} else {
				return ;
			}
		}
	} else {
		i1e7d79eab7a3b002(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, a6);
		return ;
	}
}

/// `order_rank_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb2126ad03c003bc(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	'b5: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a3)[first(&v0)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 144);
				v21 = fla(cx.fp as u64 + 12032, 144);
				v22 = any(&v12);
				if v22 {
					i9bfb1e890177562c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
					v29 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				} else {
					ic38ba8e2810aca40(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v9, a1, a2);
					v33 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
			v38 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v39 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, splat(v38 as u32));
			v40 = fla(cx.fp as u64 + 7560, 144);
			v41 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
			v42 = v41;
			v43 = bic_r(v0, v42);
			v44 = fla(cx.fp as u64 + 7532, 144);
			v45 = ld_u32(((cx.fp as u64 + 7532)) as *const u8, iota(0), 144);
			v46 = bsl_r(v43, v45, splat(0u32 as u32));
			v26 = v46;
			break 'b5;
		} else {
			v24 = id2168497891f48ab(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `consolidate_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb2cc95d47946562(cx: Cx) {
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
	ia395136ec4ebbc5e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_join_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb378e896afd0576(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: u32;
	let mut v119: R<2>;
	let mut v121: u32;
	let mut v122: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v141: u32;
	let mut v142: R<2>;
	let mut v144: u32;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v161: R<2>;
	let mut v165: u64;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: u32;
	let mut v176: R<2>;
	let mut v177: u32;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v187: R<2>;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64 + 7936);
	v59 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64 + 41472);
	{ let f = [(v61 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v59 as u64) as *mut u8, 176); }
	{ let f = [(v59 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
	v64 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(16u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v10, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v10, v103);
		v105 = bic_r(v10, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, splat(v118 as u32));
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, splat(v121 as u32));
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, splat(v124 as u32));
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = i269bba0499a50528(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v119, v125, v122, v86, v126, 2u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				'b15: {
					v136 = fla(cx.fp as u64 + 20736, 48);
					v137 = v72.wrapping_add(24u64);
					v138 = (((v137 as u64)) as *const u32).read_unaligned();
					v139 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, splat(v138 as u32));
					v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, splat(v141 as u32));
					v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v147 = fla(cx.fp as u64 + 22272, 48);
					v148 = (l64(v139)[first(&v132)] as u64);
					v150 = eq64(v139, splat64(v148 as u64));
					v151 = bic_r(v132, v150);
					v152 = (l64(v142)[first(&v132)] as u64);
					v154 = eq64(v142, splat64(v152 as u64));
					v155 = bic_r(v132, v154);
					v156 = orr_r(v151, v155);
					v157 = any(&v156);
					if v157 {
						ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v72, v139, v142, 8u32, v144, v146);
						v161 = fla(cx.fp as u64 + 27648, 48);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v132, 48);
						break 'b15;
					} else {
						i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v72, v148, v152, 8u32, v144, v146);
						v165 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v165 as u64); 16], &v132, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v132, 48);
				v170 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v171 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, splat(v170 as u32));
				v173 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v174 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, splat(v173 as u32));
				v175 = (((v123 as u64)) as *const u32).read_unaligned();
				v176 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, splat(v175 as u32));
				v177 = (((v137 as u64)) as *const u32).read_unaligned();
				v178 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, splat(v177 as u32));
				v179 = i0bcf7109291b52fd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, splat64(v58 as u64), v119, v171, v174, v176, v178, v136, v122, v86, v127, 2u32, splat64(0u64 as u64), splat(0u32 as u32));
				v181 = lda_u32(add64(v122, splat64(324u64 as u64)), v132);
				v187 = add64(v122, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v181, v86), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
				sta_u32(v187, v132, orr_r(splat(536870912u32 as u32), v179));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_segments_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb414618f2155e1f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	v5 = k;
	v42 = (l64(a3)[first(&v5)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v5, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 55296);
		{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words1(v54)[first(&v58)] as u32);
				v64 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(16u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v58);
				v97 = cge_r(v90, v96);
				v98 = v97;
				v99 = bic_r(v58, v98);
				v100 = any(&v99);
				if v100 {
					v104 = lda_u32(add64(v87, splat64(360u64 as u64)), v99);
					v105 = cne_r(v104, splat(0u32 as u32));
					v106 = v105;
					v107 = bic_r(v99, v106);
					v109 = lda_u32(add64(v87, splat64(364u64 as u64)), v107);
					v112 = bsl_r(v99, orr_r(v105, cne_r(v109, splat(0u32 as u32))), v97);
					v115 = v112;
					break 'b7;
				} else {
					v115 = v97;
					break 'b7;
				}
			}
			v116 = v115;
			v117 = and_r(v58, v116);
			v118 = orr_r(v57, v117);
			v119 = bic_r(v58, v118);
			v120 = any(&v119);
			if v120 {
				'b12: {
					v122 = fla(cx.fp as u64 + 19968, 208);
					v123 = fla(cx.fp as u64 + 26624, 208);
					v124 = (l64(v71)[first(&v119)] as u64);
					v125 = (l64(v77)[first(&v119)] as u64);
					i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v48, v124, v125, true);
					v127 = fla(cx.fp as u64 + 57856, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 57856), iota(0), 208), &v119, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v119, 208);
					v130 = fla(cx.fp as u64 + 33280, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20172, 208);
					v135 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v136 = fla(cx.fp as u64 + 35328, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 41472, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v119, 64);
						break 'b12;
					} else {
						i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 41472, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v119, 64);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v119, 64);
				v153 = lda_u32(v131, v119);
				v154 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v48, v153);
				i865382eb12d279e3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v122, v130, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i8a2ee911d142eaec(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `enc_word`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb462dc601761ac6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v16: u32;
	let mut v22: i64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v123: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v125: R<2>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v243: bool;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v245: R<2>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v187: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v200: R<1>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v326: R<2>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v329: R<1>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v275: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v291: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v338: bool;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: bool;
	let mut v304: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v752: u64;
	let mut v756: R<2>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: bool;
	let mut v763: R<1>;
	let mut v764: R<2>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v356: R<2>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v340: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v564: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v772: R<1>;
	let mut v773: R<2>;
	let mut v775: R<2>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v784: R<1>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v765: R<1>;
	let mut v766: R<2>;
	let mut v379: bool;
	let mut v588: bool;
	let mut v565: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v795: bool;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v381: R<2>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: bool;
	let mut v797: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v855: R<1>;
	let mut v856: R<2>;
	let mut v858: R<2>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v597: R<2>;
	let mut v599: R<1>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v607: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v623: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v809: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v816: R<2>;
	let mut v818: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<2>;
	let mut v825: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v834: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v842: R<2>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v798: R<1>;
	let mut v799: R<2>;
	let mut v800: R<1>;
	let mut v872: bool;
	let mut v409: R<2>;
	let mut v410: R<1>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v637: R<1>;
	let mut v654: R<1>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v660: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v848: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: bool;
	let mut v874: R<2>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v673: bool;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v875: R<2>;
	let mut v876: R<1>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v539: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: bool;
	let mut v675: R<2>;
	let mut v891: bool;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v694: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v699: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v711: R<2>;
	let mut v712: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<2>;
	let mut v719: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v728: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v736: R<2>;
	let mut v737: R<1>;
	let mut v738: bool;
	let mut v676: R<2>;
	let mut v677: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: bool;
	let mut v490: bool;
	let mut v742: R<1>;
	let mut v932: R<1>;
	let mut v936: R<2>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v893: R<1>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v898: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<2>;
	let mut v905: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v914: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v949: R<1>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v504: R<2>;
	let mut v505: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v521: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v529: R<2>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v535: R<1>;
	'b5: {
		v7 = k;
		v16 = 0u32;
		v22 = 0i64;
		v25 = 0u64;
		v27 = R([vdupq_n_u32(0); 1]);
		v40 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v44 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v46 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v48 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v49 = add_r(a2, splat(0u32 as u32));
		v52 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v49), 1);
		v53 = add_r(a2, splat(4u32 as u32));
		v56 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v53), 1);
		v57 = add_r(a2, splat(8u32 as u32));
		v60 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v57), 1);
		v61 = add_r(a2, splat(12u32 as u32));
		v64 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v61), 1);
		v65 = add_r(a2, splat(16u32 as u32));
		v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v65), 1);
		v69 = add_r(a2, splat(24u32 as u32));
		v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v69), 1);
		v73 = add_r(a2, splat(32u32 as u32));
		v76 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v73), 1);
		v77 = add_r(a2, splat(40u32 as u32));
		v80 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v77), 1);
		v81 = ceq_r(v52, splat(1u32 as u32));
		v82 = ceq_r(v52, splat(3u32 as u32));
		v84 = orr_r(v81, v82);
		v85 = and_r(v7, v84);
		v86 = any(&v85);
		if v86 {
			v89 = ceq_r(v56, splat(0u32 as u32));
			v90 = and_r(v85, v89);
			v91 = bic_r(v85, v90);
			v92 = any(&v91);
			if v92 {
				v102 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v103 = cat_w(v56, R([vdupq_n_u32(0); 1]));
				v105 = lo::<1, 2>(bsl_w(v91, { let w0 = l64(v102); let w1 = l64(v103); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
				v106 = add64(v102, splat64(63u64 as u64));
				v108 = add64(bsl_w(v91, { let w0 = l64(v106); let w1 = l64(v103); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
				v111 = lt64(v108, cat_w(v60, R([vdupq_n_u32(0); 1])));
				v112 = bic_r(v91, v111);
				v114 = bsl_r(v112, v60, (lo::<1, 2>(v108)));
				(v117, v118, v119, v120, v121, v122) = (v91, v105, splat64(v22 as u64), splat64(v25 as u64), splat64(v25 as u64), splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v123 = any(&v117);
						if v123 {
							v130 = clt_r(v118, v114);
							v131 = and_r(v117, v130);
							v132 = any(&v131);
							if v132 {
								'b25: {
									v135 = i68f385d1ef7bfcba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v131, a0, a3, v118);
									v136 = v135;
									v138 = sub64(v136, v72);
									v139 = v82;
									v140 = and_r(v131, v139);
									v141 = any(&v140);
									if v141 {
										v144 = cat_w(v118, R([vdupq_n_u32(0); 1]));
										v147 = mul64(v144, cat_w((lo::<1, 2>(v76)), R([vdupq_n_u32(0); 1])));
										v148 = cat_w(v118, R([vdupq_n_u32(0); 1]));
										v154 = shl64(mul64(v148, sar64(v76, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v158 = bsl_w(v140, add64(v154, shr64(v147, (16u64 as u32) % 64)), v119);
										v160 = sub64(v138, v158);
										v163 = bsl_w(v140, sub64(v160, v80), v138);
										(v166, v167) = (v163, v158);
										break 'b25;
									} else {
										(v166, v167) = (v138, v119);
										break 'b25;
									}
								}
								v169 = mul64(cat_w(v118, R([vdupq_n_u32(0); 1])), v103);
								v171 = ge64(v169, add64(v102, splat64(64u64 as u64)));
								v175 = orr_r(v171, ge64(v102, add64(v169, v103)));
								v176 = and_r(v131, v175);
								v177 = bsl_w(v176, splat64(0u64 as u64), v120);
								v178 = bic_r(v131, v176);
								v180 = ge64(v169, v102);
								v181 = and_r(v178, v180);
								v182 = bic_r(v178, v180);
								v187 = bsl_w(v181, shlv64(v166, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v169, v102))), R([vdupq_n_u32(0); 1]))), splat(63))), v121);
								v192 = bsl_w(v182, shrv64(v166, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v102, v169))), R([vdupq_n_u32(0); 1]))), splat(63))), v187);
								v193 = bsl_w(v178, v192, v177);
								v195 = bsl_w(v131, orr_r(v122, v193), v122);
								v196 = bic_r(v131, v90);
								v197 = any(&v196);
								if v197 {
									v200 = bsl_r(v196, add_r(v118, splat(1u32 as u32)), v118);
									(v117, v118, v119, v120, v121, v122) = (v196, v200, v167, v193, v192, v195);
									continue 'l6;
								} else {
									v125 = v195;
									break 'b16;
								}
							} else {
								v125 = v122;
								break 'b16;
							}
						} else {
							v125 = v122;
							break 'b16;
						}
					}
					v126 = bsl_w(v91, v125, splat64(0u64 as u64));
					v127 = orr_r(v90, v91);
					(v95, v96, v97) = (v127, v125, v126);
					break 'b5;
				}
			} else {
				(v95, v96, v97) = (v90, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v95, v96, v97) = (v27, splat64(0u64 as u64), splat64(v25 as u64));
			break 'b5;
		}
	}
	'b13: {
		v98 = bic_r(v7, v95);
		v99 = any(&v98);
		if v99 {
			'b18: {
				v204 = ceq_r(v52, splat(2u32 as u32));
				v205 = and_r(v98, v204);
				v206 = any(&v205);
				if v206 {
					v212 = ceq_r(a4, splat(0u32 as u32));
					v213 = bic_r(v205, v212);
					v214 = bsl_r(v213, v64, v56);
					v216 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v217 = cat_w(v214, R([vdupq_n_u32(0); 1]));
					v219 = lo::<1, 2>(bsl_w(v205, { let w0 = l64(v216); let w1 = l64(v217); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
					v220 = add64(v216, splat64(63u64 as u64));
					v222 = add64(bsl_w(v205, { let w0 = l64(v220); let w1 = l64(v217); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
					v225 = lt64(v222, cat_w(v68, R([vdupq_n_u32(0); 1])));
					v226 = bic_r(v205, v225);
					v228 = bsl_r(v226, v68, (lo::<1, 2>(v222)));
					(v237, v238, v239, v240, v241, v242) = (v205, v219, splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), v96);
					'l17: loop {
						'b28: {
							v243 = any(&v237);
							if v243 {
								v251 = clt_r(v238, v228);
								v252 = and_r(v237, v251);
								v253 = any(&v252);
								if v253 {
									'b38: {
										v256 = if2bd9d20f3a85d98(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v252, a0, a3, v238);
										v257 = and_r(v252, v212);
										v258 = bic_r(v252, v212);
										v259 = any(&v257);
										if v259 {
											v262 = i68f385d1ef7bfcba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v257, a0, a3, v256);
											v263 = v262;
											v266 = bsl_w(v257, sub64(v263, v72), v239);
											v269 = v266;
											break 'b38;
										} else {
											v269 = v239;
											break 'b38;
										}
									}
									v271 = bsl_w(v258, cat_w(v256, R([vdupq_n_u32(0); 1])), v269);
									v273 = mul64(cat_w(v238, R([vdupq_n_u32(0); 1])), v217);
									v275 = ge64(v273, add64(v216, splat64(64u64 as u64)));
									v279 = orr_r(v275, ge64(v216, add64(v273, v217)));
									v280 = and_r(v252, v279);
									v281 = bsl_w(v280, splat64(0u64 as u64), v240);
									v282 = bic_r(v252, v280);
									v284 = ge64(v273, v216);
									v285 = and_r(v282, v284);
									v286 = bic_r(v282, v284);
									v291 = bsl_w(v285, shlv64(v271, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v273, v216))), R([vdupq_n_u32(0); 1]))), splat(63))), v241);
									v296 = bsl_w(v286, shrv64(v271, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v216, v273))), R([vdupq_n_u32(0); 1]))), splat(63))), v291);
									v297 = bsl_w(v282, v296, v281);
									v299 = bsl_w(v252, orr_r(v242, v297), v242);
									v300 = bic_r(v252, v95);
									v301 = any(&v300);
									if v301 {
										v304 = bsl_r(v300, add_r(v238, splat(1u32 as u32)), v238);
										(v237, v238, v239, v240, v241, v242) = (v300, v304, v271, v297, v296, v299);
										continue 'l17;
									} else {
										v245 = v299;
										break 'b28;
									}
								} else {
									v245 = v242;
									break 'b28;
								}
							} else {
								v245 = v242;
								break 'b28;
							}
						}
						v246 = bic_r(v205, v95);
						v247 = bsl_w(v246, v245, v97);
						v248 = orr_r(v95, v246);
						(v231, v232, v233) = (v248, v245, v247);
						break 'b18;
					}
				} else {
					(v231, v232, v233) = (v95, v96, v97);
					break 'b18;
				}
			}
			v234 = bic_r(v98, v231);
			v235 = any(&v234);
			if v235 {
				'b37: {
					v308 = ceq_r(v52, splat(4u32 as u32));
					v309 = and_r(v234, v308);
					v310 = any(&v309);
					if v310 {
						'b40: {
							v314 = ceq_r(a4, splat(0u32 as u32));
							v315 = and_r(v309, v314);
							v316 = any(&v315);
							if v316 {
								v326 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v335, v336, v337) = (v315, v68, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v338 = any(&v335);
										if v338 {
											v344 = cgt_r(sub_r(v336, v337), splat(1u32 as u32));
											v345 = and_r(v335, v344);
											v346 = any(&v345);
											if v346 {
												v350 = R(core::array::from_fn(|r| vshlq_u32(add_r(v337, v336).0[r], vdupq_n_s32(-1))));
												v353 = add_r(add_r(splat(v42 as u32), mul_r(v350, splat(v44 as u32))), splat(48u32 as u32));
												v356 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v345, v353), 1);
												v358 = ge64(v326, v356);
												v359 = and_r(v345, v358);
												v360 = bic_r(v345, v358);
												v361 = bsl_r(v359, v350, v337);
												v362 = bsl_r(v360, v350, v336);
												v363 = bic_r(v345, v231);
												(v335, v336, v337) = (v363, v362, v361);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v340 = bic_r(v315, v231);
									(v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v340, v337, v27, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v232);
									'l59: loop {
										'b76: {
											v379 = any(&v366);
											if v379 {
												v386 = clt_r(v367, v68);
												v387 = and_r(v366, v386);
												v388 = any(&v387);
												if v388 {
													'b96: {
														v392 = add_r(splat(v42 as u32), mul_r(v367, splat(v44 as u32)));
														v393 = add_r(v392, splat(48u32 as u32));
														v396 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v387, v393), 1);
														v397 = add64(v326, splat64(64u64 as u64));
														v399 = ge64(v396, v397);
														v400 = and_r(v387, v399);
														v401 = orr_r(v368, v400);
														v402 = bic_r(v387, v401);
														v403 = bic_r(v402, v231);
														v404 = any(&v403);
														if v404 {
															v409 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v403, v392), 1);
															v410 = add_r(v392, splat(8u32 as u32));
															v413 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v403, v410), 1);
															v414 = v413;
															v415 = v409;
															v416 = sub64(v414, v415);
															v417 = { let w0 = l64(v416); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v419 = bsl_r(v403, (lo::<1, 2>(v417)), v369);
															v421 = bsl_r(v403, sub_r(splat(64u32 as u32), v419), v370);
															v422 = mul_r(v367, splat(128u32 as u32));
															v423 = sub_r(v60, v422);
															v425 = clt_r(splat(128u32 as u32), v423);
															v426 = and_r(v403, v425);
															v427 = bic_r(v403, v425);
															v429 = bsl_r(v427, v423, bsl_r(v426, splat(128u32 as u32), v371));
															v430 = bsl_r(v403, v429, v372);
															v432 = ceq_r(v421, splat(0u32 as u32));
															v433 = and_r(v403, v432);
															v434 = bic_r(v403, v401);
															v435 = bic_r(v434, v433);
															v436 = bic_r(v435, v231);
															v437 = any(&v436);
															if v437 {
																'b108: {
																	v452 = ge64(v396, v326);
																	v453 = and_r(v436, v452);
																	v454 = bic_r(v436, v452);
																	v455 = bsl_r(v453, splat(0u32 as u32), v373);
																	v456 = any(&v454);
																	if v456 {
																		v459 = sub64(v326, v396);
																		v460 = cat_w(v421, R([vdupq_n_u32(0); 1]));
																		v463 = bsl_r(v454, (lo::<1, 2>(bsl_w(v454, { let w0 = l64(v459); let w1 = l64(v460); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), v455);
																		v466 = v463;
																		break 'b108;
																	} else {
																		v466 = v455;
																		break 'b108;
																	}
																}
																v467 = add64(v326, splat64(63u64 as u64));
																v468 = sub64(v467, v396);
																v469 = cat_w(v421, R([vdupq_n_u32(0); 1]));
																v472 = add_r((lo::<1, 2>(bsl_w(v436, { let w0 = l64(v468); let w1 = l64(v469); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																v474 = clt_r(v430, v472);
																v475 = and_r(v436, v474);
																v476 = bic_r(v436, v474);
																v478 = bsl_r(v476, v472, bsl_r(v475, v430, v374));
																v479 = bsl_r(v436, v478, v375);
																v481 = lt64(v467, v396);
																v482 = and_r(v436, v481);
																v483 = bsl_r(v482, splat(0u32 as u32), v479);
																(v485, v486, v487, v488, v489) = (v436, v466, v376, v377, v378);
																'l114: loop {
																	v490 = any(&v485);
																	if v490 {
																		v493 = clt_r(v486, v483);
																		v494 = and_r(v485, v493);
																		v495 = any(&v494);
																		if v495 {
																			v499 = i68f385d1ef7bfcba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v494, a0, a3, add_r(v422, v486));
																			v501 = sub64(v499, v415);
																			v504 = add64(v396, mul64(cat_w(v486, R([vdupq_n_u32(0); 1])), v469));
																			v505 = ge64(v504, v397);
																			v509 = orr_r(v505, ge64(v326, add64(v504, v469)));
																			v510 = and_r(v494, v509);
																			v511 = bsl_w(v510, splat64(0u64 as u64), v487);
																			v512 = bic_r(v494, v510);
																			v514 = ge64(v504, v326);
																			v515 = and_r(v512, v514);
																			v516 = bic_r(v512, v514);
																			v521 = bsl_w(v515, shlv64(v501, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v504, v326))), R([vdupq_n_u32(0); 1]))), splat(63))), v488);
																			v526 = bsl_w(v516, shrv64(v501, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v326, v504))), R([vdupq_n_u32(0); 1]))), splat(63))), v521);
																			v527 = bsl_w(v512, v526, v511);
																			v529 = bsl_w(v494, orr_r(v489, v527), v489);
																			v530 = bic_r(v494, v231);
																			v531 = any(&v530);
																			if v531 {
																				v535 = bsl_r(v530, add_r(v486, splat(1u32 as u32)), v486);
																				(v485, v486, v487, v488, v489) = (v530, v535, v527, v526, v529);
																				continue 'l114;
																			} else {
																				(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v466, v478, v479, v527, v526, v529);
																				break 'b96;
																			}
																		} else {
																			(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v466, v478, v479, v487, v488, v489);
																			break 'b96;
																		}
																	} else {
																		(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v466, v478, v479, v487, v488, v489);
																		break 'b96;
																	}
																}
															} else {
																(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v373, v374, v375, v376, v377, v378);
																break 'b96;
															}
														} else {
															(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v369, v370, v371, v372, v373, v374, v375, v376, v377, v378);
															break 'b96;
														}
													}
													if v404 {
														v539 = bsl_r(v403, add_r(v367, splat(1u32 as u32)), v367);
														(v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v403, v539, v401, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449);
														continue 'l59;
													} else {
														v381 = v449;
														break 'b76;
													}
												} else {
													v381 = v378;
													break 'b76;
												}
											} else {
												v381 = v378;
												break 'b76;
											}
										}
										v382 = bsl_w(v340, v381, v233);
										v383 = orr_r(v231, v340);
										(v329, v330, v331) = (v383, v381, v382);
										break 'b40;
									}
								}
							} else {
								(v329, v330, v331) = (v231, v232, v233);
								break 'b40;
							}
						}
						v332 = bic_r(v309, v329);
						v333 = any(&v332);
						if v333 {
							'b61: {
								v543 = cgt_r(v56, splat(0u32 as u32));
								v544 = and_r(v332, v543);
								v545 = any(&v544);
								if v545 {
									v549 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v550 = cat_w(v56, R([vdupq_n_u32(0); 1]));
									v552 = lo::<1, 2>(bsl_w(v544, { let w0 = l64(v549); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v553 = add64(v549, splat64(63u64 as u64));
									v555 = add64(bsl_w(v544, { let w0 = l64(v553); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v558 = lt64(v555, cat_w(v68, R([vdupq_n_u32(0); 1])));
									v559 = bic_r(v544, v558);
									v561 = bsl_r(v559, v68, (lo::<1, 2>(v555)));
									(v583, v584, v585, v586, v587) = (v544, v552, splat64(v25 as u64), splat64(v25 as u64), v330);
									'l60: loop {
										v588 = any(&v583);
										if v588 {
											v591 = clt_r(v584, v561);
											v592 = and_r(v583, v591);
											v593 = any(&v592);
											if v593 {
												v597 = mul64(cat_w(v584, R([vdupq_n_u32(0); 1])), v550);
												v599 = add_r(splat(v42 as u32), mul_r(v584, splat(v44 as u32)));
												v602 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v592, v599), 1);
												v603 = v602;
												v605 = sub64(v603, v72);
												v607 = ge64(v597, add64(v549, splat64(64u64 as u64)));
												v611 = orr_r(v607, ge64(v549, add64(v597, v550)));
												v612 = and_r(v592, v611);
												v613 = bsl_w(v612, splat64(0u64 as u64), v585);
												v614 = bic_r(v592, v612);
												v616 = ge64(v597, v549);
												v617 = and_r(v614, v616);
												v618 = bic_r(v614, v616);
												v623 = bsl_w(v617, shlv64(v605, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v597, v549))), R([vdupq_n_u32(0); 1]))), splat(63))), v586);
												v628 = bsl_w(v618, shrv64(v605, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v549, v597))), R([vdupq_n_u32(0); 1]))), splat(63))), v623);
												v629 = bsl_w(v614, v628, v613);
												v631 = bsl_w(v592, orr_r(v587, v629), v587);
												v632 = bic_r(v592, v329);
												v633 = any(&v632);
												if v633 {
													v637 = bsl_r(v632, add_r(v584, splat(1u32 as u32)), v584);
													(v583, v584, v585, v586, v587) = (v632, v637, v629, v628, v631);
													continue 'l60;
												} else {
													v564 = v631;
													break 'b61;
												}
											} else {
												v564 = v587;
												break 'b61;
											}
										} else {
											v564 = v587;
											break 'b61;
										}
									}
								} else {
									v564 = v330;
									break 'b61;
								}
							}
							v565 = cat_w(v68, R([vdupq_n_u32(0); 1]));
							v571 = mul64(add64(shr64(add64(mul64(v565, cat_w(v56, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v573 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v574 = add64(v573, splat64(64u64 as u64));
							v576 = ge64(v571, v574);
							v577 = and_r(v332, v576);
							v578 = bsl_w(v577, v564, v331);
							v579 = orr_r(v329, v577);
							v580 = bic_r(v332, v579);
							v581 = any(&v580);
							if v581 {
								'b89: {
									v641 = lt64(v571, v573);
									v642 = and_r(v580, v641);
									v643 = bic_r(v580, v641);
									v644 = any(&v642);
									if v644 {
										v647 = sub64(v573, v571);
										v648 = cat_w(v64, R([vdupq_n_u32(0); 1]));
										v650 = lo::<1, 2>(bsl_w(v642, { let w0 = l64(v647); let w1 = l64(v648); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v653 = v650;
										break 'b89;
									} else {
										v653 = splat(v16 as u32);
										break 'b89;
									}
								}
								v654 = bsl_r(v643, splat(0u32 as u32), v653);
								v656 = sub64(add64(v573, splat64(63u64 as u64)), v571);
								v657 = cat_w(v64, R([vdupq_n_u32(0); 1]));
								v660 = add_r((lo::<1, 2>(bsl_w(v580, { let w0 = l64(v656); let w1 = l64(v657); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
								v662 = clt_r(v68, v660);
								v663 = bic_r(v580, v662);
								v664 = bsl_r(v663, v660, v68);
								(v666, v667, v668, v669, v670, v671, v672) = (v580, v654, splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v564);
								'l97: loop {
									'b111: {
										v673 = any(&v666);
										if v673 {
											v680 = clt_r(v667, v664);
											v681 = and_r(v666, v680);
											v682 = any(&v681);
											if v682 {
												v686 = add_r(splat(v42 as u32), mul_r(v667, splat(v44 as u32)));
												v687 = add_r(v686, splat(8u32 as u32));
												v690 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v681, v687), 1);
												v691 = v690;
												v694 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v681, v686), 1);
												v696 = sub64(v691, v694);
												v697 = { let w0 = l64(v696); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v699 = bsl_r(v681, (lo::<1, 2>(v697)), v668);
												v701 = bsl_r(v681, sub_r(splat(64u32 as u32), v699), v669);
												v702 = add_r(v686, splat(48u32 as u32));
												v705 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v681, v702), 1);
												v706 = shl64(v705, (7u64 as u32) % 64);
												v708 = orr_r(v706, cat_w(v701, R([vdupq_n_u32(0); 1])));
												v711 = add64(v571, mul64(cat_w(v667, R([vdupq_n_u32(0); 1])), v657));
												v712 = ge64(v711, v574);
												v716 = orr_r(v712, ge64(v573, add64(v711, v657)));
												v717 = and_r(v681, v716);
												v718 = bsl_w(v717, splat64(0u64 as u64), v670);
												v719 = bic_r(v681, v717);
												v721 = ge64(v711, v573);
												v722 = and_r(v719, v721);
												v723 = bic_r(v719, v721);
												v728 = bsl_w(v722, shlv64(v708, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v711, v573))), R([vdupq_n_u32(0); 1]))), splat(63))), v671);
												v733 = bsl_w(v723, shrv64(v708, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v573, v711))), R([vdupq_n_u32(0); 1]))), splat(63))), v728);
												v734 = bsl_w(v719, v733, v718);
												v736 = bsl_w(v681, orr_r(v672, v734), v672);
												v737 = bic_r(v681, v579);
												v738 = any(&v737);
												if v738 {
													v742 = bsl_r(v737, add_r(v667, splat(1u32 as u32)), v667);
													(v666, v667, v668, v669, v670, v671, v672) = (v737, v742, v699, v701, v734, v733, v736);
													continue 'l97;
												} else {
													v675 = v736;
													break 'b111;
												}
											} else {
												v675 = v672;
												break 'b111;
											}
										} else {
											v675 = v672;
											break 'b111;
										}
									}
									v676 = bsl_w(v580, v675, v578);
									v677 = orr_r(v579, v580);
									(v319, v320, v321) = (v677, v675, v676);
									break 'b37;
								}
							} else {
								(v319, v320, v321) = (v579, v564, v578);
								break 'b37;
							}
						} else {
							(v319, v320, v321) = (v329, v330, v331);
							break 'b37;
						}
					} else {
						(v319, v320, v321) = (v231, v232, v233);
						break 'b37;
					}
				}
				v322 = bic_r(v234, v319);
				v323 = any(&v322);
				if v323 {
					'b58: {
						v746 = ceq_r(v52, splat(5u32 as u32));
						v747 = and_r(v322, v746);
						v748 = any(&v747);
						if v748 {
							'b63: {
								v752 = v40.wrapping_add(((v46 as u64)));
								v756 = add64(splat64(v752 as u64), cat_w(mul_r(mul_r(splat(8u32 as u32), a5), splat(v48 as u32)), R([vdupq_n_u32(0); 1])));
								v758 = ceq_r(a4, splat(1u32 as u32));
								v759 = and_r(v747, v758);
								v760 = any(&v759);
								if v760 {
									v769 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v770 = cat_w(v56, R([vdupq_n_u32(0); 1]));
									v772 = lo::<1, 2>(bsl_w(v759, { let w0 = l64(v769); let w1 = l64(v770); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v773 = add64(v769, splat64(63u64 as u64));
									v775 = add64(bsl_w(v759, { let w0 = l64(v773); let w1 = l64(v770); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v778 = lt64(v775, cat_w(v68, R([vdupq_n_u32(0); 1])));
									v779 = bic_r(v759, v778);
									v781 = bsl_r(v779, v68, (lo::<1, 2>(v775)));
									(v790, v791, v792, v793, v794) = (v759, v772, splat64(v25 as u64), splat64(v25 as u64), v320);
									'l62: loop {
										'b83: {
											v795 = any(&v790);
											if v795 {
												v803 = clt_r(v791, v781);
												v804 = and_r(v790, v803);
												v805 = any(&v804);
												if v805 {
													v809 = mul64(cat_w(v791, R([vdupq_n_u32(0); 1])), v770);
													v813 = lda_u64(add64(v756, cat_w(mul_r(splat(8u32 as u32), v791), R([vdupq_n_u32(0); 1]))), v804);
													v814 = v813;
													v816 = sub64(v814, v72);
													v818 = ge64(v809, add64(v769, splat64(64u64 as u64)));
													v822 = orr_r(v818, ge64(v769, add64(v809, v770)));
													v823 = and_r(v804, v822);
													v824 = bsl_w(v823, splat64(0u64 as u64), v792);
													v825 = bic_r(v804, v823);
													v827 = ge64(v809, v769);
													v828 = and_r(v825, v827);
													v829 = bic_r(v825, v827);
													v834 = bsl_w(v828, shlv64(v816, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v809, v769))), R([vdupq_n_u32(0); 1]))), splat(63))), v793);
													v839 = bsl_w(v829, shrv64(v816, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v769, v809))), R([vdupq_n_u32(0); 1]))), splat(63))), v834);
													v840 = bsl_w(v825, v839, v824);
													v842 = bsl_w(v804, orr_r(v794, v840), v794);
													v843 = bic_r(v804, v319);
													v844 = any(&v843);
													if v844 {
														v848 = bsl_r(v843, add_r(v791, splat(1u32 as u32)), v791);
														(v790, v791, v792, v793, v794) = (v843, v848, v840, v839, v842);
														continue 'l62;
													} else {
														v797 = v842;
														break 'b83;
													}
												} else {
													v797 = v794;
													break 'b83;
												}
											} else {
												v797 = v794;
												break 'b83;
											}
										}
										v798 = bic_r(v759, v319);
										v799 = bsl_w(v798, v797, v321);
										v800 = orr_r(v319, v798);
										(v784, v785, v786) = (v800, v797, v799);
										break 'b63;
									}
								} else {
									(v784, v785, v786) = (v319, v320, v321);
									break 'b63;
								}
							}
							v787 = bic_r(v747, v784);
							v788 = any(&v787);
							if v788 {
								v852 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v853 = cat_w(v64, R([vdupq_n_u32(0); 1]));
								v855 = lo::<1, 2>(bsl_w(v787, { let w0 = l64(v852); let w1 = l64(v853); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
								v856 = add64(v852, splat64(63u64 as u64));
								v858 = add64(bsl_w(v787, { let w0 = l64(v856); let w1 = l64(v853); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
								v861 = lt64(v858, cat_w(v60, R([vdupq_n_u32(0); 1])));
								v862 = bic_r(v787, v861);
								v864 = bsl_r(v862, v60, (lo::<1, 2>(v858)));
								(v867, v868, v869, v870, v871) = (v787, v855, splat64(v25 as u64), splat64(v25 as u64), v785);
								'l84: loop {
									'b100: {
										v872 = any(&v867);
										if v872 {
											v879 = clt_r(v868, v864);
											v880 = and_r(v867, v879);
											v881 = any(&v880);
											if v881 {
												v884 = i68f385d1ef7bfcba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v880, a0, a3, v868);
												v885 = v884;
												(v888, v889, v890) = (v880, splat(0u32 as u32), v68);
												'l107: loop {
													'b119: {
														v891 = any(&v888);
														if v891 {
															v926 = clt_r(v889, v890);
															v927 = and_r(v888, v926);
															v928 = any(&v927);
															if v928 {
																v932 = R(core::array::from_fn(|r| vshlq_u32(add_r(v889, v890).0[r], vdupq_n_s32(-1))));
																v936 = lda_u64(add64(v756, cat_w(mul_r(splat(8u32 as u32), v932), R([vdupq_n_u32(0); 1]))), v927);
																v939 = lt64s(v936, v885);
																v940 = and_r(v927, v939);
																v941 = bic_r(v927, v939);
																v943 = bsl_r(v940, add_r(v932, splat(1u32 as u32)), v889);
																v944 = bsl_r(v941, v932, v890);
																v945 = bic_r(v927, v784);
																(v888, v889, v890) = (v945, v943, v944);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v893 = bic_r(v880, v784);
													v895 = mul64(cat_w(v868, R([vdupq_n_u32(0); 1])), v853);
													v896 = cat_w(v889, R([vdupq_n_u32(0); 1]));
													v898 = ge64(v895, add64(v852, splat64(64u64 as u64)));
													v902 = orr_r(v898, ge64(v852, add64(v895, v853)));
													v903 = and_r(v893, v902);
													v904 = bsl_w(v903, splat64(0u64 as u64), v869);
													v905 = bic_r(v893, v903);
													v907 = ge64(v895, v852);
													v908 = and_r(v905, v907);
													v909 = bic_r(v905, v907);
													v914 = bsl_w(v908, shlv64(v896, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v895, v852))), R([vdupq_n_u32(0); 1]))), splat(63))), v870);
													v919 = bsl_w(v909, shrv64(v896, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v852, v895))), R([vdupq_n_u32(0); 1]))), splat(63))), v914);
													v920 = bsl_w(v905, v919, v904);
													v922 = bsl_w(v893, orr_r(v871, v920), v871);
													v923 = any(&v893);
													if v923 {
														v949 = bsl_r(v893, add_r(v868, splat(1u32 as u32)), v868);
														(v867, v868, v869, v870, v871) = (v893, v949, v920, v919, v922);
														continue 'l84;
													} else {
														v874 = v922;
														break 'b100;
													}
												}
											} else {
												v874 = v871;
												break 'b100;
											}
										} else {
											v874 = v871;
											break 'b100;
										}
									}
									v875 = bsl_w(v787, v874, v786);
									v876 = orr_r(v784, v787);
									(v763, v764) = (v876, v875);
									break 'b58;
								}
							} else {
								(v763, v764) = (v784, v786);
								break 'b58;
							}
						} else {
							(v763, v764) = (v319, v321);
							break 'b58;
						}
					}
					v765 = bic_r(v322, v763);
					v766 = bsl_w(v765, splat64(0u64 as u64), v764);
					v209 = v766;
					break 'b13;
				} else {
					v209 = v321;
					break 'b13;
				}
			} else {
				v209 = v233;
				break 'b13;
			}
		} else {
			v209 = v97;
			break 'b13;
		}
	}
	return v209;
}

/// `ix_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb85497e62937d98(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v25: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i28fe17a4f3566de3(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v0, a0, a3, v19, a6, splat(v28 as u32), a7);
	v31 = add_r(v25, mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(v19, mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words1(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `ix_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb970b350fa97914(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v23: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v7 = 0u32;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19, v20) = (v1, v10, splat(v7 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v26 = clt_r(v18, v15);
				v27 = and_r(v17, v26);
				v28 = any(&v27);
				if v28 {
					'b9: {
						v31 = cne_r(v18, a2);
						v32 = v31;
						v33 = and_r(v27, v32);
						v34 = any(&v33);
						if v34 {
							v37 = i6edb47acdcb74275(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v33, a0, v18, a2);
							v38 = bsl_r(v33, v37, v31);
							v41 = v38;
							break 'b9;
						} else {
							v41 = v31;
							break 'b9;
						}
					}
					v42 = v41;
					v43 = and_r(v27, v42);
					v44 = bic_r(v27, v42);
					v46 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, splat(1u32 as u32), v19));
					v48 = bsl_r(v27, add_r(v20, v46), v20);
					if v28 {
						v51 = bsl_r(v27, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v27, v51, v46, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebf13a793d796858(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 51712, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v17 as u32));
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v22 = (l64(v18)[first(&v2)] as u64);
		v24 = eq64(v18, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
			v29 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v22, v20);
			v33 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v37 = (((v16 as u64)) as *const u32).read_unaligned();
		v38 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v37 as u32));
		v39 = fla(cx.fp as u64 + 25088, 104);
		v41 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v42 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v41 as u32));
		v43 = fla(cx.fp as u64 + 32256, 64);
		cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v45 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v2);
		v48 = fla(cx.fp as u64 + 28416, 104);
		v49 = (l64(v42)[first(&v2)] as u64);
		v51 = eq64(v42, splat64(v49 as u64));
		v52 = bic_r(v2, v51);
		v53 = (l64(v9)[first(&v2)] as u64);
		v55 = eq64(v9, splat64(v53 as u64));
		v56 = bic_r(v2, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v42, v9, v47);
			v61 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v49, v53, v47);
			v65 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v2, 104);
	cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
	v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v72 = lda_u32(add64(v70, splat64(8u64 as u64)), v2);
	v74 = cne_r(v72, splat(0u32 as u32));
	v75 = bic_r(v2, v74);
	v76 = fla(cx.fp as u64 + 25164, 104);
	v77 = ld_u32(((cx.fp as u64 + 25164)) as *const u8, iota(0), 104);
	v78 = mul_r(splat(2u32 as u32), v77);
	v79 = fla(cx.fp as u64 + 25180, 104);
	v80 = ld_u32(((cx.fp as u64 + 25180)) as *const u8, iota(0), 104);
	return bsl_r(v75, mul_r(v78, v80), splat(0u32 as u32));
}

/// `wave_head_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec05a74bc8d4f823(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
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
	let mut v154: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	v7 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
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
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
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
									v154 = mul_r(v85, v153);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
									v164 = lda_u32(add64(v162, splat64(320u64 as u64)), v137);
									v165 = bsl_r(v137, v164, v87);
									v168 = v165;
									break 'b23;
								} else {
									v168 = v87;
									break 'b23;
								}
							}
							v169 = bsl_r(v150, splat(0u32 as u32), v168);
							v170 = (l64(v106)[first(&v96)] as u64);
							v171 = (words1(v169)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
							v173 = bic_r(v96, v59);
							v174 = any(&v173);
							if v174 {
								v177 = bsl_r(v173, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v173, v177, v135, v169);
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
		i7c362e682ba76f7e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_encruns`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec085b904a16ec11(cx: Cx) {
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
	if16e72b021f4c37c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec59f1c5f8a94c9f(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v34: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v45: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = add64(a0, splat64(176u64 as u64));
				v19 = lda_u64(v18, v2);
				v21 = eq64(v19, splat64(0u64 as u64));
				v22 = and_r(v2, v21);
				v23 = bic_r(v2, v21);
				if ((a1 == 0u32)) {
					v31 = lda_u64(add64(a0, splat64(264u64 as u64)), v22);
					v36 = v31;
					break 'b6;
				} else {
					v34 = lda_u64(add64(a0, splat64(272u64 as u64)), v22);
					v36 = v34;
					break 'b6;
				}
			}
			v37 = any(&v23);
			if v37 {
				v39 = lda_u64(v18, v23);
				v41 = lda_u32(add64(a0, splat64(296u64 as u64)), v23);
				v43 = lda_u64(add64(a0, splat64(288u64 as u64)), v23);
				v45 = (4u32.wrapping_mul(a1) as u64);
				v49 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v23, v39, v41, and_r((lo::<1, 2>(shr64(v43, (v45 as u32) % 64))), splat(15u32 as u32)));
				v50 = bsl_w(v23, v49, v36);
				v28 = v50;
				break 'b5;
			} else {
				v28 = v36;
				break 'b5;
			}
		} else {
			v26 = ic8b6506f32bccf19(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

