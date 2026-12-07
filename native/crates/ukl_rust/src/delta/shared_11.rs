//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_xpasses_inner`, called.
pub(super) unsafe extern "C" fn i21c1726e25f473b4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v5: R<2>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v182: R<4>;
	let mut v225: u64;
	let mut v185: R<4>;
	let mut v187: R<2>;
	let mut v188: u32;
	let mut v192: bool;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v204: R<4>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(84480), v5[0], v5[1]);
	v58 = (fp as u64).wrapping_add(101376);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = i21caf6f2fed31640(cx, fp.wrapping_add(84480), v5[0], v5[1], a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v65 = i7ae4700ab417ae6a(cx, fp.wrapping_add(84480), v5[0], v5[1], v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v82 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 0u32);
			if v83 {
				v90 = v83;
				break 'b5;
			} else {
				v87 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v88 = (v87 != 0u32);
				v90 = v88;
				break 'b5;
			}
		}
		if v90 {
			return ;
		} else {
			v95 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v100 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v95, splat(v100 as u32));
			v103 = and_r(v5, v102);
			v104 = bic_r(v5, v103);
			v105 = any(&v104);
			if v105 {
				'b12: {
					v107 = fla((fp as u64).wrapping_add(19968), 216);
					v108 = fla((fp as u64).wrapping_add(26880), 216);
					id7704c0d3c522aa5(cx, fp.wrapping_add(84480), v104[0], v104[1], v55, v69, v72, false);
					v110 = fla((fp as u64).wrapping_add(104448), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(104448), &v104, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v104, 216);
					v114 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v115 = fla((fp as u64).wrapping_add(33792), 64);
					v116 = v69.wrapping_add(4u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					v118 = ie1a04c412fb097b9(cx, fp.wrapping_add(84480), v104[0], v104[1], v55, v117);
					v119 = fla((fp as u64).wrapping_add(35840), 64);
					i680594ae854a1e67(cx, fp.wrapping_add(84480), v104[0], v104[1], v118, v114[0], v114[1]);
					v121 = fla((fp as u64).wrapping_add(87552), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87552), &v104, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v104, 64);
					v125 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v127 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v129 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
					v130 = (((v116 as u64)) as *const u32).read_unaligned();
					v131 = ie1a04c412fb097b9(cx, fp.wrapping_add(84480), v104[0], v104[1], v55, v130);
					v132 = fla((fp as u64).wrapping_add(38144), 104);
					v134 = (((v69.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v135 = ie1a04c412fb097b9(cx, fp.wrapping_add(84480), v104[0], v104[1], v55, v134);
					v136 = fla((fp as u64).wrapping_add(84480), 64);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v104, 64);
					v138 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v140 = lda_u32_o(add64(v138, splat64(4u64 as u64)), v104);
					v141 = fla((fp as u64).wrapping_add(41472), 104);
					{ let c0: R<4> = splat64(v135 as u64); i466eaecbd5dba0d0(cx, fp.wrapping_add(84480), v104[0], v104[1], c0[0], c0[1], c0[2], c0[3], v107[0], v107[1], v107[2], v107[3], v140[0], v140[1]) };
					v143 = fla((fp as u64).wrapping_add(110592), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(110592), &v104, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v104, 104);
					v147 = ld_u64(((fp as u64).wrapping_add(41472).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v149 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v151 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v104, 64);
					v153 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v155 = lda_u32_o(add64(v153, splat64(0u64 as u64)), v104);
					v157 = lda_u32_o(add64(v125, splat64(24u64 as u64)), v104);
					v159 = clt_r(v157, v155);
					v160 = bic_r(v104, v159);
					v161 = bsl_r(v160, splat(0u32 as u32), v155);
					v163 = clt_r(v95, v161);
					v164 = and_r(v104, v163);
					v165 = bic_r(v104, v163);
					v166 = any(&v164);
					if v166 {
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v164, 64);
						v170 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v171 = fla((fp as u64).wrapping_add(84504), 64);
						v172 = ld_u32(((fp as u64).wrapping_add(84504)) as *const u8, iota(0), 64);
						v173 = fla((fp as u64).wrapping_add(84524), 64);
						v174 = ld_u32(((fp as u64).wrapping_add(84524)) as *const u8, iota(0), 64);
						v175 = fla((fp as u64).wrapping_add(87040), 4);
						{ let v: R<4> = v170; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v164, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v164, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v172; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v164, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v174; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v164, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v182 = fla((fp as u64).wrapping_add(45056), 4);
						v225 = (fp as u64).wrapping_add(45056);
						cpyw((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(87040), &v164, 16);
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v164, 64);
						v185 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v187 = lda_u32_o(add64(v185, splat64(0u64 as u64)), v164);
						v188 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v164) as u64 * 64)) as *const u32).read_unaligned();
						ic346f7dfc8c4cafa(cx, fp.wrapping_add(84480), v164[0], v164[1], v225, v125[0], v125[1], v125[2], v125[3], 24u32, v125[0], v125[1], v125[2], v125[3], v188, v129[0], v129[1], v187[0], v187[1], v95[0], v95[1]);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v192 = any(&v165);
				if v192 {
					v194 = fla((fp as u64).wrapping_add(54784), 480);
					{ let c0: R<4> = splat64(v131 as u64); i3d64503c4d881625(cx, fp.wrapping_add(84480), v165[0], v165[1], v107[0], v107[1], v107[2], v107[3], c0[0], c0[1], c0[2], c0[3]) };
					v196 = fla((fp as u64).wrapping_add(121856), 480);
					cpyb((fp as u64).wrapping_add(54784), (fp as u64).wrapping_add(121856), &v165, 480);
					v198 = fla((fp as u64).wrapping_add(45568), 288);
					{ let c0: R<4> = splat64(v131 as u64); ic9121f2a90b078c8(cx, fp.wrapping_add(84480), v165[0], v165[1], v132[0], v132[1], v132[2], v132[3], v194[0], v194[1], v194[2], v194[3], c0[0], c0[1], c0[2], c0[3]) };
					v200 = fla((fp as u64).wrapping_add(112640), 288);
					cpyb((fp as u64).wrapping_add(45568), (fp as u64).wrapping_add(112640), &v165, 288);
					v202 = fla((fp as u64).wrapping_add(70144), 216);
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(84480), v165[0], v165[1], v107[0], v107[1], v107[2], v107[3]);
					v204 = fla((fp as u64).wrapping_add(100352), 216);
					cpyb((fp as u64).wrapping_add(70144), (fp as u64).wrapping_add(100352), &v165, 216);
					v206 = ld_u32(((fp as u64).wrapping_add(70144)) as *const u8, iota(0), 216);
					v207 = fla((fp as u64).wrapping_add(77056), 216);
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(84480), v165[0], v165[1], v107[0], v107[1], v107[2], v107[3]);
					cpyb((fp as u64).wrapping_add(77056), (fp as u64).wrapping_add(100352), &v165, 216);
					v211 = ld_u32(((fp as u64).wrapping_add(77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v212 = add_r(v206, v211);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v165, 64);
					v214 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v216 = lda_u32_o(add64(v214, splat64(4u64 as u64)), v165);
					v217 = mul_r(v212, v216);
					{ let c0: R<2> = sub_r(v95, v161); i3fe5fd2d972ebdc1(cx, fp.wrapping_add(84480), v165[0], v165[1], v198[0], v198[1], v198[2], v198[3], v125[0], v125[1], v125[2], v125[3], 32u32, v147[0], v147[1], v147[2], v147[3], v149[0], v149[1], v151[0], v151[1], v217[0], v217[1], c0[0], c0[1]) };
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `delta_instance`, called.
pub(super) unsafe extern "C" fn i21caf6f2fed31640(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v23: u64;
	let mut v28: u64;
	let mut v32: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v52: u32;
	'b3: {
		v4 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v23 = a0.wrapping_add((((v15.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
		v28 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
		v32 = (((v28.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 >= v32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v37 = (((v28.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v37 <= a2)) {
				v42 = 0u32;
				'l6: loop {
					v43 = v42.wrapping_add(1u32);
					v44 = any(&v4);
					if v44 {
						v52 = (((v28.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						if ((v52 <= a2)) {
							v42 = v43;
							continue 'l6;
						} else {
							v40 = v43;
							break 'b3;
						}
					} else {
						v40 = v43;
						break 'b3;
					}
				}
			} else {
				v40 = 0u32;
				break 'b3;
			}
		}
	}
	return v40;
}

/// `wv_cell`, called.
pub(super) unsafe extern "C" fn i21e219ee5b1e4b25(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v2: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: i64;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v184: R<4>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: i64;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v224: R<4>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v236: u64;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v259: R<4>;
	let mut v291: u64;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v265: R<4>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v278: u64;
	let mut v280: R<2>;
	let mut v285: R<2>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v273: R<2>;
	let mut v275: R<4>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v37 = ceq_r(a3, splat(6u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v45 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v47 = ceq_r(a5, splat(1u32 as u32));
					v48 = bic_r(v38, v47);
					v49 = bsl_r(v48, splat(324u32 as u32), splat(320u32 as u32));
					v52 = ldg_u32_o((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v38, v49), 1);
					v54 = bsl_w(v38, cat_w(v52, R([vdupq_n_u32(0); 2])), a2);
					v55 = orr_r(v32, v38);
					(v58, v59) = (v55, v54);
					break 'b6;
				} else {
					(v58, v59) = (v32, a2);
					break 'b6;
				}
			}
			v60 = bic_r(v33, v58);
			v61 = any(&v60);
			if v61 {
				'b11: {
					v63 = cle_r(a3, splat(1u32 as u32));
					v64 = ceq_r(a5, splat(2u32 as u32));
					v66 = and_r(v63, v64);
					v67 = and_r(v60, v66);
					v68 = any(&v67);
					if v68 {
						v71 = i6da572ae8aebd7b2(cx, fp.wrapping_add(3584), v67[0], v67[1], a1, a4[0], a4[1]);
						v74 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v71, splat(65535u32 as u32))));
						v77 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v74), 1);
						v79 = bsl_w(v67, cat_w(v77, R([vdupq_n_u32(0); 2])), v59);
						v80 = orr_r(v58, v67);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v58, v59);
						break 'b11;
					}
				}
				v85 = bic_r(v60, v83);
				v86 = any(&v85);
				if v86 {
					'b16: {
						v88 = ceq_r(a3, splat(0u32 as u32));
						v89 = ceq_r(a5, splat(3u32 as u32));
						v91 = and_r(v88, v89);
						v92 = and_r(v85, v91);
						v93 = any(&v92);
						if v93 {
							v96 = a1.wrapping_add(8u64);
							v97 = (((v96 as u64)) as *const u64).read_unaligned();
							v98 = a1.wrapping_add(40u64);
							v99 = (((v96 as u64)) as *const u64).read_unaligned();
							v100 = i56ec56eaaf3505de(cx, fp.wrapping_add(2560), v92[0], v92[1], v97, v98, v99, a4[0], a4[1]);
							v102 = bsl_w(v92, cat_w(v100, R([vdupq_n_u32(0); 2])), v84);
							v103 = orr_r(v83, v92);
							(v106, v107) = (v103, v102);
							break 'b16;
						} else {
							(v106, v107) = (v83, v84);
							break 'b16;
						}
					}
					v108 = bic_r(v85, v106);
					v109 = any(&v108);
					if v109 {
						'b21: {
							v113 = and_r(v88, ceq_r(a5, splat(4u32 as u32)));
							v114 = and_r(v108, v113);
							v115 = any(&v114);
							if v115 {
								v118 = a1.wrapping_add(8u64);
								v119 = (((v118 as u64)) as *const u64).read_unaligned();
								v120 = a1.wrapping_add(40u64);
								v121 = (((v118 as u64)) as *const u64).read_unaligned();
								v122 = i9ae3e67238250ad7(cx, fp.wrapping_add(2560), v114[0], v114[1], v119, v120, v121, a4[0], a4[1]);
								v124 = bsl_w(v114, cat_w(v122, R([vdupq_n_u32(0); 2])), v107);
								v125 = orr_r(v106, v114);
								(v128, v129) = (v125, v124);
								break 'b21;
							} else {
								(v128, v129) = (v106, v107);
								break 'b21;
							}
						}
						v130 = bic_r(v108, v128);
						v131 = any(&v130);
						if v131 {
							'b26: {
								v133 = ceq_r(a3, splat(2u32 as u32));
								v134 = ceq_r(a3, splat(3u32 as u32));
								v135 = orr_r(v133, v134);
								v138 = and_r(v135, ceq_r(a5, splat(1u32 as u32)));
								v139 = and_r(v130, v138);
								v140 = any(&v139);
								if v140 {
									v143 = a1.wrapping_add(8u64);
									v144 = (((v143 as u64)) as *const u64).read_unaligned();
									v145 = a1.wrapping_add(40u64);
									v146 = (((v143 as u64)) as *const u64).read_unaligned();
									v147 = i30865a85721b7c1e(cx, fp.wrapping_add(4096), v139[0], v139[1], v144, v145, v146, a4[0], a4[1]);
									v149 = ceq_r(v147, splat(4294967295u32 as u32));
									v150 = bic_r(v139, v149);
									v151 = bsl_r(v150, v147, splat(4294967295u32 as u32));
									v153 = ceq_r(v151, splat(4294967295u32 as u32));
									v154 = bic_r(v139, v153);
									v155 = ((-1i64 as i32) as i64);
									v158 = bsl_w(v139, bsl_w(v154, cat_w(v151, R([vdupq_n_u32(0); 2])), splat64(v155 as u64)), v129);
									v159 = orr_r(v128, v139);
									(v162, v163) = (v159, v158);
									break 'b26;
								} else {
									(v162, v163) = (v128, v129);
									break 'b26;
								}
							}
							v164 = bic_r(v130, v162);
							v165 = any(&v164);
							if v165 {
								'b31: {
									v168 = and_r(v133, v64);
									v169 = and_r(v164, v168);
									v170 = any(&v169);
									if v170 {
										v173 = i6da572ae8aebd7b2(cx, fp.wrapping_add(3584), v169[0], v169[1], a1, a4[0], a4[1]);
										v179 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v173, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }))));
										v182 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v169, v179), 1);
										v184 = bsl_w(v169, cat_w(v182, R([vdupq_n_u32(0); 2])), v163);
										v185 = orr_r(v162, v169);
										(v188, v189) = (v185, v184);
										break 'b31;
									} else {
										(v188, v189) = (v162, v163);
										break 'b31;
									}
								}
								v190 = bic_r(v164, v188);
								v191 = any(&v190);
								if v191 {
									'b38: {
										v194 = and_r(v134, v89);
										v195 = and_r(v190, v194);
										v196 = any(&v195);
										if v196 {
											'b39: {
												v199 = a1.wrapping_add(8u64);
												v200 = (((v199 as u64)) as *const u64).read_unaligned();
												v201 = a1.wrapping_add(40u64);
												v202 = (((v199 as u64)) as *const u64).read_unaligned();
												v203 = i30865a85721b7c1e(cx, fp.wrapping_add(4096), v195[0], v195[1], v200, v201, v202, a4[0], a4[1]);
												v205 = ceq_r(v203, splat(4294967295u32 as u32));
												v206 = bic_r(v195, v205);
												v207 = bsl_r(v206, v203, splat(4294967295u32 as u32));
												v209 = ceq_r(v207, splat(4294967295u32 as u32));
												v210 = bic_r(v195, v209);
												v211 = ((-1i64 as i32) as i64);
												v212 = any(&v210);
												if v212 {
													v220 = i0d24f5aee671fdd7(cx, fp.wrapping_add(2560), v210[0], v210[1], a1, v207[0], v207[1], a4[0], a4[1]);
													v221 = bsl_w(v210, v220, splat64(v211 as u64));
													v224 = v221;
													break 'b39;
												} else {
													v224 = splat64(v211 as u64);
													break 'b39;
												}
											}
											v225 = bsl_w(v195, v224, v189);
											v226 = orr_r(v188, v195);
											(v215, v216) = (v226, v225);
											break 'b38;
										} else {
											(v215, v216) = (v188, v189);
											break 'b38;
										}
									}
									v217 = bic_r(v190, v215);
									v218 = any(&v217);
									if v218 {
										'b44: {
											v230 = and_r(ceq_r(a3, splat(4u32 as u32)), v64);
											v231 = and_r(v217, v230);
											v232 = any(&v231);
											if v232 {
												v236 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
												v238 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
												v241 = ldg_u32_o((0u64.wrapping_add((v236 as u64))) as *const u8, ix_on(v231, v238), 1);
												v243 = bsl_w(v231, cat_w(v241, R([vdupq_n_u32(0); 2])), v216);
												v244 = orr_r(v215, v231);
												(v247, v248) = (v244, v243);
												break 'b44;
											} else {
												(v247, v248) = (v215, v216);
												break 'b44;
											}
										}
										v249 = bic_r(v217, v247);
										v250 = any(&v249);
										if v250 {
											'b51: {
												v254 = and_r(ceq_r(a3, splat(5u32 as u32)), v64);
												v255 = and_r(v249, v254);
												v256 = any(&v255);
												if v256 {
													v259 = fla((fp as u64).wrapping_add(1536), 4);
													v291 = (fp as u64).wrapping_add(1536);
													{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v255, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v255, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
													v261 = { let c0: R<4> = splat64(a1 as u64); i6f58b8870579d607(cx, fp.wrapping_add(2560), v255[0], v255[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v291) };
													v262 = v261;
													v263 = and_r(v255, v262);
													v264 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													v265 = bsl_w(v263, v264, v248);
													v266 = orr_r(v247, v263);
													v267 = bic_r(v255, v266);
													v268 = any(&v267);
													if v268 {
														v278 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
														v280 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
														v285 = ldg_u32_o((0u64.wrapping_add(4u64).wrapping_add((v278 as u64))) as *const u8, ix_on(v267, v280), 1);
														v287 = bsl_w(v267, cat_w(v285, R([vdupq_n_u32(0); 2])), v265);
														v288 = orr_r(v266, v267);
														(v271, v272) = (v288, v287);
														break 'b51;
													} else {
														(v271, v272) = (v266, v265);
														break 'b51;
													}
												} else {
													(v271, v272) = (v247, v248);
													break 'b51;
												}
											}
											v273 = bic_r(v249, v271);
											v275 = bsl_w(v273, cat_w(a4, R([vdupq_n_u32(0); 2])), v272);
											v42 = v275;
											break 'b5;
										} else {
											v42 = v248;
											break 'b5;
										}
									} else {
										v42 = v216;
										break 'b5;
									}
								} else {
									v42 = v189;
									break 'b5;
								}
							} else {
								v42 = v163;
								break 'b5;
							}
						} else {
							v42 = v129;
							break 'b5;
						}
					} else {
						v42 = v107;
						break 'b5;
					}
				} else {
					v42 = v84;
					break 'b5;
				}
			} else {
				v42 = v59;
				break 'b5;
			}
		} else {
			v42 = a2;
			break 'b5;
		}
	}
	return v42;
}

