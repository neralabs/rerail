//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `scan_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e590179f5b1525c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u64) {
	let mut v5: R<1>;
	let mut v13: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: u32;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v220: u64;
	let mut v221: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	'b3: {
		v5 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v28 = clt_r(a4, a3);
		v29 = and_r(v5, v28);
		v30 = any(&v29);
		if v30 {
			v32 = fla((fp as u64).wrapping_add(1280), 32);
			v34 = lda_u64_o(add64(a0, splat64(24u64 as u64)), v29);
			v35 = fla((fp as u64).wrapping_add(2304), 24);
			v36 = (l64(v34)[first(&v29) & 15] as u64);
			v37 = (fp as u64).wrapping_add(2304);
			v38 = (fp as u64).wrapping_add(11264);
			ida549c85a1981484(cx, fp.wrapping_add(8704), v29, v36, a4, v37.wrapping_sub(v38));
			cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(2304), iota(0), 24), &v29, 24);
			v42 = fla((fp as u64).wrapping_add(7680), 32);
			v43 = add64(splat64(a5 as u64), v42);
			v44 = add64(v43, splat64(0u64 as u64));
			cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v29, 24);
			stj_u8(v29, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			stj_u8(v29, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			stj_u32(v29, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			v55 = v29;
			break 'b3;
		} else {
			v55 = v13;
			break 'b3;
		}
	}
	v56 = bic_r(v5, v55);
	v57 = any(&v56);
	if v57 {
		'b8: {
			v59 = sub_r(a4, a3);
			v61 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v63 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v65 = ceq_r(v59, splat(0u32 as u32));
			v66 = and_r(v56, v65);
			v67 = any(&v66);
			if v67 {
				v70 = fla((fp as u64).wrapping_add(1280), 32);
				v71 = 328u32.wrapping_add(v61);
				v72 = fla((fp as u64).wrapping_add(9472), 24);
				zrob((fp as u64).wrapping_add(9472), &v66, 24);
				stj_u64(v66, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
				v75 = fla((fp as u64).wrapping_add(9480), 24);
				stj_u32(v66, splat(328u32 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
				v77 = fla((fp as u64).wrapping_add(9484), 24);
				stj_u32(v66, splat(v71 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
				v79 = fla((fp as u64).wrapping_add(9488), 24);
				stj_u8(v66, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
				v81 = fla((fp as u64).wrapping_add(10240), 24);
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v66, 24);
				v83 = fla((fp as u64).wrapping_add(2816), 24);
				cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(9472), &v66, 24);
				cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(9472), iota(0), 24), &v66, 24);
				v86 = bsl_r(v66, splat(320u32 as u32), splat(4294967295u32 as u32));
				v87 = fla((fp as u64).wrapping_add(7680), 32);
				v88 = add64(splat64(a5 as u64), v87);
				v89 = add64(v88, splat64(0u64 as u64));
				cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v66, 24);
				stj_u8(v66, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				stj_u8(v66, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				stj_u32(v66, v86, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				v98 = orr_r(v55, v66);
				(v101, v102) = (v98, v86);
				break 'b8;
			} else {
				(v101, v102) = (v55, splat(4294967295u32 as u32));
				break 'b8;
			}
		}
		v103 = bic_r(v56, v101);
		v104 = any(&v103);
		if v104 {
			'b13: {
				v107 = ceq_r(v59, splat(1u32 as u32));
				v108 = and_r(v103, v107);
				v109 = any(&v108);
				if v109 {
					v112 = fla((fp as u64).wrapping_add(1280), 32);
					v113 = 328u32.wrapping_add(v61);
					v114 = v113.wrapping_add(v63);
					v115 = fla((fp as u64).wrapping_add(9472), 24);
					zrob((fp as u64).wrapping_add(9472), &v108, 24);
					stj_u64(v108, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
					v118 = fla((fp as u64).wrapping_add(9480), 24);
					stj_u32(v108, splat(v113 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
					v120 = fla((fp as u64).wrapping_add(9484), 24);
					stj_u32(v108, splat(v114 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
					v122 = fla((fp as u64).wrapping_add(9488), 24);
					stj_u8(v108, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
					v124 = fla((fp as u64).wrapping_add(10240), 24);
					cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v108, 24);
					v126 = fla((fp as u64).wrapping_add(2816), 24);
					cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(9472), &v108, 24);
					cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(9472), iota(0), 24), &v108, 24);
					v129 = bsl_r(v108, splat(324u32 as u32), v102);
					v130 = fla((fp as u64).wrapping_add(7680), 32);
					v131 = add64(splat64(a5 as u64), v130);
					v132 = add64(v131, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v108, 24);
					stj_u8(v108, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u8(v108, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u32(v108, v129, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					v141 = orr_r(v101, v108);
					v144 = v141;
					break 'b13;
				} else {
					v144 = v101;
					break 'b13;
				}
			}
			v145 = bic_r(v103, v144);
			v146 = any(&v145);
			if v146 {
				'b18: {
					v148 = sub_r(v59, splat(2u32 as u32));
					v149 = R([{ let r = 0usize; vshlq_u32(v148.0[r], vdupq_n_s32(-1)) }]);
					v153 = lo::<1, 2>(add64(splat64(328u64 as u64), mul64(splat64(8u64 as u64), cat_w(v149, R([vdupq_n_u32(0); 1])))));
					v154 = and_r(v148, splat(1));
					v156 = add_r(v153, mul_r(splat(4u32 as u32), v154));
					v159 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v145, v156), 1);
					v160 = ceq_r(v154, splat(1u32 as u32));
					v161 = v160;
					v162 = bic_r(v145, v161);
					v164 = add_r(v153, bsl_r(v162, splat(0u32 as u32), splat(4u32 as u32)));
					v165 = ceq_r(v159, splat(4294967295u32 as u32));
					v166 = and_r(v165, splat(1));
					v171 = cne_r(bsl_r(v162, and_r(orr_r(v165, ceq_r(v159, splat(4294967294u32 as u32))), splat(1)), v166), R([vdupq_n_u32(0); 1]));
					v173 = ceq_r(v171, R([vdupq_n_u32(0); 1]));
					v174 = and_r(v145, v173);
					v175 = any(&v174);
					if v175 {
						v178 = fla((fp as u64).wrapping_add(1280), 32);
						v179 = fla((fp as u64).wrapping_add(9472), 24);
						zrob((fp as u64).wrapping_add(9472), &v174, 24);
						stj_u64(v174, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
						v182 = fla((fp as u64).wrapping_add(9480), 24);
						stj_u32(v174, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
						v184 = fla((fp as u64).wrapping_add(9484), 24);
						stj_u32(v174, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
						v186 = fla((fp as u64).wrapping_add(9488), 24);
						stj_u8(v174, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
						v188 = fla((fp as u64).wrapping_add(10240), 24);
						cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v174, 24);
						v190 = fla((fp as u64).wrapping_add(3840), 24);
						cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(9472), &v174, 24);
						cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(9472), iota(0), 24), &v174, 24);
						v193 = fla((fp as u64).wrapping_add(7680), 32);
						v194 = add64(splat64(a5 as u64), v193);
						v195 = add64(v194, splat64(0u64 as u64));
						cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v174, 24);
						stj_u8(v174, and_r(v171, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						stj_u8(v174, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						stj_u32(v174, v164, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						v204 = orr_r(v144, v174);
						v207 = v204;
						break 'b18;
					} else {
						v207 = v144;
						break 'b18;
					}
				}
				v208 = bic_r(v145, v207);
				v209 = any(&v208);
				if v209 {
					'b23: {
						v211 = fla((fp as u64).wrapping_add(3840), 56);
						v212 = fla((fp as u64).wrapping_add(5632), 56);
						v213 = (l64(a0)[first(&v208) & 15] as u64);
						v215 = eq64(a0, splat64(v213 as u64));
						v216 = bic_r(v208, v215);
						v217 = any(&v216);
						if v217 {
							v220 = (fp as u64).wrapping_add(5632);
							v221 = (fp as u64).wrapping_add(12288);
							i1731a4f5c7d9ddbc(cx, fp.wrapping_add(8704), v208, a0, v149, v220.wrapping_sub(v221));
							break 'b23;
						} else {
							v225 = (fp as u64).wrapping_add(5632);
							v226 = (fp as u64).wrapping_add(12288);
							ic3b0e30296a792a1(cx, fp.wrapping_add(8704), v208, v213, v149, v225.wrapping_sub(v226));
							break 'b23;
						}
					}
					cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(5632), &v208, 56);
					v231 = and_r(v208, v161);
					v232 = bic_r(v208, v161);
					v233 = fla((fp as u64).wrapping_add(3890), 56);
					v234 = cne_r(ld_u8(((fp as u64).wrapping_add(3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v235 = and_r(v234, splat(1));
					v236 = fla((fp as u64).wrapping_add(3888), 56);
					v237 = cne_r(ld_u8(((fp as u64).wrapping_add(3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v240 = cne_r(bsl_r(v232, and_r(v237, splat(1)), v235), R([vdupq_n_u32(0); 1]));
					v241 = orr_r(v160, v165);
					v242 = fla((fp as u64).wrapping_add(1280), 32);
					cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), l64(bsl_w(v232, v211, add64(v211, splat64(24u64 as u64)))), &v208, 24);
					v246 = fla((fp as u64).wrapping_add(7680), 32);
					v247 = add64(splat64(a5 as u64), v246);
					v248 = add64(v247, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v208, 24);
					stj_u8(v208, and_r(v240, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u8(v208, and_r(v241, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u32(v208, v164, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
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

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e7341bf3acd1a1d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ia51ebf1e856c4e18(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i67b19fc18cce5e01(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e7b3ea3877753ee(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v7: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v55: u32;
	let mut v57: u64;
	let mut v60: u64;
	'b3: {
		v7 = k;
		v15 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v17)) {
			v21 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v21;
			break 'b3;
		} else {
			'b6: {
				v23 = i311a1dd8c86217bb(cx, fp.wrapping_add(1536), v7, a0);
				v24 = (a1 as u64);
				v25 = (v15 as u64);
				v26 = v24.wrapping_mul(v25);
				if ((v15 == 0u32)) {
					v34 = 0u64;
					break 'b6;
				} else {
					if ((v15 >= 64u32)) {
						v57 = (!0u64);
						v34 = v57;
						break 'b6;
					} else {
						v60 = 1u64.wrapping_shl(v25 as u32).wrapping_sub(1u64);
						v34 = v60;
						break 'b6;
					}
				}
			}
			v36 = (v26.wrapping_shr(6u64 as u32) as u32);
			v38 = (((v26 & 63u64)) as u32);
			v39 = 8u32.wrapping_mul(v36);
			v42 = (((v23.wrapping_add(((v39 as u64))) as u64)) as *const u64).read_unaligned();
			v46 = (((v23.wrapping_add(((v39.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
			v48 = v42.wrapping_shr(((v38 as u64)) as u32);
			v49 = v46.wrapping_shl(1u64 as u32);
			v55 = (((((v48 | v49.wrapping_shl(((63u32.wrapping_sub(v38) as u64)) as u32))) & v34)) as u32);
			v29 = v55;
			break 'b3;
		}
	}
	return v29;
}

/// `wave_retract_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e8f5218b98348cb(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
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
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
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
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 15] as u64);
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
				v61 = i87057725da760e23(cx, fp.wrapping_add(27136), v53, v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ea0669d9d57cad0(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v11: R<1>;
	let mut v54: u32;
	let mut v56: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v102: u64;
	let mut v103: u32;
	let mut v104: u64;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v124: R<1>;
	let mut v129: u32;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u64;
	let mut v187: bool;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: R<1>;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v225: u32;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v259: R<1>;
	v11 = k;
	v54 = 0u32;
	v56 = 0u64;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(44032);
	i9698089b3dd3cd53(cx, fp.wrapping_add(27136), v11, v63.wrapping_sub(v64));
	v67 = fla((fp as u64).wrapping_add(7936), 176);
	v68 = (l64(v67)[first(&v11) & 15] as u64);
	core::ptr::copy((v68 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v70 = iaa5f307f01ec3341(cx, fp.wrapping_add(27136), v11, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = id1ba8af78dbc54b1(cx, fp.wrapping_add(27136), v11, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v61) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v102 = v78.wrapping_add(24u64);
			v103 = (((v102 as u64)) as *const u32).read_unaligned();
			v104 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v11, v63, v103);
			v106 = (((v78.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v107 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v11, v63, v106);
			v109 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v110 = v81.wrapping_add(8u64);
			v111 = (((v110 as u64)) as *const u32).read_unaligned();
			v113 = (((v78.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v114 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v11, v63, v113);
			v115 = (fp as u64).wrapping_add(19712);
			v116 = (fp as u64).wrapping_add(30720);
			id0567631421cdd28(cx, fp.wrapping_add(27136), v11, v78, v104, v107, 8u32, v109, v111, v114, v115.wrapping_sub(v116));
			v119 = fla((fp as u64).wrapping_add(19712), 56);
			v120 = (l64(v119)[first(&v11) & 15] as u64);
			core::ptr::copy((v120 as u64) as *const u8, (v115 as u64) as *mut u8, 56);
			v124 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v129 = (((v88.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v131 = cge_r(v124, splat(v129 as u32));
			v132 = and_r(v11, v131);
			v133 = bic_r(v11, v132);
			v134 = any(&v133);
			if v134 {
				v137 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v138 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v133, v63, v137);
				v140 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v141 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v133, v63, v140);
				v143 = (((v141.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v147 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v143 as u32), v124), splat(3u32 as u32))));
				v150 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v133, v147), 1);
				v151 = (((v81 as u64)) as *const u32).read_unaligned();
				v154 = cne_r(R([{ let r = 0usize; vshlq_u32(v150.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(3u32 as u32));
				v155 = and_r(v133, v154);
				v156 = orr_r(v132, v155);
				v157 = bic_r(v133, v156);
				v158 = any(&v157);
				if v158 {
					v161 = v78.wrapping_add(20u64);
					v162 = (((v161 as u64)) as *const u32).read_unaligned();
					v163 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v157, v63, v162);
					v164 = (((v110 as u64)) as *const u32).read_unaligned();
					v165 = i241e3818653ecaa4(cx, fp.wrapping_add(27136), v157, v138, v163, v141, v124, v151, 3u32, v164);
					v167 = ceq_r(v165, splat(4294967295u32 as u32));
					v168 = and_r(v157, v167);
					v169 = orr_r(v156, v168);
					v170 = bic_r(v157, v169);
					v171 = any(&v170);
					if v171 {
						'b16: {
							v174 = i53547815f2e5898b(cx, fp.wrapping_add(27136), v170, v138, v141, v124, v151);
							v175 = v174;
							v176 = and_r(v170, v175);
							v177 = bic_r(v170, v175);
							v178 = any(&v176);
							if v178 {
								v182 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v183 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v176, v63, v182);
								v186 = v183;
								break 'b16;
							} else {
								v186 = v56;
								break 'b16;
							}
						}
						'b19: {
							v187 = any(&v177);
							if v187 {
								v190 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v191 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v177, v63, v190);
								v192 = bsl_w(v177, splat64(v191 as u64), splat64(v186 as u64));
								v195 = v192;
								break 'b19;
							} else {
								v195 = splat64(v186 as u64);
								break 'b19;
							}
						}
						'b22: {
							v196 = and_r(v150, splat(268435455u32 as u32));
							v197 = v78.wrapping_add(8u64);
							v198 = (((v197 as u64)) as *const u32).read_unaligned();
							v199 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v170, v63, v198);
							v200 = v78.wrapping_add(12u64);
							v201 = (((v200 as u64)) as *const u32).read_unaligned();
							v202 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v170, v63, v201);
							v203 = (((v161 as u64)) as *const u32).read_unaligned();
							v204 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v170, v63, v203);
							v205 = (((v102 as u64)) as *const u32).read_unaligned();
							v206 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v170, v63, v205);
							v207 = ia31666d63ecae656(cx, fp.wrapping_add(27136), v170, v63, v138, v199, v202, v204, v206, v115, v141, v124, v165, 3u32);
							if v178 {
								v209 = (((v197 as u64)) as *const u32).read_unaligned();
								v210 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v176, v63, v209);
								v211 = (((v200 as u64)) as *const u32).read_unaligned();
								v212 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v176, v63, v211);
								v213 = (((v161 as u64)) as *const u32).read_unaligned();
								v214 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v176, v63, v213);
								v215 = (((v102 as u64)) as *const u32).read_unaligned();
								v216 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v176, v63, v215);
								v218 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v219 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v176, v63, v218);
								v220 = i175e964662dca20d(cx, fp.wrapping_add(27136), v176, v63, v138, v210, v212, v214, v216, v115, v141, v124, v165, 3u32, v219, v196);
								v223 = v220;
								break 'b22;
							} else {
								v223 = splat(v54 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v187 {
								v225 = (((v197 as u64)) as *const u32).read_unaligned();
								v226 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v177, v63, v225);
								v227 = (((v200 as u64)) as *const u32).read_unaligned();
								v228 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v177, v63, v227);
								v229 = (((v161 as u64)) as *const u32).read_unaligned();
								v230 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v177, v63, v229);
								v231 = (((v102 as u64)) as *const u32).read_unaligned();
								v232 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v177, v63, v231);
								v234 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v235 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v177, v63, v234);
								v236 = i175e964662dca20d(cx, fp.wrapping_add(27136), v177, v63, v138, v226, v228, v230, v232, v115, v141, v124, v165, 3u32, v235, v196);
								v237 = bsl_r(v177, v236, v223);
								v240 = v237;
								break 'b25;
							} else {
								v240 = v223;
								break 'b25;
							}
						}
						v241 = add_r(v196, v240);
						(v243, v244) = (v170, v241);
						'l26: loop {
							v245 = any(&v243);
							if v245 {
								v249 = clt_r(v244, add_r(v196, v207));
								v250 = and_r(v243, v249);
								v251 = any(&v250);
								if v251 {
									i8a36ace90b55a563(cx, fp.wrapping_add(27136), v250, v195, v244);
									v255 = bic_r(v250, v169);
									v256 = any(&v255);
									if v256 {
										v259 = add_r(v244, splat(1u32 as u32));
										(v243, v244) = (v255, v259);
										continue 'l26;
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
}

/// `wv_wsettle`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2eadd0b368e15a42(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<1>, a10: R<1>, a11: R<1>, a12: R<2>, a13: u32, a14: u32, a15: u32) -> R<1> {
	let mut v9: R<1>;
	let mut v28: R<1>;
	let mut v37: bool;
	let mut v41: i64;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: u64;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: u64;
	let mut v87: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v115: R<2>;
	let mut v119: R<1>;
	let mut v127: R<1>;
	let mut v132: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v196: bool;
	let mut v199: R<1>;
	let mut v204: bool;
	let mut v202: bool;
	let mut v209: bool;
	let mut v207: bool;
	let mut v213: bool;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v257: R<2>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v274: R<2>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v293: R<2>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v307: R<2>;
	let mut v310: R<1>;
	let mut v312: R<2>;
	let mut v317: R<1>;
	let mut v320: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v329: R<1>;
	'b3: {
		v9 = k;
		v28 = R([vdupq_n_u32(0); 1]);
		v37 = false;
		v41 = 0i64;
		v42 = i63752553e78d4b44(cx, fp.wrapping_add(14848), v9, a0, a1, a2, a3, a4, a5, a6, a7, a9, a10, a11, a14, a15);
		v43 = add64(a12, splat64(4u64 as u64));
		v44 = lda_u32(v43, v9);
		v46 = lda_u32(add64(a12, splat64(16u64 as u64)), v9);
		v47 = ic2aca00d159132ea(cx, fp.wrapping_add(14848), v9, a0, a1, a2, a3, a4, a5, a6, a7, a9, a10, v44, v46, a14, a15);
		v48 = lda_u32(v43, v9);
		v49 = fla((fp as u64).wrapping_add(24320), 296);
		v50 = (l64(a0)[first(&v9) & 15] as u64);
		v52 = eq64(a0, splat64(v50 as u64));
		v53 = bic_r(v9, v52);
		v54 = (l64(a1)[first(&v9) & 15] as u64);
		v56 = eq64(a1, splat64(v54 as u64));
		v57 = bic_r(v9, v56);
		v58 = orr_r(v53, v57);
		v59 = (l64(a2)[first(&v9) & 15] as u64);
		v61 = eq64(a2, splat64(v59 as u64));
		v62 = bic_r(v9, v61);
		v63 = orr_r(v58, v62);
		v64 = (l64(a3)[first(&v9) & 15] as u64);
		v66 = eq64(a3, splat64(v64 as u64));
		v67 = bic_r(v9, v66);
		v68 = orr_r(v63, v67);
		v69 = (l64(a4)[first(&v9) & 15] as u64);
		v71 = eq64(a4, splat64(v69 as u64));
		v72 = bic_r(v9, v71);
		v73 = orr_r(v68, v72);
		v74 = (l64(a5)[first(&v9) & 15] as u64);
		v76 = eq64(a5, splat64(v74 as u64));
		v77 = bic_r(v9, v76);
		v78 = orr_r(v73, v77);
		v79 = (l64(a6)[first(&v9) & 15] as u64);
		v81 = eq64(a6, splat64(v79 as u64));
		v82 = bic_r(v9, v81);
		v83 = orr_r(v78, v82);
		v84 = any(&v83);
		if v84 {
			v86 = (fp as u64).wrapping_add(24320);
			v87 = (fp as u64).wrapping_add(61952);
			i5f167de1a071cac1(cx, fp.wrapping_add(34304), v9, a0, a1, a2, a3, a4, a5, a6, v86.wrapping_sub(v87));
			break 'b3;
		} else {
			v91 = (fp as u64).wrapping_add(24320);
			v92 = (fp as u64).wrapping_add(61952);
			ie01c505effd3bd5d(cx, fp.wrapping_add(34304), v9, v50, v54, v59, v64, v69, v74, v79, v91.wrapping_sub(v92));
			break 'b3;
		}
	}
	'b6: {
		v100 = i58319dbf3d08b281(cx, fp.wrapping_add(34304), v9, v49, a9, add_r(a10, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v48)))));
		v101 = add64(a7, splat64(320u64 as u64));
		v102 = lda_u32(v101, v9);
		v104 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v102));
		v105 = add64(a7, splat64(324u64 as u64));
		v106 = lda_u32(v105, v9);
		v109 = add_r(v104, mul_r(mul_r(splat(8u32 as u32), v106), v42));
		v110 = add_r(v48, splat(1u32 as u32));
		v115 = add64(a7, cat_w(add_r(v109, mul_r(splat(8u32 as u32), add_r(v110, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
		sta_u64_o(v115, v9, cat_w(v47, R([vdupq_n_u32(0); 1])));
		v119 = lda_u32_o(add64(a6, splat64(324u64 as u64)), v9);
		sta_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v119, a9), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v9, splat(1879048190u32 as u32));
		v127 = ibd0ec1d426aaae9f(cx, fp.wrapping_add(14848), v9, a7, v47);
		v132 = lda_u64_o(add64(a7, cat_w(add_r(v127, mul_r(splat(8u32 as u32), v110)), R([vdupq_n_u32(0); 1]))), v9);
		v135 = lo::<1, 2>(shr64(v132, (32u64 as u32) % 64));
		v136 = mul_r(splat(4u32 as u32), v42);
		v141 = add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v136, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
		v142 = lda_u32(v141, v9);
		v143 = (a13 != 5u32);
		if v143 {
			v145 = cgt_r(v135, splat(0u32 as u32));
			v148 = v145;
			break 'b6;
		} else {
			v148 = splat(if v143 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b9: {
		v149 = v148;
		v150 = and_r(v9, v149);
		v151 = any(&v150);
		if v151 {
			v153 = lda_u32(a12, v150);
			v154 = ibd0ec1d426aaae9f(cx, fp.wrapping_add(14848), v150, a7, v47);
			v160 = lda_u64_o(add64(a7, cat_w(add_r(v154, mul_r(splat(8u32 as u32), add_r(v48, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v150);
			v162 = ceq_r(v153, splat(3u32 as u32));
			v163 = bic_r(v150, v162);
			v165 = and_r(lt64s(v160, v100), splat(1));
			v170 = bsl_r(v150, cne_r(bsl_r(v163, and_r(lt64s(v100, v160), splat(1)), v165), R([vdupq_n_u32(0); 1])), v148);
			v173 = v170;
			break 'b9;
		} else {
			v173 = v148;
			break 'b9;
		}
	}
	'b12: {
		v174 = v173;
		v175 = and_r(v9, v174);
		v176 = any(&v175);
		if v176 {
			v178 = i4ad01414412c8d18(cx, fp.wrapping_add(14848), v175, a7, v47, 2u32);
			{ let mut b = bits(&v175); if b != 0 { let a = l64(add64(a7, cat_w(v178, R([vdupq_n_u32(0); 1])))); let xs = words1(v142);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
			sta_u32_o(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v136, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v175, splat(0u32 as u32));
			sta_u32(v141, v175, splat(0u32 as u32));
			(v191, v192) = (v175, true);
			break 'b12;
		} else {
			(v191, v192) = (v28, v37);
			break 'b12;
		}
	}
	'b17: {
		v193 = bic_r(v9, v191);
		v194 = any(&v193);
		if v194 {
			'b18: {
				v196 = (a13 == 2u32);
				if v196 {
					v204 = v196;
					break 'b18;
				} else {
					v202 = (a13 == 5u32);
					v204 = v202;
					break 'b18;
				}
			}
			'b21: {
				if v204 {
					v209 = v204;
					break 'b21;
				} else {
					v207 = (a13 == 6u32);
					v209 = v207;
					break 'b21;
				}
			}
			'b24: {
				if v209 {
					v213 = v143;
					break 'b24;
				} else {
					v213 = v209;
					break 'b24;
				}
			}
			'b27: {
				if v213 {
					v215 = ibd0ec1d426aaae9f(cx, fp.wrapping_add(14848), v193, a7, v47);
					v217 = lda_u32(add64(a12, splat64(8u64 as u64)), v193);
					v218 = id46d1164e12006c2(cx, fp.wrapping_add(14848), v193, a8, a7, v215, v217, v48, v100);
					v221 = v218;
					break 'b27;
				} else {
					v221 = splat(4294967295u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				v222 = cne_r(v221, splat(4294967295u32 as u32));
				v223 = v222;
				v224 = and_r(v193, v223);
				v225 = bic_r(v193, v223);
				v226 = any(&v224);
				if v226 {
					v228 = add_r(v221, splat(8u32 as u32));
					v230 = lda_u32(add64(a8, splat64(384u64 as u64)), v224);
					v236 = lda_u32_o(add64(a8, cat_w(add_r(v228, mul_r(splat(8u32 as u32), add_r(v230, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v224);
					v237 = cat_w(v236, R([vdupq_n_u32(0); 1]));
					v240 = v237;
					break 'b30;
				} else {
					v240 = splat64(v41 as u64);
					break 'b30;
				}
			}
			v241 = bsl_w(v225, splat64((0i64 as i64) as u64), v240);
			v244 = add64(v241, sx64(v142));
			v246 = lt64s(v244, splat64((0i64 as i64) as u64));
			v247 = and_r(v193, v246);
			v248 = bsl_r(v247, splat(if false { u32::MAX } else { 0 }), splat(if v192 { u32::MAX } else { 0 }));
			v249 = orr_r(v191, v247);
			v250 = bic_r(v193, v249);
			v251 = any(&v250);
			if v251 {
				'b35: {
					v257 = add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v136, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
					sta_u32_o(v257, v250, (lo::<1, 2>(v241)));
					v260 = lt64s(splat64((0i64 as i64) as u64), v241);
					v262 = and_r(v222, v260);
					v263 = and_r(v250, v262);
					v264 = any(&v263);
					if v264 {
						v267 = add_r(v221, splat(8u32 as u32));
						v269 = lda_u32(add64(a8, splat64(384u64 as u64)), v263);
						v274 = add64(a8, cat_w(add_r(v267, mul_r(splat(8u32 as u32), add_r(v269, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
						sta_u32_o(v274, v263, (lo::<1, 2>(v244)));
						break 'b35;
					} else {
						break 'b35;
					}
				}
				'b38: {
					v279 = eq64(v241, splat64((0i64 as i64) as u64));
					v282 = and_r(v279, lt64s(splat64((0i64 as i64) as u64), v244));
					v283 = and_r(v250, v282);
					v284 = bic_r(v250, v282);
					v285 = any(&v283);
					if v285 {
						v287 = i4ad01414412c8d18(cx, fp.wrapping_add(14848), v283, a7, v47, 1u32);
						{ let mut b = bits(&v283); if b != 0 { let a = l64(add64(a7, cat_w(v287, R([vdupq_n_u32(0); 1])))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
						v291 = i4ad01414412c8d18(cx, fp.wrapping_add(14848), v283, a7, v47, 3u32);
						v293 = add64(a7, cat_w(v291, R([vdupq_n_u32(0); 1])));
						v295 = { let mut b = bits(&v283); let mut o = [0; 16]; if b != 0 { let a = l64(v293); let xs = words1(add_r(v42, splat(1u32 as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						v296 = lda_u32(v101, v283);
						v298 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v296));
						v299 = lda_u32(v105, v283);
						v302 = add_r(v298, mul_r(mul_r(splat(8u32 as u32), v299), v42));
						v307 = add64(a7, cat_w(add_r(v302, mul_r(splat(8u32 as u32), add_r(v110, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1])));
						sta_u64_o(v307, v283, cat_w(v295, R([vdupq_n_u32(0); 1])));
						v310 = ibd0ec1d426aaae9f(cx, fp.wrapping_add(14848), v283, a7, v47);
						v312 = add64(a7, cat_w(v310, R([vdupq_n_u32(0); 1])));
						{ let mut b = bits(&v283); if b != 0 { let a = l64(add64(v312, cat_w(mul_r(splat(8u32 as u32), add_r(v48, splat(5u32 as u32))), R([vdupq_n_u32(0); 1])))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
						break 'b38;
					} else {
						break 'b38;
					}
				}
				'b43: {
					v320 = any(&v284);
					if v320 {
						v324 = and_r(v260, eq64(v244, splat64((0i64 as i64) as u64)));
						v325 = and_r(v284, v324);
						v326 = any(&v325);
						if v326 {
							v331 = i4ad01414412c8d18(cx, fp.wrapping_add(14848), v325, a7, v47, 1u32);
							{ let mut b = bits(&v325); if b != 0 { let a = l64(add64(a7, cat_w(v331, R([vdupq_n_u32(0); 1])))); let xs = words1(splat(4294967295u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
							break 'b43;
						} else {
							break 'b43;
						}
					} else {
						break 'b43;
					}
				}
				v329 = bsl_r(v250, splat(if true { u32::MAX } else { 0 }), v248);
				v199 = v329;
				break 'b17;
			} else {
				v199 = v248;
				break 'b17;
			}
		} else {
			v199 = splat(if v192 { u32::MAX } else { 0 });
			break 'b17;
		}
	}
	return v199;
}

/// `rows_init`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ecfe53d28f82c5c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: u32, a5: u32) {
	let mut v0: R<1>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v28: u64;
	let mut v71: u64;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		v66 = fla((fp as u64).wrapping_add(0), 4);
		v67 = (fp as u64).wrapping_add(0);
		v68 = a3.wrapping_sub(v67);
		v69 = add64(v66, splat64(v68 as u64));
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				v22 = v21.wrapping_mul(776u32);
				v23 = add_r(a2, splat(v22 as u32));
				v24 = add_r(v23, splat(0u32 as u32));
				v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 1])));
				v28 = ((v21 as u64)).wrapping_mul(4u64);
				v71 = v28.wrapping_shl(5u64 as u32);
				v29 = add64(v69, splat64(v71 as u64));
				v30 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v68 as u64)).wrapping_add((v71 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
				{ let i = words1(v24); stj_u32(v0, and_r(v30, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v33 = add_r(v23, splat(4u32 as u32));
				v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 1])));
				v36 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v68 as u64)).wrapping_add((v71 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v38 = ceq_r(v36, splat(65540u32 as u32));
				v39 = bic_r(v0, v38);
				{ let i = words1(v33); stj_u32(v0, bsl_r(v39, splat((0i64 as i32) as u32), splat(((2147483648u32 as i32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v43 = any(&v0);
				if v43 {
					v58 = v21.wrapping_add(1u32);
					if v43 {
						if ((v58 < a4)) {
							v21 = v58;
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
		} else {
			break 'b4;
		}
	}
	v45 = add_r(a1, splat(8u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v45, 1, v0, splat(a5 as u32));
	v49 = add_r(a1, splat(20u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v49, 1, v0, splat(a4 as u32));
	i3443460591542a2b(cx, fp.wrapping_add(2560), v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `wave_semi_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f0f15fa8d13abcc(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i87057725da760e23(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = i69bb0c54529c180e(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_rowsout`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f2adfb6dbc3f26b(cx: Cx) {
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
	iead9253ad4d2340e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_enckeys_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f65b78db4e84903(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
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
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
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
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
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
				v69 = i87057725da760e23(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i9f1f936318248d84(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `ch_is_agg`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fe69ab01c73e556(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v9: R<2>;
	let mut v11: u32;
	v1 = k;
	v8 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v9 = ib1c45eee33ebe147(cx, fp.wrapping_add(8192), v1, a0, v8, a2, 4u32);
	v11 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
	return eq64(v9, splat64(((v11 as i64)) as u64));
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i301f13b037baefd6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v60: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v61: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: R<1>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(184u64 as u64));
			v19 = lda_u32(v18, v0);
			v21 = ceq_r(v19, splat(4294967295u32 as u32));
			v22 = and_r(v0, v21);
			v23 = bic_r(v0, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v30 = fla((fp as u64).wrapping_add(8192), 384);
					v31 = lda_u32(v18, v23);
					v32 = fla((fp as u64).wrapping_add(20480), 384);
					v33 = (l64(a0)[first(&v23) & 15] as u64);
					v35 = eq64(a0, splat64(v33 as u64));
					v36 = bic_r(v23, v35);
					v37 = any(&v36);
					if v37 {
						v40 = (words1(v31)[first(&v23) & 15] as u32);
						v41 = (fp as u64).wrapping_add(20480);
						v42 = (fp as u64).wrapping_add(65536);
						id0bea5b7837aa711(cx, fp.wrapping_add(33792), v23, a0, v40, 0u32, a1, 1u32, a2, v41.wrapping_sub(v42));
						break 'b8;
					} else {
						v46 = (words1(v31)[first(&v23) & 15] as u32);
						v47 = (fp as u64).wrapping_add(20480);
						v48 = (fp as u64).wrapping_add(65536);
						i494d6f761e93c99b(cx, fp.wrapping_add(33792), v23, v33, v46, 0u32, a1, 1u32, a2, v47.wrapping_sub(v48));
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v23, 384);
				v53 = id8de6f534f9a2dfd(cx, fp.wrapping_add(33792), v23, v30);
				(v55, v56, v57) = (v23, v53, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v58 = any(&v55);
						if v58 {
							v64 = cne_r(v56, splat(4294967295u32 as u32));
							v65 = and_r(v55, v64);
							v66 = any(&v65);
							if v66 {
								'b17: {
									v69 = lda_u32(v18, v65);
									v70 = i5ecb93a46c5c2c04(cx, fp.wrapping_add(33792), v65, a0, v69, v56, splat(2u32 as u32));
									v71 = eq64(v70, a3);
									v72 = v71;
									v73 = and_r(v65, v72);
									v74 = any(&v73);
									if v74 {
										v77 = lda_u32(v18, v73);
										v78 = i5ecb93a46c5c2c04(cx, fp.wrapping_add(33792), v73, a0, v77, v56, splat(3u32 as u32));
										v80 = bsl_r(v73, eq64(v78, a4), v71);
										v83 = v80;
										break 'b17;
									} else {
										v83 = v71;
										break 'b17;
									}
								}
								v84 = v83;
								v85 = and_r(v65, v84);
								v87 = bsl_r(v85, add_r(v57, splat(1u32 as u32)), v57);
								v88 = bic_r(v65, v22);
								v89 = any(&v88);
								if v89 {
									v91 = id8de6f534f9a2dfd(cx, fp.wrapping_add(33792), v88, v30);
									(v55, v56, v57) = (v88, v91, v87);
									continue 'l9;
								} else {
									v60 = v87;
									break 'b14;
								}
							} else {
								v60 = v57;
								break 'b14;
							}
						} else {
							v60 = v57;
							break 'b14;
						}
					}
					v61 = bsl_r(v23, v60, splat(0u32 as u32));
					v28 = v61;
					break 'b5;
				}
			} else {
				v28 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v26 = ibf29c35abedc7812(cx, fp.wrapping_add(0), v0, v12, a1, a2, a3, a4);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `merge_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i301f56e31503fb9f(cx: Cx) {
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
	i44e46f7e16c34917(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `po_added`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i302c5cf9b6216c66(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	'b3: {
		v2 = k;
		v10 = (((a0 as u64)) as *const u64).read_unaligned();
		v12 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v15 = iccbe3804073300ad(cx, fp.wrapping_add(2560), v2, v10, 65536u64);
		v16 = v15.wrapping_add(v12);
		if ((v16 < v15)) {
			v21 = 18446744073709551615u64;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	'b6: {
		v22 = ge64(splat64(4294967295u64 as u64), a2);
		v25 = and_r(v22, splat(if ((v21 <= 4294967295u64)) { u32::MAX } else { 0 }));
		v26 = and_r(v2, v25);
		v28 = shr64(mul64(a2, splat64(v21 as u64)), (16u64 as u32) % 64);
		v29 = bic_r(v2, v26);
		v30 = any(&v29);
		if v30 {
			v33 = ge64(a2, splat64(v21 as u64));
			v34 = bic_r(v29, v33);
			v35 = bsl_w(v34, splat64(v21 as u64), a2);
			v36 = bsl_w(v34, a2, splat64(v21 as u64));
			v38 = ibf4c80cc9448a805(cx, fp.wrapping_add(4096), v29, shr64(v35, (16u64 as u32) % 64), v36);
			v39 = bsl_w(v29, v38, v28);
			v42 = v39;
			break 'b6;
		} else {
			v42 = v28;
			break 'b6;
		}
	}
	v43 = add64(a1, v42);
	v45 = lt64(v43, a1);
	v46 = bic_r(v2, v45);
	v47 = bsl_w(v46, v43, splat64(18446744073709551615u64 as u64));
	v48 = iccbe3804073300ad(cx, fp.wrapping_add(2560), v2, v14, 65536u64);
	v49 = add64(v47, splat64(v48 as u64));
	v51 = lt64(v49, v47);
	v52 = bic_r(v2, v51);
	return bsl_w(v52, v49, splat64(18446744073709551615u64 as u64));
}

/// `po_joins`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i307b0c08e413fa4f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v7: u64;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v3 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = i9a77d9851a60d493(cx, fp.wrapping_add(12288), v3, a0, a1, a2);
		v10 = (((v7.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v12 = ne64(v8, splat64(((v10 as i64)) as u64));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = (((v7.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v21 = bsl_r(v14, ne64(v8, splat64(((v18 as i64)) as u64)), v12);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		v25 = v24;
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v7.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v33 = bsl_r(v26, ne64(v8, splat64(((v30 as i64)) as u64)), v24);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v24;
			break 'b6;
		}
	}
	return v36;
}

/// `sk_rank_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i308fbb408933634d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v32: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: u32;
	let mut v47: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u32;
	'b4: {
		v6 = k;
		v17 = ia52996a63c6bf5dc(cx, fp.wrapping_add(2560), v6, 0u64, 0u32, ((a1 as u64)));
		v18 = a0.wrapping_add(51536u64);
		v20 = (v17.wrapping_shr(56u64 as u32) as u32);
		v22 = (v17.wrapping_shl(8u64 as u32) | 128u64);
		if ((((v22 & 9223372036854775808u64)) == 0u64)) {
			(v26, v27) = (v22, 0u32);
			'l3: loop {
				v28 = v26.wrapping_shl(1u64 as u32);
				v29 = v27.wrapping_add(1u32);
				v30 = any(&v6);
				if v30 {
					if ((((v28 & 9223372036854775808u64)) == 0u64)) {
						(v26, v27) = (v28, v29);
						continue 'l3;
					} else {
						v32 = v29;
						break 'b4;
					}
				} else {
					v32 = v29;
					break 'b4;
				}
			}
		} else {
			v32 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		v33 = v32.wrapping_add(1u32);
		v34 = v20.wrapping_mul(32u32);
		if ((v33 < 32u32)) {
			v47 = v33;
			break 'b11;
		} else {
			v47 = 32u32;
			break 'b11;
		}
	}
	v52 = v18.wrapping_add((((v34.wrapping_add(v47).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
	v53 = (a2 as u32);
	v54 = (((v52 as u64)) as *const u32).read_unaligned();
	(((v52 as u64)) as *mut u32).write_unaligned(v54.wrapping_add(v53));
	return ;
}

/// `sk_page_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30e147bda19cd169(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v3: R<1>;
	let mut v15: u64;
	let mut v16: i64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: i64;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: u64;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: u64;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: u64;
	let mut v80: u64;
	'b3: {
		v3 = k;
		v15 = a0.wrapping_add(24u64);
		v16 = (((v15 as u64)) as *const i64).read_unaligned();
		v18 = lt64s(a1, splat64(v16 as u64));
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v23 = a1;
			v24 = (((v15 as u64)) as *const i64).read_unaligned();
			v26 = sub64(v23, splat64(((v24 as u64)) as u64));
			v28 = lt64(v26, splat64(4096u64 as u64));
			v29 = bic_r(v20, v28);
			v32 = bsl_r(v20, bsl_r(v29, splat(4294967295u32 as u32), (lo::<1, 2>(v26))), splat(4294967295u32 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	v37 = ceq_r(v35, splat(4294967295u32 as u32));
	v38 = and_r(v3, v37);
	v39 = bic_r(v3, v38);
	v40 = any(&v39);
	if v40 {
		v42 = a0.wrapping_add(2384u64);
		v45 = add64(splat64(v42 as u64), mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v46 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v42 as u64))) as *const u32, v35.0[r], v39.0[r]) }]);
		v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
		v49 = lt64(splat64(a2 as u64), v47);
		v50 = bic_r(v39, v49);
		v51 = bsl_w(v50, v47, splat64(a2 as u64));
		v53 = eq64(v51, splat64(0u64 as u64));
		v54 = and_r(v39, v53);
		v55 = orr_r(v38, v54);
		v56 = bic_r(v39, v55);
		v57 = any(&v56);
		if v57 {
			v60 = a0.wrapping_add(40u64);
			v62 = mul64(mul64(splat64(2u64 as u64), v47), v51);
			v64 = sub64(v62, mul64(v51, v51));
			v65 = (((v60 as u64)) as *const u64).read_unaligned();
			(((v60 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v65 as u64), v64))[last(&v56)] as u64));
			v68 = lo::<1, 2>(v51);
			v69 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v42 as u64))) as *const u32, v35.0[r], v56.0[r]) }]);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (sub_r(v69, v68), v35, v56); for r in 0..1 { scatter_u32((0u64.wrapping_add((v42 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v72 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v42 as u64))) as *const u32, v35.0[r], v56.0[r]) }]);
			v74 = ceq_r(v72, splat(0u32 as u32));
			v75 = and_r(v56, v74);
			v76 = any(&v75);
			if v76 {
				v79 = a0.wrapping_add(32u64);
				v80 = (((v79 as u64)) as *const u64).read_unaligned();
				(((v79 as u64)) as *mut u64).write_unaligned(v80.wrapping_sub(1u64));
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
}

/// `plan_order_patterns_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i310d96ac88112be9(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v18: R<1>;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	let mut v143: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: R<1>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v134: u32;
	let mut v187: R<1>;
	let mut v168: u32;
	let mut v176: R<1>;
	let mut v177: u32;
	let mut v178: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v184: u32;
	let mut v229: u32;
	let mut v231: u32;
	let mut v232: u32;
	let mut v234: u32;
	let mut v236: u32;
	let mut v196: R<1>;
	let mut v201: bool;
	let mut v263: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v204: u32;
	let mut v209: u32;
	let mut v213: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v239: R<1>;
	let mut v240: u32;
	let mut v241: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v220: u32;
	let mut v242: u32;
	let mut v248: u32;
	let mut v254: u32;
	let mut v260: u32;
	let mut v278: u32;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v285: bool;
	let mut v407: u32;
	let mut v289: R<1>;
	let mut v290: u32;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v298: bool;
	let mut v294: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v311: u32;
	let mut v314: u32;
	let mut v399: R<1>;
	let mut v404: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v327: u32;
	let mut v328: u32;
	let mut v330: u32;
	let mut v390: u32;
	let mut v333: R<1>;
	let mut v334: u32;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v348: u64;
	let mut v353: R<2>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<2>;
	let mut v372: u64;
	let mut v377: R<2>;
	let mut v379: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v384: u64;
	let mut v385: u32;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v363: u32;
	v18 = k;
	v64 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(44032);
	i9698089b3dd3cd53(cx, fp.wrapping_add(27136), v18, v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(7936), 176);
	v71 = (l64(v70)[first(&v18) & 15] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = iaa5f307f01ec3341(cx, fp.wrapping_add(27136), v18, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = id1ba8af78dbc54b1(cx, fp.wrapping_add(27136), v18, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v87 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(16u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v18, v111);
			v113 = bic_r(v18, v112);
			v114 = any(&v113);
			if v114 {
				'b14: {
					v117 = (((v81.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v118 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v113, v66, v117);
					v120 = (((v81.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v121 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v113, v66, v120);
					v123 = (((v81.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v124 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v113, v66, v123);
					ica503bb057aa1130(cx, fp.wrapping_add(27136), v113, v118, v121);
					v127 = (((v118.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
					v129 = (((v118.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
					if v114 {
						if ((0u32 < v129)) {
							v132 = 0u32;
							'l15: loop {
								v134 = v127.wrapping_add(8u32.wrapping_mul(v132));
								(((v118.wrapping_add(((v134 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								(((v118.wrapping_add(((v134.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v114 {
									v168 = v132.wrapping_add(1u32);
									if v114 {
										if ((v168 < v129)) {
											v132 = v168;
											continue 'l15;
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
				}
				'b22: {
					v143 = (fp as u64).wrapping_add(21248);
					(((v143 as u64)) as *mut u64).write_unaligned(v118);
					v145 = (fp as u64).wrapping_add(21256);
					(((v145 as u64)) as *mut u32).write_unaligned(0u32);
					v147 = (fp as u64).wrapping_add(21260);
					(((v147 as u64)) as *mut u32).write_unaligned(0u32);
					v149 = (fp as u64).wrapping_add(21264);
					(((v149 as u64)) as *mut u32).write_unaligned(0u32);
					v151 = (fp as u64).wrapping_add(21268);
					(((v151 as u64)) as *mut u32).write_unaligned(0u32);
					v153 = v118.wrapping_add(508u64);
					v155 = (((v118.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
					v156 = i285db04d97d1a7b4(cx, fp.wrapping_add(27136), v113, v118, v155, false, v143);
					(((v153 as u64)) as *mut u32).write_unaligned((words1(v156)[last(&v113)] as u32));
					v158 = v118.wrapping_add(528u64);
					v159 = (((v158 as u64)) as *const u32).read_unaligned();
					v160 = v118.wrapping_add(484u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					if v114 {
						if ((0u32 < v161)) {
							(v176, v177, v178) = (v113, 0u32, splat(v159 as u32));
							'l25: loop {
								'b34: {
									v184 = (((base_on(&v176, (v121.wrapping_add(((336u32.wrapping_add(4488u32.wrapping_mul(v177)).wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v184 == 0u32)) {
										v196 = v178;
										break 'b34;
									} else {
										v201 = any(&v176);
										if v201 {
											v204 = (((v118.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
											v209 = (((v118.wrapping_add(((v204.wrapping_add(4u32.wrapping_mul(v177)) as u64))) as u64)) as *const u32).read_unaligned();
											v213 = (((v118.wrapping_add(((v209.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
											v215 = cgt_r(splat(v213 as u32), v178);
											v216 = and_r(v176, v215);
											v217 = bsl_r(v216, splat(v213 as u32), v178);
											v196 = v217;
											break 'b34;
										} else {
											v196 = v178;
											break 'b34;
										}
									}
								}
								v197 = bic_r(v176, v112);
								v198 = any(&v197);
								if v198 {
									v220 = v177.wrapping_add(1u32);
									if v198 {
										if ((v220 < v161)) {
											(v176, v177, v178) = (v197, v220, v196);
											continue 'l25;
										} else {
											v187 = v196;
											break 'b22;
										}
									} else {
										v187 = v196;
										break 'b22;
									}
								} else {
									v187 = v196;
									break 'b22;
								}
							}
						} else {
							v187 = splat(v159 as u32);
							break 'b22;
						}
					} else {
						v187 = splat(v159 as u32);
						break 'b22;
					}
				}
				v188 = bic_r(v113, v112);
				v189 = any(&v188);
				if v189 {
					'b39: {
						(((v158 as u64)) as *mut u32).write_unaligned((words1(v187)[last(&v188)] as u32));
						v229 = (((v160 as u64)) as *const u32).read_unaligned();
						v231 = 336u32.wrapping_add(4488u32.wrapping_mul(v229));
						v232 = (((v160 as u64)) as *const u32).read_unaligned();
						v234 = v231.wrapping_add(4u32.wrapping_mul(v232));
						v236 = (((v124.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						if v189 {
							if ((0u32 < v236)) {
								(v239, v240, v241) = (v188, 0u32, splat(0u32 as u32));
								'l42: loop {
									'b51: {
										v242 = 8u32.wrapping_mul(v240);
										v248 = (((base_on(&v239, (v124.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v254 = (((base_on(&v239, (v124.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(3u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v260 = (((base_on(&v239, (v124.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(2u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v254 != 4294967295u32)) {
											v278 = v254;
											break 'b51;
										} else {
											v278 = v260;
											break 'b51;
										}
									}
									'b54: {
										if ((v248 == 0u32)) {
											v272 = v241;
											break 'b54;
										} else {
											if ((v278 == 4294967295u32)) {
												v272 = v241;
												break 'b54;
											} else {
												v285 = any(&v239);
												if v285 {
													(v289, v290, v291) = (v239, 0u32, splat(if false { u32::MAX } else { 0 }));
													'l63: loop {
														'b70: {
															v292 = any(&v289);
															if v292 {
																'b71: {
																	v298 = (v290 < v129);
																	if v298 {
																		v302 = bsl_r(v289, ceq_r(v291, R([vdupq_n_u32(0); 1])), splat(if v298 { u32::MAX } else { 0 }));
																		v305 = v302;
																		break 'b71;
																	} else {
																		v305 = splat(if v298 { u32::MAX } else { 0 });
																		break 'b71;
																	}
																}
																v306 = v305;
																v307 = and_r(v289, v306);
																v308 = any(&v307);
																if v308 {
																	'b80: {
																		v311 = v127.wrapping_add(8u32.wrapping_mul(v290));
																		v314 = (((v118.wrapping_add(((v311 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v314 != v248)) {
																			v320 = v291;
																			break 'b80;
																		} else {
																			if v308 {
																				'b88: {
																					v327 = (((v118.wrapping_add(((v311.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v328 = v327.wrapping_shr(16u32 as u32);
																					v330 = (v327.wrapping_shr(8u32 as u32) & 255u32);
																					if v308 {
																						(v333, v334, v335, v336) = (v307, 0u32, splat(0u32 as u32), splat64(0u64 as u64));
																						'l87: loop {
																							'b93: {
																								if ((((v328.wrapping_shr(v334 as u32) & 1u32)) != 0u32)) {
																									v348 = (v334 as u64);
																									v353 = bsl_w(v333, orr_r(v336, shlv64(splat64(v348 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v335), R([vdupq_n_u32(0); 1]))), splat(63)))), v336);
																									v355 = bsl_r(v333, add_r(v335, splat(1u32 as u32)), v335);
																									(v358, v359) = (v355, v353);
																									break 'b93;
																								} else {
																									(v358, v359) = (v335, v336);
																									break 'b93;
																								}
																							}
																							v360 = bic_r(v333, v112);
																							v361 = any(&v360);
																							if v361 {
																								v363 = v334.wrapping_add(1u32);
																								if v361 {
																									if ((v363 < 16u32)) {
																										(v333, v334, v335, v336) = (v360, v363, v358, v359);
																										continue 'l87;
																									} else {
																										(v341, v342) = (v358, v359);
																										break 'b88;
																									}
																								} else {
																									(v341, v342) = (v358, v359);
																									break 'b88;
																								}
																							} else {
																								(v341, v342) = (v358, v359);
																								break 'b88;
																							}
																						}
																					} else {
																						(v341, v342) = (splat(0u32 as u32), splat64(0u64 as u64));
																						break 'b88;
																					}
																				}
																				'b94: {
																					v343 = bic_r(v307, v112);
																					if ((v330 != 0u32)) {
																						v372 = (v330.wrapping_sub(1u32) as u64);
																						v377 = bsl_w(v343, orr_r(v342, shlv64(splat64(v372 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v341), R([vdupq_n_u32(0); 1]))), splat(63)))), v342);
																						v379 = bsl_r(v343, add_r(v341, splat(1u32 as u32)), v341);
																						(v382, v383) = (v377, v379);
																						break 'b94;
																					} else {
																						(v382, v383) = (v342, v341);
																						break 'b94;
																					}
																				}
																				v384 = (l64(v382)[first(&v343) & 15] as u64);
																				v385 = (words1(v383)[first(&v343) & 15] as u32);
																				v386 = iff1d00c724a1a66c(cx, fp.wrapping_add(27136), v343, v66, v278, v384, v385);
																				v388 = bsl_r(v343, ceq_r(v386, R([vdupq_n_u32(0); 1])), v291);
																				v320 = v388;
																				break 'b80;
																			} else {
																				v320 = v291;
																				break 'b80;
																			}
																		}
																	}
																	v321 = bic_r(v307, v112);
																	v322 = any(&v321);
																	if v322 {
																		v390 = v290.wrapping_add(1u32);
																		(v289, v290, v291) = (v321, v390, v320);
																		continue 'l63;
																	} else {
																		v294 = v320;
																		break 'b70;
																	}
																} else {
																	v294 = v291;
																	break 'b70;
																}
															} else {
																v294 = v291;
																break 'b70;
															}
														}
														v295 = bic_r(v239, v112);
														v296 = any(&v295);
														if v296 {
															v393 = v294;
															v394 = and_r(v295, v393);
															v395 = any(&v394);
															if v395 {
																v399 = add_r(splat(v234 as u32), mul_r(splat(4u32 as u32), v241));
																{ let i = words1(v399); stj_u32(v394, splat(v248 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v404 = bsl_r(v394, add_r(v241, splat(1u32 as u32)), v241);
																v272 = v404;
																break 'b54;
															} else {
																v272 = v241;
																break 'b54;
															}
														} else {
															v272 = v241;
															break 'b54;
														}
													}
												} else {
													v272 = v241;
													break 'b54;
												}
											}
										}
									}
									v273 = bic_r(v239, v112);
									v274 = any(&v273);
									if v274 {
										v407 = v240.wrapping_add(1u32);
										if v274 {
											if ((v407 < v236)) {
												(v239, v240, v241) = (v273, v407, v272);
												continue 'l42;
											} else {
												v263 = v272;
												break 'b39;
											}
										} else {
											v263 = v272;
											break 'b39;
										}
									} else {
										v263 = v272;
										break 'b39;
									}
								}
							} else {
								v263 = splat(0u32 as u32);
								break 'b39;
							}
						} else {
							v263 = splat(0u32 as u32);
							break 'b39;
						}
					}
					v264 = bic_r(v188, v112);
					v265 = any(&v264);
					if v265 {
						(((v121.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v263)[last(&v264)] as u32));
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
		}
	}
}

/// `ic_runs`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i311a1dd8c86217bb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3130ba343f345636(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v23 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v25 = cne_r(v23, splat(1u32 as u32));
			v26 = and_r(v0, v25);
			v27 = bic_r(v0, v26);
			v29 = ceq_r(a2, splat(0u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a2, splat(1u32 as u32));
			v33 = bic_r(v30, v32);
			v36 = bsl_r(v27, bsl_r(v30, bsl_r(v33, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
			v40 = v36;
			break 'b3;
		} else {
			v38 = i3f6602d2dff3588b(cx, fp.wrapping_add(0), v0, v11, a1, a2);
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `member_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i317a612b8e3ead77(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v15 = v14;
			v16 = and_r(v1, v15);
			v17 = bic_r(v1, v15);
			v19 = lda_u32(add64(a0, splat64(48u64 as u64)), v16);
			v21 = lda_u32(add64(a0, splat64(44u64 as u64)), v16);
			v22 = sub_r(v19, v21);
			v23 = any(&v17);
			if v23 {
				v29 = add64(a0, splat64(16u64 as u64));
				v30 = lda_u64(v29, v17);
				v31 = i398d144f8e5d48c3(cx, fp.wrapping_add(3072), v17, v30);
				v32 = lda_u64(v29, v17);
				v34 = lda_u32_o(add64(v32, splat64(8u64 as u64)), v17);
				v36 = bsl_r(v17, sub_r(v31, v34), v22);
				v27 = v36;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = i13f0014e647d9cf4(cx, fp.wrapping_add(0), v1, v7);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31a61c959b17ae32(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v55: u32;
	let mut v60: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(52736);
		i1c9e7a3b96f93dcf(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false, v13.wrapping_sub(v14));
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v2, a0, v20);
		v22 = (fp as u64).wrapping_add(21248);
		v23 = (fp as u64).wrapping_add(35840);
		i3f3bdbd4039de31e(cx, fp.wrapping_add(32768), v2, v21, v18, v22.wrapping_sub(v23));
		v26 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v2, a0, v26);
		v29 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v30 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v2, a0, v29);
		v31 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v33 = (((v31 as u64)) as *const u64).read_unaligned();
		v35 = (((v33.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v36 = (fp as u64).wrapping_add(28928);
		v37 = (fp as u64).wrapping_add(46592);
		i20dd00b5b46c757e(cx, fp.wrapping_add(32768), v2, v30, v13, v35, v36.wrapping_sub(v37));
		v41 = (((v36.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v43 = (((v36.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v45 = (((v36.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v47 = (((v31 as u64)) as *const u64).read_unaligned();
		v49 = (((v47.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v49 != 0u32)) {
			v55 = 0u32;
			break 'b3;
		} else {
			if ((v45 != 0u32)) {
				v60 = (((v41.wrapping_add(((v43.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v55 = v60;
				break 'b3;
			} else {
				v55 = 0u32;
				break 'b3;
			}
		}
	}
	return v55;
}

/// `k0_text`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31d8352b59d1f2be(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v13: u32;
	v1 = k;
	v7 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v13 = (((v7.wrapping_add(((328u64.wrapping_add(8u64.wrapping_mul(((a1 as u64)))) as u64))) as u64)) as *const u32).read_unaligned();
	return ((v13 as i64));
}

