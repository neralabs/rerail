//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_enckeys`, called.
pub(super) unsafe extern "C" fn iac149524afd98575(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v15: i64;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v236: u64;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v68: R<4>;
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
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v95: u64;
	let mut v97: i64;
	let mut v98: R<4>;
	let mut v101: u64;
	let mut v105: u64;
	let mut v107: i64;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<4>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v237: u64;
	let mut v202: R<4>;
	let mut v204: R<4>;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v213: R<4>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v223: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v144: R<4>;
	let mut v149: R<4>;
	let mut v154: R<4>;
	let mut v159: R<4>;
	let mut v164: R<4>;
	let mut v169: R<4>;
	let mut v232: R<2>;
	'b3: {
		v3 = k;
		v15 = 0i64;
		v25 = add64(a0, splat64(340u64 as u64));
		v26 = lda_u32(v25, v3);
		v27 = bsl_r(v3, { let w0 = words2(a1); let w1 = words2(v26); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
		v28 = lda_u32(v25, v3);
		v30 = and_r(bsl_r(v3, { let w0 = words2(a1); let w1 = words2(v28); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), splat(1));
		v31 = lda_u32(v25, v3);
		v33 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(bsl_r(v3, { let w0 = words2(a1); let w1 = words2(v31); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
		v34 = fla((fp as u64).wrapping_add(12544), 4);
		v236 = (fp as u64).wrapping_add(12544);
		v35 = add64(a0, splat64(248u64 as u64));
		v36 = fla((fp as u64).wrapping_add(13568), 4);
		v37 = (l64(v35)[first(&v3) & 7] as u64);
		v39 = eq64(v35, splat64(v37 as u64));
		v40 = bic_r(v3, v39);
		v41 = any(&v40);
		if v41 {
			ieaba557a0fc3cdd4(cx, fp.wrapping_add(22016), v3[0], v3[1], v35[0], v35[1], v35[2], v35[3], v33[0], v33[1], v30[0], v30[1]);
			v44 = fla((fp as u64).wrapping_add(27136), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		} else {
			i23b257954309ade4(cx, fp.wrapping_add(22016), v3[0], v3[1], v37, v33[0], v33[1], v30[0], v30[1]);
			v48 = fla((fp as u64).wrapping_add(27136), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		}
	}
	cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(13568), &v3, 32);
	v53 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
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
			v66 = { let c0: R<2> = splat(0u32 as u32); i7e07dd971cfc540b(cx, fp.wrapping_add(22016), v63[0], v63[1], a0[0], a0[1], a0[2], a0[3], v236, c0[0], c0[1]) };
			v68 = { let c0: R<2> = sub_r(v53, splat(1u32 as u32)); i7e07dd971cfc540b(cx, fp.wrapping_add(22016), v63[0], v63[1], a0[0], a0[1], a0[2], a0[3], v236, c0[0], c0[1]) };
			v69 = i51c95e7bfc9488c2(cx, fp.wrapping_add(22016), v63[0], v63[1], v66[0], v66[1], v66[2], v66[3], v68[0], v68[1], v68[2], v68[3], v53[0], v53[1]);
			v70 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v72 = cgt_r(v54, splat(0u32 as u32));
			v73 = and_r(v63, v72);
			v74 = bic_r(v63, v72);
			v75 = any(&v73);
			if v75 {
				v79 = { let c0: R<2> = sub_r(v54, splat(1u32 as u32)); i7e07dd971cfc540b(cx, fp.wrapping_add(22016), v73[0], v73[1], a0[0], a0[1], a0[2], a0[3], v236, c0[0], c0[1]) };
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
		cpy(at((fp as u64).wrapping_add(16384), iota(0), 16), [(v86 as u64); 8], &v63, 16);
		v95 = (((v91.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v97 = (((v91.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v98 = fla((fp as u64).wrapping_add(17408), 16);
		(((v87 as u64)) as *mut u64).write_unaligned(0u64);
		(((v89 as u64)) as *mut i64).write_unaligned(v70);
		v101 = (fp as u64).wrapping_add(17920);
		core::ptr::copy((v86 as u64) as *const u8, (v101 as u64) as *mut u8, 16);
		cpy(at((fp as u64).wrapping_add(17408), iota(0), 16), [(v86 as u64); 8], &v63, 16);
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
						v181 = i7e07dd971cfc540b(cx, fp.wrapping_add(22016), v177[0], v177[1], a0[0], a0[1], a0[2], a0[3], v236, v110[0], v110[1]);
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
						i422e78deaeac895b(cx, fp.wrapping_add(22016), v177[0], v177[1], v181[0], v181[1], v181[2], v181[3], v66[0], v66[1], v66[2], v66[3], v110[0], v110[1], v69[0], v69[1], v69[2], v69[3]);
						v204 = fla((fp as u64).wrapping_add(26624), 4);
						cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(26624), &v177, 16);
						v207 = fla((fp as u64).wrapping_add(20224), 16);
						ib9c4a2039d54f0eb(cx, fp.wrapping_add(22016), v177[0], v177[1], v84[0], v84[1], v84[2], v84[3], v237);
						v209 = fla((fp as u64).wrapping_add(23552), 16);
						cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(23552), &v177, 16);
						cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(23552), &v177, 16);
						v213 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v215 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v216 = bsl_w(v177, v213, v115);
						v217 = bsl_w(v177, v215, v116);
						v218 = fla((fp as u64).wrapping_add(20736), 16);
						i8279db59100aa1d9(cx, fp.wrapping_add(22016), v177[0], v177[1], v98[0], v98[1], v98[2], v98[3], v237);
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
			sta_u64_o(add64(v140, cat_w(v139, R([vdupq_n_u32(0); 2]))), v63, v121);
			v144 = lda_u64(v35, v63);
			sta_u64_o(add64(v144, cat_w(add_r(v139, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v122);
			v149 = lda_u64(v35, v63);
			sta_u64_o(add64(v149, cat_w(add_r(v139, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v123);
			v154 = lda_u64(v35, v63);
			sta_u64_o(add64(v154, cat_w(add_r(v139, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v124);
			v159 = lda_u64(v35, v63);
			sta_u64_o(add64(v159, cat_w(add_r(v139, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v125);
			v164 = lda_u64(v35, v63);
			sta_u64_o(add64(v164, cat_w(add_r(v139, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v126);
			v169 = lda_u64(v35, v63);
			sta_u32_o(add64(v169, cat_w(add_r(v139, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v127);
			return ;
		}
	} else {
		return ;
	}
}

/// `wave_head_claim_items_inner`, called.
pub(super) unsafe extern "C" fn iac38cddc43af056e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v7[0], v7[1]);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i8de33ad058794304(cx, fp.wrapping_add(27136), v57[0], v57[1], v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v108[0], v108[1], v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v57[0], v57[1], v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v57[0], v57[1]);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_checkpoint`, called.
pub(super) unsafe extern "C" fn iac3b5f1e787af695(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	v3 = k;
	v13 = i05f56ea94553912a(cx, fp.wrapping_add(2048), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 3u32);
	v15 = { let c0: R<2> = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))); r += 1; } R(_o) }); i670813c80ae001a7(cx, fp.wrapping_add(2048), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 4u32, c0[0], c0[1]) };
	v20 = { let c0: R<2> = mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v13); idb86b833c9d4c261(cx, fp.wrapping_add(4096), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], v15[0], v15[1], c0[0], c0[1], 8u32) };
	v22 = cge_r(v13, splat(8u32 as u32));
	v23 = bic_r(v3, v22);
	v24 = (!0u64);
	return and_r(v20, bsl_w(v23, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v13, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v24 as u64)));
}

/// `member_kill`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn iac57b7ca53d028a7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v40: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v84: bool;
	let mut v95: bool;
	let mut v86: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v118: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: u32;
	'b3: {
		v3 = k;
		v17 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v19 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		if ((!v17)) {
			v28 = (((v19.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = { let c0: R<2> = add_r(splat(v28 as u32), a2); idfe3e20cc9cdb634(cx, fp.wrapping_add(34816), v3[0], v3[1], v19, 0u32, c0[0], c0[1], 1u32, 0u64) };
			v32 = lo::<2, 4>(v30);
			v40 = v32;
			break 'b3;
		} else {
			'b6: {
				v34 = id1fbf54661db8b9f(cx, fp.wrapping_add(33280), v3[0], v3[1], v20, a2[0], a2[1]);
				v35 = ceq_r(v34, R([vdupq_n_u32(0); 2]));
				v36 = v35;
				v37 = bic_r(v3, v36);
				v38 = any(&v37);
				if v38 {
					v42 = id24492041b0afb05(cx, fp.wrapping_add(33280), v37[0], v37[1], v20, a2[0], a2[1]);
					v44 = bsl_r(v37, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v42.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v35);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v35;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = and_r(v3, v48);
			v50 = bic_r(v3, v49);
			v51 = any(&v50);
			if v51 {
				v53 = fla((fp as u64).wrapping_add(8448), 368);
				v54 = fla((fp as u64).wrapping_add(20224), 4);
				ib64b7991c0de2088(cx, fp.wrapping_add(33280), v50[0], v50[1], a0, v22, v20, a2[0], a2[1], v24);
				v56 = fla((fp as u64).wrapping_add(52224), 368);
				cpyb((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(52224), &v50, 368);
				v59 = i39188dd3090cae7b(cx, fp.wrapping_add(33280), v50[0], v50[1], v53[0], v53[1], v53[2], v53[3]);
				(v62, v63, v64, v65) = (v50, v59, v49, splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v62);
						if v66 {
							v74 = cne_r(v63, splat(4294967295u32 as u32));
							v75 = and_r(v62, v74);
							v76 = any(&v75);
							if v76 {
								(v81, v82, v83) = (v75, 0u32, splat(if true { u32::MAX } else { 0 }));
								'l15: loop {
									'b20: {
										v84 = any(&v81);
										if v84 {
											'b21: {
												v95 = (v82 < v24);
												if v95 {
													v98 = bsl_r(v81, v83, splat(if v95 { u32::MAX } else { 0 }));
													v101 = v98;
													break 'b21;
												} else {
													v101 = splat(if v95 { u32::MAX } else { 0 });
													break 'b21;
												}
											}
											v102 = v101;
											v103 = and_r(v81, v102);
											v104 = any(&v103);
											if v104 {
												v107 = { let c0: R<4> = add64(v53, splat64(184u64 as u64)); let c1: R<2> = splat(v82 as u32); i38fd34070b408a98(cx, fp.wrapping_add(33280), v103[0], v103[1], c0[0], c0[1], c0[2], c0[3], v63[0], v63[1], c1[0], c1[1]) };
												v108 = ie1691c7da75cbff1(cx, fp.wrapping_add(33280), v103[0], v103[1], v20, a2[0], a2[1], v82);
												v110 = bsl_r(v103, eq64(v107, v108), v83);
												v111 = bic_r(v103, v64);
												v112 = any(&v111);
												if v112 {
													v115 = v82.wrapping_add(1u32);
													(v81, v82, v83) = (v111, v115, v110);
													continue 'l15;
												} else {
													v86 = v110;
													break 'b20;
												}
											} else {
												v86 = v83;
												break 'b20;
											}
										} else {
											v86 = v83;
											break 'b20;
										}
									}
									v87 = bic_r(v75, v64);
									v88 = v86;
									v89 = and_r(v87, v88);
									v90 = bsl_r(v89, v63, v65);
									v91 = orr_r(v64, v89);
									v92 = bic_r(v75, v91);
									v93 = any(&v92);
									if v93 {
										v118 = i39188dd3090cae7b(cx, fp.wrapping_add(33280), v92[0], v92[1], v53[0], v53[1], v53[2], v53[3]);
										(v62, v63, v64, v65) = (v92, v118, v91, v90);
										continue 'l9;
									} else {
										(v68, v69) = (v91, v90);
										break 'b14;
									}
								}
							} else {
								(v68, v69) = (v64, v65);
								break 'b14;
							}
						} else {
							(v68, v69) = (v64, v65);
							break 'b14;
						}
					}
					v70 = bic_r(v50, v68);
					v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
					v40 = v71;
					break 'b3;
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `blk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn iac68457e1027d9d1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v21: R<2>;
	let mut v29: u64;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<4>;
	let mut v83: R<4>;
	let mut v84: bool;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<4>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<4>;
	let mut v98: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v122: R<4>;
	let mut v111: R<4>;
	let mut v123: bool;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<4>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v147: R<4>;
	let mut v135: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v159: R<4>;
	let mut v148: R<4>;
	let mut v160: bool;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<4>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v184: R<4>;
	let mut v172: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v193: R<4>;
	let mut v196: R<4>;
	let mut v185: R<4>;
	let mut v197: bool;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: R<4>;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v221: R<4>;
	let mut v209: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v222: R<4>;
	let mut v234: bool;
	let mut v236: R<4>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v245: R<4>;
	let mut v248: R<4>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v258: R<4>;
	let mut v246: R<4>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v265: R<2>;
	let mut v267: R<4>;
	let mut v270: R<4>;
	let mut v259: R<4>;
	let mut v271: bool;
	let mut v273: R<4>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<4>;
	let mut v285: R<4>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v295: R<4>;
	let mut v283: R<4>;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v302: R<2>;
	let mut v304: R<4>;
	let mut v307: R<4>;
	let mut v296: R<4>;
	let mut v308: bool;
	let mut v310: R<4>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v319: R<4>;
	let mut v322: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v332: R<4>;
	let mut v320: R<4>;
	let mut v336: R<4>;
	let mut v337: R<4>;
	let mut v339: R<2>;
	let mut v341: R<4>;
	let mut v344: R<4>;
	let mut v333: R<4>;
	let mut v345: bool;
	let mut v347: R<4>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v356: R<4>;
	let mut v359: R<4>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v369: R<4>;
	let mut v357: R<4>;
	let mut v373: R<4>;
	let mut v374: R<4>;
	let mut v376: R<2>;
	let mut v378: R<4>;
	let mut v381: R<4>;
	let mut v370: R<4>;
	let mut v382: bool;
	let mut v384: R<4>;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v393: R<4>;
	let mut v396: R<4>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v406: R<4>;
	let mut v394: R<4>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v413: R<2>;
	let mut v415: R<4>;
	let mut v418: R<4>;
	let mut v407: R<4>;
	let mut v419: bool;
	let mut v421: R<4>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v430: R<4>;
	let mut v433: R<4>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v443: R<4>;
	let mut v431: R<4>;
	let mut v447: R<4>;
	let mut v448: R<4>;
	let mut v450: R<2>;
	let mut v452: R<4>;
	let mut v455: R<4>;
	let mut v444: R<4>;
	let mut v456: bool;
	let mut v458: R<4>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v467: R<4>;
	let mut v470: R<4>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v480: R<4>;
	let mut v468: R<4>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v487: R<2>;
	let mut v489: R<4>;
	let mut v492: R<4>;
	let mut v481: R<4>;
	let mut v493: bool;
	let mut v495: R<4>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: bool;
	let mut v504: R<4>;
	let mut v507: R<4>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v517: R<4>;
	let mut v505: R<4>;
	let mut v521: R<4>;
	let mut v522: R<4>;
	let mut v524: R<2>;
	let mut v526: R<4>;
	let mut v529: R<4>;
	let mut v518: R<4>;
	let mut v530: bool;
	let mut v532: R<4>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v541: R<4>;
	let mut v544: R<4>;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: bool;
	let mut v554: R<4>;
	let mut v542: R<4>;
	let mut v558: R<4>;
	let mut v559: R<4>;
	let mut v561: R<2>;
	let mut v563: R<4>;
	let mut v566: R<4>;
	let mut v555: R<4>;
	let mut v567: bool;
	let mut v569: R<4>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v578: R<4>;
	let mut v581: R<4>;
	let mut v583: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v591: R<4>;
	let mut v579: R<4>;
	let mut v595: R<4>;
	let mut v596: R<4>;
	let mut v598: R<2>;
	let mut v600: R<4>;
	let mut v603: R<4>;
	let mut v592: R<4>;
	let mut v604: bool;
	let mut v606: R<4>;
	let mut v608: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v615: R<4>;
	let mut v618: R<4>;
	let mut v620: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v628: R<4>;
	let mut v616: R<4>;
	let mut v632: R<4>;
	let mut v633: R<4>;
	let mut v635: R<2>;
	let mut v637: R<4>;
	let mut v640: R<4>;
	let mut v629: R<4>;
	let mut v641: bool;
	let mut v643: R<4>;
	let mut v645: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v652: R<4>;
	let mut v655: R<4>;
	let mut v657: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v665: R<4>;
	let mut v653: R<4>;
	let mut v669: R<4>;
	let mut v670: R<4>;
	let mut v672: R<2>;
	let mut v674: R<4>;
	let mut v677: R<4>;
	let mut v666: R<4>;
	let mut v678: bool;
	let mut v680: R<4>;
	let mut v682: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: bool;
	let mut v689: R<4>;
	let mut v692: R<4>;
	let mut v694: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: bool;
	let mut v702: R<4>;
	let mut v690: R<4>;
	let mut v706: R<4>;
	let mut v707: R<4>;
	let mut v709: R<2>;
	let mut v711: R<4>;
	let mut v714: R<4>;
	let mut v703: R<4>;
	let mut v715: bool;
	let mut v717: R<4>;
	let mut v719: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: bool;
	let mut v726: R<4>;
	let mut v729: R<4>;
	let mut v731: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: bool;
	let mut v739: R<4>;
	let mut v727: R<4>;
	let mut v743: R<4>;
	let mut v744: R<4>;
	let mut v746: R<2>;
	let mut v748: R<4>;
	let mut v751: R<4>;
	let mut v740: R<4>;
	let mut v752: bool;
	let mut v754: R<4>;
	let mut v756: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: bool;
	let mut v763: R<4>;
	let mut v766: R<4>;
	let mut v768: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: bool;
	let mut v776: R<4>;
	let mut v764: R<4>;
	let mut v780: R<4>;
	let mut v781: R<4>;
	let mut v783: R<2>;
	let mut v785: R<4>;
	let mut v788: R<4>;
	let mut v777: R<4>;
	let mut v789: bool;
	let mut v791: R<4>;
	let mut v794: R<4>;
	let mut v795: R<4>;
	'b5: {
		v21 = k;
		v29 = 0u64;
		v48 = (l64(a0)[first(&v21) & 7] as u64);
		v50 = eq64(a0, splat64(v48 as u64));
		v51 = bic_r(v21, v50);
		v52 = any(&v51);
		if v52 {
			'b6: {
				v54 = lda_u64(a0, v21);
				v55 = ia00d42e7bb155a22(cx, fp.wrapping_add(6656), v21[0], v21[1], v54[0], v54[1], v54[2], v54[3], a1[0], a1[1]);
				v57 = lda_u64_o(add64(v55, splat64(16u64 as u64)), v21);
				v58 = add64(a0, splat64(168u64 as u64));
				v59 = lda_u64(v58, v21);
				v61 = lda_u32_o(add64(v59, splat64(0u64 as u64)), v21);
				v63 = lo::<2, 4>(shr64(v57, (32u64 as u32) % 64));
				v65 = ceq_r(v61, v63);
				v66 = and_r(v21, v65);
				v67 = bic_r(v21, v65);
				v68 = any(&v66);
				if v68 {
					v75 = lda_u64(add64(a0, splat64(8u64 as u64)), v66);
					v76 = lda_u64(v58, v66);
					v78 = lda_u32_o(add64(v76, splat64(4u64 as u64)), v66);
					v80 = sub64(v75, cat_w(v78, R([vdupq_n_u32(0); 2])));
					v83 = v80;
					break 'b6;
				} else {
					v83 = splat64(v29 as u64);
					break 'b6;
				}
			}
			'b11: {
				v84 = any(&v67);
				if v84 {
					'b14: {
						v86 = lda_u64(v58, v67);
						v88 = lda_u32_o(add64(v86, splat64(0u64 as u64)), v67);
						v90 = ceq_r(v88, splat(0u32 as u32));
						v91 = bic_r(v67, v90);
						v92 = any(&v91);
						if v92 {
							'b15: {
								v100 = lda_u64(v58, v91);
								v102 = lda_u32_o(add64(v100, splat64(8u64 as u64)), v91);
								v104 = ceq_r(v102, v63);
								v105 = and_r(v91, v104);
								v106 = bic_r(v91, v104);
								v107 = any(&v105);
								if v107 {
									v114 = lda_u64(add64(a0, splat64(16u64 as u64)), v105);
									v115 = lda_u64(v58, v105);
									v117 = lda_u32_o(add64(v115, splat64(12u64 as u64)), v105);
									v119 = sub64(v114, cat_w(v117, R([vdupq_n_u32(0); 2])));
									v122 = v119;
									break 'b15;
								} else {
									v122 = splat64(v29 as u64);
									break 'b15;
								}
							}
							'b20: {
								v123 = any(&v106);
								if v123 {
									'b23: {
										v125 = lda_u64(v58, v106);
										v127 = lda_u32_o(add64(v125, splat64(8u64 as u64)), v106);
										v129 = ceq_r(v127, splat(0u32 as u32));
										v130 = bic_r(v106, v129);
										v131 = any(&v130);
										if v131 {
											'b24: {
												v137 = lda_u64(v58, v130);
												v139 = lda_u32_o(add64(v137, splat64(16u64 as u64)), v130);
												v141 = ceq_r(v139, v63);
												v142 = and_r(v130, v141);
												v143 = bic_r(v130, v141);
												v144 = any(&v142);
												if v144 {
													v151 = lda_u64(add64(a0, splat64(24u64 as u64)), v142);
													v152 = lda_u64(v58, v142);
													v154 = lda_u32_o(add64(v152, splat64(20u64 as u64)), v142);
													v156 = sub64(v151, cat_w(v154, R([vdupq_n_u32(0); 2])));
													v159 = v156;
													break 'b24;
												} else {
													v159 = splat64(v29 as u64);
													break 'b24;
												}
											}
											'b29: {
												v160 = any(&v143);
												if v160 {
													'b32: {
														v162 = lda_u64(v58, v143);
														v164 = lda_u32_o(add64(v162, splat64(16u64 as u64)), v143);
														v166 = ceq_r(v164, splat(0u32 as u32));
														v167 = bic_r(v143, v166);
														v168 = any(&v167);
														if v168 {
															'b33: {
																v174 = lda_u64(v58, v167);
																v176 = lda_u32_o(add64(v174, splat64(24u64 as u64)), v167);
																v178 = ceq_r(v176, v63);
																v179 = and_r(v167, v178);
																v180 = bic_r(v167, v178);
																v181 = any(&v179);
																if v181 {
																	v188 = lda_u64(add64(a0, splat64(32u64 as u64)), v179);
																	v189 = lda_u64(v58, v179);
																	v191 = lda_u32_o(add64(v189, splat64(28u64 as u64)), v179);
																	v193 = sub64(v188, cat_w(v191, R([vdupq_n_u32(0); 2])));
																	v196 = v193;
																	break 'b33;
																} else {
																	v196 = splat64(v29 as u64);
																	break 'b33;
																}
															}
															'b38: {
																v197 = any(&v180);
																if v197 {
																	'b41: {
																		v199 = lda_u64(v58, v180);
																		v201 = lda_u32_o(add64(v199, splat64(24u64 as u64)), v180);
																		v203 = ceq_r(v201, splat(0u32 as u32));
																		v204 = bic_r(v180, v203);
																		v205 = any(&v204);
																		if v205 {
																			'b42: {
																				v211 = lda_u64(v58, v204);
																				v213 = lda_u32_o(add64(v211, splat64(32u64 as u64)), v204);
																				v215 = ceq_r(v213, v63);
																				v216 = and_r(v204, v215);
																				v217 = bic_r(v204, v215);
																				v218 = any(&v216);
																				if v218 {
																					v225 = lda_u64(add64(a0, splat64(40u64 as u64)), v216);
																					v226 = lda_u64(v58, v216);
																					v228 = lda_u32_o(add64(v226, splat64(36u64 as u64)), v216);
																					v230 = sub64(v225, cat_w(v228, R([vdupq_n_u32(0); 2])));
																					v233 = v230;
																					break 'b42;
																				} else {
																					v233 = splat64(v29 as u64);
																					break 'b42;
																				}
																			}
																			'b47: {
																				v234 = any(&v217);
																				if v234 {
																					'b50: {
																						v236 = lda_u64(v58, v217);
																						v238 = lda_u32_o(add64(v236, splat64(32u64 as u64)), v217);
																						v240 = ceq_r(v238, splat(0u32 as u32));
																						v241 = bic_r(v217, v240);
																						v242 = any(&v241);
																						if v242 {
																							'b51: {
																								v248 = lda_u64(v58, v241);
																								v250 = lda_u32_o(add64(v248, splat64(40u64 as u64)), v241);
																								v252 = ceq_r(v250, v63);
																								v253 = and_r(v241, v252);
																								v254 = bic_r(v241, v252);
																								v255 = any(&v253);
																								if v255 {
																									v262 = lda_u64(add64(a0, splat64(48u64 as u64)), v253);
																									v263 = lda_u64(v58, v253);
																									v265 = lda_u32_o(add64(v263, splat64(44u64 as u64)), v253);
																									v267 = sub64(v262, cat_w(v265, R([vdupq_n_u32(0); 2])));
																									v270 = v267;
																									break 'b51;
																								} else {
																									v270 = splat64(v29 as u64);
																									break 'b51;
																								}
																							}
																							'b56: {
																								v271 = any(&v254);
																								if v271 {
																									'b59: {
																										v273 = lda_u64(v58, v254);
																										v275 = lda_u32_o(add64(v273, splat64(40u64 as u64)), v254);
																										v277 = ceq_r(v275, splat(0u32 as u32));
																										v278 = bic_r(v254, v277);
																										v279 = any(&v278);
																										if v279 {
																											'b60: {
																												v285 = lda_u64(v58, v278);
																												v287 = lda_u32_o(add64(v285, splat64(48u64 as u64)), v278);
																												v289 = ceq_r(v287, v63);
																												v290 = and_r(v278, v289);
																												v291 = bic_r(v278, v289);
																												v292 = any(&v290);
																												if v292 {
																													v299 = lda_u64(add64(a0, splat64(56u64 as u64)), v290);
																													v300 = lda_u64(v58, v290);
																													v302 = lda_u32_o(add64(v300, splat64(52u64 as u64)), v290);
																													v304 = sub64(v299, cat_w(v302, R([vdupq_n_u32(0); 2])));
																													v307 = v304;
																													break 'b60;
																												} else {
																													v307 = splat64(v29 as u64);
																													break 'b60;
																												}
																											}
																											'b65: {
																												v308 = any(&v291);
																												if v308 {
																													'b68: {
																														v310 = lda_u64(v58, v291);
																														v312 = lda_u32_o(add64(v310, splat64(48u64 as u64)), v291);
																														v314 = ceq_r(v312, splat(0u32 as u32));
																														v315 = bic_r(v291, v314);
																														v316 = any(&v315);
																														if v316 {
																															'b69: {
																																v322 = lda_u64(v58, v315);
																																v324 = lda_u32_o(add64(v322, splat64(56u64 as u64)), v315);
																																v326 = ceq_r(v324, v63);
																																v327 = and_r(v315, v326);
																																v328 = bic_r(v315, v326);
																																v329 = any(&v327);
																																if v329 {
																																	v336 = lda_u64(add64(a0, splat64(64u64 as u64)), v327);
																																	v337 = lda_u64(v58, v327);
																																	v339 = lda_u32_o(add64(v337, splat64(60u64 as u64)), v327);
																																	v341 = sub64(v336, cat_w(v339, R([vdupq_n_u32(0); 2])));
																																	v344 = v341;
																																	break 'b69;
																																} else {
																																	v344 = splat64(v29 as u64);
																																	break 'b69;
																																}
																															}
																															'b74: {
																																v345 = any(&v328);
																																if v345 {
																																	'b77: {
																																		v347 = lda_u64(v58, v328);
																																		v349 = lda_u32_o(add64(v347, splat64(56u64 as u64)), v328);
																																		v351 = ceq_r(v349, splat(0u32 as u32));
																																		v352 = bic_r(v328, v351);
																																		v353 = any(&v352);
																																		if v353 {
																																			'b78: {
																																				v359 = lda_u64(v58, v352);
																																				v361 = lda_u32_o(add64(v359, splat64(64u64 as u64)), v352);
																																				v363 = ceq_r(v361, v63);
																																				v364 = and_r(v352, v363);
																																				v365 = bic_r(v352, v363);
																																				v366 = any(&v364);
																																				if v366 {
																																					v373 = lda_u64(add64(a0, splat64(72u64 as u64)), v364);
																																					v374 = lda_u64(v58, v364);
																																					v376 = lda_u32_o(add64(v374, splat64(68u64 as u64)), v364);
																																					v378 = sub64(v373, cat_w(v376, R([vdupq_n_u32(0); 2])));
																																					v381 = v378;
																																					break 'b78;
																																				} else {
																																					v381 = splat64(v29 as u64);
																																					break 'b78;
																																				}
																																			}
																																			'b83: {
																																				v382 = any(&v365);
																																				if v382 {
																																					'b86: {
																																						v384 = lda_u64(v58, v365);
																																						v386 = lda_u32_o(add64(v384, splat64(64u64 as u64)), v365);
																																						v388 = ceq_r(v386, splat(0u32 as u32));
																																						v389 = bic_r(v365, v388);
																																						v390 = any(&v389);
																																						if v390 {
																																							'b87: {
																																								v396 = lda_u64(v58, v389);
																																								v398 = lda_u32_o(add64(v396, splat64(72u64 as u64)), v389);
																																								v400 = ceq_r(v398, v63);
																																								v401 = and_r(v389, v400);
																																								v402 = bic_r(v389, v400);
																																								v403 = any(&v401);
																																								if v403 {
																																									v410 = lda_u64(add64(a0, splat64(80u64 as u64)), v401);
																																									v411 = lda_u64(v58, v401);
																																									v413 = lda_u32_o(add64(v411, splat64(76u64 as u64)), v401);
																																									v415 = sub64(v410, cat_w(v413, R([vdupq_n_u32(0); 2])));
																																									v418 = v415;
																																									break 'b87;
																																								} else {
																																									v418 = splat64(v29 as u64);
																																									break 'b87;
																																								}
																																							}
																																							'b92: {
																																								v419 = any(&v402);
																																								if v419 {
																																									'b95: {
																																										v421 = lda_u64(v58, v402);
																																										v423 = lda_u32_o(add64(v421, splat64(72u64 as u64)), v402);
																																										v425 = ceq_r(v423, splat(0u32 as u32));
																																										v426 = bic_r(v402, v425);
																																										v427 = any(&v426);
																																										if v427 {
																																											'b96: {
																																												v433 = lda_u64(v58, v426);
																																												v435 = lda_u32_o(add64(v433, splat64(80u64 as u64)), v426);
																																												v437 = ceq_r(v435, v63);
																																												v438 = and_r(v426, v437);
																																												v439 = bic_r(v426, v437);
																																												v440 = any(&v438);
																																												if v440 {
																																													v447 = lda_u64(add64(a0, splat64(88u64 as u64)), v438);
																																													v448 = lda_u64(v58, v438);
																																													v450 = lda_u32_o(add64(v448, splat64(84u64 as u64)), v438);
																																													v452 = sub64(v447, cat_w(v450, R([vdupq_n_u32(0); 2])));
																																													v455 = v452;
																																													break 'b96;
																																												} else {
																																													v455 = splat64(v29 as u64);
																																													break 'b96;
																																												}
																																											}
																																											'b101: {
																																												v456 = any(&v439);
																																												if v456 {
																																													'b104: {
																																														v458 = lda_u64(v58, v439);
																																														v460 = lda_u32_o(add64(v458, splat64(80u64 as u64)), v439);
																																														v462 = ceq_r(v460, splat(0u32 as u32));
																																														v463 = bic_r(v439, v462);
																																														v464 = any(&v463);
																																														if v464 {
																																															'b105: {
																																																v470 = lda_u64(v58, v463);
																																																v472 = lda_u32_o(add64(v470, splat64(88u64 as u64)), v463);
																																																v474 = ceq_r(v472, v63);
																																																v475 = and_r(v463, v474);
																																																v476 = bic_r(v463, v474);
																																																v477 = any(&v475);
																																																if v477 {
																																																	v484 = lda_u64(add64(a0, splat64(96u64 as u64)), v475);
																																																	v485 = lda_u64(v58, v475);
																																																	v487 = lda_u32_o(add64(v485, splat64(92u64 as u64)), v475);
																																																	v489 = sub64(v484, cat_w(v487, R([vdupq_n_u32(0); 2])));
																																																	v492 = v489;
																																																	break 'b105;
																																																} else {
																																																	v492 = splat64(v29 as u64);
																																																	break 'b105;
																																																}
																																															}
																																															'b110: {
																																																v493 = any(&v476);
																																																if v493 {
																																																	'b113: {
																																																		v495 = lda_u64(v58, v476);
																																																		v497 = lda_u32_o(add64(v495, splat64(88u64 as u64)), v476);
																																																		v499 = ceq_r(v497, splat(0u32 as u32));
																																																		v500 = bic_r(v476, v499);
																																																		v501 = any(&v500);
																																																		if v501 {
																																																			'b114: {
																																																				v507 = lda_u64(v58, v500);
																																																				v509 = lda_u32_o(add64(v507, splat64(96u64 as u64)), v500);
																																																				v511 = ceq_r(v509, v63);
																																																				v512 = and_r(v500, v511);
																																																				v513 = bic_r(v500, v511);
																																																				v514 = any(&v512);
																																																				if v514 {
																																																					v521 = lda_u64(add64(a0, splat64(104u64 as u64)), v512);
																																																					v522 = lda_u64(v58, v512);
																																																					v524 = lda_u32_o(add64(v522, splat64(100u64 as u64)), v512);
																																																					v526 = sub64(v521, cat_w(v524, R([vdupq_n_u32(0); 2])));
																																																					v529 = v526;
																																																					break 'b114;
																																																				} else {
																																																					v529 = splat64(v29 as u64);
																																																					break 'b114;
																																																				}
																																																			}
																																																			'b119: {
																																																				v530 = any(&v513);
																																																				if v530 {
																																																					'b122: {
																																																						v532 = lda_u64(v58, v513);
																																																						v534 = lda_u32_o(add64(v532, splat64(96u64 as u64)), v513);
																																																						v536 = ceq_r(v534, splat(0u32 as u32));
																																																						v537 = bic_r(v513, v536);
																																																						v538 = any(&v537);
																																																						if v538 {
																																																							'b123: {
																																																								v544 = lda_u64(v58, v537);
																																																								v546 = lda_u32_o(add64(v544, splat64(104u64 as u64)), v537);
																																																								v548 = ceq_r(v546, v63);
																																																								v549 = and_r(v537, v548);
																																																								v550 = bic_r(v537, v548);
																																																								v551 = any(&v549);
																																																								if v551 {
																																																									v558 = lda_u64(add64(a0, splat64(112u64 as u64)), v549);
																																																									v559 = lda_u64(v58, v549);
																																																									v561 = lda_u32_o(add64(v559, splat64(108u64 as u64)), v549);
																																																									v563 = sub64(v558, cat_w(v561, R([vdupq_n_u32(0); 2])));
																																																									v566 = v563;
																																																									break 'b123;
																																																								} else {
																																																									v566 = splat64(v29 as u64);
																																																									break 'b123;
																																																								}
																																																							}
																																																							'b128: {
																																																								v567 = any(&v550);
																																																								if v567 {
																																																									'b131: {
																																																										v569 = lda_u64(v58, v550);
																																																										v571 = lda_u32_o(add64(v569, splat64(104u64 as u64)), v550);
																																																										v573 = ceq_r(v571, splat(0u32 as u32));
																																																										v574 = bic_r(v550, v573);
																																																										v575 = any(&v574);
																																																										if v575 {
																																																											'b132: {
																																																												v581 = lda_u64(v58, v574);
																																																												v583 = lda_u32_o(add64(v581, splat64(112u64 as u64)), v574);
																																																												v585 = ceq_r(v583, v63);
																																																												v586 = and_r(v574, v585);
																																																												v587 = bic_r(v574, v585);
																																																												v588 = any(&v586);
																																																												if v588 {
																																																													v595 = lda_u64(add64(a0, splat64(120u64 as u64)), v586);
																																																													v596 = lda_u64(v58, v586);
																																																													v598 = lda_u32_o(add64(v596, splat64(116u64 as u64)), v586);
																																																													v600 = sub64(v595, cat_w(v598, R([vdupq_n_u32(0); 2])));
																																																													v603 = v600;
																																																													break 'b132;
																																																												} else {
																																																													v603 = splat64(v29 as u64);
																																																													break 'b132;
																																																												}
																																																											}
																																																											'b137: {
																																																												v604 = any(&v587);
																																																												if v604 {
																																																													'b140: {
																																																														v606 = lda_u64(v58, v587);
																																																														v608 = lda_u32_o(add64(v606, splat64(112u64 as u64)), v587);
																																																														v610 = ceq_r(v608, splat(0u32 as u32));
																																																														v611 = bic_r(v587, v610);
																																																														v612 = any(&v611);
																																																														if v612 {
																																																															'b141: {
																																																																v618 = lda_u64(v58, v611);
																																																																v620 = lda_u32_o(add64(v618, splat64(120u64 as u64)), v611);
																																																																v622 = ceq_r(v620, v63);
																																																																v623 = and_r(v611, v622);
																																																																v624 = bic_r(v611, v622);
																																																																v625 = any(&v623);
																																																																if v625 {
																																																																	v632 = lda_u64(add64(a0, splat64(128u64 as u64)), v623);
																																																																	v633 = lda_u64(v58, v623);
																																																																	v635 = lda_u32_o(add64(v633, splat64(124u64 as u64)), v623);
																																																																	v637 = sub64(v632, cat_w(v635, R([vdupq_n_u32(0); 2])));
																																																																	v640 = v637;
																																																																	break 'b141;
																																																																} else {
																																																																	v640 = splat64(v29 as u64);
																																																																	break 'b141;
																																																																}
																																																															}
																																																															'b146: {
																																																																v641 = any(&v624);
																																																																if v641 {
																																																																	'b149: {
																																																																		v643 = lda_u64(v58, v624);
																																																																		v645 = lda_u32_o(add64(v643, splat64(120u64 as u64)), v624);
																																																																		v647 = ceq_r(v645, splat(0u32 as u32));
																																																																		v648 = bic_r(v624, v647);
																																																																		v649 = any(&v648);
																																																																		if v649 {
																																																																			'b150: {
																																																																				v655 = lda_u64(v58, v648);
																																																																				v657 = lda_u32_o(add64(v655, splat64(128u64 as u64)), v648);
																																																																				v659 = ceq_r(v657, v63);
																																																																				v660 = and_r(v648, v659);
																																																																				v661 = bic_r(v648, v659);
																																																																				v662 = any(&v660);
																																																																				if v662 {
																																																																					v669 = lda_u64(add64(a0, splat64(136u64 as u64)), v660);
																																																																					v670 = lda_u64(v58, v660);
																																																																					v672 = lda_u32_o(add64(v670, splat64(132u64 as u64)), v660);
																																																																					v674 = sub64(v669, cat_w(v672, R([vdupq_n_u32(0); 2])));
																																																																					v677 = v674;
																																																																					break 'b150;
																																																																				} else {
																																																																					v677 = splat64(v29 as u64);
																																																																					break 'b150;
																																																																				}
																																																																			}
																																																																			'b155: {
																																																																				v678 = any(&v661);
																																																																				if v678 {
																																																																					'b158: {
																																																																						v680 = lda_u64(v58, v661);
																																																																						v682 = lda_u32_o(add64(v680, splat64(128u64 as u64)), v661);
																																																																						v684 = ceq_r(v682, splat(0u32 as u32));
																																																																						v685 = bic_r(v661, v684);
																																																																						v686 = any(&v685);
																																																																						if v686 {
																																																																							'b159: {
																																																																								v692 = lda_u64(v58, v685);
																																																																								v694 = lda_u32_o(add64(v692, splat64(136u64 as u64)), v685);
																																																																								v696 = ceq_r(v694, v63);
																																																																								v697 = and_r(v685, v696);
																																																																								v698 = bic_r(v685, v696);
																																																																								v699 = any(&v697);
																																																																								if v699 {
																																																																									v706 = lda_u64(add64(a0, splat64(144u64 as u64)), v697);
																																																																									v707 = lda_u64(v58, v697);
																																																																									v709 = lda_u32_o(add64(v707, splat64(140u64 as u64)), v697);
																																																																									v711 = sub64(v706, cat_w(v709, R([vdupq_n_u32(0); 2])));
																																																																									v714 = v711;
																																																																									break 'b159;
																																																																								} else {
																																																																									v714 = splat64(v29 as u64);
																																																																									break 'b159;
																																																																								}
																																																																							}
																																																																							'b164: {
																																																																								v715 = any(&v698);
																																																																								if v715 {
																																																																									'b167: {
																																																																										v717 = lda_u64(v58, v698);
																																																																										v719 = lda_u32_o(add64(v717, splat64(136u64 as u64)), v698);
																																																																										v721 = ceq_r(v719, splat(0u32 as u32));
																																																																										v722 = bic_r(v698, v721);
																																																																										v723 = any(&v722);
																																																																										if v723 {
																																																																											'b168: {
																																																																												v729 = lda_u64(v58, v722);
																																																																												v731 = lda_u32_o(add64(v729, splat64(144u64 as u64)), v722);
																																																																												v733 = ceq_r(v731, v63);
																																																																												v734 = and_r(v722, v733);
																																																																												v735 = bic_r(v722, v733);
																																																																												v736 = any(&v734);
																																																																												if v736 {
																																																																													v743 = lda_u64(add64(a0, splat64(152u64 as u64)), v734);
																																																																													v744 = lda_u64(v58, v734);
																																																																													v746 = lda_u32_o(add64(v744, splat64(148u64 as u64)), v734);
																																																																													v748 = sub64(v743, cat_w(v746, R([vdupq_n_u32(0); 2])));
																																																																													v751 = v748;
																																																																													break 'b168;
																																																																												} else {
																																																																													v751 = splat64(v29 as u64);
																																																																													break 'b168;
																																																																												}
																																																																											}
																																																																											'b173: {
																																																																												v752 = any(&v735);
																																																																												if v752 {
																																																																													'b176: {
																																																																														v754 = lda_u64(v58, v735);
																																																																														v756 = lda_u32_o(add64(v754, splat64(144u64 as u64)), v735);
																																																																														v758 = ceq_r(v756, splat(0u32 as u32));
																																																																														v759 = bic_r(v735, v758);
																																																																														v760 = any(&v759);
																																																																														if v760 {
																																																																															'b177: {
																																																																																v766 = lda_u64(v58, v759);
																																																																																v768 = lda_u32_o(add64(v766, splat64(152u64 as u64)), v759);
																																																																																v770 = ceq_r(v768, v63);
																																																																																v771 = and_r(v759, v770);
																																																																																v772 = bic_r(v759, v770);
																																																																																v773 = any(&v771);
																																																																																if v773 {
																																																																																	v780 = lda_u64(add64(a0, splat64(160u64 as u64)), v771);
																																																																																	v781 = lda_u64(v58, v771);
																																																																																	v783 = lda_u32_o(add64(v781, splat64(156u64 as u64)), v771);
																																																																																	v785 = sub64(v780, cat_w(v783, R([vdupq_n_u32(0); 2])));
																																																																																	v788 = v785;
																																																																																	break 'b177;
																																																																																} else {
																																																																																	v788 = splat64(v29 as u64);
																																																																																	break 'b177;
																																																																																}
																																																																															}
																																																																															'b180: {
																																																																																v789 = any(&v772);
																																																																																if v789 {
																																																																																	v791 = bsl_w(v772, splat64(0u64 as u64), v788);
																																																																																	v794 = v791;
																																																																																	break 'b180;
																																																																																} else {
																																																																																	v794 = v788;
																																																																																	break 'b180;
																																																																																}
																																																																															}
																																																																															v795 = bsl_w(v759, v794, splat64(0u64 as u64));
																																																																															v776 = v795;
																																																																															break 'b176;
																																																																														} else {
																																																																															v776 = splat64(0u64 as u64);
																																																																															break 'b176;
																																																																														}
																																																																													}
																																																																													v777 = bsl_w(v735, v776, v751);
																																																																													v763 = v777;
																																																																													break 'b173;
																																																																												} else {
																																																																													v763 = v751;
																																																																													break 'b173;
																																																																												}
																																																																											}
																																																																											v764 = bsl_w(v722, v763, splat64(0u64 as u64));
																																																																											v739 = v764;
																																																																											break 'b167;
																																																																										} else {
																																																																											v739 = splat64(0u64 as u64);
																																																																											break 'b167;
																																																																										}
																																																																									}
																																																																									v740 = bsl_w(v698, v739, v714);
																																																																									v726 = v740;
																																																																									break 'b164;
																																																																								} else {
																																																																									v726 = v714;
																																																																									break 'b164;
																																																																								}
																																																																							}
																																																																							v727 = bsl_w(v685, v726, splat64(0u64 as u64));
																																																																							v702 = v727;
																																																																							break 'b158;
																																																																						} else {
																																																																							v702 = splat64(0u64 as u64);
																																																																							break 'b158;
																																																																						}
																																																																					}
																																																																					v703 = bsl_w(v661, v702, v677);
																																																																					v689 = v703;
																																																																					break 'b155;
																																																																				} else {
																																																																					v689 = v677;
																																																																					break 'b155;
																																																																				}
																																																																			}
																																																																			v690 = bsl_w(v648, v689, splat64(0u64 as u64));
																																																																			v665 = v690;
																																																																			break 'b149;
																																																																		} else {
																																																																			v665 = splat64(0u64 as u64);
																																																																			break 'b149;
																																																																		}
																																																																	}
																																																																	v666 = bsl_w(v624, v665, v640);
																																																																	v652 = v666;
																																																																	break 'b146;
																																																																} else {
																																																																	v652 = v640;
																																																																	break 'b146;
																																																																}
																																																															}
																																																															v653 = bsl_w(v611, v652, splat64(0u64 as u64));
																																																															v628 = v653;
																																																															break 'b140;
																																																														} else {
																																																															v628 = splat64(0u64 as u64);
																																																															break 'b140;
																																																														}
																																																													}
																																																													v629 = bsl_w(v587, v628, v603);
																																																													v615 = v629;
																																																													break 'b137;
																																																												} else {
																																																													v615 = v603;
																																																													break 'b137;
																																																												}
																																																											}
																																																											v616 = bsl_w(v574, v615, splat64(0u64 as u64));
																																																											v591 = v616;
																																																											break 'b131;
																																																										} else {
																																																											v591 = splat64(0u64 as u64);
																																																											break 'b131;
																																																										}
																																																									}
																																																									v592 = bsl_w(v550, v591, v566);
																																																									v578 = v592;
																																																									break 'b128;
																																																								} else {
																																																									v578 = v566;
																																																									break 'b128;
																																																								}
																																																							}
																																																							v579 = bsl_w(v537, v578, splat64(0u64 as u64));
																																																							v554 = v579;
																																																							break 'b122;
																																																						} else {
																																																							v554 = splat64(0u64 as u64);
																																																							break 'b122;
																																																						}
																																																					}
																																																					v555 = bsl_w(v513, v554, v529);
																																																					v541 = v555;
																																																					break 'b119;
																																																				} else {
																																																					v541 = v529;
																																																					break 'b119;
																																																				}
																																																			}
																																																			v542 = bsl_w(v500, v541, splat64(0u64 as u64));
																																																			v517 = v542;
																																																			break 'b113;
																																																		} else {
																																																			v517 = splat64(0u64 as u64);
																																																			break 'b113;
																																																		}
																																																	}
																																																	v518 = bsl_w(v476, v517, v492);
																																																	v504 = v518;
																																																	break 'b110;
																																																} else {
																																																	v504 = v492;
																																																	break 'b110;
																																																}
																																															}
																																															v505 = bsl_w(v463, v504, splat64(0u64 as u64));
																																															v480 = v505;
																																															break 'b104;
																																														} else {
																																															v480 = splat64(0u64 as u64);
																																															break 'b104;
																																														}
																																													}
																																													v481 = bsl_w(v439, v480, v455);
																																													v467 = v481;
																																													break 'b101;
																																												} else {
																																													v467 = v455;
																																													break 'b101;
																																												}
																																											}
																																											v468 = bsl_w(v426, v467, splat64(0u64 as u64));
																																											v443 = v468;
																																											break 'b95;
																																										} else {
																																											v443 = splat64(0u64 as u64);
																																											break 'b95;
																																										}
																																									}
																																									v444 = bsl_w(v402, v443, v418);
																																									v430 = v444;
																																									break 'b92;
																																								} else {
																																									v430 = v418;
																																									break 'b92;
																																								}
																																							}
																																							v431 = bsl_w(v389, v430, splat64(0u64 as u64));
																																							v406 = v431;
																																							break 'b86;
																																						} else {
																																							v406 = splat64(0u64 as u64);
																																							break 'b86;
																																						}
																																					}
																																					v407 = bsl_w(v365, v406, v381);
																																					v393 = v407;
																																					break 'b83;
																																				} else {
																																					v393 = v381;
																																					break 'b83;
																																				}
																																			}
																																			v394 = bsl_w(v352, v393, splat64(0u64 as u64));
																																			v369 = v394;
																																			break 'b77;
																																		} else {
																																			v369 = splat64(0u64 as u64);
																																			break 'b77;
																																		}
																																	}
																																	v370 = bsl_w(v328, v369, v344);
																																	v356 = v370;
																																	break 'b74;
																																} else {
																																	v356 = v344;
																																	break 'b74;
																																}
																															}
																															v357 = bsl_w(v315, v356, splat64(0u64 as u64));
																															v332 = v357;
																															break 'b68;
																														} else {
																															v332 = splat64(0u64 as u64);
																															break 'b68;
																														}
																													}
																													v333 = bsl_w(v291, v332, v307);
																													v319 = v333;
																													break 'b65;
																												} else {
																													v319 = v307;
																													break 'b65;
																												}
																											}
																											v320 = bsl_w(v278, v319, splat64(0u64 as u64));
																											v295 = v320;
																											break 'b59;
																										} else {
																											v295 = splat64(0u64 as u64);
																											break 'b59;
																										}
																									}
																									v296 = bsl_w(v254, v295, v270);
																									v282 = v296;
																									break 'b56;
																								} else {
																									v282 = v270;
																									break 'b56;
																								}
																							}
																							v283 = bsl_w(v241, v282, splat64(0u64 as u64));
																							v258 = v283;
																							break 'b50;
																						} else {
																							v258 = splat64(0u64 as u64);
																							break 'b50;
																						}
																					}
																					v259 = bsl_w(v217, v258, v233);
																					v245 = v259;
																					break 'b47;
																				} else {
																					v245 = v233;
																					break 'b47;
																				}
																			}
																			v246 = bsl_w(v204, v245, splat64(0u64 as u64));
																			v221 = v246;
																			break 'b41;
																		} else {
																			v221 = splat64(0u64 as u64);
																			break 'b41;
																		}
																	}
																	v222 = bsl_w(v180, v221, v196);
																	v208 = v222;
																	break 'b38;
																} else {
																	v208 = v196;
																	break 'b38;
																}
															}
															v209 = bsl_w(v167, v208, splat64(0u64 as u64));
															v184 = v209;
															break 'b32;
														} else {
															v184 = splat64(0u64 as u64);
															break 'b32;
														}
													}
													v185 = bsl_w(v143, v184, v159);
													v171 = v185;
													break 'b29;
												} else {
													v171 = v159;
													break 'b29;
												}
											}
											v172 = bsl_w(v130, v171, splat64(0u64 as u64));
											v147 = v172;
											break 'b23;
										} else {
											v147 = splat64(0u64 as u64);
											break 'b23;
										}
									}
									v148 = bsl_w(v106, v147, v122);
									v134 = v148;
									break 'b20;
								} else {
									v134 = v122;
									break 'b20;
								}
							}
							v135 = bsl_w(v91, v134, splat64(0u64 as u64));
							v110 = v135;
							break 'b14;
						} else {
							v110 = splat64(0u64 as u64);
							break 'b14;
						}
					}
					v111 = bsl_w(v67, v110, v83);
					v95 = v111;
					break 'b11;
				} else {
					v95 = v83;
					break 'b11;
				}
			}
			v98 = add64(v95, cat_w((lo::<2, 4>(v57)), R([vdupq_n_u32(0); 2])));
			v72 = v98;
			break 'b5;
		} else {
			v70 = if29bf7ac1a461212(cx, fp.wrapping_add(0), v21[0], v21[1], v48, a1[0], a1[1]);
			v72 = v70;
			break 'b5;
		}
	}
	return v72;
}

