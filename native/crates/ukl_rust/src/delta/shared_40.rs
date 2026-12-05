//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_enckeys`, called.
pub(super) unsafe fn ia7ad70ba9a018b0d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v3: R<2>;
	let mut v7: u32;
	let mut v12: i64;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v46: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: i64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: R<4>;
	let mut v99: u64;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v208: R<4>;
	let mut v210: R<4>;
	let mut v213: R<4>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v133: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v222: R<2>;
	'b3: {
		v3 = k;
		v7 = 0u32;
		v12 = 0i64;
		v23 = add64(a0, splat64(332u64 as u64));
		v24 = lda_u32(v23, v3);
		v25 = bsl_r(v3, { let w0 = words2(a1); let w1 = words2(v24); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v26 = lda_u32(v23, v3);
		v28 = and_r(bsl_r(v3, { let w0 = words2(a1); let w1 = words2(v26); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(1));
		v29 = lda_u32(v23, v3);
		v31 = R(core::array::from_fn(|r| vshlq_u32(bsl_r(v3, { let w0 = words2(a1); let w1 = words2(v29); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])).0[r], vdupq_n_s32(-1))));
		v32 = fla((cx.fp as u64).wrapping_add(12288), 32);
		v33 = add64(a0, splat64(240u64 as u64));
		v34 = fla((cx.fp as u64).wrapping_add(13312), 32);
		v35 = (l64(v33)[first(&v3) & 7] as u64);
		v37 = eq64(v33, splat64(v35 as u64));
		v38 = bic_r(v3, v37);
		v39 = any(&v38);
		if v39 {
			i27c835b3d50b7b0e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v33, v31, v28);
			v42 = fla((cx.fp as u64).wrapping_add(26624), 32);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(26624), &v3, 32);
			break 'b3;
		} else {
			ifd3d0e3a3f967393(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v35, v31, v28);
			v46 = fla((cx.fp as u64).wrapping_add(26624), 32);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(26624), &v3, 32);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v3, 32);
	v50 = mul_r(v25, splat(128u32 as u32));
	v51 = fla((cx.fp as u64).wrapping_add(12308), 32);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
	v53 = add_r(v50, splat(128u32 as u32));
	v55 = clt_r(v52, v53);
	v56 = bic_r(v3, v55);
	v57 = bsl_r(v56, v53, v52);
	v59 = cge_r(v50, v57);
	v60 = and_r(v3, v59);
	v61 = bic_r(v3, v60);
	v62 = any(&v61);
	if v62 {
		'b8: {
			v64 = i6bc860c6b7225a17(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v61, a0, v32, splat(0u32 as u32));
			v65 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v67 = i6bc860c6b7225a17(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v61, a0, v32, sub_r(v65, splat(1u32 as u32)));
			v68 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v69 = ic4a1c67734c5f7e9(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v61, v64, v67, v68);
			v70 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v72 = cgt_r(v50, splat(0u32 as u32));
			v73 = and_r(v61, v72);
			v74 = bic_r(v61, v72);
			v75 = any(&v73);
			if v75 {
				v79 = i6bc860c6b7225a17(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v73, a0, v32, sub_r(v50, splat(1u32 as u32)));
				v82 = v79;
				break 'b8;
			} else {
				v82 = splat64(v12 as u64);
				break 'b8;
			}
		}
		v83 = bsl_w(v74, splat64((0i64 as i64) as u64), v82);
		v84 = fla((cx.fp as u64).wrapping_add(16128), 16);
		v85 = (cx.fp as u64).wrapping_add(21504);
		(((v85 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v88 = (cx.fp as u64).wrapping_add(21512);
		(((v88 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v90 = (cx.fp as u64).wrapping_add(22016);
		core::ptr::copy((v85 as u64) as *const u8, (v90 as u64) as *mut u8, 16);
		v92 = (cx.fp as u64).wrapping_add(16640);
		core::ptr::copy((v90 as u64) as *const u8, (v92 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(16128), iota(0), 16), [(v92 as u64); 8], &v61, 16);
		v95 = fla((cx.fp as u64).wrapping_add(17152), 16);
		(((v85 as u64)) as *mut u64).write_unaligned(0u64);
		(((v88 as u64)) as *mut i64).write_unaligned(v70);
		core::ptr::copy((v85 as u64) as *const u8, (v90 as u64) as *mut u8, 16);
		v99 = (cx.fp as u64).wrapping_add(17664);
		core::ptr::copy((v90 as u64) as *const u8, (v99 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(17152), iota(0), 16), [(v99 as u64); 8], &v61, 16);
		(v103, v104, v105, v106, v107, v108, v109, v110, v111) = (v61, v50, splat64((9223372036854775807i64 as i64) as u64), splat64(v12 as u64), splat64(v70 as u64), splat64(v12 as u64), v83, splat(v7 as u32), splat(0u32 as u32));
		'l9: loop {
			'b14: {
				v112 = any(&v103);
				if v112 {
					v171 = clt_r(v104, v57);
					v172 = and_r(v103, v171);
					v173 = any(&v172);
					if v173 {
						v176 = i6bc860c6b7225a17(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v172, a0, v32, v104);
						v178 = lt64s(v176, v105);
						v179 = and_r(v172, v178);
						v180 = bic_r(v172, v178);
						v182 = bsl_w(v180, v105, bsl_w(v179, v176, v106));
						v183 = bsl_w(v172, v182, v105);
						v185 = lt64s(v107, v176);
						v186 = and_r(v172, v185);
						v187 = bic_r(v172, v185);
						v189 = bsl_w(v187, v107, bsl_w(v186, v176, v108));
						v190 = bsl_w(v172, v189, v107);
						v191 = ceq_r(v104, splat(0u32 as u32));
						v194 = orr_r(v191, ne64(v176, v109));
						v195 = and_r(v172, v194);
						v196 = bic_r(v172, v194);
						v198 = bsl_r(v196, splat(0u32 as u32), bsl_r(v195, splat(1u32 as u32), v110));
						v200 = bsl_r(v172, add_r(v111, v198), v111);
						v201 = bsl_w(v172, v176, v109);
						v202 = fla((cx.fp as u64).wrapping_add(18944), 16);
						v203 = fla((cx.fp as u64).wrapping_add(19456), 16);
						i37ee9115bb7c9799(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v172, v176, v64, v104, v69);
						v205 = fla((cx.fp as u64).wrapping_add(26112), 16);
						cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(26112), &v172, 16);
						cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19456), &v172, 16);
						v208 = fla((cx.fp as u64).wrapping_add(19968), 16);
						i209a5ef63f1fec6b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v172, v84, v202);
						v210 = fla((cx.fp as u64).wrapping_add(23040), 16);
						cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(23040), &v172, 16);
						cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(19968), &v172, 16);
						v213 = fla((cx.fp as u64).wrapping_add(20480), 16);
						ib7aa8e6ee3102187(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v172, v95, v202);
						cpyb((cx.fp as u64).wrapping_add(20480), (cx.fp as u64).wrapping_add(23040), &v172, 16);
						cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(20480), &v172, 16);
						v217 = bic_r(v172, v60);
						v218 = any(&v217);
						if v218 {
							v222 = bsl_r(v217, add_r(v104, splat(1u32 as u32)), v104);
							(v103, v104, v105, v106, v107, v108, v109, v110, v111) = (v217, v222, v183, v182, v190, v189, v201, v198, v200);
							continue 'l9;
						} else {
							(v114, v115, v116) = (v183, v190, v200);
							break 'b14;
						}
					} else {
						(v114, v115, v116) = (v105, v107, v111);
						break 'b14;
					}
				} else {
					(v114, v115, v116) = (v105, v107, v111);
					break 'b14;
				}
			}
			v117 = fla((cx.fp as u64).wrapping_add(21504), 104);
			cpy(at((cx.fp as u64).wrapping_add(21504), iota(0), 104), l64(v33), &v61, 104);
			v119 = fla((cx.fp as u64).wrapping_add(21548), 104);
			v120 = ld_u32(((cx.fp as u64).wrapping_add(21548)) as *const u8, iota(0), 104);
			v122 = add_r(mul_r(splat(2u32 as u32), v31), v28);
			v123 = fla((cx.fp as u64).wrapping_add(21596), 104);
			v124 = ld_u32(((cx.fp as u64).wrapping_add(21596)) as *const u8, iota(0), 104);
			v128 = add_r(v120, mul_r(add_r(mul_r(v122, v124), v25), splat(64u32 as u32)));
			v129 = lda_u64(v33, v61);
			sta_u64(add64(v129, cat_w(v128, R([vdupq_n_u32(0); 2]))), v61, v114);
			v133 = lda_u64(v33, v61);
			sta_u64(add64(v133, cat_w(add_r(v128, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v61, v115);
			v138 = lda_u64(v33, v61);
			v141 = add64(v138, cat_w(add_r(v128, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
			v142 = ld_u64(((cx.fp as u64).wrapping_add(16128)) as *const u8, iota(0), 16);
			sta_u64(v141, v61, v142);
			v144 = lda_u64(v33, v61);
			v147 = add64(v144, cat_w(add_r(v128, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
			v148 = fla((cx.fp as u64).wrapping_add(16136), 16);
			v149 = ld_u64(((cx.fp as u64).wrapping_add(16136)) as *const u8, iota(0), 16);
			sta_u64(v147, v61, v149);
			v151 = lda_u64(v33, v61);
			v154 = add64(v151, cat_w(add_r(v128, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
			v155 = ld_u64(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 16);
			sta_u64(v154, v61, v155);
			v157 = lda_u64(v33, v61);
			v160 = add64(v157, cat_w(add_r(v128, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
			v161 = fla((cx.fp as u64).wrapping_add(17160), 16);
			v162 = ld_u64(((cx.fp as u64).wrapping_add(17160)) as *const u8, iota(0), 16);
			sta_u64(v160, v61, v162);
			v164 = lda_u64(v33, v61);
			sta_u32(add64(v164, cat_w(add_r(v128, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v61, v116);
			return ;
		}
	} else {
		return ;
	}
}

/// `replace_rows_replace_items_inner`, called.
pub(super) unsafe fn ia7ae9ae7d3ceb026(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words2(v114)[first(&v53) & 7] != 0);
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
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `order_passes_items_n`, called.
pub(super) unsafe fn ia7b880c3f103de73(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: bool;
	let mut v28: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: u32;
	'b3: {
		v0 = k;
		v6 = (cx.fp as u64).wrapping_add(7424);
		v7 = (cx.fp as u64).wrapping_add(12032);
		ibb748d7ab8df7bfa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v9 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 144);
		core::ptr::copy((v7 as u64) as *const u8, (v6 as u64) as *mut u8, 144);
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
		v15 = (cx.fp as u64).wrapping_add(7560);
		v16 = ((((v15 as u64)) as *const u8).read_unaligned() != 0);
		if v16 {
			v28 = 0u32;
			break 'b3;
		} else {
			v19 = (cx.fp as u64).wrapping_add(7552);
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			v21 = (cx.fp as u64).wrapping_add(7532);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			v25 = (((v14.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 < v22)) {
				v28 = v22;
				break 'b3;
			} else {
				v28 = 0u32;
				break 'b3;
			}
		}
	}
	return v28;
}

/// `sort_items`, called.
pub(super) unsafe fn ia7cab78970294f36(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v19 = i348dd44e89e8ae42(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `ch_sj`, called.
pub(super) unsafe fn ia8470abda9b9db77(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: R<2>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	v0 = k;
	v6 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v7 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v6, a1);
	v8 = fla((cx.fp as u64).wrapping_add(14080), 80);
	i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v7);
	v10 = fla((cx.fp as u64).wrapping_add(26112), 80);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
	v12 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v8, a1, splat(3u32 as u32));
	return v12;
}

/// `wave_semi_scan`'s chunk of every lane.
pub(super) unsafe fn ia8a7124a2274a11c(cx: Cx) {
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
	i8188733c7e5bdcf5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_wave`, called.
#[inline]
pub(super) unsafe fn ia8d5a36cddb32a8e(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v12: u32;
	let mut v16: u32;
	v1 = k;
	v7 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v12 = (((a0.wrapping_add(((v7.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(((v12.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
	return v16;
}

/// `state_layers`, called.
pub(super) unsafe fn ia8dbbe02af9722bb(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v16: R<2>;
	let mut v27: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(a1 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = cne_r(v12, splat(4294967295u32 as u32));
				v21 = and_r(v18, clt_r(v13, splat(65u32 as u32)));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v27 = bsl_r(v22, add_r(v13, splat(1u32 as u32)), v13);
						v30 = add64(a2, mul64(cat_w(v13, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
						v31 = fla((cx.fp as u64).wrapping_add(6656), 80);
						v32 = (l64(a0)[first(&v22) & 7] as u64);
						v34 = eq64(a0, splat64(v32 as u64));
						v35 = bic_r(v22, v34);
						v36 = any(&v35);
						if v36 {
							i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v22, a0, v12);
							v40 = fla((cx.fp as u64).wrapping_add(18432), 80);
							cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v22, 80);
							break 'b9;
						} else {
							i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v22, v32, v12);
							v44 = fla((cx.fp as u64).wrapping_add(18432), 80);
							cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v22, 80);
							break 'b9;
						}
					}
					cpy(l64(v30), at((cx.fp as u64).wrapping_add(6656), iota(0), 80), &v22, 80);
					if v23 {
						v54 = lda_u32(add64(add64(a2, mul64(cat_w(sub_r(v27, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(80u64 as u64))), splat64(52u64 as u64)), v22);
						v55 = bsl_r(v22, v54, v12);
						(v11, v12, v13) = (v22, v55, v27);
						continue 'l1;
					} else {
						v16 = v27;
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
		return v16;
	}
}

/// `order_open_items`'s chunk of every lane.
pub(super) unsafe fn ia8e598e099b4488f(cx: Cx) {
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
	ie2122e67ac34ef29(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `semi_key`, called.
pub(super) unsafe fn ia933f0a99a4ed34c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	'b3: {
		v2 = k;
		v11 = ib2bfd9b6fbe413e2(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v2, a0, a1, a2, true, a3, a4);
		v12 = v11;
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = ib2bfd9b6fbe413e2(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v14, a0, a1, a2, false, a3, a4);
			v18 = v17;
			v19 = bic_r(v14, v18);
			v21 = bsl_r(v14, bsl_r(v19, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat((1i64 as i32) as u32);
			break 'b3;
		}
	}
	return v24;
}

/// `merge_encruns_items_n`, called.
pub(super) unsafe fn ia94c185cd4f8662e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v55: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v61: u32;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14080);
		ib2f535bb41f40f6d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		v15 = (cx.fp as u64).wrapping_add(20736);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(7628);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(22784);
		id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
		v23 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(25088);
		v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v30);
		v32 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (cx.fp as u64).wrapping_add(28416);
		i74728bf96e0b7f86(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v31, v9, v36);
		v39 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v39 as u64) as *const u8, (v37 as u64) as *mut u8, 104);
		core::ptr::copy((v37 as u64) as *const u8, (v28 as u64) as *mut u8, 104);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v43 = (((v32 as u64)) as *const u64).read_unaligned();
		v45 = (((v43.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v45 != 0u32)) {
			v55 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v49 = (cx.fp as u64).wrapping_add(25168);
				v50 = (((v49 as u64)) as *const u32).read_unaligned();
				v51 = (cx.fp as u64).wrapping_add(25176);
				v52 = (((v51 as u64)) as *const u32).read_unaligned();
				if ((v52 > 1u32)) {
					v57 = (((v51 as u64)) as *const u32).read_unaligned();
					v60 = v57;
					break 'b6;
				} else {
					v60 = 1u32;
					break 'b6;
				}
			}
			v61 = v50.wrapping_mul(v60);
			v55 = v61;
			break 'b3;
		}
	}
	return v55;
}

/// `wave_seed_seed`'s chunk of every lane.
pub(super) unsafe fn ia9a04ee80df00fac(cx: Cx) {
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
	i532575099d18954e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_stats`'s chunk of every lane.
pub(super) unsafe fn ia9acb41f428ffe0a(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i65bd270d363a270d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `ch_arg`, called.
pub(super) unsafe fn ia9ad682418d4b1c3(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v17: i64;
	let mut v19: u32;
	let mut v31: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v67: R<2>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v10 = R([vdupq_n_u32(0); 2]);
		v17 = 0i64;
		v19 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v19 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v23 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v24 = fla((cx.fp as u64).wrapping_add(19200), 352);
			i6f676b13c71b1f9a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v19, 0u32, a1, 1u32, a2);
			v26 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v0, 352);
			v29 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v23);
			(v33, v34, v35, v36, v37, v38, v39, v40) = (v0, v29, splat64(v17 as u64), splat64(v17 as u64), splat64(v17 as u64), splat64(v17 as u64), splat(v9 as u32), v10);
			'l4: loop {
				'b9: {
					v41 = any(&v33);
					if v41 {
						v49 = cne_r(v34, splat(4294967295u32 as u32));
						v50 = and_r(v33, v49);
						v51 = any(&v50);
						if v51 {
							'b12: {
								v54 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v19, v34);
								v55 = fla((cx.fp as u64).wrapping_add(37632), 80);
								i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v54);
								v57 = fla((cx.fp as u64).wrapping_add(49664), 80);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v50, 80);
								v59 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, v55, v34, splat(2u32 as u32));
								v60 = bsl_w(v50, v59, v35);
								v61 = eq64(v60, a3);
								v62 = v61;
								v63 = and_r(v50, v62);
								v64 = any(&v63);
								if v64 {
									v67 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v63, a0, v19, v34);
									i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v63, a0, v67);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v63, 80);
									v70 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v63, v55, v34, splat(3u32 as u32));
									v71 = bsl_w(v63, v70, v36);
									v73 = bsl_r(v63, eq64(v71, a4), v61);
									(v76, v77) = (v73, v71);
									break 'b12;
								} else {
									(v76, v77) = (v61, v36);
									break 'b12;
								}
							}
							'b15: {
								v78 = v76;
								v79 = and_r(v50, v78);
								v80 = any(&v79);
								if v80 {
									v82 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v79, a0, v19, v34);
									i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v79, a0, v82);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v79, 80);
									v85 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v79, v55, v34, splat(4u32 as u32));
									v86 = bsl_w(v79, v85, v37);
									v89 = bsl_r(v79, eq64(v86, splat64(((a5 as i64)) as u64)), v76);
									(v92, v93) = (v89, v86);
									break 'b15;
								} else {
									(v92, v93) = (v76, v37);
									break 'b15;
								}
							}
							'b18: {
								v94 = v92;
								v95 = and_r(v50, v94);
								v96 = any(&v95);
								if v96 {
									v98 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v95, a0, v19, v34);
									i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v95, a0, v98);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v95, 80);
									v101 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v95, v55, v34, splat(5u32 as u32));
									v102 = bsl_w(v95, v101, v38);
									v104 = bsl_r(v95, (lo::<2, 4>(v102)), v39);
									v105 = orr_r(v40, v95);
									(v108, v109, v110) = (v105, v102, v104);
									break 'b18;
								} else {
									(v108, v109, v110) = (v40, v38, v39);
									break 'b18;
								}
							}
							v111 = bic_r(v50, v108);
							v112 = any(&v111);
							if v112 {
								v114 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v111, v23);
								v115 = bsl_r(v111, v114, v34);
								(v33, v34, v35, v36, v37, v38, v39, v40) = (v111, v115, v60, v77, v93, v109, v110, v108);
								continue 'l4;
							} else {
								(v43, v44) = (v108, v110);
								break 'b9;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b9;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b9;
					}
				}
				v45 = bic_r(v0, v43);
				v46 = bsl_r(v45, splat(4294967295u32 as u32), v44);
				v31 = v46;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `clif_f17_group`, called.
