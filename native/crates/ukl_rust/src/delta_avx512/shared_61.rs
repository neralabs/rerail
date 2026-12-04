//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_gate_gate_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia28dee994704b323(cx: Cx) {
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
	ib2860d13266d6f98(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_counts`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2a3600b5cd87b57(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	'b3: {
		v1 = k;
		v15 = ideb6db68989383e7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a3), splat(0u32 as u32))));
			v29 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v18, v26), 1);
			v30 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, v29, a4);
			v31 = add_r(v30, splat(12u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v31), 1);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia304adfbad629812(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v49: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v180: R<2>;
	let mut v184: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v195: u32;
	let mut v196: u64;
	let mut v199: u64;
	let mut v200: bool;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v210: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v220: R<1>;
	v10 = k;
	v49 = 0u64;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64 + 7936);
	v62 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64 + 41984);
	{ let f = [(v64 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v62 as u64) as *mut u8, 176); }
	{ let f = [(v62 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v61 as u64) as *mut u8, 176); }
	v67 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v89 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(16u32) as u32), a28);
			v94 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v89, splat(v94 as u32));
			v96 = v95;
			v97 = bic_r(v10, v96);
			v98 = any(&v97);
			if v98 {
				'b8: {
					v101 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v102 = (v101 != 0u32);
					if v102 {
						v117 = splat(if v102 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v115 = bsl_r(v97, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
						v117 = v115;
						break 'b8;
					}
				}
				v118 = bsl_r(v97, v117, v95);
				v105 = v118;
				break 'b7;
			} else {
				v105 = v95;
				break 'b7;
			}
		}
		v106 = v105;
		v107 = and_r(v10, v106);
		v108 = bic_r(v10, v107);
		v109 = any(&v108);
		if v109 {
			v121 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v108, v61, v121);
			v124 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v108, v61, v124);
			v127 = (((v125.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v127 as u32), v89), splat(3u32 as u32))));
			v134 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v108, v131), 1);
			v135 = (((v78 as u64)) as *const u32).read_unaligned();
			v138 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
			v139 = and_r(v108, v138);
			v140 = orr_r(v107, v139);
			v141 = bic_r(v108, v140);
			v142 = any(&v141);
			if v142 {
				v145 = v75.wrapping_add(20u64);
				v146 = (((v145 as u64)) as *const u32).read_unaligned();
				v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v141, v61, v146);
				v148 = i8d37d02e8d83fdbe(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v141, splat64(v122 as u64), splat64(v147 as u64), splat64(v125 as u64), v89, v135, 5u32);
				v150 = ceq_r(v148, splat(4294967295u32 as u32));
				v151 = and_r(v141, v150);
				v152 = orr_r(v140, v151);
				v153 = bic_r(v141, v152);
				v154 = any(&v153);
				if v154 {
					'b17: {
						v157 = fla(cx.fp as u64 + 21248, 48);
						v158 = v75.wrapping_add(24u64);
						v159 = (((v158 as u64)) as *const u32).read_unaligned();
						v160 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v159);
						v162 = (((v75.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v162);
						v165 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v168 = fla(cx.fp as u64 + 22784, 48);
						v170 = splat(if ((v160 == v160)) { u32::MAX } else { 0 });
						v171 = bic_r(v153, v170);
						v173 = splat(if ((v163 == v163)) { u32::MAX } else { 0 });
						v174 = bic_r(v153, v173);
						v175 = orr_r(v171, v174);
						v176 = any(&v175);
						if v176 {
							ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v75, splat64(v160 as u64), splat64(v163 as u64), 8u32, v165, v167);
							v180 = fla(cx.fp as u64 + 28160, 48);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 28160), iota(0), 48), &v153, 48);
							break 'b17;
						} else {
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v75, v160, v163, 8u32, v165, v167);
							v184 = (cx.fp as u64 + 28160);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v184 as u64); 16], &v153, 48);
							break 'b17;
						}
					}
					'b20: {
						cpy(at((cx.fp as u64 + 21248), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v153, 48);
						v188 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, splat64(v122 as u64), splat64(v125 as u64), v89, v135);
						v189 = v188;
						v190 = and_r(v153, v189);
						v191 = bic_r(v153, v189);
						v192 = any(&v190);
						if v192 {
							v195 = (((v75.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v196 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v190, v61, v195);
							v199 = v196;
							break 'b20;
						} else {
							v199 = v49;
							break 'b20;
						}
					}
					'b23: {
						v200 = any(&v191);
						if v200 {
							v203 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v204 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v191, v61, v203);
							v205 = bsl_w(v191, splat64(v204 as u64), splat64(v199 as u64));
							v208 = v205;
							break 'b23;
						} else {
							v208 = splat64(v199 as u64);
							break 'b23;
						}
					}
					v210 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v211 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v210);
					v213 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v213);
					v215 = (((v145 as u64)) as *const u32).read_unaligned();
					v216 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v215);
					v217 = (((v158 as u64)) as *const u32).read_unaligned();
					v218 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v217);
					v220 = i4820d6c9af9e6472(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, splat64(v61 as u64), splat64(v122 as u64), splat64(v211 as u64), splat64(v214 as u64), splat64(v216 as u64), splat64(v218 as u64), v157, splat64(v125 as u64), v89, v148, 5u32, v208, and_r(v134, splat(268435455u32 as u32)));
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

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia325b0d3302c3ae0(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v15: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11, v12) = (v0, splat(a1 as u32), splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v13 = any(&v8);
			if v13 {
				v19 = cne_r(v9, splat(4294967295u32 as u32));
				v20 = and_r(v8, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla(cx.fp as u64 + 6400, 80);
					v25 = fla(cx.fp as u64 + 8960, 80);
					i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v20, a0, v9);
					v27 = fla(cx.fp as u64 + 20992, 80);
					cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v20, 80);
					cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 8960), iota(0), 80), &v20, 80);
					v30 = fla(cx.fp as u64 + 6444, 80);
					v31 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
					v33 = cge_r(a2, v31);
					v34 = and_r(v20, v33);
					v35 = fla(cx.fp as u64 + 6448, 80);
					v36 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
					v38 = clt_r(a2, v36);
					v39 = and_r(v34, v38);
					v40 = bic_r(v34, v38);
					v42 = bsl_r(v40, splat(4294967295u32 as u32), bsl_r(v39, v9, v10));
					v43 = bsl_r(v34, v42, v11);
					v44 = orr_r(v12, v34);
					v45 = bic_r(v20, v44);
					v46 = fla(cx.fp as u64 + 6452, 80);
					v47 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11, v12) = (v45, v48, v42, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v15 = bic_r(v0, v12);
		return bsl_r(v15, splat(4294967295u32 as u32), v11);
	}
}

/// `merge_sketch_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia356f4221f5f08de(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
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
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	'b5: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = (l64(a3)[first(&v3)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v3, 208);
					break 'b6;
				} else {
					i5021e769131be813(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v3)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v3, v49);
				v51 = any(&v50);
				if v51 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v43, v45);
					v54 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v47, v45);
					v58 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
			v62 = (((v41 as u64)) as *const u32).read_unaligned();
			v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v62 as u32));
			v64 = fla(cx.fp as u64 + 25600, 64);
			cpy(at((cx.fp as u64 + 25600), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
			v66 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
			v68 = lda_u32(add64(v66, splat64(8u64 as u64)), v3);
			v70 = cne_r(v68, splat(0u32 as u32));
			v71 = bic_r(v3, v70);
			v72 = any(&v71);
			if v72 {
				v74 = fla(cx.fp as u64 + 25600, 208);
				cpy(at((cx.fp as u64 + 25600), iota(0), 208), at((cx.fp as u64 + 7424), iota(0), 208), &v71, 208);
				v76 = fla(cx.fp as u64 + 25784, 208);
				v77 = ld_u64(((cx.fp as u64 + 25784)) as *const u8, iota(0), 208);
				v79 = lda_u32(add64(v77, splat64(0u64 as u64)), v71);
				v80 = bsl_r(v71, v79, splat(0u32 as u32));
				v29 = v80;
				break 'b5;
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = if973e47e808c08e0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `consolidate_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia395136ec4ebbc5e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `intern_hash_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3acc5dffcde70ad(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v32: u32;
	'b3: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v20 = (cx.fp as u64 + 7424);
			{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v20 as u64) as *mut u8, 32); }
			v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v24 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, splat(v23 as u32));
			v25 = (cx.fp as u64 + 7440);
			v26 = (((v25 as u64)) as *const u64).read_unaligned();
			v30 = lda_u32(add64(add64(v24, splat64(((v26 as u64)) as u64)), splat64(24u64 as u64)), v1);
			v34 = v30;
			break 'b3;
		} else {
			v32 = i91d7ada4b81e5101(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v34 = splat(v32 as u32);
			break 'b3;
		}
	}
	return v34;
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3dd1fc2a9619cf7(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = ibf34a3795458ab95(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i2789d23dda9da5e4(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `wave_head_settle_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia40689be7587464b(cx: Cx) {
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
	i09c0b3300783ca24(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia40d695ef8e57a18(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	'b4: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(488u64 as u64)), v2);
			v23 = lda_u32(add64(a0, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v2);
			v27 = lda_u32(add64(a0, cat_w(add_r(v23, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v28 = add_r(v23, splat(48u32 as u32));
			(v34, v35, v36) = (v2, splat(0u32 as u32), v28);
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(v35, a2);
					v42 = and_r(v39, clt_r(v35, v27));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v43);
						v55 = bsl_r(v43, add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v50)))), v36);
						if v44 {
							v59 = bsl_r(v43, add_r(v35, splat(1u32 as u32)), v35);
							(v34, v35, v36) = (v43, v59, v55);
							continue 'l3;
						} else {
							v32 = v55;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = i0b22a6ab8b08746c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `merge_encwords`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia41529af7391bab9(cx: Cx) {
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
	icc87bf8779ce395f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_single`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia44c81ad619781f1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v11: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v48: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	'b4: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v11 = 0i64;
		v20 = (l64(a0)[first(&v4)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v4, v22);
		v24 = (l64(a1)[first(&v4)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v4, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = i9dce82a83ad0ce6f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v4, a0, a2, a3, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47) = (v4, v31, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat64(v11 as u64), v9, splat(if v10 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v48 = any(&v37);
					if v48 {
						v57 = cne_r(v38, splat(4294967295u32 as u32));
						v58 = and_r(v37, v57);
						v59 = any(&v58);
						if v59 {
							'b14: {
								v62 = add64(a0, splat64(180u64 as u64));
								v63 = lda_u32(v62, v58);
								v64 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v58, a0, v63, v38, splat(2u32 as u32));
								v65 = bsl_w(v58, v64, v39);
								v66 = lda_u32(v62, v58);
								v67 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v58, a0, v66, v38, splat(3u32 as u32));
								v68 = bsl_w(v58, v67, v40);
								v69 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v41);
								v70 = lda_u32(v62, v58);
								v71 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v58, a0, v70, v38, splat(4u32 as u32));
								v73 = lda_u32(add64(a1, splat64(412u64 as u64)), v58);
								v75 = bsl_w(v58, cat_w(v73, R([vdupq_n_u32(0); 1])), v42);
								v77 = eq64(v71, v75);
								v78 = and_r(v58, v77);
								v79 = bic_r(v58, v78);
								v80 = bic_r(v79, v43);
								v81 = any(&v80);
								if v81 {
									v84 = lda_u32(v62, v80);
									v85 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v80, a0, v84, v38, splat(5u32 as u32));
									v86 = iddb57d3faac8fb1e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v80, a0, a2, a3, v65, v68);
									v87 = i84b340e7d997daa9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v80, a1, v85, v86);
									v89 = ceq_r(v87, splat(4294967295u32 as u32));
									v90 = and_r(v80, v89);
									v91 = bsl_r(v90, splat(if false { u32::MAX } else { 0 }), v44);
									v92 = orr_r(v43, v90);
									v93 = bic_r(v80, v78);
									v94 = bic_r(v93, v92);
									v95 = any(&v94);
									if v95 {
										v106 = i3bd4ca3cbab82883(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v94, a0, a2, a3, v65, v68, splat(0u32 as u32));
										v108 = ceq_r(v106, splat(4294967295u32 as u32));
										v109 = and_r(v94, v108);
										v110 = bsl_r(v109, splat(if false { u32::MAX } else { 0 }), v91);
										v111 = orr_r(v92, v109);
										v112 = bic_r(v94, v78);
										v113 = bic_r(v112, v111);
										v114 = any(&v113);
										if v114 {
											v117 = cat_w(v106, R([vdupq_n_u32(0); 1]));
											v118 = fla(cx.fp as u64 + 9472, 8);
											v119 = i40092f9c3665b6b8(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v113, a0, a2, v117, v118);
											v121 = cne_r(v119, splat(1u32 as u32));
											v122 = and_r(v113, v121);
											v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v110);
											v124 = orr_r(v111, v122);
											v125 = bic_r(v113, v78);
											v126 = bic_r(v125, v124);
											v127 = v45;
											v128 = and_r(v126, v127);
											v129 = ld64n((cx.fp as u64 + 9472) as u64);
											v132 = and_r(v45, ne64(v46, v129));
											v133 = and_r(v126, v132);
											v134 = bsl_r(v133, splat(if false { u32::MAX } else { 0 }), v123);
											v135 = orr_r(v124, v133);
											v136 = bic_r(v126, v78);
											v137 = bic_r(v136, v135);
											v138 = bsl_r(v137, splat(if true { u32::MAX } else { 0 }), v47);
											v139 = bsl_r(v137, splat(if true { u32::MAX } else { 0 }), v45);
											v140 = ld64n((cx.fp as u64 + 9472) as u64);
											v141 = bsl_w(v137, v140, v46);
											(v98, v99, v100, v101, v102) = (v135, v134, v139, v141, v138);
											break 'b14;
										} else {
											(v98, v99, v100, v101, v102) = (v111, v110, v45, v46, v47);
											break 'b14;
										}
									} else {
										(v98, v99, v100, v101, v102) = (v92, v91, v45, v46, v47);
										break 'b14;
									}
								} else {
									(v98, v99, v100, v101, v102) = (v43, v44, v45, v46, v47);
									break 'b14;
								}
							}
							v103 = bic_r(v58, v98);
							v104 = any(&v103);
							if v104 {
								v144 = i9dce82a83ad0ce6f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v103, a0, a2, a3, v69, v65, v68);
								v145 = bsl_r(v103, v144, v38);
								(v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47) = (v103, v145, v65, v68, v69, v75, v98, v99, v100, v101, v102);
								continue 'l3;
							} else {
								(v50, v51, v52) = (v98, v102, v99);
								break 'b9;
							}
						} else {
							(v50, v51, v52) = (v43, v47, v44);
							break 'b9;
						}
					} else {
						(v50, v51, v52) = (v43, v47, v44);
						break 'b9;
					}
				}
				v53 = bic_r(v4, v50);
				v54 = bsl_r(v53, v51, v52);
				v35 = v54;
				break 'b4;
			}
		} else {
			v33 = i25099862a60d3f2a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v20, v24, a2, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4685d04ded7ce06(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<1>;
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
	v25 = i4791899804c61859(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia474086ddcad27ba(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `phase_ixmarks`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia49d9af51fea62ca(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: u32;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v143: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v181: R<1>;
	let mut v183: R<2>;
	let mut v186: R<1>;
	let mut v191: R<1>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v201: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v202: R<1>;
	let mut v205: R<1>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v23 = (l64(a0)[first(&v3)] as u64);
	v25 = eq64(a0, splat64(v23 as u64));
	v26 = bic_r(v3, v25);
	v27 = (l64(a1)[first(&v3)] as u64);
	v29 = eq64(a1, splat64(v27 as u64));
	v30 = bic_r(v3, v29);
	v31 = orr_r(v26, v30);
	v32 = (l64(a2)[first(&v3)] as u64);
	v34 = eq64(a2, splat64(v32 as u64));
	v35 = bic_r(v3, v34);
	v36 = orr_r(v31, v35);
	v37 = any(&v36);
	if v37 {
		v39 = fla(cx.fp as u64 + 3584, 472);
		cpy(at((cx.fp as u64 + 3584), iota(0), 472), l64(a2), &v3, 472);
		v41 = fla(cx.fp as u64 + 3804, 472);
		v42 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
		v43 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(v42); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v44 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
		v45 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(v44); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v46 = ld_u32(((cx.fp as u64 + 3584)) as *const u8, iota(0), 472);
		v48 = cge_r(v43, v46);
		v49 = and_r(v3, v48);
		v50 = bic_r(v3, v49);
		v51 = any(&v50);
		if v51 {
			v55 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v50, a0, v39, v43);
			v56 = fla(cx.fp as u64 + 22272, 472);
			cpy(at((cx.fp as u64 + 22272), iota(0), 472), at((cx.fp as u64 + 3584), iota(0), 472), &v50, 472);
			v58 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v50, a0, v56, v43);
			v62 = lda_u32(add64(a0, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v50);
			v64 = cne_r(v62, splat(0u32 as u32));
			v65 = and_r(v50, v64);
			v66 = orr_r(v49, v65);
			v67 = bic_r(v50, v66);
			v68 = any(&v67);
			if v68 {
				v71 = lda_u64(a1, v67);
				v76 = lda_u32(add64(v71, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v67);
				v77 = lda_u64(a1, v67);
				v78 = add64(a1, splat64(20u64 as u64));
				v79 = lda_u32(v78, v67);
				v84 = lda_u64(add64(v77, cat_w(add_r(v79, mul_r(splat(8u32 as u32), v76)), R([vdupq_n_u32(0); 1]))), v67);
				v85 = add_r(v55, splat(32u32 as u32));
				v86 = (!3u32);
				v88 = cat_w(and_r(v85, splat(v86 as u32)), R([vdupq_n_u32(0); 1]));
				v91 = lda_u32(add64(a0, cat_w(v85, R([vdupq_n_u32(0); 1]))), v67);
				v95 = lo::<1, 2>(add64(v88, mul64(sx64(v91), splat64((4i64 as i64) as u64))));
				v96 = lo::<1, 2>(v84);
				v97 = fla(cx.fp as u64 + 3812, 472);
				v98 = ld_u32(((cx.fp as u64 + 3812)) as *const u8, iota(0), 472);
				v105 = lda_u32(add64(a0, cat_w(add_r(v95, mul_r(splat(4u32 as u32), and_r(v96, sub_r(v98, splat(1u32 as u32))))), R([vdupq_n_u32(0); 1]))), v67);
				v107 = lo::<1, 2>(shr64(v84, (32u64 as u32) % 64));
				v108 = (!1u32);
				v109 = and_r(v107, splat(v108 as u32));
				(v112, v113, v114, v115) = (v67, v45, v9, splat(v10 as u32));
				'l7: loop {
					v116 = any(&v112);
					if v116 {
						v118 = cgt_r(v113, v105);
						v122 = and_r(v118, cgt_r(add_r(v113, splat(8u32 as u32)), v45));
						v123 = and_r(v112, v122);
						v124 = any(&v123);
						if v124 {
							'b16: {
								v127 = lda_u64(a1, v123);
								v128 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
								v136 = lda_u32(add64(v127, cat_w(add_r(a3, mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v43, v128), v113), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v123);
								v137 = lda_u64(a1, v123);
								v138 = lda_u32(v78, v123);
								v143 = lda_u64(add64(v137, cat_w(add_r(v138, mul_r(splat(8u32 as u32), v136)), R([vdupq_n_u32(0); 1]))), v123);
								v148 = cne_r(and_r((lo::<1, 2>(shr64(v143, (32u64 as u32) % 64))), splat(v108 as u32)), v109);
								v149 = and_r(v123, v148);
								v150 = bic_r(v123, v114);
								v151 = bic_r(v150, v149);
								v152 = bic_r(v151, v66);
								v153 = any(&v152);
								if v153 {
									'b17: {
										v156 = add64(v39, splat64(232u64 as u64));
										v157 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
										v158 = bsl_r(v152, { let w0 = words1(v136); let w1 = words1(v157); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
										v159 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
										v160 = bsl_r(v152, { let w0 = words1(v76); let w1 = words1(v159); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
										v161 = add64(v39, splat64(56u64 as u64));
										v162 = cat_w(v43, R([vdupq_n_u32(0); 1]));
										v164 = add64(v161, mul64(v162, splat64(32u64 as u64)));
										v165 = add64(v39, splat64(16u64 as u64));
										v168 = lda_u32(add64(v165, mul64(v162, splat64(4u64 as u64))), v152);
										v169 = i32e023dca1be0bf0(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v152, v156, v158, v160, v164, v168);
										v170 = v169;
										v171 = and_r(v152, v170);
										v172 = any(&v171);
										if v172 {
											v181 = add_r(v55, splat(48u32 as u32));
											v183 = cat_w(and_r(v181, splat(v86 as u32)), R([vdupq_n_u32(0); 1]));
											v186 = lda_u32(add64(a0, cat_w(v181, R([vdupq_n_u32(0); 1]))), v171);
											v191 = bsl_r(v171, (lo::<1, 2>(add64(v183, mul64(sx64(v186), splat64((4i64 as i64) as u64))))), v115);
											v195 = add64(a0, cat_w(add_r(v191, mul_r(splat(4u32 as u32), v45)), R([vdupq_n_u32(0); 1])));
											v196 = lda_u32(v195, v171);
											sta_u32(v195, v171, orr_r(v196, splat(1u32 as u32)));
											v201 = v191;
											break 'b17;
										} else {
											v201 = v115;
											break 'b17;
										}
									}
									v202 = orr_r(v114, v152);
									(v175, v176) = (v202, v201);
									break 'b16;
								} else {
									(v175, v176) = (v114, v115);
									break 'b16;
								}
							}
							v177 = bic_r(v123, v175);
							v178 = bic_r(v177, v66);
							v179 = any(&v178);
							if v179 {
								v205 = bsl_r(v178, sub_r(v113, splat(1u32 as u32)), v113);
								(v112, v113, v114, v115) = (v178, v205, v175, v176);
								continue 'l7;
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
		i95d29d2a2d2635bf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v23, v27, v32, a3, a4);
		return ;
	}
}

/// `wave_join_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4d6aa88bffa364f(cx: Cx) {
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
	i77eabc8de6833719(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_encsum_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4f20c9b35165193(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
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
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i50f5e24a04d90fc3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
		i0c0150fd4eecd20e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia513921e7496dc5e(cx: Cx) {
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
	ie80c5ac4cafc072d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_digests_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5242986eef19fca(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = i076d20c0c3a974a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `enc_join`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia527db375ba25591(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v4: R<1>;
	let mut v15: u32;
	let mut v30: i64;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: i64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: R<2>;
	let mut v70: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v96: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v161: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: u64;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v213: R<2>;
	let mut v217: u64;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v221: R<2>;
	let mut v222: u64;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: u64;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v234: R<2>;
	let mut v238: u64;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v263: R<1>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v358: R<2>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v266: R<1>;
	v4 = k;
	v15 = 0u32;
	v30 = 0i64;
	v34 = (l64(a0)[first(&v4)] as u64);
	v36 = eq64(a0, splat64(v34 as u64));
	v37 = bic_r(v4, v36);
	v38 = (l64(a1)[first(&v4)] as u64);
	v40 = eq64(a1, splat64(v38 as u64));
	v41 = bic_r(v4, v40);
	v42 = orr_r(v37, v41);
	v43 = any(&v42);
	if v43 {
		v46 = lda_u64(add64(a0, splat64(240u64 as u64)), v4);
		v47 = fla(cx.fp as u64 + 12800, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v49 = fla(cx.fp as u64 + 12808, 88);
		v50 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v4, splat64(v50 as u64), |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v52 = fla(cx.fp as u64 + 12816, 88);
		v53 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v4, v53, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v55 = add64(v47, splat64(40u64 as u64));
		v56 = (cx.fp as u64 + 20992);
		(((v56 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v59 = (cx.fp as u64 + 21000);
		(((v59 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v61 = (cx.fp as u64 + 21504);
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v61 as u64) as *mut u8, 16); }
		v63 = (cx.fp as u64 + 15616);
		{ let f = [(v61 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v63 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), [(v63 as u64); 16], &v4, 16);
		v66 = add64(v47, splat64(56u64 as u64));
		(((v56 as u64)) as *mut u64).write_unaligned(0u64);
		(((v59 as u64)) as *mut i64).write_unaligned(v50);
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v61 as u64) as *mut u8, 16); }
		v70 = (cx.fp as u64 + 16128);
		{ let f = [(v61 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v70 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), [(v70 as u64); 16], &v4, 16);
		v73 = fla(cx.fp as u64 + 12872, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 12880, 88);
		{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v77 = fla(cx.fp as u64 + 12884, 88);
		v78 = add64(a1, splat64(20u64 as u64));
		v79 = lda_u32(v78, v4);
		{ let i = words1(iota(0)); stj_u32(v4, v79, |j| (((cx.fp as u64 + 12884)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		(v84, v85, v86, v87, v88, v89, v90, v91, v92, v93) = (v4, splat(0u32 as u32), splat(v15 as u32), splat(v15 as u32), splat64(v30 as u64), splat64(v30 as u64), splat64(v30 as u64), splat(v15 as u32), splat(v15 as u32), splat(if false { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v94 = any(&v84);
				if v94 {
					v104 = mul_r(v85, splat(128u32 as u32));
					v105 = lda_u32(v78, v84);
					v107 = clt_r(v104, v105);
					v108 = and_r(v84, v107);
					v109 = any(&v108);
					if v109 {
						'b13: {
							v113 = lda_u32(add64(a1, splat64(24u64 as u64)), v108);
							v115 = lda_u32(add64(a1, splat64(28u64 as u64)), v108);
							v117 = add_r(v113, mul_r(v85, v115));
							v118 = lda_u32(v78, v108);
							v119 = sub_r(v118, v104);
							v121 = clt_r(splat(128u32 as u32), v119);
							v122 = and_r(v108, v121);
							v123 = bic_r(v108, v121);
							v125 = bsl_r(v123, v119, bsl_r(v122, splat(128u32 as u32), v86));
							v126 = bsl_r(v108, v125, v87);
							v129 = lda_u64(add64(v46, cat_w(v117, R([vdupq_n_u32(0); 1]))), v108);
							v133 = lda_u64(add64(v46, cat_w(add_r(v117, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							v134 = fla(cx.fp as u64 + 18176, 16);
							v138 = lda_u64(add64(v46, cat_w(add_r(v117, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							{ let i = words1(iota(0)); stj_u64(v108, v138, |j| (((cx.fp as u64 + 18176)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v140 = fla(cx.fp as u64 + 18184, 16);
							v144 = lda_u64(add64(v46, cat_w(add_r(v117, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							{ let i = words1(iota(0)); stj_u64(v108, v144, |j| (((cx.fp as u64 + 18184)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v146 = fla(cx.fp as u64 + 18688, 16);
							v150 = lda_u64(add64(v46, cat_w(add_r(v117, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							{ let i = words1(iota(0)); stj_u64(v108, v150, |j| (((cx.fp as u64 + 18688)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v152 = fla(cx.fp as u64 + 18696, 16);
							v156 = lda_u64(add64(v46, cat_w(add_r(v117, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							{ let i = words1(iota(0)); stj_u64(v108, v156, |j| (((cx.fp as u64 + 18696)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v161 = lda_u32(add64(v46, cat_w(add_r(v117, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							v164 = add64(v46, cat_w(add_r(v117, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
							v165 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
							sta_u64(v164, v108, v165);
							v169 = add64(v46, cat_w(add_r(v117, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
							v170 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
							sta_u32(v169, v108, v170);
							v172 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
							v174 = lt64s(v129, v172);
							v175 = and_r(v108, v174);
							v176 = bic_r(v108, v174);
							v177 = bsl_w(v175, v129, v88);
							v178 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
							v179 = bsl_w(v176, v178, v177);
							{ let i = words1(iota(0)); stj_u64(v108, v179, |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v181 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
							v183 = lt64s(v181, v133);
							v184 = and_r(v108, v183);
							v185 = bic_r(v108, v183);
							v186 = bsl_w(v184, v133, v89);
							v187 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
							v188 = bsl_w(v185, v187, v186);
							{ let i = words1(iota(0)); stj_u64(v108, v188, |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v190 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
							v192 = lt64s(v190, v129);
							v193 = and_r(v108, v192);
							v194 = bic_r(v108, v192);
							v195 = bsl_w(v193, v129, v90);
							v196 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
							v197 = bsl_w(v194, v196, v195);
							{ let i = words1(iota(0)); stj_u64(v108, v197, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v199 = fla(cx.fp as u64 + 19456, 16);
							v200 = (l64(v55)[first(&v108)] as u64);
							v202 = eq64(v55, splat64(v200 as u64));
							v203 = bic_r(v108, v202);
							v204 = (l64(v134)[first(&v108)] as u64);
							v206 = eq64(v134, splat64(v204 as u64));
							v207 = bic_r(v108, v206);
							v208 = orr_r(v203, v207);
							v209 = any(&v208);
							if v209 {
								ic86306dd1ba6441f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v55, v134);
								v213 = fla(cx.fp as u64 + 22528, 16);
								cpy(at((cx.fp as u64 + 19456), iota(0), 16), at((cx.fp as u64 + 22528), iota(0), 16), &v108, 16);
								break 'b13;
							} else {
								i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v200, v204);
								v217 = (cx.fp as u64 + 22528);
								cpy(at((cx.fp as u64 + 19456), iota(0), 16), [(v217 as u64); 16], &v108, 16);
								break 'b13;
							}
						}
						'b19: {
							cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 19456), iota(0), 16), &v108, 16);
							v221 = fla(cx.fp as u64 + 19968, 16);
							v222 = (l64(v66)[first(&v108)] as u64);
							v224 = eq64(v66, splat64(v222 as u64));
							v225 = bic_r(v108, v224);
							v226 = (l64(v146)[first(&v108)] as u64);
							v228 = eq64(v146, splat64(v226 as u64));
							v229 = bic_r(v108, v228);
							v230 = orr_r(v225, v229);
							v231 = any(&v230);
							if v231 {
								i0f127fdee437cd2b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v66, v146);
								v234 = fla(cx.fp as u64 + 22528, 16);
								cpy(at((cx.fp as u64 + 19968), iota(0), 16), at((cx.fp as u64 + 22528), iota(0), 16), &v108, 16);
								break 'b19;
							} else {
								iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v222, v226);
								v238 = (cx.fp as u64 + 22528);
								cpy(at((cx.fp as u64 + 19968), iota(0), 16), [(v238 as u64); 16], &v108, 16);
								break 'b19;
							}
						}
						cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 19968), iota(0), 16), &v108, 16);
						v242 = and_r(v161, splat(65535u32 as u32));
						v243 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
						{ let i = words1(iota(0)); stj_u32(v108, add_r(v243, v242), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
						v246 = cat_w(v126, R([vdupq_n_u32(0); 1]));
						v247 = v133;
						v249 = sub64(v247, v129);
						v250 = { let w0 = l64(v249); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
						v252 = bsl_r(v108, (lo::<1, 2>(v250)), v91);
						v254 = bsl_r(v108, sub_r(splat(64u32 as u32), v252), v92);
						v256 = mul64(v246, cat_w(v254, R([vdupq_n_u32(0); 1])));
						v257 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
						{ let i = words1(iota(0)); stj_u64(v108, add64(v257, v256), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
						v263 = bsl_r(v108, orr_r(v93, cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v93);
						if v109 {
							v266 = bsl_r(v108, add_r(v85, splat(1u32 as u32)), v85);
							(v84, v85, v86, v87, v88, v89, v90, v91, v92, v93) = (v108, v266, v125, v126, v179, v188, v197, v252, v254, v263);
							continue 'l3;
						} else {
							v96 = v263;
							break 'b8;
						}
					} else {
						v96 = v93;
						break 'b8;
					}
				} else {
					v96 = v93;
					break 'b8;
				}
			}
			'b14: {
				v97 = fla(cx.fp as u64 + 12824, 88);
				v98 = lda_u32(v78, v4);
				v100 = ceq_r(v98, splat(0u32 as u32));
				v101 = bic_r(v4, v100);
				v102 = any(&v101);
				if v102 {
					v269 = iabab0df28a3e861b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v101, a0, a1, splat(0u32 as u32));
					v270 = bsl_w(v101, v269, splat64((0i64 as i64) as u64));
					v273 = v270;
					break 'b14;
				} else {
					v273 = splat64((0i64 as i64) as u64);
					break 'b14;
				}
			}
			'b20: {
				{ let i = words1(iota(0)); stj_u64(v4, v273, |j| (((cx.fp as u64 + 12824)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
				v275 = fla(cx.fp as u64 + 12832, 88);
				v276 = lda_u32(v78, v4);
				v278 = ceq_r(v276, splat(0u32 as u32));
				v279 = bic_r(v4, v278);
				v280 = any(&v279);
				if v280 {
					v282 = ld_u64(((cx.fp as u64 + 12824)) as *const u8, iota(0), 88);
					v283 = lda_u32(v78, v279);
					v285 = iabab0df28a3e861b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v279, a0, a1, sub_r(v283, splat(1u32 as u32)));
					v286 = lda_u32(v78, v279);
					v287 = i0e4750cc3f51e36b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v279, v282, v285, v286);
					v288 = bsl_w(v279, v287, splat64((0i64 as i64) as u64));
					v291 = v288;
					break 'b20;
				} else {
					v291 = splat64((0i64 as i64) as u64);
					break 'b20;
				}
			}
			{ let i = words1(iota(0)); stj_u64(v4, v291, |j| (((cx.fp as u64 + 12832)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
			v294 = add64(v46, cat_w(a2, R([vdupq_n_u32(0); 1])));
			v295 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
			sta_u64(v294, v4, v295);
			v299 = add64(v46, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
			v300 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
			sta_u64(v299, v4, v300);
			v304 = add64(v46, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
			v305 = fla(cx.fp as u64 + 12840, 88);
			v306 = ld_u64(((cx.fp as u64 + 12840)) as *const u8, iota(0), 88);
			sta_u64(v304, v4, v306);
			v310 = add64(v46, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
			v311 = fla(cx.fp as u64 + 12848, 88);
			v312 = ld_u64(((cx.fp as u64 + 12848)) as *const u8, iota(0), 88);
			sta_u64(v310, v4, v312);
			v316 = add64(v46, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
			v317 = fla(cx.fp as u64 + 12856, 88);
			v318 = ld_u64(((cx.fp as u64 + 12856)) as *const u8, iota(0), 88);
			sta_u64(v316, v4, v318);
			v322 = add64(v46, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
			v323 = fla(cx.fp as u64 + 12864, 88);
			v324 = ld_u64(((cx.fp as u64 + 12864)) as *const u8, iota(0), 88);
			sta_u64(v322, v4, v324);
			v328 = add64(v46, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
			v329 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
			sta_u64(v328, v4, v329);
			v333 = add64(v46, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
			v334 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
			sta_u32(v333, v4, v334);
			v338 = add64(v46, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
			v339 = ld_u32(((cx.fp as u64 + 12884)) as *const u8, iota(0), 88);
			sta_u32(v338, v4, v339);
			v343 = add64(v46, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 1])));
			v344 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
			sta_u64(v343, v4, v344);
			v348 = add64(v46, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 1])));
			v349 = ld_u64(((cx.fp as u64 + 12824)) as *const u8, iota(0), 88);
			sta_u64(v348, v4, v349);
			v353 = add64(v46, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 1])));
			v354 = ld_u64(((cx.fp as u64 + 12832)) as *const u8, iota(0), 88);
			sta_u64(v353, v4, v354);
			v358 = add64(v46, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 1])));
			v359 = v96;
			v360 = bic_r(v4, v359);
			sta_u32(v358, v4, bsl_r(v360, splat(0u32 as u32), splat(1u32 as u32)));
			return ;
		}
	} else {
		i5bba85ae48515a97(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v34, v38, a2);
		return ;
	}
}

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia55188c3e315bb6c(cx: Cx) {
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
	ifaf5c2df4510a860(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia56e0498bf2abfe2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = ib62932bac86c9449(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i1fa64e76d1457fbf(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `wv_xoutputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia576038df78dddfa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v169: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v108: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v36 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v5, a2), 1);
		v37 = ceq_r(v36, splat(1u32 as u32));
		v40 = orr_r(v37, ceq_r(v36, splat(2u32 as u32)));
		v41 = and_r(v5, v40);
		v42 = any(&v41);
		if v42 {
			v44 = i982ecd94d9b9e618(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v41, a0, a2, false, a3, a4);
			(v47, v48) = (v41, v44);
			break 'b3;
		} else {
			(v47, v48) = (v12, splat(v13 as u32));
			break 'b3;
		}
	}
	'b8: {
		v49 = bic_r(v5, v47);
		v50 = any(&v49);
		if v50 {
			'b9: {
				v53 = ceq_r(v36, splat(7u32 as u32));
				v54 = and_r(v49, v53);
				v55 = bic_r(v49, v53);
				v56 = any(&v54);
				if v56 {
					v61 = ia215b7113ffb2455(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v54, a0, a1, a2);
					v62 = v61;
					v63 = bic_r(v54, v62);
					v64 = bsl_r(v63, splat(0u32 as u32), splat(1u32 as u32));
					v67 = v64;
					break 'b9;
				} else {
					v67 = splat(v13 as u32);
					break 'b9;
				}
			}
			'b14: {
				v68 = any(&v55);
				if v68 {
					'b15: {
						v70 = ceq_r(v36, splat(4u32 as u32));
						v71 = v70;
						v72 = and_r(v55, v71);
						v73 = any(&v72);
						if v73 {
							v84 = add_r(a2, splat(12u32 as u32));
							v87 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v72, v84), 1);
							v91 = bsl_r(v72, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v70);
							v94 = v91;
							break 'b15;
						} else {
							v94 = v70;
							break 'b15;
						}
					}
					'b23: {
						v95 = v94;
						v96 = and_r(v55, v95);
						v97 = bic_r(v55, v95);
						v98 = any(&v96);
						if v98 {
							'b24: {
								v100 = i97a057aadaa51516(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v96, a0, a2, 0u32);
								v101 = ceq_r(v100, R([vdupq_n_u32(0); 1]));
								v102 = v101;
								v103 = and_r(v96, v102);
								v104 = any(&v103);
								if v104 {
									v110 = i97a057aadaa51516(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v103, a0, a2, 1u32);
									v112 = bsl_r(v103, ceq_r(v110, R([vdupq_n_u32(0); 1])), v101);
									v115 = v112;
									break 'b24;
								} else {
									v115 = v101;
									break 'b24;
								}
							}
							v116 = v115;
							v117 = bic_r(v96, v116);
							v119 = bsl_r(v96, bsl_r(v117, splat(0u32 as u32), splat(1u32 as u32)), v67);
							v107 = v119;
							break 'b23;
						} else {
							v107 = v67;
							break 'b23;
						}
					}
					v108 = any(&v97);
					if v108 {
						'b29: {
							v123 = orr_r(ceq_r(v36, splat(3u32 as u32)), v70);
							v124 = and_r(v97, v123);
							v125 = bic_r(v97, v123);
							v126 = any(&v124);
							if v126 {
								v129 = i0e03436edaab143c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v124, a0, a2, true, 0u64, 0u32);
								v130 = cgt_r(v129, splat(0u32 as u32));
								v131 = add_r(a2, splat(12u32 as u32));
								v134 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v124, v131), 1);
								v138 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
								v141 = cne_r(and_r(v130, splat(1)), v138);
								v142 = bic_r(v124, v141);
								v144 = bsl_r(v124, bsl_r(v142, splat(0u32 as u32), splat(1u32 as u32)), v107);
								v147 = v144;
								break 'b29;
							} else {
								v147 = v107;
								break 'b29;
							}
						}
						v148 = any(&v125);
						if v148 {
							v150 = add_r(a2, splat(12u32 as u32));
							v153 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v125, v150), 1);
							v154 = and_r(v153, splat(255u32 as u32));
							v156 = i4ba54637342c9d44(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v125, a0, add_r(a2, splat(32u32 as u32)));
							v158 = i4ba54637342c9d44(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v125, a0, add_r(a2, splat(48u32 as u32)));
							v159 = ie13c8f74e202566a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v125, v154, v156, v158);
							v160 = v159;
							v161 = bic_r(v125, v160);
							v163 = bsl_r(v125, bsl_r(v161, splat(0u32 as u32), splat(1u32 as u32)), v147);
							v76 = v163;
							break 'b14;
						} else {
							v76 = v147;
							break 'b14;
						}
					} else {
						v76 = v107;
						break 'b14;
					}
				} else {
					v76 = v67;
					break 'b14;
				}
			}
			'b20: {
				v77 = ceq_r(v76, splat(1u32 as u32));
				v80 = and_r(v77, splat(if ((a3 != 0u64)) { u32::MAX } else { 0 }));
				v81 = and_r(v49, v80);
				v82 = any(&v81);
				if v82 {
					i5e9b37a3da9abf3f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v81, v31, v33, a3, a4, (1i64 as i32), 4294967295u32, 0u32);
					break 'b20;
				} else {
					break 'b20;
				}
			}
			v169 = bsl_r(v49, v76, v48);
			v59 = v169;
			break 'b8;
		} else {
			v59 = v48;
			break 'b8;
		}
	}
	return v59;
}

/// `wave_seed_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia57ee4b6d1f8eab5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i54017bdb802c4c31(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