/// `ic_lower_bound`, called.
pub(super) unsafe extern "C" fn iac9239cf03be6074(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v1);
			(v20, v21, v22) = (v1, splat(0u32 as u32), v14);
			'l3: loop {
				v23 = any(&v20);
				if v23 {
					v26 = clt_r(v21, v22);
					v27 = and_r(v20, v26);
					v28 = any(&v27);
					if v28 {
						v32 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v21, v22).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
						v33 = i9d95321c1ed2d317(cx, fp.wrapping_add(2048), v27[0], v27[1], a0[0], a0[1], a0[2], a0[3], v32[0], v32[1]);
						v35 = lt64s(v33, a1);
						v36 = and_r(v27, v35);
						v37 = bic_r(v27, v35);
						v39 = bsl_r(v36, add_r(v32, splat(1u32 as u32)), v21);
						v40 = bsl_r(v37, v32, v22);
						(v20, v21, v22) = (v27, v39, v40);
						continue 'l3;
					} else {
						v18 = v21;
						break 'b4;
					}
				} else {
					v18 = v21;
					break 'b4;
				}
			}
		} else {
			v16 = ic12ed0e1a015b720(cx, fp.wrapping_add(0), v1[0], v1[1], v7, a1[0], a1[1], a1[2], a1[3]);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

/// `runs_index`, called.
pub(super) unsafe extern "C" fn iac984b88b34e0e75(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: i32) {
	let k = R([k_0, k_1]);
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v104: u64;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v124: u64;
	let mut v173: u32;
	let mut v177: u64;
	let mut v179: u64;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v136: u64;
	let mut v137: i64;
	let mut v145: u64;
	let mut v147: R<2>;
	let mut v209: u32;
	let mut v292: u64;
	let mut v294: R<2>;
	let mut v161: u32;
	let mut v210: i64;
	let mut v211: u64;
	let mut v215: u8;
	let mut v217: bool;
	let mut v218: i64;
	let mut v220: u64;
	let mut v298: u64;
	let mut v299: u64;
	let mut v300: u32;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: u64;
	let mut v311: R<2>;
	let mut v228: u32;
	let mut v234: u32;
	let mut v232: u32;
	let mut v237: u32;
	let mut v240: u32;
	let mut v241: u64;
	let mut v244: u64;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v251: R<2>;
	let mut v254: u64;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v261: R<2>;
	let mut v264: u64;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v271: R<2>;
	let mut v274: u64;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v281: R<2>;
	let mut v284: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v38 = i3af415ece6fee9e6(cx, fp.wrapping_add(4608), v18[0], v18[1], a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = (((v38 as u32)) & v44);
	(v48, v49, v50, v51) = (v18, splat(v46 as u32), splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v55 = { let mut b = bits(&v48); let mut o = [0; 8]; if b != 0 { let _ix = words2(v49); let _ab: u64 = 0u64.wrapping_add((v42 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let mut b = bits(&v58); let mut o = [0; 8]; if b != 0 { let _ix = words2(v49); let _ab: u64 = 0u64.wrapping_add((v42 as u64)); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(a1.wrapping_add(1u32) as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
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
				v84 = { let c0: R<2> = sub_r(v77, splat(1u32 as u32)); id0dc15b06d58c606(cx, fp.wrapping_add(4608), v80[0], v80[1], a0, c0[0], c0[1], a1) };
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
				(((a0.wrapping_add(((v102.wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words2(v96)[last(&v18)] as u32));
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
											v136 = a0.wrapping_add(((v124 as u64)));
											v137 = i02046eb0ff24ad87(cx, fp.wrapping_add(4608), v110[0], v110[1], a0, a1, v119);
											v145 = v136.wrapping_add((((((((((((v137 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v44)) as u64)).wrapping_mul(4u64)));
											v147 = { let mut b = bits(&v110); let mut o = [0; 8]; if b != 0 { let a = [(v145 as u64); 8]; let xs = words2(splat(a1.wrapping_add(1u32) as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											(((a0.wrapping_add(((v124.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words2(v147)[last(&v110)] as u32));
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v161 = v119.wrapping_add(1u32);
									if v111 {
										if ((v161 < v114)) {
											v119 = v161;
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
						v173 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v117 {
							if ((0u32 < v173)) {
								v209 = 0u32;
								'l36: loop {
									'b44: {
										v210 = i02046eb0ff24ad87(cx, fp.wrapping_add(4608), v18[0], v18[1], a0, a1, v209);
										v211 = (v210 as u64);
										v215 = (((a0.wrapping_add(((376u32.wrapping_add(v209) as u64))) as u64)) as *const u8).read_unaligned();
										v217 = (((v215 as u32)) == 1u32);
										v218 = (v211 as i64);
										v220 = (((v218 as u64)) ^ 9223372036854775808u64);
										if v217 {
											v228 = (v220 as u32);
											v234 = v228;
											break 'b44;
										} else {
											v232 = (((((v218 as i32)) as u32)) ^ 2147483648u32);
											v234 = v232;
											break 'b44;
										}
									}
									'b47: {
										if v217 {
											v237 = (v220.wrapping_shr(32u64 as u32) as u32);
											v240 = v237;
											break 'b47;
										} else {
											v240 = 0u32;
											break 'b47;
										}
									}
									'b50: {
										v241 = a0.wrapping_add(776u64);
										v244 = v241.wrapping_add(((16u32.wrapping_mul(v209) as u64)));
										v245 = { let mut b = bits(&v18); let mut o = [0; 8]; if b != 0 { let a = [(v244 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v247 = clt_r(splat(v234 as u32), v245);
										v248 = and_r(v18, v247);
										v249 = any(&v248);
										if v249 {
											{ let b = bits(&v248); let xs = words2(splat(v234 as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.min(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v244 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v254 = v244.wrapping_add(4u64);
										v255 = { let mut b = bits(&v18); let mut o = [0; 8]; if b != 0 { let a = [(v254 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v257 = cgt_r(splat(v234 as u32), v255);
										v258 = and_r(v18, v257);
										v259 = any(&v258);
										if v259 {
											{ let b = bits(&v258); let xs = words2(splat(v234 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v254 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v264 = v244.wrapping_add(8u64);
										v265 = { let mut b = bits(&v18); let mut o = [0; 8]; if b != 0 { let a = [(v264 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v267 = clt_r(splat(v240 as u32), v265);
										v268 = and_r(v18, v267);
										v269 = any(&v268);
										if v269 {
											{ let b = bits(&v268); let xs = words2(splat(v240 as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.min(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v264 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v274 = v244.wrapping_add(12u64);
										v275 = { let mut b = bits(&v18); let mut o = [0; 8]; if b != 0 { let a = [(v274 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v277 = cgt_r(splat(v240 as u32), v275);
										v278 = and_r(v18, v277);
										v279 = any(&v278);
										if v279 {
											{ let b = bits(&v278); let xs = words2(splat(v240 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v274 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v117 {
										v284 = v209.wrapping_add(1u32);
										if v117 {
											if ((v284 < v173)) {
												v209 = v284;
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
					v177 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v179 = a0.wrapping_add(((v177 as u64)));
					v182 = add64(splat64(v179 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v184 = { let mut b = bits(&v18); let mut o = [0; 8]; if b != 0 { let _ix = words2(v96); let _ab: u64 = 0u64.wrapping_add((v179 as u64)); let xs = words2(splat(((a2 as u32)) as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v187 = v184;
					v188 = ceq_r(v187, splat((0i64 as i32) as u32));
					v191 = and_r(v188, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v192 = bic_r(v18, v191);
					v193 = bsl_r(v192, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v194 = cne_r(v187, splat((0i64 as i32) as u32));
					v198 = and_r(v194, ceq_r(add_r(v187, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v199 = bic_r(v18, v198);
					v203 = sub_r(v193, bsl_r(v199, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v205 = cne_r(v203, splat((0i64 as i32) as u32));
					v206 = and_r(v18, v205);
					v207 = any(&v206);
					if v207 {
						v292 = a0.wrapping_add(644u64);
						{ let mut b = bits(&v206); if b != 0 { let a = [(v292 as u64); 8]; let xs = words2(v203);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v298 = v38.wrapping_mul(((a2 as u64)));
				v299 = a0.wrapping_add(636u64);
				v300 = (v298 as u32);
				v301 = { let b = bits(&v18); let x = (v300 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v299 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
				v304 = clt_r(add_r(v301, splat(v300 as u32)), v301);
				v305 = bic_r(v18, v304);
				v306 = bsl_r(v305, splat(0u32 as u32), splat(1u32 as u32));
				v307 = a0.wrapping_add(640u64);
				{ let mut b = bits(&v18); if b != 0 { let a = [(v307 as u64); 8]; let xs = words2(add_r(splat(((v298.wrapping_shr(32u64 as u32) as u32)) as u32), v306));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_stats_items_n`, called.
pub(super) unsafe extern "C" fn iaca8cad3a3bf8113(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v60: u32;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u32;
	'b3: {
		v2 = k;
		v9 = (fp as u64).wrapping_add(7424);
		v10 = (fp as u64).wrapping_add(14336);
		i5aa7c7ab235f9096(cx, fp.wrapping_add(35328), v2[0], v2[1], a0, a1, a2, true);
		v12 = (fp as u64).wrapping_add(55296);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v9 as u64) as *mut u8, 216);
		v16 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = (fp as u64).wrapping_add(21248);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ifb64803d849ff25c(cx, fp.wrapping_add(35328), v2[0], v2[1], a0, v19);
		v21 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(35328), v2[0], v2[1], v20, v16);
		v23 = (fp as u64).wrapping_add(38400);
		core::ptr::copy((v23 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		v26 = (((v18 as u64)) as *const u32).read_unaligned();
		v27 = ifb64803d849ff25c(cx, fp.wrapping_add(35328), v2[0], v2[1], a0, v26);
		v28 = (fp as u64).wrapping_add(35328);
		core::ptr::copy((v17 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			v36 = (fp as u64).wrapping_add(25600);
			i8e8578bd8e086e07(cx, fp.wrapping_add(35328), v2[0], v2[1], v9, v27);
			v38 = (fp as u64).wrapping_add(60416);
			v40 = (fp as u64).wrapping_add(35328);
			core::ptr::copy((v38 as u64) as *const u8, (v40 as u64) as *mut u8, 288);
			v42 = (fp as u64).wrapping_add(35340);
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			v44 = (fp as u64).wrapping_add(35352);
			v45 = (((v44 as u64)) as *const u32).read_unaligned();
			v46 = v43.wrapping_mul(v45);
			v47 = (fp as u64).wrapping_add(35344);
			v48 = (((v47 as u64)) as *const u32).read_unaligned();
			v49 = (fp as u64).wrapping_add(35356);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v52 = v46.wrapping_add(v48.wrapping_mul(v50));
			v53 = (fp as u64).wrapping_add(35348);
			v54 = (((v53 as u64)) as *const u32).read_unaligned();
			v55 = (fp as u64).wrapping_add(35360);
			v56 = (((v55 as u64)) as *const u32).read_unaligned();
			v58 = v52.wrapping_add(v54.wrapping_mul(v56));
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `wv_end_rel`, called.
pub(super) unsafe extern "C" fn iacc08a00868f630e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v2 = k;
		v14 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v14.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((v23.wrapping_add(4u32.wrapping_mul(v21)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v32 == 0u32)) {
			v43 = 4294967295u32;
			break 'b3;
		} else {
			v36 = i5a7dd0a10ca1badc(cx, fp.wrapping_add(2048), v2[0], v2[1], a0, v21, a4);
			v40 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v41 = i493c5b8bad199850(cx, fp.wrapping_add(2048), v2[0], v2[1], a1, v40);
			v43 = v41;
			break 'b3;
		}
	}
	return v43;
}

/// `plan_lines_fold`'s chunk of every lane.
pub(super) unsafe fn iacc0b265d42ab841(cx: Cx) {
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
	ie21baf95484be0a3(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

