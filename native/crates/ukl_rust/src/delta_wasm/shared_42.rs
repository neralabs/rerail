//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_head_count_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7fb8cbb8b4d23ec4(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v12: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v138: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v169: u64;
	let mut v170: u32;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v187: R<2>;
	let mut v190: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v200: R<2>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v214: R<2>;
	v12 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(43008);
	ifda0216f638d56dc(cx, fp.wrapping_add(26112), v12, v64.wrapping_sub(v65));
	v68 = fla((fp as u64).wrapping_add(7936), 176);
	v69 = (l64(v68)[first(&v12) & 7] as u64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = ic2c17aa8155b9af3(cx, fp.wrapping_add(26112), v12, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v75 = ib9bd12cf59c960a7(cx, fp.wrapping_add(26112), v12, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v62) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v91 = v90.wrapping_add(360u64);
			v92 = (((v91 as u64)) as *const u32).read_unaligned();
			v93 = (v92 != 0u32);
			if v93 {
				v100 = v93;
				break 'b5;
			} else {
				v97 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v98 = (v97 != 0u32);
				v100 = v98;
				break 'b5;
			}
		}
		if v100 {
			return ;
		} else {
			v105 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v110 = (((v89.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v105, splat(v110 as u32));
			v113 = and_r(v12, v112);
			v114 = bic_r(v12, v113);
			v115 = any(&v114);
			if v115 {
				'b12: {
					v118 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v119 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v114, v64, v118);
					v121 = (((v79.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v122 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v114, v64, v121);
					v124 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v125 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v114, v64, v124);
					v127 = (((v79.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v128 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v114, v64, v127);
					v130 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v131 = (((v82 as u64)) as *const u32).read_unaligned();
					v132 = icb2deb2c43198994(cx, fp.wrapping_add(26112), v114, v125, v128, v119, v105, v131, v130);
					v133 = v119.wrapping_add(324u64);
					v134 = (((v133 as u64)) as *const u32).read_unaligned();
					v138 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v134 as u32), v105), splat(3u32 as u32))));
					v140 = add64(splat64(v119 as u64), cat_w(v138, R([vdupq_n_u32(0); 2])));
					v141 = cne_r(v132, splat(4294967295u32 as u32));
					v143 = and_r(v141, cne_r(v132, splat(4294967294u32 as u32)));
					v145 = and_r(v143, cne_r(v132, splat(4294967293u32 as u32)));
					v148 = and_r(v145, cne_r(v132, splat(4294967292u32 as u32)));
					v149 = bic_r(v114, v148);
					stg_u32_o((0u64.wrapping_add((v119 as u64))) as *mut u8, v138, 1, v114, bsl_r(v149, splat(0u32 as u32), splat(1610612737u32 as u32)));
					v153 = ceq_r(v132, splat(4294967294u32 as u32));
					v154 = and_r(v114, v153);
					v155 = bic_r(v114, v153);
					v156 = any(&v154);
					if v156 {
						v160 = (((v79.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v161 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v154, v64, v160);
						v163 = (((v79.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v164 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v154, v64, v163);
						v165 = (fp as u64).wrapping_add(21504);
						v166 = (fp as u64).wrapping_add(29696);
						id5cf771a2a6cc491(cx, fp.wrapping_add(26112), v154, v79, v122, v161, 5u32, v130, 2u32, v164, v165.wrapping_sub(v166));
						v169 = v122.wrapping_add(480u64);
						v170 = (((v133 as u64)) as *const u32).read_unaligned();
						v174 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v170 as u32), v105), splat(1u32 as u32))));
						v177 = ldg_u32_o((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v154, v174), 1);
						v180 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v177), splat(2u32 as u32)));
						v182 = add64(splat64(v169 as u64), cat_w(v180, R([vdupq_n_u32(0); 2])));
						v183 = fla((fp as u64).wrapping_add(21504), 56);
						v184 = i8f299429e6f78883(cx, fp.wrapping_add(26112), v154, splat64(v64 as u64), splat64(v125 as u64), splat64(v128 as u64), v183, splat64(v119 as u64), v105);
						{ let mut b = bits(&v154); if b != 0 { let _ix = words2(v180); let _ab: u64 = 0u64.wrapping_add((v169 as u64)); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v184))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v190 = any(&v155);
				if v190 {
					'b17: {
						v193 = ceq_r(v132, splat(4294967293u32 as u32));
						v194 = and_r(v155, v193);
						v195 = bic_r(v155, v193);
						v196 = any(&v194);
						if v196 {
							{ let mut b = bits(&v194); if b != 0 { let a = [(v122.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(1u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
							(((v91 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
							break 'b17;
						} else {
							break 'b17;
						}
					}
					v205 = any(&v195);
					if v205 {
						v208 = ceq_r(v132, splat(4294967292u32 as u32));
						v209 = and_r(v195, v208);
						v210 = any(&v209);
						if v210 {
							{ let mut b = bits(&v209); if b != 0 { let a = [(v122.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(4u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
							(((v91 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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
	}
}

/// `chg_build`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7fe0da3e2e1e677b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) {
	let mut v0: R<2>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v35: u32;
	let mut v37: bool;
	let mut v40: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v61: bool;
	let mut v67: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v86: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v107: u32;
	let mut v111: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v134: u32;
	let mut v139: u32;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v150: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v160: u32;
	let mut v161: bool;
	let mut v129: bool;
	let mut v182: u32;
	let mut v188: u32;
	let mut v189: bool;
	let mut v192: bool;
	let mut v307: u32;
	let mut v163: u32;
	let mut v168: u32;
	let mut v165: u32;
	let mut v166: bool;
	let mut v169: u32;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v178: u32;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: bool;
	let mut v225: u32;
	let mut v233: u32;
	let mut v236: u64;
	let mut v240: u32;
	let mut v241: u32;
	let mut v242: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v253: u32;
	let mut v255: u32;
	let mut v256: u32;
	let mut v257: u32;
	let mut v259: u32;
	let mut v260: u32;
	let mut v268: u32;
	let mut v269: u32;
	let mut v270: u32;
	let mut v272: u32;
	let mut v273: u32;
	let mut v278: u64;
	let mut v280: u32;
	let mut v281: u32;
	let mut v282: u32;
	let mut v284: u32;
	let mut v285: u32;
	let mut v291: u32;
	let mut v294: u32;
	let mut v295: u32;
	let mut v296: u32;
	let mut v298: u32;
	let mut v299: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: bool;
	let mut v220: bool;
	'b4: {
		v0 = k;
		v21 = (fp as u64).wrapping_add(1024);
		(((v21 as u64)) as *mut u64).write_unaligned(a0);
		v23 = (fp as u64).wrapping_add(1032);
		(((v23 as u64)) as *mut u32).write_unaligned(a3);
		v25 = (fp as u64).wrapping_add(1036);
		(((v25 as u64)) as *mut u32).write_unaligned(a1);
		v27 = (fp as u64).wrapping_add(1044);
		(((v27 as u64)) as *mut u32).write_unaligned(a2);
		v29 = (fp as u64).wrapping_add(1040);
		(((v29 as u64)) as *mut u32).write_unaligned(16u32);
		v31 = 2u32.wrapping_mul(a1);
		if ((16u32 < v31)) {
			v34 = 16u32;
			'l3: loop {
				v35 = v34.wrapping_mul(2u32);
				(((v29 as u64)) as *mut u32).write_unaligned(v35);
				v37 = any(&v0);
				if v37 {
					if ((v35 < v31)) {
						v34 = v35;
						continue 'l3;
					} else {
						v39 = v35;
						break 'b4;
					}
				} else {
					v39 = v35;
					break 'b4;
				}
			}
		} else {
			v39 = 16u32;
			break 'b4;
		}
	}
	'b12: {
		v40 = 2u32.wrapping_mul(v39);
		if ((0u32 < v40)) {
			v50 = 0u32;
			'l11: loop {
				v51 = (fp as u64).wrapping_add(4096);
				core::ptr::copy((v21 as u64) as *const u8, (v51 as u64) as *mut u8, 24);
				v53 = (fp as u64).wrapping_add(4104);
				v54 = (((v53 as u64)) as *const u32).read_unaligned();
				(((a0.wrapping_add(((v54.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v50))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v61 = any(&v0);
				if v61 {
					v67 = v50.wrapping_add(1u32);
					if v61 {
						if ((v67 < v40)) {
							v50 = v67;
							continue 'l11;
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
	}
	'b20: {
		if ((0u32 < a1)) {
			v75 = 0u32;
			'l19: loop {
				'b25: {
					v76 = (fp as u64).wrapping_add(4096);
					core::ptr::copy((v21 as u64) as *const u8, (v76 as u64) as *mut u8, 24);
					v78 = (fp as u64).wrapping_add(4112);
					v79 = (((v78 as u64)) as *const u32).read_unaligned();
					v80 = 2u32.wrapping_mul(v79);
					v81 = (fp as u64).wrapping_add(4108);
					v82 = (((v81 as u64)) as *const u32).read_unaligned();
					v84 = v80.wrapping_add(v82.wrapping_mul(1u32));
					v85 = (fp as u64).wrapping_add(4104);
					v86 = (((v85 as u64)) as *const u32).read_unaligned();
					(((a0.wrapping_add(((v86.wrapping_add(4u32.wrapping_mul(v84.wrapping_add(v75))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					core::ptr::copy((v21 as u64) as *const u8, (v76 as u64) as *mut u8, 24);
					v94 = (((v78 as u64)) as *const u32).read_unaligned();
					v95 = 2u32.wrapping_mul(v94);
					v96 = (((v81 as u64)) as *const u32).read_unaligned();
					v98 = v95.wrapping_add(v96.wrapping_mul(0u32));
					v99 = (((v85 as u64)) as *const u32).read_unaligned();
					(((a0.wrapping_add(((v99.wrapping_add(4u32.wrapping_mul(v98.wrapping_add(v75))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					v107 = 2784u32.wrapping_add(16u32.wrapping_mul(v75));
					v111 = (((a0.wrapping_add(((v107.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v111 == 0u32)) {
						break 'b25;
					} else {
						'b30: {
							v134 = (((a0.wrapping_add(((v107 as u64))) as u64)) as *const u32).read_unaligned();
							v139 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v134)) as u64))) as u64)) as *const u32).read_unaligned();
							v143 = (((a0.wrapping_add(((v139.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
							v146 = ((v143 ^ v143.wrapping_shr(16u32 as u32))).wrapping_mul(2146121005u32);
							v148 = (v146 ^ v146.wrapping_shr(15u32 as u32));
							v149 = v39.wrapping_sub(1u32);
							v150 = (v148 & v149);
							v151 = 2u32.wrapping_mul(v150);
							v152 = v151.wrapping_add(1u32);
							core::ptr::copy((v21 as u64) as *const u8, (v76 as u64) as *mut u8, 24);
							v154 = (((v85 as u64)) as *const u32).read_unaligned();
							v160 = (((a0.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v152))) as u64))) as u64)) as *const u32).read_unaligned();
							v161 = (v160 != 0u32);
							if v161 {
								core::ptr::copy((v21 as u64) as *const u8, (v76 as u64) as *mut u8, 24);
								v182 = (((v85 as u64)) as *const u32).read_unaligned();
								v188 = (((a0.wrapping_add(((v182.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v151))) as u64))) as u64)) as *const u32).read_unaligned();
								v189 = (v188 != v143);
								v192 = v189;
								break 'b30;
							} else {
								v192 = v161;
								break 'b30;
							}
						}
						'b38: {
							if v192 {
								v163 = v150;
								'l37: loop {
									v165 = (v163.wrapping_add(1u32) & v149);
									v166 = any(&v0);
									if v166 {
										'b45: {
											v196 = 2u32.wrapping_mul(v165);
											v197 = v196.wrapping_add(1u32);
											core::ptr::copy((v21 as u64) as *const u8, (v76 as u64) as *mut u8, 24);
											v199 = (((v85 as u64)) as *const u32).read_unaligned();
											v205 = (((a0.wrapping_add(((v199.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v197))) as u64))) as u64)) as *const u32).read_unaligned();
											v206 = (v205 != 0u32);
											if v206 {
												core::ptr::copy((v21 as u64) as *const u8, (v76 as u64) as *mut u8, 24);
												v210 = (((v85 as u64)) as *const u32).read_unaligned();
												v216 = (((a0.wrapping_add(((v210.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v196))) as u64))) as u64)) as *const u32).read_unaligned();
												v217 = (v216 != v143);
												v220 = v217;
												break 'b45;
											} else {
												v220 = v206;
												break 'b45;
											}
										}
										if v220 {
											v163 = v165;
											continue 'l37;
										} else {
											v168 = v165;
											break 'b38;
										}
									} else {
										v168 = v165;
										break 'b38;
									}
								}
							} else {
								v168 = v150;
								break 'b38;
							}
						}
						v169 = 2u32.wrapping_mul(v168);
						v170 = v169.wrapping_add(1u32);
						core::ptr::copy((v21 as u64) as *const u8, (v76 as u64) as *mut u8, 24);
						v172 = (((v85 as u64)) as *const u32).read_unaligned();
						v174 = 4u32.wrapping_mul(0u32.wrapping_add(v170));
						v178 = (((a0.wrapping_add(((v172.wrapping_add(v174) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v178 == 0u32)) {
							core::ptr::copy((v21 as u64) as *const u8, (v76 as u64) as *mut u8, 24);
							v225 = (((v85 as u64)) as *const u32).read_unaligned();
							(((a0.wrapping_add(((v225.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v169))) as u64))) as u64)) as *mut u32).write_unaligned(v143);
							core::ptr::copy((v21 as u64) as *const u8, (v76 as u64) as *mut u8, 24);
							v233 = (((v85 as u64)) as *const u32).read_unaligned();
							v236 = a0.wrapping_add(((v233.wrapping_add(v174) as u64)));
							(((v236 as u64)) as *mut u32).write_unaligned(v75.wrapping_add(1u32));
							core::ptr::copy((v21 as u64) as *const u8, (v76 as u64) as *mut u8, 24);
							v240 = (((v78 as u64)) as *const u32).read_unaligned();
							v241 = 2u32.wrapping_mul(v240);
							v242 = (((v81 as u64)) as *const u32).read_unaligned();
							v244 = v241.wrapping_add(v242.wrapping_mul(0u32));
							v245 = (((v85 as u64)) as *const u32).read_unaligned();
							(((a0.wrapping_add(((v245.wrapping_add(4u32.wrapping_mul(v244.wrapping_add(v75))) as u64))) as u64)) as *mut u32).write_unaligned(v75);
							break 'b25;
						} else {
							v253 = v178.wrapping_sub(1u32);
							core::ptr::copy((v21 as u64) as *const u8, (v76 as u64) as *mut u8, 24);
							v255 = (((v78 as u64)) as *const u32).read_unaligned();
							v256 = 2u32.wrapping_mul(v255);
							v257 = (((v81 as u64)) as *const u32).read_unaligned();
							v259 = v256.wrapping_add(v257.wrapping_mul(0u32));
							v260 = (((v85 as u64)) as *const u32).read_unaligned();
							(((a0.wrapping_add(((v260.wrapping_add(4u32.wrapping_mul(v259.wrapping_add(v75))) as u64))) as u64)) as *mut u32).write_unaligned(v253);
							core::ptr::copy((v21 as u64) as *const u8, (v76 as u64) as *mut u8, 24);
							v268 = (((v78 as u64)) as *const u32).read_unaligned();
							v269 = 2u32.wrapping_mul(v268);
							v270 = (((v81 as u64)) as *const u32).read_unaligned();
							v272 = v269.wrapping_add(v270.wrapping_mul(1u32));
							v273 = (((v85 as u64)) as *const u32).read_unaligned();
							v278 = a0.wrapping_add(((v273.wrapping_add(4u32.wrapping_mul(v272.wrapping_add(v75))) as u64)));
							core::ptr::copy((v21 as u64) as *const u8, (v76 as u64) as *mut u8, 24);
							v280 = (((v78 as u64)) as *const u32).read_unaligned();
							v281 = 2u32.wrapping_mul(v280);
							v282 = (((v81 as u64)) as *const u32).read_unaligned();
							v284 = v281.wrapping_add(v282.wrapping_mul(1u32));
							v285 = (((v85 as u64)) as *const u32).read_unaligned();
							v291 = (((a0.wrapping_add(((v285.wrapping_add(4u32.wrapping_mul(v284.wrapping_add(v253))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v278 as u64)) as *mut u32).write_unaligned(v291);
							core::ptr::copy((v21 as u64) as *const u8, (v76 as u64) as *mut u8, 24);
							v294 = (((v78 as u64)) as *const u32).read_unaligned();
							v295 = 2u32.wrapping_mul(v294);
							v296 = (((v81 as u64)) as *const u32).read_unaligned();
							v298 = v295.wrapping_add(v296.wrapping_mul(1u32));
							v299 = (((v85 as u64)) as *const u32).read_unaligned();
							(((a0.wrapping_add(((v299.wrapping_add(4u32.wrapping_mul(v298.wrapping_add(v253))) as u64))) as u64)) as *mut u32).write_unaligned(v75);
							break 'b25;
						}
					}
				}
				v129 = any(&v0);
				if v129 {
					v307 = v75.wrapping_add(1u32);
					if v129 {
						if ((v307 < a1)) {
							v75 = v307;
							continue 'l19;
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
		} else {
			break 'b20;
		}
	}
	v114 = (fp as u64).wrapping_add(3072);
	v115 = a4.wrapping_add(v114);
	(((v115.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v115.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(a3);
	(((v115.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v115.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v39);
	(((v115.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(a2);
	return ;
}

/// `span_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i800ce5495bfd5567(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: i64;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), splat64(v13 as u64));
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<2, 4>(({ let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); let mut _o = [0u64; 8]; let mut _m = bits(&v18); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64); } r64(_o) }))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words2(v29)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(a3)[last(&v0)] as u32));
	return ;
}

/// `intern_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8021939248a93400(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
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
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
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
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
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
				v61 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v53, v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `probe_price`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8045d55006bc3485(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u32) -> R<4> {
	let mut v3: R<2>;
	let mut v17: i32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v70: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<4>;
	v3 = k;
	v17 = 0i32;
	v18 = 0u64;
	v19 = 0u32;
	v20 = false;
	(v22, v23, v24, v25, v26, v27, v28, v29) = (v3, a1, splat64(v18 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(if v20 { u32::MAX } else { 0 }), splat64(0u64 as u64));
	'l1: loop {
		v30 = any(&v22);
		if v30 {
			v33 = cne_r(v23, splat(4294967295u32 as u32));
			v34 = and_r(v22, v33);
			v35 = any(&v34);
			if v35 {
				'b10: {
					v38 = fla((fp as u64).wrapping_add(6912), 80);
					v39 = (fp as u64).wrapping_add(6912);
					v40 = (fp as u64).wrapping_add(22016);
					ic4e8e1a5f2f5117e(cx, fp.wrapping_add(13312), v34, a0, v23, v39.wrapping_sub(v40));
					v44 = ld_u64(((fp as u64).wrapping_add(6912).wrapping_add(0u64)) as *const u8, iota(0), 80);
					v46 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v48 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v50 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v52 = cne_r(ld_u8(((fp as u64).wrapping_add(6912).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v53 = bsl_w(v34, v44, v24);
					v54 = bsl_r(v34, v46, v25);
					v55 = bsl_r(v34, v48, v26);
					v56 = bsl_r(v34, v50, v27);
					v57 = bsl_r(v34, v52, v28);
					v59 = (((a2 as u32)) & 15u32);
					v60 = v57;
					v61 = and_r(v34, v60);
					v62 = bic_r(v34, v60);
					v63 = any(&v61);
					if v63 {
						'b11: {
							v66 = (a3 > 0u32);
							if v66 {
								v76 = lda_u64(add64(v53, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v59)) as u64)) as u64)), v61);
								v78 = bsl_r(v61, ne64(v76, splat64(0u64 as u64)), splat(if v66 { u32::MAX } else { 0 }));
								v81 = v78;
								break 'b11;
							} else {
								v81 = splat(if v66 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						v82 = and_r(v81, splat(1));
						v69 = v82;
						break 'b10;
					} else {
						v69 = splat(v17 as u32);
						break 'b10;
					}
				}
				'b14: {
					v70 = any(&v62);
					if v70 {
						v84 = i6275eda2b9a027f2(cx, fp.wrapping_add(13312), v62, v38, splat64(a2 as u64), splat(a3 as u32));
						v86 = bsl_r(v62, and_r(v84, splat(1)), v69);
						v89 = v86;
						break 'b14;
					} else {
						v89 = v69;
						break 'b14;
					}
				}
				v91 = cne_r(v89, R([vdupq_n_u32(0); 2]));
				v92 = bic_r(v34, v91);
				v97 = bsl_w(v34, add64(v29, bsl_w(v92, cat_w(sub_r(v55, v54), R([vdupq_n_u32(0); 2])), splat64(1u64 as u64))), v29);
				(v22, v23, v24, v25, v26, v27, v28, v29) = (v34, v56, v53, v54, v55, v56, v57, v97);
				continue 'l1;
			} else {
				return v29;
			}
		} else {
			return v29;
		}
	}
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8048864f4459a00a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v9: u64;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v5 = i8b4f1321ef4991f3(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (fp as u64).wrapping_add(6400);
			v9 = (fp as u64).wrapping_add(18432);
			i9beb6ed61c631ff2(cx, fp.wrapping_add(9728), v0, a0, v5, v8.wrapping_sub(v9));
			v12 = fla((fp as u64).wrapping_add(6400), 80);
			v13 = (l64(v12)[first(&v0) & 7] as u64);
			core::ptr::copy((v13 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v15 = ieed63738193771ee(cx, fp.wrapping_add(9728), v0, a0, a1, v5, v8, a2);
			v18 = v15;
			break 'b3;
		} else {
			v18 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v18;
}

/// `k0_pass_count`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i804f2c9eb407458b(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i875394239930ddf7(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8064a2ef96e88973(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i12573a6ebb4d4e24(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i806f89c07cb4f522(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v8: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(37888);
	ifda0216f638d56dc(cx, fp.wrapping_add(20992), v8, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v8) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20992), v8, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20992), v8, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v48) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v8, v98);
			v100 = bic_r(v8, v99);
			v101 = any(&v100);
			if v101 {
				v104 = cne_r(v91, splat(0u32 as u32));
				v105 = and_r(v100, v104);
				v106 = orr_r(v99, v105);
				v107 = bic_r(v100, v106);
				v108 = any(&v107);
				if v108 {
					v112 = (((v65.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v113 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v107, v50, v112);
					v114 = v113.wrapping_add(328u64);
					v115 = (((v68 as u64)) as *const u64).read_unaligned();
					(((v114 as u64)) as *mut u64).write_unaligned(v115);
					(((v113.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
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

/// `rl_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8096fd2ab1584026(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v63: u32;
	'b5: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a1, splat(0u32 as u32));
			v18 = and_r(v1, v17);
			v19 = bic_r(v1, v18);
			v20 = any(&v19);
			if v20 {
				(v28, v29, v30, v31) = (v19, 0u32, splat(4294967295u32 as u32), v18);
				'l6: loop {
					'b11: {
						v32 = any(&v28);
						if v32 {
							v40 = lda_u32(add64(a0, splat64(320u64 as u64)), v28);
							v42 = clt_r(splat(v29 as u32), v40);
							v43 = and_r(v28, v42);
							v44 = any(&v43);
							if v44 {
								v53 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v29).wrapping_add(0u32))) as u64)) as u64)), v43);
								v55 = ceq_r(v53, a1);
								v56 = and_r(v43, v55);
								v57 = bsl_r(v56, splat(v29 as u32), v30);
								v58 = orr_r(v31, v56);
								v59 = bic_r(v43, v58);
								v60 = any(&v59);
								if v60 {
									v63 = v29.wrapping_add(1u32);
									(v28, v29, v30, v31) = (v59, v63, v57, v58);
									continue 'l6;
								} else {
									(v34, v35) = (v58, v57);
									break 'b11;
								}
							} else {
								(v34, v35) = (v31, v30);
								break 'b11;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b11;
						}
					}
					v36 = bic_r(v19, v34);
					v37 = bsl_r(v36, splat(4294967295u32 as u32), v35);
					v24 = v37;
					break 'b5;
				}
			} else {
				v24 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v22 = ib9c49b678a185de4(cx, fp.wrapping_add(0), v1, v10, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `wv_of_stratum`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i80a1cf1d4b73715c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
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
			v27 = if0800dd2ccfdc148(cx, fp.wrapping_add(0), v2, v9, v13, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `clif_f16_first_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i80b74224f819bbca(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v30: R<2>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0) & 7] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = i31434b7f8e92c9fb(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = i67ecde1c7dbef66e(cx, fp.wrapping_add(0), v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `wave_head_clear_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i80c2b4dc8f1e045b(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v14: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: u64;
	let mut v118: u32;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u32;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v142: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v150: R<2>;
	let mut v156: u32;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v166: u32;
	let mut v168: u32;
	let mut v170: u32;
	let mut v173: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<2>;
	let mut v193: u32;
	let mut v199: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v205: u32;
	let mut v207: u32;
	let mut v210: u32;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v222: u32;
	let mut v224: R<2>;
	let mut v230: u32;
	let mut v236: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v240: u32;
	let mut v242: u32;
	let mut v244: u32;
	let mut v247: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v259: u32;
	let mut v261: R<2>;
	let mut v267: u32;
	let mut v273: u32;
	let mut v274: u64;
	let mut v276: u32;
	let mut v277: u32;
	let mut v279: u32;
	let mut v281: u32;
	let mut v284: u32;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v290: u64;
	let mut v291: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v296: u32;
	let mut v298: R<2>;
	let mut v304: u32;
	let mut v310: u32;
	let mut v311: u64;
	let mut v313: u32;
	let mut v314: u32;
	let mut v316: u32;
	let mut v318: u32;
	let mut v321: u32;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v333: u32;
	let mut v335: R<2>;
	let mut v341: u32;
	let mut v347: u32;
	let mut v348: u64;
	let mut v350: u32;
	let mut v351: u32;
	let mut v353: u32;
	let mut v355: u32;
	let mut v358: u32;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v364: u64;
	let mut v365: u32;
	let mut v366: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v370: u32;
	let mut v372: R<2>;
	let mut v378: u32;
	let mut v384: u32;
	let mut v385: u64;
	let mut v387: u32;
	let mut v388: u32;
	let mut v390: u32;
	let mut v392: u32;
	let mut v395: u32;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v401: u64;
	let mut v402: u32;
	let mut v403: u64;
	let mut v404: u32;
	let mut v405: u64;
	let mut v407: u32;
	let mut v409: R<2>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v14, v64.wrapping_sub(v65));
	v68 = fla((fp as u64).wrapping_add(7936), 176);
	v69 = (l64(v68)[first(&v14) & 7] as u64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v14, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v75 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v14, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v62) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v92 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v93 = (v92 != 0u32);
			if v93 {
				v100 = v93;
				break 'b5;
			} else {
				v97 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v98 = (v97 != 0u32);
				v100 = v98;
				break 'b5;
			}
		}
		if v100 {
			return ;
		} else {
			v105 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v110 = (((v89.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v105, splat(v110 as u32));
			v113 = and_r(v14, v112);
			v114 = bic_r(v14, v113);
			v115 = any(&v114);
			if v115 {
				'b12: {
					v117 = v82.wrapping_add(20u64);
					v118 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v118.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v125 = (((v79.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v126 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v114, v64, v125);
						v128 = (((v126.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v129 = 320u32.wrapping_add(v128);
						v131 = (((v126.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v133 = v129.wrapping_sub(v131).checked_div(4u32).unwrap_or(0);
						v136 = v133;
						break 'b12;
					} else {
						v136 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v138 = clt_r(v105, splat(v136 as u32));
					v139 = and_r(v114, v138);
					v140 = any(&v139);
					if v140 {
						v142 = v79.wrapping_add(20u64);
						v143 = (((v142 as u64)) as *const u32).read_unaligned();
						v144 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v139, v64, v143);
						v145 = (((v142 as u64)) as *const u32).read_unaligned();
						v146 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v139, v64, v145);
						v148 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v150 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v150, 1, v139, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v156 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v156.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v162 = (((v79.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v163 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v114, v64, v162);
						v165 = (((v163.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v166 = 320u32.wrapping_add(v165);
						v168 = (((v163.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v170 = v166.wrapping_sub(v168).checked_div(4u32).unwrap_or(0);
						v173 = v170;
						break 'b18;
					} else {
						v173 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v175 = clt_r(v105, splat(v173 as u32));
					v176 = and_r(v114, v175);
					v177 = any(&v176);
					if v177 {
						v179 = v79.wrapping_add(24u64);
						v180 = (((v179 as u64)) as *const u32).read_unaligned();
						v181 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v176, v64, v180);
						v182 = (((v179 as u64)) as *const u32).read_unaligned();
						v183 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v176, v64, v182);
						v185 = (((v183.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v187 = add_r(splat(v185 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v181 as u64))) as *mut u8, v187, 1, v176, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v193 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v193.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v199 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v200 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v114, v64, v199);
						v202 = (((v200.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v203 = 320u32.wrapping_add(v202);
						v205 = (((v200.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v207 = v203.wrapping_sub(v205).checked_div(4u32).unwrap_or(0);
						v210 = v207;
						break 'b24;
					} else {
						v210 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v212 = clt_r(v105, splat(v210 as u32));
					v213 = and_r(v114, v212);
					v214 = any(&v213);
					if v214 {
						v216 = v79.wrapping_add(28u64);
						v217 = (((v216 as u64)) as *const u32).read_unaligned();
						v218 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v213, v64, v217);
						v219 = (((v216 as u64)) as *const u32).read_unaligned();
						v220 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v213, v64, v219);
						v222 = (((v220.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v224 = add_r(splat(v222 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v218 as u64))) as *mut u8, v224, 1, v213, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v230 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v230.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v236 = (((v79.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v237 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v114, v64, v236);
						v239 = (((v237.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v240 = 320u32.wrapping_add(v239);
						v242 = (((v237.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v244 = v240.wrapping_sub(v242).checked_div(4u32).unwrap_or(0);
						v247 = v244;
						break 'b30;
					} else {
						v247 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v249 = clt_r(v105, splat(v247 as u32));
					v250 = and_r(v114, v249);
					v251 = any(&v250);
					if v251 {
						v253 = v79.wrapping_add(32u64);
						v254 = (((v253 as u64)) as *const u32).read_unaligned();
						v255 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v250, v64, v254);
						v256 = (((v253 as u64)) as *const u32).read_unaligned();
						v257 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v250, v64, v256);
						v259 = (((v257.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v261 = add_r(splat(v259 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v255 as u64))) as *mut u8, v261, 1, v250, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v267 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v267.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v273 = (((v79.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v274 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v114, v64, v273);
						v276 = (((v274.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v277 = 320u32.wrapping_add(v276);
						v279 = (((v274.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v281 = v277.wrapping_sub(v279).checked_div(4u32).unwrap_or(0);
						v284 = v281;
						break 'b36;
					} else {
						v284 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v286 = clt_r(v105, splat(v284 as u32));
					v287 = and_r(v114, v286);
					v288 = any(&v287);
					if v288 {
						v290 = v79.wrapping_add(36u64);
						v291 = (((v290 as u64)) as *const u32).read_unaligned();
						v292 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v287, v64, v291);
						v293 = (((v290 as u64)) as *const u32).read_unaligned();
						v294 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v287, v64, v293);
						v296 = (((v294.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v298 = add_r(splat(v296 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v292 as u64))) as *mut u8, v298, 1, v287, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v304 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v304.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v310 = (((v79.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v311 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v114, v64, v310);
						v313 = (((v311.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v314 = 320u32.wrapping_add(v313);
						v316 = (((v311.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v318 = v314.wrapping_sub(v316).checked_div(4u32).unwrap_or(0);
						v321 = v318;
						break 'b42;
					} else {
						v321 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v323 = clt_r(v105, splat(v321 as u32));
					v324 = and_r(v114, v323);
					v325 = any(&v324);
					if v325 {
						v327 = v79.wrapping_add(40u64);
						v328 = (((v327 as u64)) as *const u32).read_unaligned();
						v329 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v324, v64, v328);
						v330 = (((v327 as u64)) as *const u32).read_unaligned();
						v331 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v324, v64, v330);
						v333 = (((v331.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v335 = add_r(splat(v333 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v329 as u64))) as *mut u8, v335, 1, v324, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v341 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v341.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v347 = (((v79.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v348 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v114, v64, v347);
						v350 = (((v348.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v351 = 320u32.wrapping_add(v350);
						v353 = (((v348.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v355 = v351.wrapping_sub(v353).checked_div(4u32).unwrap_or(0);
						v358 = v355;
						break 'b48;
					} else {
						v358 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v360 = clt_r(v105, splat(v358 as u32));
					v361 = and_r(v114, v360);
					v362 = any(&v361);
					if v362 {
						v364 = v79.wrapping_add(44u64);
						v365 = (((v364 as u64)) as *const u32).read_unaligned();
						v366 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v361, v64, v365);
						v367 = (((v364 as u64)) as *const u32).read_unaligned();
						v368 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v361, v64, v367);
						v370 = (((v368.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v372 = add_r(splat(v370 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v366 as u64))) as *mut u8, v372, 1, v361, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v378 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v378.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v384 = (((v79.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v385 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v114, v64, v384);
						v387 = (((v385.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v388 = 320u32.wrapping_add(v387);
						v390 = (((v385.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v392 = v388.wrapping_sub(v390).checked_div(4u32).unwrap_or(0);
						v395 = v392;
						break 'b54;
					} else {
						v395 = 0u32;
						break 'b54;
					}
				}
				v397 = clt_r(v105, splat(v395 as u32));
				v398 = and_r(v114, v397);
				v399 = any(&v398);
				if v399 {
					v401 = v79.wrapping_add(48u64);
					v402 = (((v401 as u64)) as *const u32).read_unaligned();
					v403 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v398, v64, v402);
					v404 = (((v401 as u64)) as *const u32).read_unaligned();
					v405 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v398, v64, v404);
					v407 = (((v405.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v409 = add_r(splat(v407 as u32), mul_r(splat(4u32 as u32), v105));
					stg_u32_o((0u64.wrapping_add((v403 as u64))) as *mut u8, v409, 1, v398, splat(0u32 as u32));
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

/// `same_cols`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i80d810992535ca39(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: i64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = i42e89271ff32c68a(cx, fp.wrapping_add(7680), v15, a0, a1, a2, v16);
				v20 = ib01055a7eb5277cd(cx, fp.wrapping_add(7680), v15, a3, a4, v16);
				v22 = ne64(v19, splat64(v20 as u64));
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < a5)) {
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
			(v29, v30) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v2, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `wave_semi_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i810c8f5315a7a4a0(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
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
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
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
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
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
				v61 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v53, v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `xt_full`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8193ff3ad7856932(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u64) {
	let mut v0: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	v0 = k;
	v24 = (fp as u64).wrapping_add(9728);
	core::ptr::copy((a0 as u64) as *const u8, (v24 as u64) as *mut u8, 176);
	v26 = v24.wrapping_add(200u64);
	core::ptr::copy((a4 as u64) as *const u8, (v26 as u64) as *mut u8, 56);
	v28 = fla((fp as u64).wrapping_add(18944), 280);
	v29 = add64(splat64(a11 as u64), v28);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(0u64), iota(0), 280), [(v24.wrapping_add(0u64) as u64); 8], &v0, 176);
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(200u64), iota(0), 280), [(v26 as u64); 8], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a5, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(256u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a6 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(260u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a7 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a8 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(268u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a9 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a10 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(276u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	return ;
}

/// `chains_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i819d88095a472c37(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v13: R<2>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v69: R<4>;
	let mut v70: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u32;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v152: u32;
	let mut v156: u32;
	let mut v160: u32;
	let mut v162: R<2>;
	let mut v165: u32;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v194: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v189: u32;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v198: u32;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v216: u64;
	let mut v217: bool;
	let mut v237: R<2>;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v298: R<2>;
	let mut v299: u32;
	let mut v250: u32;
	let mut v252: u64;
	let mut v253: u32;
	let mut v257: u32;
	let mut v261: R<2>;
	let mut v262: u32;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v300: bool;
	let mut v265: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v279: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v335: u32;
	let mut v292: u32;
	let mut v295: u32;
	v13 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (fp as u64).wrapping_add(7936);
	v66 = (fp as u64).wrapping_add(42496);
	ifda0216f638d56dc(cx, fp.wrapping_add(25600), v13, v65.wrapping_sub(v66));
	v69 = fla((fp as u64).wrapping_add(7936), 176);
	v70 = (l64(v69)[first(&v13) & 7] as u64);
	core::ptr::copy((v70 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v72 = ic2c17aa8155b9af3(cx, fp.wrapping_add(25600), v13, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = ib9bd12cf59c960a7(cx, fp.wrapping_add(25600), v13, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v63) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v13, v113);
			v115 = bic_r(v13, v114);
			v116 = any(&v115);
			if v116 {
				v119 = cne_r(v106, splat(0u32 as u32));
				v120 = and_r(v115, v119);
				v121 = orr_r(v114, v120);
				v122 = bic_r(v115, v121);
				v123 = any(&v122);
				if v123 {
					v127 = (((v80.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v128 = if4efe24dd03617c6(cx, fp.wrapping_add(25600), v122, v65, v127);
					v129 = i87b0855cf99d6315(cx, fp.wrapping_add(25600), v122, v65, v83);
					(v132, v133, v134, v135, v136, v137) = (v122, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v138 = any(&v132);
							if v138 {
								v146 = splat(if ((v133 < v129)) { u32::MAX } else { 0 });
								v147 = and_r(v132, v146);
								v148 = any(&v147);
								if v148 {
									'b21: {
										v152 = 2784u32.wrapping_add(16u32.wrapping_mul(v133));
										v156 = (((v128.wrapping_add(((v152.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v160 = (((v128.wrapping_add(((v152.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v162 = bsl_r(v147, add_r(v134, splat(v156 as u32)), v134);
										v165 = (((v128.wrapping_add(((v152 as u64))) as u64)) as *const u32).read_unaligned();
										v168 = bsl_r(v147, add_r(v135, splat(v156.wrapping_mul(v165) as u32)), v135);
										v169 = (v156 > 0u32);
										if v169 {
											v174 = bsl_r(v147, cgt_r(splat(((v160 & 65535u32)) as u32), v136), splat(if v169 { u32::MAX } else { 0 }));
											v177 = v174;
											break 'b21;
										} else {
											v177 = splat(if v169 { u32::MAX } else { 0 });
											break 'b21;
										}
									}
									v178 = v177;
									v179 = and_r(v147, v178);
									v181 = bsl_r(v179, splat(((v160 & 65535u32)) as u32), v136);
									v185 = bsl_r(v147, add_r(v137, splat(v156.wrapping_mul(v160.wrapping_shr(16u32 as u32)) as u32)), v137);
									v186 = bic_r(v147, v121);
									v187 = any(&v186);
									if v187 {
										v189 = v133.wrapping_add(1u32);
										(v132, v133, v134, v135, v136, v137) = (v186, v189, v162, v168, v181, v185);
										continue 'l12;
									} else {
										(v140, v141, v142, v143) = (v185, v162, v168, v181);
										break 'b17;
									}
								} else {
									(v140, v141, v142, v143) = (v137, v134, v135, v136);
									break 'b17;
								}
							} else {
								(v140, v141, v142, v143) = (v137, v134, v135, v136);
								break 'b17;
							}
						}
						(v192, v193) = (v122, splat(16u32 as u32));
						'l20: loop {
							'b28: {
								v194 = any(&v192);
								if v194 {
									v223 = clt_r(v193, mul_r(splat(2u32 as u32), add_r(v140, v141)));
									v224 = and_r(v192, v223);
									v225 = any(&v224);
									if v225 {
										v229 = bsl_r(v224, mul_r(v193, splat(2u32 as u32)), v193);
										v230 = bic_r(v224, v121);
										(v192, v193) = (v230, v229);
										continue 'l20;
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
							v198 = 2784u32.wrapping_add(16u32.wrapping_mul(v129)).wrapping_add(7u32);
							v199 = (!7u32);
							v200 = (v198 & v199);
							v202 = add_r(splat(v200 as u32), mul_r(splat(8u32 as u32), v193));
							v203 = mul_r(splat(4u32 as u32), v141);
							v204 = add_r(v202, v203);
							v207 = and_r(add_r(add_r(v204, v203), splat(7u32 as u32)), splat(v199 as u32));
							v209 = add_r(v207, mul_r(splat(4u32 as u32), v142));
							v211 = and_r(add_r(v209, splat(7u32 as u32)), splat(v199 as u32));
							v216 = (l64(cat_w(add_r(add_r(v211, splat(2776u32.wrapping_mul(v129) as u32)), splat(128u32 as u32)), R([vdupq_n_u32(0); 2])))[first(&v122) & 7] as u64);
							v217 = ide5e70a0c2d208a8(cx, fp.wrapping_add(25600), v122, v91, 11u32, v216);
							if ((!v217)) {
								return ;
							} else {
								if v123 {
									(v237, v238, v239, v240) = (v122, 0u32, splat(0u32 as u32), v207);
									'l33: loop {
										'b38: {
											v241 = any(&v237);
											if v241 {
												v244 = splat(if ((v238 < v129)) { u32::MAX } else { 0 });
												v245 = and_r(v237, v244);
												v246 = any(&v245);
												if v246 {
													v250 = 2784u32.wrapping_add(16u32.wrapping_mul(v238));
													v252 = v128.wrapping_add(((v250 as u64)));
													v253 = (((v252 as u64)) as *const u32).read_unaligned();
													v257 = (((v128.wrapping_add(((v250.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													(((v252 as u64)) as *mut u32).write_unaligned((words2(v239)[last(&v245)] as u32));
													(v261, v262, v263, v264) = (v245, 0u32, v239, v240);
													'l39: loop {
														'b49: {
															v265 = any(&v261);
															if v265 {
																v273 = splat(if ((v262 < v257)) { u32::MAX } else { 0 });
																v274 = and_r(v261, v273);
																v275 = any(&v274);
																if v275 {
																	v279 = add_r(v202, mul_r(splat(4u32 as u32), v263));
																	{ let i = words2(v279); stj_u32(v274, v264, |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v284 = bsl_r(v274, add_r(v263, splat(1u32 as u32)), v263);
																	v287 = bsl_r(v274, add_r(v264, splat(4u32.wrapping_mul(v253) as u32)), v264);
																	v288 = bic_r(v274, v121);
																	v289 = any(&v288);
																	if v289 {
																		v292 = v262.wrapping_add(1u32);
																		(v261, v262, v263, v264) = (v288, v292, v284, v287);
																		continue 'l39;
																	} else {
																		(v267, v268) = (v284, v287);
																		break 'b49;
																	}
																} else {
																	(v267, v268) = (v263, v264);
																	break 'b49;
																}
															} else {
																(v267, v268) = (v263, v264);
																break 'b49;
															}
														}
														v269 = bic_r(v245, v121);
														v270 = any(&v269);
														if v270 {
															v295 = v238.wrapping_add(1u32);
															(v237, v238, v239, v240) = (v269, v295, v267, v268);
															continue 'l33;
														} else {
															(v298, v299) = (v122, 0u32);
															break 'b38;
														}
													}
												} else {
													(v298, v299) = (v122, 0u32);
													break 'b38;
												}
											} else {
												(v298, v299) = (v122, 0u32);
												break 'b38;
											}
										}
										'l38: loop {
											'b46: {
												v300 = any(&v298);
												if v300 {
													v321 = clt_r(splat(v299 as u32), mul_r(splat(2u32 as u32), v193));
													v322 = and_r(v298, v321);
													v323 = any(&v322);
													if v323 {
														(((v128.wrapping_add(((v200.wrapping_add(4u32.wrapping_mul(v299)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
														v331 = bic_r(v322, v121);
														v332 = any(&v331);
														if v332 {
															v335 = v299.wrapping_add(1u32);
															(v298, v299) = (v331, v335);
															continue 'l38;
														} else {
															break 'b46;
														}
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											}
											(((v128.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(v129);
											(((v128.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned((words2(v141)[last(&v122)] as u32));
											(((v128.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned((words2(v143)[last(&v122)] as u32));
											(((v128.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned((words2(v193)[last(&v122)] as u32));
											(((v128.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v200);
											(((v128.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned((words2(v202)[last(&v122)] as u32));
											(((v128.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words2(v204)[last(&v122)] as u32));
											(((v128.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words2(v209)[last(&v122)] as u32));
											return ;
										}
									}
								} else {
									return ;
								}
							}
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
}

/// `bloom_x`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i81bbcc5bd6a96492(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v62: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v37 = clt_r(splat(v23 as u32), v35);
						v38 = and_r(v22, v37);
						v39 = any(&v38);
						if v39 {
							v46 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64)) as u64)), v38);
							v47 = ceq_r(v46, splat(16u32 as u32));
							v48 = v47;
							v49 = and_r(v38, v48);
							v51 = bsl_r(v49, sub_r(v24, splat(1u32 as u32)), v24);
							v54 = bsl_r(v49, ceq_r(v24, splat(0u32 as u32)), v47);
							v55 = and_r(v38, v54);
							v56 = bsl_r(v55, splat(v23 as u32), v25);
							v57 = orr_r(v26, v55);
							v58 = bic_r(v38, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v23.wrapping_add(1u32);
								(v22, v23, v24, v25, v26) = (v58, v62, v51, v56, v57);
								continue 'l3;
							} else {
								(v29, v30) = (v57, v56);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v1, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v20 = v32;
				break 'b4;
			}
		} else {
			v18 = i56dee4decd6a28aa(cx, fp.wrapping_add(0), v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `k0_reindex`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i81ef402f12ed6b25(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) {
	let mut v6: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v52: R<2>;
	let mut v56: u64;
	let mut v66: u32;
	let mut v67: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v95: u32;
	let mut v103: u32;
	let mut v107: u32;
	let mut v118: u32;
	let mut v128: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v138: u32;
	let mut v140: u32;
	v6 = k;
	v23 = a0.wrapping_add(352u64);
	v24 = (((v23 as u64)) as *const u64).read_unaligned();
	v26 = 384u32.wrapping_add(((v24 as u32)));
	(v28, v29) = (v6, a2);
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v39 = clt_r(v29, splat(a1 as u32));
				v40 = and_r(v28, v39);
				v41 = any(&v40);
				if v41 {
					v44 = v26.wrapping_add(32u32);
					v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), v29));
					{ let i = words2(v46); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v41 {
						v52 = add_r(v29, splat(a3 as u32));
						(v28, v29) = (v40, v52);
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
		'b13: {
			v34 = ceq_r(a2, splat(0u32 as u32));
			v35 = and_r(v6, v34);
			v36 = any(&v35);
			if v36 {
				'b15: {
					v56 = a0.wrapping_add(((v26 as u64)));
					(((v56 as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v26.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
					if v36 {
						v66 = 0u32;
						'l14: loop {
							v67 = v56.wrapping_add(8u64);
							(((v67.wrapping_add(((2u32.wrapping_mul(v66) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
							if v36 {
								v95 = v66.wrapping_add(1u32);
								if v36 {
									if ((v95 < 4u32)) {
										v66 = v95;
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				(((a0.wrapping_add(((v26.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a1);
				(((a0.wrapping_add(((v26.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v81 = v26.wrapping_add(32u32);
				(((v23 as u64)) as *mut u64).write_unaligned(((v81.wrapping_add(4u32.wrapping_mul(a1)).wrapping_sub(384u32) as u64)));
				v87 = a0.wrapping_add(360u64);
				(((v87 as u64)) as *mut u64).write_unaligned(((v26 as u64)));
				(((a0.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
				if v36 {
					if ((384u32 < v26)) {
						v103 = 384u32;
						'l26: loop {
							'b31: {
								v107 = (((a0.wrapping_add(((v103.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v107 <= 4u32)) {
									v118 = (((a0.wrapping_add(((v103 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v118 != 4294967295u32)) {
										i8c2c1ad0f496978c(cx, fp.wrapping_add(2048), v35, a0, v103);
										break 'b31;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							if v36 {
								v128 = (((a0.wrapping_add(((v103.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v132 = (((a0.wrapping_add(((v103.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
								v133 = v103.wrapping_add(32u32);
								v135 = 4u32.wrapping_mul(v128).wrapping_add(7u32);
								v138 = v133.wrapping_add(((v135 & ((!7u32)))));
								v140 = v138.wrapping_add(8u32.wrapping_mul(v132));
								if v36 {
									if ((v140 < v26)) {
										v103 = v140;
										continue 'l26;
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
		return ;
	}
}

/// `order_rank_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i821e8110b5a09689(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v4: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: R<2>;
	let mut v112: u32;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	v4 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(47104);
	ifda0216f638d56dc(cx, fp.wrapping_add(30208), v4, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v4) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = ic2c17aa8155b9af3(cx, fp.wrapping_add(30208), v4, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = ib9bd12cf59c960a7(cx, fp.wrapping_add(30208), v4, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v4, v96);
			v98 = bic_r(v4, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 144);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(44544);
				ife3b78ebe7920a39(cx, fp.wrapping_add(30208), v98, v48, v63, v66, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(108u64)) as *const u8, iota(0), 144);
				v109 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v110 = if4efe24dd03617c6(cx, fp.wrapping_add(30208), v98, v48, v109);
				v111 = idf08181d112495aa(cx, fp.wrapping_add(30208), v98, v101);
				v112 = (((fp as u64).wrapping_add(19968).wrapping_add(108u64).wrapping_add(first(&v98) as u64 * 144)) as *const u32).read_unaligned();
				v113 = id10899d5fc0c58dc(cx, fp.wrapping_add(30208), v98, v101, v112, v89);
				v115 = add_r(v111, mul_r(splat(4u32 as u32), v113));
				v117 = add64(splat64(v110 as u64), cat_w(v115, R([vdupq_n_u32(0); 2])));
				v118 = fla((fp as u64).wrapping_add(20012), 144);
				v119 = ld_u32(((fp as u64).wrapping_add(20012)) as *const u8, iota(0), 144);
				stg_u32_o((0u64.wrapping_add((v110 as u64))) as *mut u8, v115, 1, v98, add_r(v119, v89));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `src_place`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8220485a18b0a247(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v36: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v59: R<2>;
	let mut v64: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v97: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v68: R<2>;
	v0 = k;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(({ let w0 = words2(a5); let w1 = words2(v12); let mut _o = [0u32; 8]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }), v12);
	v16 = mul_r(({ let w0 = words2(a5); let w1 = words2(a4); let mut _o = [0u32; 8]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }), a4);
	v21 = lda_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v0);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33) = (v0, v14, v23);
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = clt_r(v32, v29);
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b10: {
						v45 = ceq_r(v32, v16);
						v46 = and_r(v40, v45);
						v47 = bic_r(v40, v46);
						v48 = any(&v47);
						if v48 {
							v53 = clt_r(sub_r(v29, v32), a4);
							v54 = bic_r(v47, v53);
							v56 = bsl_r(v54, add_r(v32, a4), v29);
							(v61, v62, v63) = (v47, v32, v56);
							'l9: loop {
								'b17: {
									v64 = any(&v61);
									if v64 {
										v71 = clt_r(v62, v63);
										v72 = and_r(v61, v71);
										v73 = any(&v72);
										if v73 {
											v77 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v62, v63).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
											v82 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v77)), R([vdupq_n_u32(0); 2]))), v72);
											v83 = i7f75e736a03ac7c5(cx, fp.wrapping_add(19456), v72, a0, v82, v21);
											v84 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
											v85 = ceq_r(v83, splat((0i64 as i32) as u32));
											v89 = orr_r(v84, and_r(v85, clt_r(v82, v21)));
											v90 = and_r(v72, v89);
											v91 = bic_r(v72, v89);
											v93 = bsl_r(v90, add_r(v77, splat(1u32 as u32)), v62);
											v94 = bsl_r(v91, v77, v63);
											(v61, v62, v63) = (v72, v93, v94);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v68 = bsl_r(v47, add_r(v33, sub_r(v62, v32)), v33);
								v59 = v68;
								break 'b10;
							}
						} else {
							v59 = v33;
							break 'b10;
						}
					}
					if v41 {
						v97 = add_r(v32, a4);
						(v31, v32, v33) = (v40, v97, v59);
						continue 'l1;
					} else {
						v36 = v59;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