/// `own_get`, called.
pub(super) unsafe extern "C" fn i21e74e2fdc8ad262(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: i64;
	let mut v33: i64;
	let mut v30: u64;
	let mut v31: i64;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = ia9ccee2c277ec0c2(cx, fp.wrapping_add(9216), v0[0], v0[1], v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i4ba71533935a250c(cx, fp.wrapping_add(10752), v0[0], v0[1], v17, v19.wrapping_add(40u32), a1, a2);
			v31 = (v30 as i64);
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `rel_claim_rows`, called.
pub(super) unsafe extern "C" fn i22a24c94917bde08(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v25: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v95: bool;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v141: u32;
	let mut v167: R<2>;
	v4 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v25 = false;
	v26 = add_r(a3, splat(40u32 as u32));
	v27 = add_r(v26, splat(8u32 as u32));
	v30 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v27), 1);
	v31 = add_r(v26, splat(20u32 as u32));
	v34 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v31), 1);
	v35 = add_r(v26, splat(24u32 as u32));
	v38 = cat_w(and_r(v35, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v41 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
	v45 = lo::<2, 4>(add64(v38, mul64(sx64(v41), splat64((8i64 as i64) as u64))));
	v46 = add_r(v26, splat(12u32 as u32));
	v48 = add64(splat64(a0 as u64), cat_w(v46, R([vdupq_n_u32(0); 2])));
	v49 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v46), 1);
	(v51, v52, v53, v54) = (v4, v49, splat(if v25 { u32::MAX } else { 0 }), v14);
	'l1: loop {
		'b6: {
			v55 = any(&v51);
			if v55 {
				v62 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v52.0[r], vdupq_n_s32(-2)); r += 1; } R(_o) };
				v65 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v62, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64));
				v66 = cat_w(v30, R([vdupq_n_u32(0); 2]));
				v67 = shlv64(v65, and_r(lo::<2, 4>(v66), splat(63)));
				v69 = cat_w(and_r(v52, splat(3)), R([vdupq_n_u32(0); 2]));
				v75 = add64(v67, mul64(v69, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v30, v62), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))));
				v78 = lt64(v75, splat64(((a4 as u64)) as u64));
				v79 = and_r(v51, v78);
				v80 = any(&v79);
				if v80 {
					v88 = lo::<2, 4>(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v30, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v52.0[r], vdupq_n_s32(-2)); r += 1; } R(_o) })), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
					(v91, v92, v93, v94) = (v79, 0u32, v53, v54);
					'l7: loop {
						'b15: {
							v95 = any(&v91);
							if v95 {
								v103 = clt_r(splat(v92 as u32), v34);
								v104 = and_r(v91, v103);
								v105 = any(&v104);
								if v105 {
									'b20: {
										v108 = v92.wrapping_mul(776u32);
										v109 = add_r(v45, splat(v108 as u32));
										v110 = add_r(v109, splat(0u32 as u32));
										v113 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v104, v110), 1);
										v114 = mul_r(v88, v113);
										v116 = cge_r(v114, splat(16384u32 as u32));
										v117 = bic_r(v104, v116);
										v119 = { let c0: R<2> = bsl_r(v117, splat(64u32 as u32), splat(16384u32 as u32)); i79e588263760a752(cx, fp.wrapping_add(4608), v104[0], v104[1], a1, a2, v114[0], v114[1], c0[0], c0[1]) };
										v121 = ceq_r(v119, splat(4294967295u32 as u32));
										v122 = and_r(v104, v121);
										v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v93);
										v124 = orr_r(v94, v122);
										v125 = bic_r(v104, v124);
										v126 = any(&v125);
										if v126 {
											v129 = add_r(v109, splat(8u32 as u32));
											v131 = add_r(v129, mul_r(splat(8u32 as u32), v52));
											v133 = add64(splat64(a0 as u64), cat_w(v131, R([vdupq_n_u32(0); 2])));
											v134 = cat_w(v119, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v131); stj_u64(v125, sub64(v134, cat_w(v109, R([vdupq_n_u32(0); 2]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v126 {
										v141 = v92.wrapping_add(1u32);
										(v91, v92, v93, v94) = (v125, v141, v123, v124);
										continue 'l7;
									} else {
										(v97, v98) = (v124, v123);
										break 'b15;
									}
								} else {
									(v97, v98) = (v94, v93);
									break 'b15;
								}
							} else {
								(v97, v98) = (v94, v93);
								break 'b15;
							}
						}
						'b21: {
							v99 = bic_r(v79, v97);
							v100 = any(&v99);
							if v100 {
								v144 = add_r(v52, splat(1u32 as u32));
								{ let i = words2(v46); stj_u32(v99, v144, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v146 = add_r(v26, splat(4u32 as u32));
								v148 = add64(splat64(a0 as u64), cat_w(v146, R([vdupq_n_u32(0); 2])));
								v149 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v144.0[r], vdupq_n_s32(-2)); r += 1; } R(_o) };
								v153 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v149, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<2, 4>(v66), splat(63)));
								v155 = cat_w(and_r(v144, splat(3)), R([vdupq_n_u32(0); 2]));
								{ let i = words2(v146); stj_u32(v99, (lo::<2, 4>(add64(v153, mul64(v155, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v30, v149), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))))))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b21;
							} else {
								break 'b21;
							}
						}
						if v100 {
							v167 = add_r(v52, splat(1u32 as u32));
							(v51, v52, v53, v54) = (v99, v167, v98, v97);
							continue 'l1;
						} else {
							(v57, v58) = (v97, v98);
							break 'b6;
						}
					}
				} else {
					(v57, v58) = (v54, v53);
					break 'b6;
				}
			} else {
				(v57, v58) = (v54, v53);
				break 'b6;
			}
		}
		'b12: {
			v59 = bic_r(v4, v57);
			v60 = any(&v59);
			if v60 {
				v170 = add_r(v26, splat(0u32 as u32));
				v172 = add64(splat64(a0 as u64), cat_w(v170, R([vdupq_n_u32(0); 2])));
				v173 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v59, v170), 1);
				{ let i = words2(v170); stj_u32(v59, add_r(v173, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v176 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
				v179 = v176;
				break 'b12;
			} else {
				v179 = v58;
				break 'b12;
			}
		}
		return v179;
	}
}

