//! `label_leaves` at 8 lanes (2 registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;

/// Each lane's 64-bit value of its halves' registers, and back.
#[inline(always)]
unsafe fn l64(a: R<4>) -> [u64; 8] {
	let x = words4(a);
	core::array::from_fn(|j| x[j] as u64 | (x[j + 8] as u64) << 32)
}
#[inline(always)]
unsafe fn r64(a: [u64; 8]) -> R<4> {
	regs4(core::array::from_fn(|j| if j < 8 { a[j] as u32 } else { (a[j - 8] >> 32) as u32 }))
}
/// The first lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn first(k: &R<2>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { b.trailing_zeros() as usize }
}
/// The last lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn last(k: &R<2>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { 31 - b.leading_zeros() as usize }
}
/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.
#[inline(always)]
unsafe fn base_on(k: &R<2>, b: u64) -> *const u8 {
	if any(k) { b as *const u8 } else { NO_LANE.as_ptr() }
}
/// Each lane's address: base `b` and its index of `i` times `s`.
#[inline(always)]
unsafe fn at(b: u64, i: R<2>, s: u64) -> [u64; 8] {
	let i = words2(i);
	core::array::from_fn(|j| b.wrapping_add((i[j] as u64).wrapping_mul(s)))
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
unsafe fn ld64n(b: u64) -> R<4> {
	r64(core::array::from_fn(|j| (b.wrapping_add(8 * j as u64) as *const u64).read_unaligned()))
}
#[inline(always)]
unsafe fn st64n(b: u64, v: R<4>) {
	let a = l64(v);
	for j in 0..8 {
		(b.wrapping_add(8 * j as u64) as *mut u64).write_unaligned(a[j]);
	}
}
/// Each lane's address `b` and its lane times `s`, as lanes of 64 bits.
#[inline(always)]
unsafe fn fla(b: u64, s: u64) -> R<4> {
	r64(core::array::from_fn(|j| b.wrapping_add((j as u64).wrapping_mul(s))))
}
/// Each running lane of `k`'s `n` bytes copied from `f[j]` to `t[j]`, in lane order.
#[inline(always)]
unsafe fn cpy(t: [u64; 8], f: [u64; 8], k: &R<2>, n: usize) {
	let b = bits(k);
	for j in 0..8 {
		if b >> j & 1 != 0 {
			core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, n);
		}
	}
}
/// Each running lane of `k`'s `n` bytes at `t[j]` zeroed.
#[inline(always)]
unsafe fn zro(t: [u64; 8], k: &R<2>, n: usize) {
	let b = bits(k);
	for j in 0..8 {
		if b >> j & 1 != 0 {
			core::ptr::write_bytes(t[j] as *mut u8, 0, n);
		}
	}
}
/// Lanes' places a block: lane `j`'s `n` bytes at `t + j n`, from `f + j n`. Every lane of `k` running, one copy of the
/// block; else each running lane's.
#[inline(always)]
unsafe fn cpyb(t: u64, f: u64, k: &R<2>, n: usize) {
	if all(k) {
		core::ptr::copy(f as *const u8, t as *mut u8, 8 * n);
	} else {
		let mut b = bits(k);
		while b != 0 {
			let j = b.trailing_zeros() as usize;
			core::ptr::copy((f as usize).wrapping_add(j.wrapping_mul(n)) as *const u8, (t as usize).wrapping_add(j.wrapping_mul(n)) as *mut u8, n);
			b &= b - 1;
		}
	}
}
/// Lanes' places a block (`cpyb`) zeroed.
#[inline(always)]
unsafe fn zrob(t: u64, k: &R<2>, n: usize) {
	if all(k) {
		core::ptr::write_bytes(t as *mut u8, 0, 8 * n);
	} else {
		let mut b = bits(k);
		while b != 0 {
			let j = b.trailing_zeros() as usize;
			core::ptr::write_bytes((t as usize).wrapping_add(j.wrapping_mul(n)) as *mut u8, 0, n);
			b &= b - 1;
		}
	}
}
/// A thread's frames for a kernel's entry, at least `need` bytes: one buffer for every kernel (an entry runs no other).
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn scratch(need: usize) -> *mut u8 {
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	SCRATCH.with(|s| {
		let mut s = s.borrow_mut();
		s.reserve(need);
		s.as_mut_ptr()
	})
}

/// What a function of the kernel reads of its launch: its group's, its chunk's first thread, its lanes' frame, the
/// group's threadgroup memory, the kernel's arguments.
#[derive(Clone, Copy)]
pub(super) struct Cx<'a> {
	pub(super) l: &'a Launch,
	pub(super) lid0: u32,
	pub(super) fp: *mut u8,
	pub(super) tg: *mut u8,
	pub(super) argv: *const *const u8,
}

/// `tape_next`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b1_tape_next(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v77: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v85: u64;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<4>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v115: R<4>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: bool;
	let mut v186: R<2>;
	let mut v182: u64;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v228: R<2>;
	let mut v224: u64;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	'b5: {
		v6 = k;
		v16 = fla((cx.fp as u64).wrapping_add(0), 152);
		cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v6, 152);
		v18 = ld_u64(((cx.fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v19 = add64(v16, splat64(16u64 as u64));
		v20 = fla((cx.fp as u64).wrapping_add(8), 152);
		v21 = ld_u64(((cx.fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v22 = (((cx.fp as u64).wrapping_add(8).wrapping_add(first(&v6) as u64 * 152)) as *const u64).read_unaligned();
		v24 = ceq_r(a1, splat(0u32 as u32));
		v25 = and_r(v6, v24);
		v26 = (4294967295u32 as u64);
		v27 = bic_r(v6, v25);
		v28 = any(&v27);
		if v28 {
			v30 = sub_r(a1, splat(1u32 as u32));
			v31 = b8_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v27, v18, v19, v22, 0u32, v30);
			v34 = eq64(and_r(v31, splat64(1u64 as u64)), splat64(0u64 as u64));
			v35 = and_r(v27, v34);
			v37 = bsl_w(v35, cat_w(v30, R([vdupq_n_u32(0); 2])), splat64(v26 as u64));
			v38 = orr_r(v25, v35);
			v39 = bic_r(v27, v38);
			v40 = any(&v39);
			if v40 {
				v44 = lo::<2, 4>(shr64(v31, (2u64 as u32) % 64));
				v47 = cge_r(sub_r(v44, splat(1u32 as u32)), a1);
				v48 = and_r(v39, v47);
				v49 = bsl_w(v48, splat64(v26 as u64), v37);
				v50 = orr_r(v38, v48);
				v51 = bic_r(v39, v50);
				v52 = any(&v51);
				if v52 {
					v55 = sub_r(a1, v44);
					v58 = ne64(and_r(v31, splat64(2u64 as u64)), splat64(0u64 as u64));
					v59 = and_r(v51, v58);
					v60 = cat_w(v55, R([vdupq_n_u32(0); 2]));
					v61 = bsl_w(v59, v60, v49);
					v62 = orr_r(v50, v59);
					v63 = bic_r(v51, v62);
					v65 = ceq_r(v55, splat(0u32 as u32));
					v66 = and_r(v63, v65);
					v67 = bsl_w(v66, splat64(v26 as u64), v61);
					v68 = orr_r(v62, v66);
					v69 = bic_r(v63, v68);
					v72 = bsl_w(v69, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v60), v67);
					(v75, v76) = (v6, v72);
					break 'b5;
				} else {
					(v75, v76) = (v6, v49);
					break 'b5;
				}
			} else {
				(v75, v76) = (v6, v37);
				break 'b5;
			}
		} else {
			(v75, v76) = (v6, splat64(v26 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v77 = any(&v75);
			if v77 {
				v85 = 1u64.wrapping_shl(32u64 as u32);
				v88 = ne64(and_r(v76, splat64(v85 as u64)), splat64(0u64 as u64));
				v89 = and_r(v75, v88);
				v90 = any(&v89);
				if v90 {
					'b19: {
						v93 = lo::<2, 4>(v76);
						v95 = ceq_r(v93, splat(0u32 as u32));
						v96 = and_r(v89, v95);
						v97 = bic_r(v89, v96);
						v98 = any(&v97);
						if v98 {
							v101 = sub_r(v93, splat(1u32 as u32));
							v102 = b8_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v97, v18, v19, v22, 0u32, v101);
							v105 = eq64(and_r(v102, splat64(1u64 as u64)), splat64(0u64 as u64));
							v106 = and_r(v97, v105);
							v108 = bsl_w(v106, cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(v26 as u64));
							v109 = orr_r(v96, v106);
							v110 = bic_r(v97, v109);
							v111 = any(&v110);
							if v111 {
								v118 = lo::<2, 4>(shr64(v102, (2u64 as u32) % 64));
								v121 = cge_r(sub_r(v118, splat(1u32 as u32)), v93);
								v122 = and_r(v110, v121);
								v123 = bsl_w(v122, splat64(v26 as u64), v108);
								v124 = orr_r(v109, v122);
								v125 = bic_r(v110, v124);
								v126 = any(&v125);
								if v126 {
									v129 = sub_r(v93, v118);
									v132 = ne64(and_r(v102, splat64(2u64 as u64)), splat64(0u64 as u64));
									v133 = and_r(v125, v132);
									v134 = cat_w(v129, R([vdupq_n_u32(0); 2]));
									v135 = bsl_w(v133, v134, v123);
									v136 = orr_r(v124, v133);
									v137 = bic_r(v125, v136);
									v139 = ceq_r(v129, splat(0u32 as u32));
									v140 = and_r(v137, v139);
									v141 = bsl_w(v140, splat64(v26 as u64), v135);
									v142 = orr_r(v136, v140);
									v143 = bic_r(v137, v142);
									v145 = bsl_w(v143, orr_r(splat64(v85 as u64), v134), v141);
									v114 = v145;
									break 'b19;
								} else {
									v114 = v123;
									break 'b19;
								}
							} else {
								v114 = v108;
								break 'b19;
							}
						} else {
							v114 = splat64(v26 as u64);
							break 'b19;
						}
					}
					v115 = bsl_w(v89, v114, v76);
					(v75, v76) = (v89, v115);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		'b22: {
			v79 = lo::<2, 4>(v76);
			v81 = ceq_r(v79, splat(4294967295u32 as u32));
			v82 = bic_r(v6, v81);
			v83 = any(&v82);
			if v83 {
				'b25: {
					v148 = b8_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v82, v18, v19, v22, 0u32, v79);
					v150 = v148;
					v153 = ne64(and_r(v150, splat64(1u64 as u64)), splat64(0u64 as u64));
					v154 = bic_r(v82, v153);
					v155 = any(&v154);
					if v155 {
						v161 = lo::<2, 4>(shr64(v150, (1u64 as u32) % 64));
						v163 = clt_r(v161, splat(1u32 as u32));
						v164 = bic_r(v154, v163);
						v166 = bsl_r(v154, bsl_r(v164, v161, splat(1u32 as u32)), splat(1u32 as u32));
						v169 = v166;
						break 'b25;
					} else {
						v169 = splat(1u32 as u32);
						break 'b25;
					}
				}
				'b28: {
					v170 = add_r(v79, v169);
					v171 = add_r(v79, splat(1u32 as u32));
					v173 = clt_r(v170, v171);
					v174 = bic_r(v82, v173);
					v175 = bsl_r(v174, v170, v171);
					v177 = false;
					if v177 {
						v186 = splat(16u32 as u32);
						break 'b28;
					} else {
						v182 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v184 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v182 as u64))) as *const u8, iota(0), 152);
						v186 = v184;
						break 'b28;
					}
				}
				'b31: {
					v188 = clt_r(v175, v186);
					v189 = bic_r(v82, v188);
					v190 = bsl_r(v189, v186, v175);
					v192 = clt_r(v190, v171);
					v193 = bic_r(v82, v192);
					v194 = bsl_r(v193, v190, v171);
					v195 = b8_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v82, v18, v19, v22, 0u32, a1);
					v197 = v195;
					v200 = ne64(and_r(v197, splat64(1u64 as u64)), splat64(0u64 as u64));
					v201 = bic_r(v82, v200);
					v202 = any(&v201);
					if v202 {
						v205 = lo::<2, 4>(shr64(v197, (1u64 as u32) % 64));
						v207 = clt_r(v205, splat(1u32 as u32));
						v208 = bic_r(v201, v207);
						v210 = bsl_r(v201, bsl_r(v208, v205, splat(1u32 as u32)), splat(1u32 as u32));
						v213 = v210;
						break 'b31;
					} else {
						v213 = splat(1u32 as u32);
						break 'b31;
					}
				}
				'b34: {
					v214 = add_r(a1, v213);
					v215 = add_r(a1, splat(1u32 as u32));
					v217 = clt_r(v214, v215);
					v218 = bic_r(v82, v217);
					v219 = bsl_r(v218, v214, v215);
					if v177 {
						v228 = splat(16u32 as u32);
						break 'b34;
					} else {
						v224 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v226 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v224 as u64))) as *const u8, iota(0), 152);
						v228 = v226;
						break 'b34;
					}
				}
				v230 = clt_r(v219, v228);
				v231 = bic_r(v82, v230);
				v232 = bsl_r(v231, v228, v219);
				v234 = clt_r(v232, v215);
				v235 = bic_r(v82, v234);
				v236 = bsl_r(v235, v232, v215);
				v238 = clt_r(v236, v194);
				v239 = bic_r(v82, v238);
				v241 = bsl_r(v82, bsl_r(v239, splat(4294967295u32 as u32), v236), splat(4294967295u32 as u32));
				v158 = v241;
				break 'b22;
			} else {
				v158 = splat(4294967295u32 as u32);
				break 'b22;
			}
		}
		return v158;
	}
}

