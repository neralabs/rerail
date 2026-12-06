//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `phase_enckeys`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id926e9a12ebccc13(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v15: i64;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v236: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: i64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v95: u64;
	let mut v97: i64;
	let mut v98: R<2>;
	let mut v101: u64;
	let mut v105: u64;
	let mut v107: i64;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v237: u64;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v149: R<2>;
	let mut v154: R<2>;
	let mut v159: R<2>;
	let mut v164: R<2>;
	let mut v169: R<2>;
	let mut v232: R<1>;
	'b3: {
		v3 = k;
		v15 = 0i64;
		v25 = add64(a0, splat64(340u64 as u64));
		v26 = lda_u32(v25, v3);
		v27 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v26); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v28 = lda_u32(v25, v3);
		v30 = and_r(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v28); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(1));
		v31 = lda_u32(v25, v3);
		v33 = R(core::array::from_fn(|r| vshlq_u32(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v31); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])).0[r], vdupq_n_s32(-1))));
		v34 = fla((fp as u64).wrapping_add(12544), 4);
		v236 = (fp as u64).wrapping_add(12544);
		v35 = add64(a0, splat64(248u64 as u64));
		v36 = fla((fp as u64).wrapping_add(13568), 4);
		v37 = (l64(v35)[first(&v3) & 15] as u64);
		v39 = eq64(v35, splat64(v37 as u64));
		v40 = bic_r(v3, v39);
		v41 = any(&v40);
		if v41 {
			ie7a8fe13aa1c8a46(cx, fp.wrapping_add(22016), v3, v35, v33, v30);
			v44 = fla((fp as u64).wrapping_add(27136), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		} else {
			i28f7267e32504b5c(cx, fp.wrapping_add(22016), v3, v37, v33, v30);
			v48 = fla((fp as u64).wrapping_add(27136), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		}
	}
	cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(13568), &v3, 32);
	v53 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r))));
	v54 = mul_r(v27, splat(128u32 as u32));
	v55 = add_r(v54, splat(128u32 as u32));
	v57 = clt_r(v53, v55);
	v58 = bic_r(v3, v57);
	v59 = bsl_r(v58, v55, v53);
	v61 = cge_r(v54, v59);
	v62 = and_r(v3, v61);
	v63 = bic_r(v3, v62);
	v64 = any(&v63);
	if v64 {
		'b8: {
			v66 = i1bff5ee5f6869b13(cx, fp.wrapping_add(22016), v63, a0, v236, splat(0u32 as u32));
			v68 = i1bff5ee5f6869b13(cx, fp.wrapping_add(22016), v63, a0, v236, sub_r(v53, splat(1u32 as u32)));
			v69 = i9cf42eff044d3b73(cx, fp.wrapping_add(22016), v63, v66, v68, v53);
			v70 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v72 = cgt_r(v54, splat(0u32 as u32));
			v73 = and_r(v63, v72);
			v74 = bic_r(v63, v72);
			v75 = any(&v73);
			if v75 {
				v79 = i1bff5ee5f6869b13(cx, fp.wrapping_add(22016), v73, a0, v236, sub_r(v54, splat(1u32 as u32)));
				v82 = v79;
				break 'b8;
			} else {
				v82 = splat64(v15 as u64);
				break 'b8;
			}
		}
		v83 = bsl_w(v74, splat64((0i64 as i64) as u64), v82);
		v84 = fla((fp as u64).wrapping_add(16384), 16);
		v85 = (!0u64);
		v86 = (fp as u64).wrapping_add(22528);
		v87 = v86.wrapping_add(0u64);
		(((v87 as u64)) as *mut u64).write_unaligned(v85);
		v89 = v86.wrapping_add(8u64);
		(((v89 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v91 = (fp as u64).wrapping_add(16896);
		core::ptr::copy((v86 as u64) as *const u8, (v91 as u64) as *mut u8, 16);
		cpy(at((fp as u64).wrapping_add(16384), iota(0), 16), [(v86 as u64); 16], &v63, 16);
		v95 = (((v91.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v97 = (((v91.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v98 = fla((fp as u64).wrapping_add(17408), 16);
		(((v87 as u64)) as *mut u64).write_unaligned(0u64);
		(((v89 as u64)) as *mut i64).write_unaligned(v70);
		v101 = (fp as u64).wrapping_add(17920);
		core::ptr::copy((v86 as u64) as *const u8, (v101 as u64) as *mut u8, 16);
		cpy(at((fp as u64).wrapping_add(17408), iota(0), 16), [(v86 as u64); 16], &v63, 16);
		v105 = (((v101.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v107 = (((v101.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		(v109, v110, v111, v112, v113, v114, v115, v116, v117, v118) = (v63, v54, splat64((9223372036854775807i64 as i64) as u64), splat64(v70 as u64), v83, splat(0u32 as u32), splat64(v95 as u64), splat64(v97 as u64), splat64(v105 as u64), splat64(v107 as u64));
		'l9: loop {
			'b14: {
				v119 = any(&v109);
				if v119 {
					v176 = clt_r(v110, v59);
					v177 = and_r(v109, v176);
					v178 = any(&v177);
					if v178 {
						v181 = i1bff5ee5f6869b13(cx, fp.wrapping_add(22016), v177, a0, v236, v110);
						v183 = lt64s(v181, v111);
						v184 = bic_r(v177, v183);
						v186 = bsl_w(v177, bsl_w(v184, v111, v181), v111);
						v188 = lt64s(v112, v181);
						v189 = bic_r(v177, v188);
						v191 = bsl_w(v177, bsl_w(v189, v112, v181), v112);
						v192 = ceq_r(v110, splat(0u32 as u32));
						v195 = orr_r(v192, ne64(v181, v113));
						v196 = bic_r(v177, v195);
						v199 = bsl_r(v177, add_r(v114, bsl_r(v196, splat(0u32 as u32), splat(1u32 as u32))), v114);
						v200 = bsl_w(v177, v181, v113);
						v201 = fla((fp as u64).wrapping_add(19200), 4);
						v237 = (fp as u64).wrapping_add(19200);
						v202 = fla((fp as u64).wrapping_add(19712), 4);
						i4130c74ba0a3529f(cx, fp.wrapping_add(22016), v177, v181, v66, v110, v69);
						v204 = fla((fp as u64).wrapping_add(26624), 4);
						cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(26624), &v177, 16);
						v207 = fla((fp as u64).wrapping_add(20224), 16);
						iec68bfd5ae54a94e(cx, fp.wrapping_add(22016), v177, v84, v237);
						v209 = fla((fp as u64).wrapping_add(23552), 16);
						cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(23552), &v177, 16);
						cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(23552), &v177, 16);
						v213 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v215 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v216 = bsl_w(v177, v213, v115);
						v217 = bsl_w(v177, v215, v116);
						v218 = fla((fp as u64).wrapping_add(20736), 16);
						i8685fecf5843d794(cx, fp.wrapping_add(22016), v177, v98, v237);
						cpyb((fp as u64).wrapping_add(20736), (fp as u64).wrapping_add(23552), &v177, 16);
						cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(23552), &v177, 16);
						v223 = ld_u64(((fp as u64).wrapping_add(20736).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v225 = ld_u64(((fp as u64).wrapping_add(20736).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v226 = bsl_w(v177, v223, v117);
						v227 = bsl_w(v177, v225, v118);
						v228 = bic_r(v177, v62);
						v229 = any(&v228);
						if v229 {
							v232 = add_r(v110, splat(1u32 as u32));
							(v109, v110, v111, v112, v113, v114, v115, v116, v117, v118) = (v228, v232, v186, v191, v200, v199, v216, v217, v226, v227);
							continue 'l9;
						} else {
							(v121, v122, v123, v124, v125, v126, v127) = (v186, v191, v216, v217, v226, v227, v199);
							break 'b14;
						}
					} else {
						(v121, v122, v123, v124, v125, v126, v127) = (v111, v112, v115, v116, v117, v118, v114);
						break 'b14;
					}
				} else {
					(v121, v122, v123, v124, v125, v126, v127) = (v111, v112, v115, v116, v117, v118, v114);
					break 'b14;
				}
			}
			v128 = fla((fp as u64).wrapping_add(22016), 104);
			cpy(at((fp as u64).wrapping_add(22016), iota(0), 104), l64(v35), &v63, 104);
			v130 = fla((fp as u64).wrapping_add(22060), 104);
			v131 = ld_u32(((fp as u64).wrapping_add(22060)) as *const u8, iota(0), 104);
			v133 = add_r(mul_r(splat(2u32 as u32), v33), v30);
			v134 = fla((fp as u64).wrapping_add(22108), 104);
			v135 = ld_u32(((fp as u64).wrapping_add(22108)) as *const u8, iota(0), 104);
			v139 = add_r(v131, mul_r(add_r(mul_r(v133, v135), v27), splat(64u32 as u32)));
			v140 = lda_u64(v35, v63);
			sta_u64_o(add64(v140, cat_w(v139, R([vdupq_n_u32(0); 1]))), v63, v121);
			v144 = lda_u64(v35, v63);
			sta_u64_o(add64(v144, cat_w(add_r(v139, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v122);
			v149 = lda_u64(v35, v63);
			sta_u64_o(add64(v149, cat_w(add_r(v139, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v123);
			v154 = lda_u64(v35, v63);
			sta_u64_o(add64(v154, cat_w(add_r(v139, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v124);
			v159 = lda_u64(v35, v63);
			sta_u64_o(add64(v159, cat_w(add_r(v139, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v125);
			v164 = lda_u64(v35, v63);
			sta_u64_o(add64(v164, cat_w(add_r(v139, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v126);
			v169 = lda_u64(v35, v63);
			sta_u32_o(add64(v169, cat_w(add_r(v139, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v127);
			return ;
		}
	} else {
		return ;
	}
}

/// `phase_encwords`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id967068fff516ba7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v168: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<2>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	v2 = k;
	v21 = add64(a0, splat64(248u64 as u64));
	v22 = lda_u64(v21, v2);
	v23 = add64(a0, splat64(308u64 as u64));
	v24 = lda_u32(v23, v2);
	v27 = lda_u32_o(add64(v22, cat_w(v24, R([vdupq_n_u32(0); 1]))), v2);
	(v29, v30, v31) = (v2, v27, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v91 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v92 = and_r(v29, v91);
				v93 = any(&v92);
				if v93 {
					v97 = R(core::array::from_fn(|r| vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1))));
					v98 = lda_u64(v21, v92);
					v99 = lda_u32(v23, v92);
					v100 = add_r(v99, splat(64u32 as u32));
					v106 = lda_u32(add64(v98, cat_w(add_r(add_r(v100, mul_r(v97, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
					v108 = cle_r(v106, a2);
					v109 = and_r(v92, v108);
					v110 = bic_r(v92, v108);
					v111 = bsl_r(v109, v97, v31);
					v112 = bsl_r(v110, v97, v30);
					(v29, v30, v31) = (v92, v112, v111);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = lda_u32(v23, v2);
			v35 = add_r(v34, splat(64u32 as u32));
			v37 = add_r(v35, mul_r(v31, splat(32u32 as u32)));
			v38 = lda_u64(v21, v2);
			v41 = lda_u32_o(add64(v38, cat_w(v37, R([vdupq_n_u32(0); 1]))), v2);
			v42 = lda_u64(v21, v2);
			v46 = lda_u32_o(add64(v42, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v47 = lda_u64(v21, v2);
			v51 = lda_u32_o(add64(v47, cat_w(add_r(v37, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v52 = lda_u64(v21, v2);
			v56 = lda_u32_o(add64(v52, cat_w(add_r(v37, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v57 = lda_u64(v21, v2);
			v61 = lda_u32_o(add64(v57, cat_w(add_r(v37, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v62 = lda_u64(v21, v2);
			v66 = lda_u32_o(add64(v62, cat_w(add_r(v37, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v67 = lda_u64(v21, v2);
			v71 = lda_u32_o(add64(v67, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v72 = sub_r(a2, v71);
			v73 = fla((fp as u64).wrapping_add(14592), 4);
			v168 = (fp as u64).wrapping_add(14592);
			v75 = ceq_r(v51, splat(1u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = bsl_r(v76, v56, splat(0u32 as u32));
			v79 = ceq_r(v51, splat(2u32 as u32));
			v80 = bic_r(v2, v79);
			v81 = bsl_r(v80, v61, splat(0u32 as u32));
			v82 = fla((fp as u64).wrapping_add(15616), 4);
			v83 = (l64(v21)[first(&v2) & 15] as u64);
			v85 = eq64(v21, splat64(v83 as u64));
			v86 = bic_r(v2, v85);
			v87 = any(&v86);
			if v87 {
				ia2a3da396c0c0757(cx, fp.wrapping_add(18432), v2, v21, v77, v81, v66);
				v116 = fla((fp as u64).wrapping_add(23552), 4);
				cpyw((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			} else {
				i2072683b09ec218a(cx, fp.wrapping_add(18432), v2, v83, v77, v81, v66);
				v120 = fla((fp as u64).wrapping_add(23552), 4);
				cpyw((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			}
		}
		'b14: {
			cpyw((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(15616), &v2, 32);
			v124 = and_r(v2, v75);
			v125 = any(&v124);
			if v125 {
				'b15: {
					v127 = fla((fp as u64).wrapping_add(16640), 4);
					v128 = (l64(v21)[first(&v124) & 15] as u64);
					v130 = eq64(v21, splat64(v128 as u64));
					v131 = bic_r(v124, v130);
					v132 = any(&v131);
					if v132 {
						ie7a8fe13aa1c8a46(cx, fp.wrapping_add(18432), v124, v21, v56, v61);
						v159 = fla((fp as u64).wrapping_add(23552), 4);
						cpyw((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					} else {
						i28f7267e32504b5c(cx, fp.wrapping_add(18432), v124, v128, v56, v61);
						v163 = fla((fp as u64).wrapping_add(23552), 4);
						cpyw((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					}
				}
				cpyw((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(16640), &v124, 32);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v136 = ceq_r(v46, splat(0u32 as u32));
		v137 = bic_r(v2, v136);
		v139 = add_r(v41, bsl_r(v137, splat(56u32 as u32), splat(48u32 as u32)));
		v142 = cat_w(and_r(v139, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
		v145 = lda_u32_o(add64(a1, cat_w(v139, R([vdupq_n_u32(0); 1]))), v2);
		v149 = lo::<1, 2>(add64(v142, mul64(sx64(v145), splat64((8i64 as i64) as u64))));
		v153 = add64(a1, cat_w(add_r(v149, mul_r(splat(8u32 as u32), v72)), R([vdupq_n_u32(0); 1])));
		v155 = i9631f812acc7a465(cx, fp.wrapping_add(18432), v2, a0, a1, v41, v168, v46, bsl_r(v80, splat(0u32 as u32), v61), v72);
		sta_u64_o(v153, v2, v155);
		return ;
	}
}

/// `consolidate_encruns_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9861d111db1307f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v57: u32;
	let mut v61: u32;
	let mut v62: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		i26cf2f84b2f47a66(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true);
		v16 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v16 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v3, a0, v23);
		v25 = (fp as u64).wrapping_add(23296);
		ib6f89b729b1e0310(cx, fp.wrapping_add(32768), v3, v24, v20);
		v27 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v3, a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v3, a0, v33);
		v35 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28928);
		ibc47fd26fe4b20c9(cx, fp.wrapping_add(32768), v3, v34, v13, v39);
		v42 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v47 > 1u32)) {
					v61 = v47;
					break 'b6;
				} else {
					v61 = 1u32;
					break 'b6;
				}
			}
			v62 = v45.wrapping_mul(v61);
			v57 = v62;
			break 'b3;
		}
	}
	return v57;
}

/// `ch_is_test`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idab3d72fb781f614(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v16: R<1>;
	let mut v22: bool;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v221: u64;
	let mut v43: R<2>;
	let mut v222: u64;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v223: u64;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v73: R<1>;
	let mut v80: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v163: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v149: R<1>;
	let mut v176: u32;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v194: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v211: R<1>;
	let mut v203: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v212: R<1>;
	let mut v219: R<1>;
	'b5: {
		v5 = k;
		v16 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v28 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v29 = i13b7b439943db71b(cx, fp.wrapping_add(20480), v5, a0, v28, a6, 2u32);
		v30 = i13b7b439943db71b(cx, fp.wrapping_add(20480), v5, a0, v28, a6, 3u32);
		v31 = i13b7b439943db71b(cx, fp.wrapping_add(12800), v5, a0, v28, a6, 4u32);
		v32 = i13b7b439943db71b(cx, fp.wrapping_add(12800), v5, a0, v28, a6, 5u32);
		v34 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
		v37 = eq64(v31, splat64(((v34 as i64)) as u64));
		v38 = and_r(v5, v37);
		v39 = any(&v38);
		if v39 {
			v41 = ic584bb34836c714a(cx, fp.wrapping_add(12800), v38, a0, a4, a5, v29, v30);
			v42 = fla((fp as u64).wrapping_add(10496), 4);
			v221 = (fp as u64).wrapping_add(10496);
			v43 = fla((fp as u64).wrapping_add(10752), 4);
			v222 = (fp as u64).wrapping_add(10752);
			v44 = i477c444191c04fbe(cx, fp.wrapping_add(12800), v38, splat64(a0 as u64), splat64(a1 as u64), a2, a3, a4, a5, a6, v41, v221, v222);
			v46 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
			v47 = and_r(v38, v46);
			v48 = bic_r(v38, v47);
			v49 = any(&v48);
			if v49 {
				v57 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r))));
				v58 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r))));
				v59 = fla((fp as u64).wrapping_add(11008), 4);
				v223 = (fp as u64).wrapping_add(11008);
				v60 = i15bab40128afe33d(cx, fp.wrapping_add(12800), v48, splat64(a1 as u64), v32, v41, v57, v58, v223);
				v62 = bsl_r(v48, cne_r(v60, splat(4294967295u32 as u32)), splat(if false { u32::MAX } else { 0 }));
				v63 = orr_r(v47, v48);
				(v52, v53) = (v63, v62);
				break 'b5;
			} else {
				(v52, v53) = (v47, splat(if false { u32::MAX } else { 0 }));
				break 'b5;
			}
		} else {
			(v52, v53) = (v16, splat(if v22 { u32::MAX } else { 0 }));
			break 'b5;
		}
	}
	'b9: {
		v54 = bic_r(v5, v52);
		v55 = any(&v54);
		if v55 {
			v66 = fla((fp as u64).wrapping_add(10752), 4);
			{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v54, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v68 = fla((fp as u64).wrapping_add(11008), 4);
			v69 = ic584bb34836c714a(cx, fp.wrapping_add(12800), v54, a0, a4, a5, v29, v30);
			{ let v = v69; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v54, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			(v75, v76, v77, v78, v79) = (v54, v53, v52, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			'l8: loop {
				'b14: {
					v80 = any(&v75);
					if v80 {
						v89 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r))));
						v90 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(16 * r))));
						v92 = clt_r(v89, v90);
						v93 = and_r(v75, v92);
						v94 = any(&v93);
						if v94 {
							'b21: {
								v97 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r))));
								v99 = i56a618d0836aea63(cx, fp.wrapping_add(12800), v93, a0, a4, a5, v29, v30, cat_w(v97, R([vdupq_n_u32(0); 1])));
								v101 = ceq_r(v99, splat(4294967295u32 as u32));
								v102 = and_r(v93, v101);
								v103 = bsl_r(v102, splat(if false { u32::MAX } else { 0 }), v76);
								v104 = orr_r(v77, v102);
								v105 = bic_r(v93, v104);
								v106 = any(&v105);
								if v106 {
									v109 = cat_w(v99, R([vdupq_n_u32(0); 1]));
									v110 = fla((fp as u64).wrapping_add(11520), 8);
									v111 = if66cce7052d3098d(cx, fp.wrapping_add(12800), v105, splat64(a0 as u64), a4, v109, v110);
									v113 = ceq_r(v111, splat(0u32 as u32));
									v114 = and_r(v105, v113);
									v115 = bsl_r(v114, splat(if false { u32::MAX } else { 0 }), v103);
									v116 = orr_r(v104, v114);
									v117 = bic_r(v105, v116);
									v118 = any(&v117);
									if v118 {
										'b30: {
											v128 = ceq_r(v111, splat(1u32 as u32));
											v129 = v128;
											v130 = and_r(v117, v129);
											v131 = any(&v130);
											if v131 {
												v134 = ld64n((fp as u64).wrapping_add(11520) as u64);
												v135 = i5dd39f49f1dc9e57(cx, fp.wrapping_add(12800), v130, splat64(a1 as u64), a2, a3, v134);
												v137 = bsl_r(v130, ceq_r(v135, splat(4294967295u32 as u32)), v128);
												v140 = v137;
												break 'b30;
											} else {
												v140 = v128;
												break 'b30;
											}
										}
										v141 = v140;
										v142 = and_r(v117, v141);
										v143 = bsl_r(v142, splat(if true { u32::MAX } else { 0 }), v78);
										v145 = ceq_r(v111, splat(6u32 as u32));
										v146 = and_r(v117, v145);
										v147 = bsl_r(v146, splat(if true { u32::MAX } else { 0 }), v79);
										(v121, v122, v123, v124) = (v116, v115, v143, v147);
										break 'b21;
									} else {
										(v121, v122, v123, v124) = (v116, v115, v78, v79);
										break 'b21;
									}
								} else {
									(v121, v122, v123, v124) = (v104, v103, v78, v79);
									break 'b21;
								}
							}
							v125 = bic_r(v93, v121);
							v126 = any(&v125);
							if v126 {
								v149 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r))));
								{ let v = add_r(v149, splat(1u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v125, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								(v75, v76, v77, v78, v79) = (v125, v122, v121, v123, v124);
								continue 'l8;
							} else {
								(v82, v83, v84, v85) = (v121, v123, v122, v124);
								break 'b14;
							}
						} else {
							(v82, v83, v84, v85) = (v77, v78, v76, v79);
							break 'b14;
						}
					} else {
						(v82, v83, v84, v85) = (v77, v78, v76, v79);
						break 'b14;
					}
				}
				v86 = bic_r(v54, v82);
				v87 = any(&v86);
				if v87 {
					v154 = v83;
					v155 = and_r(v86, v154);
					v156 = bsl_r(v155, splat(if false { u32::MAX } else { 0 }), v84);
					v157 = orr_r(v82, v155);
					v158 = bic_r(v86, v157);
					v159 = any(&v158);
					if v159 {
						v163 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
						v166 = eq64(v31, splat64(((v163 as i64)) as u64));
						v167 = and_r(v158, v166);
						v169 = bsl_r(v167, ceq_r(v85, R([vdupq_n_u32(0); 1])), v156);
						v170 = orr_r(v157, v167);
						v171 = bic_r(v158, v170);
						v172 = any(&v171);
						if v172 {
							'b35: {
								v176 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
								v178 = eq64(v31, splat64(((v176 as i64)) as u64));
								v179 = v178;
								v180 = bic_r(v171, v179);
								v181 = any(&v180);
								if v181 {
									'b38: {
										v184 = ceq_r(a7, R([vdupq_n_u32(0); 1]));
										v185 = and_r(v85, v184);
										v187 = and_r(v185, ceq_r(a8, R([vdupq_n_u32(0); 1])));
										v188 = v187;
										v189 = bic_r(v180, v188);
										v190 = any(&v189);
										if v190 {
											'b41: {
												v196 = v184;
												v197 = and_r(v189, v196);
												v198 = any(&v197);
												if v198 {
													'b42: {
														v205 = eq64(v32, a9);
														v206 = v205;
														v207 = bic_r(v197, v206);
														v208 = any(&v207);
														if v208 {
															v214 = i392904ca5e28d4c6(cx, fp.wrapping_add(12800), v207, splat64(a0 as u64), v32);
															v215 = bsl_r(v207, v214, v205);
															v218 = v215;
															break 'b42;
														} else {
															v218 = v205;
															break 'b42;
														}
													}
													v219 = bsl_r(v197, v218, v184);
													v211 = v219;
													break 'b41;
												} else {
													v211 = v184;
													break 'b41;
												}
											}
											v212 = bsl_r(v189, v211, v187);
											v201 = v212;
											break 'b38;
										} else {
											v201 = v187;
											break 'b38;
										}
									}
									v203 = bsl_r(v180, ceq_r(v201, R([vdupq_n_u32(0); 1])), v178);
									v193 = v203;
									break 'b35;
								} else {
									v193 = v178;
									break 'b35;
								}
							}
							v194 = bsl_r(v171, v193, v169);
							v73 = v194;
							break 'b9;
						} else {
							v73 = v169;
							break 'b9;
						}
					} else {
						v73 = v156;
						break 'b9;
					}
				} else {
					v73 = v84;
					break 'b9;
				}
			}
		} else {
			v73 = v53;
			break 'b9;
		}
	}
	return v73;
}

/// `probe_open_below`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idaf60e3adeb773f3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> bool {
	let mut v10: R<1>;
	let mut v16: R<1>;
	let mut v37: bool;
	let mut v39: u32;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v50: u32;
	let mut v58: bool;
	let mut v55: u32;
	let mut v56: bool;
	let mut v67: bool;
	let mut v70: bool;
	let mut v73: u8;
	let mut v74: u32;
	let mut v76: u64;
	let mut v80: bool;
	let mut v83: bool;
	let mut v60: u32;
	let mut v64: u32;
	let mut v61: u32;
	let mut v62: bool;
	let mut v87: bool;
	let mut v90: bool;
	let mut v93: bool;
	let mut v118: u8;
	let mut v119: u32;
	let mut v120: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v212: u32;
	let mut v210: u32;
	let mut v97: u8;
	let mut v98: u32;
	let mut v100: u64;
	let mut v106: bool;
	let mut v109: bool;
	let mut v130: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v215: R<1>;
	let mut v216: u32;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v153: bool;
	let mut v219: u64;
	let mut v221: u32;
	let mut v222: bool;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v232: u32;
	let mut v234: bool;
	let mut v237: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v176: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v239: u64;
	let mut v243: u16;
	let mut v244: u32;
	let mut v245: u32;
	let mut v247: bool;
	let mut v250: bool;
	let mut v194: R<1>;
	let mut v195: u32;
	let mut v196: R<2>;
	let mut v198: i64;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v251: bool;
	let mut v274: bool;
	let mut v280: bool;
	let mut v283: bool;
	let mut v275: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v301: bool;
	let mut v253: R<1>;
	let mut v254: u32;
	let mut v255: bool;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v256: u64;
	let mut v260: u16;
	let mut v261: u32;
	let mut v263: u64;
	let mut v270: bool;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v387: u32;
	let mut v315: i64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v321: u32;
	let mut v324: i64;
	let mut v327: i32;
	let mut v335: u64;
	let mut v339: u32;
	let mut v287: u32;
	let mut v343: u32;
	let mut v344: u64;
	let mut v345: u32;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v290: bool;
	let mut v350: bool;
	let mut v293: bool;
	let mut v296: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v363: R<1>;
	let mut v365: u64;
	let mut v367: u32;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v373: u32;
	let mut v374: R<2>;
	let mut v376: i64;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v353: bool;
	let mut v354: R<1>;
	'b3: {
		v10 = k;
		v16 = R([vdupq_n_u32(0); 1]);
		v37 = false;
		v39 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v43 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v45 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v47 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v48 = (((a1 as u64)) as *const u64).read_unaligned();
		v49 = a0.wrapping_add(352u64);
		v50 = (((v49 as u64)) as *const u32).read_unaligned();
		if ((v50 == 4294967295u32)) {
			v58 = false;
			break 'b3;
		} else {
			'b6: {
				v55 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				v56 = (0u32 < v55);
				if v56 {
					v67 = (0u32 < v39);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v56;
					break 'b6;
				}
			}
			'b9: {
				if v70 {
					v73 = (((v41.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
					v74 = (v73 as u32);
					v76 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v80 = (v74 == ((((v76.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
					v83 = v80;
					break 'b9;
				} else {
					v83 = v70;
					break 'b9;
				}
			}
			'b13: {
				if v83 {
					v60 = 0u32;
					'l12: loop {
						v61 = v60.wrapping_add(1u32);
						v62 = any(&v10);
						if v62 {
							'b23: {
								v87 = (v61 < v55);
								if v87 {
									v90 = (v61 < v39);
									v93 = v90;
									break 'b23;
								} else {
									v93 = v87;
									break 'b23;
								}
							}
							'b32: {
								if v93 {
									v97 = (((v41.wrapping_add(((v61 as u64))) as u64)) as *const u8).read_unaligned();
									v98 = (v97 as u32);
									v100 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = (v98 == ((((v100.wrapping_shr(((4u32.wrapping_mul(v61) as u64)) as u32) as u32)) & 15u32)));
									v109 = v106;
									break 'b32;
								} else {
									v109 = v93;
									break 'b32;
								}
							}
							if v109 {
								v60 = v61;
								continue 'l12;
							} else {
								v64 = v61;
								break 'b13;
							}
						} else {
							v64 = v61;
							break 'b13;
						}
					}
				} else {
					v64 = 0u32;
					break 'b13;
				}
			}
			'b22: {
				if ((v64 == v55)) {
					if ((v55 < v39)) {
						v118 = (((v41.wrapping_add(((v55 as u64))) as u64)) as *const u8).read_unaligned();
						v119 = (v118 as u32);
						v120 = (((v49 as u64)) as *const u32).read_unaligned();
						if ((v119 == v120)) {
							(v127, v128, v129) = (v10, splat(v43 as u32), splat(v45 as u32));
							'l30: loop {
								'b41: {
									v130 = any(&v127);
									if v130 {
										v133 = clt_r(v128, v129);
										v134 = and_r(v127, v133);
										v135 = any(&v134);
										if v135 {
											v139 = R(core::array::from_fn(|r| vshlq_u32(add_r(v128, v129).0[r], vdupq_n_s32(-1))));
											v140 = i951abcfe07b1fa0e(cx, fp.wrapping_add(5632), v134, a0, a1, v139, splat(v55 as u32));
											v142 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v140.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v143 = and_r(v134, v142);
											v144 = bic_r(v134, v142);
											v146 = bsl_r(v143, add_r(v139, splat(1u32 as u32)), v128);
											v147 = bsl_r(v144, v139, v129);
											(v127, v128, v129) = (v134, v146, v147);
											continue 'l30;
										} else {
											(v150, v151, v152) = (v10, v128, splat(v45 as u32));
											break 'b41;
										}
									} else {
										(v150, v151, v152) = (v10, v128, splat(v45 as u32));
										break 'b41;
									}
								}
								'l41: loop {
									'b50: {
										v153 = any(&v150);
										if v153 {
											v156 = clt_r(v151, v152);
											v157 = and_r(v150, v156);
											v158 = any(&v157);
											if v158 {
												v162 = R(core::array::from_fn(|r| vshlq_u32(add_r(v151, v152).0[r], vdupq_n_s32(-1))));
												v163 = i951abcfe07b1fa0e(cx, fp.wrapping_add(5632), v157, a0, a1, v162, splat(v55 as u32));
												v165 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v163.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v166 = and_r(v157, v165);
												v167 = bic_r(v157, v165);
												v169 = bsl_r(v166, add_r(v162, splat(1u32 as u32)), v151);
												v170 = bsl_r(v167, v162, v152);
												(v150, v151, v152) = (v157, v169, v170);
												continue 'l41;
											} else {
												(v173, v174, v175) = (v10, v128, v151);
												break 'b50;
											}
										} else {
											(v173, v174, v175) = (v10, v128, v151);
											break 'b50;
										}
									}
									'l50: loop {
										'b58: {
											v176 = any(&v173);
											if v176 {
												v188 = clt_r(v174, v175);
												v189 = and_r(v173, v188);
												v190 = any(&v189);
												if v190 {
													v194 = R(core::array::from_fn(|r| vshlq_u32(add_r(v174, v175).0[r], vdupq_n_s32(-1))));
													v195 = (((v49 as u64)) as *const u32).read_unaligned();
													v196 = id812e67c32f799b9(cx, fp.wrapping_add(5632), v189, a1, v194, splat(v195 as u32));
													v198 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
													v200 = lt64s(v196, splat64(v198 as u64));
													v201 = and_r(v189, v200);
													v202 = bic_r(v189, v200);
													v204 = bsl_r(v201, add_r(v194, splat(1u32 as u32)), v174);
													v205 = bsl_r(v202, v194, v175);
													(v173, v174, v175) = (v189, v204, v205);
													continue 'l50;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										}
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
										(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v55);
										(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v128)[last(&v10)] as u32));
										(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v174)[last(&v10)] as u32));
										v58 = true;
										break 'b3;
									}
								}
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			'b31: {
				if v47 {
					v212 = 0u32;
					break 'b31;
				} else {
					v210 = (((v48.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v212 = v210;
					break 'b31;
				}
			}
			'b43: {
				if ((0u32 < v212)) {
					(v215, v216, v217, v218) = (v10, 0u32, v16, v37);
					'l42: loop {
						'b51: {
							v219 = ia94cbfb80dba2c94(cx, fp.wrapping_add(5632), v215, a1, v216);
							v221 = (((base_on(&v215, (v219.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
							v222 = (v221 == 2u32);
							if v222 {
								v232 = (((base_on(&v215, (v219.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v234 = if any(&v215) { ((v232 > v55)) } else { v222 };
								v237 = v234;
								break 'b51;
							} else {
								v237 = v222;
								break 'b51;
							}
						}
						'b59: {
							if v237 {
								v239 = v219.wrapping_add(8u64);
								v243 = (((base_on(&v215, (v239.wrapping_add(((2u32.wrapping_mul(v55) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
								v244 = (v243 as u32);
								v245 = (((base_on(&v215, (v49 as u64)) as u64)) as *const u32).read_unaligned();
								v247 = if any(&v215) { ((v244 == v245)) } else { v237 };
								v250 = v247;
								break 'b59;
							} else {
								v250 = v237;
								break 'b59;
							}
						}
						'b64: {
							v251 = any(&v215);
							if v251 {
								'b65: {
									if v56 {
										v280 = if any(&v215) { v250 } else { v56 };
										v283 = v280;
										break 'b65;
									} else {
										v283 = v56;
										break 'b65;
									}
								}
								if v283 {
									(v253, v254, v255) = (v215, 0u32, v250);
									'l73: loop {
										v256 = v219.wrapping_add(8u64);
										v260 = (((base_on(&v253, (v256.wrapping_add(((2u32.wrapping_mul(v254) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
										v261 = (v260 as u32);
										v263 = (((base_on(&v253, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
										v270 = if any(&v253) { ((v261 == ((((v263.wrapping_shr(((4u32.wrapping_mul(v254) as u64)) as u32) as u32)) & 15u32)))) } else { v255 };
										v271 = bic_r(v253, v217);
										v272 = any(&v271);
										if v272 {
											v287 = v254.wrapping_add(1u32);
											if v272 {
												'b92: {
													v290 = (v287 < v55);
													if v290 {
														v293 = if any(&v271) { v270 } else { v290 };
														v296 = v293;
														break 'b92;
													} else {
														v296 = v290;
														break 'b92;
													}
												}
												if v296 {
													(v253, v254, v255) = (v271, v287, v270);
													continue 'l73;
												} else {
													v274 = v270;
													break 'b64;
												}
											} else {
												v274 = v270;
												break 'b64;
											}
										} else {
											v274 = v270;
											break 'b64;
										}
									}
								} else {
									v274 = v250;
									break 'b64;
								}
							} else {
								v274 = v250;
								break 'b64;
							}
						}
						'b70: {
							v275 = bic_r(v215, v217);
							if ((!v274)) {
								(v303, v304) = (v217, v218);
								break 'b70;
							} else {
								v301 = any(&v275);
								if v301 {
									'b82: {
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4u32);
										if ((v55 != 0u32)) {
											i5d37ffeda05fc72b(cx, fp.wrapping_add(5632), v275, a0, v219);
											break 'b82;
										} else {
											v315 = (v219 as i64);
											v319 = (v315.wrapping_sub(((v48 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
											v320 = a0.wrapping_add(340u64);
											v321 = v319.wrapping_add(40u32);
											v324 = (((v321 & ((!3u32)))) as i64);
											v327 = (((v48.wrapping_add(((v321 as u64))) as u64)) as *const i32).read_unaligned();
											(((v320 as u64)) as *mut u32).write_unaligned(((v324.wrapping_add((((v327 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
											v335 = a0.wrapping_add(332u64);
											v339 = (((v48.wrapping_add(((v321.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v335 as u64)) as *mut u32).write_unaligned(v339);
											break 'b82;
										}
									}
									v343 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
									v344 = a0.wrapping_add(332u64);
									v345 = (((v344 as u64)) as *const u32).read_unaligned();
									(v347, v348, v349) = (v275, splat(v343 as u32), splat(v345 as u32));
									'l87: loop {
										'b95: {
											v350 = any(&v347);
											if v350 {
												v357 = clt_r(v348, v349);
												v358 = and_r(v347, v357);
												v359 = any(&v358);
												if v359 {
													v363 = R(core::array::from_fn(|r| vshlq_u32(add_r(v348, v349).0[r], vdupq_n_s32(-1))));
													v365 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
													v367 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
													v369 = add_r(splat(v367 as u32), mul_r(splat(4u32 as u32), v363));
													v372 = ld_u32((0u64.wrapping_add((v365 as u64))) as *const u8, ix_on(v358, v369), 1);
													v373 = (((v49 as u64)) as *const u32).read_unaligned();
													v374 = i553560c2ee27a21e(cx, fp.wrapping_add(5632), v358, a1, v372, v373);
													v376 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
													v378 = lt64s(v374, splat64(v376 as u64));
													v379 = and_r(v358, v378);
													v380 = bic_r(v358, v378);
													v382 = bsl_r(v379, add_r(v363, splat(1u32 as u32)), v348);
													v383 = bsl_r(v380, v363, v349);
													v384 = bic_r(v358, v217);
													(v347, v348, v349) = (v384, v382, v383);
													continue 'l87;
												} else {
													break 'b95;
												}
											} else {
												break 'b95;
											}
										}
										(((v344 as u64)) as *mut u32).write_unaligned((words1(v348)[last(&v275)] as u32));
										v353 = if any(&v275) { true } else { v218 };
										v354 = orr_r(v217, v275);
										(v303, v304) = (v354, v353);
										break 'b70;
									}
								} else {
									(v303, v304) = (v217, v218);
									break 'b70;
								}
							}
						}
						v305 = bic_r(v215, v303);
						v306 = any(&v305);
						if v306 {
							v387 = v216.wrapping_add(1u32);
							if v306 {
								if ((v387 < v212)) {
									(v215, v216, v217, v218) = (v305, v387, v303, v304);
									continue 'l42;
								} else {
									(v224, v225) = (v303, v304);
									break 'b43;
								}
							} else {
								(v224, v225) = (v303, v304);
								break 'b43;
							}
						} else {
							(v224, v225) = (v303, v304);
							break 'b43;
						}
					}
				} else {
					(v224, v225) = (v16, v37);
					break 'b43;
				}
			}
			v226 = bic_r(v10, v224);
			v227 = if any(&v226) { false } else { v225 };
			v58 = v227;
			break 'b3;
		}
	}
	return v58;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb0324fd7a9c9756(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v68: R<1>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
			v29 = add64(shrv64(v25, and_r(lo::<1, 2>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v32 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<1, 2>(shrv64(v38, and_r(lo::<1, 2>(cat_w(v42, R([vdupq_n_u32(0); 1]))), splat(63))));
			v47 = add_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<1, 2>(v38)), v55);
			v63 = lda_u32_o(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = ibc33aff4c254c662(cx, fp.wrapping_add(0), v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `wave_join_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb4241c70eb44ff4(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i1cb90a2218027d46(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb8ee417ebc7cac8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i5d044ca07795d64c(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i180232e4fc0bdebc(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idba4051999cc504b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v38: R<1>;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = mul_r(a4, splat(v16 as u32));
		v18 = i3db640ab619ba5ea(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32);
		v19 = add_r(v17, splat(v18 as u32));
		if ((a3 == 0u32)) {
			v38 = v19;
			break 'b3;
		} else {
			v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v29 = sub_r(splat(v27 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v31 = clt_r(v29, splat(1024u32 as u32));
			v32 = bic_r(v1, v31);
			v33 = bsl_r(v32, splat(1024u32 as u32), v29);
			v34 = i3db640ab619ba5ea(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3);
			v36 = add_r(v19, mul_r(v33, splat(v34 as u32)));
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbd4e8129048ab14(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	if36321ec41d27dbc(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ix_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc20b321db00844b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v21: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = i3b030f7c52868039(cx, fp.wrapping_add(11264), v31, a0, v17, a2);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `ch_rules`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc2b57642b31b8a0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: bool;
	let mut v13: u32;
	let mut v11: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v21: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = (v7 == 18446744073709551615u64);
		if v8 {
			v13 = 4294967295u32;
			break 'b3;
		} else {
			v11 = (v7 as u32);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		if ((v13 == 4294967295u32)) {
			v18 = 0u32;
			break 'b6;
		} else {
			'b9: {
				if v8 {
					v23 = 4294967295u32;
					break 'b9;
				} else {
					v21 = (v7 as u32);
					v23 = v21;
					break 'b9;
				}
			}
			if ((v23 == 4294967295u32)) {
				v18 = 0u32;
				break 'b6;
			} else {
				v27 = (fp as u64).wrapping_add(14592);
				iee9670ae01b24017(cx, fp.wrapping_add(17920), v0, a0, v23);
				v29 = (fp as u64).wrapping_add(26624);
				core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
				v32 = (((v27.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v18 = v32;
				break 'b6;
			}
		}
	}
	return v18;
}

/// `text_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc623ac35638b68b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v14: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v14 = false;
	v15 = fla((fp as u64).wrapping_add(1536), 40);
	v16 = fla((fp as u64).wrapping_add(8448), 40);
	cpy(at((fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v19 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v1);
	v20 = fla((fp as u64).wrapping_add(9728), 40);
	v21 = add64(v20, splat64(0u64 as u64));
	v22 = add64(v16, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	v24 = add64(v20, splat64(24u64 as u64));
	stj_u32(v1, v19, |j| (((fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v26 = add64(v20, splat64(28u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v28 = add64(v20, splat64(32u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v30 = add64(v20, splat64(36u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v32 = fla((fp as u64).wrapping_add(2816), 4);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(9728), &v1, 40);
	v35 = fla((fp as u64).wrapping_add(4096), 40);
	cpy(at((fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v38 = lda_u32_o(add64(a1, splat64(8u64 as u64)), v1);
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	stj_u32(v1, v38, |j| (((fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v44 = fla((fp as u64).wrapping_add(5376), 4);
	cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(9728), &v1, 40);
	(v48, v49, v50) = (v1, splat(if v14 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v51 = i447bb69c7044bf8c(cx, fp.wrapping_add(7680), v48, v15);
		v52 = i447bb69c7044bf8c(cx, fp.wrapping_add(7680), v48, v35);
		v54 = cne_r(v51, v52);
		v55 = and_r(v48, v54);
		v56 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v49);
		v57 = orr_r(v50, v55);
		v58 = bic_r(v48, v57);
		v60 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v51.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v61 = and_r(v58, v60);
		v63 = bsl_r(v61, ceq_r(v51, splat((-1i64 as i32) as u32)), v56);
		v64 = orr_r(v57, v61);
		v65 = bic_r(v48, v64);
		v66 = any(&v65);
		if v66 {
			(v48, v49, v50) = (v65, v63, v64);
			continue 'l1;
		} else {
			return v63;
		}
	}
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcbfee44f329519a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v36: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	'b3: {
		v2 = k;
		v14 = idba4051999cc504b(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = i207757caffb87281(cx, fp.wrapping_add(4608), v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<1, 2>(v16);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = clt_r(v17, splat(v22 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ia07c0b240f707378(cx, fp.wrapping_add(2560), v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<1, 2>(v29);
			v31 = sub_r(v17, splat(v22 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v40 = bsl_r(v26, add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v36 as u32))), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

/// `po_close`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idccd74c65dace529(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u64, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v182: R<2>;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v10: R<1>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v194: u64;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v177: u32;
	let mut v103: R<2>;
	let mut v197: u64;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: u64;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v128: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v175: R<1>;
	v4 = k;
	v182 = fla((fp as u64).wrapping_add(0), 4);
	v183 = (fp as u64).wrapping_add(0);
	v184 = a2.wrapping_sub(v183);
	v185 = add64(v182, splat64(v184 as u64));
	v186 = fla((fp as u64).wrapping_add(0), 4);
	v187 = (fp as u64).wrapping_add(0);
	v188 = a3.wrapping_sub(v187);
	v189 = add64(v186, splat64(v188 as u64));
	v190 = fla((fp as u64).wrapping_add(0), 4);
	v191 = (fp as u64).wrapping_add(0);
	v192 = a4.wrapping_sub(v191);
	v193 = add64(v190, splat64(v192 as u64));
	v10 = R([vdupq_n_u32(0); 1]);
	v18 = 0u64;
	v19 = 0u32;
	v20 = false;
	(v22, v23, v24, v25, v26) = (v4, v10, splat64(v18 as u64), splat(v19 as u32), splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		(v28, v29, v30, v31, v32, v33, v34) = (v22, 0u32, v23, v24, v25, v26, splat(if false { u32::MAX } else { 0 }));
		'l2: loop {
			'b7: {
				v35 = any(&v28);
				if v35 {
					v52 = lda_u32(add64(a1, splat64(52u64 as u64)), v28);
					v54 = clt_r(splat(v29 as u32), v52);
					v55 = and_r(v28, v54);
					v56 = any(&v55);
					if v56 {
						'b14: {
							v59 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
							v60 = (v29 as u64);
							v64 = ne64(and_r(shr64(v59, (v60 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
							v65 = and_r(v55, v64);
							v66 = bic_r(v55, v65);
							v67 = bic_r(v66, v30);
							v68 = any(&v67);
							if v68 {
								'b15: {
									v71 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									v72 = fla((fp as u64).wrapping_add(10240), 4);
									v194 = (fp as u64).wrapping_add(10240);
									v73 = ieb3bd596781a3525(cx, fp.wrapping_add(14336), v67, a0, a1, splat(v29 as u32), v71, v194);
									v74 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(16 * r))));
									v75 = ceq_r(v74, splat(0u32 as u32));
									v76 = v75;
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v89 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
										v90 = ib50f6a43d0eda4ae(cx, fp.wrapping_add(14336), v77, a0, a1, splat(v29 as u32), v89);
										v92 = bsl_r(v77, ceq_r(v90, R([vdupq_n_u32(0); 1])), v75);
										v95 = v92;
										break 'b15;
									} else {
										v95 = v75;
										break 'b15;
									}
								}
								v96 = v95;
								v97 = and_r(v67, v96);
								v98 = orr_r(v65, v97);
								v99 = bic_r(v67, v98);
								v100 = bic_r(v99, v30);
								v101 = any(&v100);
								if v101 {
									'b22: {
										v103 = fla((fp as u64).wrapping_add(10496), 4);
										v197 = (fp as u64).wrapping_add(10496);
										v104 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
										v105 = fla((fp as u64).wrapping_add(12032), 4);
										v106 = (l64(a0)[first(&v100) & 15] as u64);
										v108 = eq64(a0, splat64(v106 as u64));
										v109 = bic_r(v100, v108);
										v110 = (l64(a1)[first(&v100) & 15] as u64);
										v112 = eq64(a1, splat64(v110 as u64));
										v113 = bic_r(v100, v112);
										v114 = orr_r(v109, v113);
										v115 = any(&v114);
										if v115 {
											i3d2f15de4db2beeb(cx, fp.wrapping_add(14336), v100, a0, a1, splat(v29 as u32), v104);
											v119 = fla((fp as u64).wrapping_add(28672), 4);
											cpyw((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(28672), &v100, 48);
											break 'b22;
										} else {
											iecbcec8f11c71068(cx, fp.wrapping_add(14336), v100, v106, v110, v29, v104);
											v123 = fla((fp as u64).wrapping_add(28672), 4);
											cpyw((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(28672), &v100, 48);
											break 'b22;
										}
									}
									cpyw((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(12032), &v100, 48);
									v128 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12032).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12032).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									v130 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12032).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(16 * r))));
									v131 = bsl_w(v100, v128, v31);
									v132 = bsl_r(v100, v130, v32);
									v134 = ceq_r(v132, splat(0u32 as u32));
									v135 = and_r(v100, v134);
									v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v33);
									v137 = orr_r(v30, v135);
									v138 = bic_r(v100, v98);
									v139 = bic_r(v138, v137);
									v140 = any(&v139);
									if v140 {
										'b27: {
											v142 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
											v143 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
											v144 = ibd89eb84243f237e(cx, fp.wrapping_add(14336), v139, v197, v142, v143);
											{ let v: R<2> = v144; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v139, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v139, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											v146 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
											v147 = ge64(splat64(4294967295u64 as u64), v146);
											v150 = and_r(v147, ge64(splat64(4294967295u64 as u64), v131));
											v151 = and_r(v139, v150);
											v153 = shr64(mul64(v146, v131), (16u64 as u32) % 64);
											v154 = bic_r(v139, v98);
											v155 = bic_r(v154, v151);
											v156 = any(&v155);
											if v156 {
												v160 = ge64(v146, v131);
												v161 = bic_r(v155, v160);
												v162 = bsl_w(v161, v131, v146);
												v163 = bsl_w(v161, v146, v131);
												v165 = i7c6e1ab0a97d014c(cx, fp.wrapping_add(15872), v155, shr64(v162, (16u64 as u32) % 64), v163);
												v166 = bsl_w(v155, v165, v153);
												v169 = v166;
												break 'b27;
											} else {
												v169 = v153;
												break 'b27;
											}
										}
										{ let v: R<2> = v169; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v139, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v139, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
										v171 = 1u64.wrapping_shl(v60 as u32);
										v172 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
										{ let v: R<2> = orr_r(v172, splat64(v171 as u64)); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v139, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v139, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
										v175 = bsl_r(v139, splat(if true { u32::MAX } else { 0 }), v34);
										(v81, v82, v83, v84, v85) = (v137, v131, v132, v136, v175);
										break 'b14;
									} else {
										(v81, v82, v83, v84, v85) = (v137, v131, v132, v136, v34);
										break 'b14;
									}
								} else {
									(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
									break 'b14;
								}
							} else {
								(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
								break 'b14;
							}
						}
						v86 = bic_r(v55, v81);
						v87 = any(&v86);
						if v87 {
							v177 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31, v32, v33, v34) = (v86, v177, v81, v82, v83, v84, v85);
							continue 'l2;
						} else {
							(v37, v38, v39, v40, v41) = (v81, v85, v84, v82, v83);
							break 'b7;
						}
					} else {
						(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
						break 'b7;
					}
				} else {
					(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
					break 'b7;
				}
			}
			v42 = bic_r(v22, v37);
			v44 = ceq_r(v38, R([vdupq_n_u32(0); 1]));
			v45 = and_r(v42, v44);
			v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v39);
			v47 = orr_r(v37, v45);
			v48 = bic_r(v22, v47);
			v49 = any(&v48);
			if v49 {
				(v22, v23, v24, v25, v26) = (v48, v47, v40, v41, v46);
				continue 'l1;
			} else {
				return v46;
			}
		}
	}
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcdf69791c80b390(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: i32) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v104: u64;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v124: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v182: u64;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: i64;
	let mut v147: u64;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v212: u32;
	let mut v295: u64;
	let mut v297: R<1>;
	let mut v164: u32;
	let mut v213: i64;
	let mut v214: u64;
	let mut v218: u8;
	let mut v220: bool;
	let mut v221: i64;
	let mut v223: u64;
	let mut v301: u64;
	let mut v302: u64;
	let mut v303: u32;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: u64;
	let mut v314: R<1>;
	let mut v231: u32;
	let mut v237: u32;
	let mut v235: u32;
	let mut v240: u32;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v254: R<1>;
	let mut v257: u64;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v264: R<1>;
	let mut v267: u64;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v274: R<1>;
	let mut v277: u64;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v284: R<1>;
	let mut v287: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v38 = i27eeaca5c3c708df(cx, fp.wrapping_add(4608), v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = (((v38 as u32)) & v44);
	(v48, v49, v50, v51) = (v18, splat(v46 as u32), splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v55 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v48); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(a1.wrapping_add(1u32) as u32)); let b = bits(&v58); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = if04333322ba0243f(cx, fp.wrapping_add(4608), v80, a0, sub_r(v77, splat(1u32 as u32)), a1);
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v104 = (4u32.wrapping_mul(a1) as u64);
				(((a0.wrapping_add(((v102.wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words1(v96)[last(&v18)] as u32));
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v135 = (v124 as u64);
											v136 = a0.wrapping_add(v135);
											v137 = ib5053ce2072de78e(cx, fp.wrapping_add(4608), v110, a0, a1, v119);
											v147 = v136.wrapping_add((((((((((((((((v137 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v44)) as u64)).wrapping_mul(4u64)));
											v149 = { let a = [(v147 as u64); 16]; let xs = words1(splat(a1.wrapping_add(1u32) as u32)); let ys = [0; 16]; let b = bits(&v110); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v150 = (v135 as u64);
											(((a0.wrapping_add(((v150.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words1(v149)[last(&v110)] as u32));
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v164 = v119.wrapping_add(1u32);
									if v111 {
										if ((v164 < v114)) {
											v119 = v164;
											continue 'l19;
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
			v117 = any(&v18);
			if v117 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v176 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v117 {
							if ((0u32 < v176)) {
								v212 = 0u32;
								'l36: loop {
									'b44: {
										v213 = ib5053ce2072de78e(cx, fp.wrapping_add(4608), v18, a0, a1, v212);
										v214 = (v213 as u64);
										v218 = (((a0.wrapping_add(((376u32.wrapping_add(v212) as u64))) as u64)) as *const u8).read_unaligned();
										v220 = (((v218 as u32)) == 1u32);
										v221 = (v214 as i64);
										v223 = (((v221 as u64)) ^ 9223372036854775808u64);
										if v220 {
											v231 = (v223 as u32);
											v237 = v231;
											break 'b44;
										} else {
											v235 = (((((v221 as i32)) as u32)) ^ 2147483648u32);
											v237 = v235;
											break 'b44;
										}
									}
									'b47: {
										if v220 {
											v240 = (v223.wrapping_shr(32u64 as u32) as u32);
											v243 = v240;
											break 'b47;
										} else {
											v243 = 0u32;
											break 'b47;
										}
									}
									'b50: {
										v244 = a0.wrapping_add(776u64);
										v247 = v244.wrapping_add(((16u32.wrapping_mul(v212) as u64)));
										v248 = { let a = [(v247 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v250 = clt_r(splat(v237 as u32), v248);
										v251 = and_r(v18, v250);
										v252 = any(&v251);
										if v252 {
											{ let b = bits(&v251); let xs = words1(splat(v237 as u32)); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v257 = v247.wrapping_add(4u64);
										v258 = { let a = [(v257 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v260 = cgt_r(splat(v237 as u32), v258);
										v261 = and_r(v18, v260);
										v262 = any(&v261);
										if v262 {
											{ let b = bits(&v261); let xs = words1(splat(v237 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v257 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v267 = v247.wrapping_add(8u64);
										v268 = { let a = [(v267 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v270 = clt_r(splat(v243 as u32), v268);
										v271 = and_r(v18, v270);
										v272 = any(&v271);
										if v272 {
											{ let b = bits(&v271); let xs = words1(splat(v243 as u32)); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v267 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v277 = v247.wrapping_add(12u64);
										v278 = { let a = [(v277 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v280 = cgt_r(splat(v243 as u32), v278);
										v281 = and_r(v18, v280);
										v282 = any(&v281);
										if v282 {
											{ let b = bits(&v281); let xs = words1(splat(v243 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v277 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v117 {
										v287 = v212.wrapping_add(1u32);
										if v117 {
											if ((v287 < v176)) {
												v212 = v287;
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v180 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v182 = a0.wrapping_add(((v180 as u64)));
					v185 = add64(splat64(v182 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v187 = { let a = at(0u64.wrapping_add((v182 as u64)), v96, 4); let xs = words1(splat(((a2 as u32)) as u32)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v190 = v187;
					v191 = ceq_r(v190, splat((0i64 as i32) as u32));
					v194 = and_r(v191, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v195 = bic_r(v18, v194);
					v196 = bsl_r(v195, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v197 = cne_r(v190, splat((0i64 as i32) as u32));
					v201 = and_r(v197, ceq_r(add_r(v190, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v202 = bic_r(v18, v201);
					v206 = sub_r(v196, bsl_r(v202, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v208 = cne_r(v206, splat((0i64 as i32) as u32));
					v209 = and_r(v18, v208);
					v210 = any(&v209);
					if v210 {
						v295 = a0.wrapping_add(644u64);
						{ let a = [(v295 as u64); 16]; let xs = words1(v206); let ys = [0; 16]; let b = bits(&v209); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v301 = v38.wrapping_mul(((a2 as u64)));
				v302 = a0.wrapping_add(636u64);
				v303 = (v301 as u32);
				v304 = { let b = bits(&v18); let x = (v303 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v302 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v307 = clt_r(add_r(v304, splat(v303 as u32)), v304);
				v308 = bic_r(v18, v307);
				v309 = bsl_r(v308, splat(0u32 as u32), splat(1u32 as u32));
				v310 = a0.wrapping_add(640u64);
				{ let a = [(v310 as u64); 16]; let xs = words1(add_r(splat(((v301.wrapping_shr(32u64 as u32) as u32)) as u32), v309)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `runs_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd0b64b7944ff84e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = ifd25853bdc49a619(cx, fp.wrapping_add(2048), v15, a0, a1, v16);
				v20 = ifd25853bdc49a619(cx, fp.wrapping_add(2048), v15, a0, a2, v16);
				v22 = ne64(v19, v20);
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd42fe4cb7fc1175(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v29: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	v1 = k;
	v15 = 8u32.wrapping_mul(a3);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = icf4e1a1928d3c175(cx, fp.wrapping_add(17920), v1, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = icf4e1a1928d3c175(cx, fp.wrapping_add(17920), v1, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = icf4e1a1928d3c175(cx, fp.wrapping_add(17920), v1, a0, ((v55 as u32)));
	v58 = fla((fp as u64).wrapping_add(19712), 176);
	stj_u64(v1, splat64(v23.wrapping_add(((v29 as u64))) as u64), |j| (((fp as u64).wrapping_add(19712)).wrapping_add(j as u64 * 176)) as *mut u8);
	v62 = fla((fp as u64).wrapping_add(19720), 176);
	stj_u64(v1, splat64(v37.wrapping_add(((v43 as u64))) as u64), |j| (((fp as u64).wrapping_add(19720)).wrapping_add(j as u64 * 176)) as *mut u8);
	v66 = fla((fp as u64).wrapping_add(19728), 176);
	stj_u64(v1, splat64(v57 as u64), |j| (((fp as u64).wrapping_add(19728)).wrapping_add(j as u64 * 176)) as *mut u8);
	v68 = fla((fp as u64).wrapping_add(19736), 176);
	stj_u64(v1, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19736)).wrapping_add(j as u64 * 176)) as *mut u8);
	v70 = fla((fp as u64).wrapping_add(19744), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19744)).wrapping_add(j as u64 * 176)) as *mut u8);
	v72 = ld_u64(((fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	i2331cefc9fb9aaf0(cx, fp.wrapping_add(31232), v1, v72, splat64(v49 as u64), add64(v58, splat64(40u64 as u64)));
	v75 = fla((fp as u64).wrapping_add(25600), 4);
	v77 = fla((fp as u64).wrapping_add(6400), 4);
	v79 = fla((fp as u64).wrapping_add(12288), 176);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(19712), &v1, 176);
	return ;
}

/// `wave_join_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd71cb29857005be(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ibafcd3420a8886b4(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd94f7dc087631bf(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i3a3aef051db8d1a9(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd9c8f1c7ea986b3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v18: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v73: u64;
	let mut v29: u64;
	let mut v72: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: bool;
	let mut v51: u32;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v74: u64;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v18 = i124a139328cf806b(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = i9d87317fe33a7c6f(cx, fp.wrapping_add(9216), v1, a0, a3, a4, v18);
			v24 = v21;
			break 'b3;
		} else {
			v26 = 0u32;
			'l4: loop {
				'b9: {
					v27 = fla((fp as u64).wrapping_add(7168), 4);
					v73 = (fp as u64).wrapping_add(7168);
					v29 = ((v26 as u64)).wrapping_mul(8u64);
					v72 = v29.wrapping_shl(5u64 as u32);
					v30 = add64(v27, splat64(v72 as u64));
					v32 = i9d87317fe33a7c6f(cx, fp.wrapping_add(9216), v1, a0, a3, a4, 11u32.wrapping_add(v26));
					{ let v: R<2> = v32; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v72 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v72 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v72 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v72 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					v34 = any(&v1);
					if v34 {
						v51 = v26.wrapping_add(1u32);
						if v34 {
							if ((v51 < 4u32)) {
								v26 = v51;
								continue 'l4;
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
				v42 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v43 = fla((fp as u64).wrapping_add(8192), 4);
				v74 = (fp as u64).wrapping_add(8192);
				v44 = id21230b0b94ad91c(cx, fp.wrapping_add(9216), v1, splat64(a0 as u64), splat(v42 as u32), v73, v74);
				v46 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
				v47 = and_r(v1, v46);
				v48 = bic_r(v1, v47);
				v49 = any(&v48);
				if v49 {
					v59 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(16 * r))));
					v60 = ic40392be0397b996(cx, fp.wrapping_add(9216), v48, a0, v59);
					v61 = fla((fp as u64).wrapping_add(8320), 4);
					v62 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(16 * r))));
					v66 = lda_u32_o(add64(v60, cat_w(add_r(v62, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v48);
					v68 = bsl_w(v48, cat_w(v66, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
					v24 = v68;
					break 'b3;
				} else {
					v24 = splat64((0i64 as i64) as u64);
					break 'b3;
				}
			}
		}
	}
	return v24;
}

/// `item_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddc598481d9f497a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v19: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v20: R<2>;
	let mut v34: u32;
	v2 = k;
	v10 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v2);
	v12 = lda_u32_o(add64(v10, splat64(0u64 as u64)), v2);
	(v14, v15, v16) = (v2, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v23 = clt_r(splat(v15 as u32), v12);
				v24 = and_r(v14, v23);
				v25 = any(&v24);
				if v25 {
					v28 = i0c1c91319d66e218(cx, fp.wrapping_add(8704), v24, a0, a1, splat(v15 as u32));
					v30 = ia88dd10efad12d2e(cx, fp.wrapping_add(8704), v24, 0u64, 0u32, v16, v28);
					v31 = bsl_w(v24, v30, v16);
					if v25 {
						v34 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v24, v34, v31);
						continue 'l1;
					} else {
						v19 = v31;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		v20 = if271b9791f786c01(cx, fp.wrapping_add(8704), v2, 0u64, 0u32, v19, 24301u64);
		return v20;
	}
}

