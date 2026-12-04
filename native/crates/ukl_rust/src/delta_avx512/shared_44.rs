//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ix_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6edb47acdcb74275(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v100: bool;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v143: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v117: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: u64;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v139: R<1>;
	'b5: {
		v0 = k;
		v19 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(256u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0 as u64)) as *const u64).read_unaligned();
		v32 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v35 = bsl_r(v0, { let w0 = words1(a1); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v36 = bsl_r(v0, { let w0 = words1(a2); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v38 = cne_r(v35, v36);
		v39 = and_r(v0, v38);
		v40 = clt_r(v35, v36);
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v45 = cge_r(v35, splat(v21 as u32));
				v46 = and_r(v41, v45);
				v47 = any(&v46);
				if v47 {
					v53 = i85c735d2cff0fb8f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v23, sub_r(v35, splat(v21 as u32)));
					v54 = a0.wrapping_add(40u64);
					v56 = ia06b81916d28b1bc(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v54, bsl_r(v46, { let w0 = words1(a1); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v53);
					v58 = ia06b81916d28b1bc(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v54, bsl_r(v46, { let w0 = words1(a2); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v53);
					v60 = ne64(v56, v58);
					v61 = bic_r(v46, v60);
					v63 = and_r(lt64s(v56, v58), splat(1));
					v68 = bsl_r(v46, cne_r(bsl_r(v61, and_r(clt_r(a1, a2), splat(1)), v63), R([vdupq_n_u32(0); 1])), v40);
					v69 = orr_r(v39, v46);
					(v72, v73) = (v69, v68);
					break 'b6;
				} else {
					(v72, v73) = (v39, v40);
					break 'b6;
				}
			}
			v74 = bic_r(v41, v72);
			v75 = any(&v74);
			if v75 {
				'b12: {
					v78 = cge_r(v35, splat(v25 as u32));
					v79 = and_r(v74, v78);
					v80 = any(&v79);
					if v80 {
						v84 = add_r(splat(v27 as u32), mul_r(v35, splat(120u32 as u32)));
						v85 = add_r(v84, splat(0u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v79, v85), 1);
						(v96, v97, v98, v99) = (v79, splat(0u32 as u32), v73, v72);
						'l11: loop {
							'b19: {
								v100 = any(&v96);
								if v100 {
									v110 = clt_r(v97, v88);
									v111 = and_r(v96, v110);
									v112 = any(&v111);
									if v112 {
										v117 = add64(add64(splat64(v29 as u64), cat_w(v84, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, cat_w(mul_r(splat(2u32 as u32), v97), R([vdupq_n_u32(0); 1]))), v111);
										v122 = v121;
										v123 = a0.wrapping_add(40u64);
										v125 = ia06b81916d28b1bc(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v111, v123, bsl_r(v111, { let w0 = words1(a1); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v122);
										v127 = ia06b81916d28b1bc(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v111, v123, bsl_r(v111, { let w0 = words1(a2); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v122);
										v129 = ne64(v125, v127);
										v130 = and_r(v111, v129);
										v132 = bsl_r(v130, lt64s(v125, v127), v98);
										v133 = orr_r(v99, v130);
										v134 = bic_r(v111, v133);
										v135 = any(&v134);
										if v135 {
											v139 = bsl_r(v134, add_r(v97, splat(1u32 as u32)), v97);
											(v96, v97, v98, v99) = (v134, v139, v132, v133);
											continue 'l11;
										} else {
											(v102, v103) = (v133, v132);
											break 'b19;
										}
									} else {
										(v102, v103) = (v99, v98);
										break 'b19;
									}
								} else {
									(v102, v103) = (v99, v98);
									break 'b19;
								}
							}
							v104 = bic_r(v79, v102);
							v106 = bsl_r(v104, clt_r(a1, a2), v103);
							v107 = orr_r(v102, v104);
							(v91, v92) = (v107, v106);
							break 'b12;
						}
					} else {
						(v91, v92) = (v72, v73);
						break 'b12;
					}
				}
				v93 = bic_r(v74, v91);
				v94 = any(&v93);
				if v94 {
					v143 = add_r(splat(v32 as u32), mul_r(splat(8u32 as u32), a1));
					v146 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v93, v143), 1);
					v148 = and_r((lo::<1, 2>(v146)), splat(v34 as u32));
					v150 = add_r(splat(v32 as u32), mul_r(splat(8u32 as u32), a2));
					v153 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v93, v150), 1);
					v155 = and_r((lo::<1, 2>(v153)), splat(v34 as u32));
					v157 = cne_r(v148, v155);
					v158 = and_r(v93, v157);
					v160 = bsl_r(v158, clt_r(v148, v155), v92);
					v161 = orr_r(v91, v158);
					v162 = bic_r(v93, v161);
					v164 = bsl_r(v162, clt_r(a1, a2), v160);
					v50 = v164;
					break 'b5;
				} else {
					v50 = v92;
					break 'b5;
				}
			} else {
				v50 = v73;
				break 'b5;
			}
		} else {
			v50 = v40;
			break 'b5;
		}
	}
	return v50;
}

/// `enc_pick`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6eea2dee996d6f61(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v4: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	v4 = k;
	v13 = fla(cx.fp as u64 + 0, 248);
	cpy(at((cx.fp as u64 + 0), iota(0), 248), l64(a0), &v4, 248);
	v15 = fla(cx.fp as u64 + 88, 248);
	v16 = cne_r(ld_u8(((cx.fp as u64 + 88)) as *const u8, iota(0), 248), R([vdupq_n_u32(0); 1]));
	v17 = v16;
	v18 = and_r(v4, v17);
	v19 = add64(v13, splat64(96u64 as u64));
	v20 = fla(cx.fp as u64 + 12800, 64);
	cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 0).wrapping_add(96u64), iota(0), 248), &v18, 64);
	v22 = bic_r(v4, v18);
	v23 = any(&v22);
	if v23 {
		'b5: {
			v25 = fla(cx.fp as u64 + 7936, 64);
			v26 = fla(cx.fp as u64 + 84, 248);
			v27 = ld_u32(((cx.fp as u64 + 84)) as *const u8, iota(0), 248);
			v28 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 248);
			v29 = fla(cx.fp as u64 + 15360, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v31 = fla(cx.fp as u64 + 15364, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15364)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v33 = fla(cx.fp as u64 + 15368, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15368)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v35 = fla(cx.fp as u64 + 15372, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15372)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v37 = fla(cx.fp as u64 + 15376, 64);
			{ let i = words1(iota(0)); stj_u32(v22, v27, |j| (((cx.fp as u64 + 15376)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v39 = fla(cx.fp as u64 + 15384, 64);
			{ let i = words1(iota(0)); stj_u64(v22, v28, |j| (((cx.fp as u64 + 15384)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v41 = fla(cx.fp as u64 + 15392, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15392)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 15400, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15400)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 15408, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64(1u64 as u64), |j| (((cx.fp as u64 + 15408)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v47 = fla(cx.fp as u64 + 15416, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15416)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v49 = fla(cx.fp as u64 + 17408, 64);
			cpy(at((cx.fp as u64 + 17408), iota(0), 64), at((cx.fp as u64 + 15360), iota(0), 64), &v22, 64);
			v51 = fla(cx.fp as u64 + 9984, 64);
			cpy(at((cx.fp as u64 + 9984), iota(0), 64), at((cx.fp as u64 + 17408), iota(0), 64), &v22, 64);
			cpy(at((cx.fp as u64 + 7936), iota(0), 64), at((cx.fp as u64 + 9984), iota(0), 64), &v22, 64);
			v54 = fla(cx.fp as u64 + 200, 248);
			v55 = ld_u64(((cx.fp as u64 + 200)) as *const u8, iota(0), 248);
			v56 = fla(cx.fp as u64 + 208, 248);
			v57 = ld_u64(((cx.fp as u64 + 208)) as *const u8, iota(0), 248);
			v58 = add64(v55, v57);
			v59 = fla(cx.fp as u64 + 216, 248);
			v60 = ld_u64(((cx.fp as u64 + 216)) as *const u8, iota(0), 248);
			v61 = fla(cx.fp as u64 + 224, 248);
			v62 = ld_u64(((cx.fp as u64 + 224)) as *const u8, iota(0), 248);
			v63 = add64(v60, v62);
			v64 = fla(cx.fp as u64 + 192, 248);
			v65 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
			v67 = lt64(v58, v65);
			v68 = bic_r(v22, v67);
			v69 = bsl_w(v68, v65, v58);
			v70 = fla(cx.fp as u64 + 232, 248);
			v71 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
			v73 = lt64(v71, v69);
			v74 = and_r(v22, v73);
			v75 = bic_r(v22, v73);
			v76 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
			v77 = bsl_w(v75, v69, v76);
			v78 = fla(cx.fp as u64 + 240, 248);
			v79 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
			v80 = eq64(v79, v63);
			v81 = v80;
			v82 = and_r(v22, v81);
			v83 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
			v86 = and_r(v80, lt64(v83, v77));
			v87 = and_r(v22, v86);
			v88 = any(&v87);
			if v88 {
				{ let i = words1(iota(0)); stj_u32(v87, splat(4u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v92 = fla(cx.fp as u64 + 7940, 64);
				v93 = fla(cx.fp as u64 + 168, 248);
				v94 = ld_u32(((cx.fp as u64 + 168)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u32(v87, v94, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v96 = fla(cx.fp as u64 + 7944, 64);
				v97 = fla(cx.fp as u64 + 172, 248);
				v98 = ld_u32(((cx.fp as u64 + 172)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u32(v87, v98, |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v100 = fla(cx.fp as u64 + 7948, 64);
				v101 = ld_u32(((cx.fp as u64 + 84)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u32(v87, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v101, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v106 = fla(cx.fp as u64 + 7984, 64);
				v107 = ld_u64(((cx.fp as u64 + 216)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u64(v87, v107, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v109 = fla(cx.fp as u64 + 7992, 64);
				v110 = ld_u64(((cx.fp as u64 + 224)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u64(v87, v110, |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v87, 64);
				v113 = orr_r(v18, v87);
				v116 = v113;
				break 'b5;
			} else {
				v116 = v18;
				break 'b5;
			}
		}
		v117 = bic_r(v22, v116);
		v118 = any(&v117);
		if v118 {
			'b10: {
				v120 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
				v122 = eq64(v120, v58);
				v123 = and_r(v117, v122);
				v124 = any(&v123);
				if v124 {
					{ let i = words1(iota(0)); stj_u32(v123, splat(2u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v128 = fla(cx.fp as u64 + 7940, 64);
					v129 = fla(cx.fp as u64 + 160, 248);
					v130 = ld_u32(((cx.fp as u64 + 160)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v123, v130, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v132 = fla(cx.fp as u64 + 7944, 64);
					v133 = fla(cx.fp as u64 + 164, 248);
					v134 = ld_u32(((cx.fp as u64 + 164)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v123, v134, |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v136 = fla(cx.fp as u64 + 7948, 64);
					v137 = fla(cx.fp as u64 + 80, 248);
					v138 = ld_u32(((cx.fp as u64 + 80)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v123, v138, |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v140 = fla(cx.fp as u64 + 7984, 64);
					v141 = ld_u64(((cx.fp as u64 + 200)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u64(v123, v141, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v143 = fla(cx.fp as u64 + 7992, 64);
					v144 = ld_u64(((cx.fp as u64 + 208)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u64(v123, v144, |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v123, 64);
					v147 = orr_r(v116, v123);
					v150 = v147;
					break 'b10;
				} else {
					v150 = v116;
					break 'b10;
				}
			}
			v151 = bic_r(v117, v150);
			v152 = any(&v151);
			if v152 {
				'b15: {
					v154 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
					v155 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
					v156 = eq64(v154, v155);
					v157 = v156;
					v158 = and_r(v151, v157);
					v159 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
					v160 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
					v163 = and_r(v156, lt64(v159, v160));
					v164 = and_r(v151, v163);
					v165 = any(&v164);
					if v165 {
						{ let i = words1(iota(0)); stj_u32(v164, splat(3u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v169 = fla(cx.fp as u64 + 7940, 64);
						v170 = fla(cx.fp as u64 + 176, 248);
						v171 = ld_u32(((cx.fp as u64 + 176)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u32(v164, v171, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v173 = fla(cx.fp as u64 + 7960, 64);
						v174 = fla(cx.fp as u64 + 24, 248);
						v175 = ld_u64(((cx.fp as u64 + 24)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v175, |j| (((cx.fp as u64 + 7960)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v177 = fla(cx.fp as u64 + 7968, 64);
						v178 = fla(cx.fp as u64 + 32, 248);
						v179 = ld_u64(((cx.fp as u64 + 32)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v179, |j| (((cx.fp as u64 + 7968)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v181 = fla(cx.fp as u64 + 7976, 64);
						v182 = fla(cx.fp as u64 + 184, 248);
						v183 = ld_u64(((cx.fp as u64 + 184)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v183, |j| (((cx.fp as u64 + 7976)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v185 = fla(cx.fp as u64 + 7984, 64);
						v186 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v186, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v164, 64);
						v189 = orr_r(v150, v164);
						v192 = v189;
						break 'b15;
					} else {
						v192 = v150;
						break 'b15;
					}
				}
				v193 = bic_r(v151, v192);
				v194 = any(&v193);
				if v194 {
					{ let i = words1(iota(0)); stj_u32(v193, splat(1u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v197 = fla(cx.fp as u64 + 7940, 64);
					v198 = fla(cx.fp as u64 + 160, 248);
					v199 = ld_u32(((cx.fp as u64 + 160)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v193, v199, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v201 = fla(cx.fp as u64 + 7984, 64);
					v202 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u64(v193, v202, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v193, 64);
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
		return ;
	}
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ef5fbf08fa9b300(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v38: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v162: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v164: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v165: R<1>;
	let mut v119: bool;
	let mut v132: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v196: bool;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v129: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v240: R<2>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v276: R<2>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v283: bool;
	let mut v298: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v294: R<1>;
	'b4: {
		v4 = k;
		v12 = 0u32;
		v14 = 0i64;
		v27 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = ceq_r(a5, splat(4294967295u32 as u32));
		v32 = and_r(v4, v31);
		v33 = bic_r(v4, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42, v43, v44, v45, v46, v47, v48) = (v33, splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v49 = any(&v40);
					if v49 {
						v57 = add_r(a1, splat(8u32 as u32));
						v60 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v40, v57), 1);
						v61 = bsl_r(v40, v60, v42);
						v62 = clt_r(v41, v61);
						v65 = and_r(v62, clt_r(v43, splat(2u32 as u32)));
						v66 = and_r(v40, v65);
						v67 = any(&v66);
						if v67 {
							'b14: {
								v70 = iab615aa08b383605(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v66, v29, a2, v41);
								v71 = ceq_r(v70, splat(4294967295u32 as u32));
								v72 = v71;
								v73 = bic_r(v66, v72);
								v74 = any(&v73);
								if v74 {
									v81 = bsl_r(v73, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v41)))), v44);
									v84 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v73, v81), 1);
									v86 = bsl_r(v73, cne_r(v84, splat(1u32 as u32)), v71);
									(v89, v90) = (v86, v81);
									break 'b14;
								} else {
									(v89, v90) = (v71, v44);
									break 'b14;
								}
							}
							'b22: {
								v91 = v89;
								v92 = and_r(v66, v91);
								v93 = bic_r(v66, v92);
								v94 = bic_r(v93, v32);
								v95 = any(&v94);
								if v95 {
									'b26: {
										v98 = ceq_r(v43, splat(0u32 as u32));
										v99 = and_r(v94, v98);
										v100 = bic_r(v94, v98);
										v101 = any(&v99);
										if v101 {
											v112 = bsl_r(v99, v70, v45);
											v113 = i49ee960db9c5628c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v99, a0, v29, a2, a3, a4, v41);
											v114 = bsl_w(v99, v113, v46);
											(v117, v118) = (v112, v114);
											break 'b26;
										} else {
											(v117, v118) = (v45, v46);
											break 'b26;
										}
									}
									'b35: {
										v119 = any(&v100);
										if v119 {
											v121 = bsl_r(v100, v70, v47);
											v122 = i49ee960db9c5628c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v100, a0, v29, a2, a3, a4, v41);
											v123 = bsl_w(v100, v122, v48);
											(v126, v127) = (v121, v123);
											break 'b35;
										} else {
											(v126, v127) = (v47, v48);
											break 'b35;
										}
									}
									v129 = bsl_r(v94, add_r(v43, splat(1u32 as u32)), v43);
									(v104, v105, v106, v107, v108) = (v129, v117, v118, v126, v127);
									break 'b22;
								} else {
									(v104, v105, v106, v107, v108) = (v43, v45, v46, v47, v48);
									break 'b22;
								}
							}
							v109 = bic_r(v66, v32);
							v110 = any(&v109);
							if v110 {
								v132 = bsl_r(v109, add_r(v41, splat(1u32 as u32)), v41);
								(v40, v41, v42, v43, v44, v45, v46, v47, v48) = (v109, v132, v61, v104, v90, v105, v106, v107, v108);
								continue 'l3;
							} else {
								(v51, v52, v53, v54, v55) = (v104, v105, v107, v106, v108);
								break 'b9;
							}
						} else {
							(v51, v52, v53, v54, v55) = (v43, v45, v47, v46, v48);
							break 'b9;
						}
					} else {
						(v51, v52, v53, v54, v55) = (v43, v45, v47, v46, v48);
						break 'b9;
					}
				}
				if v34 {
					v135 = fla(cx.fp as u64 + 10752, 352);
					v136 = fla(cx.fp as u64 + 22016, 352);
					i96ffa2f04516754e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v33, a0, a5);
					v138 = fla(cx.fp as u64 + 52736, 352);
					cpy(at((cx.fp as u64 + 22016), iota(0), 352), at((cx.fp as u64 + 52736), iota(0), 352), &v33, 352);
					cpy(at((cx.fp as u64 + 10752), iota(0), 352), at((cx.fp as u64 + 22016), iota(0), 352), &v33, 352);
					v141 = fla(cx.fp as u64 + 11052, 352);
					{ let i = words1(iota(0)); stj_u32(v33, v51, |j| (((cx.fp as u64 + 11052)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v143 = fla(cx.fp as u64 + 11032, 352);
					v144 = cat_w(v52, R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u64(v33, orr_r(v144, shl64(cat_w(v53, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 11032)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v149 = fla(cx.fp as u64 + 11016, 352);
					{ let i = words1(iota(0)); stj_u64(v33, v54, |j| (((cx.fp as u64 + 11016)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v151 = fla(cx.fp as u64 + 11024, 352);
					{ let i = words1(iota(0)); stj_u64(v33, v55, |j| (((cx.fp as u64 + 11024)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v153 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v33, v135);
					(v156, v157, v158, v159, v160, v161) = (v33, v153, splat(4294967295u32 as u32), splat(v12 as u32), splat(v12 as u32), splat64(v14 as u64));
					'l15: loop {
						'b25: {
							v162 = any(&v156);
							if v162 {
								v168 = cne_r(v157, splat(4294967295u32 as u32));
								v169 = and_r(v156, v168);
								v170 = any(&v169);
								if v170 {
									'b34: {
										v174 = cge_r(v157, v158);
										v175 = and_r(v169, v174);
										v176 = bic_r(v169, v175);
										v177 = bic_r(v176, v32);
										v178 = any(&v177);
										if v178 {
											(v190, v191, v192, v193, v194, v195) = (v177, splat(0u32 as u32), v159, splat(if true { u32::MAX } else { 0 }), v160, v161);
											'l33: loop {
												'b42: {
													v196 = any(&v190);
													if v196 {
														v206 = add_r(a1, splat(8u32 as u32));
														v209 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v190, v206), 1);
														v210 = bsl_r(v190, v209, v192);
														v213 = and_r(clt_r(v191, v210), v193);
														v214 = and_r(v190, v213);
														v215 = any(&v214);
														if v215 {
															'b45: {
																v222 = bsl_r(v214, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v191)))), v194);
																v225 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v214, v222), 1);
																v227 = ceq_r(v225, splat(3u32 as u32));
																v228 = and_r(v214, v227);
																v229 = bic_r(v214, v227);
																v230 = any(&v228);
																if v230 {
																	v233 = i49ee960db9c5628c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v228, a0, v29, a2, a5, v157, v191);
																	v234 = add_r(v222, splat(4u32 as u32));
																	v237 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v228, v234), 1);
																	v240 = i49ee960db9c5628c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v228, a0, v29, a2, a5, v157, and_r(R(core::array::from_fn(|r| vshlq_u32(v237.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v242 = bsl_r(v228, eq64(v233, v240), v193);
																	v245 = v242;
																	break 'b45;
																} else {
																	v245 = v193;
																	break 'b45;
																}
															}
															'b50: {
																v246 = any(&v229);
																if v246 {
																	'b51: {
																		v248 = ceq_r(v225, splat(4u32 as u32));
																		v251 = orr_r(v248, ceq_r(v225, splat(5u32 as u32)));
																		v252 = and_r(v229, v251);
																		v253 = bic_r(v229, v251);
																		v254 = any(&v252);
																		if v254 {
																			v262 = i49ee960db9c5628c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v252, a0, v29, a2, a5, v157, v191);
																			v263 = add_r(v222, splat(8u32 as u32));
																			v266 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v252, v263), 1);
																			v267 = cat_w(v266, R([vdupq_n_u32(0); 1]));
																			v268 = add_r(v222, splat(12u32 as u32));
																			v271 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v252, v268), 1);
																			v276 = bsl_w(v252, orr_r(v267, shl64(cat_w(v271, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v195);
																			v278 = bsl_r(v252, eq64(v262, v276), v245);
																			(v281, v282) = (v278, v276);
																			break 'b51;
																		} else {
																			(v281, v282) = (v245, v195);
																			break 'b51;
																		}
																	}
																	v283 = any(&v253);
																	if v283 {
																		v286 = ceq_r(v225, splat(1u32 as u32));
																		v287 = and_r(v253, v286);
																		v288 = any(&v287);
																		if v288 {
																			v291 = i49ee960db9c5628c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v287, a0, v29, a2, a5, v157, v191);
																			v292 = i49ee960db9c5628c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v287, a0, v29, a2, a3, a4, v191);
																			v294 = bsl_r(v287, eq64(v291, v292), v281);
																			(v257, v258) = (v294, v282);
																			break 'b50;
																		} else {
																			(v257, v258) = (v281, v282);
																			break 'b50;
																		}
																	} else {
																		(v257, v258) = (v281, v282);
																		break 'b50;
																	}
																} else {
																	(v257, v258) = (v245, v195);
																	break 'b50;
																}
															}
															v259 = bic_r(v214, v32);
															v260 = any(&v259);
															if v260 {
																v298 = bsl_r(v259, add_r(v191, splat(1u32 as u32)), v191);
																(v190, v191, v192, v193, v194, v195) = (v259, v298, v210, v257, v222, v258);
																continue 'l33;
															} else {
																(v198, v199, v200, v201) = (v257, v210, v222, v258);
																break 'b42;
															}
														} else {
															(v198, v199, v200, v201) = (v193, v210, v194, v195);
															break 'b42;
														}
													} else {
														(v198, v199, v200, v201) = (v193, v192, v194, v195);
														break 'b42;
													}
												}
												v202 = v198;
												v203 = and_r(v177, v202);
												v204 = bsl_r(v203, v157, v158);
												(v183, v184, v185, v186) = (v204, v199, v200, v201);
												break 'b34;
											}
										} else {
											(v183, v184, v185, v186) = (v158, v159, v160, v161);
											break 'b34;
										}
									}
									v187 = bic_r(v169, v32);
									v188 = any(&v187);
									if v188 {
										v301 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v187, v135);
										v302 = bsl_r(v187, v301, v157);
										(v156, v157, v158, v159, v160, v161) = (v187, v302, v183, v184, v185, v186);
										continue 'l15;
									} else {
										v164 = v183;
										break 'b25;
									}
								} else {
									v164 = v158;
									break 'b25;
								}
							} else {
								v164 = v158;
								break 'b25;
							}
						}
						v165 = bsl_r(v33, v164, splat(4294967295u32 as u32));
						v38 = v165;
						break 'b4;
					}
				} else {
					v38 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v38;
}

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f02dd128cc8963e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v122: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v137: u32;
	let mut v141: R<1>;
	let mut v149: u32;
	let mut v144: u32;
	let mut v151: u32;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v156: R<2>;
	let mut v157: u32;
	let mut v158: R<2>;
	let mut v162: R<1>;
	let mut v165: u64;
	let mut v166: u32;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u64;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v193: u32;
	let mut v197: R<1>;
	let mut v179: u32;
	let mut v205: u32;
	let mut v200: u32;
	let mut v207: u32;
	let mut v208: R<2>;
	let mut v209: u32;
	let mut v212: R<2>;
	let mut v213: u32;
	let mut v214: R<2>;
	let mut v218: R<1>;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: R<2>;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: u64;
	let mut v230: u64;
	let mut v243: u64;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v247: R<1>;
	let mut v249: u32;
	let mut v253: R<1>;
	let mut v235: u32;
	let mut v261: u32;
	let mut v256: u32;
	let mut v263: u32;
	let mut v264: R<2>;
	let mut v265: u32;
	let mut v268: R<2>;
	let mut v269: u32;
	let mut v270: R<2>;
	let mut v274: R<1>;
	let mut v277: u64;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v280: u64;
	let mut v281: u32;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: u64;
	let mut v286: u64;
	let mut v299: u64;
	let mut v300: u32;
	let mut v301: R<2>;
	let mut v303: R<1>;
	let mut v305: u32;
	let mut v309: R<1>;
	let mut v291: u32;
	let mut v317: u32;
	let mut v312: u32;
	let mut v319: u32;
	let mut v320: R<2>;
	let mut v321: u32;
	let mut v324: R<2>;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v330: R<1>;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: R<2>;
	let mut v336: u64;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v340: R<2>;
	let mut v341: u64;
	let mut v342: u64;
	let mut v355: u64;
	let mut v356: u32;
	let mut v357: R<2>;
	let mut v359: R<1>;
	let mut v361: u32;
	let mut v365: R<1>;
	let mut v347: u32;
	let mut v373: u32;
	let mut v368: u32;
	let mut v375: u32;
	let mut v376: R<2>;
	let mut v377: u32;
	let mut v380: R<2>;
	let mut v381: u32;
	let mut v382: R<2>;
	let mut v386: R<1>;
	let mut v389: u64;
	let mut v390: u32;
	let mut v391: R<2>;
	let mut v392: u64;
	let mut v393: u32;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: u64;
	let mut v398: u64;
	let mut v411: u64;
	let mut v412: u32;
	let mut v413: R<2>;
	let mut v415: R<1>;
	let mut v417: u32;
	let mut v421: R<1>;
	let mut v403: u32;
	let mut v429: u32;
	let mut v424: u32;
	let mut v431: u32;
	let mut v432: R<2>;
	let mut v433: u32;
	let mut v436: R<2>;
	let mut v437: u32;
	let mut v438: R<2>;
	let mut v442: R<1>;
	let mut v445: u64;
	let mut v446: u32;
	let mut v447: R<2>;
	let mut v448: u64;
	let mut v449: u32;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v453: u64;
	let mut v454: u64;
	let mut v467: u64;
	let mut v468: u32;
	let mut v469: R<2>;
	let mut v471: R<1>;
	let mut v473: u32;
	let mut v477: R<1>;
	let mut v459: u32;
	let mut v485: u32;
	let mut v480: u32;
	let mut v487: u32;
	let mut v488: R<2>;
	let mut v489: u32;
	let mut v492: R<2>;
	let mut v493: u32;
	let mut v494: R<2>;
	let mut v498: R<1>;
	let mut v501: u64;
	let mut v502: u32;
	let mut v503: R<2>;
	let mut v504: u64;
	let mut v505: u32;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: u64;
	let mut v510: u64;
	let mut v523: u64;
	let mut v524: u32;
	let mut v525: R<2>;
	let mut v527: R<1>;
	let mut v529: u32;
	let mut v533: R<1>;
	let mut v515: u32;
	let mut v536: u32;
	let mut v538: u32;
	let mut v539: R<2>;
	let mut v540: u32;
	let mut v543: R<2>;
	let mut v544: u32;
	let mut v545: R<2>;
	let mut v549: R<1>;
	let mut v552: u64;
	let mut v553: u32;
	let mut v554: R<2>;
	let mut v555: u64;
	let mut v556: u32;
	let mut v557: R<2>;
	let mut v559: R<2>;
	let mut v560: u64;
	let mut v561: u64;
	let mut v566: u32;
	v11 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64 + 7936);
	v66 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64 + 37888);
	{ let f = [(v68 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v66 as u64) as *mut u8, 176); }
	{ let f = [(v66 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v65 as u64) as *mut u8, 176); }
	v71 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v11, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v11, v110);
		v112 = bic_r(v11, v111);
		v113 = any(&v112);
		if v113 {
			'b15: {
				v124 = v82.wrapping_add(16u64);
				v125 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v125.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v131 = v79.wrapping_add(0u64);
						v132 = (((v131 as u64)) as *const u32).read_unaligned();
						v133 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v132 as u32));
						v135 = lda_u32(add64(v133, splat64(324u64 as u64)), v112);
						v137 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v141 = add_r(v135, splat(128u32.wrapping_mul(v137.wrapping_mul(8u32).wrapping_add(0u32)) as u32));
						if v113 {
							v149 = 0u32;
							'l16: loop {
								v151 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v152 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v151 as u32));
								v153 = 4u32.wrapping_mul(v149);
								v156 = add64(v152, splat64(((344u32.wrapping_add(v153) as u64)) as u64));
								v157 = (((v131 as u64)) as *const u32).read_unaligned();
								v158 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v157 as u32));
								v162 = lda_u32(add64(v158, cat_w(add_r(v141, splat(v153 as u32)), R([vdupq_n_u32(0); 1]))), v112);
								sta_u32(v156, v112, v162);
								if v113 {
									v179 = v149.wrapping_add(1u32);
									if v113 {
										if ((v179 < 32u32)) {
											v149 = v179;
											continue 'l16;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					}
					v165 = v79.wrapping_add(8u64);
					v166 = (((v165 as u64)) as *const u32).read_unaligned();
					v167 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v166 as u32));
					v168 = (((v65 as u64)) as *const u64).read_unaligned();
					v169 = (((v165 as u64)) as *const u32).read_unaligned();
					v170 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v168, splat(v169 as u32));
					v172 = lda_u64(add64(v170, splat64(24u64 as u64)), v112);
					v173 = (l64(v167)[first(&v112)] as u64);
					v174 = (l64(v172)[first(&v112)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v173, v174);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v144 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v144.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v187 = v79.wrapping_add(0u64);
						v188 = (((v187 as u64)) as *const u32).read_unaligned();
						v189 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v188 as u32));
						v191 = lda_u32(add64(v189, splat64(324u64 as u64)), v112);
						v193 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v197 = add_r(v191, splat(128u32.wrapping_mul(v193.wrapping_mul(8u32).wrapping_add(1u32)) as u32));
						if v113 {
							v205 = 0u32;
							'l27: loop {
								v207 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v208 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v207 as u32));
								v209 = 4u32.wrapping_mul(v205);
								v212 = add64(v208, splat64(((344u32.wrapping_add(v209) as u64)) as u64));
								v213 = (((v187 as u64)) as *const u32).read_unaligned();
								v214 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v213 as u32));
								v218 = lda_u32(add64(v214, cat_w(add_r(v197, splat(v209 as u32)), R([vdupq_n_u32(0); 1]))), v112);
								sta_u32(v212, v112, v218);
								if v113 {
									v235 = v205.wrapping_add(1u32);
									if v113 {
										if ((v235 < 32u32)) {
											v205 = v235;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					v221 = v79.wrapping_add(12u64);
					v222 = (((v221 as u64)) as *const u32).read_unaligned();
					v223 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v222 as u32));
					v224 = (((v65 as u64)) as *const u64).read_unaligned();
					v225 = (((v221 as u64)) as *const u32).read_unaligned();
					v226 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v224, splat(v225 as u32));
					v228 = lda_u64(add64(v226, splat64(24u64 as u64)), v112);
					v229 = (l64(v223)[first(&v112)] as u64);
					v230 = (l64(v228)[first(&v112)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v229, v230);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v200 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v200.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v243 = v79.wrapping_add(0u64);
						v244 = (((v243 as u64)) as *const u32).read_unaligned();
						v245 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v244 as u32));
						v247 = lda_u32(add64(v245, splat64(324u64 as u64)), v112);
						v249 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v253 = add_r(v247, splat(128u32.wrapping_mul(v249.wrapping_mul(8u32).wrapping_add(2u32)) as u32));
						if v113 {
							v261 = 0u32;
							'l40: loop {
								v263 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v264 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v263 as u32));
								v265 = 4u32.wrapping_mul(v261);
								v268 = add64(v264, splat64(((344u32.wrapping_add(v265) as u64)) as u64));
								v269 = (((v243 as u64)) as *const u32).read_unaligned();
								v270 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v269 as u32));
								v274 = lda_u32(add64(v270, cat_w(add_r(v253, splat(v265 as u32)), R([vdupq_n_u32(0); 1]))), v112);
								sta_u32(v268, v112, v274);
								if v113 {
									v291 = v261.wrapping_add(1u32);
									if v113 {
										if ((v291 < 32u32)) {
											v261 = v291;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					v277 = v79.wrapping_add(16u64);
					v278 = (((v277 as u64)) as *const u32).read_unaligned();
					v279 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v278 as u32));
					v280 = (((v65 as u64)) as *const u64).read_unaligned();
					v281 = (((v277 as u64)) as *const u32).read_unaligned();
					v282 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v280, splat(v281 as u32));
					v284 = lda_u64(add64(v282, splat64(24u64 as u64)), v112);
					v285 = (l64(v279)[first(&v112)] as u64);
					v286 = (l64(v284)[first(&v112)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v285, v286);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v256 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v256.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v299 = v79.wrapping_add(0u64);
						v300 = (((v299 as u64)) as *const u32).read_unaligned();
						v301 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v300 as u32));
						v303 = lda_u32(add64(v301, splat64(324u64 as u64)), v112);
						v305 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v309 = add_r(v303, splat(128u32.wrapping_mul(v305.wrapping_mul(8u32).wrapping_add(3u32)) as u32));
						if v113 {
							v317 = 0u32;
							'l53: loop {
								v319 = (((v79.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v320 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v319 as u32));
								v321 = 4u32.wrapping_mul(v317);
								v324 = add64(v320, splat64(((344u32.wrapping_add(v321) as u64)) as u64));
								v325 = (((v299 as u64)) as *const u32).read_unaligned();
								v326 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v325 as u32));
								v330 = lda_u32(add64(v326, cat_w(add_r(v309, splat(v321 as u32)), R([vdupq_n_u32(0); 1]))), v112);
								sta_u32(v324, v112, v330);
								if v113 {
									v347 = v317.wrapping_add(1u32);
									if v113 {
										if ((v347 < 32u32)) {
											v317 = v347;
											continue 'l53;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					}
					v333 = v79.wrapping_add(20u64);
					v334 = (((v333 as u64)) as *const u32).read_unaligned();
					v335 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v334 as u32));
					v336 = (((v65 as u64)) as *const u64).read_unaligned();
					v337 = (((v333 as u64)) as *const u32).read_unaligned();
					v338 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v336, splat(v337 as u32));
					v340 = lda_u64(add64(v338, splat64(24u64 as u64)), v112);
					v341 = (l64(v335)[first(&v112)] as u64);
					v342 = (l64(v340)[first(&v112)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v341, v342);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v312 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v312.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v355 = v79.wrapping_add(0u64);
						v356 = (((v355 as u64)) as *const u32).read_unaligned();
						v357 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v356 as u32));
						v359 = lda_u32(add64(v357, splat64(324u64 as u64)), v112);
						v361 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v365 = add_r(v359, splat(128u32.wrapping_mul(v361.wrapping_mul(8u32).wrapping_add(4u32)) as u32));
						if v113 {
							v373 = 0u32;
							'l66: loop {
								v375 = (((v79.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v376 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v375 as u32));
								v377 = 4u32.wrapping_mul(v373);
								v380 = add64(v376, splat64(((344u32.wrapping_add(v377) as u64)) as u64));
								v381 = (((v355 as u64)) as *const u32).read_unaligned();
								v382 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v381 as u32));
								v386 = lda_u32(add64(v382, cat_w(add_r(v365, splat(v377 as u32)), R([vdupq_n_u32(0); 1]))), v112);
								sta_u32(v380, v112, v386);
								if v113 {
									v403 = v373.wrapping_add(1u32);
									if v113 {
										if ((v403 < 32u32)) {
											v373 = v403;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v389 = v79.wrapping_add(24u64);
					v390 = (((v389 as u64)) as *const u32).read_unaligned();
					v391 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v390 as u32));
					v392 = (((v65 as u64)) as *const u64).read_unaligned();
					v393 = (((v389 as u64)) as *const u32).read_unaligned();
					v394 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v392, splat(v393 as u32));
					v396 = lda_u64(add64(v394, splat64(24u64 as u64)), v112);
					v397 = (l64(v391)[first(&v112)] as u64);
					v398 = (l64(v396)[first(&v112)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v397, v398);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v368 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v368.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v411 = v79.wrapping_add(0u64);
						v412 = (((v411 as u64)) as *const u32).read_unaligned();
						v413 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v412 as u32));
						v415 = lda_u32(add64(v413, splat64(324u64 as u64)), v112);
						v417 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v421 = add_r(v415, splat(128u32.wrapping_mul(v417.wrapping_mul(8u32).wrapping_add(5u32)) as u32));
						if v113 {
							v429 = 0u32;
							'l79: loop {
								v431 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v432 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v431 as u32));
								v433 = 4u32.wrapping_mul(v429);
								v436 = add64(v432, splat64(((344u32.wrapping_add(v433) as u64)) as u64));
								v437 = (((v411 as u64)) as *const u32).read_unaligned();
								v438 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v437 as u32));
								v442 = lda_u32(add64(v438, cat_w(add_r(v421, splat(v433 as u32)), R([vdupq_n_u32(0); 1]))), v112);
								sta_u32(v436, v112, v442);
								if v113 {
									v459 = v429.wrapping_add(1u32);
									if v113 {
										if ((v459 < 32u32)) {
											v429 = v459;
											continue 'l79;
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
						} else {
							break 'b80;
						}
					}
					v445 = v79.wrapping_add(28u64);
					v446 = (((v445 as u64)) as *const u32).read_unaligned();
					v447 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v446 as u32));
					v448 = (((v65 as u64)) as *const u64).read_unaligned();
					v449 = (((v445 as u64)) as *const u32).read_unaligned();
					v450 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v448, splat(v449 as u32));
					v452 = lda_u64(add64(v450, splat64(24u64 as u64)), v112);
					v453 = (l64(v447)[first(&v112)] as u64);
					v454 = (l64(v452)[first(&v112)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v453, v454);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v424 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v424.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v467 = v79.wrapping_add(0u64);
						v468 = (((v467 as u64)) as *const u32).read_unaligned();
						v469 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v468 as u32));
						v471 = lda_u32(add64(v469, splat64(324u64 as u64)), v112);
						v473 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v477 = add_r(v471, splat(128u32.wrapping_mul(v473.wrapping_mul(8u32).wrapping_add(6u32)) as u32));
						if v113 {
							v485 = 0u32;
							'l92: loop {
								v487 = (((v79.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v488 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v487 as u32));
								v489 = 4u32.wrapping_mul(v485);
								v492 = add64(v488, splat64(((344u32.wrapping_add(v489) as u64)) as u64));
								v493 = (((v467 as u64)) as *const u32).read_unaligned();
								v494 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v493 as u32));
								v498 = lda_u32(add64(v494, cat_w(add_r(v477, splat(v489 as u32)), R([vdupq_n_u32(0); 1]))), v112);
								sta_u32(v492, v112, v498);
								if v113 {
									v515 = v485.wrapping_add(1u32);
									if v113 {
										if ((v515 < 32u32)) {
											v485 = v515;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v501 = v79.wrapping_add(32u64);
					v502 = (((v501 as u64)) as *const u32).read_unaligned();
					v503 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v502 as u32));
					v504 = (((v65 as u64)) as *const u64).read_unaligned();
					v505 = (((v501 as u64)) as *const u32).read_unaligned();
					v506 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v504, splat(v505 as u32));
					v508 = lda_u64(add64(v506, splat64(24u64 as u64)), v112);
					v509 = (l64(v503)[first(&v112)] as u64);
					v510 = (l64(v508)[first(&v112)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v509, v510);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v480 = (((v124 as u64)) as *const u32).read_unaligned();
			if ((((v480.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v523 = v79.wrapping_add(0u64);
					v524 = (((v523 as u64)) as *const u32).read_unaligned();
					v525 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v524 as u32));
					v527 = lda_u32(add64(v525, splat64(324u64 as u64)), v112);
					v529 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v533 = add_r(v527, splat(128u32.wrapping_mul(v529.wrapping_mul(8u32).wrapping_add(7u32)) as u32));
					if v113 {
						v536 = 0u32;
						'l104: loop {
							v538 = (((v79.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							v539 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v538 as u32));
							v540 = 4u32.wrapping_mul(v536);
							v543 = add64(v539, splat64(((344u32.wrapping_add(v540) as u64)) as u64));
							v544 = (((v523 as u64)) as *const u32).read_unaligned();
							v545 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v544 as u32));
							v549 = lda_u32(add64(v545, cat_w(add_r(v533, splat(v540 as u32)), R([vdupq_n_u32(0); 1]))), v112);
							sta_u32(v543, v112, v549);
							if v113 {
								v566 = v536.wrapping_add(1u32);
								if v113 {
									if ((v566 < 32u32)) {
										v536 = v566;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v552 = v79.wrapping_add(36u64);
				v553 = (((v552 as u64)) as *const u32).read_unaligned();
				v554 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, splat(v553 as u32));
				v555 = (((v65 as u64)) as *const u64).read_unaligned();
				v556 = (((v552 as u64)) as *const u32).read_unaligned();
				v557 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v555, splat(v556 as u32));
				v559 = lda_u64(add64(v557, splat64(24u64 as u64)), v112);
				v560 = (l64(v554)[first(&v112)] as u64);
				v561 = (l64(v559)[first(&v112)] as u64);
				i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v560, v561);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f12b5a1c858f849(cx: Cx) {
	let mut v7: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v51: i64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v142: R<1>;
	let mut v139: u32;
	let mut v140: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v143: bool;
	let mut v151: R<1>;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: R<2>;
	let mut v169: u32;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: u64;
	let mut v177: u64;
	let mut v178: u32;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v159: u32;
	let mut v153: i32;
	let mut v155: R<1>;
	let mut v184: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v186: R<1>;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: bool;
	let mut v212: R<1>;
	let mut v215: u32;
	let mut v222: u32;
	let mut v217: u32;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v261: u64;
	let mut v262: u64;
	let mut v263: R<1>;
	let mut v231: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v269: u32;
	let mut v236: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v275: u32;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v283: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v238: R<1>;
	let mut v239: u32;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v258: R<1>;
	let mut v292: u32;
	let mut v293: u64;
	let mut v295: R<1>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v314: R<1>;
	let mut v315: u32;
	let mut v316: R<1>;
	let mut v312: R<2>;
	let mut v356: R<1>;
	let mut v357: u32;
	let mut v358: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v328: u32;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: u32;
	let mut v332: R<1>;
	let mut v334: R<2>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v339: u32;
	let mut v341: R<2>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v381: R<2>;
	let mut v382: R<1>;
	let mut v483: u32;
	let mut v484: u64;
	let mut v486: R<1>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: u64;
	let mut v492: u32;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: u64;
	let mut v496: i64;
	let mut v498: R<1>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v504: u32;
	let mut v505: u32;
	let mut v506: u32;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v407: R<1>;
	let mut v408: u32;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v419: R<1>;
	let mut v420: u32;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v432: R<2>;
	let mut v433: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v464: u32;
	let mut v439: R<2>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v448: R<2>;
	let mut v452: u32;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v455: u32;
	let mut v456: u32;
	let mut v459: u64;
	let mut v460: u32;
	let mut v462: u32;
	let mut v475: u32;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
		v8 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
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
		v41 = (cx.tg as u64 + 0);
		v42 = (cx.tg as u64 + 272);
		v43 = 0u32;
		v51 = 0i64;
		v54 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v60 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v64 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v60 >= v64)) {
				return;
			} else {
				v69 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v74 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v69 >= v74)) {
					return;
				} else {
					v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v83 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v78 >= v83)) {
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
	v88 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v89 = iota(cx.lid0);
	v90 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v91 = (cx.fp as u64 + 16896);
	v92 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v8, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v94 = (cx.fp as u64 + 216576);
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v92 as u64) as *mut u8, 176); }
	{ let f = [(v92 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v91 as u64) as *mut u8, 176); }
	v97 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v13, v11, v88);
	if ((v97 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v101 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v13, v11, v97);
			v105 = v9.wrapping_add((((v97.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v108 = v10.wrapping_add(((v97.wrapping_mul(v56) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = v12.wrapping_add(v114);
			v116 = v13.wrapping_add(v114);
			v117 = v88.wrapping_sub(v101);
			v119 = ceq_r(v89, splat(0u32 as u32));
			v120 = any(&v119);
			if v120 {
				'b17: {
					v122 = v41.wrapping_add(0u64);
					v127 = (((v115.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v128 = (v117 >= v127);
					if v128 {
						v142 = splat(if v128 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v139 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v140 = (v139 != 0u32);
							if v140 {
								v151 = splat(if v140 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v147 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v149 = bsl_r(v119, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
								v151 = v149;
								break 'b24;
							}
						}
						v153 = (words1(and_r(v151, splat(1)))[first(&v119)] as i32);
						v155 = bsl_r(v119, splat(if ((v153 != 0)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v142 = v155;
						break 'b17;
					}
				}
				'b26: {
					v143 = (words1(v142)[first(&v119)] != 0);
					if v143 {
						v159 = 1u32;
						break 'b26;
					} else {
						v159 = 0u32;
						break 'b26;
					}
				}
				(((v122 as u64)) as *mut u32).write_unaligned(v159);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v133 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v134 = (v133 != 0u32);
		if v134 {
			return;
		} else {
			v163 = (cx.fp as u64 + 29184);
			{ let f = [(v108 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v163 as u64) as *mut u8, 16); }
			v166 = (((v105.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v167 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v91, splat(v166 as u32));
			v169 = (((v105.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v170 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v91, splat(v169 as u32));
			v171 = (((v163 as u64)) as *const u64).read_unaligned();
			v172 = (v171 as u32);
			v173 = fla(cx.fp as u64 + 30208, 5200);
			v174 = i93ec0ade44db96bb(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, splat64(v91 as u64), v172, v173);
			v175 = (l64(v167)[first(&v7)] as u64);
			v177 = (((v175.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v178 = (v177 as u32);
			(v180, v181, v182, v183) = (v7, v89, splat64(v51 as u64), splat(0u32 as u32));
			'l25: loop {
				'b31: {
					v184 = any(&v180);
					if v184 {
						v193 = clt_r(v181, splat(v178 as u32));
						v194 = and_r(v180, v193);
						v195 = any(&v194);
						if v195 {
							v198 = (words1(v174)[first(&v194)] as u32);
							v199 = (l64(v167)[first(&v194)] as u64);
							v201 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v181));
							v204 = ld_u64((0u64.wrapping_add((v199 as u64))) as *const u8, ix_on(v194, v201), 1);
							v205 = bsl_w(v194, v204, v182);
							v206 = idc8bdf42360495e6(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v194, v173, v198, v205, 0u64, splat(0u32 as u32), (0i64 as i32));
							v208 = bsl_r(v194, add_r(v183, v206), v183);
							if v195 {
								v212 = bsl_r(v194, add_r(v181, splat(v90 as u32)), v181);
								(v180, v181, v182, v183) = (v194, v212, v205, v208);
								continue 'l25;
							} else {
								v186 = v208;
								break 'b31;
							}
						} else {
							v186 = v183;
							break 'b31;
						}
					} else {
						v186 = v183;
						break 'b31;
					}
				}
				'b36: {
					v187 = and_r(v89, splat(15));
					v188 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-4))));
					v189 = v90.checked_div(16u32).unwrap_or(0);
					v190 = (v189 <= 1u32);
					if v190 {
						v215 = { let v = words1(v186); let b = bits(&v7); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v222 = v215;
						break 'b36;
					} else {
						'b41: {
							v217 = { let v = words1(v186); let b = bits(&v7); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v219 = ceq_r(v187, splat(0u32 as u32));
							v220 = any(&v219);
							if v220 {
								{ let i = words1(v188); stj_u32(v219, splat(v217 as u32), |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						v231 = fla(cx.fp as u64 + 201728, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
						(v234, v235) = (v7, v187);
						'l43: loop {
							'b52: {
								v236 = any(&v234);
								if v236 {
									v243 = clt_r(v235, splat(v189 as u32));
									v244 = and_r(v234, v243);
									v245 = any(&v244);
									if v245 {
										v251 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v244, v235), 4);
										v252 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stj_u32(v244, add_r(v252, v251), |j| (((cx.fp as u64 + 201728)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										if v245 {
											v258 = bsl_r(v244, add_r(v235, splat(16u32 as u32)), v235);
											(v234, v235) = (v244, v258);
											continue 'l43;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								} else {
									break 'b52;
								}
							}
							v238 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
							v239 = { let v = words1(v238); let b = bits(&v7); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v222 = v239;
							break 'b36;
						}
					}
				}
				'b42: {
					if v120 {
						v261 = v42.wrapping_add(0u64);
						v262 = (l64(v170)[first(&v119)] as u64);
						v263 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v119, v262, v222);
						(((v261 as u64)) as *mut u32).write_unaligned((words1(v263)[last(&v119)] as u32));
						break 'b42;
					} else {
						break 'b42;
					}
				}
				v269 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v269 == 4294967295u32)) {
					return;
				} else {
					if ((0u32 < v178)) {
						(v275, v276, v277, v278, v279, v280, v281, v282, v283) = (0u32, splat64(v51 as u64), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat64(v51 as u64), 0u32);
						'l53: loop {
							'b58: {
								v284 = add_r(splat(v275 as u32), v89);
								v286 = clt_r(v284, splat(v178 as u32));
								v287 = bic_r(v7, v286);
								v288 = any(&v286);
								if v288 {
									v292 = (words1(v174)[first(&v286)] as u32);
									v293 = (l64(v167)[first(&v286)] as u64);
									v295 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v284));
									v298 = ld_u64((0u64.wrapping_add((v293 as u64))) as *const u8, ix_on(v286, v295), 1);
									v299 = bsl_w(v286, v298, v276);
									v300 = idc8bdf42360495e6(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v286, v173, v292, v299, 0u64, splat(0u32 as u32), (0i64 as i32));
									v301 = bsl_r(v286, v300, v277);
									(v304, v305) = (v301, v299);
									break 'b58;
								} else {
									(v304, v305) = (v277, v276);
									break 'b58;
								}
							}
							'b67: {
								v306 = bsl_r(v287, splat(0u32 as u32), v304);
								v307 = fla(cx.fp as u64 + 198656, 8);
								if v190 {
									v309 = fla(cx.fp as u64 + 201728, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
									(v314, v315, v316) = (v306, 1u32, v278);
									'l61: loop {
										v317 = { let v = words1(v314); let l = words1(splat(v315 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v318 = iota(cx.lid0 % 32);
										v320 = cge_r(v318, splat(v315 as u32));
										v321 = bic_r(v7, v320);
										v323 = bsl_r(v321, v314, bsl_r(v320, v317, v316));
										v325 = cge_r(v187, splat(v315 as u32));
										v327 = bsl_r(v325, add_r(v314, v323), v314);
										v328 = v315.wrapping_shl(1u32 as u32);
										if ((v328 < 16u32)) {
											(v314, v315, v316) = (v327, v328, v323);
											continue 'l61;
										} else {
											v332 = { let v = words1(v327); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v332; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
											v334 = fla(cx.fp as u64 + 201472, 8);
											{ let i = words1(iota(0)); stjf_u32(sub_r(v327, v306), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v337 = fla(cx.fp as u64 + 201476, 8);
											v338 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
											v339 = (((cx.fp as u64 + 201728).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stjf_u32(splat(v339 as u32), |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v341 = fla(cx.fp as u64 + 202752, 8);
											cpy(at((cx.fp as u64 + 202752), iota(0), 8), at((cx.fp as u64 + 201472), iota(0), 8), &v7, 8);
											(v344, v345, v346, v347) = (v323, v279, v280, v281);
											break 'b67;
										}
									}
								} else {
									v312 = fla(cx.fp as u64 + 201728, 4);
									(v356, v357, v358) = (v306, 1u32, v279);
									'l62: loop {
										v359 = { let v = words1(v356); let l = words1(splat(v357 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v360 = iota(cx.lid0 % 32);
										v362 = cge_r(v360, splat(v357 as u32));
										v363 = bic_r(v7, v362);
										v365 = bsl_r(v363, v356, bsl_r(v362, v359, v358));
										v367 = cge_r(v187, splat(v357 as u32));
										v369 = bsl_r(v367, add_r(v356, v365), v356);
										v370 = v357.wrapping_shl(1u32 as u32);
										if ((v370 < 16u32)) {
											(v356, v357, v358) = (v369, v370, v365);
											continue 'l62;
										} else {
											'b72: {
												{ let v: R<1> = v369; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
												v376 = ceq_r(v187, splat(15u32 as u32));
												v377 = any(&v376);
												if v377 {
													v381 = add64(splat64(v41 as u64), mul64(cat_w(v188, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v382 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
													{ let i = words1(v188); stj_u32(v376, v382, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b72;
												} else {
													break 'b72;
												}
											}
											'b86: {
												if ((v189 <= 16u32)) {
													v390 = clt_r(v187, splat(v189 as u32));
													v391 = bic_r(v7, v390);
													v395 = ld_u32(base_on(&v390, 0u64.wrapping_add((v41 as u64))), ix_on(v390, v187), 4);
													v397 = bsl_r(v391, splat(0u32 as u32), bsl_r(v390, v395, v280));
													(v407, v408, v409) = (v397, 1u32, v281);
													'l78: loop {
														v410 = { let v = words1(v407); let l = words1(splat(v408 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v412 = cge_r(v360, splat(v408 as u32));
														v413 = bic_r(v7, v412);
														v415 = bsl_r(v413, v407, bsl_r(v412, v410, v409));
														v417 = cge_r(v187, splat(v408 as u32));
														v419 = bsl_r(v417, add_r(v407, v415), v407);
														v420 = v408.wrapping_shl(1u32 as u32);
														if ((v420 < 16u32)) {
															(v407, v408, v409) = (v419, v420, v415);
															continue 'l78;
														} else {
															v424 = fla(cx.fp as u64 + 201472, 8);
															v425 = sub_r(v419, v397);
															v427 = { let v = words1(v425); let l = words1(and_r(v188, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v428 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v427, v428), v306), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v432 = fla(cx.fp as u64 + 201476, 8);
															v433 = { let v = words1(v419); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let i = words1(iota(0)); stjf_u32(v433, |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v400, v401) = (v397, v415);
															break 'b86;
														}
													}
												} else {
													'b85: {
														if v120 {
															'b89: {
																if v120 {
																	if ((0u32 < v189)) {
																		(v455, v456) = (0u32, 0u32);
																		'l90: loop {
																			v459 = v41.wrapping_add((((v455 as u64)).wrapping_mul(4u64)));
																			v460 = (((v459 as u64)) as *const u32).read_unaligned();
																			(((v459 as u64)) as *mut u32).write_unaligned(v456);
																			v462 = v456.wrapping_add(v460);
																			if v120 {
																				v475 = v455.wrapping_add(1u32);
																				if v120 {
																					if ((v475 < v189)) {
																						(v455, v456) = (v475, v462);
																						continue 'l90;
																					} else {
																						v464 = v462;
																						break 'b89;
																					}
																				} else {
																					v464 = v462;
																					break 'b89;
																				}
																			} else {
																				v464 = v462;
																				break 'b89;
																			}
																		}
																	} else {
																		v464 = 0u32;
																		break 'b89;
																	}
																} else {
																	v464 = 0u32;
																	break 'b89;
																}
															}
															(((v41.wrapping_add((((v189 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v464);
															break 'b85;
														} else {
															break 'b85;
														}
													}
													v439 = fla(cx.fp as u64 + 201472, 8);
													v443 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v188, 4);
													v444 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v443, v444), v306), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v448 = fla(cx.fp as u64 + 201476, 8);
													v452 = (((v41.wrapping_add((((v189 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v452 as u32), |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v400, v401) = (v280, v281);
													break 'b86;
												}
											}
											v403 = fla(cx.fp as u64 + 201472, 8);
											v404 = fla(cx.fp as u64 + 202752, 8);
											cpy(at((cx.fp as u64 + 202752), iota(0), 8), at((cx.fp as u64 + 201472), iota(0), 8), &v7, 8);
											(v344, v345, v346, v347) = (v278, v365, v400, v401);
											break 'b67;
										}
									}
								}
							}
							'b73: {
								v348 = fla(cx.fp as u64 + 202752, 8);
								v349 = fla(cx.fp as u64 + 198912, 8);
								cpy(at((cx.fp as u64 + 198912), iota(0), 8), at((cx.fp as u64 + 202752), iota(0), 8), &v7, 8);
								cpy(at((cx.fp as u64 + 198656), iota(0), 8), at((cx.fp as u64 + 198912), iota(0), 8), &v7, 8);
								v353 = cne_r(v306, splat(0u32 as u32));
								v354 = any(&v353);
								if v354 {
									v483 = (words1(v174)[first(&v353)] as u32);
									v484 = (l64(v167)[first(&v353)] as u64);
									v486 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v284));
									v489 = ld_u64((0u64.wrapping_add((v484 as u64))) as *const u8, ix_on(v353, v486), 1);
									v490 = bsl_w(v353, v489, v282);
									v491 = (l64(v170)[first(&v353)] as u64);
									v492 = v269.wrapping_add(v283);
									v493 = ld_u32(((cx.fp as u64 + 198656)) as *const u8, iota(0), 8);
									v494 = add_r(splat(v492 as u32), v493);
									v495 = (cx.fp as u64 + 29192);
									v496 = (((v495 as u64)) as *const i64).read_unaligned();
									v498 = idc8bdf42360495e6(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v353, v173, v483, v490, v491, v494, ((v496 as i32)));
									v501 = v490;
									break 'b73;
								} else {
									v501 = v282;
									break 'b73;
								}
							}
							v502 = fla(cx.fp as u64 + 198660, 8);
							v503 = ld_u32(((cx.fp as u64 + 198660)) as *const u8, iota(0), 8);
							v504 = (((cx.fp as u64 + 198660).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
							v505 = v283.wrapping_add(v504);
							v506 = v275.wrapping_add(v90);
							if ((v506 < v178)) {
								(v275, v276, v277, v278, v279, v280, v281, v282, v283) = (v506, v305, v306, v344, v345, v346, v347, v501, v505);
								continue 'l53;
							} else {
								return;
							}
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f86c6bd36572194(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<1>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let a = at(0u64.wrapping_add((v8 as u64)), a1, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v1); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
	return v12;
}

/// `consolidate_enc`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f96cc492446fa3f(cx: Cx) {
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
	i406b1fc499309fb3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_filter_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i700033dd2834b686(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `merge_encruns_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i705170ab45cab7bb(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28416, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				} else {
					ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v2, 104);
			cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla(cx.fp as u64 + 25168, 104);
				v104 = ld_u32(((cx.fp as u64 + 25168)) as *const u8, iota(0), 104);
				v105 = fla(cx.fp as u64 + 25176, 104);
				v106 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
				v108 = cgt_r(v106, splat(1u32 as u32));
				v109 = and_r(v100, v108);
				v110 = bic_r(v100, v108);
				v111 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
				v114 = bsl_r(v100, mul_r(v104, bsl_r(v110, splat(1u32 as u32), v111)), splat(0u32 as u32));
				v29 = v114;
				break 'b5;
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = ia07d943055ac63b8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `fx_wants`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70e0705646897fe5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v17 = add64(a0, splat64(32u64 as u64));
			v18 = lda_u32(v17, v1);
			v20 = ceq_r(v18, splat(0u32 as u32));
			v21 = and_r(v1, v20);
			v22 = bic_r(v1, v21);
			v23 = any(&v22);
			if v23 {
				v29 = lda_u32(v17, v22);
				v31 = ceq_r(v29, splat(1u32 as u32));
				v32 = and_r(v22, v31);
				v33 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
				v34 = v33;
				v35 = bic_r(v32, v34);
				v36 = add64(a0, splat64(36u64 as u64));
				v37 = lda_u32(v36, v35);
				v39 = orr_r(v33, cne_r(v37, splat(1u32 as u32)));
				v42 = bsl_r(v32, orr_r(v39, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), splat(if true { u32::MAX } else { 0 }));
				v43 = orr_r(v21, v32);
				v44 = bic_r(v22, v43);
				v45 = a2;
				v46 = and_r(v44, v45);
				v47 = lda_u32(v36, v46);
				v49 = and_r(a2, ceq_r(v47, splat(2u32 as u32)));
				v52 = bsl_r(v44, and_r(v49, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), v42);
				v27 = v52;
				break 'b5;
			} else {
				v27 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v25 = ic8f9758e33e93afa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `wv_flips`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70e58bc0cb390184(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v55: u32;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	'b5: {
		v1 = k;
		v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v24 = add_r(a1, splat(12u32 as u32));
		v27 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1, v24), 1);
		v32 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32))));
				v51 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v48), 1);
				if v37 {
					v55 = 2u32;
					break 'b9;
				} else {
					v55 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v55 as u32))));
				v61 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v58), 1);
				v62 = i6ef5fbf08fa9b300(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, a1, a2, v51, a3, v61);
				v63 = ceq_r(v62, splat(4294967295u32 as u32));
				v64 = v63;
				v65 = and_r(v34, v64);
				v66 = any(&v65);
				if v66 {
					v68 = i6ef5fbf08fa9b300(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v65, a0, a1, a2, v51, a3, v51);
					v70 = bsl_r(v65, ceq_r(v68, a3), v63);
					v73 = v70;
					break 'b12;
				} else {
					v73 = v63;
					break 'b12;
				}
			}
			v74 = bsl_r(v34, v73, splat(if true { u32::MAX } else { 0 }));
			v40 = v74;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i712f63f906861711(cx: Cx) {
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
	i47f09900278d3893(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `kill_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71322bc4ca3a2198(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	v0 = k;
	v11 = (l64(a0)[first(&v0)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = (l64(a1)[first(&v0)] as u64);
	v17 = eq64(a1, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = orr_r(v14, v18);
	v20 = (l64(a3)[first(&v0)] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v29 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
		v30 = lda_u32(v29, v0);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = bsl_r(v33, splat(a4 as u32), a5);
		v35 = lda_u32(v29, v0);
		v37 = cne_r(v35, splat(0u32 as u32));
		v38 = bic_r(v0, v37);
		v39 = bsl_r(v38, a5, splat(a4 as u32));
		v42 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
		v43 = i5dc9819e83dc0f9a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a3, v34, a6, v42, a7);
		v47 = add64(a3, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 1])));
		v52 = lda_u32(add64(a3, cat_w(add_r(v34, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
		sta_u32(v47, v0, v52);
		return ;
	} else {
		iae2808c94e19ff25(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, v20, a4, a5, a6, a7);
		return ;
	}
}

