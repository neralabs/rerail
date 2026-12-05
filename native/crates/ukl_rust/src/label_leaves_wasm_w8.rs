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

/// `tape_code`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b1_tape_code(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<4>;
	let mut v7: R<2>;
	let mut v10: R<4>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v21: R<2>;
	let mut v19: R<2>;
	'b3: {
		v0 = k;
		v5 = lda_u64(a0, v0);
		v7 = lda_u32(add64(a0, splat64(100u64 as u64)), v0);
		v10 = add64(v5, sx64(v7));
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v17 = b9_tape_number(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
			v21 = v17;
			break 'b3;
		} else {
			v19 = b15_tape_number(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v11, a1);
			v21 = v19;
			break 'b3;
		}
	}
	return add64(v10, mul64(cat_w(v21, R([vdupq_n_u32(0); 2])), splat64(24u64 as u64)));
}

/// `tape_next`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b2_tape_next(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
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
			v31 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v27, v18, v19, v22, 0u32, v30);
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
							v102 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v97, v18, v19, v22, 0u32, v101);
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
					v148 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v82, v18, v19, v22, 0u32, v79);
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
					v195 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v82, v18, v19, v22, 0u32, a1);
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

/// `tape_siblings_end`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b3_tape_siblings_end(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v15: R<2>;
	let mut v13: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = b10_tape_parent(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a1);
			v15 = v11;
			break 'b3;
		} else {
			v13 = b16_tape_parent(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, v5, a1);
			v15 = v13;
			break 'b3;
		}
	}
	'b8: {
		v17 = ceq_r(v15, splat(4294967295u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b9: {
				v21 = (l64(a0)[first(&v18) & 7] as u64);
				v23 = eq64(a0, splat64(v21 as u64));
				v24 = bic_r(v18, v23);
				v25 = any(&v24);
				if v25 {
					v30 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v18, a0, v15);
					v34 = v30;
					break 'b9;
				} else {
					v32 = b14_tape_end_of(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v18, v21, v15);
					v34 = v32;
					break 'b9;
				}
			}
			v35 = bsl_r(v18, v34, splat(0u32 as u32));
			v28 = v35;
			break 'b8;
		} else {
			v28 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v28;
}

/// `tape_next_in`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b4_tape_next_in(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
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
		v19 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v2, v14, v15, v18, 0u32, a1);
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

/// `tape_flags`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b5_tape_flags(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u64;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: bool;
	let mut v10: R<4>;
	let mut v14: R<4>;
	let mut v12: R<4>;
	let mut v16: R<2>;
	'b3: {
		v0 = k;
		v4 = (l64(a0)[first(&v0) & 7] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v0, v6);
		v8 = any(&v7);
		if v8 {
			v10 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
			v14 = v10;
			break 'b3;
		} else {
			v12 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v4, a1);
			v14 = v12;
			break 'b3;
		}
	}
	v16 = lda_u8(add64(v14, splat64(4u64 as u64)), v0);
	return v16;
}

/// `tape_end_of`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b6_tape_end_of(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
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
		v17 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v12, v13, v16, 0u32, a1);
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
unsafe fn b7_tape_first_child(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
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
		v16 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v11, v12, v15, 0u32, a1);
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
unsafe fn b8_tape_size(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: u64;
	let mut v11: R<2>;
	v0 = k;
	v4 = fla((cx.fp as u64).wrapping_add(0), 152);
	cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v0, 152);
	v6 = ld_u64(((cx.fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
	v7 = add64(v4, splat64(16u64 as u64));
	v8 = fla((cx.fp as u64).wrapping_add(8), 152);
	v9 = ld_u64(((cx.fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
	v10 = (((cx.fp as u64).wrapping_add(8).wrapping_add(first(&v0) as u64 * 152)) as *const u64).read_unaligned();
	v11 = b11_clif_tape_size(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v6, v7, v10, a1);
	return v11;
}

/// `tape_number`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b9_tape_number(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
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
	let mut v258: R<2>;
	let mut v268: R<2>;
	let mut v264: u64;
	let mut v266: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v279: R<4>;
	let mut v283: R<4>;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v297: R<4>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: u64;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v324: R<2>;
	let mut v320: u64;
	let mut v322: R<2>;
	let mut v328: R<2>;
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
								v258 = bsl_r(v211, add_r(v203, splat(8u32 as u32)), v203);
								(v202, v203, v204) = (v211, v258, v254);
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
						v268 = splat(16u32 as u32);
						break 'b42;
					} else {
						v264 = ((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v266 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v264 as u64))) as *const u8, iota(0), 152);
						v268 = v266;
						break 'b42;
					}
				}
				'b47: {
					v270 = and_r(R(core::array::from_fn(|r| vshlq_u32(v268.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v273 = add_r(v110, mul_r(splat(2u32 as u32), sub_r(v139, splat(1u32 as u32))));
					v275 = clt_r(v273, v123);
					v276 = bic_r(v69, v275);
					v279 = add64(v166, cat_w(bsl_r(v276, v123, v273), R([vdupq_n_u32(0); 2])));
					if v70 {
						if v70 {
							v313 = lda_u16(add64(v34, v279), v69);
							v314 = cat_w(v313, R([vdupq_n_u32(0); 2]));
							v283 = v314;
							break 'b47;
						} else {
							v283 = splat64(v24 as u64);
							break 'b47;
						}
					} else {
						v283 = splat64(v24 as u64);
						break 'b47;
					}
				}
				'b50: {
					v286 = add_r(v189, (lo::<2, 4>(and_r(v283, splat64(65535u64 as u64)))));
					v288 = add_r(v286, mul_r(v207, v270));
					v290 = clt_r(v288, v123);
					v291 = bic_r(v69, v290);
					v297 = lda_u64(add64(v34, add64(v166, cat_w(bsl_r(v291, v123, v288), R([vdupq_n_u32(0); 2])))), v69);
					v299 = cge_r(v270, splat(8u32 as u32));
					v300 = bic_r(v69, v299);
					v301 = (!0u64);
					v308 = lo::<2, 4>(and_r(v297, bsl_w(v300, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v270, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v301 as u64))));
					v309 = sub_r(v60, v65);
					if v73 {
						v324 = splat(16u32 as u32);
						break 'b50;
					} else {
						v320 = ((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v322 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v320 as u64))) as *const u8, iota(0), 152);
						v324 = v322;
						break 'b50;
					}
				}
				v328 = bsl_r(v69, add_r(add_r(v65, mul_r(v309, v324)), v308), v60);
				v76 = v328;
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
unsafe fn b10_tape_parent(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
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
			v26 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v22, v13, v14, v17, 0u32, v25);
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
							v93 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v88, v13, v14, v17, 0u32, v92);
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