/// `merge_rowsout_items`'s chunk of every lane.
pub(super) unsafe fn i22a79c7bdf3d3099(cx: Cx) {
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
	ia68691c72f6c376e(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wave_filter_write_items`'s chunk of every lane.
pub(super) unsafe fn i22b549c0ef05707c(cx: Cx) {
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
	i78c409d3194fcf1b(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `rr_view`, called.
pub(super) unsafe extern "C" fn i22c0f9e27b90a8d2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v24: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v78: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u64;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u8;
	let mut v91: u32;
	let mut v93: u8;
	let mut v94: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v100: u8;
	let mut v103: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v148: u32;
	let mut v168: u8;
	let mut v169: u32;
	let mut v173: u32;
	let mut v150: u64;
	let mut v199: u32;
	let mut v154: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: u32;
	let mut v207: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v161: u32;
	let mut v137: u32;
	let mut v211: u64;
	let mut v216: u32;
	let mut v138: u64;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v226: u32;
	let mut v236: u32;
	let mut v239: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v224: u32;
	v24 = k;
	v48 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v50 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v55 = any(&v24);
			if v55 {
				v78 = v50.wrapping_add(1u32);
				if v55 {
					if ((v78 < 34u32)) {
						v50 = v78;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b29: {
			'b13: {
				v57 = a2.wrapping_add(4u64);
				v59 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v57 as u64)) as *mut u32).write_unaligned(v59);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v65 = a2.wrapping_add(92u64);
				v67 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v65 as u64)) as *mut u32).write_unaligned(v67);
				v69 = a2.wrapping_add(100u64);
				v71 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v69 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
				v75 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v75 == 1414548820u32)) {
					v106 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v106 == 927092801u32)) {
						'b17: {
							v110 = a0.wrapping_add(60u64);
							v111 = (((v110 as u64)) as *const u32).read_unaligned();
							v112 = (v111 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v115 = a2.wrapping_add(20u64);
							v117 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v115 as u64)) as *mut u32).write_unaligned(v117);
							v119 = a2.wrapping_add(24u64);
							v121 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v119 as u64)) as *mut u32).write_unaligned(v121);
							v123 = a2.wrapping_add(28u64);
							v125 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v123 as u64)) as *mut u32).write_unaligned(v125);
							v127 = a2.wrapping_add(32u64);
							v128 = (((v110 as u64)) as *const u32).read_unaligned();
							(((v127 as u64)) as *mut u32).write_unaligned(v128);
							v130 = a2.wrapping_add(36u64);
							v132 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v130 as u64)) as *mut u32).write_unaligned(v132);
							v134 = a2.wrapping_add(40u64);
							if v112 {
								v148 = 12u32;
								break 'b17;
							} else {
								v148 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v134 as u64)) as *mut u32).write_unaligned(v148);
							v150 = a2.wrapping_add(44u64);
							if v112 {
								v154 = 2863311531u32;
								break 'b25;
							} else {
								v154 = 2290649225u32;
								break 'b25;
							}
						}
						(((v150 as u64)) as *mut u32).write_unaligned(v154);
						v156 = a2.wrapping_add(96u64);
						v158 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v156 as u64)) as *mut u32).write_unaligned(v158);
						v161 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v137 = v161;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v87 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v88 = (v87 as u32);
			v90 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v91 = (v90 as u32);
			v93 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v94 = (v93 as u32);
			v96 = (v88 | v91.wrapping_shl(4u32 as u32));
			v98 = (v96 | v94.wrapping_shl(8u32 as u32));
			v100 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v103 = (v98 | (((v100 as u32)).wrapping_shl(12u32 as u32)));
			(v163, v164) = (0u32, v103);
			'l16: loop {
				'b24: {
					v168 = (((a0.wrapping_add(((32u32.wrapping_add(v163) as u64))) as u64)) as *const u8).read_unaligned();
					v169 = (v168 as u32);
					v173 = (v164 | v169.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v163)) as u32));
					if v55 {
						v199 = v163.wrapping_add(1u32);
						if v55 {
							if ((v199 < 4u32)) {
								(v163, v164) = (v199, v173);
								continue 'l16;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					} else {
						break 'b24;
					}
				}
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v173);
				v179 = a2.wrapping_add(20u64);
				v181 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v179 as u64)) as *mut u32).write_unaligned(v181);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v185 = a2.wrapping_add(28u64);
				v186 = 1u32.wrapping_add(v88);
				(((v185 as u64)) as *mut u32).write_unaligned(v186);
				v188 = a2.wrapping_add(32u64);
				v189 = v186.wrapping_add(v91);
				(((v188 as u64)) as *mut u32).write_unaligned(v189);
				v191 = a2.wrapping_add(36u64);
				(((v191 as u64)) as *mut u32).write_unaligned(v189.wrapping_add(v94));
				v194 = a2.wrapping_add(40u64);
				v196 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v194 as u64)) as *mut u32).write_unaligned(v196);
				v207 = 0u32;
				'l28: loop {
					'b36: {
						v211 = a2.wrapping_add((((11u32.wrapping_add(v207) as u64)).wrapping_mul(4u64)));
						v216 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v207)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v211 as u64)) as *mut u32).write_unaligned(v216);
						if v55 {
							v226 = v207.wrapping_add(1u32);
							if v55 {
								if ((v226 < 8u32)) {
									v207 = v226;
									continue 'l28;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v219 = a2.wrapping_add(96u64);
					v221 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v219 as u64)) as *mut u32).write_unaligned(v221);
					v224 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v137 = v224;
					break 'b29;
				}
			}
		}
		'b37: {
			v138 = a2.wrapping_add(120u64);
			v141 = lt64(splat64(((v137 as u64)) as u64), a1);
			v142 = and_r(v24, v141);
			v143 = bic_r(v24, v141);
			v144 = any(&v142);
			if v144 {
				v236 = v137.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v239 = v236;
				break 'b37;
			} else {
				v239 = v48;
				break 'b37;
			}
		}
		(((v138 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v143, splat(0u32 as u32), splat(v239 as u32)))[last(&v24)] as u32));
		return ;
	}
}

/// `wv_of_stratum`, called.
pub(super) unsafe extern "C" fn i22e05750c6e4f3d0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = lda_u32_o(add64(a1, splat64(328u64 as u64)), v2);
			v22 = ceq_r(v21, splat(4294967295u32 as u32));
			v23 = v22;
			v24 = bic_r(v2, v23);
			v25 = any(&v24);
			if v25 {
				v32 = lda_u32_o(add64(a0, splat64(488u64 as u64)), v24);
				v37 = lda_u32_o(add64(a0, cat_w(add_r(v32, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v24);
				v41 = lda_u32_o(add64(a0, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v24);
				v43 = bsl_r(v24, ceq_r(v41, v21), v22);
				v29 = v43;
				break 'b5;
			} else {
				v29 = v22;
				break 'b5;
			}
		} else {
			v27 = i585ac31fa14be685(cx, fp.wrapping_add(0), v2[0], v2[1], v9, v13, a2[0], a2[1]);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `ch_rules`, called.
pub(super) unsafe extern "C" fn i231d089e547a1792(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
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
				idc4517e04793b4dc(cx, fp.wrapping_add(17920), v0[0], v0[1], a0, v23);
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

/// `merge_pscan_inner`, called.
pub(super) unsafe extern "C" fn i232676450852f303(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	id61a63ee2e419770(cx, fp.wrapping_add(46592), v7[0], v7[1]);
	v56 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(46592), v7[0], v7[1], a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(46592), v7[0], v7[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((fp as u64).wrapping_add(20992), 216);
			v123 = fla((fp as u64).wrapping_add(27904), 216);
			id7704c0d3c522aa5(cx, fp.wrapping_add(46592), v7[0], v7[1], v53, v67, v70, false);
			v125 = fla((fp as u64).wrapping_add(66560), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ie1a04c412fb097b9(cx, fp.wrapping_add(46592), v7[0], v7[1], v53, v132);
			v134 = fla((fp as u64).wrapping_add(36864), 64);
			i680594ae854a1e67(cx, fp.wrapping_add(46592), v7[0], v7[1], v133, v129[0], v129[1]);
			v136 = fla((fp as u64).wrapping_add(49664), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = ie1a04c412fb097b9(cx, fp.wrapping_add(46592), v7[0], v7[1], v53, v139);
			v141 = fla((fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = ie1a04c412fb097b9(cx, fp.wrapping_add(46592), v7[0], v7[1], v53, v143);
			v145 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32_o(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((fp as u64).wrapping_add(42496), 104);
			{ let c0: R<4> = splat64(v144 as u64); i466eaecbd5dba0d0(cx, fp.wrapping_add(46592), v7[0], v7[1], c0[0], c0[1], c0[2], c0[3], v122[0], v122[1], v122[2], v122[3], v149[0], v149[1]) };
			v152 = fla((fp as u64).wrapping_add(72704), 104);
			cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(42496), &v7, 104);
			i1dd9691f7fed574a(cx, fp.wrapping_add(46592), v7[0], v7[1], v130[0], v130[1], v130[2], v130[3], v140, a30[0], a30[1], a31, a27, v78);
			i3a884ceed04371dd(cx, fp.wrapping_add(46592), v7[0], v7[1], v130[0], v130[1], v130[2], v130[3], v141[0], v141[1], v141[2], v141[3], a30[0], a30[1], a31, a28);
			return ;
		}
	}
}

/// `src_get`, called.
pub(super) unsafe extern "C" fn i233f0a9c853e4727(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: i64;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v75: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v62: R<4>;
	let mut v55: bool;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0i64;
		v9 = add64(a0, splat64(176u64 as u64));
		v10 = lda_u64(v9, v1);
		v12 = ne64(v10, splat64(0u64 as u64));
		v13 = and_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u64(v9, v13);
			v17 = i6df3337434839141(cx, fp.wrapping_add(13824), v13[0], v13[1], v16[0], v16[1], v16[2], v16[3], a1[0], a1[1], a2[0], a2[1]);
			(v20, v21) = (v13, v17);
			break 'b3;
		} else {
			(v20, v21) = (v6, splat64(v7 as u64));
			break 'b3;
		}
	}
	'b8: {
		v22 = bic_r(v1, v20);
		v23 = any(&v22);
		if v23 {
			'b11: {
				v25 = fla((fp as u64).wrapping_add(7936), 80);
				v26 = fla((fp as u64).wrapping_add(7424), 4);
				v75 = (fp as u64).wrapping_add(7424);
				v27 = fla((fp as u64).wrapping_add(7680), 1);
				v28 = fla((fp as u64).wrapping_add(10496), 80);
				i5ce13a350cf4c5fc(cx, fp.wrapping_add(13824), v22[0], v22[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v75, v27[0], v27[1], v27[2], v27[3]);
				v30 = fla((fp as u64).wrapping_add(30208), 80);
				cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(30208), &v22, 80);
				cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(10496), &v22, 80);
				v33 = cne_r(ld_u8(((fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v34 = v33;
				v35 = and_r(v22, v34);
				v36 = bic_r(v22, v34);
				v37 = any(&v35);
				if v37 {
					'b12: {
						v43 = lda_u32(add64(a0, splat64(200u64 as u64)), v35);
						v44 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v45 = i110afaa700282902(cx, fp.wrapping_add(23552), v35[0], v35[1], a0[0], a0[1], a0[2], a0[3], v43[0], v43[1], v44[0], v44[1]);
						v46 = fla((fp as u64).wrapping_add(20224), 80);
						v47 = (l64(a0)[first(&v35) & 7] as u64);
						v49 = eq64(a0, splat64(v47 as u64));
						v50 = bic_r(v35, v49);
						v51 = any(&v50);
						if v51 {
							i802362869314c037(cx, fp.wrapping_add(23552), v35[0], v35[1], a0[0], a0[1], a0[2], a0[3], v45[0], v45[1]);
							v58 = fla((fp as u64).wrapping_add(32256), 80);
							cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(32256), &v35, 80);
							break 'b12;
						} else {
							i071bde0aa29679b7(cx, fp.wrapping_add(23552), v35[0], v35[1], v47, v45[0], v45[1]);
							v62 = fla((fp as u64).wrapping_add(32256), 80);
							cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(32256), &v35, 80);
							break 'b12;
						}
					}
					v65 = if127705edc45d57b(cx, fp.wrapping_add(23552), v35[0], v35[1], v46[0], v46[1], v46[2], v46[3], v44[0], v44[1], a2[0], a2[1]);
					v54 = v65;
					break 'b11;
				} else {
					v54 = splat64(v7 as u64);
					break 'b11;
				}
			}
			'b15: {
				v55 = any(&v36);
				if v55 {
					v67 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v68 = if127705edc45d57b(cx, fp.wrapping_add(13824), v36[0], v36[1], v25[0], v25[1], v25[2], v25[3], v67[0], v67[1], a2[0], a2[1]);
					v69 = bsl_w(v36, v68, v54);
					v72 = v69;
					break 'b15;
				} else {
					v72 = v54;
					break 'b15;
				}
			}
			v73 = bsl_w(v22, v72, v21);
			v40 = v73;
			break 'b8;
		} else {
			v40 = v21;
			break 'b8;
		}
	}
	return v40;
}

/// `ukl_tg_reduce64`, called.
pub(super) unsafe extern "C" fn i23641829198321ff(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u32, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v11: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v19: R<4>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: bool;
	let mut v35: R<4>;
	let mut v39: R<4>;
	let mut v37: bool;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v56: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v70: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v72: R<2>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v89: u32;
	let mut v91: u64;
	let mut v93: u32;
	let mut v95: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v115: u64;
	let mut v100: u32;
	let mut v105: u32;
	let mut v107: u64;
	let mut v111: u32;
	let mut v113: u64;
	let mut v120: u64;
	let mut v127: u64;
	let mut v122: i64;
	let mut v124: bool;
	let mut v135: u32;
	v3 = k;
	v11 = 0u64;
	v15 = and_r(a2, splat(7));
	v16 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
	v17 = a3.checked_div(8u32).unwrap_or(0);
	(v19, v20) = (a1, 1u32);
	'l1: loop {
		'b4: {
			v21 = lo::<2, 4>(v19);
			v22 = (v20 & 7u32);
			v23 = { let (_d, _v, _k) = ((v22) as u32, v21, v3); match _d { 1 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor1_u32(_k.0[r]); r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor1_u32(_v.0[r]); r += 1; } R(_o) }), 2 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor2_u32(_k.0[r]); r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor2_u32(_v.0[r]); r += 1; } R(_o) }), 4 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = _k.0[r ^ 1]; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = _v.0[r ^ 1]; r += 1; } R(_o) }), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32 ^ _d) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) } } };
			v26 = { let (_d, _v, _k) = ((v22) as u32, (lo::<2, 4>(shr64(v19, (32u64 as u32) % 64))), v3); match _d { 1 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor1_u32(_k.0[r]); r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor1_u32(_v.0[r]); r += 1; } R(_o) }), 2 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor2_u32(_k.0[r]); r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor2_u32(_v.0[r]); r += 1; } R(_o) }), 4 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = _k.0[r ^ 1]; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = _v.0[r ^ 1]; r += 1; } R(_o) }), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32 ^ _d) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) } } };
			v28 = shl64(cat_w(v26, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v30 = orr_r(v28, cat_w(v23, R([vdupq_n_u32(0); 2])));
			v31 = (a0 == 0u32);
			if v31 {
				v35 = add64(v19, v30);
				v39 = v35;
				break 'b4;
			} else {
				v37 = any(&v3);
				if v37 {
					v42 = v19;
					v44 = lt64s(v42, v30);
					if ((a0 == 1u32)) {
						v48 = v44;
						v49 = bic_r(v3, v48);
						v50 = bsl_w(v49, v30, v19);
						v39 = v50;
						break 'b4;
					} else {
						v52 = v44;
						v53 = bic_r(v3, v52);
						v54 = bsl_w(v53, v19, v30);
						v39 = v54;
						break 'b4;
					}
				} else {
					v39 = splat64(v11 as u64);
					break 'b4;
				}
			}
		}
		'b13: {
			v40 = any(&v3);
			if v40 {
				v56 = v20.wrapping_shl(1u32 as u32);
				if v40 {
					if ((v56 < 8u32)) {
						(v19, v20) = (v39, v56);
						continue 'l1;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b18: {
			if ((v17 <= 1u32)) {
				v70 = v39;
				break 'b18;
			} else {
				'b21: {
					v66 = ceq_r(v15, splat(0u32 as u32));
					v67 = and_r(v3, v66);
					v68 = any(&v67);
					if v68 {
						v72 = mul_r(splat(2u32 as u32), v16);
						v75 = add64(splat64(a4 as u64), mul64(cat_w(v72, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						stg_u32_o((0u64.wrapping_add((a4 as u64))) as *mut u8, v72, 4, v67, (lo::<2, 4>(v39)));
						v78 = add_r(v72, splat(1u32 as u32));
						v81 = add64(splat64(a4 as u64), mul64(cat_w(v78, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						stg_u32_o((0u64.wrapping_add((a4 as u64))) as *mut u8, v78, 4, v67, (lo::<2, 4>(shr64(v39, (32u64 as u32) % 64))));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b25: {
					v89 = (((a4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v91 = ((v89 as u64)).wrapping_shl(32u64 as u32);
					v93 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v95 = (v91 | ((v93 as u64)));
					if ((1u32 < v17)) {
						(v98, v99) = (v95, 1u32);
						'l24: loop {
							'b28: {
								v100 = 2u32.wrapping_mul(v99);
								v105 = (((a4.wrapping_add((((v100.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v107 = ((v105 as u64)).wrapping_shl(32u64 as u32);
								v111 = (((a4.wrapping_add((((v100 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v113 = (v107 | ((v111 as u64)));
								if v31 {
									v120 = v98.wrapping_add(v113);
									v127 = v120;
									break 'b28;
								} else {
									v122 = (v98 as i64);
									v124 = (v122 < ((v113 as i64)));
									if ((a0 == 1u32)) {
										if v124 {
											v127 = v98;
											break 'b28;
										} else {
											v127 = v113;
											break 'b28;
										}
									} else {
										if v124 {
											v127 = v113;
											break 'b28;
										} else {
											v127 = v98;
											break 'b28;
										}
									}
								}
							}
							if v40 {
								v135 = v99.wrapping_add(1u32);
								if v40 {
									if ((v135 < v17)) {
										(v98, v99) = (v127, v135);
										continue 'l24;
									} else {
										v115 = v127;
										break 'b25;
									}
								} else {
									v115 = v127;
									break 'b25;
								}
							} else {
								v115 = v127;
								break 'b25;
							}
						}
					} else {
						v115 = v95;
						break 'b25;
					}
				}
				v70 = splat64(v115 as u64);
				break 'b18;
			}
		}
		return v70;
	}
}

/// `k0_pass_clear_items_n`, called.
pub(super) unsafe extern "C" fn i2367824062f7d628(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v11: R<2>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v181: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v232: u32;
	'b3: {
		v11 = k;
		v25 = a2.wrapping_add(20u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v26.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v32 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v33 = ie1a04c412fb097b9(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v32);
			v35 = (((v33.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v36 = 320u32.wrapping_add(v35);
			v38 = (((v33.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v40 = v36.wrapping_sub(v38).checked_div(4u32).unwrap_or(0);
			v43 = v40;
			break 'b3;
		} else {
			v43 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 > 0u32)) {
			v48 = v43;
			break 'b6;
		} else {
			v48 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v49 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v49.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v55 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v56 = ie1a04c412fb097b9(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v55);
			v58 = (((v56.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = 320u32.wrapping_add(v58);
			v61 = (((v56.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v63 = v59.wrapping_sub(v61).checked_div(4u32).unwrap_or(0);
			v66 = v63;
			break 'b9;
		} else {
			v66 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v66 > v48)) {
			v71 = v66;
			break 'b12;
		} else {
			v71 = v48;
			break 'b12;
		}
	}
	'b15: {
		v72 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v72.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v78 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v79 = ie1a04c412fb097b9(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v78);
			v81 = (((v79.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v82 = 320u32.wrapping_add(v81);
			v84 = (((v79.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v86 = v82.wrapping_sub(v84).checked_div(4u32).unwrap_or(0);
			v89 = v86;
			break 'b15;
		} else {
			v89 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v89 > v71)) {
			v94 = v89;
			break 'b18;
		} else {
			v94 = v71;
			break 'b18;
		}
	}
	'b21: {
		v95 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v95.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v101 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v102 = ie1a04c412fb097b9(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v101);
			v104 = (((v102.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v105 = 320u32.wrapping_add(v104);
			v107 = (((v102.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v109 = v105.wrapping_sub(v107).checked_div(4u32).unwrap_or(0);
			v112 = v109;
			break 'b21;
		} else {
			v112 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v112 > v94)) {
			v117 = v112;
			break 'b24;
		} else {
			v117 = v94;
			break 'b24;
		}
	}
	'b27: {
		v118 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v118.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v124 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v125 = ie1a04c412fb097b9(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v124);
			v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v128 = 320u32.wrapping_add(v127);
			v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
			v135 = v132;
			break 'b27;
		} else {
			v135 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v135 > v117)) {
			v140 = v135;
			break 'b30;
		} else {
			v140 = v117;
			break 'b30;
		}
	}
	'b33: {
		v141 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v141.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v147 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v148 = ie1a04c412fb097b9(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v151 = 320u32.wrapping_add(v150);
			v153 = (((v148.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v155 = v151.wrapping_sub(v153).checked_div(4u32).unwrap_or(0);
			v158 = v155;
			break 'b33;
		} else {
			v158 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v158 > v140)) {
			v163 = v158;
			break 'b36;
		} else {
			v163 = v140;
			break 'b36;
		}
	}
	'b39: {
		v164 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v164.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v170 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = ie1a04c412fb097b9(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v170);
			v173 = (((v171.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v174 = 320u32.wrapping_add(v173);
			v176 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v178 = v174.wrapping_sub(v176).checked_div(4u32).unwrap_or(0);
			v181 = v178;
			break 'b39;
		} else {
			v181 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v181 > v163)) {
			v186 = v181;
			break 'b42;
		} else {
			v186 = v163;
			break 'b42;
		}
	}
	'b45: {
		v187 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v187.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v193 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v194 = ie1a04c412fb097b9(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v193);
			v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v197 = 320u32.wrapping_add(v196);
			v199 = (((v194.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v201 = v197.wrapping_sub(v199).checked_div(4u32).unwrap_or(0);
			v204 = v201;
			break 'b45;
		} else {
			v204 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v204 > v186)) {
			v209 = v204;
			break 'b48;
		} else {
			v209 = v186;
			break 'b48;
		}
	}
	'b51: {
		v210 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v210.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
			v216 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v217 = ie1a04c412fb097b9(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v216);
			v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v220 = 320u32.wrapping_add(v219);
			v222 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v224 = v220.wrapping_sub(v222).checked_div(4u32).unwrap_or(0);
			v227 = v224;
			break 'b51;
		} else {
			v227 = 0u32;
			break 'b51;
		}
	}
	'b54: {
		if ((v227 > v209)) {
			v232 = v227;
			break 'b54;
		} else {
			v232 = v209;
			break 'b54;
		}
	}
	return v232;
}

/// `ch_kf`, called.
pub(super) unsafe extern "C" fn i236a1669afbe74aa(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64) {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v47: u32;
	let mut v45: u32;
	let mut v53: u32;
	let mut v51: u32;
	let mut v59: u32;
	let mut v57: u32;
	let mut v65: u32;
	let mut v63: u32;
	let mut v71: u32;
	let mut v69: u32;
	let mut v77: u32;
	let mut v75: u32;
	let mut v83: u32;
	let mut v81: u32;
	let mut v89: u32;
	let mut v87: u32;
	let mut v95: u32;
	let mut v93: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	'b3: {
		v0 = k;
		v23 = (((a1 as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v40 = (fp as u64).wrapping_add(7936);
		core::ptr::copy((a0 as u64) as *const u8, (v40 as u64) as *mut u8, 176);
		if ((v23 == 18446744073709551615u64)) {
			v47 = 4294967295u32;
			break 'b3;
		} else {
			v45 = (v23 as u32);
			v47 = v45;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 18446744073709551615u64)) {
			v53 = 4294967295u32;
			break 'b6;
		} else {
			v51 = (v25 as u32);
			v53 = v51;
			break 'b6;
		}
	}
	'b9: {
		if ((v27 == 18446744073709551615u64)) {
			v59 = 4294967295u32;
			break 'b9;
		} else {
			v57 = (v27 as u32);
			v59 = v57;
			break 'b9;
		}
	}
	'b12: {
		if ((v29 == 18446744073709551615u64)) {
			v65 = 4294967295u32;
			break 'b12;
		} else {
			v63 = (v29 as u32);
			v65 = v63;
			break 'b12;
		}
	}
	'b15: {
		if ((v31 == 18446744073709551615u64)) {
			v71 = 4294967295u32;
			break 'b15;
		} else {
			v69 = (v31 as u32);
			v71 = v69;
			break 'b15;
		}
	}
	'b18: {
		if ((v33 == 18446744073709551615u64)) {
			v77 = 4294967295u32;
			break 'b18;
		} else {
			v75 = (v33 as u32);
			v77 = v75;
			break 'b18;
		}
	}
	'b21: {
		if ((v35 == 18446744073709551615u64)) {
			v83 = 4294967295u32;
			break 'b21;
		} else {
			v81 = (v35 as u32);
			v83 = v81;
			break 'b21;
		}
	}
	'b24: {
		if ((v37 == 18446744073709551615u64)) {
			v89 = 4294967295u32;
			break 'b24;
		} else {
			v87 = (v37 as u32);
			v89 = v87;
			break 'b24;
		}
	}
	'b27: {
		if ((v39 == 18446744073709551615u64)) {
			v95 = 4294967295u32;
			break 'b27;
		} else {
			v93 = (v39 as u32);
			v95 = v93;
			break 'b27;
		}
	}
	v96 = (fp as u64).wrapping_add(14848);
	v97 = v96.wrapping_add(0u64);
	v98 = v40.wrapping_add(0u64);
	core::ptr::copy((v98 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	(((v96.wrapping_add(176u64) as u64)) as *mut u32).write_unaligned(v47);
	(((v96.wrapping_add(180u64) as u64)) as *mut u32).write_unaligned(v53);
	(((v96.wrapping_add(184u64) as u64)) as *mut u32).write_unaligned(v59);
	(((v96.wrapping_add(188u64) as u64)) as *mut u32).write_unaligned(v65);
	(((v96.wrapping_add(192u64) as u64)) as *mut u32).write_unaligned(v71);
	(((v96.wrapping_add(196u64) as u64)) as *mut u32).write_unaligned(v77);
	(((v96.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(v83);
	(((v96.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(v89);
	(((v96.wrapping_add(208u64) as u64)) as *mut u32).write_unaligned(v95);
	return ;
}

/// `seq_b`, called.
pub(super) unsafe extern "C" fn i23b257954309ade4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	v0 = k;
	v25 = (((a0 as u64)) as *const u64).read_unaligned();
	v27 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
	v29 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
	v33 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v35 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
	v37 = ceq_r(a2, splat(0u32 as u32));
	v38 = bic_r(v0, v37);
	v39 = bsl_r(v38, splat(4u32 as u32), splat(3u32 as u32));
	v47 = add_r(add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v27 as u32), a1), splat(v31 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v50 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v0, v47), 1);
	v51 = add_r(v50, a2);
	v57 = add_r(splat(v33 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), a2), splat(v35 as u32)), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v39; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a2; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v51; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v57; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(64u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	return ;
}

/// `src_place_pass`, called.
pub(super) unsafe extern "C" fn i23ccfb30d746642b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i05ae7b635e5d48a6(cx, fp.wrapping_add(9728), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], a3[2], a3[3], v18[0], v18[1], a6[0], a6[1], v26[0], v26[1], a7[0], a7[1]);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `wave_seed_seed_items`'s chunk of every lane.
pub(super) unsafe fn i240ec7b8045ff86d(cx: Cx) {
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
	i4f422c4a763cafee(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `consolidate_header_items`'s chunk of every lane.
pub(super) unsafe fn i242b3f0c69636c2a(cx: Cx) {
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
	ia60afca2869f5ace(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `clif_tape_end`, called.
pub(super) unsafe extern "C" fn i242c9208b33bbbad(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i370d98029b17c00d(cx, fp.wrapping_add(1536), v34[0], v34[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i1331fbc34ef9b77a(cx, fp.wrapping_add(1536), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i9ae3e67238250ad7(cx, fp.wrapping_add(0), v0[0], v0[1], v11, v15, v20, a3[0], a3[1]);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `semi_flipped`, called.
pub(super) unsafe extern "C" fn i249c70331eeccfb3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u32, a3: bool, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: R<4>;
	let mut v12: R<2>;
	let mut v16: R<2>;
	let mut v14: R<2>;
	let mut v18: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v45: R<4>;
	let mut v49: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v77: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: u64;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v102: R<4>;
	let mut v106: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: u32;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<4>;
	let mut v121: u32;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	'b3: {
		v1 = k;
		v130 = fla((fp as u64).wrapping_add(0), 4);
		v131 = (fp as u64).wrapping_add(0);
		v132 = a5.wrapping_sub(v131);
		v133 = add64(v130, splat64(v132 as u64));
		if a3 {
			v12 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
			v16 = v12;
			break 'b3;
		} else {
			v14 = lda_u32(a1, v1);
			v16 = v14;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v18 = lda_u32(a1, v1);
			v23 = v18;
			break 'b6;
		} else {
			v21 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
			v23 = v21;
			break 'b6;
		}
	}
	'b11: {
		v24 = i110afaa700282902(cx, fp.wrapping_add(17920), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v16[0], v16[1], a4[0], a4[1]);
		v25 = cne_r(v24, splat(4294967295u32 as u32));
		v26 = v25;
		v27 = and_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			'b12: {
				v30 = fla((fp as u64).wrapping_add(14592), 80);
				v31 = (l64(a0)[first(&v27) & 7] as u64);
				v33 = eq64(a0, splat64(v31 as u64));
				v34 = bic_r(v27, v33);
				v35 = any(&v34);
				if v35 {
					i802362869314c037(cx, fp.wrapping_add(17920), v27[0], v27[1], a0[0], a0[1], a0[2], a0[3], v24[0], v24[1]);
					v45 = fla((fp as u64).wrapping_add(26624), 80);
					cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v27, 80);
					break 'b12;
				} else {
					i071bde0aa29679b7(cx, fp.wrapping_add(17920), v27[0], v27[1], v31, v24[0], v24[1]);
					v49 = fla((fp as u64).wrapping_add(26624), 80);
					cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v27, 80);
					break 'b12;
				}
			}
			v52 = i7f5bd5d3afac1f26(cx, fp.wrapping_add(17920), v27[0], v27[1], a0[0], a0[1], a0[2], a0[3], v16[0], v16[1], v24[0], v24[1], v30[0], v30[1], v30[2], v30[3], a4[0], a4[1]);
			v53 = bsl_r(v27, v52, v25);
			v38 = v53;
			break 'b11;
		} else {
			v38 = v25;
			break 'b11;
		}
	}
	'b17: {
		v39 = ceq_r(v38, R([vdupq_n_u32(0); 2]));
		v40 = v39;
		v41 = bic_r(v1, v40);
		v42 = any(&v41);
		if v42 {
			'b20: {
				v55 = i110afaa700282902(cx, fp.wrapping_add(17920), v41[0], v41[1], a0[0], a0[1], a0[2], a0[3], v23[0], v23[1], a4[0], a4[1]);
				v56 = cne_r(v55, splat(4294967295u32 as u32));
				v57 = v56;
				v58 = and_r(v41, v57);
				v59 = any(&v58);
				if v59 {
					'b23: {
						v68 = fla((fp as u64).wrapping_add(14592), 80);
						v69 = (l64(a0)[first(&v58) & 7] as u64);
						v71 = eq64(a0, splat64(v69 as u64));
						v72 = bic_r(v58, v71);
						v73 = any(&v72);
						if v73 {
							i802362869314c037(cx, fp.wrapping_add(17920), v58[0], v58[1], a0[0], a0[1], a0[2], a0[3], v55[0], v55[1]);
							v80 = fla((fp as u64).wrapping_add(26624), 80);
							cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v58, 80);
							break 'b23;
						} else {
							i071bde0aa29679b7(cx, fp.wrapping_add(17920), v58[0], v58[1], v69, v55[0], v55[1]);
							v84 = fla((fp as u64).wrapping_add(26624), 80);
							cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v58, 80);
							break 'b23;
						}
					}
					v87 = i7f5bd5d3afac1f26(cx, fp.wrapping_add(17920), v58[0], v58[1], a0[0], a0[1], a0[2], a0[3], v23[0], v23[1], v55[0], v55[1], v68[0], v68[1], v68[2], v68[3], a4[0], a4[1]);
					v88 = bsl_r(v58, v87, v56);
					v76 = v88;
					break 'b20;
				} else {
					v76 = v56;
					break 'b20;
				}
			}
			v77 = bsl_r(v41, v76, v39);
			v62 = v77;
			break 'b17;
		} else {
			v62 = v39;
			break 'b17;
		}
	}
	'b26: {
		v63 = v62;
		v64 = and_r(v1, v63);
		v65 = bic_r(v1, v64);
		v66 = any(&v65);
		if v66 {
			'b27: {
				v90 = i110afaa700282902(cx, fp.wrapping_add(17920), v65[0], v65[1], a0[0], a0[1], a0[2], a0[3], v16[0], v16[1], a4[0], a4[1]);
				v91 = fla((fp as u64).wrapping_add(14592), 80);
				v92 = (l64(a0)[first(&v65) & 7] as u64);
				v94 = eq64(a0, splat64(v92 as u64));
				v95 = bic_r(v65, v94);
				v96 = any(&v95);
				if v96 {
					i802362869314c037(cx, fp.wrapping_add(17920), v65[0], v65[1], a0[0], a0[1], a0[2], a0[3], v90[0], v90[1]);
					v102 = fla((fp as u64).wrapping_add(26624), 80);
					cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v65, 80);
					break 'b27;
				} else {
					i071bde0aa29679b7(cx, fp.wrapping_add(17920), v65[0], v65[1], v92, v90[0], v90[1]);
					v106 = fla((fp as u64).wrapping_add(26624), 80);
					cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v65, 80);
					break 'b27;
				}
			}
			'b30: {
				v109 = { let c0: R<2> = splat(a2 as u32); if127705edc45d57b(cx, fp.wrapping_add(17920), v65[0], v65[1], v91[0], v91[1], v91[2], v91[3], a4[0], a4[1], c0[0], c0[1]) };
				{ let v: R<4> = v109; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v132 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v65, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v132 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v132 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v65, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v132 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v111 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v132 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v132 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
				v112 = (words2(v23)[first(&v65) & 7] as u32);
				v113 = i9852c2ce1f154f97(cx, fp.wrapping_add(15360), v65[0], v65[1], a0[0], a0[1], a0[2], a0[3], v112, a2, v111[0], v111[1], v111[2], v111[3]);
				v115 = ceq_r(cne_r(v113, splat(4294967295u32 as u32)), R([vdupq_n_u32(0); 2]));
				v116 = v115;
				v117 = and_r(v65, v116);
				v118 = any(&v117);
				if v118 {
					v120 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v132 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v132 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
					v121 = (words2(v16)[first(&v117) & 7] as u32);
					v122 = i9852c2ce1f154f97(cx, fp.wrapping_add(8192), v117[0], v117[1], a0[0], a0[1], a0[2], a0[3], v121, a2, v120[0], v120[1], v120[2], v120[3]);
					v124 = bsl_r(v117, ceq_r(v122, a4), v115);
					v127 = v124;
					break 'b30;
				} else {
					v127 = v115;
					break 'b30;
				}
			}
			v128 = bsl_r(v65, v127, splat(if false { u32::MAX } else { 0 }));
			v99 = v128;
			break 'b26;
		} else {
			v99 = splat(if false { u32::MAX } else { 0 });
			break 'b26;
		}
	}
	return v99;
}

/// `drop_parts_clear_items_n`, called.
pub(super) unsafe extern "C" fn i24c20264b0eafecf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ie1a04c412fb097b9(cx, fp.wrapping_add(8704), v4[0], v4[1], a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

