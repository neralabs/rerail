//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `sw_of`, called.
pub(super) unsafe fn i058451c2e0d9d496(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) {
	let mut v9: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v43: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v226: R<4>;
	'b3: {
		v9 = k;
		v28 = fla((cx.fp as u64).wrapping_add(7168), 104);
		{ let i = words2(iota(0)); stj_u64(v9, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
		v30 = fla((cx.fp as u64).wrapping_add(10496), 216);
		v31 = fla((cx.fp as u64).wrapping_add(17408), 216);
		v32 = (l64(a1)[first(&v9) & 7] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v9, v34);
		v36 = any(&v35);
		if v36 {
			i9bd8a79db1ab179b(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, a1);
			v39 = fla((cx.fp as u64).wrapping_add(44544), 216);
			cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(44544), &v9, 216);
			break 'b3;
		} else {
			ie99d8cd4c4215998(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, v32);
			v43 = (cx.fp as u64).wrapping_add(44544);
			cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 216), [(v43 as u64); 8], &v9, 216);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(17408), &v9, 216);
	v48 = lda_u32(add64(a1, splat64(204u64 as u64)), v9);
	v49 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 216);
	v50 = fla((cx.fp as u64).wrapping_add(10504), 216);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(10504)) as *const u8, iota(0), 216);
	v53 = mul_r(add_r(v49, v51), a2);
	v54 = (!63u32);
	v56 = ((383u32 & v54)).wrapping_add(4194304u32);
	v59 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v48, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v60 = fla((cx.fp as u64).wrapping_add(7176), 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v65 = and_r(add_r(add_r(splat(v56 as u32), mul_r(splat(8u32 as u32), v48)), splat(63u32 as u32)), splat(v54 as u32));
	v66 = fla((cx.fp as u64).wrapping_add(7180), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v65, |j| (((cx.fp as u64).wrapping_add(7180)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = and_r(add_r(add_r(v65, mul_r(splat(8u32 as u32), add_r(v59, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v73 = fla((cx.fp as u64).wrapping_add(7184), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v72, |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = and_r(add_r(add_r(v72, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v54 as u32));
	v82 = fla((cx.fp as u64).wrapping_add(7188), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v81, |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v87 = and_r(add_r(add_r(v81, mul_r(splat(8u32 as u32), v53)), splat(63u32 as u32)), splat(v54 as u32));
	v88 = fla((cx.fp as u64).wrapping_add(7192), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v87, |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v90 = mul_r(splat(4u32 as u32), v53);
	v93 = and_r(add_r(add_r(v87, v90), splat(63u32 as u32)), splat(v54 as u32));
	v94 = fla((cx.fp as u64).wrapping_add(7196), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v93, |j| (((cx.fp as u64).wrapping_add(7196)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v98 = and_r(add_r(add_r(v93, v90), splat(63u32 as u32)), splat(v54 as u32));
	v99 = fla((cx.fp as u64).wrapping_add(7232), 104);
	{ let i = words2(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64).wrapping_add(7232)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v101 = fla((cx.fp as u64).wrapping_add(7236), 104);
	v102 = add64(a1, splat64(184u64 as u64));
	v103 = lda_u64(v102, v9);
	v105 = lda_u32(add64(v103, splat64(0u64 as u64)), v9);
	{ let i = words2(iota(0)); stj_u32(v9, v105, |j| (((cx.fp as u64).wrapping_add(7236)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla((cx.fp as u64).wrapping_add(7240), 104);
	v108 = lda_u64(v102, v9);
	v110 = lda_u32(add64(v108, splat64(12u64 as u64)), v9);
	{ let i = words2(iota(0)); stj_u32(v9, v110, |j| (((cx.fp as u64).wrapping_add(7240)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v112 = fla((cx.fp as u64).wrapping_add(7244), 104);
	v113 = fla((cx.fp as u64).wrapping_add(10508), 216);
	v114 = ld_u32(((cx.fp as u64).wrapping_add(10508)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v114, |j| (((cx.fp as u64).wrapping_add(7244)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v116 = fla((cx.fp as u64).wrapping_add(7248), 104);
	v117 = ld_u32(((cx.fp as u64).wrapping_add(10504)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v117, |j| (((cx.fp as u64).wrapping_add(7248)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v119 = fla((cx.fp as u64).wrapping_add(7252), 104);
	v120 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v120, |j| (((cx.fp as u64).wrapping_add(7252)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v122 = fla((cx.fp as u64).wrapping_add(7256), 104);
	v123 = add_r(a2, splat(128u32 as u32));
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v123, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64).wrapping_add(7256)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v127 = fla((cx.fp as u64).wrapping_add(7260), 104);
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v123.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64).wrapping_add(7260)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v130 = fla((cx.fp as u64).wrapping_add(7264), 104);
	v131 = ld_u32(((cx.fp as u64).wrapping_add(7240)) as *const u8, iota(0), 104);
	v133 = ceq_r(v131, splat(2u32 as u32));
	v134 = bic_r(v9, v133);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v134, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64).wrapping_add(7264)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v140 = fla((cx.fp as u64).wrapping_add(7268), 104);
	v141 = ld_u32(((cx.fp as u64).wrapping_add(7240)) as *const u8, iota(0), 104);
	v143 = ceq_r(v141, splat(0u32 as u32));
	v144 = bic_r(v9, v143);
	v145 = ld_u32(((cx.fp as u64).wrapping_add(7236)) as *const u8, iota(0), 104);
	v146 = ld_u32(((cx.fp as u64).wrapping_add(7248)) as *const u8, iota(0), 104);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v144, add_r(v145, mul_r(splat(2u32 as u32), v146)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7268)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v151 = ld_u32(((cx.fp as u64).wrapping_add(7240)) as *const u8, iota(0), 104);
	v153 = ceq_r(v151, splat(2u32 as u32));
	v154 = and_r(v9, v153);
	v155 = bic_r(v9, v153);
	v156 = ld_u32(((cx.fp as u64).wrapping_add(7236)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(2u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64).wrapping_add(7264)) as *const u8, iota(0), 104);
	v159 = mul_r(v157, v158);
	v160 = ld_u32(((cx.fp as u64).wrapping_add(7236)) as *const u8, iota(0), 104);
	v161 = mul_r(splat(4u32 as u32), v160);
	v162 = ld_u32(((cx.fp as u64).wrapping_add(7244)) as *const u8, iota(0), 104);
	v165 = bsl_r(v155, add_r(v161, mul_r(splat(6u32 as u32), v162)), v159);
	v166 = fla((cx.fp as u64).wrapping_add(7204), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v98, |j| (((cx.fp as u64).wrapping_add(7204)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v168 = ld_u32(((cx.fp as u64).wrapping_add(7268)) as *const u8, iota(0), 104);
	v169 = mul_r(splat(384u32 as u32), v168);
	v170 = ld_u32(((cx.fp as u64).wrapping_add(7256)) as *const u8, iota(0), 104);
	v174 = and_r(add_r(add_r(v98, mul_r(v169, v170)), splat(63u32 as u32)), splat(v54 as u32));
	v175 = fla((cx.fp as u64).wrapping_add(7208), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v174, |j| (((cx.fp as u64).wrapping_add(7208)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v177 = ld_u32(((cx.fp as u64).wrapping_add(7268)) as *const u8, iota(0), 104);
	v178 = mul_r(splat(768u32 as u32), v177);
	v179 = ld_u32(((cx.fp as u64).wrapping_add(7264)) as *const u8, iota(0), 104);
	v183 = and_r(add_r(add_r(v174, mul_r(v178, v179)), splat(63u32 as u32)), splat(v54 as u32));
	v184 = fla((cx.fp as u64).wrapping_add(7212), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v183, |j| (((cx.fp as u64).wrapping_add(7212)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v186 = ld_u32(((cx.fp as u64).wrapping_add(7244)) as *const u8, iota(0), 104);
	v187 = mul_r(splat(128u32 as u32), v186);
	v188 = ld_u32(((cx.fp as u64).wrapping_add(7260)) as *const u8, iota(0), 104);
	v192 = and_r(add_r(add_r(v183, mul_r(v187, v188)), splat(63u32 as u32)), splat(v54 as u32));
	v193 = fla((cx.fp as u64).wrapping_add(7216), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v192, |j| (((cx.fp as u64).wrapping_add(7216)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v195 = ld_u32(((cx.fp as u64).wrapping_add(7244)) as *const u8, iota(0), 104);
	v199 = and_r(add_r(add_r(v192, mul_r(splat(256u32 as u32), v195)), splat(63u32 as u32)), splat(v54 as u32));
	v200 = fla((cx.fp as u64).wrapping_add(7220), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v199, |j| (((cx.fp as u64).wrapping_add(7220)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v202 = ld_u32(((cx.fp as u64).wrapping_add(7248)) as *const u8, iota(0), 104);
	v203 = mul_r(splat(4u32 as u32), v202);
	v208 = and_r(add_r(add_r(v199, mul_r(v203, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v209 = fla((cx.fp as u64).wrapping_add(7224), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v208, |j| (((cx.fp as u64).wrapping_add(7224)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v211 = ld_u32(((cx.fp as u64).wrapping_add(7248)) as *const u8, iota(0), 104);
	v216 = and_r(add_r(add_r(v208, mul_r(mul_r(splat(8u32 as u32), v211), a2)), splat(63u32 as u32)), splat(v54 as u32));
	v217 = fla((cx.fp as u64).wrapping_add(7228), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v216, |j| (((cx.fp as u64).wrapping_add(7228)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v219 = add_r(v216, splat(64u32 as u32));
	v223 = and_r(add_r(add_r(v219, mul_r(splat(32u32 as u32), v165)), splat(63u32 as u32)), splat(v54 as u32));
	v224 = fla((cx.fp as u64).wrapping_add(7200), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v223, |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v226 = fla((cx.fp as u64).wrapping_add(25600), 104);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(7168), &v9, 104);
	return ;
}

/// `delta_batch_in_inner`, called.
pub(super) unsafe fn i0586aa4f98b03d5d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v6: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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

/// `ch_term`, called.
pub(super) unsafe fn i05ac80da17580b11(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v43: u32;
	let mut v45: R<4>;
	let mut v48: u32;
	let mut v50: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v80: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: u64;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v109: u32;
	let mut v111: R<4>;
	let mut v114: u32;
	let mut v116: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v139: R<4>;
	let mut v143: R<4>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: u64;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	let mut v175: u32;
	let mut v177: R<4>;
	let mut v180: u32;
	let mut v182: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v192: u64;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v205: R<4>;
	let mut v209: R<4>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v212: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: u64;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v244: u32;
	let mut v246: R<4>;
	let mut v249: u32;
	let mut v251: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	'b5: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		sta_u64(a3, v1, splat64((0i64 as i64) as u64));
		v20 = add64(a0, splat64(188u64 as u64));
		v21 = lda_u32(v20, v1);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = fla((cx.fp as u64).wrapping_add(14592), 352);
				v29 = fla((cx.fp as u64).wrapping_add(25856), 352);
				v30 = (l64(a0)[first(&v25) & 7] as u64);
				v32 = eq64(a0, splat64(v30 as u64));
				v33 = bic_r(v25, v32);
				v34 = any(&v33);
				if v34 {
					v43 = (words2(v21)[first(&v25) & 7] as u32);
					ic9bfb9c5d70bcc07(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v25, a0, v43, 0u32, a1, 1u32, a2);
					v45 = fla((cx.fp as u64).wrapping_add(67584), 352);
					cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v25, 352);
					break 'b6;
				} else {
					v48 = (words2(v21)[first(&v25) & 7] as u32);
					i6f676b13c71b1f9a(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v25, v30, v48, 0u32, a1, 1u32, a2);
					v50 = fla((cx.fp as u64).wrapping_add(67584), 352);
					cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v25, 352);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v25, 352);
			v54 = i620390b03daf8865(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v25, v28);
			v55 = bsl_r(v25, v54, splat(4294967295u32 as u32));
			v37 = v55;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	'b11: {
		v39 = cne_r(v37, splat(4294967295u32 as u32));
		v40 = and_r(v1, v39);
		v41 = any(&v40);
		if v41 {
			'b12: {
				v57 = lda_u32(v20, v40);
				v58 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, a0, v57, v37);
				v59 = fla((cx.fp as u64).wrapping_add(14592), 80);
				v60 = (l64(a0)[first(&v40) & 7] as u64);
				v62 = eq64(a0, splat64(v60 as u64));
				v63 = bic_r(v40, v62);
				v64 = any(&v63);
				if v64 {
					i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, a0, v58);
					v73 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v40, 80);
					break 'b12;
				} else {
					i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, v60, v58);
					v77 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v40, 80);
					break 'b12;
				}
			}
			v80 = i2cbf7ba86d929920(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, v59, v37, splat(2u32 as u32));
			sta_u64(a3, v40, v80);
			(v67, v68) = (v40, 1u32);
			break 'b11;
		} else {
			(v67, v68) = (v7, v9);
			break 'b11;
		}
	}
	'b17: {
		v69 = bic_r(v1, v67);
		v70 = any(&v69);
		if v70 {
			'b20: {
				v83 = add64(a0, splat64(192u64 as u64));
				v84 = lda_u32(v83, v69);
				v86 = ceq_r(v84, splat(4294967295u32 as u32));
				v87 = and_r(v69, v86);
				v88 = bic_r(v69, v87);
				v89 = any(&v88);
				if v89 {
					'b21: {
						v94 = fla((cx.fp as u64).wrapping_add(14592), 352);
						v95 = fla((cx.fp as u64).wrapping_add(25856), 352);
						v96 = (l64(a0)[first(&v88) & 7] as u64);
						v98 = eq64(a0, splat64(v96 as u64));
						v99 = bic_r(v88, v98);
						v100 = any(&v99);
						if v100 {
							v109 = (words2(v84)[first(&v88) & 7] as u32);
							ic9bfb9c5d70bcc07(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v88, a0, v109, 0u32, a1, 1u32, a2);
							v111 = fla((cx.fp as u64).wrapping_add(67584), 352);
							cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v88, 352);
							break 'b21;
						} else {
							v114 = (words2(v84)[first(&v88) & 7] as u32);
							i6f676b13c71b1f9a(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v88, v96, v114, 0u32, a1, 1u32, a2);
							v116 = fla((cx.fp as u64).wrapping_add(67584), 352);
							cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v88, 352);
							break 'b21;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v88, 352);
					v120 = i620390b03daf8865(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v88, v94);
					v121 = bsl_r(v88, v120, splat(4294967295u32 as u32));
					v103 = v121;
					break 'b20;
				} else {
					v103 = splat(4294967295u32 as u32);
					break 'b20;
				}
			}
			'b26: {
				v105 = cne_r(v103, splat(4294967295u32 as u32));
				v106 = and_r(v69, v105);
				v107 = any(&v106);
				if v107 {
					'b27: {
						v123 = lda_u32(v83, v106);
						v124 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, a0, v123, v103);
						v125 = fla((cx.fp as u64).wrapping_add(14592), 80);
						v126 = (l64(a0)[first(&v106) & 7] as u64);
						v128 = eq64(a0, splat64(v126 as u64));
						v129 = bic_r(v106, v128);
						v130 = any(&v129);
						if v130 {
							i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, a0, v124);
							v139 = fla((cx.fp as u64).wrapping_add(26624), 80);
							cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v106, 80);
							break 'b27;
						} else {
							i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, v126, v124);
							v143 = fla((cx.fp as u64).wrapping_add(26624), 80);
							cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v106, 80);
							break 'b27;
						}
					}
					v146 = i2cbf7ba86d929920(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, v125, v103, splat(2u32 as u32));
					sta_u64(a3, v106, v146);
					v148 = bsl_r(v106, splat(4u32 as u32), splat(v68 as u32));
					v149 = orr_r(v67, v106);
					(v133, v134) = (v149, v148);
					break 'b26;
				} else {
					(v133, v134) = (v67, splat(v68 as u32));
					break 'b26;
				}
			}
			v135 = bic_r(v69, v133);
			v136 = any(&v135);
			if v136 {
				'b34: {
					v151 = add64(a0, splat64(196u64 as u64));
					v152 = lda_u32(v151, v135);
					v154 = ceq_r(v152, splat(4294967295u32 as u32));
					v155 = and_r(v135, v154);
					v156 = bic_r(v135, v155);
					v157 = any(&v156);
					if v157 {
						'b35: {
							v160 = fla((cx.fp as u64).wrapping_add(14592), 352);
							v161 = fla((cx.fp as u64).wrapping_add(25856), 352);
							v162 = (l64(a0)[first(&v156) & 7] as u64);
							v164 = eq64(a0, splat64(v162 as u64));
							v165 = bic_r(v156, v164);
							v166 = any(&v165);
							if v166 {
								v175 = (words2(v152)[first(&v156) & 7] as u32);
								ic9bfb9c5d70bcc07(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v156, a0, v175, 0u32, a1, 1u32, a2);
								v177 = fla((cx.fp as u64).wrapping_add(67584), 352);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v156, 352);
								break 'b35;
							} else {
								v180 = (words2(v152)[first(&v156) & 7] as u32);
								i6f676b13c71b1f9a(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v156, v162, v180, 0u32, a1, 1u32, a2);
								v182 = fla((cx.fp as u64).wrapping_add(67584), 352);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v156, 352);
								break 'b35;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v156, 352);
						v186 = i620390b03daf8865(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v156, v160);
						v187 = bsl_r(v156, v186, splat(4294967295u32 as u32));
						v169 = v187;
						break 'b34;
					} else {
						v169 = splat(4294967295u32 as u32);
						break 'b34;
					}
				}
				'b40: {
					v171 = cne_r(v169, splat(4294967295u32 as u32));
					v172 = and_r(v135, v171);
					v173 = any(&v172);
					if v173 {
						'b41: {
							v189 = lda_u32(v151, v172);
							v190 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, a0, v189, v169);
							v191 = fla((cx.fp as u64).wrapping_add(14592), 80);
							v192 = (l64(a0)[first(&v172) & 7] as u64);
							v194 = eq64(a0, splat64(v192 as u64));
							v195 = bic_r(v172, v194);
							v196 = any(&v195);
							if v196 {
								i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, a0, v190);
								v205 = fla((cx.fp as u64).wrapping_add(26624), 80);
								cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v172, 80);
								break 'b41;
							} else {
								i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, v192, v190);
								v209 = fla((cx.fp as u64).wrapping_add(26624), 80);
								cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v172, 80);
								break 'b41;
							}
						}
						v212 = i2cbf7ba86d929920(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, v191, v169, splat(2u32 as u32));
						sta_u64(a3, v172, v212);
						v214 = bsl_r(v172, splat(5u32 as u32), v134);
						v215 = orr_r(v133, v172);
						(v199, v200) = (v215, v214);
						break 'b40;
					} else {
						(v199, v200) = (v133, v134);
						break 'b40;
					}
				}
				v201 = bic_r(v135, v199);
				v202 = any(&v201);
				if v202 {
					'b48: {
						v218 = lda_u32(add64(a0, splat64(200u64 as u64)), v201);
						v220 = ceq_r(v218, splat(4294967295u32 as u32));
						v221 = and_r(v201, v220);
						v222 = bic_r(v201, v221);
						v223 = any(&v222);
						if v223 {
							'b49: {
								v226 = fla((cx.fp as u64).wrapping_add(14592), 352);
								v227 = fla((cx.fp as u64).wrapping_add(25856), 352);
								v228 = (l64(a0)[first(&v222) & 7] as u64);
								v230 = eq64(a0, splat64(v228 as u64));
								v231 = bic_r(v222, v230);
								v232 = any(&v231);
								if v232 {
									v244 = (words2(v218)[first(&v222) & 7] as u32);
									ic9bfb9c5d70bcc07(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v222, a0, v244, 0u32, a1, 1u32, a2);
									v246 = fla((cx.fp as u64).wrapping_add(67584), 352);
									cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v222, 352);
									break 'b49;
								} else {
									v249 = (words2(v218)[first(&v222) & 7] as u32);
									i6f676b13c71b1f9a(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v222, v228, v249, 0u32, a1, 1u32, a2);
									v251 = fla((cx.fp as u64).wrapping_add(67584), 352);
									cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v222, 352);
									break 'b49;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v222, 352);
							v255 = i620390b03daf8865(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v222, v226);
							v256 = bsl_r(v222, v255, splat(4294967295u32 as u32));
							v235 = v256;
							break 'b48;
						} else {
							v235 = splat(4294967295u32 as u32);
							break 'b48;
						}
					}
					v237 = cne_r(v235, splat(4294967295u32 as u32));
					v238 = and_r(v201, v237);
					v239 = bsl_r(v238, splat(6u32 as u32), v200);
					v240 = orr_r(v199, v238);
					v241 = bic_r(v201, v240);
					v242 = bsl_r(v241, splat(0u32 as u32), v239);
					v92 = v242;
					break 'b17;
				} else {
					v92 = v200;
					break 'b17;
				}
			} else {
				v92 = v134;
				break 'b17;
			}
		} else {
			v92 = splat(v68 as u32);
			break 'b17;
		}
	}
	return v92;
}

/// `clif_f17_length`, called.
#[inline]
pub(super) unsafe fn i05c16b2e7869b3f3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	v1 = k;
	v8 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = i0f07acda7af68ea4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<2, 4>(v8)), 2u32, 3u32, a3);
	return v12;
}

/// `phase_stats`, called.
pub(super) unsafe fn i05c68259ebf7fc31(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v19: i64;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: i64;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v138: R<4>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v172: u32;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v139: bool;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v166: R<2>;
	v1 = k;
	v10 = 0u32;
	v19 = 0i64;
	v25 = fla((cx.fp as u64).wrapping_add(3584), 280);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 280), l64(a2), &v1, 280);
	(v28, v29, v30) = (v1, splat(a3 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v31 = any(&v28);
			if v31 {
				v47 = add64(v25, splat64(12u64 as u64));
				v49 = mul64(cat_w(v30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v50 = add64(v47, v49);
				v51 = lda_u32(v50, v28);
				v53 = add64(add64(v25, splat64(24u64 as u64)), v49);
				v54 = lda_u32(v53, v28);
				v57 = cge_r(v29, mul_r(v51, v54));
				v58 = and_r(v28, v57);
				v59 = any(&v58);
				if v59 {
					v62 = lda_u32(v50, v58);
					v63 = lda_u32(v53, v58);
					v66 = bsl_r(v58, sub_r(v29, mul_r(v62, v63)), v29);
					v68 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
					(v28, v29, v30) = (v58, v66, v68);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v33 = add64(v25, splat64(24u64 as u64));
			v35 = mul64(cat_w(v30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
			v36 = add64(v33, v35);
			v37 = lda_u32(v36, v1);
			v38 = bsl_r(v1, { let w0 = words2(v29); let w1 = words2(v37); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v39 = lda_u32(v36, v1);
			v40 = bsl_r(v1, { let w0 = words2(v29); let w1 = words2(v39); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v42 = ceq_r(v30, splat(0u32 as u32));
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v42);
			v45 = any(&v43);
			if v45 {
				v72 = i2fead3e76ef900ac(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v43, add64(v25, splat64(40u64 as u64)));
				v75 = v72;
				break 'b9;
			} else {
				v75 = splat(v10 as u32);
				break 'b9;
			}
		}
		'b12: {
			v76 = any(&v44);
			if v76 {
				v79 = lda_u32(add64(v25, v35), v44);
				v81 = add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32));
				v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v44, v81), 1);
				v85 = bsl_r(v44, v84, v75);
				v88 = v85;
				break 'b12;
			} else {
				v88 = v75;
				break 'b12;
			}
		}
		v90 = mul_r(add_r(v40, splat(1u32 as u32)), splat(1024u32 as u32));
		v92 = clt_r(v90, v88);
		v93 = bic_r(v1, v92);
		v94 = bsl_r(v93, v88, v90);
		v95 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		v97 = add_r(mul_r(v40, splat(1024u32 as u32)), a4);
		(v99, v100, v101, v102, v103, v104, v105) = (v1, v97, splat64(v19 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v19 as u64), splat64(v95 as u64), splat64(v19 as u64));
		'l13: loop {
			'b18: {
				v106 = any(&v99);
				if v106 {
					v123 = clt_r(v100, v94);
					v124 = and_r(v99, v123);
					v125 = any(&v124);
					if v125 {
						'b23: {
							v128 = and_r(v124, v42);
							v129 = bic_r(v124, v42);
							v130 = any(&v128);
							if v130 {
								v134 = i0aae232a5a31e4b8(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v128, add64(v25, splat64(40u64 as u64)), v100, v38);
								v135 = bsl_w(v128, v134, v101);
								v138 = v135;
								break 'b23;
							} else {
								v138 = v101;
								break 'b23;
							}
						}
						'b26: {
							v139 = any(&v129);
							if v139 {
								v142 = lda_u32(add64(v25, v35), v129);
								v144 = i5a9dfbd6cb330e0f(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v129, a0, add_r(v142, splat(40u32 as u32)), v100, v38);
								v146 = bsl_w(v129, v144, v138);
								v149 = v146;
								break 'b26;
							} else {
								v149 = v138;
								break 'b26;
							}
						}
						v151 = lt64s(v149, v102);
						v152 = and_r(v124, v151);
						v153 = bic_r(v124, v151);
						v155 = bsl_w(v153, v102, bsl_w(v152, v149, v103));
						v156 = bsl_w(v124, v155, v102);
						v158 = lt64s(v104, v149);
						v159 = and_r(v124, v158);
						v160 = bic_r(v124, v158);
						v162 = bsl_w(v160, v104, bsl_w(v159, v149, v105));
						v163 = bsl_w(v124, v162, v104);
						if v125 {
							v166 = bsl_r(v124, add_r(v100, splat(a5 as u32)), v100);
							(v99, v100, v101, v102, v103, v104, v105) = (v124, v166, v149, v156, v155, v163, v162);
							continue 'l13;
						} else {
							(v108, v109) = (v156, v163);
							break 'b18;
						}
					} else {
						(v108, v109) = (v102, v104);
						break 'b18;
					}
				} else {
					(v108, v109) = (v102, v104);
					break 'b18;
				}
			}
			v111 = i5abf63f09df6c00e(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, 1u32, v108, a4, a5, a6);
			v112 = v111;
			v114 = i5abf63f09df6c00e(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, 2u32, v109, a4, a5, a6);
			v115 = v114;
			v117 = cne_r(a4, splat(0u32 as u32));
			v118 = and_r(v1, v117);
			v119 = bic_r(v1, v118);
			v120 = any(&v119);
			if v120 {
				v169 = lda_u64(a1, v119);
				v170 = add64(a1, splat64(16u64 as u64));
				v171 = lda_u32(v170, v119);
				v172 = 16u32.wrapping_mul(a3);
				sta_u64(add64(v169, cat_w(add_r(v171, splat(v172 as u32)), R([vdupq_n_u32(0); 2]))), v119, v112);
				v177 = lda_u64(a1, v119);
				v178 = lda_u32(v170, v119);
				sta_u64(add64(v177, cat_w(add_r(add_r(v178, splat(v172 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v119, v115);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `merge_stats_items`'s chunk of every lane.
pub(super) unsafe fn i05dd24ff50c56784(cx: Cx) {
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
	i9be6925c2b1bb90f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_pscan_items`'s chunk of every lane.
pub(super) unsafe fn i0609a758cb0804ef(cx: Cx) {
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
	i1ae9271134fb81d4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_len`, called.
pub(super) unsafe fn i06192742d3c87aba(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v9: bool;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v17: u32;
	let mut v25: u32;
	let mut v23: u32;
	'b3: {
		v1 = k;
		v9 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v9 {
			v17 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v25 = v17;
			break 'b3;
		} else {
			v23 = (((v12.wrapping_add(((v14.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `enc_row`, called.
pub(super) unsafe fn i0624f476297c53ed(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v10 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(splat(v14.wrapping_add(a1).wrapping_mul(v16) as u32), a2)));
	v24 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words2(v24); let w1 = words2(splat(v16 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
}

/// `wv_ours`, called.
pub(super) unsafe fn i065208ac41c5e400(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v29: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b3: {
		v1 = k;
		v13 = a2.wrapping_add(324u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v18), 1);
		v22 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v21, a4);
		v23 = (a5 == 6u32);
		if v23 {
			v29 = splat(if v23 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v26 = i2598ec7b571f82f5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v22);
			v27 = cne_r(v26, splat(a5 as u32));
			v29 = v27;
			break 'b3;
		}
	}
	'b6: {
		v30 = v29;
		v31 = bic_r(v1, v30);
		v32 = any(&v31);
		if v32 {
			v34 = (((v13 as u64)) as *const u32).read_unaligned();
			v38 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v34 as u32), a3), splat(0u32 as u32))));
			v41 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v31, v38), 1);
			v42 = i3df1593e670bf6fd(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, a1, v41);
			v44 = bsl_r(v31, ceq_r(v42, R([vdupq_n_u32(0); 2])), v29);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v29;
			break 'b6;
		}
	}
	v48 = v47;
	v49 = and_r(v1, v48);
	v50 = bic_r(v1, v49);
	return bsl_r(v50, v22, splat(4294967295u32 as u32));
}

/// `wv_step`, called.
pub(super) unsafe fn i068f508edfe86a40(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, splat(0u32 as u32), v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(v25, a2);
				v34 = and_r(v31, clt_r(v25, v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v51 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26) = (v35, v51, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `merge_enckeys_items`'s chunk of every lane.
pub(super) unsafe fn i06a0b9d87be36d4b(cx: Cx) {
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
	i326346c7e03b031a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_header_inner`, called.
pub(super) unsafe fn i079614abdd9b3163(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v145: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v163: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u64;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v192: u32;
	let mut v196: u32;
	let mut v178: u32;
	let mut v204: u32;
	let mut v199: u32;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v217: u32;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v227: u64;
	let mut v240: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v244: u32;
	let mut v246: u32;
	let mut v250: u32;
	let mut v232: u32;
	let mut v258: u32;
	let mut v253: u32;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v271: u32;
	let mut v274: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v277: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v281: u64;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u32;
	let mut v300: u32;
	let mut v304: u32;
	let mut v286: u32;
	let mut v312: u32;
	let mut v307: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v316: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v325: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v335: u64;
	let mut v348: u64;
	let mut v349: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v354: u32;
	let mut v358: u32;
	let mut v340: u32;
	let mut v366: u32;
	let mut v361: u32;
	let mut v368: u32;
	let mut v369: u64;
	let mut v370: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v379: u32;
	let mut v382: u64;
	let mut v383: u32;
	let mut v384: u64;
	let mut v385: u64;
	let mut v386: u32;
	let mut v387: u64;
	let mut v389: u64;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: u32;
	let mut v412: u32;
	let mut v394: u32;
	let mut v420: u32;
	let mut v415: u32;
	let mut v422: u32;
	let mut v423: u64;
	let mut v424: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v433: u32;
	let mut v436: u64;
	let mut v437: u32;
	let mut v438: u64;
	let mut v439: u64;
	let mut v440: u32;
	let mut v441: u64;
	let mut v443: u64;
	let mut v456: u64;
	let mut v457: u32;
	let mut v458: u64;
	let mut v460: u32;
	let mut v462: u32;
	let mut v466: u32;
	let mut v448: u32;
	let mut v474: u32;
	let mut v469: u32;
	let mut v476: u32;
	let mut v477: u64;
	let mut v478: u32;
	let mut v481: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v487: u32;
	let mut v490: u64;
	let mut v491: u32;
	let mut v492: u64;
	let mut v493: u64;
	let mut v494: u32;
	let mut v495: u64;
	let mut v497: u64;
	let mut v510: u64;
	let mut v511: u32;
	let mut v512: u64;
	let mut v514: u32;
	let mut v516: u32;
	let mut v520: u32;
	let mut v502: u32;
	let mut v523: u32;
	let mut v525: u32;
	let mut v526: u64;
	let mut v527: u32;
	let mut v530: u64;
	let mut v531: u32;
	let mut v532: u64;
	let mut v536: u32;
	let mut v539: u64;
	let mut v540: u32;
	let mut v541: u64;
	let mut v542: u64;
	let mut v543: u32;
	let mut v544: u64;
	let mut v546: u64;
	let mut v551: u32;
	v13 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	v67 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v13, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v13, v111);
		v113 = bic_r(v13, v112);
		v114 = any(&v113);
		if v114 {
			'b15: {
				v125 = v83.wrapping_add(16u64);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v126.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v132 = v80.wrapping_add(52u64);
						v133 = (((v132 as u64)) as *const u32).read_unaligned();
						v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v133);
						v136 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v138 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v142 = v136.wrapping_add(128u32.wrapping_mul(v138.wrapping_mul(8u32).wrapping_add(0u32)));
						if v114 {
							v150 = 0u32;
							'l16: loop {
								v152 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v153 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v152);
								v154 = 4u32.wrapping_mul(v150);
								v157 = v153.wrapping_add(((344u32.wrapping_add(v154) as u64)));
								v158 = (((v132 as u64)) as *const u32).read_unaligned();
								v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v158);
								v163 = (((v159.wrapping_add(((v142.wrapping_add(v154) as u64))) as u64)) as *const u32).read_unaligned();
								(((v157 as u64)) as *mut u32).write_unaligned(v163);
								if v114 {
									v178 = v150.wrapping_add(1u32);
									if v114 {
										if ((v178 < 32u32)) {
											v150 = v178;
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
					v166 = v80.wrapping_add(20u64);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					v168 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v167);
					v169 = (((v66 as u64)) as *const u64).read_unaligned();
					v170 = (((v166 as u64)) as *const u32).read_unaligned();
					v171 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v169, v170);
					v173 = (((v171.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v168, v173);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v145 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v145.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v186 = v80.wrapping_add(52u64);
						v187 = (((v186 as u64)) as *const u32).read_unaligned();
						v188 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v187);
						v190 = (((v188.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v192 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v196 = v190.wrapping_add(128u32.wrapping_mul(v192.wrapping_mul(8u32).wrapping_add(1u32)));
						if v114 {
							v204 = 0u32;
							'l27: loop {
								v206 = (((v80.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v206);
								v208 = 4u32.wrapping_mul(v204);
								v211 = v207.wrapping_add(((344u32.wrapping_add(v208) as u64)));
								v212 = (((v186 as u64)) as *const u32).read_unaligned();
								v213 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v212);
								v217 = (((v213.wrapping_add(((v196.wrapping_add(v208) as u64))) as u64)) as *const u32).read_unaligned();
								(((v211 as u64)) as *mut u32).write_unaligned(v217);
								if v114 {
									v232 = v204.wrapping_add(1u32);
									if v114 {
										if ((v232 < 32u32)) {
											v204 = v232;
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
					v220 = v80.wrapping_add(24u64);
					v221 = (((v220 as u64)) as *const u32).read_unaligned();
					v222 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v221);
					v223 = (((v66 as u64)) as *const u64).read_unaligned();
					v224 = (((v220 as u64)) as *const u32).read_unaligned();
					v225 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v223, v224);
					v227 = (((v225.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v222, v227);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v199 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v240 = v80.wrapping_add(52u64);
						v241 = (((v240 as u64)) as *const u32).read_unaligned();
						v242 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v241);
						v244 = (((v242.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v246 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v250 = v244.wrapping_add(128u32.wrapping_mul(v246.wrapping_mul(8u32).wrapping_add(2u32)));
						if v114 {
							v258 = 0u32;
							'l40: loop {
								v260 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v261 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v260);
								v262 = 4u32.wrapping_mul(v258);
								v265 = v261.wrapping_add(((344u32.wrapping_add(v262) as u64)));
								v266 = (((v240 as u64)) as *const u32).read_unaligned();
								v267 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v266);
								v271 = (((v267.wrapping_add(((v250.wrapping_add(v262) as u64))) as u64)) as *const u32).read_unaligned();
								(((v265 as u64)) as *mut u32).write_unaligned(v271);
								if v114 {
									v286 = v258.wrapping_add(1u32);
									if v114 {
										if ((v286 < 32u32)) {
											v258 = v286;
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
					v274 = v80.wrapping_add(28u64);
					v275 = (((v274 as u64)) as *const u32).read_unaligned();
					v276 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v275);
					v277 = (((v66 as u64)) as *const u64).read_unaligned();
					v278 = (((v274 as u64)) as *const u32).read_unaligned();
					v279 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v277, v278);
					v281 = (((v279.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v276, v281);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v253 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v253.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v294 = v80.wrapping_add(52u64);
						v295 = (((v294 as u64)) as *const u32).read_unaligned();
						v296 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v295);
						v298 = (((v296.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v300 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v304 = v298.wrapping_add(128u32.wrapping_mul(v300.wrapping_mul(8u32).wrapping_add(3u32)));
						if v114 {
							v312 = 0u32;
							'l53: loop {
								v314 = (((v80.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v315 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v314);
								v316 = 4u32.wrapping_mul(v312);
								v319 = v315.wrapping_add(((344u32.wrapping_add(v316) as u64)));
								v320 = (((v294 as u64)) as *const u32).read_unaligned();
								v321 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v320);
								v325 = (((v321.wrapping_add(((v304.wrapping_add(v316) as u64))) as u64)) as *const u32).read_unaligned();
								(((v319 as u64)) as *mut u32).write_unaligned(v325);
								if v114 {
									v340 = v312.wrapping_add(1u32);
									if v114 {
										if ((v340 < 32u32)) {
											v312 = v340;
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
					v328 = v80.wrapping_add(32u64);
					v329 = (((v328 as u64)) as *const u32).read_unaligned();
					v330 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v329);
					v331 = (((v66 as u64)) as *const u64).read_unaligned();
					v332 = (((v328 as u64)) as *const u32).read_unaligned();
					v333 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v331, v332);
					v335 = (((v333.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v330, v335);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v307 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v307.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v348 = v80.wrapping_add(52u64);
						v349 = (((v348 as u64)) as *const u32).read_unaligned();
						v350 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v349);
						v352 = (((v350.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v354 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v358 = v352.wrapping_add(128u32.wrapping_mul(v354.wrapping_mul(8u32).wrapping_add(4u32)));
						if v114 {
							v366 = 0u32;
							'l66: loop {
								v368 = (((v80.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v369 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v368);
								v370 = 4u32.wrapping_mul(v366);
								v373 = v369.wrapping_add(((344u32.wrapping_add(v370) as u64)));
								v374 = (((v348 as u64)) as *const u32).read_unaligned();
								v375 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v374);
								v379 = (((v375.wrapping_add(((v358.wrapping_add(v370) as u64))) as u64)) as *const u32).read_unaligned();
								(((v373 as u64)) as *mut u32).write_unaligned(v379);
								if v114 {
									v394 = v366.wrapping_add(1u32);
									if v114 {
										if ((v394 < 32u32)) {
											v366 = v394;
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
					v382 = v80.wrapping_add(36u64);
					v383 = (((v382 as u64)) as *const u32).read_unaligned();
					v384 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v383);
					v385 = (((v66 as u64)) as *const u64).read_unaligned();
					v386 = (((v382 as u64)) as *const u32).read_unaligned();
					v387 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v385, v386);
					v389 = (((v387.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v384, v389);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v361 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v361.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v402 = v80.wrapping_add(52u64);
						v403 = (((v402 as u64)) as *const u32).read_unaligned();
						v404 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v403);
						v406 = (((v404.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v408 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v412 = v406.wrapping_add(128u32.wrapping_mul(v408.wrapping_mul(8u32).wrapping_add(5u32)));
						if v114 {
							v420 = 0u32;
							'l79: loop {
								v422 = (((v80.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v423 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v422);
								v424 = 4u32.wrapping_mul(v420);
								v427 = v423.wrapping_add(((344u32.wrapping_add(v424) as u64)));
								v428 = (((v402 as u64)) as *const u32).read_unaligned();
								v429 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v428);
								v433 = (((v429.wrapping_add(((v412.wrapping_add(v424) as u64))) as u64)) as *const u32).read_unaligned();
								(((v427 as u64)) as *mut u32).write_unaligned(v433);
								if v114 {
									v448 = v420.wrapping_add(1u32);
									if v114 {
										if ((v448 < 32u32)) {
											v420 = v448;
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
					v436 = v80.wrapping_add(40u64);
					v437 = (((v436 as u64)) as *const u32).read_unaligned();
					v438 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v437);
					v439 = (((v66 as u64)) as *const u64).read_unaligned();
					v440 = (((v436 as u64)) as *const u32).read_unaligned();
					v441 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v439, v440);
					v443 = (((v441.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v438, v443);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v415 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v415.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v456 = v80.wrapping_add(52u64);
						v457 = (((v456 as u64)) as *const u32).read_unaligned();
						v458 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v457);
						v460 = (((v458.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v462 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v466 = v460.wrapping_add(128u32.wrapping_mul(v462.wrapping_mul(8u32).wrapping_add(6u32)));
						if v114 {
							v474 = 0u32;
							'l92: loop {
								v476 = (((v80.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v477 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v476);
								v478 = 4u32.wrapping_mul(v474);
								v481 = v477.wrapping_add(((344u32.wrapping_add(v478) as u64)));
								v482 = (((v456 as u64)) as *const u32).read_unaligned();
								v483 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v482);
								v487 = (((v483.wrapping_add(((v466.wrapping_add(v478) as u64))) as u64)) as *const u32).read_unaligned();
								(((v481 as u64)) as *mut u32).write_unaligned(v487);
								if v114 {
									v502 = v474.wrapping_add(1u32);
									if v114 {
										if ((v502 < 32u32)) {
											v474 = v502;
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
					v490 = v80.wrapping_add(44u64);
					v491 = (((v490 as u64)) as *const u32).read_unaligned();
					v492 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v491);
					v493 = (((v66 as u64)) as *const u64).read_unaligned();
					v494 = (((v490 as u64)) as *const u32).read_unaligned();
					v495 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v493, v494);
					v497 = (((v495.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v492, v497);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v469 = (((v125 as u64)) as *const u32).read_unaligned();
			if ((((v469.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v510 = v80.wrapping_add(52u64);
					v511 = (((v510 as u64)) as *const u32).read_unaligned();
					v512 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v511);
					v514 = (((v512.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v516 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v520 = v514.wrapping_add(128u32.wrapping_mul(v516.wrapping_mul(8u32).wrapping_add(7u32)));
					if v114 {
						v523 = 0u32;
						'l104: loop {
							v525 = (((v80.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v526 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v525);
							v527 = 4u32.wrapping_mul(v523);
							v530 = v526.wrapping_add(((344u32.wrapping_add(v527) as u64)));
							v531 = (((v510 as u64)) as *const u32).read_unaligned();
							v532 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v531);
							v536 = (((v532.wrapping_add(((v520.wrapping_add(v527) as u64))) as u64)) as *const u32).read_unaligned();
							(((v530 as u64)) as *mut u32).write_unaligned(v536);
							if v114 {
								v551 = v523.wrapping_add(1u32);
								if v114 {
									if ((v551 < 32u32)) {
										v523 = v551;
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
				v539 = v80.wrapping_add(48u64);
				v540 = (((v539 as u64)) as *const u32).read_unaligned();
				v541 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v540);
				v542 = (((v66 as u64)) as *const u64).read_unaligned();
				v543 = (((v539 as u64)) as *const u32).read_unaligned();
				v544 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v542, v543);
				v546 = (((v544.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v541, v546);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `scan_marked`, called.
pub(super) unsafe fn i07f794f830b585fc(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add_r(a2, splat(2u32 as u32));
			v21 = clt_r(a3, v19);
			v22 = and_r(v1, v21);
			v23 = bic_r(v1, v22);
			v24 = any(&v23);
			if v24 {
				v30 = sub_r(a3, v19);
				v33 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-1))))));
				v34 = and_r(v30, splat(1));
				v36 = add_r(v33, mul_r(splat(4u32 as u32), v34));
				v39 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v23, v36), 1);
				v41 = ceq_r(v34, splat(1u32 as u32));
				v42 = bic_r(v23, v41);
				v43 = ceq_r(v39, splat(4294967295u32 as u32));
				v44 = and_r(v43, splat(1));
				v50 = bsl_r(v23, cne_r(bsl_r(v42, and_r(orr_r(v43, ceq_r(v39, splat(4294967294u32 as u32))), splat(1)), v44), R([vdupq_n_u32(0); 2])), splat(if true { u32::MAX } else { 0 }));
				v28 = v50;
				break 'b5;
			} else {
				v28 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v26 = i3027273073bcc40e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, a1, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `delta_runs_cap`, called.
pub(super) unsafe fn i07f9e1194247b0ac(cx: Cx, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v23: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v29: u64;
	let mut v33: bool;
	'b4: {
		v5 = k;
		v9 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u64 < a1)) {
			(v12, v13) = (0u64, a1);
			'l3: loop {
				'b7: {
					v17 = v12.wrapping_add(v13.wrapping_sub(v12).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
					v18 = iff00ac86af19c977(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v5, a0, v9, v17);
					if ((320u64.wrapping_add(v18.wrapping_sub(320u64)) <= a1)) {
						(v31, v32) = (v17, v13);
						break 'b7;
					} else {
						v29 = v17.wrapping_sub(1u64);
						(v31, v32) = (v12, v29);
						break 'b7;
					}
				}
				v33 = any(&v5);
				if v33 {
					if ((v31 < v32)) {
						(v12, v13) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return ((v23 as u32));
}

/// `probe_of`, called.
pub(super) unsafe fn i0824f5cbe8fd6156(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v19: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	'b3: {
		v0 = k;
		v6 = fla((cx.fp as u64).wrapping_add(6400), 352);
		v7 = fla((cx.fp as u64).wrapping_add(17664), 352);
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			i25e0703306cc5d00(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
			v15 = fla((cx.fp as u64).wrapping_add(57856), 352);
			cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(57856), &v0, 352);
			break 'b3;
		} else {
			i7727a0e11780b2b7(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, v8, a1);
			v19 = fla((cx.fp as u64).wrapping_add(57856), 352);
			cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(57856), &v0, 352);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v0, 352);
	v23 = fla((cx.fp as u64).wrapping_add(6700), 352);
	{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(6700)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6680), 352);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(6680)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(6664), 352);
	{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(6664)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(29184), 352);
	cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(6400), &v0, 352);
	return ;
}

/// `reach`, called.
pub(super) unsafe fn i083530d138557cc3(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words2(splat(v31 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

/// `state_end`, called.
pub(super) unsafe fn i0861cb9bf5454ead(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<2>;
	let mut v16: u32;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u32;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v16 = 0u32;
			break 'b3;
		} else {
			v9 = (cx.fp as u64).wrapping_add(5888);
			i602513e4216449a7(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, a0, a1);
			v11 = (cx.fp as u64).wrapping_add(17920);
			core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 80);
			v14 = (((v9.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

/// `layer_of`, called.
pub(super) unsafe fn i08b17944268d9a2c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	'b3: {
		v21 = k;
		v24 = R([vdupq_n_u32(0); 2]);
		v30 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla((cx.fp as u64).wrapping_add(6216), 80);
		v32 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words2(iota(0)); stj_u64(v21, v32, |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v35 = lda_u32(add64(v30, splat64(328u64 as u64)), v21);
		v37 = ceq_r(v35, splat(810440018u32 as u32));
		v38 = and_r(v21, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla((cx.fp as u64).wrapping_add(6208), 80);
			{ let i = words2(iota(0)); stj_u8(v38, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla((cx.fp as u64).wrapping_add(6144), 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla((cx.fp as u64).wrapping_add(6152), 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v47 = fla((cx.fp as u64).wrapping_add(6160), 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v49 = fla((cx.fp as u64).wrapping_add(6196), 80);
			v51 = lda_u32(add64(v30, splat64(64u64 as u64)), v38);
			v52 = ceq_r(v51, splat(809911634u32 as u32));
			v53 = v52;
			v54 = and_r(v38, v53);
			v56 = lda_u32(add64(v30, splat64(68u64 as u64)), v54);
			v59 = and_r(v52, cgt_r(v56, splat(0u32 as u32)));
			v60 = and_r(v38, v59);
			v61 = bic_r(v38, v59);
			v63 = lda_u32(add64(v30, splat64(72u64 as u64)), v60);
			{ let i = words2(iota(0)); stj_u32(v38, bsl_r(v61, splat(4294967295u32 as u32), v63), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v66 = fla((cx.fp as u64).wrapping_add(6188), 80);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(6196)) as *const u8, iota(0), 80);
			v68 = i2de47c5c397205be(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
			{ let i = words2(iota(0)); stj_u32(v38, v68, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v70 = fla((cx.fp as u64).wrapping_add(6192), 80);
			v71 = ld_u32(((cx.fp as u64).wrapping_add(6188)) as *const u8, iota(0), 80);
			v73 = lda_u32(add64(v30, splat64(336u64 as u64)), v38);
			v75 = lda_u32(add64(v30, splat64(332u64 as u64)), v38);
			v77 = clt_r(v73, v75);
			v78 = bic_r(v38, v77);
			{ let i = words2(iota(0)); stj_u32(v38, add_r(v71, bsl_r(v78, v75, v73)), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v82 = fla((cx.fp as u64).wrapping_add(6200), 80);
			v83 = add64(v30, splat64(344u64 as u64));
			v84 = lda_u32(v83, v38);
			{ let i = words2(iota(0)); stj_u32(v38, v84, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v86 = fla((cx.fp as u64).wrapping_add(6204), 80);
			v88 = lda_u32(add64(v30, splat64(348u64 as u64)), v38);
			{ let i = words2(iota(0)); stj_u32(v38, v88, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v90 = fla((cx.fp as u64).wrapping_add(6168), 80);
			{ let i = words2(iota(0)); stj_u64(v38, add64(v83, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v93 = fla((cx.fp as u64).wrapping_add(6176), 80);
			{ let i = words2(iota(0)); stj_u64(v38, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v95 = fla((cx.fp as u64).wrapping_add(6184), 80);
			{ let i = words2(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v97 = fla((cx.fp as u64).wrapping_add(8704), 80);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v38, 80);
			v101 = v38;
			break 'b3;
		} else {
			v101 = v24;
			break 'b3;
		}
	}
	v102 = bic_r(v21, v101);
	v103 = any(&v102);
	if v103 {
		v105 = fla((cx.fp as u64).wrapping_add(6208), 80);
		{ let i = words2(iota(0)); stj_u8(v102, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v107 = fla((cx.fp as u64).wrapping_add(6144), 80);
		v109 = lda_u64(add64(v30, splat64(336u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v109), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla((cx.fp as u64).wrapping_add(6152), 80);
		v115 = lda_u64(add64(v30, splat64(344u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v115), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v119 = fla((cx.fp as u64).wrapping_add(6160), 80);
		v121 = lda_u64(add64(v30, splat64(352u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v121), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v125 = fla((cx.fp as u64).wrapping_add(6188), 80);
		v126 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v128 = lda_u32(add64(v126, splat64(8u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v128, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v130 = fla((cx.fp as u64).wrapping_add(6184), 80);
		v132 = lda_u32(add64(v30, splat64(444u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v132, |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v134 = fla((cx.fp as u64).wrapping_add(6176), 80);
		v135 = ld_u32(((cx.fp as u64).wrapping_add(6184)) as *const u8, iota(0), 80);
		v136 = cne_r(v135, splat(0u32 as u32));
		v137 = v136;
		v138 = and_r(v102, v137);
		v139 = add64(v30, splat64(392u64 as u64));
		v140 = lda_u64(v139, v138);
		v143 = and_r(v136, ne64(v140, splat64(0u64 as u64)));
		v144 = and_r(v102, v143);
		v145 = bic_r(v102, v143);
		v146 = lda_u64(v139, v144);
		{ let i = words2(iota(0)); stj_u64(v102, bsl_w(v145, splat64(0u64 as u64), add64(v30, v146)), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v151 = fla((cx.fp as u64).wrapping_add(6192), 80);
		v152 = ib3e696f69c74ffe2(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
		{ let i = words2(iota(0)); stj_u32(v102, v152, |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v154 = fla((cx.fp as u64).wrapping_add(6196), 80);
		v155 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v157 = lda_u32(add64(v155, splat64(4u64 as u64)), v102);
		v160 = cne_r(and_r(v157, splat(64u32 as u32)), splat(0u32 as u32));
		v161 = and_r(v102, v160);
		v162 = bic_r(v102, v160);
		v163 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v165 = lda_u32(add64(v163, splat64(208u64 as u64)), v161);
		{ let i = words2(iota(0)); stj_u32(v102, bsl_r(v162, splat(4294967295u32 as u32), v165), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla((cx.fp as u64).wrapping_add(6200), 80);
		v169 = add64(v30, splat64(432u64 as u64));
		v170 = lda_u32(v169, v102);
		{ let i = words2(iota(0)); stj_u32(v102, v170, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla((cx.fp as u64).wrapping_add(6204), 80);
		v174 = lda_u32(add64(v30, splat64(436u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v174, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v176 = fla((cx.fp as u64).wrapping_add(6168), 80);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v169, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v179 = fla((cx.fp as u64).wrapping_add(8704), 80);
		cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v102, 80);
		return ;
	} else {
		return ;
	}
}

/// `rr_counted`, called.
pub(super) unsafe fn i08c4f15d1d2e9b43(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = i7dc72c3bf1ca7fb8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v16 = ceq_r(cne_r(and_r(v13, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
			v17 = v16;
			v18 = and_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				v25 = i7dc72c3bf1ca7fb8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1);
				v28 = bsl_r(v18, clt_r(and_r(v25, splat(65535u32 as u32)), splat(51u32 as u32)), v16);
				v23 = v28;
				break 'b5;
			} else {
				v23 = v16;
				break 'b5;
			}
		} else {
			v21 = i9fa45bd6a141822a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `clif_rel_get`, called.
pub(super) unsafe fn i08d9859378a255db(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<2>, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v11: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: u32;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v44: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v45: bool;
	let mut v58: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v98: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	'b5: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			'b8: {
				v24 = (a4 as u32);
				v28 = lda_u64(add64(a0, splat64(((a1.wrapping_add(144u32) as u64)) as u64)), v3);
				v32 = cne_r(and_r(ne64(v28, splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v33 = and_r(v3, v32);
				v34 = bic_r(v3, v32);
				v35 = any(&v33);
				if v35 {
					'b10: {
						v41 = bsl_r(v33, splat(a1 as u32), splat(0u32 as u32));
						if v35 {
							(v47, v48, v49, v50, v51, v52, v53, v54) = (v33, v41, splat64(0u64 as u64), splat(v11 as u32), splat(v11 as u32), splat(0u32 as u32), splat(0u32 as u32), v9);
							'l9: loop {
								'b17: {
									v58 = lda_u32(add64(a0, cat_w(add_r(v48, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
									v62 = lda_u64(add64(a0, cat_w(add_r(v48, splat(144u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
									v63 = bsl_w(v47, v62, v49);
									v65 = and_r(clt_r(a2, v58), splat(1));
									v72 = cne_r(and_r(and_r(v65, and_r(ne64(v63, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
									v73 = and_r(v47, v72);
									v74 = bic_r(v47, v72);
									v75 = any(&v73);
									if v75 {
										v85 = lda_u32(add64(a0, cat_w(add_r(v48, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
										v88 = cne_r(and_r(v85, splat(64u32 as u32)), splat(0u32 as u32));
										v89 = and_r(v73, v88);
										v90 = bic_r(v73, v88);
										v92 = bsl_r(v90, v48, bsl_r(v89, splat(v24 as u32), v50));
										v94 = add_r(v92, (lo::<2, 4>(v63)));
										v98 = lda_u64(add64(a0, cat_w(add_r(v48, splat(152u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
										v102 = lda_u32(add64(a0, cat_w(add_r(v48, splat(160u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
										v104 = and_r(ne64(v98, splat64(0u64 as u64)), splat(1));
										v108 = and_r(and_r(v104, and_r(clt_r(a2, v102), splat(1))), splat(0xff));
										v110 = add_r(v48, (lo::<2, 4>(v98)));
										v113 = cne_r(v108, splat((0i64 as i32) as u32));
										v114 = and_r(v73, v113);
										v115 = bic_r(v73, v113);
										v117 = bsl_r(v115, v94, bsl_r(v114, v110, v51));
										v118 = bsl_r(v73, v117, v48);
										(v121, v122, v123) = (v118, v92, v117);
										break 'b17;
									} else {
										(v121, v122, v123) = (v48, v50, v51);
										break 'b17;
									}
								}
								v124 = bsl_r(v74, v121, v52);
								v125 = bsl_r(v74, v58, v53);
								v126 = orr_r(v54, v74);
								v127 = bic_r(v47, v126);
								v128 = any(&v127);
								if v128 {
									(v47, v48, v49, v50, v51, v52, v53, v54) = (v127, v121, v63, v122, v123, v124, v125, v126);
									continue 'l9;
								} else {
									(v77, v78) = (v125, v124);
									break 'b10;
								}
							}
						} else {
							(v77, v78) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b10;
						}
					}
					if v35 {
						v132 = sub_r(a2, v77);
						v134 = i2f94043841dfe238(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v33, a0, add_r(v78, splat(40u32 as u32)), v132, a3);
						v135 = bsl_w(v33, v134, splat64(0u64 as u64));
						v44 = v135;
						break 'b8;
					} else {
						v44 = splat64(0u64 as u64);
						break 'b8;
					}
				} else {
					v44 = splat64(0u64 as u64);
					break 'b8;
				}
			}
			v45 = any(&v34);
			if v45 {
				v141 = lda_u32(add64(a0, splat64(((a1.wrapping_add(8u32) as u64)) as u64)), v34);
				v142 = sub_r(a2, v141);
				v144 = i2f94043841dfe238(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v34, a0, splat(a1.wrapping_add(40u32) as u32), v142, a3);
				v145 = bsl_w(v34, v144, v44);
				v39 = v145;
				break 'b5;
			} else {
				v39 = v44;
				break 'b5;
			}
		} else {
			v37 = ia1ec3ff80bfa16aa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `consolidate_rowsout`'s chunk of every lane.
pub(super) unsafe fn i08da244359e38ef8(cx: Cx) {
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
	i26d460af5a7d3b42(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_sketch_items`'s chunk of every lane.
pub(super) unsafe fn i08ee9e8fb7b88442(cx: Cx) {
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
	ib634740fdfac1f35(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_seeds`, called.
pub(super) unsafe fn i09604e20e3a09635(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32) -> u32 {
	let mut v10: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v51: bool;
	let mut v57: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u32;
	let mut v78: u32;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v99: u32;
	'b10: {
		'b5: {
			v10 = k;
			v21 = a2.wrapping_add(352u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((a4 != 3u32)) {
				if ((v22 != 0u32)) {
					v29 = (((a2.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
					if ((v29 != 0u32)) {
						v37 = 0u32;
						break 'b10;
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if ((a4 == 0u32)) {
			v40 = (((a0.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
			v42 = (((a1.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v44 = v40.wrapping_mul(((v42 as u32)));
			v37 = v44;
			break 'b10;
		} else {
			if ((a4 == 1u32)) {
				v49 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
				v37 = v49;
				break 'b10;
			} else {
				'b17: {
					v51 = (a4 == 2u32);
					if v51 {
						if ((v22 >= 2u32)) {
							v57 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v57 != 2u32)) {
								v62 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
								v37 = v62;
								break 'b10;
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
				if v51 {
					'b26: {
						v67 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
						v68 = (((v21 as u64)) as *const u32).read_unaligned();
						if ((v68 == 1u32)) {
							v74 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
							v77 = v74;
							break 'b26;
						} else {
							v77 = 0u32;
							break 'b26;
						}
					}
					v78 = v67.wrapping_sub(v77);
					v37 = v78;
					break 'b10;
				} else {
					'b29: {
						if ((a4 == 4u32)) {
							v81 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v81 == 0u32)) {
								v37 = 0u32;
								break 'b10;
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					}
					if ((v22 != 0u32)) {
						v90 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v92 = (((a3.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v93 = v90.wrapping_mul(v92);
						v37 = v93;
						break 'b10;
					} else {
						v96 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v98 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v99 = v96.wrapping_mul(v98);
						v37 = v99;
						break 'b10;
					}
				}
			}
		}
	}
	return v37;
}