pub(super) unsafe fn ia9baab9a11c13eb3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v16: u32;
	let mut v20: R<2>;
	let mut v25: u32;
	let mut v29: R<4>;
	let mut v34: u32;
	v2 = k;
	v11 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = lo::<2, 4>(shr64(mul64(v11, splat64(((v16 as u64)) as u64)), (35u64 as u32) % 64));
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = shl64(cat_w(add_r(splat(v25 as u32), mul_r(v20, splat(64u32 as u32))), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return orr_r(v29, cat_w(sub_r(a3, mul_r(v20, splat(v34 as u32))), R([vdupq_n_u32(0); 2])));
}

/// `wv_first`, called.
pub(super) unsafe fn ia9d4ec999c852086(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = add64(a0, splat64(8u64 as u64));
					v26 = lda_u64(v25, v19);
					v27 = add64(a0, splat64(32u64 as u64));
					v28 = lda_u64(v25, v19);
					v29 = i2cd4e14e28a40993(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `fx_rounds_own`, called.
pub(super) unsafe fn ia9f520541b437b38(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: u32;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v36: bool;
	let mut v40: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = ib160fce2ee2013d5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v16 = (v15 != 4294967295u32);
		if v16 {
			v18 = (v12 != 0u32);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	'b6: {
		if v21 {
			v24 = v14.wrapping_mul(8u32).wrapping_add(v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v32 = (((a0.wrapping_add(((v26.wrapping_add(128u32.wrapping_mul(v24)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (v32 != 0u32);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v21;
			break 'b6;
		}
	}
	'b9: {
		if v36 {
			v40 = v15;
			break 'b9;
		} else {
			v40 = 4294967295u32;
			break 'b9;
		}
	}
	return v40;
}

/// `own_len`, called.
pub(super) unsafe fn iaa677c3874e3e397(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	'b3: {
		v1 = k;
		v9 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
		v10 = v9;
		v11 = and_r(v1, v10);
		v12 = bic_r(v1, v10);
		v14 = lda_u64(add64(a0, splat64(8u64 as u64)), v11);
		v16 = lda_u32(add64(v14, splat64(4u64 as u64)), v11);
		v17 = any(&v12);
		if v17 {
			v19 = lda_u64(a0, v12);
			v21 = lda_u32(add64(a0, splat64(16u64 as u64)), v12);
			v26 = lda_u32(add64(v19, cat_w(add_r(add_r(v21, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v12);
			v27 = bsl_r(v12, v26, v16);
			v30 = v27;
			break 'b3;
		} else {
			v30 = v16;
			break 'b3;
		}
	}
	return v30;
}

/// `clif_rows_at`, called.
pub(super) unsafe fn iaa7767e12afeefe0(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = iafcad3172f383bf4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn iaa7948ee1b57131c(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v61: u64;
	let mut v70: u64;
	let mut v80: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v89: u32;
	let mut v96: u64;
	let mut v98: u64;
	let mut v107: u64;
	let mut v99: u64;
	let mut v108: u64;
	let mut v111: u64;
	let mut v121: u64;
	let mut v116: u32;
	let mut v119: u32;
	let mut v124: u32;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v122: u64;
	let mut v138: u32;
	let mut v140: u32;
	let mut v145: u32;
	let mut v147: i32;
	let mut v148: u32;
	let mut v149: bool;
	let mut v151: u32;
	let mut v133: u32;
	let mut v153: u32;
	let mut v157: u32;
	let mut v155: u32;
	let mut v134: bool;
	let mut v175: u32;
	let mut v178: u64;
	let mut v159: u32;
	let mut v163: u32;
	let mut v161: u32;
	let mut v164: u32;
	let mut v165: u32;
	let mut v166: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v22 = (a3 as u64);
		v24 = (((a2 & 63u32)) as u64);
		v27 = (v22.wrapping_shr(v24 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v29 = 63u32.wrapping_sub(((v27 as u32)));
		v35 = v22.wrapping_sub(1u64.wrapping_shl(((((v29 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v24 as u32));
		v36 = a2.wrapping_add(v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = v36.wrapping_add(v37);
		v39 = (v38 & 63u32);
		v42 = (v35.wrapping_shr(((v39 as u64)) as u32) as u32);
		v44 = v29.wrapping_shl(2u32 as u32).wrapping_add(v42);
		if ((v39 < 32u32)) {
			v48 = 1u32.wrapping_shl(((v38 & 31u32)) as u32);
			v51 = v48;
			break 'b3;
		} else {
			v51 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v53 = v51.wrapping_add(((18446744073709551615u64 as u32)));
		v55 = (((v35 as u32)) & v53);
		v61 = (((a0.wrapping_add(((a1.wrapping_add(v44.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v61 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v70 = ieab2213b28b1bec6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1.wrapping_add(((((v61 as u32)) & v37))), v55);
			v80 = v70;
			break 'b6;
		} else {
			'b11: {
				v74 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v75 = ic289ab779ac8d4e9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1, a2, a3);
				if ((((((v74 == 4u32)) as i32)) != (0i64 as i32))) {
					'b12: {
						v84 = (((a0.wrapping_add(((v75 as u64))) as u64)) as *const u32).read_unaligned();
						v85 = (v84 as u64);
						v89 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((((v89 == 0u32)) as i32)) != (0i64 as i32))) {
							v107 = v85;
							break 'b12;
						} else {
							'b15: {
								if ((((((v89 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
									v111 = (((v84 as i32)) as u64);
									v121 = v111;
									break 'b15;
								} else {
									v116 = a1.wrapping_add((((((v89 as i32)) as u32)).wrapping_shl(3u32 as u32)));
									v119 = (((a0.wrapping_add(((v116 as u64))) as u64)) as *const u32).read_unaligned();
									(v124, v125, v126, v127, v128) = (0u32, v119, v10, v10, v10);
									'l16: loop {
										'b21: {
											if ((((((v124 < v125)) as i32)) != (0i64 as i32))) {
												'b22: {
													v138 = v124.wrapping_add(v125.wrapping_sub(v124).wrapping_shr(1u32 as u32));
													v140 = if any(&v4) { v138.wrapping_shl(3u32 as u32) } else { v126 };
													v145 = (((a0.wrapping_add(((v116.wrapping_add(v140).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v147 = (((v145 <= a3)) as i32);
													v148 = v138.wrapping_add(1u32);
													v149 = (v147 != (0i64 as i32));
													if v149 {
														v153 = if any(&v4) { v148 } else { v127 };
														v157 = v153;
														break 'b22;
													} else {
														v155 = if any(&v4) { v124 } else { v127 };
														v157 = v155;
														break 'b22;
													}
												}
												'b27: {
													if v149 {
														v159 = if any(&v4) { v125 } else { v128 };
														v163 = v159;
														break 'b27;
													} else {
														v161 = if any(&v4) { v138 } else { v128 };
														v163 = v161;
														break 'b27;
													}
												}
												v164 = if any(&v4) { v157 } else { v124 };
												v165 = if any(&v4) { v163 } else { v125 };
												v166 = any(&v4);
												if v166 {
													(v124, v125, v126, v127, v128) = (v164, v165, v140, v157, v163);
													continue 'l16;
												} else {
													v133 = 0u32;
													break 'b21;
												}
											} else {
												v151 = if any(&v4) { v124 } else { 0u32 };
												v133 = v151;
												break 'b21;
											}
										}
										v134 = any(&v4);
										if v134 {
											v175 = (((a0.wrapping_add(((v116.wrapping_add(v133.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											v178 = ((((v175 as u64)).wrapping_shl(32u64 as u32)) | v85);
											v121 = v178;
											break 'b15;
										} else {
											v121 = 0u64;
											break 'b15;
										}
									}
								}
							}
							v122 = if any(&v4) { v121 } else { 0u64 };
							v107 = v122;
							break 'b12;
						}
					}
					v108 = if any(&v4) { v107 } else { 0u64 };
					v98 = v108;
					break 'b11;
				} else {
					v96 = (((a0.wrapping_add(((v75 as u64))) as u64)) as *const u64).read_unaligned();
					v98 = v96;
					break 'b11;
				}
			}
			v99 = if any(&v4) { v98 } else { 0u64 };
			v80 = v99;
			break 'b6;
		}
	}
	return v80;
}

/// `clif_f17_end_of`, called.
#[inline]
pub(super) unsafe fn iaa9e27404cce2c9c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = i5446b50c181b3baf(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i1ffcb449ebb69a85(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `doc_of`, called.
pub(super) unsafe fn iaab83d3eb333f8c5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<2>;
	let mut v9: u64;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	v3 = k;
	v9 = (cx.fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v9 as u64) as *mut u8, 32);
	v12 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v13 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v12);
	v14 = (((v9 as u64)) as *const u64).read_unaligned();
	v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v16);
	v18 = (cx.fp as u64).wrapping_add(6160);
	v19 = (((v18 as u64)) as *const u64).read_unaligned();
	v20 = (cx.fp as u64).wrapping_add(6168);
	v21 = (((v20 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v24 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v23);
	v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(20224), 168);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v13.wrapping_add(((v14 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(20224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(20232), 168);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v17.wrapping_add(((v19 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(20232)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(20240), 168);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v24 as u64), |j| (((cx.fp as u64).wrapping_add(20240)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(20248), 168);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v27 as u64), |j| (((cx.fp as u64).wrapping_add(20248)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v40 = ld_u64(((cx.fp as u64).wrapping_add(20232)) as *const u8, iota(0), 168);
	i0ba56d3dad366b63(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, v40, splat64(v21 as u64), add64(v28, splat64(32u64 as u64)));
	v43 = fla((cx.fp as u64).wrapping_add(25600), 168);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(20224), &v3, 168);
	v45 = fla((cx.fp as u64).wrapping_add(7168), 168);
	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(25600), &v3, 168);
	v47 = fla((cx.fp as u64).wrapping_add(12800), 168);
	cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(7168), &v3, 168);
	return ;
}

/// `wave_source_scan_inner`, called.
pub(super) unsafe fn iaabb6f3a8016ebb2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v43: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v166: u32;
	let mut v171: R<2>;
	let mut v172: u32;
	let mut v175: u32;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v207: u32;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v188: u32;
	let mut v189: bool;
	let mut v218: u32;
	let mut v213: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v203: R<2>;
	let mut v194: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v223: u32;
	let mut v224: u32;
	let mut v229: u64;
	let mut v230: bool;
	let mut v239: u64;
	let mut v240: bool;
	let mut v247: u32;
	let mut v248: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v277: u64;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v280: u32;
	let mut v285: R<2>;
	let mut v286: u32;
	let mut v289: u32;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v355: u64;
	let mut v356: R<4>;
	let mut v357: u64;
	let mut v360: u64;
	let mut v361: R<4>;
	let mut v362: u64;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v305: u32;
	let mut v306: bool;
	let mut v344: R<2>;
	let mut v309: u32;
	let mut v310: R<2>;
	let mut v311: u32;
	let mut v316: R<2>;
	let mut v317: u32;
	let mut v319: u64;
	let mut v324: R<2>;
	let mut v326: u32;
	let mut v327: R<2>;
	let mut v328: u32;
	let mut v333: R<2>;
	let mut v334: u32;
	let mut v336: u64;
	let mut v341: R<2>;
	v13 = k;
	v43 = 0u32;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v131);
				v134 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v134);
				v137 = (((v135.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v139 = (((v132.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v140 = 4u32.wrapping_add(v139);
				v141 = (((v80 as u64)) as *const u32).read_unaligned();
				(v144, v145, v146, v147, v148, v149, v150) = (v126, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v151 = any(&v144);
						if v151 {
							v158 = clt_r(v145, splat(v137 as u32));
							v159 = and_r(v144, v158);
							v160 = any(&v159);
							if v160 {
								'b23: {
									v164 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v165 = bsl_r(v159, splat(v164 as u32), v146);
									v166 = v164;
									v171 = bsl_r(v159, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v166 as u32), v145), splat(3u32 as u32)))), v147);
									v172 = (words2(v171)[first(&v159) & 7] as u32);
									v175 = (((v135.wrapping_add(((v172 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v175.wrapping_shr(28u32 as u32) != 1u32)) {
										(v182, v183, v184) = (v148, v149, v150);
										break 'b23;
									} else {
										if v160 {
											v188 = (words2(v145)[first(&v159) & 7] as u32);
											v189 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v159, v132, v135, v188, v141);
											if v189 {
												v194 = bsl_r(v159, add_r(v148, splat(((v175 & 268435455u32)) as u32)), v148);
												(v182, v183, v184) = (v194, v149, v150);
												break 'b23;
											} else {
												v198 = bsl_r(v159, add_r(v149, splat(((v175 & 268435455u32)) as u32)), v149);
												v200 = bsl_r(v159, add_r(v150, splat(1u32 as u32)), v150);
												(v182, v183, v184) = (v148, v198, v200);
												break 'b23;
											}
										} else {
											(v182, v183, v184) = (v148, v149, v150);
											break 'b23;
										}
									}
								}
								v185 = bic_r(v159, v125);
								v186 = any(&v185);
								if v186 {
									v203 = bsl_r(v185, add_r(v145, splat(1u32 as u32)), v145);
									(v144, v145, v146, v147, v148, v149, v150) = (v185, v203, v165, v171, v182, v183, v184);
									continue 'l13;
								} else {
									(v153, v154, v155) = (v183, v182, v184);
									break 'b18;
								}
							} else {
								(v153, v154, v155) = (v149, v148, v150);
								break 'b18;
							}
						} else {
							(v153, v154, v155) = (v149, v148, v150);
							break 'b18;
						}
					}
					if v127 {
						'b32: {
							v207 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v207 != 0u32)) {
								v218 = 0u32;
								break 'b32;
							} else {
								v213 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v214 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v213);
								v216 = (((v214.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v218 = v216;
								break 'b32;
							}
						}
						v219 = v77.wrapping_add(28u64);
						v220 = (((v219 as u64)) as *const u32).read_unaligned();
						v221 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v220);
						v223 = (((v221.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v224 = 4u32.wrapping_mul(v140);
						v229 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v224 as u32), add_r(splat(v218 as u32), v153))), R([vdupq_n_u32(0); 2])))[first(&v126) & 7] as u64);
						v230 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 4u32, v229);
						if ((!v230)) {
							return ;
						} else {
							if v127 {
								v239 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v224 as u32), add_r(splat(v223 as u32), v154))), R([vdupq_n_u32(0); 2])))[first(&v126) & 7] as u64);
								v240 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 7u32, v239);
								if ((!v240)) {
									return ;
								} else {
									if v127 {
										v247 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v248 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v247);
										v249 = (((v219 as u64)) as *const u32).read_unaligned();
										v250 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v249);
										v252 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v253 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v252);
										(v256, v257, v258, v259, v260, v261, v262, v263, v264, v265) = (v126, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v223 as u32), splat(v43 as u32), splat(v43 as u32), splat(v218 as u32));
										'l41: loop {
											'b46: {
												v266 = any(&v256);
												if v266 {
													v272 = clt_r(v257, splat(v137 as u32));
													v273 = and_r(v256, v272);
													v274 = any(&v273);
													if v274 {
														'b51: {
															v277 = v135.wrapping_add(324u64);
															v278 = (((v277 as u64)) as *const u32).read_unaligned();
															v279 = bsl_r(v273, splat(v278 as u32), v258);
															v280 = v278;
															v285 = bsl_r(v273, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v280 as u32), v257), splat(3u32 as u32)))), v259);
															v286 = (words2(v285)[first(&v273) & 7] as u32);
															v289 = (((v135.wrapping_add(((v286 as u64))) as u64)) as *const u32).read_unaligned();
															if ((v289.wrapping_shr(28u32 as u32) != 1u32)) {
																(v296, v297, v298, v299, v300, v301) = (v260, v261, v262, v263, v264, v265);
																break 'b51;
															} else {
																if v274 {
																	v305 = (words2(v257)[first(&v273) & 7] as u32);
																	v306 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v273, v132, v135, v305, v141);
																	if v306 {
																		v309 = (((v277 as u64)) as *const u32).read_unaligned();
																		v310 = bsl_r(v273, splat(v309 as u32), v260);
																		v311 = v309;
																		v316 = bsl_r(v273, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v311 as u32), v257), splat(3u32 as u32)))), v261);
																		v317 = (words2(v316)[first(&v273) & 7] as u32);
																		v319 = v135.wrapping_add(((v317 as u64)));
																		(((v319 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(268435456u32 as u32), v262))[last(&v273)] as u32));
																		v324 = bsl_r(v273, add_r(v262, splat(((v289 & 268435455u32)) as u32)), v262);
																		(v296, v297, v298, v299, v300, v301) = (v310, v316, v324, v263, v264, v265);
																		break 'b51;
																	} else {
																		v326 = (((v277 as u64)) as *const u32).read_unaligned();
																		v327 = bsl_r(v273, splat(v326 as u32), v263);
																		v328 = v326;
																		v333 = bsl_r(v273, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v328 as u32), v257), splat(3u32 as u32)))), v264);
																		v334 = (words2(v333)[first(&v273) & 7] as u32);
																		v336 = v135.wrapping_add(((v334 as u64)));
																		(((v336 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(268435456u32 as u32), v265))[last(&v273)] as u32));
																		v341 = bsl_r(v273, add_r(v265, splat(((v289 & 268435455u32)) as u32)), v265);
																		(v296, v297, v298, v299, v300, v301) = (v260, v261, v262, v327, v333, v341);
																		break 'b51;
																	}
																} else {
																	(v296, v297, v298, v299, v300, v301) = (v260, v261, v262, v263, v264, v265);
																	break 'b51;
																}
															}
														}
														v302 = bic_r(v273, v125);
														v303 = any(&v302);
														if v303 {
															v344 = bsl_r(v302, add_r(v257, splat(1u32 as u32)), v257);
															(v256, v257, v258, v259, v260, v261, v262, v263, v264, v265) = (v302, v344, v279, v285, v296, v297, v298, v299, v300, v301);
															continue 'l41;
														} else {
															(v268, v269) = (v301, v298);
															break 'b46;
														}
													} else {
														(v268, v269) = (v265, v262);
														break 'b46;
													}
												} else {
													(v268, v269) = (v265, v262);
													break 'b46;
												}
											}
											if v127 {
												(((v248.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v268)[last(&v126)] as u32));
												(((v248.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												(((v250.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v269)[last(&v126)] as u32));
												(((v250.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												v355 = v253.wrapping_add(336u64);
												v356 = cat_w(v155, R([vdupq_n_u32(0); 2]));
												v357 = (((v355 as u64)) as *const u64).read_unaligned();
												(((v355 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v357 as u64), v356))[last(&v126)] as u64));
												v360 = v253.wrapping_add(328u64);
												v361 = cat_w(v153, R([vdupq_n_u32(0); 2]));
												v362 = (((v360 as u64)) as *const u64).read_unaligned();
												(((v360 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v362 as u64), v361))[last(&v126)] as u64));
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

/// `state_owner`, called.
pub(super) unsafe fn iaaea363111286775(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v5: u32;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v23: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v5 = 0u32;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20, v21, v22) = (v0, a1, splat(v5 as u32), splat(v5 as u32), v4);
			'l3: loop {
				'b9: {
					v23 = any(&v18);
					if v23 {
						v29 = cne_r(v19, splat(4294967295u32 as u32));
						v30 = and_r(v18, v29);
						v31 = any(&v30);
						if v31 {
							'b12: {
								v34 = fla((cx.fp as u64).wrapping_add(6400), 80);
								v35 = fla((cx.fp as u64).wrapping_add(8960), 80);
								v36 = (l64(a0)[first(&v30) & 7] as u64);
								v38 = eq64(a0, splat64(v36 as u64));
								v39 = bic_r(v30, v38);
								v40 = any(&v39);
								if v40 {
									i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v30, a0, v19);
									v44 = fla((cx.fp as u64).wrapping_add(20992), 80);
									cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v30, 80);
									break 'b12;
								} else {
									i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v30, v36, v19);
									v48 = fla((cx.fp as u64).wrapping_add(20992), 80);
									cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v30, 80);
									break 'b12;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(8960), &v30, 80);
							v52 = fla((cx.fp as u64).wrapping_add(6444), 80);
							v53 = ld_u32(((cx.fp as u64).wrapping_add(6444)) as *const u8, iota(0), 80);
							v55 = cge_r(a2, v53);
							v56 = and_r(v30, v55);
							v57 = fla((cx.fp as u64).wrapping_add(6448), 80);
							v58 = ld_u32(((cx.fp as u64).wrapping_add(6448)) as *const u8, iota(0), 80);
							v60 = clt_r(a2, v58);
							v61 = and_r(v56, v60);
							v62 = bic_r(v56, v60);
							v64 = bsl_r(v62, splat(4294967295u32 as u32), bsl_r(v61, v19, v20));
							v65 = bsl_r(v56, v64, v21);
							v66 = orr_r(v22, v56);
							v67 = bic_r(v30, v66);
							v68 = fla((cx.fp as u64).wrapping_add(6452), 80);
							v69 = ld_u32(((cx.fp as u64).wrapping_add(6452)) as *const u8, iota(0), 80);
							v70 = bsl_r(v67, v69, v19);
							(v18, v19, v20, v21, v22) = (v67, v70, v64, v65, v66);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v25 = bic_r(v0, v22);
				v26 = bsl_r(v25, splat(4294967295u32 as u32), v21);
				v16 = v26;
				break 'b4;
			}
		} else {
			v14 = i15b0aec17bb431b2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

/// `clif_rows_at`, called.
pub(super) unsafe fn iab8b8f7cfb59d185(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<2>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i4f36fb543f578f54(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `probe_may`, called.
pub(super) unsafe fn iaba30877bd05bbfe(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v8: R<2>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v23: bool;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v54: u32;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v62: R<2>;
	let mut v71: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: u64;
	let mut v103: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v112: R<2>;
	let mut v115: i64;
	let mut v116: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v127: i64;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v148: u32;
	let mut v144: u64;
	let mut v128: R<2>;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v164: R<2>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v145: u64;
	let mut v146: i64;
	let mut v167: u32;
	let mut v140: i64;
	let mut v142: u64;
	let mut v154: u32;
	let mut v157: u32;
	'b4: {
		v8 = k;
		v12 = 0u32;
		v13 = R([vdupq_n_u32(0); 2]);
		v23 = false;
		v24 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
		v25 = v24.wrapping_add(432u64);
		v27 = (((v25.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v27)) {
			(v30, v31, v32, v33, v34) = (v8, splat(0u32 as u32), splat(v12 as u32), v13, splat(if v23 { u32::MAX } else { 0 }));
			'l3: loop {
				v36 = add_r(splat(64u32 as u32), mul_r(v31, splat(16u32 as u32)));
				v37 = add_r(v36, splat(4u32 as u32));
				v40 = ld_u32(base_on(&v30, 0u64.wrapping_add((v25 as u64))), ix_on(v30, v37), 1);
				v42 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v31));
				v45 = ld_u64(base_on(&v30, 0u64.wrapping_add((v24 as u64))), ix_on(v30, v42), 1);
				v48 = ld_u32(base_on(&v30, 0u64.wrapping_add((v25 as u64))), ix_on(v30, v36), 1);
				v50 = cne_r(and_r(v48, splat(16u32 as u32)), splat(0u32 as u32));
				v51 = v50;
				v52 = and_r(v30, v51);
				v53 = a0.wrapping_add(300u64);
				v54 = (((base_on(&v52, (v53 as u64)) as u64)) as *const u32).read_unaligned();
				v56 = and_r(v50, ceq_r(v40, splat(v54 as u32)));
				v58 = and_r(v56, ne64(v45, splat64(0u64 as u64)));
				(v67, v68, v69, v70) = (v30, splat(0u32 as u32), v58, v32);
				'l5: loop {
					'b10: {
						v71 = any(&v67);
						if v71 {
							v85 = and_r(clt_r(v68, v40), v69);
							v86 = and_r(v67, v85);
							v87 = any(&v86);
							if v87 {
								v91 = add_r(add_r(v36, splat(8u32 as u32)), v68);
								v94 = ld_u8((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v86, v91), 1);
								v95 = v94;
								v97 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
								v103 = bsl_r(v86, and_r((lo::<2, 4>(shrv64(splat64(v97 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v68), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v70);
								v104 = (words2(v103)[first(&v86) & 7] as u32);
								v106 = bsl_r(v86, ceq_r(v95, splat(v104 as u32)), v69);
								v107 = bic_r(v86, v33);
								v108 = any(&v107);
								if v108 {
									v112 = bsl_r(v107, add_r(v68, splat(1u32 as u32)), v68);
									(v67, v68, v69, v70) = (v107, v112, v106, v103);
									continue 'l5;
								} else {
									(v73, v74) = (v106, v103);
									break 'b10;
								}
							} else {
								(v73, v74) = (v69, v70);
								break 'b10;
							}
						} else {
							(v73, v74) = (v69, v70);
							break 'b10;
						}
					}
					'b17: {
						v75 = bic_r(v30, v33);
						v77 = ceq_r(v73, R([vdupq_n_u32(0); 2]));
						v78 = and_r(v75, v77);
						v79 = bic_r(v75, v78);
						v80 = bic_r(v79, v33);
						v81 = any(&v80);
						if v81 {
							'b20: {
								v115 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v80, a0, 0u32);
								v116 = (((v53 as u64)) as *const u32).read_unaligned();
								if ((v116 > 1u32)) {
									'b25: {
										if v81 {
											v148 = (((v53 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v148)) {
												(v138, v139) = (2611923443488327891u64, 0u32);
												'l28: loop {
													v140 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v80, a0, v139);
													v142 = i951695fbf460dc20(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v80, 0u64, 0u32, v138, ((v140 as u64)));
													if v81 {
														v154 = v139.wrapping_add(1u32);
														if v81 {
															v157 = (((v53 as u64)) as *const u32).read_unaligned();
															if ((v154 < v157)) {
																(v138, v139) = (v142, v154);
																continue 'l28;
															} else {
																v144 = v142;
																break 'b25;
															}
														} else {
															v144 = v142;
															break 'b25;
														}
													} else {
														v144 = v142;
														break 'b25;
													}
												}
											} else {
												v144 = 2611923443488327891u64;
												break 'b25;
											}
										} else {
											v144 = 2611923443488327891u64;
											break 'b25;
										}
									}
									v145 = i951695fbf460dc20(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v80, 0u64, 0u32, v144, 24301u64);
									v146 = (v145 as i64);
									v127 = v146;
									break 'b20;
								} else {
									v127 = v115;
									break 'b20;
								}
							}
							v128 = lo::<2, 4>(v45);
							v130 = ia185c6e68c528fa5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v80, 0u64, 0u32, ((v127 as u64)));
							v131 = ife4cf0419d353a6a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v80, v24, v128, v130);
							v133 = ceq_r(v131, splat(0u32 as u32));
							v134 = and_r(v80, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v34);
							v136 = orr_r(v33, v134);
							(v120, v121) = (v136, v135);
							break 'b17;
						} else {
							(v120, v121) = (v33, v34);
							break 'b17;
						}
					}
					v122 = bic_r(v30, v120);
					v123 = any(&v122);
					if v123 {
						v164 = bsl_r(v122, add_r(v31, splat(1u32 as u32)), v31);
						if v123 {
							v167 = (words2(v164)[first(&v122) & 7] as u32);
							if ((v167 < v27)) {
								(v30, v31, v32, v33, v34) = (v122, v164, v74, v120, v121);
								continue 'l3;
							} else {
								(v60, v61) = (v120, v121);
								break 'b4;
							}
						} else {
							(v60, v61) = (v120, v121);
							break 'b4;
						}
					} else {
						(v60, v61) = (v120, v121);
						break 'b4;
					}
				}
			}
		} else {
			(v60, v61) = (v13, splat(if v23 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v62 = bic_r(v8, v60);
	return bsl_r(v62, splat(if true { u32::MAX } else { 0 }), v61);
}

/// `merge_xpasses`'s chunk of every lane.
pub(super) unsafe fn iabd826b4db1c5ba7(cx: Cx) {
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
	id8b20797ca6707bb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_xpasses_again`'s chunk of every lane.
pub(super) unsafe fn iac4145e56a6b0187(cx: Cx) {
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
	ifdd7f3829731b1a5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_put`, called.
pub(super) unsafe fn iac7cc660c3666265(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: i64, a3: i64, a4: R<4>, a5: i64, a6: R<4>, a7: R<4>) {
	let mut v1: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64).wrapping_add(3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, a5);
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				i51d61f03528b7489(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `k0_pass_clear_items_n`, called.
pub(super) unsafe fn iac91f2a7828db66d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
			v30 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
			v53 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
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
			v76 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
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
			v99 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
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
			v122 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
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
			v145 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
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
			v168 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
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
			v191 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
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

/// `member_kills`, called.
pub(super) unsafe fn iacb7a76ffffa0921(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: i32;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	'b5: {
		v0 = k;
		v7 = 0i32;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
				v21 = v20;
				v22 = and_r(v0, v21);
				v23 = bic_r(v0, v21);
				v24 = any(&v22);
				if v24 {
					v30 = ie8d09ae7ae9f9114(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v22, a0, a1, a3);
					v32 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v30.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
					v35 = v32;
					break 'b6;
				} else {
					v35 = splat(v7 as u32);
					break 'b6;
				}
			}
			'b9: {
				v36 = any(&v23);
				if v36 {
					v38 = if0fd8b3d9d9cfb0e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v23, a0, a2, a3);
					v40 = bsl_r(v23, and_r(v38, splat(1)), v35);
					v43 = v40;
					break 'b9;
				} else {
					v43 = v35;
					break 'b9;
				}
			}
			v44 = cne_r(v43, R([vdupq_n_u32(0); 2]));
			v28 = v44;
			break 'b5;
		} else {
			v26 = i13d119f5fd15811f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `wv_fits`, called.
pub(super) unsafe fn iacc09753dc725673(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v13: u32;
	let mut v15: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v41: R<2>;
	let mut v49: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v76: R<4>;
	let mut v80: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v15 = false;
		v26 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v27 = and_r(v26, splat(255u32 as u32));
		v31 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v32 = i6825ca1c8113a41c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v27, a6);
		v34 = ceq_r(v32, R([vdupq_n_u32(0); 2]));
		v35 = and_r(v2, v34);
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			(v43, v44, v45, v46, v47, v48) = (v36, splat(0u32 as u32), splat(v13 as u32), splat(if false { u32::MAX } else { 0 }), v35, splat(if v15 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v49 = any(&v43);
					if v49 {
						v57 = clt_r(v44, v31);
						v58 = and_r(v43, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v66 = bsl_r(v58, add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v44)))), v45);
								v68 = add64(a0, cat_w(v66, R([vdupq_n_u32(0); 2])));
								v69 = lda_u32(v68, v58);
								v71 = ceq_r(v69, splat(3u32 as u32));
								v72 = and_r(v58, v71);
								v73 = any(&v72);
								if v73 {
									v76 = id3fef231060c4bf9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, a0, a1, a2, v27, a6, v44);
									v80 = lda_u32(add64(a0, cat_w(add_r(v66, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v72);
									v83 = id3fef231060c4bf9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, a0, a1, a2, v27, a6, and_r(R(core::array::from_fn(|r| vshlq_u32(v80.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v85 = ne64(v76, v83);
									v86 = and_r(v72, v85);
									v87 = bsl_r(v86, splat(if false { u32::MAX } else { 0 }), v46);
									v88 = orr_r(v47, v86);
									v89 = bic_r(v72, v88);
									(v92, v93, v94) = (v89, v88, v87);
									break 'b12;
								} else {
									(v92, v93, v94) = (v10, v47, v46);
									break 'b12;
								}
							}
							'b17: {
								v95 = bic_r(v58, v92);
								v96 = bic_r(v95, v93);
								v97 = any(&v96);
								if v97 {
									'b18: {
										v99 = lda_u32(v68, v96);
										v100 = ceq_r(v99, splat(2u32 as u32));
										v102 = orr_r(v100, ceq_r(v99, splat(4u32 as u32)));
										v105 = bsl_r(v96, orr_r(v102, ceq_r(v99, splat(5u32 as u32))), v48);
										v106 = v105;
										v107 = and_r(v96, v106);
										v108 = any(&v107);
										if v108 {
											v117 = id3fef231060c4bf9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v107, a0, a1, a2, v27, a6, v44);
											v118 = i0f22a31ca8a05b5e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v107, a0, a1, a2, a3, a4, v66);
											v120 = bsl_r(v107, ne64(v117, v118), v105);
											v123 = v120;
											break 'b18;
										} else {
											v123 = v105;
											break 'b18;
										}
									}
									v124 = v123;
									v125 = and_r(v96, v124);
									v126 = bsl_r(v125, splat(if false { u32::MAX } else { 0 }), v94);
									v127 = orr_r(v93, v125);
									(v111, v112, v113) = (v127, v126, v105);
									break 'b17;
								} else {
									(v111, v112, v113) = (v93, v94, v48);
									break 'b17;
								}
							}
							v114 = bic_r(v58, v111);
							v115 = any(&v114);
							if v115 {
								v130 = bsl_r(v114, add_r(v44, splat(1u32 as u32)), v44);
								(v43, v44, v45, v46, v47, v48) = (v114, v130, v66, v112, v111, v113);
								continue 'l3;
							} else {
								(v51, v52) = (v111, v112);
								break 'b9;
							}
						} else {
							(v51, v52) = (v47, v46);
							break 'b9;
						}
					} else {
						(v51, v52) = (v47, v46);
						break 'b9;
					}
				}
				v53 = bic_r(v36, v51);
				v54 = bsl_r(v53, splat(if true { u32::MAX } else { 0 }), v52);
				v41 = v54;
				break 'b4;
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

