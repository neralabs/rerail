//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_xpasses_more`, called.
pub(super) unsafe fn i20cbebf0c946c0e6(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v7: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<4>;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v69: u32;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<4>;
	let mut v120: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v150: R<2>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	'b5: {
		v7 = k;
		v19 = (l64(a0)[first(&v7)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v7, v21);
		v23 = (l64(a3)[first(&v7)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v7, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = fla(cx.fp as u64 + 7424, 208);
				v31 = fla(cx.fp as u64 + 14080, 208);
				v32 = any(&v22);
				if v32 {
					i5f2bca0c2161aa43(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, a1, a2, true);
					v39 = fla(cx.fp as u64 + 59392, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 59392), iota(0), 208), &v7, 208);
					break 'b6;
				} else {
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v19, a1, a2, true);
					v43 = fla(cx.fp as u64 + 59392, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 59392), iota(0), 208), &v7, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v7, 208);
				v47 = fla(cx.fp as u64 + 20736, 64);
				v48 = a1.wrapping_add(4u64);
				v49 = (((v48 as u64)) as *const u32).read_unaligned();
				v50 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, splat(v49 as u32));
				v51 = fla(cx.fp as u64 + 7628, 208);
				v52 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v53 = fla(cx.fp as u64 + 22784, 64);
				v54 = (l64(v50)[first(&v7)] as u64);
				v56 = eq64(v50, splat64(v54 as u64));
				v57 = bic_r(v7, v56);
				v58 = any(&v57);
				if v58 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v50, v52);
					v61 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v7, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v54, v52);
					v65 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v7, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v7, 64);
			v69 = (((v48 as u64)) as *const u32).read_unaligned();
			v70 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, splat(v69 as u32));
			v71 = fla(cx.fp as u64 + 39936, 64);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v7, 64);
			v73 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v75 = lda_u32(add64(v73, splat64(8u64 as u64)), v7);
			v77 = cne_r(v75, splat(0u32 as u32));
			v78 = and_r(v7, v77);
			v79 = bic_r(v7, v78);
			v80 = any(&v79);
			if v80 {
				'b14: {
					v82 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v79, 64);
					v84 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v86 = lda_u32(add64(v84, splat64(0u64 as u64)), v79);
					v87 = add64(v82, splat64(24u64 as u64));
					v88 = lda_u32(v87, v79);
					v90 = cge_r(v88, v86);
					v91 = and_r(v79, v90);
					v92 = bic_r(v79, v91);
					v93 = any(&v92);
					if v93 {
						v96 = mul_r(splat(16u32 as u32), v88);
						sta_u32(v87, v92, v96);
						v98 = add64(v82, splat64(28u64 as u64));
						v99 = lda_u32(v98, v92);
						sta_u32(v98, v92, eor_r(v99, splat(1u32 as u32)));
						v103 = bsl_r(v92, clt_r(v96, v86), splat(if false { u32::MAX } else { 0 }));
						v106 = v103;
						break 'b14;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b14;
					}
				}
				'b17: {
					v107 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					v108 = fla(cx.fp as u64 + 25600, 216);
					v109 = (l64(v30)[first(&v79)] as u64);
					v111 = eq64(v30, splat64(v109 as u64));
					v112 = bic_r(v79, v111);
					v113 = any(&v112);
					if v113 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v30);
						v116 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v79, 216);
						break 'b17;
					} else {
						i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v109);
						v120 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v79, 216);
						break 'b17;
					}
				}
				'b20: {
					v123 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v124 = fla(cx.fp as u64 + 32512, 216);
					if v113 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v30);
						v127 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v79, 216);
						break 'b20;
					} else {
						i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v109);
						v131 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v79, 216);
						break 'b20;
					}
				}
				'b23: {
					v135 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v136 = add_r(v123, v135);
					cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v79, 64);
					v138 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v140 = lda_u32(add64(v138, splat64(4u64 as u64)), v79);
					v141 = mul_r(v136, v140);
					v142 = add64(v107, splat64(32u64 as u64));
					v143 = lda_u32(v142, v79);
					v145 = cge_r(v143, v141);
					v146 = and_r(v79, v145);
					v147 = bic_r(v79, v146);
					v148 = any(&v147);
					if v148 {
						v150 = mul_r(splat(16u32 as u32), v143);
						sta_u32(v142, v147, v150);
						v152 = add64(v107, splat64(36u64 as u64));
						v153 = lda_u32(v152, v147);
						sta_u32(v152, v147, eor_r(v153, splat(1u32 as u32)));
						v157 = bsl_r(v147, clt_r(v150, v141), splat(if false { u32::MAX } else { 0 }));
						v160 = v157;
						break 'b23;
					} else {
						v160 = splat(if false { u32::MAX } else { 0 });
						break 'b23;
					}
				}
				v162 = bsl_r(v79, orr_r(v106, v160), splat(if false { u32::MAX } else { 0 }));
				v36 = v162;
				break 'b5;
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = i17d747ad63f0645c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v19, a1, a2, v23, a4, a5);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `enc_pick`, called.
pub(super) unsafe fn i20f07cc56f7fea2d(cx: Cx, k: R<2>, a0: R<4>) {
	let mut v4: R<2>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	v4 = k;
	v13 = fla(cx.fp as u64 + 0, 248);
	cpy(at((cx.fp as u64 + 0), iota(0), 248), l64(a0), &v4, 248);
	v15 = fla(cx.fp as u64 + 88, 248);
	v16 = cne_r(ld_u8(((cx.fp as u64 + 88)) as *const u8, iota(0), 248), R([vdupq_n_u32(0); 2]));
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
			{ let i = words2(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v31 = fla(cx.fp as u64 + 15364, 64);
			{ let i = words2(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15364)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v33 = fla(cx.fp as u64 + 15368, 64);
			{ let i = words2(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15368)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v35 = fla(cx.fp as u64 + 15372, 64);
			{ let i = words2(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15372)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v37 = fla(cx.fp as u64 + 15376, 64);
			{ let i = words2(iota(0)); stj_u32(v22, v27, |j| (((cx.fp as u64 + 15376)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v39 = fla(cx.fp as u64 + 15384, 64);
			{ let i = words2(iota(0)); stj_u64(v22, v28, |j| (((cx.fp as u64 + 15384)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v41 = fla(cx.fp as u64 + 15392, 64);
			{ let i = words2(iota(0)); stj_u64(v22, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15392)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 15400, 64);
			{ let i = words2(iota(0)); stj_u64(v22, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15400)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 15408, 64);
			{ let i = words2(iota(0)); stj_u64(v22, splat64(1u64 as u64), |j| (((cx.fp as u64 + 15408)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v47 = fla(cx.fp as u64 + 15416, 64);
			{ let i = words2(iota(0)); stj_u64(v22, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15416)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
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
				{ let i = words2(iota(0)); stj_u32(v87, splat(4u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v92 = fla(cx.fp as u64 + 7940, 64);
				v93 = fla(cx.fp as u64 + 168, 248);
				v94 = ld_u32(((cx.fp as u64 + 168)) as *const u8, iota(0), 248);
				{ let i = words2(iota(0)); stj_u32(v87, v94, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v96 = fla(cx.fp as u64 + 7944, 64);
				v97 = fla(cx.fp as u64 + 172, 248);
				v98 = ld_u32(((cx.fp as u64 + 172)) as *const u8, iota(0), 248);
				{ let i = words2(iota(0)); stj_u32(v87, v98, |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v100 = fla(cx.fp as u64 + 7948, 64);
				v101 = ld_u32(((cx.fp as u64 + 84)) as *const u8, iota(0), 248);
				{ let i = words2(iota(0)); stj_u32(v87, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v101, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v106 = fla(cx.fp as u64 + 7984, 64);
				v107 = ld_u64(((cx.fp as u64 + 216)) as *const u8, iota(0), 248);
				{ let i = words2(iota(0)); stj_u64(v87, v107, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v109 = fla(cx.fp as u64 + 7992, 64);
				v110 = ld_u64(((cx.fp as u64 + 224)) as *const u8, iota(0), 248);
				{ let i = words2(iota(0)); stj_u64(v87, v110, |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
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
					{ let i = words2(iota(0)); stj_u32(v123, splat(2u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v128 = fla(cx.fp as u64 + 7940, 64);
					v129 = fla(cx.fp as u64 + 160, 248);
					v130 = ld_u32(((cx.fp as u64 + 160)) as *const u8, iota(0), 248);
					{ let i = words2(iota(0)); stj_u32(v123, v130, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v132 = fla(cx.fp as u64 + 7944, 64);
					v133 = fla(cx.fp as u64 + 164, 248);
					v134 = ld_u32(((cx.fp as u64 + 164)) as *const u8, iota(0), 248);
					{ let i = words2(iota(0)); stj_u32(v123, v134, |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v136 = fla(cx.fp as u64 + 7948, 64);
					v137 = fla(cx.fp as u64 + 80, 248);
					v138 = ld_u32(((cx.fp as u64 + 80)) as *const u8, iota(0), 248);
					{ let i = words2(iota(0)); stj_u32(v123, v138, |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v140 = fla(cx.fp as u64 + 7984, 64);
					v141 = ld_u64(((cx.fp as u64 + 200)) as *const u8, iota(0), 248);
					{ let i = words2(iota(0)); stj_u64(v123, v141, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v143 = fla(cx.fp as u64 + 7992, 64);
					v144 = ld_u64(((cx.fp as u64 + 208)) as *const u8, iota(0), 248);
					{ let i = words2(iota(0)); stj_u64(v123, v144, |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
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
						{ let i = words2(iota(0)); stj_u32(v164, splat(3u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v169 = fla(cx.fp as u64 + 7940, 64);
						v170 = fla(cx.fp as u64 + 176, 248);
						v171 = ld_u32(((cx.fp as u64 + 176)) as *const u8, iota(0), 248);
						{ let i = words2(iota(0)); stj_u32(v164, v171, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v173 = fla(cx.fp as u64 + 7960, 64);
						v174 = fla(cx.fp as u64 + 24, 248);
						v175 = ld_u64(((cx.fp as u64 + 24)) as *const u8, iota(0), 248);
						{ let i = words2(iota(0)); stj_u64(v164, v175, |j| (((cx.fp as u64 + 7960)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v177 = fla(cx.fp as u64 + 7968, 64);
						v178 = fla(cx.fp as u64 + 32, 248);
						v179 = ld_u64(((cx.fp as u64 + 32)) as *const u8, iota(0), 248);
						{ let i = words2(iota(0)); stj_u64(v164, v179, |j| (((cx.fp as u64 + 7968)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v181 = fla(cx.fp as u64 + 7976, 64);
						v182 = fla(cx.fp as u64 + 184, 248);
						v183 = ld_u64(((cx.fp as u64 + 184)) as *const u8, iota(0), 248);
						{ let i = words2(iota(0)); stj_u64(v164, v183, |j| (((cx.fp as u64 + 7976)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v185 = fla(cx.fp as u64 + 7984, 64);
						v186 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
						{ let i = words2(iota(0)); stj_u64(v164, v186, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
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
					{ let i = words2(iota(0)); stj_u32(v193, splat(1u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v197 = fla(cx.fp as u64 + 7940, 64);
					v198 = fla(cx.fp as u64 + 160, 248);
					v199 = ld_u32(((cx.fp as u64 + 160)) as *const u8, iota(0), 248);
					{ let i = words2(iota(0)); stj_u32(v193, v199, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v201 = fla(cx.fp as u64 + 7984, 64);
					v202 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
					{ let i = words2(iota(0)); stj_u64(v193, v202, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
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

/// `replace_rows_header_inner`, called.
pub(super) unsafe fn i20fef92246ad3f3b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v135: bool;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v148: R<4>;
	let mut v171: u32;
	let mut v151: u32;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: u64;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v167: u64;
	let mut v168: u64;
	let mut v154: u64;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v177: u32;
	v6 = k;
	v48 = (l64(a3)[first(&v6)] as u64);
	v50 = eq64(a3, splat64(v48 as u64));
	v51 = bic_r(v6, v50);
	v52 = any(&v51);
	if v52 {
		v54 = (cx.fp as u64 + 7936);
		v55 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v57 = (cx.fp as u64 + 37376);
		{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v55 as u64) as *mut u8, 176); }
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v54 as u64) as *mut u8, 176); }
		v60 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
		v62 = ceq_r(v60, splat(4294967295u32 as u32));
		v63 = and_r(v6, v62);
		v64 = bic_r(v6, v63);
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
				v129 = lda_u32(add64(v83, splat64(32u64 as u64)), v125);
				v133 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v129.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
				v134 = and_r(v125, v133);
				v135 = any(&v134);
				if v135 {
					'b16: {
						v138 = add64(v77, splat64(8u64 as u64));
						v139 = lda_u32(v138, v134);
						v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v54, v139);
						v142 = lda_u32(add64(v77, splat64(4u64 as u64)), v134);
						v143 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v54, v142);
						v145 = lda_u64(add64(v83, splat64(8u64 as u64)), v134);
						v148 = add64(v143, cat_w((lo::<2, 4>(v145)), R([vdupq_n_u32(0); 2])));
						if v135 {
							v171 = 128u32.checked_div(4u32).unwrap_or(0);
							if ((0u32 < v171)) {
								v151 = 0u32;
								'l17: loop {
									v154 = (344u32.wrapping_add(4u32.wrapping_mul(v151)) as u64);
									v155 = add64(v140, splat64(v154 as u64));
									v157 = lda_u32(add64(v148, splat64(v154 as u64)), v134);
									sta_u32(v155, v134, v157);
									if v135 {
										v177 = v151.wrapping_add(1u32);
										if v135 {
											if ((v177 < v171)) {
												v151 = v177;
												continue 'l17;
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
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v160 = lda_u32(v138, v134);
					v161 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v54, v160);
					v162 = (((v54 as u64)) as *const u64).read_unaligned();
					v163 = lda_u32(v138, v134);
					v164 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v162, v163);
					v166 = lda_u64(add64(v164, splat64(24u64 as u64)), v134);
					v167 = (l64(v161)[first(&v134)] as u64);
					v168 = (l64(v166)[first(&v134)] as u64);
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v167, v168);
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
		if00d2bff2863bd43(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v48, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `runs_set`, called.
pub(super) unsafe fn i212c62cd608324d9(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i64) {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v33: u64;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v14.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *mut i64).write_unaligned(a3);
		return ;
	} else {
		v33 = a0.wrapping_add(((v14.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64)));
		(((v33 as u64)) as *mut i32).write_unaligned(((a3 as i32)));
		return ;
	}
}

/// `wave_join_count_items`'s chunk of every lane.
pub(super) unsafe fn i215e4731fe26e4d0(cx: Cx) {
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
	i654cb21b3ebf0914(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_of`, called.
pub(super) unsafe fn i216f9b548e21fe5c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>) {
	let mut v0: R<2>;
	let mut v9: R<4>;
	let mut v13: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<4>;
	v0 = k;
	v9 = fla(cx.fp as u64 + 1792, 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(a0, a1), |j| (((cx.fp as u64 + 1792)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v13 = fla(cx.fp as u64 + 1800, 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(a2, a3), |j| (((cx.fp as u64 + 1800)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 1808, 168);
	{ let i = words2(iota(0)); stj_u64(v0, a5, |j| (((cx.fp as u64 + 1808)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 1816, 168);
	{ let i = words2(iota(0)); stj_u64(v0, a6, |j| (((cx.fp as u64 + 1816)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v21 = ld_u64(((cx.fp as u64 + 1800)) as *const u8, iota(0), 168);
	ifcb7c376430e4bd5(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v0, v21, a4, add64(v9, splat64(32u64 as u64)));
	v24 = fla(cx.fp as u64 + 7168, 168);
	cpy(at((cx.fp as u64 + 7168), iota(0), 168), at((cx.fp as u64 + 1792), iota(0), 168), &v0, 168);
	return ;
}

/// `square_map_items_inner`, called.
pub(super) unsafe fn i2180c9d4d6d3dce6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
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
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
									v164 = lda_u64(add64(v162, splat64(328u64 as u64)), v137);
									v166 = bsl_r(v137, (lo::<2, 4>(v164)), v87);
									v169 = v166;
									break 'b23;
								} else {
									v169 = v87;
									break 'b23;
								}
							}
							v170 = bsl_r(v150, splat(0u32 as u32), v169);
							v171 = (l64(v106)[first(&v96)] as u64);
							v172 = (words2(v170)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v171, a3, v172);
							v174 = bic_r(v96, v59);
							v175 = any(&v174);
							if v175 {
								v178 = bsl_r(v174, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v174, v178, v135, v170);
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
		i8b23f5b62d76c83a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `rel_end`, called.
pub(super) unsafe fn i219cdbd088e2bff7(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: u64;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v18: R<2>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2)] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v2, v6);
		v8 = any(&v7);
		if v8 {
			v11 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v13 = lda_u32(add64(a0, splat64(40u64 as u64)), v2);
			v14 = add_r(v11, v13);
			v18 = v14;
			break 'b3;
		} else {
			v16 = id59c7ae05c93466d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `consolidate_encplan_items_inner`, called.
pub(super) unsafe fn i21c57e7104a2b4b3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = i7b74ff74166f8245(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