/// `clif_tape_size`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b11_clif_tape_size(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v24: R<4>;
	let mut v22: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	'b3: {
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
			v20 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, a0, a1, a2, 0u32, a3);
			v24 = v20;
			break 'b3;
		} else {
			v22 = b17_clif_f16_get(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v9, v13, a2, 0u32, a3);
			v24 = v22;
			break 'b3;
		}
	}
	'b6: {
		v27 = ne64(and_r(v24, splat64(1u64 as u64)), splat64(0u64 as u64));
		v28 = bic_r(v2, v27);
		v29 = any(&v28);
		if v29 {
			v32 = lo::<2, 4>(shr64(v24, (1u64 as u32) % 64));
			v34 = clt_r(v32, splat(1u32 as u32));
			v35 = bic_r(v28, v34);
			v37 = bsl_r(v28, bsl_r(v35, v32, splat(1u32 as u32)), splat(1u32 as u32));
			v40 = v37;
			break 'b6;
		} else {
			v40 = splat(1u32 as u32);
			break 'b6;
		}
	}
	return v40;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b12_clif_f16_get(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: u32, a4: R<2>) -> R<4> {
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
	let mut v310: R<2>;
	let mut v320: R<2>;
	let mut v318: R<2>;
	let mut v322: u32;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v333: R<4>;
	let mut v337: R<4>;
	let mut v364: R<2>;
	let mut v365: R<4>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v351: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v360: R<4>;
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
								v310 = bsl_r(v263, add_r(v255, splat(8u32 as u32)), v255);
								(v254, v255, v256) = (v263, v310, v306);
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
						v320 = splat(16u32 as u32);
						break 'b48;
					} else {
						v318 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
						v320 = v318;
						break 'b48;
					}
				}
				'b53: {
					v322 = (v114.wrapping_add(16u32) & 31u32);
					v324 = and_r(R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32(-(((v322 as u32) % 32) as i32))))), splat(15u32 as u32));
					v327 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v191, splat(1u32 as u32))));
					v329 = clt_r(v327, v173);
					v330 = bic_r(v98, v329);
					v333 = add64(v218, cat_w(bsl_r(v330, v173, v327), R([vdupq_n_u32(0); 2])));
					if v100 {
						if v100 {
							v364 = lda_u16(add64(a0, v333), v98);
							v365 = cat_w(v364, R([vdupq_n_u32(0); 2]));
							v337 = v365;
							break 'b53;
						} else {
							v337 = splat64(v26 as u64);
							break 'b53;
						}
					} else {
						v337 = splat64(v26 as u64);
						break 'b53;
					}
				}
				v340 = add_r(v241, (lo::<2, 4>(and_r(v337, splat64(65535u64 as u64)))));
				v342 = add_r(v340, mul_r(v259, v324));
				v344 = clt_r(v342, v173);
				v345 = bic_r(v98, v344);
				v351 = lda_u64(add64(a0, add64(v218, cat_w(bsl_r(v345, v173, v342), R([vdupq_n_u32(0); 2])))), v98);
				v353 = cge_r(v324, splat(8u32 as u32));
				v354 = bic_r(v98, v353);
				v360 = and_r(v351, bsl_w(v354, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v324, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v77 as u64)));
				v121 = v360;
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
unsafe fn b13_tape_code(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: u32;
	let mut v10: u64;
	let mut v11: R<2>;
	v0 = k;
	v5 = (((a0 as u64)) as *const u64).read_unaligned();
	v7 = (((a0.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
	v10 = v5.wrapping_add(((((v7 as i32)) as u64)));
	v11 = b15_tape_number(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
	return add64(splat64(v10 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 2])), splat64(24u64 as u64)));
}

/// `tape_end_of`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b14_tape_end_of(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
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
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v10 as u64) as *mut u8, 152);
		v12 = (((v10 as u64)) as *const u64).read_unaligned();
		v13 = v10.wrapping_add(16u64);
		v14 = (cx.fp as u64).wrapping_add(8);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = b17_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v12, v13, v15, 0u32, a1);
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
	v33 = add_r(a1, v32);
	v34 = add_r(a1, splat(1u32 as u32));
	v36 = clt_r(v33, v34);
	v37 = bic_r(v2, v36);
	v38 = bsl_r(v37, v33, v34);
	v43 = (((v13.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v45 = clt_r(v38, splat(v43 as u32));
	v46 = bic_r(v2, v45);
	v47 = bsl_r(v46, splat(v43 as u32), v38);
	v49 = clt_r(v47, v34);
	v50 = bic_r(v2, v49);
	return bsl_r(v50, v47, v34);
}

/// `tape_number`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b15_tape_number(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v11: R<2>;
	let mut v24: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v65: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v85: u32;
	let mut v83: u32;
	let mut v94: u32;
	let mut v92: u32;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v98: R<4>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v108: u64;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v132: u32;
	let mut v130: u32;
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
	let mut v154: u64;
	let mut v156: R<4>;
	let mut v159: R<2>;
	let mut v172: R<4>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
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
	let mut v219: R<2>;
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
	let mut v258: R<2>;
	let mut v268: u32;
	let mut v266: u32;
	let mut v270: u32;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<4>;
	let mut v283: R<4>;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v297: R<4>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: u64;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v324: u32;
	let mut v322: u32;
	let mut v328: R<2>;
	'b5: {
		v11 = k;
		v24 = 0u64;
		v32 = (cx.fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v32 as u64) as *mut u8, 152);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v35 = v32.wrapping_add(16u64);
		v36 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v41 = (((v35.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v42 = mul_r(v36, splat(v41 as u32));
		v47 = (((v35.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v48 = add_r(v42, splat(v47 as u32));
		v49 = and_r(a1, splat(1023u32 as u32));
		v50 = cat_w(v48, R([vdupq_n_u32(0); 2]));
		v57 = lda_u8(add64(splat64(v34 as u64), add64(v50, cat_w(v49, R([vdupq_n_u32(0); 2])))), v11);
		v60 = lo::<2, 4>(and_r(cat_w(v57, R([vdupq_n_u32(0); 2])), splat64(255u64 as u64)));
		v65 = (((v35.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v67 = clt_r(v60, splat(v65 as u32));
		v68 = and_r(v11, v67);
		v69 = bic_r(v11, v68);
		v70 = any(&v69);
		if v70 {
			'b6: {
				v73 = false;
				if v73 {
					v85 = 16u32;
					break 'b6;
				} else {
					v83 = (((v35.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v85 = v83;
					break 'b6;
				}
			}
			'b9: {
				if v73 {
					v94 = 16u32;
					break 'b9;
				} else {
					v92 = (((v35.wrapping_add((((60u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = v92;
					break 'b9;
				}
			}
			'b12: {
				v95 = mul_r(v36, splat(4u32 as u32));
				v96 = (v94 as u64);
				v98 = add64(splat64(v96 as u64), cat_w(v95, R([vdupq_n_u32(0); 2])));
				if v70 {
					v102 = ld_u32((0u64.wrapping_add((v96 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v69, v95), 1);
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
				v111 = add_r(v95, splat(4u32 as u32));
				v113 = add64(splat64(v96 as u64), cat_w(v111, R([vdupq_n_u32(0); 2])));
				if v70 {
					v117 = ld_u32((0u64.wrapping_add((v96 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v69, v111), 1);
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
					v132 = 16u32;
					break 'b18;
				} else {
					v130 = (((v35.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v132 = v130;
					break 'b18;
				}
			}
			'b23: {
				v135 = sub_r(splat(v132.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v95);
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
						v154 = (v85 as u64);
						v156 = add64(splat64(v154 as u64), cat_w(v153, R([vdupq_n_u32(0); 2])));
						if v145 {
							if v145 {
								v179 = ld_u16((0u64.wrapping_add((v154 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v144, v153), 1);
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
				v166 = (v85 as u64);
				v168 = add64(splat64(v166 as u64), cat_w(v165, R([vdupq_n_u32(0); 2])));
				if v70 {
					if v70 {
						v198 = ld_u16((0u64.wrapping_add((v166 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v69, v165), 1);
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
							v219 = bsl_r(v218, v123, v215);
							v224 = ld_u64((0u64.wrapping_add((v166 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v211, v219), 1);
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
								v258 = bsl_r(v211, add_r(v203, splat(8u32 as u32)), v203);
								(v202, v203, v204) = (v211, v258, v254);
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
						v268 = 16u32;
						break 'b42;
					} else {
						v266 = (((v35.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v268 = v266;
						break 'b42;
					}
				}
				'b47: {
					v270 = (v268.wrapping_shr(16u32 as u32) & 15u32);
					v273 = add_r(v110, mul_r(splat(2u32 as u32), sub_r(v139, splat(1u32 as u32))));
					v275 = clt_r(v273, v123);
					v276 = bic_r(v69, v275);
					v277 = bsl_r(v276, v123, v273);
					v279 = add64(splat64(v166 as u64), cat_w(v277, R([vdupq_n_u32(0); 2])));
					if v70 {
						if v70 {
							v313 = ld_u16((0u64.wrapping_add((v166 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v69, v277), 1);
							v314 = cat_w(v313, R([vdupq_n_u32(0); 2]));
							v283 = v314;
							break 'b47;
						} else {
							v283 = splat64(v24 as u64);
							break 'b47;
						}
					} else {
						v283 = splat64(v24 as u64);
						break 'b47;
					}
				}
				'b50: {
					v286 = add_r(v189, (lo::<2, 4>(and_r(v283, splat64(65535u64 as u64)))));
					v288 = add_r(v286, mul_r(v207, splat(v270 as u32)));
					v290 = clt_r(v288, v123);
					v291 = bic_r(v69, v290);
					v292 = bsl_r(v291, v123, v288);
					v297 = ld_u64((0u64.wrapping_add((v166 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v69, v292), 1);
					v299 = splat(if ((v270 >= 8u32)) { u32::MAX } else { 0 });
					v300 = bic_r(v69, v299);
					v301 = (!0u64);
					v308 = lo::<2, 4>(and_r(v297, bsl_w(v300, splat64(1u64.wrapping_shl(((v270.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v301 as u64))));
					v309 = sub_r(v60, splat(v65 as u32));
					if v73 {
						v324 = 16u32;
						break 'b50;
					} else {
						v322 = (((v35.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v324 = v322;
						break 'b50;
					}
				}
				v328 = bsl_r(v69, add_r(add_r(splat(v65 as u32), mul_r(v309, splat(v324 as u32))), v308), v60);
				v76 = v328;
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
unsafe fn b16_tape_parent(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v71: bool;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<4>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v105: R<4>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<4>;
	'b5: {
		v4 = k;
		v11 = (cx.fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v11 as u64) as *mut u8, 152);
		v13 = (((v11 as u64)) as *const u64).read_unaligned();
		v14 = v11.wrapping_add(16u64);
		v15 = (cx.fp as u64).wrapping_add(8);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		v18 = ceq_r(a1, splat(0u32 as u32));
		v19 = and_r(v4, v18);
		v20 = (4294967295u32 as u64);
		v21 = bic_r(v4, v19);
		v22 = any(&v21);
		if v22 {
			v24 = sub_r(a1, splat(1u32 as u32));
			v25 = b17_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v21, v13, v14, v16, 0u32, v24);
			v28 = eq64(and_r(v25, splat64(1u64 as u64)), splat64(0u64 as u64));
			v29 = and_r(v21, v28);
			v31 = bsl_w(v29, cat_w(v24, R([vdupq_n_u32(0); 2])), splat64(v20 as u64));
			v32 = orr_r(v19, v29);
			v33 = bic_r(v21, v32);
			v34 = any(&v33);
			if v34 {
				v38 = lo::<2, 4>(shr64(v25, (2u64 as u32) % 64));
				v41 = cge_r(sub_r(v38, splat(1u32 as u32)), a1);
				v42 = and_r(v33, v41);
				v43 = bsl_w(v42, splat64(v20 as u64), v31);
				v44 = orr_r(v32, v42);
				v45 = bic_r(v33, v44);
				v46 = any(&v45);
				if v46 {
					v49 = sub_r(a1, v38);
					v52 = ne64(and_r(v25, splat64(2u64 as u64)), splat64(0u64 as u64));
					v53 = and_r(v45, v52);
					v54 = cat_w(v49, R([vdupq_n_u32(0); 2]));
					v55 = bsl_w(v53, v54, v43);
					v56 = orr_r(v44, v53);
					v57 = bic_r(v45, v56);
					v59 = ceq_r(v49, splat(0u32 as u32));
					v60 = and_r(v57, v59);
					v61 = bsl_w(v60, splat64(v20 as u64), v55);
					v62 = orr_r(v56, v60);
					v63 = bic_r(v57, v62);
					v66 = bsl_w(v63, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v54), v61);
					(v69, v70) = (v4, v66);
					break 'b5;
				} else {
					(v69, v70) = (v4, v43);
					break 'b5;
				}
			} else {
				(v69, v70) = (v4, v31);
				break 'b5;
			}
		} else {
			(v69, v70) = (v4, splat64(v20 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v71 = any(&v69);
			if v71 {
				v75 = 1u64.wrapping_shl(32u64 as u32);
				v78 = ne64(and_r(v70, splat64(v75 as u64)), splat64(0u64 as u64));
				v79 = and_r(v69, v78);
				v80 = any(&v79);
				if v80 {
					'b17: {
						v83 = lo::<2, 4>(v70);
						v85 = ceq_r(v83, splat(0u32 as u32));
						v86 = and_r(v79, v85);
						v87 = bic_r(v79, v86);
						v88 = any(&v87);
						if v88 {
							v91 = sub_r(v83, splat(1u32 as u32));
							v92 = b17_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v87, v13, v14, v16, 0u32, v91);
							v95 = eq64(and_r(v92, splat64(1u64 as u64)), splat64(0u64 as u64));
							v96 = and_r(v87, v95);
							v98 = bsl_w(v96, cat_w(v91, R([vdupq_n_u32(0); 2])), splat64(v20 as u64));
							v99 = orr_r(v86, v96);
							v100 = bic_r(v87, v99);
							v101 = any(&v100);
							if v101 {
								v108 = lo::<2, 4>(shr64(v92, (2u64 as u32) % 64));
								v111 = cge_r(sub_r(v108, splat(1u32 as u32)), v83);
								v112 = and_r(v100, v111);
								v113 = bsl_w(v112, splat64(v20 as u64), v98);
								v114 = orr_r(v99, v112);
								v115 = bic_r(v100, v114);
								v116 = any(&v115);
								if v116 {
									v119 = sub_r(v83, v108);
									v122 = ne64(and_r(v92, splat64(2u64 as u64)), splat64(0u64 as u64));
									v123 = and_r(v115, v122);
									v124 = cat_w(v119, R([vdupq_n_u32(0); 2]));
									v125 = bsl_w(v123, v124, v113);
									v126 = orr_r(v114, v123);
									v127 = bic_r(v115, v126);
									v129 = ceq_r(v119, splat(0u32 as u32));
									v130 = and_r(v127, v129);
									v131 = bsl_w(v130, splat64(v20 as u64), v125);
									v132 = orr_r(v126, v130);
									v133 = bic_r(v127, v132);
									v135 = bsl_w(v133, orr_r(splat64(v75 as u64), v124), v131);
									v104 = v135;
									break 'b17;
								} else {
									v104 = v113;
									break 'b17;
								}
							} else {
								v104 = v98;
								break 'b17;
							}
						} else {
							v104 = splat64(v20 as u64);
							break 'b17;
						}
					}
					v105 = bsl_w(v79, v104, v70);
					(v69, v70) = (v79, v105);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		return (lo::<2, 4>(v70));
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
unsafe fn b17_clif_f16_get(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v10: R<2>;
	let mut v26: u64;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v73: R<2>;
	let mut v62: u32;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v82: u64;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v92: R<4>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: u32;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v118: bool;
	let mut v121: R<4>;
	let mut v111: R<2>;
	let mut v131: u32;
	let mut v129: u32;
	let mut v132: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v144: u32;
	let mut v142: u32;
	let mut v145: R<2>;
	let mut v146: u64;
	let mut v148: R<4>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v156: R<4>;
	let mut v158: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v175: bool;
	let mut v184: u32;
	let mut v182: u32;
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
	let mut v206: u64;
	let mut v208: R<4>;
	let mut v211: R<2>;
	let mut v224: R<4>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: u64;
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
	let mut v271: R<2>;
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
	let mut v310: R<2>;
	let mut v320: u32;
	let mut v318: u32;
	let mut v324: u32;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: R<4>;
	let mut v337: R<4>;
	let mut v364: R<2>;
	let mut v365: R<4>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v351: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v360: R<4>;
	'b3: {
		v10 = k;
		v26 = 0u64;
		v37 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v37.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v41 = 1u32.wrapping_add(a3);
		v42 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v47 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v48 = mul_r(v42, splat(v47 as u32));
		v53 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v54 = add_r(v48, splat(v53 as u32));
		if ((v41 == 0u32)) {
			v73 = v54;
			break 'b3;
		} else {
			'b8: {
				v62 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v64 = sub_r(splat(v62 as u32), R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v66 = clt_r(v64, splat(1024u32 as u32));
				v67 = bic_r(v10, v66);
				v68 = bsl_r(v67, splat(1024u32 as u32), v64);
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
			v111 = add_r(v54, mul_r(v68, splat(v109 as u32)));
			v73 = v111;
			break 'b3;
		}
	}
	'b11: {
		v75 = splat(if ((v40 >= 8u32)) { u32::MAX } else { 0 });
		v76 = bic_r(v10, v75);
		v77 = (!0u64);
		v82 = if any(&v76) { 1u64.wrapping_shl(((v40.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) } else { v77 };
		v84 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v40 as u32));
		v85 = cat_w(v73, R([vdupq_n_u32(0); 2]));
		v92 = lda_u64(add64(splat64(a0 as u64), add64(v85, cat_w(v84, R([vdupq_n_u32(0); 2])))), v10);
		v95 = and_r(v92, splat64(v82 as u64));
		v97 = eq64(v95, splat64(v82 as u64));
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
					v131 = 16u32;
					break 'b12;
				} else {
					v129 = (((a1.wrapping_add((((v115.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v131 = v129;
					break 'b12;
				}
			}
			'b15: {
				v132 = 60u32.wrapping_add(v114);
				v133 = (v132 == 12u32);
				v135 = v133;
				if v135 {
					v144 = 16u32;
					break 'b15;
				} else {
					v142 = (((a1.wrapping_add((((v132.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v144 = v142;
					break 'b15;
				}
			}
			'b18: {
				v145 = mul_r(v42, splat(4u32 as u32));
				v146 = (v144 as u64);
				v148 = add64(splat64(v146 as u64), cat_w(v145, R([vdupq_n_u32(0); 2])));
				if v100 {
					v152 = ld_u32((0u64.wrapping_add((v146 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v145), 1);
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
				v161 = add_r(v145, splat(4u32 as u32));
				v163 = add64(splat64(v146 as u64), cat_w(v161, R([vdupq_n_u32(0); 2])));
				if v100 {
					v167 = ld_u32((0u64.wrapping_add((v146 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v161), 1);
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
					v184 = 16u32;
					break 'b24;
				} else {
					v182 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v184 = v182;
					break 'b24;
				}
			}
			'b29: {
				v187 = sub_r(splat(v184.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v145);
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
						v206 = (v131 as u64);
						v208 = add64(splat64(v206 as u64), cat_w(v205, R([vdupq_n_u32(0); 2])));
						if v197 {
							if v197 {
								v231 = ld_u16((0u64.wrapping_add((v206 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v196, v205), 1);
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
				v218 = (v131 as u64);
				v220 = add64(splat64(v218 as u64), cat_w(v217, R([vdupq_n_u32(0); 2])));
				if v100 {
					if v100 {
						v250 = ld_u16((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v217), 1);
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
							v271 = bsl_r(v270, v173, v267);
							v276 = ld_u64((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v263, v271), 1);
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
								v310 = bsl_r(v263, add_r(v255, splat(8u32 as u32)), v255);
								(v254, v255, v256) = (v263, v310, v306);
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
						v320 = 16u32;
						break 'b48;
					} else {
						v318 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v320 = v318;
						break 'b48;
					}
				}
				'b53: {
					v324 = (v320.wrapping_shr(((v114.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v327 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v191, splat(1u32 as u32))));
					v329 = clt_r(v327, v173);
					v330 = bic_r(v98, v329);
					v331 = bsl_r(v330, v173, v327);
					v333 = add64(splat64(v218 as u64), cat_w(v331, R([vdupq_n_u32(0); 2])));
					if v100 {
						if v100 {
							v364 = ld_u16((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v331), 1);
							v365 = cat_w(v364, R([vdupq_n_u32(0); 2]));
							v337 = v365;
							break 'b53;
						} else {
							v337 = splat64(v26 as u64);
							break 'b53;
						}
					} else {
						v337 = splat64(v26 as u64);
						break 'b53;
					}
				}
				v340 = add_r(v241, (lo::<2, 4>(and_r(v337, splat64(65535u64 as u64)))));
				v342 = add_r(v340, mul_r(v259, splat(v324 as u32)));
				v344 = clt_r(v342, v173);
				v345 = bic_r(v98, v344);
				v346 = bsl_r(v345, v173, v342);
				v351 = ld_u64((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v346), 1);
				v353 = splat(if ((v324 >= 8u32)) { u32::MAX } else { 0 });
				v354 = bic_r(v98, v353);
				v360 = and_r(v351, bsl_w(v354, splat64(1u64.wrapping_shl(((v324.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v77 as u64)));
				v121 = v360;
				break 'b11;
			}
		} else {
			v121 = splat64(v26 as u64);
			break 'b11;
		}
	}
	return bsl_w(v99, v95, v121);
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
	let mut v452: R<2>;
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
	let mut v464: R<2>;
	let mut v280: R<2>;
	let mut v465: R<4>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v473: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v283: R<4>;
	let mut v285: bool;
	let mut v478: R<2>;
	let mut v490: bool;
	let mut v287: u64;
	let mut v289: u32;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v481: u32;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v492: R<2>;
	let mut v297: u64;
	let mut v298: u64;
	let mut v300: u32;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<4>;
	let mut v502: R<2>;
	let mut v503: R<4>;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v309: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v514: R<2>;
	let mut v312: R<4>;
	let mut v314: bool;
	let mut v509: u32;
	let mut v510: u32;
	let mut v511: u32;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v747: u32;
	let mut v752: i32;
	let mut v461: bool;
	let mut v316: u64;
	let mut v318: u32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v521: bool;
	let mut v727: R<2>;
	let mut v732: u32;
	let mut v777: R<2>;
	let mut v326: u64;
	let mut v327: u64;
	let mut v329: u32;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: R<4>;
	let mut v526: u32;
	let mut v527: u32;
	let mut v528: u32;
	let mut v532: R<2>;
	let mut v736: R<2>;
	let mut v739: R<4>;
	let mut v740: R<4>;
	let mut v742: u64;
	let mut v744: R<2>;
	let mut v780: u32;
	let mut v338: R<2>;
	let mut v536: R<2>;
	let mut v539: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v533: R<2>;
	let mut v534: bool;
	let mut v758: u32;
	let mut v341: R<4>;
	let mut v343: bool;
	let mut v545: bool;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v717: R<2>;
	let mut v761: bool;
	let mut v345: u64;
	let mut v347: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v705: R<4>;
	let mut v708: R<4>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v555: u32;
	let mut v556: u32;
	let mut v557: R<4>;
	let mut v558: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v569: R<2>;
	let mut v720: u32;
	let mut v766: R<2>;
	let mut v769: R<2>;
	let mut v355: u64;
	let mut v356: u64;
	let mut v358: u32;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v366: R<4>;
	let mut v573: R<2>;
	let mut v575: R<2>;
	let mut v771: i32;
	let mut v367: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v370: R<4>;
	let mut v372: bool;
	let mut v589: bool;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v591: R<2>;
	let mut v626: bool;
	let mut v653: R<2>;
	let mut v655: R<2>;
	let mut v657: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v384: u64;
	let mut v385: u64;
	let mut v387: u32;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<4>;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v592: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v628: R<2>;
	let mut v663: bool;
	let mut v396: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v637: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v629: R<2>;
	let mut v669: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: bool;
	let mut v665: R<2>;
	let mut v399: R<4>;
	let mut v401: bool;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v677: R<4>;
	let mut v680: R<4>;
	let mut v681: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: bool;
	let mut v666: R<2>;
	let mut v403: u64;
	let mut v405: u32;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v702: R<2>;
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
							(v451, v452, v453) = (v440, splat(0u32 as u32), splat(if v56 { u32::MAX } else { 0 }));
							'l41: loop {
								'b48: {
									v454 = any(&v451);
									if v454 {
										(v463, v464) = (v451, splat(0u32 as u32));
										'l47: loop {
											v465 = fla((cx.fp as u64).wrapping_add(35328), 32);
											sta_u32(add64(v465, mul64(cat_w(v464, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v463, splat(0u32 as u32));
											v470 = bic_r(v463, v439);
											v471 = any(&v470);
											if v471 {
												v478 = bsl_r(v470, add_r(v464, splat(1u32 as u32)), v464);
												if v471 {
													v481 = (words2(v478)[first(&v470) & 7] as u32);
													if ((v481 < 8u32)) {
														(v463, v464) = (v470, v478);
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
								(v487, v488, v489) = (v473, splat(0u32 as u32), v453);
								'l53: loop {
									'b66: {
										v490 = any(&v487);
										if v490 {
											v497 = clt_r(v488, v448);
											v498 = and_r(v487, v497);
											v499 = any(&v498);
											if v499 {
												'b75: {
													v502 = add_r(v435, v488);
													v503 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v498, v147, v502);
													if v499 {
														(v506, v507, v508) = (v498, splat(0u32 as u32), v489);
														'l74: loop {
															v509 = (words2(v452)[first(&v506) & 7] as u32);
															v510 = (words2(v507)[first(&v506) & 7] as u32);
															v511 = v509.wrapping_add(v510);
															if ((v511 >= v60)) {
																v514 = v508;
																break 'b75;
															} else {
																'b99: {
																	v521 = any(&v506);
																	if v521 {
																		'b106: {
																			v526 = (((v11.wrapping_add((((v511 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																			v527 = (v526 & 255u32);
																			v528 = v526.wrapping_shr(8u32 as u32);
																			if ((v527 == 1u32)) {
																				v536 = lda_u16(v503, v506);
																				v539 = bsl_r(v506, ceq_r(v536, splat(v528 as u32)), v508);
																				(v543, v544) = (v506, v539);
																				break 'b106;
																			} else {
																				if ((v527 == 2u32)) {
																					v548 = lda_u16(add64(v503, splat64(2u64 as u64)), v506);
																					v551 = bsl_r(v506, ceq_r(v548, splat(v528 as u32)), v508);
																					(v543, v544) = (v506, v551);
																					break 'b106;
																				} else {
																					if ((v527 == 3u32)) {
																						v555 = (v528 & 255u32);
																						v556 = v528.wrapping_shr(8u32 as u32);
																						v557 = add64(v503, splat64(4u64 as u64));
																						v558 = lda_u8(v557, v506);
																						v561 = ceq_r(and_r(v558, splat(v555 as u32)), splat(v555 as u32));
																						v562 = v561;
																						v563 = and_r(v506, v562);
																						v564 = lda_u8(v557, v563);
																						v569 = bsl_r(v506, and_r(v561, ceq_r(and_r(v564, splat(v556 as u32)), splat(0u32 as u32))), v508);
																						(v543, v544) = (v506, v569);
																						break 'b106;
																					} else {
																						if ((v527 == 18u32)) {
																							v573 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																							v575 = bsl_r(v506, cne_r(v573, splat(4294967295u32 as u32)), v508);
																							(v543, v544) = (v506, v575);
																							break 'b106;
																						} else {
																							if ((v527 == 22u32)) {
																								v579 = bsl_r(v506, splat(if false { u32::MAX } else { 0 }), v508);
																								v580 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																								v581 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502, v580);
																								(v585, v586, v587, v588) = (v506, v581, v579, v28);
																								'l137: loop {
																									'b151: {
																										v589 = any(&v585);
																										if v589 {
																											v595 = cne_r(v586, splat(4294967295u32 as u32));
																											v596 = and_r(v585, v595);
																											v597 = any(&v596);
																											if v597 {
																												v600 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v596, v147, v586);
																												v603 = cne_r(and_r(v600, splat(1u32 as u32)), splat(0u32 as u32));
																												v604 = and_r(v596, v603);
																												v605 = bsl_r(v604, splat(if true { u32::MAX } else { 0 }), v587);
																												v606 = orr_r(v588, v604);
																												v607 = bic_r(v596, v606);
																												v608 = bic_r(v607, v439);
																												v609 = any(&v608);
																												if v609 {
																													v612 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v608, v147, v586, v580);
																													v613 = bsl_r(v608, v612, v586);
																													(v585, v586, v587, v588) = (v608, v613, v605, v606);
																													continue 'l137;
																												} else {
																													v591 = v605;
																													break 'b151;
																												}
																											} else {
																												v591 = v587;
																												break 'b151;
																											}
																										} else {
																											v591 = v587;
																											break 'b151;
																										}
																									}
																									v592 = bic_r(v506, v439);
																									(v543, v544) = (v592, v591);
																									break 'b106;
																								}
																							} else {
																								if ((v527 == 21u32)) {
																									v616 = bsl_r(v506, splat(if false { u32::MAX } else { 0 }), v508);
																									v617 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																									v618 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																									(v622, v623, v624, v625) = (v506, v618, v616, v28);
																									'l144: loop {
																										'b160: {
																											v626 = any(&v622);
																											if v626 {
																												v632 = cne_r(v623, splat(4294967295u32 as u32));
																												v633 = and_r(v622, v632);
																												v634 = any(&v633);
																												if v634 {
																													v637 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v633, v147, v623);
																													v640 = cne_r(and_r(v637, splat(1u32 as u32)), splat(0u32 as u32));
																													v641 = and_r(v633, v640);
																													v642 = bsl_r(v641, splat(if true { u32::MAX } else { 0 }), v624);
																													v643 = orr_r(v625, v641);
																													v644 = bic_r(v633, v643);
																													v645 = bic_r(v644, v439);
																													v646 = any(&v645);
																													if v646 {
																														v649 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v645, v147, v623, v617);
																														v650 = bsl_r(v645, v649, v623);
																														(v622, v623, v624, v625) = (v645, v650, v642, v643);
																														continue 'l144;
																													} else {
																														v628 = v642;
																														break 'b160;
																													}
																												} else {
																													v628 = v624;
																													break 'b160;
																												}
																											} else {
																												v628 = v624;
																												break 'b160;
																											}
																										}
																										v629 = bic_r(v506, v439);
																										(v543, v544) = (v629, v628);
																										break 'b106;
																									}
																								} else {
																									if ((v527 == 19u32)) {
																										v653 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																										v655 = bsl_r(v506, cgt_r(v653, splat(1u32 as u32)), v508);
																										(v543, v544) = (v506, v655);
																										break 'b106;
																									} else {
																										v657 = bsl_r(v506, splat(if false { u32::MAX } else { 0 }), v508);
																										(v659, v660, v661, v662) = (v506, splat(0u32 as u32), v657, v28);
																										'l154: loop {
																											'b169: {
																												v663 = any(&v659);
																												if v663 {
																													v669 = lda_u8(add64(v503, splat64(5u64 as u64)), v659);
																													v672 = clt_r(v660, v669);
																													v673 = and_r(v659, v672);
																													v674 = any(&v673);
																													if v674 {
																														v677 = add64(v503, splat64(8u64 as u64));
																														v680 = add64(v677, mul64(cat_w(v660, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64)));
																														v681 = lda_u16(v680, v673);
																														v684 = ceq_r(v681, splat(v528 as u32));
																														v685 = and_r(v673, v684);
																														v686 = bsl_r(v685, splat(if true { u32::MAX } else { 0 }), v661);
																														v687 = orr_r(v662, v685);
																														v688 = bic_r(v673, v687);
																														v689 = bic_r(v688, v439);
																														v690 = lda_u16(v680, v689);
																														v693 = cgt_r(v690, splat(v528 as u32));
																														v694 = and_r(v689, v693);
																														v695 = orr_r(v687, v694);
																														v696 = bic_r(v673, v695);
																														v697 = bic_r(v696, v439);
																														v698 = any(&v697);
																														if v698 {
																															v702 = bsl_r(v697, add_r(v660, splat(1u32 as u32)), v660);
																															(v659, v660, v661, v662) = (v697, v702, v686, v695);
																															continue 'l154;
																														} else {
																															v665 = v686;
																															break 'b169;
																														}
																													} else {
																														v665 = v661;
																														break 'b169;
																													}
																												} else {
																													v665 = v661;
																													break 'b169;
																												}
																											}
																											v666 = bic_r(v506, v439);
																											(v543, v544) = (v666, v665);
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
																		v545 = any(&v543);
																		if v545 {
																			v705 = fla((cx.fp as u64).wrapping_add(35328), 32);
																			v708 = add64(v705, mul64(cat_w(v507, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																			v710 = R(core::array::from_fn(|r| vshlq_u32(and_r(v544, splat(1)).0[r], vreinterpretq_s32_u32(vandq_u32(v488.0[r], vdupq_n_u32(31))))));
																			v711 = lda_u32(v708, v543);
																			sta_u32(v708, v543, orr_r(v711, v710));
																			v532 = v544;
																			break 'b99;
																		} else {
																			v532 = v544;
																			break 'b99;
																		}
																	} else {
																		v532 = v508;
																		break 'b99;
																	}
																}
																v533 = bic_r(v506, v439);
																v534 = any(&v533);
																if v534 {
																	v717 = bsl_r(v533, add_r(v507, splat(1u32 as u32)), v507);
																	if v534 {
																		v720 = (words2(v717)[first(&v533) & 7] as u32);
																		if ((v720 < 8u32)) {
																			(v506, v507, v508) = (v533, v717, v532);
																			continue 'l74;
																		} else {
																			v514 = v532;
																			break 'b75;
																		}
																	} else {
																		v514 = v532;
																		break 'b75;
																	}
																} else {
																	v514 = v532;
																	break 'b75;
																}
															}
														}
													} else {
														v514 = v489;
														break 'b75;
													}
												}
												v515 = bic_r(v498, v439);
												v516 = any(&v515);
												if v516 {
													v727 = bsl_r(v515, add_r(v488, splat(1u32 as u32)), v488);
													(v487, v488, v489) = (v515, v727, v514);
													continue 'l53;
												} else {
													v492 = v514;
													break 'b66;
												}
											} else {
												v492 = v489;
												break 'b66;
											}
										} else {
											v492 = v489;
											break 'b66;
										}
									}
									'b78: {
										v493 = bic_r(v473, v439);
										v494 = any(&v493);
										if v494 {
											if v494 {
												v747 = (words2(v452)[first(&v493) & 7] as u32);
												v752 = (words2(and_r(bsl_r(v493, splat(if ((v747.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v493) & 7] as i32);
												if ((v752 != 0)) {
													v732 = 0u32;
													'l93: loop {
														v736 = add_r(add_r(mul_r(add_r(v452, splat(v732 as u32)), splat(v62 as u32)), v222), v432);
														v739 = add64(splat64(v12 as u64), mul64(cat_w(v736, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v740 = fla((cx.fp as u64).wrapping_add(35328), 32);
														v742 = ((v732 as u64)).wrapping_mul(4u64);
														v744 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v742 as u64))) as *const u8, iota(0), 32);
														{ let i = words2(v736); stj_u32(v493, v744, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v494 {
															v758 = v732.wrapping_add(1u32);
															if v494 {
																'b129: {
																	v761 = (v758 < 8u32);
																	if v761 {
																		v766 = bsl_r(v493, splat(if ((v747.wrapping_add(v758) < v60)) { u32::MAX } else { 0 }), splat(if v761 { u32::MAX } else { 0 }));
																		v769 = v766;
																		break 'b129;
																	} else {
																		v769 = splat(if v761 { u32::MAX } else { 0 });
																		break 'b129;
																	}
																}
																v771 = (words2(and_r(v769, splat(1)))[first(&v493) & 7] as i32);
																if ((v771 != 0)) {
																	v732 = v758;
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
										v777 = bsl_r(v473, add_r(v452, splat(8u32 as u32)), v452);
										if v461 {
											v780 = (words2(v777)[first(&v473) & 7] as u32);
											if ((v780 < v60)) {
												(v451, v452, v453) = (v473, v777, v492);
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
	let mut v1141: u64;
	let mut v1142: u64;
	let mut v1144: u32;
	let mut v1146: u64;
	let mut v1147: R<2>;
	let mut v1151: R<4>;
	let mut v1153: u64;
	let mut v1157: R<4>;
	let mut v1159: R<4>;
	let mut v1163: R<2>;
	let mut v1164: R<2>;
	let mut v1166: R<2>;
	let mut v1168: R<2>;
	let mut v1169: R<2>;
	let mut v1170: bool;
	let mut v186: u64;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v786: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: bool;
	let mut v196: R<2>;
	let mut v798: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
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
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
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
	let mut v808: bool;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v251: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v254: R<4>;
	let mut v256: bool;
	let mut v819: R<4>;
	let mut v824: R<2>;
	let mut v825: bool;
	let mut v827: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v258: u64;
	let mut v260: u32;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v832: R<2>;
	let mut v844: bool;
	let mut v454: bool;
	let mut v268: u64;
	let mut v269: u64;
	let mut v271: u32;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<4>;
	let mut v835: u32;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: bool;
	let mut v846: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v280: R<2>;
	let mut v856: R<2>;
	let mut v857: R<4>;
	let mut v847: R<2>;
	let mut v848: bool;
	let mut v465: R<4>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v473: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v283: R<4>;
	let mut v285: bool;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v868: R<2>;
	let mut v478: R<2>;
	let mut v490: bool;
	let mut v287: u64;
	let mut v289: u32;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v863: u32;
	let mut v864: u32;
	let mut v865: u32;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v1101: u32;
	let mut v1106: i32;
	let mut v815: bool;
	let mut v481: u32;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v492: R<2>;
	let mut v297: u64;
	let mut v298: u64;
	let mut v300: u32;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<4>;
	let mut v875: bool;
	let mut v1081: R<2>;
	let mut v1086: u32;
	let mut v1131: R<2>;
	let mut v502: R<2>;
	let mut v503: R<4>;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v309: R<2>;
	let mut v880: u32;
	let mut v881: u32;
	let mut v882: u32;
	let mut v886: R<2>;
	let mut v1090: R<2>;
	let mut v1093: R<4>;
	let mut v1094: R<4>;
	let mut v1096: u64;
	let mut v1098: R<2>;
	let mut v1134: u32;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v514: R<2>;
	let mut v312: R<4>;
	let mut v314: bool;
	let mut v890: R<2>;
	let mut v893: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v887: R<2>;
	let mut v888: bool;
	let mut v1112: u32;
	let mut v509: u32;
	let mut v510: u32;
	let mut v511: u32;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v747: u32;
	let mut v752: i32;
	let mut v461: bool;
	let mut v316: u64;
	let mut v318: u32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v899: bool;
	let mut v902: R<2>;
	let mut v905: R<2>;
	let mut v1071: R<2>;
	let mut v1115: bool;
	let mut v521: bool;
	let mut v727: R<2>;
	let mut v732: u32;
	let mut v777: R<2>;
	let mut v326: u64;
	let mut v327: u64;
	let mut v329: u32;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: R<4>;
	let mut v1059: R<4>;
	let mut v1062: R<4>;
	let mut v1064: R<2>;
	let mut v1065: R<2>;
	let mut v909: u32;
	let mut v910: u32;
	let mut v911: R<4>;
	let mut v912: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v923: R<2>;
	let mut v1074: u32;
	let mut v1120: R<2>;
	let mut v1123: R<2>;
	let mut v526: u32;
	let mut v527: u32;
	let mut v528: u32;
	let mut v532: R<2>;
	let mut v736: R<2>;
	let mut v739: R<4>;
	let mut v740: R<4>;
	let mut v742: u64;
	let mut v744: R<2>;
	let mut v780: u32;
	let mut v338: R<2>;
	let mut v927: R<2>;
	let mut v929: R<2>;
	let mut v1125: i32;
	let mut v536: R<2>;
	let mut v539: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v533: R<2>;
	let mut v534: bool;
	let mut v758: u32;
	let mut v341: R<4>;
	let mut v343: bool;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v545: bool;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v717: R<2>;
	let mut v761: bool;
	let mut v345: u64;
	let mut v347: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v943: bool;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v705: R<4>;
	let mut v708: R<4>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v555: u32;
	let mut v556: u32;
	let mut v557: R<4>;
	let mut v558: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v569: R<2>;
	let mut v720: u32;
	let mut v766: R<2>;
	let mut v769: R<2>;
	let mut v355: u64;
	let mut v356: u64;
	let mut v358: u32;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v366: R<4>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: bool;
	let mut v945: R<2>;
	let mut v980: bool;
	let mut v1007: R<2>;
	let mut v1009: R<2>;
	let mut v1011: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: R<2>;
	let mut v573: R<2>;
	let mut v575: R<2>;
	let mut v771: i32;
	let mut v367: R<2>;
	let mut v954: R<2>;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: bool;
	let mut v946: R<2>;
	let mut v986: R<2>;
	let mut v987: R<2>;
	let mut v988: bool;
	let mut v982: R<2>;
	let mut v1017: bool;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v370: R<4>;
	let mut v372: bool;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v991: R<2>;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1000: bool;
	let mut v983: R<2>;
	let mut v1023: R<2>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1028: bool;
	let mut v1019: R<2>;
	let mut v589: bool;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1031: R<4>;
	let mut v1034: R<4>;
	let mut v1035: R<2>;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1044: R<2>;
	let mut v1047: R<2>;
	let mut v1048: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1051: R<2>;
	let mut v1052: bool;
	let mut v1020: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v591: R<2>;
	let mut v626: bool;
	let mut v653: R<2>;
	let mut v655: R<2>;
	let mut v657: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v384: u64;
	let mut v385: u64;
	let mut v387: u32;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<4>;
	let mut v1056: R<2>;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v592: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v628: R<2>;
	let mut v663: bool;
	let mut v396: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v637: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v629: R<2>;
	let mut v669: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: bool;
	let mut v665: R<2>;
	let mut v399: R<4>;
	let mut v401: bool;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v677: R<4>;
	let mut v680: R<4>;
	let mut v681: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: bool;
	let mut v666: R<2>;
	let mut v403: u64;
	let mut v405: u32;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v702: R<2>;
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
								(v451, v452, v453) = (v440, splat(0u32 as u32), splat(if v56 { u32::MAX } else { 0 }));
								'l59: loop {
									'b75: {
										v454 = any(&v451);
										if v454 {
											(v463, v464) = (v451, splat(0u32 as u32));
											'l74: loop {
												v465 = fla((cx.fp as u64).wrapping_add(35328), 32);
												sta_u32(add64(v465, mul64(cat_w(v464, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v463, splat(0u32 as u32));
												v470 = bic_r(v463, v439);
												v471 = any(&v470);
												if v471 {
													v478 = bsl_r(v470, add_r(v464, splat(1u32 as u32)), v464);
													if v471 {
														v481 = (words2(v478)[first(&v470) & 7] as u32);
														if ((v481 < 8u32)) {
															(v463, v464) = (v470, v478);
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
									(v487, v488, v489) = (v473, splat(0u32 as u32), v453);
									'l84: loop {
										'b110: {
											v490 = any(&v487);
											if v490 {
												v497 = clt_r(v488, v448);
												v498 = and_r(v487, v497);
												v499 = any(&v498);
												if v499 {
													'b131: {
														v502 = add_r(v435, v488);
														v503 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v498, v147, v502);
														if v499 {
															(v506, v507, v508) = (v498, splat(0u32 as u32), v489);
															'l130: loop {
																v509 = (words2(v452)[first(&v506) & 7] as u32);
																v510 = (words2(v507)[first(&v506) & 7] as u32);
																v511 = v509.wrapping_add(v510);
																if ((v511 >= v60)) {
																	v514 = v508;
																	break 'b131;
																} else {
																	'b175: {
																		v521 = any(&v506);
																		if v521 {
																			'b186: {
																				v526 = (((v11.wrapping_add((((v511 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v527 = (v526 & 255u32);
																				v528 = v526.wrapping_shr(8u32 as u32);
																				if ((v527 == 1u32)) {
																					v536 = lda_u16(v503, v506);
																					v539 = bsl_r(v506, ceq_r(v536, splat(v528 as u32)), v508);
																					(v543, v544) = (v506, v539);
																					break 'b186;
																				} else {
																					if ((v527 == 2u32)) {
																						v548 = lda_u16(add64(v503, splat64(2u64 as u64)), v506);
																						v551 = bsl_r(v506, ceq_r(v548, splat(v528 as u32)), v508);
																						(v543, v544) = (v506, v551);
																						break 'b186;
																					} else {
																						if ((v527 == 3u32)) {
																							v555 = (v528 & 255u32);
																							v556 = v528.wrapping_shr(8u32 as u32);
																							v557 = add64(v503, splat64(4u64 as u64));
																							v558 = lda_u8(v557, v506);
																							v561 = ceq_r(and_r(v558, splat(v555 as u32)), splat(v555 as u32));
																							v562 = v561;
																							v563 = and_r(v506, v562);
																							v564 = lda_u8(v557, v563);
																							v569 = bsl_r(v506, and_r(v561, ceq_r(and_r(v564, splat(v556 as u32)), splat(0u32 as u32))), v508);
																							(v543, v544) = (v506, v569);
																							break 'b186;
																						} else {
																							if ((v527 == 18u32)) {
																								v573 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																								v575 = bsl_r(v506, cne_r(v573, splat(4294967295u32 as u32)), v508);
																								(v543, v544) = (v506, v575);
																								break 'b186;
																							} else {
																								if ((v527 == 22u32)) {
																									v579 = bsl_r(v506, splat(if false { u32::MAX } else { 0 }), v508);
																									v580 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																									v581 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502, v580);
																									(v585, v586, v587, v588) = (v506, v581, v579, v28);
																									'l238: loop {
																										'b259: {
																											v589 = any(&v585);
																											if v589 {
																												v595 = cne_r(v586, splat(4294967295u32 as u32));
																												v596 = and_r(v585, v595);
																												v597 = any(&v596);
																												if v597 {
																													v600 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v596, v147, v586);
																													v603 = cne_r(and_r(v600, splat(1u32 as u32)), splat(0u32 as u32));
																													v604 = and_r(v596, v603);
																													v605 = bsl_r(v604, splat(if true { u32::MAX } else { 0 }), v587);
																													v606 = orr_r(v588, v604);
																													v607 = bic_r(v596, v606);
																													v608 = bic_r(v607, v439);
																													v609 = any(&v608);
																													if v609 {
																														v612 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v608, v147, v586, v580);
																														v613 = bsl_r(v608, v612, v586);
																														(v585, v586, v587, v588) = (v608, v613, v605, v606);
																														continue 'l238;
																													} else {
																														v591 = v605;
																														break 'b259;
																													}
																												} else {
																													v591 = v587;
																													break 'b259;
																												}
																											} else {
																												v591 = v587;
																												break 'b259;
																											}
																										}
																										v592 = bic_r(v506, v439);
																										(v543, v544) = (v592, v591);
																										break 'b186;
																									}
																								} else {
																									if ((v527 == 21u32)) {
																										v616 = bsl_r(v506, splat(if false { u32::MAX } else { 0 }), v508);
																										v617 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																										v618 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																										(v622, v623, v624, v625) = (v506, v618, v616, v28);
																										'l250: loop {
																											'b268: {
																												v626 = any(&v622);
																												if v626 {
																													v632 = cne_r(v623, splat(4294967295u32 as u32));
																													v633 = and_r(v622, v632);
																													v634 = any(&v633);
																													if v634 {
																														v637 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v633, v147, v623);
																														v640 = cne_r(and_r(v637, splat(1u32 as u32)), splat(0u32 as u32));
																														v641 = and_r(v633, v640);
																														v642 = bsl_r(v641, splat(if true { u32::MAX } else { 0 }), v624);
																														v643 = orr_r(v625, v641);
																														v644 = bic_r(v633, v643);
																														v645 = bic_r(v644, v439);
																														v646 = any(&v645);
																														if v646 {
																															v649 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v645, v147, v623, v617);
																															v650 = bsl_r(v645, v649, v623);
																															(v622, v623, v624, v625) = (v645, v650, v642, v643);
																															continue 'l250;
																														} else {
																															v628 = v642;
																															break 'b268;
																														}
																													} else {
																														v628 = v624;
																														break 'b268;
																													}
																												} else {
																													v628 = v624;
																													break 'b268;
																												}
																											}
																											v629 = bic_r(v506, v439);
																											(v543, v544) = (v629, v628);
																											break 'b186;
																										}
																									} else {
																										if ((v527 == 19u32)) {
																											v653 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																											v655 = bsl_r(v506, cgt_r(v653, splat(1u32 as u32)), v508);
																											(v543, v544) = (v506, v655);
																											break 'b186;
																										} else {
																											v657 = bsl_r(v506, splat(if false { u32::MAX } else { 0 }), v508);
																											(v659, v660, v661, v662) = (v506, splat(0u32 as u32), v657, v28);
																											'l262: loop {
																												'b277: {
																													v663 = any(&v659);
																													if v663 {
																														v669 = lda_u8(add64(v503, splat64(5u64 as u64)), v659);
																														v672 = clt_r(v660, v669);
																														v673 = and_r(v659, v672);
																														v674 = any(&v673);
																														if v674 {
																															v677 = add64(v503, splat64(8u64 as u64));
																															v680 = add64(v677, mul64(cat_w(v660, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64)));
																															v681 = lda_u16(v680, v673);
																															v684 = ceq_r(v681, splat(v528 as u32));
																															v685 = and_r(v673, v684);
																															v686 = bsl_r(v685, splat(if true { u32::MAX } else { 0 }), v661);
																															v687 = orr_r(v662, v685);
																															v688 = bic_r(v673, v687);
																															v689 = bic_r(v688, v439);
																															v690 = lda_u16(v680, v689);
																															v693 = cgt_r(v690, splat(v528 as u32));
																															v694 = and_r(v689, v693);
																															v695 = orr_r(v687, v694);
																															v696 = bic_r(v673, v695);
																															v697 = bic_r(v696, v439);
																															v698 = any(&v697);
																															if v698 {
																																v702 = bsl_r(v697, add_r(v660, splat(1u32 as u32)), v660);
																																(v659, v660, v661, v662) = (v697, v702, v686, v695);
																																continue 'l262;
																															} else {
																																v665 = v686;
																																break 'b277;
																															}
																														} else {
																															v665 = v661;
																															break 'b277;
																														}
																													} else {
																														v665 = v661;
																														break 'b277;
																													}
																												}
																												v666 = bic_r(v506, v439);
																												(v543, v544) = (v666, v665);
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
																			v545 = any(&v543);
																			if v545 {
																				v705 = fla((cx.fp as u64).wrapping_add(35328), 32);
																				v708 = add64(v705, mul64(cat_w(v507, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																				v710 = R(core::array::from_fn(|r| vshlq_u32(and_r(v544, splat(1)).0[r], vreinterpretq_s32_u32(vandq_u32(v488.0[r], vdupq_n_u32(31))))));
																				v711 = lda_u32(v708, v543);
																				sta_u32(v708, v543, orr_r(v711, v710));
																				v532 = v544;
																				break 'b175;
																			} else {
																				v532 = v544;
																				break 'b175;
																			}
																		} else {
																			v532 = v508;
																			break 'b175;
																		}
																	}
																	v533 = bic_r(v506, v439);
																	v534 = any(&v533);
																	if v534 {
																		v717 = bsl_r(v533, add_r(v507, splat(1u32 as u32)), v507);
																		if v534 {
																			v720 = (words2(v717)[first(&v533) & 7] as u32);
																			if ((v720 < 8u32)) {
																				(v506, v507, v508) = (v533, v717, v532);
																				continue 'l130;
																			} else {
																				v514 = v532;
																				break 'b131;
																			}
																		} else {
																			v514 = v532;
																			break 'b131;
																		}
																	} else {
																		v514 = v532;
																		break 'b131;
																	}
																}
															}
														} else {
															v514 = v489;
															break 'b131;
														}
													}
													v515 = bic_r(v498, v439);
													v516 = any(&v515);
													if v516 {
														v727 = bsl_r(v515, add_r(v488, splat(1u32 as u32)), v488);
														(v487, v488, v489) = (v515, v727, v514);
														continue 'l84;
													} else {
														v492 = v514;
														break 'b110;
													}
												} else {
													v492 = v489;
													break 'b110;
												}
											} else {
												v492 = v489;
												break 'b110;
											}
										}
										'b134: {
											v493 = bic_r(v473, v439);
											v494 = any(&v493);
											if v494 {
												if v494 {
													v747 = (words2(v452)[first(&v493) & 7] as u32);
													v752 = (words2(and_r(bsl_r(v493, splat(if ((v747.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v493) & 7] as i32);
													if ((v752 != 0)) {
														v732 = 0u32;
														'l164: loop {
															v736 = add_r(add_r(mul_r(add_r(v452, splat(v732 as u32)), splat(v62 as u32)), v223), v432);
															v739 = add64(splat64(v12 as u64), mul64(cat_w(v736, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v740 = fla((cx.fp as u64).wrapping_add(35328), 32);
															v742 = ((v732 as u64)).wrapping_mul(4u64);
															v744 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v742 as u64))) as *const u8, iota(0), 32);
															{ let i = words2(v736); stj_u32(v493, v744, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v494 {
																v758 = v732.wrapping_add(1u32);
																if v494 {
																	'b217: {
																		v761 = (v758 < 8u32);
																		if v761 {
																			v766 = bsl_r(v493, splat(if ((v747.wrapping_add(v758) < v60)) { u32::MAX } else { 0 }), splat(if v761 { u32::MAX } else { 0 }));
																			v769 = v766;
																			break 'b217;
																		} else {
																			v769 = splat(if v761 { u32::MAX } else { 0 });
																			break 'b217;
																		}
																	}
																	v771 = (words2(and_r(v769, splat(1)))[first(&v493) & 7] as i32);
																	if ((v771 != 0)) {
																		v732 = v758;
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
											v777 = bsl_r(v473, add_r(v452, splat(8u32 as u32)), v452);
											if v461 {
												v780 = (words2(v777)[first(&v473) & 7] as u32);
												if ((v780 < v60)) {
													(v451, v452, v453) = (v473, v777, v492);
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
				v1141 = (((v94 as u64)) as *const u64).read_unaligned();
				v1142 = (((v151 as u64)) as *const u64).read_unaligned();
				v1144 = (((v1142.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v1146 = v1141.wrapping_sub(((v1144 as u64)));
				v1147 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, v141, 136);
				{ let i = words2(iota(0)); stjf_u64(add64(splat64(v1146 as u64), cat_w(v1147, R([vdupq_n_u32(0); 2]))), |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v1151 = fla((cx.fp as u64).wrapping_add(44552), 152);
				v1153 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				{ let i = words2(iota(0)); stjf_u64(splat64(v1153 as u64), |j| (((cx.fp as u64).wrapping_add(44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v141, 136), &v9, 136);
				v1157 = fla((cx.fp as u64).wrapping_add(49664), 152);
				cpyb((cx.fp as u64).wrapping_add(49664), (cx.fp as u64).wrapping_add(44544), &v9, 152);
				v1159 = fla((cx.fp as u64).wrapping_add(29184), 152);
				cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(49664), &v9, 152);
				cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(29184), &v9, 152);
				v1163 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, v141, 136);
				v1164 = R(core::array::from_fn(|r| vshlq_u32(v1163.0[r], vdupq_n_s32(-5))));
				v1166 = add_r(v1164, mul_r(splat(2u32 as u32), v141));
				v1168 = clt_r(v93, v1166);
				v1169 = bic_r(v9, v1168);
				v1170 = any(&v1169);
				if v1170 {
					v786 = sub_r(v93, v1166);
					v788 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v1169, v141), 136);
					v789 = mul_r(v786, splat(32u32 as u32));
					v791 = cge_r(v789, v788);
					v792 = and_r(v1169, v791);
					v793 = orr_r(v1168, v792);
					v794 = bic_r(v1169, v793);
					v795 = any(&v794);
					if v795 {
						v798 = sub_r(v788, v789);
						v800 = clt_r(splat(32u32 as u32), v798);
						v801 = bic_r(v794, v800);
						v802 = bsl_r(v801, v798, splat(32u32 as u32));
						if v795 {
							if ((0u32 < v60)) {
								(v805, v806, v807) = (v794, splat(0u32 as u32), splat(if v56 { u32::MAX } else { 0 }));
								'l40: loop {
									'b51: {
										v808 = any(&v805);
										if v808 {
											(v817, v818) = (v805, splat(0u32 as u32));
											'l50: loop {
												v819 = fla((cx.fp as u64).wrapping_add(35328), 32);
												sta_u32(add64(v819, mul64(cat_w(v818, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v817, splat(0u32 as u32));
												v824 = bic_r(v817, v793);
												v825 = any(&v824);
												if v825 {
													v832 = bsl_r(v824, add_r(v818, splat(1u32 as u32)), v818);
													if v825 {
														v835 = (words2(v832)[first(&v824) & 7] as u32);
														if ((v835 < 8u32)) {
															(v817, v818) = (v824, v832);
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
									v827 = bic_r(v805, v793);
									(v841, v842, v843) = (v827, splat(0u32 as u32), v807);
									'l58: loop {
										'b73: {
											v844 = any(&v841);
											if v844 {
												v851 = clt_r(v842, v802);
												v852 = and_r(v841, v851);
												v853 = any(&v852);
												if v853 {
													'b88: {
														v856 = add_r(v789, v842);
														v857 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v852, v147, v856);
														if v853 {
															(v860, v861, v862) = (v852, splat(0u32 as u32), v843);
															'l87: loop {
																v863 = (words2(v806)[first(&v860) & 7] as u32);
																v864 = (words2(v861)[first(&v860) & 7] as u32);
																v865 = v863.wrapping_add(v864);
																if ((v865 >= v60)) {
																	v868 = v862;
																	break 'b88;
																} else {
																	'b125: {
																		v875 = any(&v860);
																		if v875 {
																			'b137: {
																				v880 = (((v11.wrapping_add((((v865 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v881 = (v880 & 255u32);
																				v882 = v880.wrapping_shr(8u32 as u32);
																				if ((v881 == 1u32)) {
																					v890 = lda_u16(v857, v860);
																					v893 = bsl_r(v860, ceq_r(v890, splat(v882 as u32)), v862);
																					(v897, v898) = (v860, v893);
																					break 'b137;
																				} else {
																					if ((v881 == 2u32)) {
																						v902 = lda_u16(add64(v857, splat64(2u64 as u64)), v860);
																						v905 = bsl_r(v860, ceq_r(v902, splat(v882 as u32)), v862);
																						(v897, v898) = (v860, v905);
																						break 'b137;
																					} else {
																						if ((v881 == 3u32)) {
																							v909 = (v882 & 255u32);
																							v910 = v882.wrapping_shr(8u32 as u32);
																							v911 = add64(v857, splat64(4u64 as u64));
																							v912 = lda_u8(v911, v860);
																							v915 = ceq_r(and_r(v912, splat(v909 as u32)), splat(v909 as u32));
																							v916 = v915;
																							v917 = and_r(v860, v916);
																							v918 = lda_u8(v911, v917);
																							v923 = bsl_r(v860, and_r(v915, ceq_r(and_r(v918, splat(v910 as u32)), splat(0u32 as u32))), v862);
																							(v897, v898) = (v860, v923);
																							break 'b137;
																						} else {
																							if ((v881 == 18u32)) {
																								v927 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v860, v147, v856);
																								v929 = bsl_r(v860, cne_r(v927, splat(4294967295u32 as u32)), v862);
																								(v897, v898) = (v860, v929);
																								break 'b137;
																							} else {
																								if ((v881 == 22u32)) {
																									v933 = bsl_r(v860, splat(if false { u32::MAX } else { 0 }), v862);
																									v934 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v860, v147, v856);
																									v935 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v860, v147, v856, v934);
																									(v939, v940, v941, v942) = (v860, v935, v933, v28);
																									'l195: loop {
																										'b221: {
																											v943 = any(&v939);
																											if v943 {
																												v949 = cne_r(v940, splat(4294967295u32 as u32));
																												v950 = and_r(v939, v949);
																												v951 = any(&v950);
																												if v951 {
																													v954 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v950, v147, v940);
																													v957 = cne_r(and_r(v954, splat(1u32 as u32)), splat(0u32 as u32));
																													v958 = and_r(v950, v957);
																													v959 = bsl_r(v958, splat(if true { u32::MAX } else { 0 }), v941);
																													v960 = orr_r(v942, v958);
																													v961 = bic_r(v950, v960);
																													v962 = bic_r(v961, v793);
																													v963 = any(&v962);
																													if v963 {
																														v966 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v962, v147, v940, v934);
																														v967 = bsl_r(v962, v966, v940);
																														(v939, v940, v941, v942) = (v962, v967, v959, v960);
																														continue 'l195;
																													} else {
																														v945 = v959;
																														break 'b221;
																													}
																												} else {
																													v945 = v941;
																													break 'b221;
																												}
																											} else {
																												v945 = v941;
																												break 'b221;
																											}
																										}
																										v946 = bic_r(v860, v793);
																										(v897, v898) = (v946, v945);
																										break 'b137;
																									}
																								} else {
																									if ((v881 == 21u32)) {
																										v970 = bsl_r(v860, splat(if false { u32::MAX } else { 0 }), v862);
																										v971 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v860, v147, v856);
																										v972 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v860, v147, v856);
																										(v976, v977, v978, v979) = (v860, v972, v970, v28);
																										'l210: loop {
																											'b235: {
																												v980 = any(&v976);
																												if v980 {
																													v986 = cne_r(v977, splat(4294967295u32 as u32));
																													v987 = and_r(v976, v986);
																													v988 = any(&v987);
																													if v988 {
																														v991 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v987, v147, v977);
																														v994 = cne_r(and_r(v991, splat(1u32 as u32)), splat(0u32 as u32));
																														v995 = and_r(v987, v994);
																														v996 = bsl_r(v995, splat(if true { u32::MAX } else { 0 }), v978);
																														v997 = orr_r(v979, v995);
																														v998 = bic_r(v987, v997);
																														v999 = bic_r(v998, v793);
																														v1000 = any(&v999);
																														if v1000 {
																															v1003 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v999, v147, v977, v971);
																															v1004 = bsl_r(v999, v1003, v977);
																															(v976, v977, v978, v979) = (v999, v1004, v996, v997);
																															continue 'l210;
																														} else {
																															v982 = v996;
																															break 'b235;
																														}
																													} else {
																														v982 = v978;
																														break 'b235;
																													}
																												} else {
																													v982 = v978;
																													break 'b235;
																												}
																											}
																											v983 = bic_r(v860, v793);
																											(v897, v898) = (v983, v982);
																											break 'b137;
																										}
																									} else {
																										if ((v881 == 19u32)) {
																											v1007 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v860, v147, v856);
																											v1009 = bsl_r(v860, cgt_r(v1007, splat(1u32 as u32)), v862);
																											(v897, v898) = (v860, v1009);
																											break 'b137;
																										} else {
																											v1011 = bsl_r(v860, splat(if false { u32::MAX } else { 0 }), v862);
																											(v1013, v1014, v1015, v1016) = (v860, splat(0u32 as u32), v1011, v28);
																											'l224: loop {
																												'b247: {
																													v1017 = any(&v1013);
																													if v1017 {
																														v1023 = lda_u8(add64(v857, splat64(5u64 as u64)), v1013);
																														v1026 = clt_r(v1014, v1023);
																														v1027 = and_r(v1013, v1026);
																														v1028 = any(&v1027);
																														if v1028 {
																															v1031 = add64(v857, splat64(8u64 as u64));
																															v1034 = add64(v1031, mul64(cat_w(v1014, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64)));
																															v1035 = lda_u16(v1034, v1027);
																															v1038 = ceq_r(v1035, splat(v882 as u32));
																															v1039 = and_r(v1027, v1038);
																															v1040 = bsl_r(v1039, splat(if true { u32::MAX } else { 0 }), v1015);
																															v1041 = orr_r(v1016, v1039);
																															v1042 = bic_r(v1027, v1041);
																															v1043 = bic_r(v1042, v793);
																															v1044 = lda_u16(v1034, v1043);
																															v1047 = cgt_r(v1044, splat(v882 as u32));
																															v1048 = and_r(v1043, v1047);
																															v1049 = orr_r(v1041, v1048);
																															v1050 = bic_r(v1027, v1049);
																															v1051 = bic_r(v1050, v793);
																															v1052 = any(&v1051);
																															if v1052 {
																																v1056 = bsl_r(v1051, add_r(v1014, splat(1u32 as u32)), v1014);
																																(v1013, v1014, v1015, v1016) = (v1051, v1056, v1040, v1049);
																																continue 'l224;
																															} else {
																																v1019 = v1040;
																																break 'b247;
																															}
																														} else {
																															v1019 = v1015;
																															break 'b247;
																														}
																													} else {
																														v1019 = v1015;
																														break 'b247;
																													}
																												}
																												v1020 = bic_r(v860, v793);
																												(v897, v898) = (v1020, v1019);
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
																			v899 = any(&v897);
																			if v899 {
																				v1059 = fla((cx.fp as u64).wrapping_add(35328), 32);
																				v1062 = add64(v1059, mul64(cat_w(v861, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																				v1064 = R(core::array::from_fn(|r| vshlq_u32(and_r(v898, splat(1)).0[r], vreinterpretq_s32_u32(vandq_u32(v842.0[r], vdupq_n_u32(31))))));
																				v1065 = lda_u32(v1062, v897);
																				sta_u32(v1062, v897, orr_r(v1065, v1064));
																				v886 = v898;
																				break 'b125;
																			} else {
																				v886 = v898;
																				break 'b125;
																			}
																		} else {
																			v886 = v862;
																			break 'b125;
																		}
																	}
																	v887 = bic_r(v860, v793);
																	v888 = any(&v887);
																	if v888 {
																		v1071 = bsl_r(v887, add_r(v861, splat(1u32 as u32)), v861);
																		if v888 {
																			v1074 = (words2(v1071)[first(&v887) & 7] as u32);
																			if ((v1074 < 8u32)) {
																				(v860, v861, v862) = (v887, v1071, v886);
																				continue 'l87;
																			} else {
																				v868 = v886;
																				break 'b88;
																			}
																		} else {
																			v868 = v886;
																			break 'b88;
																		}
																	} else {
																		v868 = v886;
																		break 'b88;
																	}
																}
															}
														} else {
															v868 = v843;
															break 'b88;
														}
													}
													v869 = bic_r(v852, v793);
													v870 = any(&v869);
													if v870 {
														v1081 = bsl_r(v869, add_r(v842, splat(1u32 as u32)), v842);
														(v841, v842, v843) = (v869, v1081, v868);
														continue 'l58;
													} else {
														v846 = v868;
														break 'b73;
													}
												} else {
													v846 = v843;
													break 'b73;
												}
											} else {
												v846 = v843;
												break 'b73;
											}
										}
										'b91: {
											v847 = bic_r(v827, v793);
											v848 = any(&v847);
											if v848 {
												if v848 {
													v1101 = (words2(v806)[first(&v847) & 7] as u32);
													v1106 = (words2(and_r(bsl_r(v847, splat(if ((v1101.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v847) & 7] as i32);
													if ((v1106 != 0)) {
														v1086 = 0u32;
														'l114: loop {
															v1090 = add_r(add_r(mul_r(add_r(v806, splat(v1086 as u32)), splat(v62 as u32)), v1166), v786);
															v1093 = add64(splat64(v12 as u64), mul64(cat_w(v1090, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v1094 = fla((cx.fp as u64).wrapping_add(35328), 32);
															v1096 = ((v1086 as u64)).wrapping_mul(4u64);
															v1098 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v1096 as u64))) as *const u8, iota(0), 32);
															{ let i = words2(v1090); stj_u32(v847, v1098, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v848 {
																v1112 = v1086.wrapping_add(1u32);
																if v848 {
																	'b172: {
																		v1115 = (v1112 < 8u32);
																		if v1115 {
																			v1120 = bsl_r(v847, splat(if ((v1101.wrapping_add(v1112) < v60)) { u32::MAX } else { 0 }), splat(if v1115 { u32::MAX } else { 0 }));
																			v1123 = v1120;
																			break 'b172;
																		} else {
																			v1123 = splat(if v1115 { u32::MAX } else { 0 });
																			break 'b172;
																		}
																	}
																	v1125 = (words2(and_r(v1123, splat(1)))[first(&v847) & 7] as i32);
																	if ((v1125 != 0)) {
																		v1086 = v1112;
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
										v815 = any(&v827);
										if v815 {
											v1131 = bsl_r(v827, add_r(v806, splat(8u32 as u32)), v806);
											if v815 {
												v1134 = (words2(v1131)[first(&v827) & 7] as u32);
												if ((v1134 < v60)) {
													(v805, v806, v807) = (v827, v1131, v846);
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