/// `tape_next_in`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b2_tape_next_in(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b3: {
		v2 = k;
		v12 = fla((cx.fp as u64).wrapping_add(0), 152);
		cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v2, 152);
		v14 = ld_u64(((cx.fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v15 = add64(v12, splat64(16u64 as u64));
		v16 = fla((cx.fp as u64).wrapping_add(8), 152);
		v17 = ld_u64(((cx.fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v18 = (((cx.fp as u64).wrapping_add(8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v19 = b8_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v2, v14, v15, v18, 0u32, a1);
		v22 = ne64(and_r(v19, splat64(1u64 as u64)), splat64(0u64 as u64));
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lo::<2, 4>(shr64(v19, (1u64 as u32) % 64));
			v29 = clt_r(v27, splat(1u32 as u32));
			v30 = bic_r(v23, v29);
			v32 = bsl_r(v23, bsl_r(v30, v27, splat(1u32 as u32)), splat(1u32 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v36 = add_r(a1, v35);
	v37 = add_r(a1, splat(1u32 as u32));
	v39 = clt_r(v36, v37);
	v40 = bic_r(v2, v39);
	v41 = bsl_r(v40, v36, v37);
	v44 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
	v46 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 152);
	v48 = clt_r(v41, v46);
	v49 = bic_r(v2, v48);
	v50 = bsl_r(v49, v46, v41);
	v52 = clt_r(v50, v37);
	v53 = bic_r(v2, v52);
	v54 = bsl_r(v53, v50, v37);
	v56 = clt_r(v54, a2);
	v57 = bic_r(v2, v56);
	return bsl_r(v57, splat(4294967295u32 as u32), v54);
}

/// `tape_end_of`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b3_tape_end_of(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b3: {
		v2 = k;
		v10 = fla((cx.fp as u64).wrapping_add(0), 152);
		cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v2, 152);
		v12 = ld_u64(((cx.fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v13 = add64(v10, splat64(16u64 as u64));
		v14 = fla((cx.fp as u64).wrapping_add(8), 152);
		v15 = ld_u64(((cx.fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v16 = (((cx.fp as u64).wrapping_add(8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v17 = b8_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v12, v13, v16, 0u32, a1);
		v20 = ne64(and_r(v17, splat64(1u64 as u64)), splat64(0u64 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = lo::<2, 4>(shr64(v17, (1u64 as u32) % 64));
			v27 = clt_r(v25, splat(1u32 as u32));
			v28 = bic_r(v21, v27);
			v30 = bsl_r(v21, bsl_r(v28, v25, splat(1u32 as u32)), splat(1u32 as u32));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v34 = add_r(a1, v33);
	v35 = add_r(a1, splat(1u32 as u32));
	v37 = clt_r(v34, v35);
	v38 = bic_r(v2, v37);
	v39 = bsl_r(v38, v34, v35);
	v42 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
	v44 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v42 as u64))) as *const u8, iota(0), 152);
	v46 = clt_r(v39, v44);
	v47 = bic_r(v2, v46);
	v48 = bsl_r(v47, v44, v39);
	v50 = clt_r(v48, v35);
	v51 = bic_r(v2, v50);
	return bsl_r(v51, v48, v35);
}

/// `tape_first_child`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b4_tape_first_child(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	'b3: {
		v2 = k;
		v9 = fla((cx.fp as u64).wrapping_add(0), 152);
		cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v2, 152);
		v11 = ld_u64(((cx.fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v12 = add64(v9, splat64(16u64 as u64));
		v13 = fla((cx.fp as u64).wrapping_add(8), 152);
		v14 = ld_u64(((cx.fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v15 = (((cx.fp as u64).wrapping_add(8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v16 = b8_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v11, v12, v15, 0u32, a1);
		v19 = ne64(and_r(v16, splat64(1u64 as u64)), splat64(0u64 as u64));
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			v24 = lo::<2, 4>(shr64(v16, (1u64 as u32) % 64));
			v26 = clt_r(v24, splat(1u32 as u32));
			v27 = bic_r(v20, v26);
			v29 = bsl_r(v20, bsl_r(v27, v24, splat(1u32 as u32)), splat(1u32 as u32));
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v34 = cgt_r(v32, splat(1u32 as u32));
	v35 = bic_r(v2, v34);
	return bsl_r(v35, splat(4294967295u32 as u32), add_r(a1, splat(1u32 as u32)));
}

/// `tape_size`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b5_tape_size(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v5: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	v0 = k;
	v4 = 0u32;
	v5 = fla((cx.fp as u64).wrapping_add(0), 152);
	cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v0, 152);
	v7 = ld_u64(((cx.fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
	v8 = add64(v5, splat64(16u64 as u64));
	v9 = fla((cx.fp as u64).wrapping_add(8), 152);
	v10 = ld_u64(((cx.fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
	v11 = (((cx.fp as u64).wrapping_add(8).wrapping_add(first(&v0) as u64 * 152)) as *const u64).read_unaligned();
	(v13, v14, v15) = (v0, v0, splat(v4 as u32));
	'l1: loop {
		v16 = any(&v13);
		if v16 {
			v18 = iota(cx.lid0 % 32);
			v19 = (words2(v18)[first(&v13) & 7] as u32);
			v21 = ceq_r(v18, splat(v19 as u32));
			v22 = and_r(v13, v21);
			v23 = (((cx.fp as u64).wrapping_add(0).wrapping_add(first(&v22) as u64 * 152)) as *const u64).read_unaligned();
			v24 = (l64(v8)[first(&v22) & 7] as u64);
			v25 = (words2(a1)[first(&v22) & 7] as u32);
			v26 = b12_clif_tape_size(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v22, v23, v24, v11, v25);
			v27 = bsl_r(v22, splat(v26 as u32), v15);
			v28 = bic_r(v13, v22);
			(v13, v14, v15) = (v28, v22, v27);
			continue 'l1;
		} else {
			return v15;
		}
	}
}

/// `tape_number`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b6_tape_number(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v11: R<2>;
	let mut v24: u64;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v63: u64;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v85: R<2>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v94: R<2>;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v108: u64;
	let mut v110: R<2>;
	let mut v113: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v132: R<2>;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v159: R<2>;
	let mut v172: R<4>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v175: R<2>;
	let mut v185: R<4>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v194: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v207: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v224: R<4>;
	let mut v225: u64;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v230: R<4>;
	let mut v232: R<4>;
	let mut v234: R<4>;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v267: R<2>;
	let mut v263: u64;
	let mut v265: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v278: R<4>;
	let mut v282: R<4>;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v296: R<4>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: u64;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v323: R<2>;
	let mut v319: u64;
	let mut v321: R<2>;
	let mut v327: R<2>;
	'b5: {
		v11 = k;
		v24 = 0u64;
		v32 = fla((cx.fp as u64).wrapping_add(0), 152);
		cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v11, 152);
		v34 = ld_u64(((cx.fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v35 = add64(v32, splat64(16u64 as u64));
		v36 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v39 = ((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v41 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v39 as u64))) as *const u8, iota(0), 152);
		v42 = mul_r(v36, v41);
		v45 = ((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v47 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v45 as u64))) as *const u8, iota(0), 152);
		v48 = add_r(v42, v47);
		v49 = and_r(a1, splat(1023u32 as u32));
		v50 = cat_w(v48, R([vdupq_n_u32(0); 2]));
		v57 = lda_u8(add64(v34, add64(v50, cat_w(v49, R([vdupq_n_u32(0); 2])))), v11);
		v60 = lo::<2, 4>(and_r(cat_w(v57, R([vdupq_n_u32(0); 2])), splat64(255u64 as u64)));
		v63 = ((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v65 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v63 as u64))) as *const u8, iota(0), 152);
		v67 = clt_r(v60, v65);
		v68 = and_r(v11, v67);
		v69 = bic_r(v11, v68);
		v70 = any(&v69);
		if v70 {
			'b6: {
				v73 = false;
				if v73 {
					v85 = splat(16u32 as u32);
					break 'b6;
				} else {
					v81 = ((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
					v83 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v81 as u64))) as *const u8, iota(0), 152);
					v85 = v83;
					break 'b6;
				}
			}
			'b9: {
				if v73 {
					v94 = splat(16u32 as u32);
					break 'b9;
				} else {
					v90 = ((60u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
					v92 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v90 as u64))) as *const u8, iota(0), 152);
					v94 = v92;
					break 'b9;
				}
			}
			'b12: {
				v95 = mul_r(v36, splat(4u32 as u32));
				v96 = cat_w(v94, R([vdupq_n_u32(0); 2]));
				v98 = add64(v96, cat_w(v95, R([vdupq_n_u32(0); 2])));
				if v70 {
					v102 = lda_u32(add64(v34, v98), v69);
					v103 = cat_w(v102, R([vdupq_n_u32(0); 2]));
					v106 = v103;
					break 'b12;
				} else {
					v106 = splat64(v24 as u64);
					break 'b12;
				}
			}
			'b15: {
				v108 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v110 = lo::<2, 4>(and_r(v106, splat64(v108 as u64)));
				v113 = add64(v96, cat_w(add_r(v95, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
				if v70 {
					v117 = lda_u32(add64(v34, v113), v69);
					v118 = cat_w(v117, R([vdupq_n_u32(0); 2]));
					v121 = v118;
					break 'b15;
				} else {
					v121 = splat64(v24 as u64);
					break 'b15;
				}
			}
			'b18: {
				v123 = lo::<2, 4>(and_r(v121, splat64(v108 as u64)));
				if v73 {
					v132 = splat(16u32 as u32);
					break 'b18;
				} else {
					v128 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
					v130 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v128 as u64))) as *const u8, iota(0), 152);
					v132 = v130;
					break 'b18;
				}
			}
			'b23: {
				v135 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v132, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v95);
				v137 = clt_r(splat(4u32 as u32), v135);
				v138 = bic_r(v69, v137);
				v139 = bsl_r(v138, v135, splat(4u32 as u32));
				v141 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v143 = ceq_r(v141, splat(0u32 as u32));
				v144 = bic_r(v69, v143);
				v145 = any(&v144);
				if v145 {
					'b26: {
						v149 = add_r(v110, mul_r(splat(2u32 as u32), sub_r(v141, splat(1u32 as u32))));
						v151 = clt_r(v149, v123);
						v152 = bic_r(v144, v151);
						v153 = bsl_r(v152, v123, v149);
						v154 = cat_w(v85, R([vdupq_n_u32(0); 2]));
						v156 = add64(v154, cat_w(v153, R([vdupq_n_u32(0); 2])));
						if v145 {
							if v145 {
								v179 = lda_u16(add64(v34, v156), v144);
								v180 = cat_w(v179, R([vdupq_n_u32(0); 2]));
								v172 = v180;
								break 'b26;
							} else {
								v172 = splat64(v24 as u64);
								break 'b26;
							}
						} else {
							v172 = splat64(v24 as u64);
							break 'b26;
						}
					}
					v175 = bsl_r(v144, (lo::<2, 4>(and_r(v172, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v159 = v175;
					break 'b23;
				} else {
					v159 = splat(0u32 as u32);
					break 'b23;
				}
			}
			'b31: {
				v161 = add_r(v110, mul_r(splat(2u32 as u32), v141));
				v163 = clt_r(v161, v123);
				v164 = bic_r(v69, v163);
				v165 = bsl_r(v164, v123, v161);
				v166 = cat_w(v85, R([vdupq_n_u32(0); 2]));
				v168 = add64(v166, cat_w(v165, R([vdupq_n_u32(0); 2])));
				if v70 {
					if v70 {
						v198 = lda_u16(add64(v34, v168), v69);
						v199 = cat_w(v198, R([vdupq_n_u32(0); 2]));
						v185 = v199;
						break 'b31;
					} else {
						v185 = splat64(v24 as u64);
						break 'b31;
					}
				} else {
					v185 = splat64(v24 as u64);
					break 'b31;
				}
			}
			v187 = lo::<2, 4>(and_r(v185, splat64(65535u64 as u64)));
			v189 = add_r(v110, mul_r(splat(2u32 as u32), v139));
			v190 = and_r(a1, splat(255u32 as u32));
			v191 = (9259542123273814144u64 as u64);
			v194 = mul64(cat_w(v190, R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
			(v202, v203, v204) = (v69, v159, v159);
			'l32: loop {
				'b37: {
					v205 = any(&v202);
					if v205 {
						v210 = clt_r(v203, v187);
						v211 = and_r(v202, v210);
						v212 = any(&v211);
						if v212 {
							v215 = add_r(v189, v203);
							v217 = clt_r(v215, v123);
							v218 = bic_r(v211, v217);
							v224 = lda_u64(add64(v34, add64(v166, cat_w(bsl_r(v218, v123, v215), R([vdupq_n_u32(0); 2])))), v211);
							v225 = (v191 as u64);
							v226 = orr_r(v224, splat64(v225 as u64));
							v227 = v194;
							v230 = sub64(v226, and_r(v227, splat64(((!v225)) as u64)));
							v232 = and_r(mvn_r(v224), v227);
							v234 = mvn_r(eor_r(v224, v227));
							v238 = and_r(splat64(v225 as u64), orr_r(v232, and_r(v234, mvn_r(v230))));
							v239 = sub_r(v187, v203);
							v241 = cge_r(v239, splat(8u32 as u32));
							v242 = bic_r(v211, v241);
							v250 = bsl_w(v242, and_r(v238, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v239), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v238);
							v251 = { let w0 = l64(v250); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v254 = bsl_r(v211, add_r(v204, (lo::<2, 4>(v251))), v204);
							if v212 {
								v257 = add_r(v203, splat(8u32 as u32));
								(v202, v203, v204) = (v211, v257, v254);
								continue 'l32;
							} else {
								v207 = v254;
								break 'b37;
							}
						} else {
							v207 = v204;
							break 'b37;
						}
					} else {
						v207 = v204;
						break 'b37;
					}
				}
				'b42: {
					if v73 {
						v267 = splat(16u32 as u32);
						break 'b42;
					} else {
						v263 = ((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v265 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v263 as u64))) as *const u8, iota(0), 152);
						v267 = v265;
						break 'b42;
					}
				}
				'b47: {
					v269 = and_r(R(core::array::from_fn(|r| vshlq_u32(v267.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v272 = add_r(v110, mul_r(splat(2u32 as u32), sub_r(v139, splat(1u32 as u32))));
					v274 = clt_r(v272, v123);
					v275 = bic_r(v69, v274);
					v278 = add64(v166, cat_w(bsl_r(v275, v123, v272), R([vdupq_n_u32(0); 2])));
					if v70 {
						if v70 {
							v312 = lda_u16(add64(v34, v278), v69);
							v313 = cat_w(v312, R([vdupq_n_u32(0); 2]));
							v282 = v313;
							break 'b47;
						} else {
							v282 = splat64(v24 as u64);
							break 'b47;
						}
					} else {
						v282 = splat64(v24 as u64);
						break 'b47;
					}
				}
				'b50: {
					v285 = add_r(v189, (lo::<2, 4>(and_r(v282, splat64(65535u64 as u64)))));
					v287 = add_r(v285, mul_r(v207, v269));
					v289 = clt_r(v287, v123);
					v290 = bic_r(v69, v289);
					v296 = lda_u64(add64(v34, add64(v166, cat_w(bsl_r(v290, v123, v287), R([vdupq_n_u32(0); 2])))), v69);
					v298 = cge_r(v269, splat(8u32 as u32));
					v299 = bic_r(v69, v298);
					v300 = (!0u64);
					v307 = lo::<2, 4>(and_r(v296, bsl_w(v299, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v269, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v300 as u64))));
					v308 = sub_r(v60, v65);
					if v73 {
						v323 = splat(16u32 as u32);
						break 'b50;
					} else {
						v319 = ((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v321 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v319 as u64))) as *const u8, iota(0), 152);
						v323 = v321;
						break 'b50;
					}
				}
				v327 = bsl_r(v69, add_r(add_r(v65, mul_r(v308, v323)), v307), v60);
				v76 = v327;
				break 'b5;
			}
		} else {
			v76 = v60;
			break 'b5;
		}
	}
	return v76;
}

/// `tape_parent`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b7_tape_parent(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v72: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<4>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v106: R<4>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<4>;
	'b5: {
		v4 = k;
		v11 = fla((cx.fp as u64).wrapping_add(0), 152);
		cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v4, 152);
		v13 = ld_u64(((cx.fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v14 = add64(v11, splat64(16u64 as u64));
		v15 = fla((cx.fp as u64).wrapping_add(8), 152);
		v16 = ld_u64(((cx.fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v17 = (((cx.fp as u64).wrapping_add(8).wrapping_add(first(&v4) as u64 * 152)) as *const u64).read_unaligned();
		v19 = ceq_r(a1, splat(0u32 as u32));
		v20 = and_r(v4, v19);
		v21 = (4294967295u32 as u64);
		v22 = bic_r(v4, v20);
		v23 = any(&v22);
		if v23 {
			v25 = sub_r(a1, splat(1u32 as u32));
			v26 = b8_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v22, v13, v14, v17, 0u32, v25);
			v29 = eq64(and_r(v26, splat64(1u64 as u64)), splat64(0u64 as u64));
			v30 = and_r(v22, v29);
			v32 = bsl_w(v30, cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(v21 as u64));
			v33 = orr_r(v20, v30);
			v34 = bic_r(v22, v33);
			v35 = any(&v34);
			if v35 {
				v39 = lo::<2, 4>(shr64(v26, (2u64 as u32) % 64));
				v42 = cge_r(sub_r(v39, splat(1u32 as u32)), a1);
				v43 = and_r(v34, v42);
				v44 = bsl_w(v43, splat64(v21 as u64), v32);
				v45 = orr_r(v33, v43);
				v46 = bic_r(v34, v45);
				v47 = any(&v46);
				if v47 {
					v50 = sub_r(a1, v39);
					v53 = ne64(and_r(v26, splat64(2u64 as u64)), splat64(0u64 as u64));
					v54 = and_r(v46, v53);
					v55 = cat_w(v50, R([vdupq_n_u32(0); 2]));
					v56 = bsl_w(v54, v55, v44);
					v57 = orr_r(v45, v54);
					v58 = bic_r(v46, v57);
					v60 = ceq_r(v50, splat(0u32 as u32));
					v61 = and_r(v58, v60);
					v62 = bsl_w(v61, splat64(v21 as u64), v56);
					v63 = orr_r(v57, v61);
					v64 = bic_r(v58, v63);
					v67 = bsl_w(v64, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v55), v62);
					(v70, v71) = (v4, v67);
					break 'b5;
				} else {
					(v70, v71) = (v4, v44);
					break 'b5;
				}
			} else {
				(v70, v71) = (v4, v32);
				break 'b5;
			}
		} else {
			(v70, v71) = (v4, splat64(v21 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v72 = any(&v70);
			if v72 {
				v76 = 1u64.wrapping_shl(32u64 as u32);
				v79 = ne64(and_r(v71, splat64(v76 as u64)), splat64(0u64 as u64));
				v80 = and_r(v70, v79);
				v81 = any(&v80);
				if v81 {
					'b17: {
						v84 = lo::<2, 4>(v71);
						v86 = ceq_r(v84, splat(0u32 as u32));
						v87 = and_r(v80, v86);
						v88 = bic_r(v80, v87);
						v89 = any(&v88);
						if v89 {
							v92 = sub_r(v84, splat(1u32 as u32));
							v93 = b8_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v88, v13, v14, v17, 0u32, v92);
							v96 = eq64(and_r(v93, splat64(1u64 as u64)), splat64(0u64 as u64));
							v97 = and_r(v88, v96);
							v99 = bsl_w(v97, cat_w(v92, R([vdupq_n_u32(0); 2])), splat64(v21 as u64));
							v100 = orr_r(v87, v97);
							v101 = bic_r(v88, v100);
							v102 = any(&v101);
							if v102 {
								v109 = lo::<2, 4>(shr64(v93, (2u64 as u32) % 64));
								v112 = cge_r(sub_r(v109, splat(1u32 as u32)), v84);
								v113 = and_r(v101, v112);
								v114 = bsl_w(v113, splat64(v21 as u64), v99);
								v115 = orr_r(v100, v113);
								v116 = bic_r(v101, v115);
								v117 = any(&v116);
								if v117 {
									v120 = sub_r(v84, v109);
									v123 = ne64(and_r(v93, splat64(2u64 as u64)), splat64(0u64 as u64));
									v124 = and_r(v116, v123);
									v125 = cat_w(v120, R([vdupq_n_u32(0); 2]));
									v126 = bsl_w(v124, v125, v114);
									v127 = orr_r(v115, v124);
									v128 = bic_r(v116, v127);
									v130 = ceq_r(v120, splat(0u32 as u32));
									v131 = and_r(v128, v130);
									v132 = bsl_w(v131, splat64(v21 as u64), v126);
									v133 = orr_r(v127, v131);
									v134 = bic_r(v128, v133);
									v136 = bsl_w(v134, orr_r(splat64(v76 as u64), v125), v132);
									v105 = v136;
									break 'b17;
								} else {
									v105 = v114;
									break 'b17;
								}
							} else {
								v105 = v99;
								break 'b17;
							}
						} else {
							v105 = splat64(v21 as u64);
							break 'b17;
						}
					}
					v106 = bsl_w(v80, v105, v71);
					(v70, v71) = (v80, v106);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		return (lo::<2, 4>(v71));
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b8_clif_f16_get(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v10: R<2>;
	let mut v26: u64;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v73: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v92: R<4>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v107: R<2>;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v118: bool;
	let mut v121: R<4>;
	let mut v111: R<2>;
	let mut v131: R<2>;
	let mut v129: R<2>;
	let mut v132: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v144: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v156: R<4>;
	let mut v158: u64;
	let mut v160: R<2>;
	let mut v163: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v175: bool;
	let mut v184: R<2>;
	let mut v182: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v208: R<4>;
	let mut v211: R<2>;
	let mut v224: R<4>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v220: R<4>;
	let mut v231: R<2>;
	let mut v232: R<4>;
	let mut v227: R<2>;
	let mut v237: R<4>;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: u64;
	let mut v246: R<4>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v259: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v276: R<4>;
	let mut v277: u64;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v282: R<4>;
	let mut v284: R<4>;
	let mut v286: R<4>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v302: R<4>;
	let mut v303: R<4>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v319: R<2>;
	let mut v317: R<2>;
	let mut v321: u32;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v332: R<4>;
	let mut v336: R<4>;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v350: R<4>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v359: R<4>;
	'b3: {
		v10 = k;
		v26 = 0u64;
		v37 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v38 = 4u32.wrapping_mul(a3);
		v40 = and_r(R(core::array::from_fn(|r| vshlq_u32(v37.0[r], vdupq_n_s32(-(((v38 as u32) % 32) as i32))))), splat(15u32 as u32));
		v41 = 1u32.wrapping_add(a3);
		v42 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v47 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v48 = mul_r(v42, v47);
		v53 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v54 = add_r(v48, v53);
		if ((v41 == 0u32)) {
			v73 = v54;
			break 'b3;
		} else {
			'b8: {
				v62 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
				v64 = sub_r(v62, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v66 = clt_r(v64, splat(1024u32 as u32));
				v67 = bic_r(v10, v66);
				v68 = bsl_r(v67, splat(1024u32 as u32), v64);
				v70 = 20u32.wrapping_add(4u32.wrapping_mul(v41));
				if ((v70 == 12u32)) {
					v109 = splat(16u32 as u32);
					break 'b8;
				} else {
					v107 = lda_u32(add64(a1, splat64((((v70.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
					v109 = v107;
					break 'b8;
				}
			}
			v111 = add_r(v54, mul_r(v68, v109));
			v73 = v111;
			break 'b3;
		}
	}
	'b11: {
		v75 = cge_r(v40, splat(8u32 as u32));
		v76 = bic_r(v10, v75);
		v77 = (!0u64);
		v82 = bsl_w(v76, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v40, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v77 as u64));
		v84 = mul_r(and_r(a4, splat(1023u32 as u32)), v40);
		v85 = cat_w(v73, R([vdupq_n_u32(0); 2]));
		v92 = lda_u64(add64(a0, add64(v85, cat_w(v84, R([vdupq_n_u32(0); 2])))), v10);
		v95 = and_r(v92, v82);
		v97 = eq64(v95, v82);
		v98 = and_r(v10, v97);
		v99 = bic_r(v10, v97);
		v100 = any(&v98);
		if v100 {
			'b12: {
				v114 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v115 = 44u32.wrapping_add(v114);
				v116 = (v115 == 12u32);
				v118 = v116;
				if v118 {
					v131 = splat(16u32 as u32);
					break 'b12;
				} else {
					v129 = lda_u32(add64(a1, splat64((((v115.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
					v131 = v129;
					break 'b12;
				}
			}
			'b15: {
				v132 = 60u32.wrapping_add(v114);
				v133 = (v132 == 12u32);
				v135 = v133;
				if v135 {
					v144 = splat(16u32 as u32);
					break 'b15;
				} else {
					v142 = lda_u32(add64(a1, splat64((((v132.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
					v144 = v142;
					break 'b15;
				}
			}
			'b18: {
				v145 = mul_r(v42, splat(4u32 as u32));
				v146 = cat_w(v144, R([vdupq_n_u32(0); 2]));
				v148 = add64(v146, cat_w(v145, R([vdupq_n_u32(0); 2])));
				if v100 {
					v152 = lda_u32(add64(a0, v148), v98);
					v153 = cat_w(v152, R([vdupq_n_u32(0); 2]));
					v156 = v153;
					break 'b18;
				} else {
					v156 = splat64(v26 as u64);
					break 'b18;
				}
			}
			'b21: {
				v158 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v160 = lo::<2, 4>(and_r(v156, splat64(v158 as u64)));
				v163 = add64(v146, cat_w(add_r(v145, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
				if v100 {
					v167 = lda_u32(add64(a0, v163), v98);
					v168 = cat_w(v167, R([vdupq_n_u32(0); 2]));
					v171 = v168;
					break 'b21;
				} else {
					v171 = splat64(v26 as u64);
					break 'b21;
				}
			}
			'b24: {
				v173 = lo::<2, 4>(and_r(v171, splat64(v158 as u64)));
				v175 = false;
				if v175 {
					v184 = splat(16u32 as u32);
					break 'b24;
				} else {
					v182 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
					v184 = v182;
					break 'b24;
				}
			}
			'b29: {
				v187 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v184, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v145);
				v189 = clt_r(splat(4u32 as u32), v187);
				v190 = bic_r(v98, v189);
				v191 = bsl_r(v190, v187, splat(4u32 as u32));
				v193 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v195 = ceq_r(v193, splat(0u32 as u32));
				v196 = bic_r(v98, v195);
				v197 = any(&v196);
				if v197 {
					'b32: {
						v201 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v193, splat(1u32 as u32))));
						v203 = clt_r(v201, v173);
						v204 = bic_r(v196, v203);
						v205 = bsl_r(v204, v173, v201);
						v206 = cat_w(v131, R([vdupq_n_u32(0); 2]));
						v208 = add64(v206, cat_w(v205, R([vdupq_n_u32(0); 2])));
						if v197 {
							if v197 {
								v231 = lda_u16(add64(a0, v208), v196);
								v232 = cat_w(v231, R([vdupq_n_u32(0); 2]));
								v224 = v232;
								break 'b32;
							} else {
								v224 = splat64(v26 as u64);
								break 'b32;
							}
						} else {
							v224 = splat64(v26 as u64);
							break 'b32;
						}
					}
					v227 = bsl_r(v196, (lo::<2, 4>(and_r(v224, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v211 = v227;
					break 'b29;
				} else {
					v211 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v213 = add_r(v160, mul_r(splat(2u32 as u32), v193));
				v215 = clt_r(v213, v173);
				v216 = bic_r(v98, v215);
				v217 = bsl_r(v216, v173, v213);
				v218 = cat_w(v131, R([vdupq_n_u32(0); 2]));
				v220 = add64(v218, cat_w(v217, R([vdupq_n_u32(0); 2])));
				if v100 {
					if v100 {
						v250 = lda_u16(add64(a0, v220), v98);
						v251 = cat_w(v250, R([vdupq_n_u32(0); 2]));
						v237 = v251;
						break 'b37;
					} else {
						v237 = splat64(v26 as u64);
						break 'b37;
					}
				} else {
					v237 = splat64(v26 as u64);
					break 'b37;
				}
			}
			v239 = lo::<2, 4>(and_r(v237, splat64(65535u64 as u64)));
			v241 = add_r(v160, mul_r(splat(2u32 as u32), v191));
			v242 = and_r(a4, splat(255u32 as u32));
			v243 = (9259542123273814144u64 as u64);
			v246 = mul64(cat_w(v242, R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
			(v254, v255, v256) = (v98, v211, v211);
			'l38: loop {
				'b43: {
					v257 = any(&v254);
					if v257 {
						v262 = clt_r(v255, v239);
						v263 = and_r(v254, v262);
						v264 = any(&v263);
						if v264 {
							v267 = add_r(v241, v255);
							v269 = clt_r(v267, v173);
							v270 = bic_r(v263, v269);
							v276 = lda_u64(add64(a0, add64(v218, cat_w(bsl_r(v270, v173, v267), R([vdupq_n_u32(0); 2])))), v263);
							v277 = (v243 as u64);
							v278 = orr_r(v276, splat64(v277 as u64));
							v279 = v246;
							v282 = sub64(v278, and_r(v279, splat64(((!v277)) as u64)));
							v284 = and_r(mvn_r(v276), v279);
							v286 = mvn_r(eor_r(v276, v279));
							v290 = and_r(splat64(v277 as u64), orr_r(v284, and_r(v286, mvn_r(v282))));
							v291 = sub_r(v239, v255);
							v293 = cge_r(v291, splat(8u32 as u32));
							v294 = bic_r(v263, v293);
							v302 = bsl_w(v294, and_r(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v291), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v290);
							v303 = { let w0 = l64(v302); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v306 = bsl_r(v263, add_r(v256, (lo::<2, 4>(v303))), v256);
							if v264 {
								v309 = add_r(v255, splat(8u32 as u32));
								(v254, v255, v256) = (v263, v309, v306);
								continue 'l38;
							} else {
								v259 = v306;
								break 'b43;
							}
						} else {
							v259 = v256;
							break 'b43;
						}
					} else {
						v259 = v256;
						break 'b43;
					}
				}
				'b48: {
					if v175 {
						v319 = splat(16u32 as u32);
						break 'b48;
					} else {
						v317 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
						v319 = v317;
						break 'b48;
					}
				}
				'b53: {
					v321 = (v114.wrapping_add(16u32) & 31u32);
					v323 = and_r(R(core::array::from_fn(|r| vshlq_u32(v319.0[r], vdupq_n_s32(-(((v321 as u32) % 32) as i32))))), splat(15u32 as u32));
					v326 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v191, splat(1u32 as u32))));
					v328 = clt_r(v326, v173);
					v329 = bic_r(v98, v328);
					v332 = add64(v218, cat_w(bsl_r(v329, v173, v326), R([vdupq_n_u32(0); 2])));
					if v100 {
						if v100 {
							v363 = lda_u16(add64(a0, v332), v98);
							v364 = cat_w(v363, R([vdupq_n_u32(0); 2]));
							v336 = v364;
							break 'b53;
						} else {
							v336 = splat64(v26 as u64);
							break 'b53;
						}
					} else {
						v336 = splat64(v26 as u64);
						break 'b53;
					}
				}
				v339 = add_r(v241, (lo::<2, 4>(and_r(v336, splat64(65535u64 as u64)))));
				v341 = add_r(v339, mul_r(v259, v323));
				v343 = clt_r(v341, v173);
				v344 = bic_r(v98, v343);
				v350 = lda_u64(add64(a0, add64(v218, cat_w(bsl_r(v344, v173, v341), R([vdupq_n_u32(0); 2])))), v98);
				v352 = cge_r(v323, splat(8u32 as u32));
				v353 = bic_r(v98, v352);
				v359 = and_r(v350, bsl_w(v353, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v323, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v77 as u64)));
				v121 = v359;
				break 'b11;
			}
		} else {
			v121 = splat64(v26 as u64);
			break 'b11;
		}
	}
	return bsl_w(v99, v95, v121);
}

/// `tape_code`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b9_tape_code(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<4>;
	let mut v7: R<2>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	v0 = k;
	v5 = lda_u64(a0, v0);
	v7 = lda_u32(add64(a0, splat64(100u64 as u64)), v0);
	v10 = add64(v5, sx64(v7));
	v11 = b6_tape_number(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
	return add64(v10, mul64(cat_w(v11, R([vdupq_n_u32(0); 2])), splat64(24u64 as u64)));
}

/// `tape_siblings_end`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b10_tape_siblings_end(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	'b3: {
		v0 = k;
		v5 = b7_tape_parent(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a1);
		v7 = ceq_r(v5, splat(4294967295u32 as u32));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = b3_tape_end_of(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v8, a0, v5);
			v12 = bsl_r(v8, v11, splat(0u32 as u32));
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v15;
}

/// `tape_flags`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b11_tape_flags(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<4>;
	let mut v6: R<2>;
	v0 = k;
	v4 = b9_tape_code(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
	v6 = lda_u8(add64(v4, splat64(4u64 as u64)), v0);
	return v6;
}

/// `clif_tape_size`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b12_clif_tape_size(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v18: u32;
	let mut v15: u32;
	'b3: {
		v2 = k;
		v9 = b13_clif_f16_get(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, a0, a1, a2, 0u32, a3);
		if ((((v9 & 1u64)) != 0u64)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v15 = (v9.wrapping_shr(1u64 as u32) as u32);
			if ((v15 < 1u32)) {
				v18 = 1u32;
				break 'b3;
			} else {
				v18 = v15;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b13_clif_f16_get(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v10: R<2>;
	let mut v26: u64;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v73: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v70: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: u64;
	let mut v92: u64;
	let mut v95: u64;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: u32;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v120: u64;
	let mut v111: u32;
	let mut v130: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v142: u32;
	let mut v140: u32;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v154: u64;
	let mut v156: u64;
	let mut v158: u32;
	let mut v161: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: bool;
	let mut v181: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: u32;
	let mut v190: u32;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v198: u32;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: u64;
	let mut v208: u32;
	let mut v221: u64;
	let mut v210: u32;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u64;
	let mut v228: u16;
	let mut v229: u64;
	let mut v224: u32;
	let mut v234: u64;
	let mut v247: u16;
	let mut v248: u64;
	let mut v236: u32;
	let mut v238: u32;
	let mut v239: u32;
	let mut v240: u64;
	let mut v243: u64;
	let mut v251: R<2>;
	let mut v252: u32;
	let mut v253: u32;
	let mut v254: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v256: u32;
	let mut v264: u32;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v273: u64;
	let mut v274: u64;
	let mut v275: u64;
	let mut v276: u64;
	let mut v279: u64;
	let mut v281: u64;
	let mut v283: u64;
	let mut v287: u64;
	let mut v288: u32;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v300: u64;
	let mut v303: u32;
	let mut v306: u32;
	let mut v316: u32;
	let mut v314: u32;
	let mut v320: u32;
	let mut v323: u32;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v329: u64;
	let mut v333: u64;
	let mut v360: u16;
	let mut v361: u64;
	let mut v336: u32;
	let mut v338: u32;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v347: u64;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v356: u64;
	'b3: {
		v10 = k;
		v26 = 0u64;
		v37 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v37.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v41 = 1u32.wrapping_add(a3);
		v42 = a4.wrapping_shr(10u32 as u32);
		v47 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v48 = v42.wrapping_mul(v47);
		v53 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v54 = v48.wrapping_add(v53);
		if ((v41 == 0u32)) {
			v73 = v54;
			break 'b3;
		} else {
			'b8: {
				v62 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v64 = v62.wrapping_sub(v42.wrapping_shl(10u32 as u32));
				v66 = splat(if ((v64 < 1024u32)) { u32::MAX } else { 0 });
				v67 = bic_r(v10, v66);
				v68 = if any(&v67) { 1024u32 } else { v64 };
				v70 = 20u32.wrapping_add(4u32.wrapping_mul(v41));
				if ((v70 == 12u32)) {
					v109 = 16u32;
					break 'b8;
				} else {
					v107 = (((a1.wrapping_add((((v70.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = v107;
					break 'b8;
				}
			}
			v111 = v54.wrapping_add(v68.wrapping_mul(v109));
			v73 = v111;
			break 'b3;
		}
	}
	'b11: {
		v75 = splat(if ((v40 >= 8u32)) { u32::MAX } else { 0 });
		v76 = bic_r(v10, v75);
		v77 = (!0u64);
		v82 = if any(&v76) { 1u64.wrapping_shl(((v40.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) } else { v77 };
		v84 = ((a4 & 1023u32)).wrapping_mul(v40);
		v85 = (v73 as u64);
		v92 = (((a0.wrapping_add(((((((v85.wrapping_add(((v84 as u64))) as u64)) as u64)) as u64))) as u64)) as *const u64).read_unaligned();
		v95 = (((((v92 as u64)) as u64)) & v82);
		v97 = splat(if ((v95 == v82)) { u32::MAX } else { 0 });
		v98 = and_r(v10, v97);
		v99 = bic_r(v10, v97);
		v100 = any(&v98);
		if v100 {
			'b12: {
				v114 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v115 = 44u32.wrapping_add(v114);
				if (if any(&v98) { ((v115 == 12u32)) } else { true }) {
					v130 = 16u32;
					break 'b12;
				} else {
					v128 = (((a1.wrapping_add((((v115.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v130 = v128;
					break 'b12;
				}
			}
			'b15: {
				v131 = 60u32.wrapping_add(v114);
				if (if any(&v98) { ((v131 == 12u32)) } else { true }) {
					v142 = 16u32;
					break 'b15;
				} else {
					v140 = (((a1.wrapping_add((((v131.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v142 = v140;
					break 'b15;
				}
			}
			'b18: {
				v143 = v42.wrapping_mul(4u32);
				v144 = (v142 as u64);
				v146 = v144.wrapping_add(((v143 as u64)));
				if v100 {
					v150 = (((a0.wrapping_add(((v146 as u64))) as u64)) as *const u32).read_unaligned();
					v151 = (v150 as u64);
					v154 = v151;
					break 'b18;
				} else {
					v154 = v26;
					break 'b18;
				}
			}
			'b21: {
				v156 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v158 = (((v154 & v156)) as u32);
				v161 = v144.wrapping_add(((v143.wrapping_add(4u32) as u64)));
				if v100 {
					v165 = (((a0.wrapping_add(((v161 as u64))) as u64)) as *const u32).read_unaligned();
					v166 = (v165 as u64);
					v169 = v166;
					break 'b21;
				} else {
					v169 = v26;
					break 'b21;
				}
			}
			'b24: {
				v171 = (((v169 & v156)) as u32);
				v172 = if any(&v98) { false } else { true };
				if v172 {
					v181 = 16u32;
					break 'b24;
				} else {
					v179 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v181 = v179;
					break 'b24;
				}
			}
			'b29: {
				v184 = v181.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v143);
				v186 = splat(if ((4u32 < v184)) { u32::MAX } else { 0 });
				v187 = bic_r(v98, v186);
				v188 = if any(&v187) { v184 } else { 4u32 };
				v190 = (a4.wrapping_shr(8u32 as u32) & 3u32);
				v192 = splat(if ((v190 == 0u32)) { u32::MAX } else { 0 });
				v193 = bic_r(v98, v192);
				v194 = any(&v193);
				if v194 {
					'b32: {
						v198 = v158.wrapping_add(2u32.wrapping_mul(v190.wrapping_sub(1u32)));
						v200 = splat(if ((v198 < v171)) { u32::MAX } else { 0 });
						v201 = bic_r(v193, v200);
						v202 = if any(&v201) { v171 } else { v198 };
						v203 = (v130 as u64);
						v205 = v203.wrapping_add(((v202 as u64)));
						if v194 {
							if v194 {
								v228 = (((a0.wrapping_add(((v205 as u64))) as u64)) as *const u16).read_unaligned();
								v229 = (v228 as u64);
								v221 = v229;
								break 'b32;
							} else {
								v221 = v26;
								break 'b32;
							}
						} else {
							v221 = v26;
							break 'b32;
						}
					}
					v224 = if any(&v193) { ((((v221 & 65535u64)) as u32)) } else { 0u32 };
					v208 = v224;
					break 'b29;
				} else {
					v208 = 0u32;
					break 'b29;
				}
			}
			'b37: {
				v210 = v158.wrapping_add(2u32.wrapping_mul(v190));
				v212 = splat(if ((v210 < v171)) { u32::MAX } else { 0 });
				v213 = bic_r(v98, v212);
				v214 = if any(&v213) { v171 } else { v210 };
				v215 = (v130 as u64);
				v217 = v215.wrapping_add(((v214 as u64)));
				if v100 {
					if v100 {
						v247 = (((a0.wrapping_add(((v217 as u64))) as u64)) as *const u16).read_unaligned();
						v248 = (v247 as u64);
						v234 = v248;
						break 'b37;
					} else {
						v234 = v26;
						break 'b37;
					}
				} else {
					v234 = v26;
					break 'b37;
				}
			}
			v236 = (((v234 & 65535u64)) as u32);
			v238 = v158.wrapping_add(2u32.wrapping_mul(v188));
			v239 = (a4 & 255u32);
			v240 = (9259542123273814144u64 as u64);
			v243 = ((((v239 as u64)).wrapping_mul(72340172838076673u64)) as u64);
			(v251, v252, v253) = (v98, v208, v208);
			'l38: loop {
				'b43: {
					v254 = any(&v251);
					if v254 {
						v259 = splat(if ((v252 < v236)) { u32::MAX } else { 0 });
						v260 = and_r(v251, v259);
						v261 = any(&v260);
						if v261 {
							v264 = v238.wrapping_add(v252);
							v266 = splat(if ((v264 < v171)) { u32::MAX } else { 0 });
							v267 = bic_r(v260, v266);
							v273 = (((a0.wrapping_add(((v215.wrapping_add((((if any(&v267) { v171 } else { v264 }) as u64))) as u64))) as u64)) as *const u64).read_unaligned();
							v274 = (v240 as u64);
							v275 = (v273 | v274);
							v276 = (v243 as u64);
							v279 = v275.wrapping_sub(((v276 & ((!v274)))));
							v281 = (((!v273)) & v276);
							v283 = (!((v273 ^ v276)));
							v287 = (v274 & ((v281 | ((v283 & ((!v279)))))));
							v288 = v236.wrapping_sub(v252);
							v290 = splat(if ((v288 >= 8u32)) { u32::MAX } else { 0 });
							v291 = bic_r(v260, v290);
							v300 = ((((((if any(&v291) { ((v287 & 1u64.wrapping_shl(((8u32.wrapping_mul(v288) as u64)) as u32).wrapping_sub(1u64))) } else { v287 }) as u64)) as u64)).count_ones() as u64);
							v303 = if any(&v260) { v253.wrapping_add(((v300 as u32))) } else { v253 };
							if v261 {
								v306 = v252.wrapping_add(8u32);
								(v251, v252, v253) = (v260, v306, v303);
								continue 'l38;
							} else {
								v256 = v303;
								break 'b43;
							}
						} else {
							v256 = v253;
							break 'b43;
						}
					} else {
						v256 = v253;
						break 'b43;
					}
				}
				'b48: {
					if v172 {
						v316 = 16u32;
						break 'b48;
					} else {
						v314 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v316 = v314;
						break 'b48;
					}
				}
				'b53: {
					v320 = (v316.wrapping_shr(((v114.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v323 = v158.wrapping_add(2u32.wrapping_mul(v188.wrapping_sub(1u32)));
					v325 = splat(if ((v323 < v171)) { u32::MAX } else { 0 });
					v326 = bic_r(v98, v325);
					v329 = v215.wrapping_add((((if any(&v326) { v171 } else { v323 }) as u64)));
					if v100 {
						if v100 {
							v360 = (((a0.wrapping_add(((v329 as u64))) as u64)) as *const u16).read_unaligned();
							v361 = (v360 as u64);
							v333 = v361;
							break 'b53;
						} else {
							v333 = v26;
							break 'b53;
						}
					} else {
						v333 = v26;
						break 'b53;
					}
				}
				v336 = v238.wrapping_add(((((v333 & 65535u64)) as u32)));
				v338 = v336.wrapping_add(v256.wrapping_mul(v320));
				v340 = splat(if ((v338 < v171)) { u32::MAX } else { 0 });
				v341 = bic_r(v98, v340);
				v347 = (((a0.wrapping_add(((v215.wrapping_add((((if any(&v341) { v171 } else { v338 }) as u64))) as u64))) as u64)) as *const u64).read_unaligned();
				v349 = splat(if ((v320 >= 8u32)) { u32::MAX } else { 0 });
				v350 = bic_r(v98, v349);
				v356 = (v347 & (if any(&v350) { 1u64.wrapping_shl(((v320.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) } else { v77 }));
				v120 = v356;
				break 'b11;
			}
		} else {
			v120 = v26;
			break 'b11;
		}
	}
	return (if any(&v99) { v95 } else { v120 });
}

/// `label_leaves`'s chunk of some lanes.
#[target_feature(enable = "simd128")]
unsafe fn b0_label_leaves_p(cx: Cx, k: R<2>) {
	let mut v9: R<2>;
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
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v38: u64;
	let mut v56: bool;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v124: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v83: u32;
	let mut v88: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v168: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v185: u64;
	let mut v186: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v193: R<2>;
	let mut v194: u64;
	let mut v195: R<2>;
	let mut v198: R<4>;
	let mut v202: R<4>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v207: R<4>;
	let mut v209: u64;
	let mut v213: R<4>;
	let mut v215: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v229: u64;
	let mut v231: u32;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v239: u64;
	let mut v240: u64;
	let mut v242: u32;
	let mut v245: R<4>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v251: R<2>;
	let mut v254: R<4>;
	let mut v256: bool;
	let mut v451: R<2>;
	let mut v452: u32;
	let mut v453: R<2>;
	let mut v258: u64;
	let mut v260: u32;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v454: bool;
	let mut v268: u64;
	let mut v269: u64;
	let mut v271: u32;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<4>;
	let mut v463: R<2>;
	let mut v464: u32;
	let mut v280: R<2>;
	let mut v465: R<4>;
	let mut v467: u64;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v473: R<2>;
	let mut v485: R<2>;
	let mut v486: u32;
	let mut v487: R<2>;
	let mut v283: R<4>;
	let mut v285: bool;
	let mut v477: u32;
	let mut v488: bool;
	let mut v287: u64;
	let mut v289: u32;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v490: R<2>;
	let mut v297: u64;
	let mut v298: u64;
	let mut v300: u32;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<4>;
	let mut v500: R<2>;
	let mut v501: R<4>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v309: R<2>;
	let mut v504: R<2>;
	let mut v505: u32;
	let mut v506: R<2>;
	let mut v510: R<2>;
	let mut v312: R<4>;
	let mut v314: bool;
	let mut v507: u32;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v741: i32;
	let mut v461: bool;
	let mut v316: u64;
	let mut v318: u32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v517: bool;
	let mut v717: u32;
	let mut v722: u32;
	let mut v765: u32;
	let mut v326: u64;
	let mut v327: u64;
	let mut v329: u32;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: R<4>;
	let mut v522: u32;
	let mut v523: u32;
	let mut v524: u32;
	let mut v528: R<2>;
	let mut v724: u32;
	let mut v726: R<2>;
	let mut v729: R<4>;
	let mut v730: R<4>;
	let mut v732: u64;
	let mut v734: R<2>;
	let mut v338: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v747: u32;
	let mut v341: R<4>;
	let mut v343: bool;
	let mut v541: bool;
	let mut v544: R<2>;
	let mut v547: R<2>;
	let mut v709: u32;
	let mut v750: bool;
	let mut v345: u64;
	let mut v347: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v698: R<4>;
	let mut v700: u64;
	let mut v701: R<4>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v551: u32;
	let mut v552: u32;
	let mut v553: R<4>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v565: R<2>;
	let mut v755: R<2>;
	let mut v758: R<2>;
	let mut v355: u64;
	let mut v356: u64;
	let mut v358: u32;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v366: R<4>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v760: i32;
	let mut v367: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v370: R<4>;
	let mut v372: bool;
	let mut v585: bool;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: bool;
	let mut v587: R<2>;
	let mut v621: bool;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v651: R<2>;
	let mut v653: R<2>;
	let mut v654: u32;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v384: u64;
	let mut v385: u64;
	let mut v387: u32;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<4>;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v588: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v623: R<2>;
	let mut v657: bool;
	let mut v396: R<2>;
	let mut v608: R<2>;
	let mut v632: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v624: R<2>;
	let mut v663: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v659: R<2>;
	let mut v399: R<4>;
	let mut v401: bool;
	let mut v644: R<2>;
	let mut v671: R<4>;
	let mut v674: R<4>;
	let mut v675: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: bool;
	let mut v660: R<2>;
	let mut v403: u64;
	let mut v405: u32;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v695: u32;
	let mut v413: u64;
	let mut v414: u64;
	let mut v416: u32;
	let mut v419: R<4>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v424: R<4>;
	let mut v425: R<2>;
	let mut v428: R<4>;
	let mut v430: R<4>;
	'b5: {
		v9 = k;
		v10 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v13 = (*cx.argv.add(3) as u64);
		v14 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v24 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v28 = R([vdupq_n_u32(0); 2]);
		v38 = 0u64;
		v56 = false;
		v58 = (((v13.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v13.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v13.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v23 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v23.wrapping_add((((v24 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v23.wrapping_add((((v24.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v23.wrapping_add((((v24.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v83 >= v88)) {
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
	v93 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v94 = (cx.fp as u64).wrapping_add(11776);
	v95 = (cx.fp as u64).wrapping_add(42240);
	(((v95 as u64)) as *mut u64).write_unaligned(v14);
	v97 = (cx.fp as u64).wrapping_add(42248);
	(((v97 as u64)) as *mut u64).write_unaligned(v15);
	v99 = (cx.fp as u64).wrapping_add(42256);
	(((v99 as u64)) as *mut u64).write_unaligned(v16);
	v101 = (cx.fp as u64).wrapping_add(42264);
	(((v101 as u64)) as *mut u64).write_unaligned(v17);
	v103 = (cx.fp as u64).wrapping_add(42272);
	(((v103 as u64)) as *mut u64).write_unaligned(v18);
	v105 = (cx.fp as u64).wrapping_add(42280);
	(((v105 as u64)) as *mut u64).write_unaligned(v19);
	v107 = (cx.fp as u64).wrapping_add(42288);
	(((v107 as u64)) as *mut u64).write_unaligned(v20);
	v109 = (cx.fp as u64).wrapping_add(42296);
	(((v109 as u64)) as *mut u64).write_unaligned(v21);
	v111 = (cx.fp as u64).wrapping_add(42304);
	(((v111 as u64)) as *mut u64).write_unaligned(v22);
	v113 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v95 as u64) as *const u8, (v113 as u64) as *mut u8, 72);
	v115 = (cx.fp as u64).wrapping_add(16896);
	core::ptr::copy((v113 as u64) as *const u8, (v115 as u64) as *mut u8, 72);
	v117 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v115 as u64) as *const u8, (v117 as u64) as *mut u8, 72);
	v119 = (cx.fp as u64).wrapping_add(42752);
	core::ptr::copy((v117 as u64) as *const u8, (v119 as u64) as *mut u8, 72);
	v121 = (cx.fp as u64).wrapping_add(42824);
	v124 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v121 as u64)) as *mut u64).write_unaligned(v10.wrapping_add(((((v124 & ((!63u64)))) as u64))));
	v130 = (cx.fp as u64).wrapping_add(45568);
	core::ptr::copy((v119 as u64) as *const u8, (v130 as u64) as *mut u8, 80);
	v132 = (cx.fp as u64).wrapping_add(14336);
	core::ptr::copy((v130 as u64) as *const u8, (v132 as u64) as *mut u8, 80);
	core::ptr::copy((v132 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return;
	} else {
		(v139, v140, v141) = (v9, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v142 = any(&v139);
				if v142 {
					v162 = cgt_r(sub_r(v140, v141), splat(1u32 as u32));
					v163 = and_r(v139, v162);
					v164 = any(&v163);
					if v164 {
						v168 = R(core::array::from_fn(|r| vshlq_u32(add_r(v141, v140).0[r], vdupq_n_s32(-1))));
						v173 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v163, v168), 136);
						v174 = R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-5))));
						v178 = cle_r(add_r(v174, mul_r(splat(2u32 as u32), v168)), v93);
						v179 = and_r(v163, v178);
						v180 = bic_r(v163, v178);
						v181 = bsl_r(v179, v168, v141);
						v182 = bsl_r(v180, v168, v140);
						(v139, v140, v141) = (v163, v182, v181);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v146 = add64(splat64(v10 as u64), mul64(cat_w(v141, R([vdupq_n_u32(0); 2])), splat64(136u64 as u64)));
				v147 = fla((cx.fp as u64).wrapping_add(24320), 152);
				v148 = fla((cx.fp as u64).wrapping_add(44544), 152);
				v150 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v9, v141), 136);
				v151 = v94.wrapping_add(64u64);
				v152 = (((v151 as u64)) as *const u64).read_unaligned();
				v154 = (((v152.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v156 = ceq_r(splat(v154 as u32), v150);
				v157 = and_r(v9, v156);
				v158 = any(&v157);
				if v158 {
					v185 = (((v94 as u64)) as *const u64).read_unaligned();
					v186 = (((v151 as u64)) as *const u64).read_unaligned();
					v188 = (((v186.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v190 = v185.wrapping_sub(((v188 as u64)));
					(v193, v194) = (v157, v190);
					break 'b20;
				} else {
					(v193, v194) = (v28, v38);
					break 'b20;
				}
			}
			'b23: {
				v195 = bic_r(v9, v193);
				if ((v154 == 0u32)) {
					v198 = bsl_w(v195, splat64(0u64 as u64), splat64(v194 as u64));
					v202 = v198;
					break 'b23;
				} else {
					v200 = any(&v195);
					if v200 {
						'b32: {
							v229 = (((v151 as u64)) as *const u64).read_unaligned();
							v231 = (((v229.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v233 = ceq_r(splat(v231 as u32), v150);
							v234 = and_r(v195, v233);
							v235 = any(&v234);
							if v235 {
								v239 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v240 = (((v151 as u64)) as *const u64).read_unaligned();
								v242 = (((v240.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v245 = bsl_w(v234, splat64(v239.wrapping_sub(((v242 as u64))) as u64), splat64(v194 as u64));
								v246 = orr_r(v193, v234);
								(v249, v250) = (v246, v245);
								break 'b32;
							} else {
								(v249, v250) = (v193, splat64(v194 as u64));
								break 'b32;
							}
						}
						v251 = bic_r(v195, v249);
						if ((v231 == 0u32)) {
							v254 = bsl_w(v251, splat64(0u64 as u64), v250);
							v202 = v254;
							break 'b23;
						} else {
							v256 = any(&v251);
							if v256 {
								'b46: {
									v258 = (((v151 as u64)) as *const u64).read_unaligned();
									v260 = (((v258.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v262 = ceq_r(splat(v260 as u32), v150);
									v263 = and_r(v251, v262);
									v264 = any(&v263);
									if v264 {
										v268 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v269 = (((v151 as u64)) as *const u64).read_unaligned();
										v271 = (((v269.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v274 = bsl_w(v263, splat64(v268.wrapping_sub(((v271 as u64))) as u64), v250);
										v275 = orr_r(v249, v263);
										(v278, v279) = (v275, v274);
										break 'b46;
									} else {
										(v278, v279) = (v249, v250);
										break 'b46;
									}
								}
								v280 = bic_r(v251, v278);
								if ((v260 == 0u32)) {
									v283 = bsl_w(v280, splat64(0u64 as u64), v279);
									v202 = v283;
									break 'b23;
								} else {
									v285 = any(&v280);
									if v285 {
										'b67: {
											v287 = (((v151 as u64)) as *const u64).read_unaligned();
											v289 = (((v287.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v291 = ceq_r(splat(v289 as u32), v150);
											v292 = and_r(v280, v291);
											v293 = any(&v292);
											if v293 {
												v297 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v298 = (((v151 as u64)) as *const u64).read_unaligned();
												v300 = (((v298.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v303 = bsl_w(v292, splat64(v297.wrapping_sub(((v300 as u64))) as u64), v279);
												v304 = orr_r(v278, v292);
												(v307, v308) = (v304, v303);
												break 'b67;
											} else {
												(v307, v308) = (v278, v279);
												break 'b67;
											}
										}
										v309 = bic_r(v280, v307);
										if ((v289 == 0u32)) {
											v312 = bsl_w(v309, splat64(0u64 as u64), v308);
											v202 = v312;
											break 'b23;
										} else {
											v314 = any(&v309);
											if v314 {
												'b96: {
													v316 = (((v151 as u64)) as *const u64).read_unaligned();
													v318 = (((v316.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v320 = ceq_r(splat(v318 as u32), v150);
													v321 = and_r(v309, v320);
													v322 = any(&v321);
													if v322 {
														v326 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v327 = (((v151 as u64)) as *const u64).read_unaligned();
														v329 = (((v327.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v332 = bsl_w(v321, splat64(v326.wrapping_sub(((v329 as u64))) as u64), v308);
														v333 = orr_r(v307, v321);
														(v336, v337) = (v333, v332);
														break 'b96;
													} else {
														(v336, v337) = (v307, v308);
														break 'b96;
													}
												}
												v338 = bic_r(v309, v336);
												if ((v318 == 0u32)) {
													v341 = bsl_w(v338, splat64(0u64 as u64), v337);
													v202 = v341;
													break 'b23;
												} else {
													v343 = any(&v338);
													if v343 {
														'b130: {
															v345 = (((v151 as u64)) as *const u64).read_unaligned();
															v347 = (((v345.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v349 = ceq_r(splat(v347 as u32), v150);
															v350 = and_r(v338, v349);
															v351 = any(&v350);
															if v351 {
																v355 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v356 = (((v151 as u64)) as *const u64).read_unaligned();
																v358 = (((v356.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v361 = bsl_w(v350, splat64(v355.wrapping_sub(((v358 as u64))) as u64), v337);
																v362 = orr_r(v336, v350);
																(v365, v366) = (v362, v361);
																break 'b130;
															} else {
																(v365, v366) = (v336, v337);
																break 'b130;
															}
														}
														v367 = bic_r(v338, v365);
														if ((v347 == 0u32)) {
															v370 = bsl_w(v367, splat64(0u64 as u64), v366);
															v202 = v370;
															break 'b23;
														} else {
															v372 = any(&v367);
															if v372 {
																'b155: {
																	v374 = (((v151 as u64)) as *const u64).read_unaligned();
																	v376 = (((v374.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v378 = ceq_r(splat(v376 as u32), v150);
																	v379 = and_r(v367, v378);
																	v380 = any(&v379);
																	if v380 {
																		v384 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v385 = (((v151 as u64)) as *const u64).read_unaligned();
																		v387 = (((v385.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v390 = bsl_w(v379, splat64(v384.wrapping_sub(((v387 as u64))) as u64), v366);
																		v391 = orr_r(v365, v379);
																		(v394, v395) = (v391, v390);
																		break 'b155;
																	} else {
																		(v394, v395) = (v365, v366);
																		break 'b155;
																	}
																}
																v396 = bic_r(v367, v394);
																if ((v376 == 0u32)) {
																	v399 = bsl_w(v396, splat64(0u64 as u64), v395);
																	v202 = v399;
																	break 'b23;
																} else {
																	v401 = any(&v396);
																	if v401 {
																		'b176: {
																			v403 = (((v151 as u64)) as *const u64).read_unaligned();
																			v405 = (((v403.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v407 = ceq_r(splat(v405 as u32), v150);
																			v408 = and_r(v396, v407);
																			v409 = any(&v408);
																			if v409 {
																				v413 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v414 = (((v151 as u64)) as *const u64).read_unaligned();
																				v416 = (((v414.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v419 = bsl_w(v408, splat64(v413.wrapping_sub(((v416 as u64))) as u64), v395);
																				v420 = orr_r(v394, v408);
																				(v423, v424) = (v420, v419);
																				break 'b176;
																			} else {
																				(v423, v424) = (v394, v395);
																				break 'b176;
																			}
																		}
																		v425 = bic_r(v396, v423);
																		if ((v405 == 0u32)) {
																			v428 = bsl_w(v425, splat64(0u64 as u64), v424);
																			v202 = v428;
																			break 'b23;
																		} else {
																			v430 = bsl_w(v425, splat64(0u64 as u64), v424);
																			v202 = v430;
																			break 'b23;
																		}
																	} else {
																		v202 = v395;
																		break 'b23;
																	}
																}
															} else {
																v202 = v366;
																break 'b23;
															}
														}
													} else {
														v202 = v337;
														break 'b23;
													}
												}
											} else {
												v202 = v308;
												break 'b23;
											}
										}
									} else {
										v202 = v279;
										break 'b23;
									}
								}
							} else {
								v202 = v250;
								break 'b23;
							}
						}
					} else {
						v202 = splat64(v194 as u64);
						break 'b23;
					}
				}
			}
			v203 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v9, v141), 136);
			{ let i = words2(iota(0)); stj_u64(v9, add64(v202, cat_w(v203, R([vdupq_n_u32(0); 2]))), |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			v207 = fla((cx.fp as u64).wrapping_add(44552), 152);
			v209 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
			{ let i = words2(iota(0)); stj_u64(v9, splat64(v209 as u64), |j| (((cx.fp as u64).wrapping_add(44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			cpy(at((cx.fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v141, 136), &v9, 136);
			v213 = fla((cx.fp as u64).wrapping_add(49664), 152);
			cpyb((cx.fp as u64).wrapping_add(49664), (cx.fp as u64).wrapping_add(44544), &v9, 152);
			v215 = fla((cx.fp as u64).wrapping_add(29184), 152);
			cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(49664), &v9, 152);
			cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(29184), &v9, 152);
			v219 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v9, v141), 136);
			v220 = R(core::array::from_fn(|r| vshlq_u32(v219.0[r], vdupq_n_s32(-5))));
			v222 = add_r(v220, mul_r(splat(2u32 as u32), v141));
			v224 = clt_r(v93, v222);
			v225 = and_r(v9, v224);
			v226 = bic_r(v9, v225);
			v227 = any(&v226);
			if v227 {
				v432 = sub_r(v93, v222);
				v434 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v226, v141), 136);
				v435 = mul_r(v432, splat(32u32 as u32));
				v437 = cge_r(v435, v434);
				v438 = and_r(v226, v437);
				v439 = orr_r(v225, v438);
				v440 = bic_r(v226, v439);
				v441 = any(&v440);
				if v441 {
					v444 = sub_r(v434, v435);
					v446 = clt_r(splat(32u32 as u32), v444);
					v447 = bic_r(v440, v446);
					v448 = bsl_r(v447, v444, splat(32u32 as u32));
					if v441 {
						if ((0u32 < v60)) {
							(v451, v452, v453) = (v440, 0u32, splat(if v56 { u32::MAX } else { 0 }));
							'l41: loop {
								'b48: {
									v454 = any(&v451);
									if v454 {
										(v463, v464) = (v451, 0u32);
										'l47: loop {
											v465 = fla((cx.fp as u64).wrapping_add(35328), 32);
											v467 = ((v464 as u64)).wrapping_mul(4u64);
											{ let i = words2(iota(0)); stj_u32(v463, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v467 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											v470 = bic_r(v463, v439);
											v471 = any(&v470);
											if v471 {
												v477 = v464.wrapping_add(1u32);
												if v471 {
													if ((v477 < 8u32)) {
														(v463, v464) = (v470, v477);
														continue 'l47;
													} else {
														break 'b48;
													}
												} else {
													break 'b48;
												}
											} else {
												break 'b48;
											}
										}
									} else {
										break 'b48;
									}
								}
								v473 = bic_r(v451, v439);
								(v485, v486, v487) = (v473, 0u32, v453);
								'l53: loop {
									'b66: {
										v488 = any(&v485);
										if v488 {
											v495 = clt_r(splat(v486 as u32), v448);
											v496 = and_r(v485, v495);
											v497 = any(&v496);
											if v497 {
												'b75: {
													v500 = add_r(v435, splat(v486 as u32));
													v501 = b9_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v496, v147, v500);
													if v497 {
														(v504, v505, v506) = (v496, 0u32, v487);
														'l74: loop {
															v507 = v452.wrapping_add(v505);
															if ((v507 >= v60)) {
																v510 = v506;
																break 'b75;
															} else {
																'b99: {
																	v517 = any(&v504);
																	if v517 {
																		'b106: {
																			v522 = (((v11.wrapping_add((((v507 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																			v523 = (v522 & 255u32);
																			v524 = v522.wrapping_shr(8u32 as u32);
																			if ((v523 == 1u32)) {
																				v532 = lda_u16(v501, v504);
																				v535 = bsl_r(v504, ceq_r(v532, splat(v524 as u32)), v506);
																				(v539, v540) = (v504, v535);
																				break 'b106;
																			} else {
																				if ((v523 == 2u32)) {
																					v544 = lda_u16(add64(v501, splat64(2u64 as u64)), v504);
																					v547 = bsl_r(v504, ceq_r(v544, splat(v524 as u32)), v506);
																					(v539, v540) = (v504, v547);
																					break 'b106;
																				} else {
																					if ((v523 == 3u32)) {
																						v551 = (v524 & 255u32);
																						v552 = v524.wrapping_shr(8u32 as u32);
																						v553 = add64(v501, splat64(4u64 as u64));
																						v554 = lda_u8(v553, v504);
																						v557 = ceq_r(and_r(v554, splat(v551 as u32)), splat(v551 as u32));
																						v558 = v557;
																						v559 = and_r(v504, v558);
																						v560 = lda_u8(v553, v559);
																						v565 = bsl_r(v504, and_r(v557, ceq_r(and_r(v560, splat(v552 as u32)), splat(0u32 as u32))), v506);
																						(v539, v540) = (v504, v565);
																						break 'b106;
																					} else {
																						if ((v523 == 18u32)) {
																							v569 = b1_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																							v571 = bsl_r(v504, cne_r(v569, splat(4294967295u32 as u32)), v506);
																							(v539, v540) = (v504, v571);
																							break 'b106;
																						} else {
																							if ((v523 == 22u32)) {
																								v575 = bsl_r(v504, splat(if false { u32::MAX } else { 0 }), v506);
																								v576 = b10_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																								v577 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500, v576);
																								(v581, v582, v583, v584) = (v504, v577, v575, v28);
																								'l137: loop {
																									'b151: {
																										v585 = any(&v581);
																										if v585 {
																											v591 = cne_r(v582, splat(4294967295u32 as u32));
																											v592 = and_r(v581, v591);
																											v593 = any(&v592);
																											if v593 {
																												v596 = b11_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v592, v147, v582);
																												v599 = cne_r(and_r(v596, splat(1u32 as u32)), splat(0u32 as u32));
																												v600 = and_r(v592, v599);
																												v601 = bsl_r(v600, splat(if true { u32::MAX } else { 0 }), v583);
																												v602 = orr_r(v584, v600);
																												v603 = bic_r(v592, v602);
																												v604 = bic_r(v603, v439);
																												v605 = any(&v604);
																												if v605 {
																													v608 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v604, v147, v582, v576);
																													(v581, v582, v583, v584) = (v604, v608, v601, v602);
																													continue 'l137;
																												} else {
																													v587 = v601;
																													break 'b151;
																												}
																											} else {
																												v587 = v583;
																												break 'b151;
																											}
																										} else {
																											v587 = v583;
																											break 'b151;
																										}
																									}
																									v588 = bic_r(v504, v439);
																									(v539, v540) = (v588, v587);
																									break 'b106;
																								}
																							} else {
																								if ((v523 == 21u32)) {
																									v611 = bsl_r(v504, splat(if false { u32::MAX } else { 0 }), v506);
																									v612 = b3_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																									v613 = b4_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																									(v617, v618, v619, v620) = (v504, v613, v611, v28);
																									'l144: loop {
																										'b160: {
																											v621 = any(&v617);
																											if v621 {
																												v627 = cne_r(v618, splat(4294967295u32 as u32));
																												v628 = and_r(v617, v627);
																												v629 = any(&v628);
																												if v629 {
																													v632 = b11_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v628, v147, v618);
																													v635 = cne_r(and_r(v632, splat(1u32 as u32)), splat(0u32 as u32));
																													v636 = and_r(v628, v635);
																													v637 = bsl_r(v636, splat(if true { u32::MAX } else { 0 }), v619);
																													v638 = orr_r(v620, v636);
																													v639 = bic_r(v628, v638);
																													v640 = bic_r(v639, v439);
																													v641 = any(&v640);
																													if v641 {
																														v644 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v640, v147, v618, v612);
																														(v617, v618, v619, v620) = (v640, v644, v637, v638);
																														continue 'l144;
																													} else {
																														v623 = v637;
																														break 'b160;
																													}
																												} else {
																													v623 = v619;
																													break 'b160;
																												}
																											} else {
																												v623 = v619;
																												break 'b160;
																											}
																										}
																										v624 = bic_r(v504, v439);
																										(v539, v540) = (v624, v623);
																										break 'b106;
																									}
																								} else {
																									if ((v523 == 19u32)) {
																										v647 = b5_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																										v649 = bsl_r(v504, cgt_r(v647, splat(1u32 as u32)), v506);
																										(v539, v540) = (v504, v649);
																										break 'b106;
																									} else {
																										v651 = bsl_r(v504, splat(if false { u32::MAX } else { 0 }), v506);
																										(v653, v654, v655, v656) = (v504, 0u32, v651, v28);
																										'l154: loop {
																											'b169: {
																												v657 = any(&v653);
																												if v657 {
																													v663 = lda_u8(add64(v501, splat64(5u64 as u64)), v653);
																													v666 = clt_r(splat(v654 as u32), v663);
																													v667 = and_r(v653, v666);
																													v668 = any(&v667);
																													if v668 {
																														v671 = add64(v501, splat64(8u64 as u64));
																														v674 = add64(v671, splat64((((v654 as u64)).wrapping_mul(2u64)) as u64));
																														v675 = lda_u16(v674, v667);
																														v678 = ceq_r(v675, splat(v524 as u32));
																														v679 = and_r(v667, v678);
																														v680 = bsl_r(v679, splat(if true { u32::MAX } else { 0 }), v655);
																														v681 = orr_r(v656, v679);
																														v682 = bic_r(v667, v681);
																														v683 = bic_r(v682, v439);
																														v684 = lda_u16(v674, v683);
																														v687 = cgt_r(v684, splat(v524 as u32));
																														v688 = and_r(v683, v687);
																														v689 = orr_r(v681, v688);
																														v690 = bic_r(v667, v689);
																														v691 = bic_r(v690, v439);
																														v692 = any(&v691);
																														if v692 {
																															v695 = v654.wrapping_add(1u32);
																															(v653, v654, v655, v656) = (v691, v695, v680, v689);
																															continue 'l154;
																														} else {
																															v659 = v680;
																															break 'b169;
																														}
																													} else {
																														v659 = v655;
																														break 'b169;
																													}
																												} else {
																													v659 = v655;
																													break 'b169;
																												}
																											}
																											v660 = bic_r(v504, v439);
																											(v539, v540) = (v660, v659);
																											break 'b106;
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																		v541 = any(&v539);
																		if v541 {
																			v698 = fla((cx.fp as u64).wrapping_add(35328), 32);
																			v700 = ((v505 as u64)).wrapping_mul(4u64);
																			v701 = add64(v698, splat64(v700 as u64));
																			v703 = R(core::array::from_fn(|r| vshlq_u32(and_r(v540, splat(1)).0[r], vdupq_n_s32((((v486 as u32) % 32) as i32)))));
																			v704 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v700 as u64))) as *const u8, iota(0), 32);
																			{ let i = words2(iota(0)); stj_u32(v539, orr_r(v704, v703), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v700 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
																			v528 = v540;
																			break 'b99;
																		} else {
																			v528 = v540;
																			break 'b99;
																		}
																	} else {
																		v528 = v506;
																		break 'b99;
																	}
																}
																v529 = bic_r(v504, v439);
																v530 = any(&v529);
																if v530 {
																	v709 = v505.wrapping_add(1u32);
																	if v530 {
																		if ((v709 < 8u32)) {
																			(v504, v505, v506) = (v529, v709, v528);
																			continue 'l74;
																		} else {
																			v510 = v528;
																			break 'b75;
																		}
																	} else {
																		v510 = v528;
																		break 'b75;
																	}
																} else {
																	v510 = v528;
																	break 'b75;
																}
															}
														}
													} else {
														v510 = v487;
														break 'b75;
													}
												}
												v511 = bic_r(v496, v439);
												v512 = any(&v511);
												if v512 {
													v717 = v486.wrapping_add(1u32);
													(v485, v486, v487) = (v511, v717, v510);
													continue 'l53;
												} else {
													v490 = v510;
													break 'b66;
												}
											} else {
												v490 = v487;
												break 'b66;
											}
										} else {
											v490 = v487;
											break 'b66;
										}
									}
									'b78: {
										v491 = bic_r(v473, v439);
										v492 = any(&v491);
										if v492 {
											if v492 {
												v741 = (words2(and_r(bsl_r(v491, splat(if ((v452.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v491) & 7] as i32);
												if ((v741 != 0)) {
													v722 = 0u32;
													'l93: loop {
														v724 = v452.wrapping_add(v722).wrapping_mul(v62);
														v726 = add_r(add_r(splat(v724 as u32), v222), v432);
														v729 = add64(splat64(v12 as u64), mul64(cat_w(v726, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v730 = fla((cx.fp as u64).wrapping_add(35328), 32);
														v732 = ((v722 as u64)).wrapping_mul(4u64);
														v734 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v732 as u64))) as *const u8, iota(0), 32);
														{ let i = words2(v726); stj_u32(v491, v734, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v492 {
															v747 = v722.wrapping_add(1u32);
															if v492 {
																'b129: {
																	v750 = (v747 < 8u32);
																	if v750 {
																		v755 = bsl_r(v491, splat(if ((v452.wrapping_add(v747) < v60)) { u32::MAX } else { 0 }), splat(if v750 { u32::MAX } else { 0 }));
																		v758 = v755;
																		break 'b129;
																	} else {
																		v758 = splat(if v750 { u32::MAX } else { 0 });
																		break 'b129;
																	}
																}
																v760 = (words2(and_r(v758, splat(1)))[first(&v491) & 7] as i32);
																if ((v760 != 0)) {
																	v722 = v747;
																	continue 'l93;
																} else {
																	break 'b78;
																}
															} else {
																break 'b78;
															}
														} else {
															break 'b78;
														}
													}
												} else {
													break 'b78;
												}
											} else {
												break 'b78;
											}
										} else {
											break 'b78;
										}
									}
									v461 = any(&v473);
									if v461 {
										v765 = v452.wrapping_add(8u32);
										if v461 {
											if ((v765 < v60)) {
												(v451, v452, v453) = (v473, v765, v490);
												continue 'l41;
											} else {
												return;
											}
										} else {
											return;
										}
									} else {
										return;
									}
								}
							}
						} else {
							return;
						}
					} else {
						return;
					}
				} else {
					return;
				}
			} else {
				return;
			}
		}
	}
}

/// `label_leaves`'s chunk of every lane.
#[target_feature(enable = "simd128")]
unsafe fn b0_label_leaves_f(cx: Cx) {
	let mut v9: R<2>;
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
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v38: u64;
	let mut v56: bool;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v124: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v83: u32;
	let mut v88: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v169: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v1115: u64;
	let mut v1116: u64;
	let mut v1118: u32;
	let mut v1120: u64;
	let mut v1121: R<2>;
	let mut v1125: R<4>;
	let mut v1127: u64;
	let mut v1131: R<4>;
	let mut v1133: R<4>;
	let mut v1137: R<2>;
	let mut v1138: R<2>;
	let mut v1140: R<2>;
	let mut v1142: R<2>;
	let mut v1143: R<2>;
	let mut v1144: bool;
	let mut v186: u64;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v773: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: bool;
	let mut v196: R<2>;
	let mut v785: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v199: R<4>;
	let mut v203: R<4>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v208: R<4>;
	let mut v210: u64;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v229: u64;
	let mut v231: u32;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v792: R<2>;
	let mut v793: u32;
	let mut v794: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v239: u64;
	let mut v240: u64;
	let mut v242: u32;
	let mut v245: R<4>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v795: bool;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v251: R<2>;
	let mut v804: R<2>;
	let mut v805: u32;
	let mut v254: R<4>;
	let mut v256: bool;
	let mut v806: R<4>;
	let mut v808: u64;
	let mut v811: R<2>;
	let mut v812: bool;
	let mut v814: R<2>;
	let mut v826: R<2>;
	let mut v827: u32;
	let mut v828: R<2>;
	let mut v451: R<2>;
	let mut v452: u32;
	let mut v453: R<2>;
	let mut v258: u64;
	let mut v260: u32;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v818: u32;
	let mut v829: bool;
	let mut v454: bool;
	let mut v268: u64;
	let mut v269: u64;
	let mut v271: u32;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<4>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: bool;
	let mut v831: R<2>;
	let mut v463: R<2>;
	let mut v464: u32;
	let mut v280: R<2>;
	let mut v841: R<2>;
	let mut v842: R<4>;
	let mut v832: R<2>;
	let mut v833: bool;
	let mut v465: R<4>;
	let mut v467: u64;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v473: R<2>;
	let mut v485: R<2>;
	let mut v486: u32;
	let mut v487: R<2>;
	let mut v283: R<4>;
	let mut v285: bool;
	let mut v845: R<2>;
	let mut v846: u32;
	let mut v847: R<2>;
	let mut v851: R<2>;
	let mut v477: u32;
	let mut v488: bool;
	let mut v287: u64;
	let mut v289: u32;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v848: u32;
	let mut v852: R<2>;
	let mut v853: bool;
	let mut v1082: i32;
	let mut v802: bool;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v490: R<2>;
	let mut v297: u64;
	let mut v298: u64;
	let mut v300: u32;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<4>;
	let mut v858: bool;
	let mut v1058: u32;
	let mut v1063: u32;
	let mut v1106: u32;
	let mut v500: R<2>;
	let mut v501: R<4>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v309: R<2>;
	let mut v863: u32;
	let mut v864: u32;
	let mut v865: u32;
	let mut v869: R<2>;
	let mut v1065: u32;
	let mut v1067: R<2>;
	let mut v1070: R<4>;
	let mut v1071: R<4>;
	let mut v1073: u64;
	let mut v1075: R<2>;
	let mut v504: R<2>;
	let mut v505: u32;
	let mut v506: R<2>;
	let mut v510: R<2>;
	let mut v312: R<4>;
	let mut v314: bool;
	let mut v873: R<2>;
	let mut v876: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v870: R<2>;
	let mut v871: bool;
	let mut v1088: u32;
	let mut v507: u32;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v741: i32;
	let mut v461: bool;
	let mut v316: u64;
	let mut v318: u32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v882: bool;
	let mut v885: R<2>;
	let mut v888: R<2>;
	let mut v1050: u32;
	let mut v1091: bool;
	let mut v517: bool;
	let mut v717: u32;
	let mut v722: u32;
	let mut v765: u32;
	let mut v326: u64;
	let mut v327: u64;
	let mut v329: u32;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: R<4>;
	let mut v1039: R<4>;
	let mut v1041: u64;
	let mut v1042: R<4>;
	let mut v1044: R<2>;
	let mut v1045: R<2>;
	let mut v892: u32;
	let mut v893: u32;
	let mut v894: R<4>;
	let mut v895: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v906: R<2>;
	let mut v1096: R<2>;
	let mut v1099: R<2>;
	let mut v522: u32;
	let mut v523: u32;
	let mut v524: u32;
	let mut v528: R<2>;
	let mut v724: u32;
	let mut v726: R<2>;
	let mut v729: R<4>;
	let mut v730: R<4>;
	let mut v732: u64;
	let mut v734: R<2>;
	let mut v338: R<2>;
	let mut v910: R<2>;
	let mut v912: R<2>;
	let mut v1101: i32;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v747: u32;
	let mut v341: R<4>;
	let mut v343: bool;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v541: bool;
	let mut v544: R<2>;
	let mut v547: R<2>;
	let mut v709: u32;
	let mut v750: bool;
	let mut v345: u64;
	let mut v347: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v926: bool;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v698: R<4>;
	let mut v700: u64;
	let mut v701: R<4>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v551: u32;
	let mut v552: u32;
	let mut v553: R<4>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v565: R<2>;
	let mut v755: R<2>;
	let mut v758: R<2>;
	let mut v355: u64;
	let mut v356: u64;
	let mut v358: u32;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v366: R<4>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: bool;
	let mut v928: R<2>;
	let mut v962: bool;
	let mut v988: R<2>;
	let mut v990: R<2>;
	let mut v992: R<2>;
	let mut v994: R<2>;
	let mut v995: u32;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v760: i32;
	let mut v367: R<2>;
	let mut v937: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: bool;
	let mut v929: R<2>;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v970: bool;
	let mut v964: R<2>;
	let mut v998: bool;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v370: R<4>;
	let mut v372: bool;
	let mut v949: R<2>;
	let mut v973: R<2>;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: bool;
	let mut v965: R<2>;
	let mut v1004: R<2>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: bool;
	let mut v1000: R<2>;
	let mut v585: bool;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v985: R<2>;
	let mut v1012: R<4>;
	let mut v1015: R<4>;
	let mut v1016: R<2>;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1022: R<2>;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<2>;
	let mut v1033: bool;
	let mut v1001: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: bool;
	let mut v587: R<2>;
	let mut v621: bool;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v651: R<2>;
	let mut v653: R<2>;
	let mut v654: u32;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v384: u64;
	let mut v385: u64;
	let mut v387: u32;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<4>;
	let mut v1036: u32;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v588: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v623: R<2>;
	let mut v657: bool;
	let mut v396: R<2>;
	let mut v608: R<2>;
	let mut v632: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v624: R<2>;
	let mut v663: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v659: R<2>;
	let mut v399: R<4>;
	let mut v401: bool;
	let mut v644: R<2>;
	let mut v671: R<4>;
	let mut v674: R<4>;
	let mut v675: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: bool;
	let mut v660: R<2>;
	let mut v403: u64;
	let mut v405: u32;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v695: u32;
	let mut v413: u64;
	let mut v414: u64;
	let mut v416: u32;
	let mut v419: R<4>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v424: R<4>;
	let mut v425: R<2>;
	let mut v428: R<4>;
	let mut v430: R<4>;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 2]);
		v10 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v13 = (*cx.argv.add(3) as u64);
		v14 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v24 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v28 = R([vdupq_n_u32(0); 2]);
		v38 = 0u64;
		v56 = false;
		v58 = (((v13.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v13.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v13.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v23 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v23.wrapping_add((((v24 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v23.wrapping_add((((v24.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v23.wrapping_add((((v24.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v83 >= v88)) {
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
	v93 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v94 = (cx.fp as u64).wrapping_add(11776);
	v95 = (cx.fp as u64).wrapping_add(42240);
	(((v95 as u64)) as *mut u64).write_unaligned(v14);
	v97 = (cx.fp as u64).wrapping_add(42248);
	(((v97 as u64)) as *mut u64).write_unaligned(v15);
	v99 = (cx.fp as u64).wrapping_add(42256);
	(((v99 as u64)) as *mut u64).write_unaligned(v16);
	v101 = (cx.fp as u64).wrapping_add(42264);
	(((v101 as u64)) as *mut u64).write_unaligned(v17);
	v103 = (cx.fp as u64).wrapping_add(42272);
	(((v103 as u64)) as *mut u64).write_unaligned(v18);
	v105 = (cx.fp as u64).wrapping_add(42280);
	(((v105 as u64)) as *mut u64).write_unaligned(v19);
	v107 = (cx.fp as u64).wrapping_add(42288);
	(((v107 as u64)) as *mut u64).write_unaligned(v20);
	v109 = (cx.fp as u64).wrapping_add(42296);
	(((v109 as u64)) as *mut u64).write_unaligned(v21);
	v111 = (cx.fp as u64).wrapping_add(42304);
	(((v111 as u64)) as *mut u64).write_unaligned(v22);
	v113 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v95 as u64) as *const u8, (v113 as u64) as *mut u8, 72);
	v115 = (cx.fp as u64).wrapping_add(16896);
	core::ptr::copy((v113 as u64) as *const u8, (v115 as u64) as *mut u8, 72);
	v117 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v115 as u64) as *const u8, (v117 as u64) as *mut u8, 72);
	v119 = (cx.fp as u64).wrapping_add(42752);
	core::ptr::copy((v117 as u64) as *const u8, (v119 as u64) as *mut u8, 72);
	v121 = (cx.fp as u64).wrapping_add(42824);
	v124 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v121 as u64)) as *mut u64).write_unaligned(v10.wrapping_add(((((v124 & ((!63u64)))) as u64))));
	v130 = (cx.fp as u64).wrapping_add(45568);
	core::ptr::copy((v119 as u64) as *const u8, (v130 as u64) as *mut u8, 80);
	v132 = (cx.fp as u64).wrapping_add(14336);
	core::ptr::copy((v130 as u64) as *const u8, (v132 as u64) as *mut u8, 80);
	core::ptr::copy((v132 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return;
	} else {
		(v139, v140, v141) = (v9, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v142 = any(&v139);
				if v142 {
					v163 = cgt_r(sub_r(v140, v141), splat(1u32 as u32));
					v164 = and_r(v139, v163);
					v165 = any(&v164);
					if v165 {
						v169 = R(core::array::from_fn(|r| vshlq_u32(add_r(v141, v140).0[r], vdupq_n_s32(-1))));
						v174 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v164, v169), 136);
						v175 = R(core::array::from_fn(|r| vshlq_u32(v174.0[r], vdupq_n_s32(-5))));
						v179 = cle_r(add_r(v175, mul_r(splat(2u32 as u32), v169)), v93);
						v180 = and_r(v164, v179);
						v181 = bic_r(v164, v179);
						v182 = bsl_r(v180, v169, v141);
						v183 = bsl_r(v181, v169, v140);
						(v139, v140, v141) = (v164, v183, v182);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v146 = add64(splat64(v10 as u64), mul64(cat_w(v141, R([vdupq_n_u32(0); 2])), splat64(136u64 as u64)));
			v147 = fla((cx.fp as u64).wrapping_add(24320), 152);
			v148 = fla((cx.fp as u64).wrapping_add(44544), 152);
			v150 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(124u64)) as *const u8, v141, 136);
			v151 = v94.wrapping_add(64u64);
			v152 = (((v151 as u64)) as *const u64).read_unaligned();
			v154 = (((v152.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v156 = ceq_r(splat(v154 as u32), v150);
			v157 = any(&v156);
			v158 = bic_r(v9, v156);
			v159 = any(&v158);
			if v159 {
				'b24: {
					if v157 {
						v186 = (((v94 as u64)) as *const u64).read_unaligned();
						v187 = (((v151 as u64)) as *const u64).read_unaligned();
						v189 = (((v187.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v191 = v186.wrapping_sub(((v189 as u64)));
						(v194, v195) = (v156, v191);
						break 'b24;
					} else {
						(v194, v195) = (v28, v38);
						break 'b24;
					}
				}
				'b31: {
					v196 = bic_r(v9, v194);
					if ((v154 == 0u32)) {
						v199 = bsl_w(v196, splat64(0u64 as u64), splat64(v195 as u64));
						v203 = v199;
						break 'b31;
					} else {
						v201 = any(&v196);
						if v201 {
							'b43: {
								v229 = (((v151 as u64)) as *const u64).read_unaligned();
								v231 = (((v229.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v233 = ceq_r(splat(v231 as u32), v150);
								v234 = and_r(v196, v233);
								v235 = any(&v234);
								if v235 {
									v239 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
									v240 = (((v151 as u64)) as *const u64).read_unaligned();
									v242 = (((v240.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v245 = bsl_w(v234, splat64(v239.wrapping_sub(((v242 as u64))) as u64), splat64(v195 as u64));
									v246 = orr_r(v194, v234);
									(v249, v250) = (v246, v245);
									break 'b43;
								} else {
									(v249, v250) = (v194, splat64(v195 as u64));
									break 'b43;
								}
							}
							v251 = bic_r(v196, v249);
							if ((v231 == 0u32)) {
								v254 = bsl_w(v251, splat64(0u64 as u64), v250);
								v203 = v254;
								break 'b31;
							} else {
								v256 = any(&v251);
								if v256 {
									'b68: {
										v258 = (((v151 as u64)) as *const u64).read_unaligned();
										v260 = (((v258.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v262 = ceq_r(splat(v260 as u32), v150);
										v263 = and_r(v251, v262);
										v264 = any(&v263);
										if v264 {
											v268 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
											v269 = (((v151 as u64)) as *const u64).read_unaligned();
											v271 = (((v269.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
											v274 = bsl_w(v263, splat64(v268.wrapping_sub(((v271 as u64))) as u64), v250);
											v275 = orr_r(v249, v263);
											(v278, v279) = (v275, v274);
											break 'b68;
										} else {
											(v278, v279) = (v249, v250);
											break 'b68;
										}
									}
									v280 = bic_r(v251, v278);
									if ((v260 == 0u32)) {
										v283 = bsl_w(v280, splat64(0u64 as u64), v279);
										v203 = v283;
										break 'b31;
									} else {
										v285 = any(&v280);
										if v285 {
											'b111: {
												v287 = (((v151 as u64)) as *const u64).read_unaligned();
												v289 = (((v287.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
												v291 = ceq_r(splat(v289 as u32), v150);
												v292 = and_r(v280, v291);
												v293 = any(&v292);
												if v293 {
													v297 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
													v298 = (((v151 as u64)) as *const u64).read_unaligned();
													v300 = (((v298.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v303 = bsl_w(v292, splat64(v297.wrapping_sub(((v300 as u64))) as u64), v279);
													v304 = orr_r(v278, v292);
													(v307, v308) = (v304, v303);
													break 'b111;
												} else {
													(v307, v308) = (v278, v279);
													break 'b111;
												}
											}
											v309 = bic_r(v280, v307);
											if ((v289 == 0u32)) {
												v312 = bsl_w(v309, splat64(0u64 as u64), v308);
												v203 = v312;
												break 'b31;
											} else {
												v314 = any(&v309);
												if v314 {
													'b167: {
														v316 = (((v151 as u64)) as *const u64).read_unaligned();
														v318 = (((v316.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
														v320 = ceq_r(splat(v318 as u32), v150);
														v321 = and_r(v309, v320);
														v322 = any(&v321);
														if v322 {
															v326 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
															v327 = (((v151 as u64)) as *const u64).read_unaligned();
															v329 = (((v327.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
															v332 = bsl_w(v321, splat64(v326.wrapping_sub(((v329 as u64))) as u64), v308);
															v333 = orr_r(v307, v321);
															(v336, v337) = (v333, v332);
															break 'b167;
														} else {
															(v336, v337) = (v307, v308);
															break 'b167;
														}
													}
													v338 = bic_r(v309, v336);
													if ((v318 == 0u32)) {
														v341 = bsl_w(v338, splat64(0u64 as u64), v337);
														v203 = v341;
														break 'b31;
													} else {
														v343 = any(&v338);
														if v343 {
															'b218: {
																v345 = (((v151 as u64)) as *const u64).read_unaligned();
																v347 = (((v345.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																v349 = ceq_r(splat(v347 as u32), v150);
																v350 = and_r(v338, v349);
																v351 = any(&v350);
																if v351 {
																	v355 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																	v356 = (((v151 as u64)) as *const u64).read_unaligned();
																	v358 = (((v356.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																	v361 = bsl_w(v350, splat64(v355.wrapping_sub(((v358 as u64))) as u64), v337);
																	v362 = orr_r(v336, v350);
																	(v365, v366) = (v362, v361);
																	break 'b218;
																} else {
																	(v365, v366) = (v336, v337);
																	break 'b218;
																}
															}
															v367 = bic_r(v338, v365);
															if ((v347 == 0u32)) {
																v370 = bsl_w(v367, splat64(0u64 as u64), v366);
																v203 = v370;
																break 'b31;
															} else {
																v372 = any(&v367);
																if v372 {
																	'b263: {
																		v374 = (((v151 as u64)) as *const u64).read_unaligned();
																		v376 = (((v374.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v378 = ceq_r(splat(v376 as u32), v150);
																		v379 = and_r(v367, v378);
																		v380 = any(&v379);
																		if v380 {
																			v384 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																			v385 = (((v151 as u64)) as *const u64).read_unaligned();
																			v387 = (((v385.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																			v390 = bsl_w(v379, splat64(v384.wrapping_sub(((v387 as u64))) as u64), v366);
																			v391 = orr_r(v365, v379);
																			(v394, v395) = (v391, v390);
																			break 'b263;
																		} else {
																			(v394, v395) = (v365, v366);
																			break 'b263;
																		}
																	}
																	v396 = bic_r(v367, v394);
																	if ((v376 == 0u32)) {
																		v399 = bsl_w(v396, splat64(0u64 as u64), v395);
																		v203 = v399;
																		break 'b31;
																	} else {
																		v401 = any(&v396);
																		if v401 {
																			'b284: {
																				v403 = (((v151 as u64)) as *const u64).read_unaligned();
																				v405 = (((v403.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																				v407 = ceq_r(splat(v405 as u32), v150);
																				v408 = and_r(v396, v407);
																				v409 = any(&v408);
																				if v409 {
																					v413 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																					v414 = (((v151 as u64)) as *const u64).read_unaligned();
																					v416 = (((v414.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																					v419 = bsl_w(v408, splat64(v413.wrapping_sub(((v416 as u64))) as u64), v395);
																					v420 = orr_r(v394, v408);
																					(v423, v424) = (v420, v419);
																					break 'b284;
																				} else {
																					(v423, v424) = (v394, v395);
																					break 'b284;
																				}
																			}
																			v425 = bic_r(v396, v423);
																			if ((v405 == 0u32)) {
																				v428 = bsl_w(v425, splat64(0u64 as u64), v424);
																				v203 = v428;
																				break 'b31;
																			} else {
																				v430 = bsl_w(v425, splat64(0u64 as u64), v424);
																				v203 = v430;
																				break 'b31;
																			}
																		} else {
																			v203 = v395;
																			break 'b31;
																		}
																	}
																} else {
																	v203 = v366;
																	break 'b31;
																}
															}
														} else {
															v203 = v337;
															break 'b31;
														}
													}
												} else {
													v203 = v308;
													break 'b31;
												}
											}
										} else {
											v203 = v279;
											break 'b31;
										}
									}
								} else {
									v203 = v250;
									break 'b31;
								}
							}
						} else {
							v203 = splat64(v195 as u64);
							break 'b31;
						}
					}
				}
				v204 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, v141, 136);
				{ let i = words2(iota(0)); stjf_u64(add64(v203, cat_w(v204, R([vdupq_n_u32(0); 2]))), |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v208 = fla((cx.fp as u64).wrapping_add(44552), 152);
				v210 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				{ let i = words2(iota(0)); stjf_u64(splat64(v210 as u64), |j| (((cx.fp as u64).wrapping_add(44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v141, 136), &v9, 136);
				v214 = fla((cx.fp as u64).wrapping_add(49664), 152);
				cpyb((cx.fp as u64).wrapping_add(49664), (cx.fp as u64).wrapping_add(44544), &v9, 152);
				v216 = fla((cx.fp as u64).wrapping_add(29184), 152);
				cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(49664), &v9, 152);
				cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(29184), &v9, 152);
				v220 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, v141, 136);
				v221 = R(core::array::from_fn(|r| vshlq_u32(v220.0[r], vdupq_n_s32(-5))));
				v223 = add_r(v221, mul_r(splat(2u32 as u32), v141));
				v225 = clt_r(v93, v223);
				v226 = bic_r(v9, v225);
				v227 = any(&v226);
				if v227 {
					v432 = sub_r(v93, v223);
					v434 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v226, v141), 136);
					v435 = mul_r(v432, splat(32u32 as u32));
					v437 = cge_r(v435, v434);
					v438 = and_r(v226, v437);
					v439 = orr_r(v225, v438);
					v440 = bic_r(v226, v439);
					v441 = any(&v440);
					if v441 {
						v444 = sub_r(v434, v435);
						v446 = clt_r(splat(32u32 as u32), v444);
						v447 = bic_r(v440, v446);
						v448 = bsl_r(v447, v444, splat(32u32 as u32));
						if v441 {
							if ((0u32 < v60)) {
								(v451, v452, v453) = (v440, 0u32, splat(if v56 { u32::MAX } else { 0 }));
								'l59: loop {
									'b75: {
										v454 = any(&v451);
										if v454 {
											(v463, v464) = (v451, 0u32);
											'l74: loop {
												v465 = fla((cx.fp as u64).wrapping_add(35328), 32);
												v467 = ((v464 as u64)).wrapping_mul(4u64);
												{ let i = words2(iota(0)); stj_u32(v463, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v467 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												v470 = bic_r(v463, v439);
												v471 = any(&v470);
												if v471 {
													v477 = v464.wrapping_add(1u32);
													if v471 {
														if ((v477 < 8u32)) {
															(v463, v464) = (v470, v477);
															continue 'l74;
														} else {
															break 'b75;
														}
													} else {
														break 'b75;
													}
												} else {
													break 'b75;
												}
											}
										} else {
											break 'b75;
										}
									}
									v473 = bic_r(v451, v439);
									(v485, v486, v487) = (v473, 0u32, v453);
									'l84: loop {
										'b110: {
											v488 = any(&v485);
											if v488 {
												v495 = clt_r(splat(v486 as u32), v448);
												v496 = and_r(v485, v495);
												v497 = any(&v496);
												if v497 {
													'b131: {
														v500 = add_r(v435, splat(v486 as u32));
														v501 = b9_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v496, v147, v500);
														if v497 {
															(v504, v505, v506) = (v496, 0u32, v487);
															'l130: loop {
																v507 = v452.wrapping_add(v505);
																if ((v507 >= v60)) {
																	v510 = v506;
																	break 'b131;
																} else {
																	'b175: {
																		v517 = any(&v504);
																		if v517 {
																			'b186: {
																				v522 = (((v11.wrapping_add((((v507 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v523 = (v522 & 255u32);
																				v524 = v522.wrapping_shr(8u32 as u32);
																				if ((v523 == 1u32)) {
																					v532 = lda_u16(v501, v504);
																					v535 = bsl_r(v504, ceq_r(v532, splat(v524 as u32)), v506);
																					(v539, v540) = (v504, v535);
																					break 'b186;
																				} else {
																					if ((v523 == 2u32)) {
																						v544 = lda_u16(add64(v501, splat64(2u64 as u64)), v504);
																						v547 = bsl_r(v504, ceq_r(v544, splat(v524 as u32)), v506);
																						(v539, v540) = (v504, v547);
																						break 'b186;
																					} else {
																						if ((v523 == 3u32)) {
																							v551 = (v524 & 255u32);
																							v552 = v524.wrapping_shr(8u32 as u32);
																							v553 = add64(v501, splat64(4u64 as u64));
																							v554 = lda_u8(v553, v504);
																							v557 = ceq_r(and_r(v554, splat(v551 as u32)), splat(v551 as u32));
																							v558 = v557;
																							v559 = and_r(v504, v558);
																							v560 = lda_u8(v553, v559);
																							v565 = bsl_r(v504, and_r(v557, ceq_r(and_r(v560, splat(v552 as u32)), splat(0u32 as u32))), v506);
																							(v539, v540) = (v504, v565);
																							break 'b186;
																						} else {
																							if ((v523 == 18u32)) {
																								v569 = b1_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																								v571 = bsl_r(v504, cne_r(v569, splat(4294967295u32 as u32)), v506);
																								(v539, v540) = (v504, v571);
																								break 'b186;
																							} else {
																								if ((v523 == 22u32)) {
																									v575 = bsl_r(v504, splat(if false { u32::MAX } else { 0 }), v506);
																									v576 = b10_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																									v577 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500, v576);
																									(v581, v582, v583, v584) = (v504, v577, v575, v28);
																									'l238: loop {
																										'b259: {
																											v585 = any(&v581);
																											if v585 {
																												v591 = cne_r(v582, splat(4294967295u32 as u32));
																												v592 = and_r(v581, v591);
																												v593 = any(&v592);
																												if v593 {
																													v596 = b11_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v592, v147, v582);
																													v599 = cne_r(and_r(v596, splat(1u32 as u32)), splat(0u32 as u32));
																													v600 = and_r(v592, v599);
																													v601 = bsl_r(v600, splat(if true { u32::MAX } else { 0 }), v583);
																													v602 = orr_r(v584, v600);
																													v603 = bic_r(v592, v602);
																													v604 = bic_r(v603, v439);
																													v605 = any(&v604);
																													if v605 {
																														v608 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v604, v147, v582, v576);
																														(v581, v582, v583, v584) = (v604, v608, v601, v602);
																														continue 'l238;
																													} else {
																														v587 = v601;
																														break 'b259;
																													}
																												} else {
																													v587 = v583;
																													break 'b259;
																												}
																											} else {
																												v587 = v583;
																												break 'b259;
																											}
																										}
																										v588 = bic_r(v504, v439);
																										(v539, v540) = (v588, v587);
																										break 'b186;
																									}
																								} else {
																									if ((v523 == 21u32)) {
																										v611 = bsl_r(v504, splat(if false { u32::MAX } else { 0 }), v506);
																										v612 = b3_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																										v613 = b4_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																										(v617, v618, v619, v620) = (v504, v613, v611, v28);
																										'l250: loop {
																											'b268: {
																												v621 = any(&v617);
																												if v621 {
																													v627 = cne_r(v618, splat(4294967295u32 as u32));
																													v628 = and_r(v617, v627);
																													v629 = any(&v628);
																													if v629 {
																														v632 = b11_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v628, v147, v618);
																														v635 = cne_r(and_r(v632, splat(1u32 as u32)), splat(0u32 as u32));
																														v636 = and_r(v628, v635);
																														v637 = bsl_r(v636, splat(if true { u32::MAX } else { 0 }), v619);
																														v638 = orr_r(v620, v636);
																														v639 = bic_r(v628, v638);
																														v640 = bic_r(v639, v439);
																														v641 = any(&v640);
																														if v641 {
																															v644 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v640, v147, v618, v612);
																															(v617, v618, v619, v620) = (v640, v644, v637, v638);
																															continue 'l250;
																														} else {
																															v623 = v637;
																															break 'b268;
																														}
																													} else {
																														v623 = v619;
																														break 'b268;
																													}
																												} else {
																													v623 = v619;
																													break 'b268;
																												}
																											}
																											v624 = bic_r(v504, v439);
																											(v539, v540) = (v624, v623);
																											break 'b186;
																										}
																									} else {
																										if ((v523 == 19u32)) {
																											v647 = b5_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																											v649 = bsl_r(v504, cgt_r(v647, splat(1u32 as u32)), v506);
																											(v539, v540) = (v504, v649);
																											break 'b186;
																										} else {
																											v651 = bsl_r(v504, splat(if false { u32::MAX } else { 0 }), v506);
																											(v653, v654, v655, v656) = (v504, 0u32, v651, v28);
																											'l262: loop {
																												'b277: {
																													v657 = any(&v653);
																													if v657 {
																														v663 = lda_u8(add64(v501, splat64(5u64 as u64)), v653);
																														v666 = clt_r(splat(v654 as u32), v663);
																														v667 = and_r(v653, v666);
																														v668 = any(&v667);
																														if v668 {
																															v671 = add64(v501, splat64(8u64 as u64));
																															v674 = add64(v671, splat64((((v654 as u64)).wrapping_mul(2u64)) as u64));
																															v675 = lda_u16(v674, v667);
																															v678 = ceq_r(v675, splat(v524 as u32));
																															v679 = and_r(v667, v678);
																															v680 = bsl_r(v679, splat(if true { u32::MAX } else { 0 }), v655);
																															v681 = orr_r(v656, v679);
																															v682 = bic_r(v667, v681);
																															v683 = bic_r(v682, v439);
																															v684 = lda_u16(v674, v683);
																															v687 = cgt_r(v684, splat(v524 as u32));
																															v688 = and_r(v683, v687);
																															v689 = orr_r(v681, v688);
																															v690 = bic_r(v667, v689);
																															v691 = bic_r(v690, v439);
																															v692 = any(&v691);
																															if v692 {
																																v695 = v654.wrapping_add(1u32);
																																(v653, v654, v655, v656) = (v691, v695, v680, v689);
																																continue 'l262;
																															} else {
																																v659 = v680;
																																break 'b277;
																															}
																														} else {
																															v659 = v655;
																															break 'b277;
																														}
																													} else {
																														v659 = v655;
																														break 'b277;
																													}
																												}
																												v660 = bic_r(v504, v439);
																												(v539, v540) = (v660, v659);
																												break 'b186;
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																			v541 = any(&v539);
																			if v541 {
																				v698 = fla((cx.fp as u64).wrapping_add(35328), 32);
																				v700 = ((v505 as u64)).wrapping_mul(4u64);
																				v701 = add64(v698, splat64(v700 as u64));
																				v703 = R(core::array::from_fn(|r| vshlq_u32(and_r(v540, splat(1)).0[r], vdupq_n_s32((((v486 as u32) % 32) as i32)))));
																				v704 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v700 as u64))) as *const u8, iota(0), 32);
																				{ let i = words2(iota(0)); stj_u32(v539, orr_r(v704, v703), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v700 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
																				v528 = v540;
																				break 'b175;
																			} else {
																				v528 = v540;
																				break 'b175;
																			}
																		} else {
																			v528 = v506;
																			break 'b175;
																		}
																	}
																	v529 = bic_r(v504, v439);
																	v530 = any(&v529);
																	if v530 {
																		v709 = v505.wrapping_add(1u32);
																		if v530 {
																			if ((v709 < 8u32)) {
																				(v504, v505, v506) = (v529, v709, v528);
																				continue 'l130;
																			} else {
																				v510 = v528;
																				break 'b131;
																			}
																		} else {
																			v510 = v528;
																			break 'b131;
																		}
																	} else {
																		v510 = v528;
																		break 'b131;
																	}
																}
															}
														} else {
															v510 = v487;
															break 'b131;
														}
													}
													v511 = bic_r(v496, v439);
													v512 = any(&v511);
													if v512 {
														v717 = v486.wrapping_add(1u32);
														(v485, v486, v487) = (v511, v717, v510);
														continue 'l84;
													} else {
														v490 = v510;
														break 'b110;
													}
												} else {
													v490 = v487;
													break 'b110;
												}
											} else {
												v490 = v487;
												break 'b110;
											}
										}
										'b134: {
											v491 = bic_r(v473, v439);
											v492 = any(&v491);
											if v492 {
												if v492 {
													v741 = (words2(and_r(bsl_r(v491, splat(if ((v452.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v491) & 7] as i32);
													if ((v741 != 0)) {
														v722 = 0u32;
														'l164: loop {
															v724 = v452.wrapping_add(v722).wrapping_mul(v62);
															v726 = add_r(add_r(splat(v724 as u32), v223), v432);
															v729 = add64(splat64(v12 as u64), mul64(cat_w(v726, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v730 = fla((cx.fp as u64).wrapping_add(35328), 32);
															v732 = ((v722 as u64)).wrapping_mul(4u64);
															v734 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v732 as u64))) as *const u8, iota(0), 32);
															{ let i = words2(v726); stj_u32(v491, v734, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v492 {
																v747 = v722.wrapping_add(1u32);
																if v492 {
																	'b217: {
																		v750 = (v747 < 8u32);
																		if v750 {
																			v755 = bsl_r(v491, splat(if ((v452.wrapping_add(v747) < v60)) { u32::MAX } else { 0 }), splat(if v750 { u32::MAX } else { 0 }));
																			v758 = v755;
																			break 'b217;
																		} else {
																			v758 = splat(if v750 { u32::MAX } else { 0 });
																			break 'b217;
																		}
																	}
																	v760 = (words2(and_r(v758, splat(1)))[first(&v491) & 7] as i32);
																	if ((v760 != 0)) {
																		v722 = v747;
																		continue 'l164;
																	} else {
																		break 'b134;
																	}
																} else {
																	break 'b134;
																}
															} else {
																break 'b134;
															}
														}
													} else {
														break 'b134;
													}
												} else {
													break 'b134;
												}
											} else {
												break 'b134;
											}
										}
										v461 = any(&v473);
										if v461 {
											v765 = v452.wrapping_add(8u32);
											if v461 {
												if ((v765 < v60)) {
													(v451, v452, v453) = (v473, v765, v490);
													continue 'l59;
												} else {
													return;
												}
											} else {
												return;
											}
										} else {
											return;
										}
									}
								}
							} else {
								return;
							}
						} else {
							return;
						}
					} else {
						return;
					}
				} else {
					return;
				}
			} else {
				v1115 = (((v94 as u64)) as *const u64).read_unaligned();
				v1116 = (((v151 as u64)) as *const u64).read_unaligned();
				v1118 = (((v1116.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v1120 = v1115.wrapping_sub(((v1118 as u64)));
				v1121 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, v141, 136);
				{ let i = words2(iota(0)); stjf_u64(add64(splat64(v1120 as u64), cat_w(v1121, R([vdupq_n_u32(0); 2]))), |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v1125 = fla((cx.fp as u64).wrapping_add(44552), 152);
				v1127 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				{ let i = words2(iota(0)); stjf_u64(splat64(v1127 as u64), |j| (((cx.fp as u64).wrapping_add(44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v141, 136), &v9, 136);
				v1131 = fla((cx.fp as u64).wrapping_add(49664), 152);
				cpyb((cx.fp as u64).wrapping_add(49664), (cx.fp as u64).wrapping_add(44544), &v9, 152);
				v1133 = fla((cx.fp as u64).wrapping_add(29184), 152);
				cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(49664), &v9, 152);
				cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(29184), &v9, 152);
				v1137 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, v141, 136);
				v1138 = R(core::array::from_fn(|r| vshlq_u32(v1137.0[r], vdupq_n_s32(-5))));
				v1140 = add_r(v1138, mul_r(splat(2u32 as u32), v141));
				v1142 = clt_r(v93, v1140);
				v1143 = bic_r(v9, v1142);
				v1144 = any(&v1143);
				if v1144 {
					v773 = sub_r(v93, v1140);
					v775 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v1143, v141), 136);
					v776 = mul_r(v773, splat(32u32 as u32));
					v778 = cge_r(v776, v775);
					v779 = and_r(v1143, v778);
					v780 = orr_r(v1142, v779);
					v781 = bic_r(v1143, v780);
					v782 = any(&v781);
					if v782 {
						v785 = sub_r(v775, v776);
						v787 = clt_r(splat(32u32 as u32), v785);
						v788 = bic_r(v781, v787);
						v789 = bsl_r(v788, v785, splat(32u32 as u32));
						if v782 {
							if ((0u32 < v60)) {
								(v792, v793, v794) = (v781, 0u32, splat(if v56 { u32::MAX } else { 0 }));
								'l40: loop {
									'b51: {
										v795 = any(&v792);
										if v795 {
											(v804, v805) = (v792, 0u32);
											'l50: loop {
												v806 = fla((cx.fp as u64).wrapping_add(35328), 32);
												v808 = ((v805 as u64)).wrapping_mul(4u64);
												{ let i = words2(iota(0)); stj_u32(v804, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v808 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												v811 = bic_r(v804, v780);
												v812 = any(&v811);
												if v812 {
													v818 = v805.wrapping_add(1u32);
													if v812 {
														if ((v818 < 8u32)) {
															(v804, v805) = (v811, v818);
															continue 'l50;
														} else {
															break 'b51;
														}
													} else {
														break 'b51;
													}
												} else {
													break 'b51;
												}
											}
										} else {
											break 'b51;
										}
									}
									v814 = bic_r(v792, v780);
									(v826, v827, v828) = (v814, 0u32, v794);
									'l58: loop {
										'b73: {
											v829 = any(&v826);
											if v829 {
												v836 = clt_r(splat(v827 as u32), v789);
												v837 = and_r(v826, v836);
												v838 = any(&v837);
												if v838 {
													'b88: {
														v841 = add_r(v776, splat(v827 as u32));
														v842 = b9_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v837, v147, v841);
														if v838 {
															(v845, v846, v847) = (v837, 0u32, v828);
															'l87: loop {
																v848 = v793.wrapping_add(v846);
																if ((v848 >= v60)) {
																	v851 = v847;
																	break 'b88;
																} else {
																	'b125: {
																		v858 = any(&v845);
																		if v858 {
																			'b137: {
																				v863 = (((v11.wrapping_add((((v848 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v864 = (v863 & 255u32);
																				v865 = v863.wrapping_shr(8u32 as u32);
																				if ((v864 == 1u32)) {
																					v873 = lda_u16(v842, v845);
																					v876 = bsl_r(v845, ceq_r(v873, splat(v865 as u32)), v847);
																					(v880, v881) = (v845, v876);
																					break 'b137;
																				} else {
																					if ((v864 == 2u32)) {
																						v885 = lda_u16(add64(v842, splat64(2u64 as u64)), v845);
																						v888 = bsl_r(v845, ceq_r(v885, splat(v865 as u32)), v847);
																						(v880, v881) = (v845, v888);
																						break 'b137;
																					} else {
																						if ((v864 == 3u32)) {
																							v892 = (v865 & 255u32);
																							v893 = v865.wrapping_shr(8u32 as u32);
																							v894 = add64(v842, splat64(4u64 as u64));
																							v895 = lda_u8(v894, v845);
																							v898 = ceq_r(and_r(v895, splat(v892 as u32)), splat(v892 as u32));
																							v899 = v898;
																							v900 = and_r(v845, v899);
																							v901 = lda_u8(v894, v900);
																							v906 = bsl_r(v845, and_r(v898, ceq_r(and_r(v901, splat(v893 as u32)), splat(0u32 as u32))), v847);
																							(v880, v881) = (v845, v906);
																							break 'b137;
																						} else {
																							if ((v864 == 18u32)) {
																								v910 = b1_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v845, v147, v841);
																								v912 = bsl_r(v845, cne_r(v910, splat(4294967295u32 as u32)), v847);
																								(v880, v881) = (v845, v912);
																								break 'b137;
																							} else {
																								if ((v864 == 22u32)) {
																									v916 = bsl_r(v845, splat(if false { u32::MAX } else { 0 }), v847);
																									v917 = b10_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v845, v147, v841);
																									v918 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v845, v147, v841, v917);
																									(v922, v923, v924, v925) = (v845, v918, v916, v28);
																									'l195: loop {
																										'b221: {
																											v926 = any(&v922);
																											if v926 {
																												v932 = cne_r(v923, splat(4294967295u32 as u32));
																												v933 = and_r(v922, v932);
																												v934 = any(&v933);
																												if v934 {
																													v937 = b11_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v933, v147, v923);
																													v940 = cne_r(and_r(v937, splat(1u32 as u32)), splat(0u32 as u32));
																													v941 = and_r(v933, v940);
																													v942 = bsl_r(v941, splat(if true { u32::MAX } else { 0 }), v924);
																													v943 = orr_r(v925, v941);
																													v944 = bic_r(v933, v943);
																													v945 = bic_r(v944, v780);
																													v946 = any(&v945);
																													if v946 {
																														v949 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v945, v147, v923, v917);
																														(v922, v923, v924, v925) = (v945, v949, v942, v943);
																														continue 'l195;
																													} else {
																														v928 = v942;
																														break 'b221;
																													}
																												} else {
																													v928 = v924;
																													break 'b221;
																												}
																											} else {
																												v928 = v924;
																												break 'b221;
																											}
																										}
																										v929 = bic_r(v845, v780);
																										(v880, v881) = (v929, v928);
																										break 'b137;
																									}
																								} else {
																									if ((v864 == 21u32)) {
																										v952 = bsl_r(v845, splat(if false { u32::MAX } else { 0 }), v847);
																										v953 = b3_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v845, v147, v841);
																										v954 = b4_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v845, v147, v841);
																										(v958, v959, v960, v961) = (v845, v954, v952, v28);
																										'l210: loop {
																											'b235: {
																												v962 = any(&v958);
																												if v962 {
																													v968 = cne_r(v959, splat(4294967295u32 as u32));
																													v969 = and_r(v958, v968);
																													v970 = any(&v969);
																													if v970 {
																														v973 = b11_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v969, v147, v959);
																														v976 = cne_r(and_r(v973, splat(1u32 as u32)), splat(0u32 as u32));
																														v977 = and_r(v969, v976);
																														v978 = bsl_r(v977, splat(if true { u32::MAX } else { 0 }), v960);
																														v979 = orr_r(v961, v977);
																														v980 = bic_r(v969, v979);
																														v981 = bic_r(v980, v780);
																														v982 = any(&v981);
																														if v982 {
																															v985 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v981, v147, v959, v953);
																															(v958, v959, v960, v961) = (v981, v985, v978, v979);
																															continue 'l210;
																														} else {
																															v964 = v978;
																															break 'b235;
																														}
																													} else {
																														v964 = v960;
																														break 'b235;
																													}
																												} else {
																													v964 = v960;
																													break 'b235;
																												}
																											}
																											v965 = bic_r(v845, v780);
																											(v880, v881) = (v965, v964);
																											break 'b137;
																										}
																									} else {
																										if ((v864 == 19u32)) {
																											v988 = b5_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v845, v147, v841);
																											v990 = bsl_r(v845, cgt_r(v988, splat(1u32 as u32)), v847);
																											(v880, v881) = (v845, v990);
																											break 'b137;
																										} else {
																											v992 = bsl_r(v845, splat(if false { u32::MAX } else { 0 }), v847);
																											(v994, v995, v996, v997) = (v845, 0u32, v992, v28);
																											'l224: loop {
																												'b247: {
																													v998 = any(&v994);
																													if v998 {
																														v1004 = lda_u8(add64(v842, splat64(5u64 as u64)), v994);
																														v1007 = clt_r(splat(v995 as u32), v1004);
																														v1008 = and_r(v994, v1007);
																														v1009 = any(&v1008);
																														if v1009 {
																															v1012 = add64(v842, splat64(8u64 as u64));
																															v1015 = add64(v1012, splat64((((v995 as u64)).wrapping_mul(2u64)) as u64));
																															v1016 = lda_u16(v1015, v1008);
																															v1019 = ceq_r(v1016, splat(v865 as u32));
																															v1020 = and_r(v1008, v1019);
																															v1021 = bsl_r(v1020, splat(if true { u32::MAX } else { 0 }), v996);
																															v1022 = orr_r(v997, v1020);
																															v1023 = bic_r(v1008, v1022);
																															v1024 = bic_r(v1023, v780);
																															v1025 = lda_u16(v1015, v1024);
																															v1028 = cgt_r(v1025, splat(v865 as u32));
																															v1029 = and_r(v1024, v1028);
																															v1030 = orr_r(v1022, v1029);
																															v1031 = bic_r(v1008, v1030);
																															v1032 = bic_r(v1031, v780);
																															v1033 = any(&v1032);
																															if v1033 {
																																v1036 = v995.wrapping_add(1u32);
																																(v994, v995, v996, v997) = (v1032, v1036, v1021, v1030);
																																continue 'l224;
																															} else {
																																v1000 = v1021;
																																break 'b247;
																															}
																														} else {
																															v1000 = v996;
																															break 'b247;
																														}
																													} else {
																														v1000 = v996;
																														break 'b247;
																													}
																												}
																												v1001 = bic_r(v845, v780);
																												(v880, v881) = (v1001, v1000);
																												break 'b137;
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																			v882 = any(&v880);
																			if v882 {
																				v1039 = fla((cx.fp as u64).wrapping_add(35328), 32);
																				v1041 = ((v846 as u64)).wrapping_mul(4u64);
																				v1042 = add64(v1039, splat64(v1041 as u64));
																				v1044 = R(core::array::from_fn(|r| vshlq_u32(and_r(v881, splat(1)).0[r], vdupq_n_s32((((v827 as u32) % 32) as i32)))));
																				v1045 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v1041 as u64))) as *const u8, iota(0), 32);
																				{ let i = words2(iota(0)); stj_u32(v880, orr_r(v1045, v1044), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v1041 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
																				v869 = v881;
																				break 'b125;
																			} else {
																				v869 = v881;
																				break 'b125;
																			}
																		} else {
																			v869 = v847;
																			break 'b125;
																		}
																	}
																	v870 = bic_r(v845, v780);
																	v871 = any(&v870);
																	if v871 {
																		v1050 = v846.wrapping_add(1u32);
																		if v871 {
																			if ((v1050 < 8u32)) {
																				(v845, v846, v847) = (v870, v1050, v869);
																				continue 'l87;
																			} else {
																				v851 = v869;
																				break 'b88;
																			}
																		} else {
																			v851 = v869;
																			break 'b88;
																		}
																	} else {
																		v851 = v869;
																		break 'b88;
																	}
																}
															}
														} else {
															v851 = v828;
															break 'b88;
														}
													}
													v852 = bic_r(v837, v780);
													v853 = any(&v852);
													if v853 {
														v1058 = v827.wrapping_add(1u32);
														(v826, v827, v828) = (v852, v1058, v851);
														continue 'l58;
													} else {
														v831 = v851;
														break 'b73;
													}
												} else {
													v831 = v828;
													break 'b73;
												}
											} else {
												v831 = v828;
												break 'b73;
											}
										}
										'b91: {
											v832 = bic_r(v814, v780);
											v833 = any(&v832);
											if v833 {
												if v833 {
													v1082 = (words2(and_r(bsl_r(v832, splat(if ((v793.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v832) & 7] as i32);
													if ((v1082 != 0)) {
														v1063 = 0u32;
														'l114: loop {
															v1065 = v793.wrapping_add(v1063).wrapping_mul(v62);
															v1067 = add_r(add_r(splat(v1065 as u32), v1140), v773);
															v1070 = add64(splat64(v12 as u64), mul64(cat_w(v1067, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v1071 = fla((cx.fp as u64).wrapping_add(35328), 32);
															v1073 = ((v1063 as u64)).wrapping_mul(4u64);
															v1075 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v1073 as u64))) as *const u8, iota(0), 32);
															{ let i = words2(v1067); stj_u32(v832, v1075, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v833 {
																v1088 = v1063.wrapping_add(1u32);
																if v833 {
																	'b172: {
																		v1091 = (v1088 < 8u32);
																		if v1091 {
																			v1096 = bsl_r(v832, splat(if ((v793.wrapping_add(v1088) < v60)) { u32::MAX } else { 0 }), splat(if v1091 { u32::MAX } else { 0 }));
																			v1099 = v1096;
																			break 'b172;
																		} else {
																			v1099 = splat(if v1091 { u32::MAX } else { 0 });
																			break 'b172;
																		}
																	}
																	v1101 = (words2(and_r(v1099, splat(1)))[first(&v832) & 7] as i32);
																	if ((v1101 != 0)) {
																		v1063 = v1088;
																		continue 'l114;
																	} else {
																		break 'b91;
																	}
																} else {
																	break 'b91;
																}
															} else {
																break 'b91;
															}
														}
													} else {
														break 'b91;
													}
												} else {
													break 'b91;
												}
											} else {
												break 'b91;
											}
										}
										v802 = any(&v814);
										if v802 {
											v1106 = v793.wrapping_add(8u32);
											if v802 {
												if ((v1106 < v60)) {
													(v792, v793, v794) = (v814, v1106, v831);
													continue 'l40;
												} else {
													return;
												}
											} else {
												return;
											}
										} else {
											return;
										}
									}
								}
							} else {
								return;
							}
						} else {
							return;
						}
					} else {
						return;
					}
				} else {
					return;
				}
			}
		}
	}
}

/// The group `l.group`'s threads, 8 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
#[target_feature(enable = "simd128")]
pub unsafe fn label_leaves_w8(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(8) as usize * 0 + 75776);
	for c in 0..n.div_ceil(8) as usize {
		let lid0 = (c * 8) as u32;
		let fp = frames;
		{ let p = (argv.wrapping_add(0).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(0 + lane * 8) as *mut u64).write_unaligned(p); } } 
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 8 <= n {
			b0_label_leaves_f(cx);
		} else {
			b0_label_leaves_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}
