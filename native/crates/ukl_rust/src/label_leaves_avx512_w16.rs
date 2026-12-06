//! `label_leaves` at 16 lanes (1 registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;

/// Each lane's 64-bit value of its halves' registers, and back.
#[inline(always)]
unsafe fn l64(a: R<2>) -> [u64; 16] {
	let x = words2(a);
	core::array::from_fn(|j| x[j] as u64 | (x[j + 16] as u64) << 32)
}
#[inline(always)]
unsafe fn r64(a: [u64; 16]) -> R<2> {
	regs2(core::array::from_fn(|j| if j < 16 { a[j] as u32 } else { (a[j - 16] >> 32) as u32 }))
}
/// The first lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn first(k: &R<1>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { b.trailing_zeros() as usize }
}
/// The last lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn last(k: &R<1>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { 31 - b.leading_zeros() as usize }
}
/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.
#[inline(always)]
unsafe fn base_on(k: &R<1>, b: u64) -> *const u8 {
	if any(k) { b as *const u8 } else { NO_LANE.as_ptr() }
}
/// Each lane's address: base `b` and its index of `i` times `s`.
#[inline(always)]
unsafe fn at(b: u64, i: R<1>, s: u64) -> [u64; 16] {
	let i = words1(i);
	core::array::from_fn(|j| b.wrapping_add((i[j] as u64).wrapping_mul(s)))
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
unsafe fn ld64n(b: u64) -> R<2> {
	r64(core::array::from_fn(|j| (b.wrapping_add(8 * j as u64) as *const u64).read_unaligned()))
}
#[inline(always)]
unsafe fn st64n(b: u64, v: R<2>) {
	let a = l64(v);
	for j in 0..16 {
		(b.wrapping_add(8 * j as u64) as *mut u64).write_unaligned(a[j]);
	}
}
/// Each lane's address `b` and its lane times `s`, as lanes of 64 bits.
#[inline(always)]
unsafe fn fla(b: u64, s: u64) -> R<2> {
	r64(core::array::from_fn(|j| b.wrapping_add((j as u64).wrapping_mul(s))))
}
/// Each running lane of `k`'s `n` bytes copied from `f[j]` to `t[j]`, in lane order.
#[inline(always)]
unsafe fn cpy(t: [u64; 16], f: [u64; 16], k: &R<1>, n: usize) {
	let b = bits(k);
	for j in 0..16 {
		if b >> j & 1 != 0 {
			core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, n);
		}
	}
}
/// Each running lane of `k`'s `n` bytes at `t[j]` zeroed.
#[inline(always)]
unsafe fn zro(t: [u64; 16], k: &R<1>, n: usize) {
	let b = bits(k);
	for j in 0..16 {
		if b >> j & 1 != 0 {
			core::ptr::write_bytes(t[j] as *mut u8, 0, n);
		}
	}
}
/// Lanes' places a block: lane `j`'s `n` bytes at `t + j n`, from `f + j n`. Every lane of `k` running, one copy of the
/// block; else each running lane's.
#[inline(always)]
unsafe fn cpyb(t: u64, f: u64, k: &R<1>, n: usize) {
	if all(k) {
		core::ptr::copy(f as *const u8, t as *mut u8, 16 * n);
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
unsafe fn zrob(t: u64, k: &R<1>, n: usize) {
	if all(k) {
		core::ptr::write_bytes(t as *mut u8, 0, 16 * n);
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b1_tape_next(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v77: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v85: u64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v115: R<2>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: bool;
	let mut v186: R<1>;
	let mut v182: u64;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v228: R<1>;
	let mut v224: u64;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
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
			v37 = bsl_w(v35, cat_w(v30, R([vdupq_n_u32(0); 1])), splat64(v26 as u64));
			v38 = orr_r(v25, v35);
			v39 = bic_r(v27, v38);
			v40 = any(&v39);
			if v40 {
				v44 = lo::<1, 2>(shr64(v31, (2u64 as u32) % 64));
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
					v60 = cat_w(v55, R([vdupq_n_u32(0); 1]));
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
						v93 = lo::<1, 2>(v76);
						v95 = ceq_r(v93, splat(0u32 as u32));
						v96 = and_r(v89, v95);
						v97 = bic_r(v89, v96);
						v98 = any(&v97);
						if v98 {
							v101 = sub_r(v93, splat(1u32 as u32));
							v102 = b8_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v97, v18, v19, v22, 0u32, v101);
							v105 = eq64(and_r(v102, splat64(1u64 as u64)), splat64(0u64 as u64));
							v106 = and_r(v97, v105);
							v108 = bsl_w(v106, cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(v26 as u64));
							v109 = orr_r(v96, v106);
							v110 = bic_r(v97, v109);
							v111 = any(&v110);
							if v111 {
								v118 = lo::<1, 2>(shr64(v102, (2u64 as u32) % 64));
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
									v134 = cat_w(v129, R([vdupq_n_u32(0); 1]));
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
			v79 = lo::<1, 2>(v76);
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
						v161 = lo::<1, 2>(shr64(v150, (1u64 as u32) % 64));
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
						v205 = lo::<1, 2>(shr64(v197, (1u64 as u32) % 64));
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b2_tape_next_in(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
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
			v27 = lo::<1, 2>(shr64(v19, (1u64 as u32) % 64));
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b3_tape_end_of(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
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
			v25 = lo::<1, 2>(shr64(v17, (1u64 as u32) % 64));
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b4_tape_first_child(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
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
			v24 = lo::<1, 2>(shr64(v16, (1u64 as u32) % 64));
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b5_tape_size(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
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
			v19 = (words1(v18)[first(&v13) & 15] as u32);
			v21 = ceq_r(v18, splat(v19 as u32));
			v22 = and_r(v13, v21);
			v23 = (((cx.fp as u64).wrapping_add(0).wrapping_add(first(&v22) as u64 * 152)) as *const u64).read_unaligned();
			v24 = (l64(v8)[first(&v22) & 15] as u64);
			v25 = (words1(a1)[first(&v22) & 15] as u32);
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b6_tape_number(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v11: R<1>;
	let mut v24: u64;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v85: R<1>;
	let mut v81: u64;
	let mut v83: R<1>;
	let mut v94: R<1>;
	let mut v90: u64;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v108: u64;
	let mut v110: R<1>;
	let mut v113: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v132: R<1>;
	let mut v128: u64;
	let mut v130: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v159: R<1>;
	let mut v172: R<2>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v175: R<1>;
	let mut v185: R<2>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: u64;
	let mut v194: R<2>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v207: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v224: R<2>;
	let mut v225: u64;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v267: R<1>;
	let mut v263: u64;
	let mut v265: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v278: R<2>;
	let mut v282: R<2>;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v296: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: u64;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v323: R<1>;
	let mut v319: u64;
	let mut v321: R<1>;
	let mut v327: R<1>;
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
		v50 = cat_w(v48, R([vdupq_n_u32(0); 1]));
		v57 = lda_u8(add64(v34, add64(v50, cat_w(v49, R([vdupq_n_u32(0); 1])))), v11);
		v60 = lo::<1, 2>(and_r(cat_w(v57, R([vdupq_n_u32(0); 1])), splat64(255u64 as u64)));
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
				v96 = cat_w(v94, R([vdupq_n_u32(0); 1]));
				v98 = add64(v96, cat_w(v95, R([vdupq_n_u32(0); 1])));
				if v70 {
					v102 = lda_u32(add64(v34, v98), v69);
					v103 = cat_w(v102, R([vdupq_n_u32(0); 1]));
					v106 = v103;
					break 'b12;
				} else {
					v106 = splat64(v24 as u64);
					break 'b12;
				}
			}
			'b15: {
				v108 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v110 = lo::<1, 2>(and_r(v106, splat64(v108 as u64)));
				v113 = add64(v96, cat_w(add_r(v95, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
				if v70 {
					v117 = lda_u32(add64(v34, v113), v69);
					v118 = cat_w(v117, R([vdupq_n_u32(0); 1]));
					v121 = v118;
					break 'b15;
				} else {
					v121 = splat64(v24 as u64);
					break 'b15;
				}
			}
			'b18: {
				v123 = lo::<1, 2>(and_r(v121, splat64(v108 as u64)));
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
						v154 = cat_w(v85, R([vdupq_n_u32(0); 1]));
						v156 = add64(v154, cat_w(v153, R([vdupq_n_u32(0); 1])));
						if v145 {
							if v145 {
								v179 = lda_u16(add64(v34, v156), v144);
								v180 = cat_w(v179, R([vdupq_n_u32(0); 1]));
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
					v175 = bsl_r(v144, (lo::<1, 2>(and_r(v172, splat64(65535u64 as u64)))), splat(0u32 as u32));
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
				v166 = cat_w(v85, R([vdupq_n_u32(0); 1]));
				v168 = add64(v166, cat_w(v165, R([vdupq_n_u32(0); 1])));
				if v70 {
					if v70 {
						v198 = lda_u16(add64(v34, v168), v69);
						v199 = cat_w(v198, R([vdupq_n_u32(0); 1]));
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
			v187 = lo::<1, 2>(and_r(v185, splat64(65535u64 as u64)));
			v189 = add_r(v110, mul_r(splat(2u32 as u32), v139));
			v190 = and_r(a1, splat(255u32 as u32));
			v191 = (9259542123273814144u64 as u64);
			v194 = mul64(cat_w(v190, R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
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
							v224 = lda_u64(add64(v34, add64(v166, cat_w(bsl_r(v218, v123, v215), R([vdupq_n_u32(0); 1])))), v211);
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
							v250 = bsl_w(v242, and_r(v238, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v239), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v238);
							v251 = { let w0 = l64(v250); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v254 = bsl_r(v211, add_r(v204, (lo::<1, 2>(v251))), v204);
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
					v278 = add64(v166, cat_w(bsl_r(v275, v123, v272), R([vdupq_n_u32(0); 1])));
					if v70 {
						if v70 {
							v312 = lda_u16(add64(v34, v278), v69);
							v313 = cat_w(v312, R([vdupq_n_u32(0); 1]));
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
					v285 = add_r(v189, (lo::<1, 2>(and_r(v282, splat64(65535u64 as u64)))));
					v287 = add_r(v285, mul_r(v207, v269));
					v289 = clt_r(v287, v123);
					v290 = bic_r(v69, v289);
					v296 = lda_u64(add64(v34, add64(v166, cat_w(bsl_r(v290, v123, v287), R([vdupq_n_u32(0); 1])))), v69);
					v298 = cge_r(v269, splat(8u32 as u32));
					v299 = bic_r(v69, v298);
					v300 = (!0u64);
					v307 = lo::<1, 2>(and_r(v296, bsl_w(v299, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v269, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v300 as u64))));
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b7_tape_parent(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v72: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v106: R<2>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<2>;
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
			v32 = bsl_w(v30, cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(v21 as u64));
			v33 = orr_r(v20, v30);
			v34 = bic_r(v22, v33);
			v35 = any(&v34);
			if v35 {
				v39 = lo::<1, 2>(shr64(v26, (2u64 as u32) % 64));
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
					v55 = cat_w(v50, R([vdupq_n_u32(0); 1]));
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
						v84 = lo::<1, 2>(v71);
						v86 = ceq_r(v84, splat(0u32 as u32));
						v87 = and_r(v80, v86);
						v88 = bic_r(v80, v87);
						v89 = any(&v88);
						if v89 {
							v92 = sub_r(v84, splat(1u32 as u32));
							v93 = b8_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v88, v13, v14, v17, 0u32, v92);
							v96 = eq64(and_r(v93, splat64(1u64 as u64)), splat64(0u64 as u64));
							v97 = and_r(v88, v96);
							v99 = bsl_w(v97, cat_w(v92, R([vdupq_n_u32(0); 1])), splat64(v21 as u64));
							v100 = orr_r(v87, v97);
							v101 = bic_r(v88, v100);
							v102 = any(&v101);
							if v102 {
								v109 = lo::<1, 2>(shr64(v93, (2u64 as u32) % 64));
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
									v125 = cat_w(v120, R([vdupq_n_u32(0); 1]));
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
		return (lo::<1, 2>(v71));
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b8_clif_f16_get(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v10: R<1>;
	let mut v26: u64;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v73: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v107: R<1>;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v111: R<1>;
	let mut v131: R<1>;
	let mut v129: R<1>;
	let mut v132: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v158: u64;
	let mut v160: R<1>;
	let mut v163: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v175: bool;
	let mut v184: R<1>;
	let mut v182: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v211: R<1>;
	let mut v224: R<2>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v227: R<1>;
	let mut v237: R<2>;
	let mut v250: R<1>;
	let mut v251: R<2>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: u64;
	let mut v246: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v259: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v276: R<2>;
	let mut v277: u64;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v319: R<1>;
	let mut v317: R<1>;
	let mut v321: u32;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v332: R<2>;
	let mut v336: R<2>;
	let mut v363: R<1>;
	let mut v364: R<2>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v359: R<2>;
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
		v82 = bsl_w(v76, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v40, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v77 as u64));
		v84 = mul_r(and_r(a4, splat(1023u32 as u32)), v40);
		v85 = cat_w(v73, R([vdupq_n_u32(0); 1]));
		v92 = lda_u64(add64(a0, add64(v85, cat_w(v84, R([vdupq_n_u32(0); 1])))), v10);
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
				v146 = cat_w(v144, R([vdupq_n_u32(0); 1]));
				v148 = add64(v146, cat_w(v145, R([vdupq_n_u32(0); 1])));
				if v100 {
					v152 = lda_u32(add64(a0, v148), v98);
					v153 = cat_w(v152, R([vdupq_n_u32(0); 1]));
					v156 = v153;
					break 'b18;
				} else {
					v156 = splat64(v26 as u64);
					break 'b18;
				}
			}
			'b21: {
				v158 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v160 = lo::<1, 2>(and_r(v156, splat64(v158 as u64)));
				v163 = add64(v146, cat_w(add_r(v145, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
				if v100 {
					v167 = lda_u32(add64(a0, v163), v98);
					v168 = cat_w(v167, R([vdupq_n_u32(0); 1]));
					v171 = v168;
					break 'b21;
				} else {
					v171 = splat64(v26 as u64);
					break 'b21;
				}
			}
			'b24: {
				v173 = lo::<1, 2>(and_r(v171, splat64(v158 as u64)));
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
						v206 = cat_w(v131, R([vdupq_n_u32(0); 1]));
						v208 = add64(v206, cat_w(v205, R([vdupq_n_u32(0); 1])));
						if v197 {
							if v197 {
								v231 = lda_u16(add64(a0, v208), v196);
								v232 = cat_w(v231, R([vdupq_n_u32(0); 1]));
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
					v227 = bsl_r(v196, (lo::<1, 2>(and_r(v224, splat64(65535u64 as u64)))), splat(0u32 as u32));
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
				v218 = cat_w(v131, R([vdupq_n_u32(0); 1]));
				v220 = add64(v218, cat_w(v217, R([vdupq_n_u32(0); 1])));
				if v100 {
					if v100 {
						v250 = lda_u16(add64(a0, v220), v98);
						v251 = cat_w(v250, R([vdupq_n_u32(0); 1]));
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
			v239 = lo::<1, 2>(and_r(v237, splat64(65535u64 as u64)));
			v241 = add_r(v160, mul_r(splat(2u32 as u32), v191));
			v242 = and_r(a4, splat(255u32 as u32));
			v243 = (9259542123273814144u64 as u64);
			v246 = mul64(cat_w(v242, R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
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
							v276 = lda_u64(add64(a0, add64(v218, cat_w(bsl_r(v270, v173, v267), R([vdupq_n_u32(0); 1])))), v263);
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
							v302 = bsl_w(v294, and_r(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v291), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v290);
							v303 = { let w0 = l64(v302); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v306 = bsl_r(v263, add_r(v256, (lo::<1, 2>(v303))), v256);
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
					v332 = add64(v218, cat_w(bsl_r(v329, v173, v326), R([vdupq_n_u32(0); 1])));
					if v100 {
						if v100 {
							v363 = lda_u16(add64(a0, v332), v98);
							v364 = cat_w(v363, R([vdupq_n_u32(0); 1]));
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
				v339 = add_r(v241, (lo::<1, 2>(and_r(v336, splat64(65535u64 as u64)))));
				v341 = add_r(v339, mul_r(v259, v323));
				v343 = clt_r(v341, v173);
				v344 = bic_r(v98, v343);
				v350 = lda_u64(add64(a0, add64(v218, cat_w(bsl_r(v344, v173, v341), R([vdupq_n_u32(0); 1])))), v98);
				v352 = cge_r(v323, splat(8u32 as u32));
				v353 = bic_r(v98, v352);
				v359 = and_r(v350, bsl_w(v353, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v323, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v77 as u64)));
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b9_tape_code(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<2>;
	let mut v7: R<1>;
	let mut v10: R<2>;
	let mut v11: R<1>;
	v0 = k;
	v5 = lda_u64(a0, v0);
	v7 = lda_u32(add64(a0, splat64(100u64 as u64)), v0);
	v10 = add64(v5, sx64(v7));
	v11 = b6_tape_number(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
	return add64(v10, mul64(cat_w(v11, R([vdupq_n_u32(0); 1])), splat64(24u64 as u64)));
}

/// `tape_siblings_end`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b10_tape_siblings_end(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v15: R<1>;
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b11_tape_flags(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<2>;
	let mut v6: R<1>;
	v0 = k;
	v4 = b9_tape_code(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
	v6 = lda_u8(add64(v4, splat64(4u64 as u64)), v0);
	return v6;
}

/// `clif_tape_size`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b12_clif_tape_size(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b13_clif_f16_get(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v10: R<1>;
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
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v70: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: u64;
	let mut v92: u64;
	let mut v95: u64;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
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
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v190: u32;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v198: u32;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: u64;
	let mut v208: u32;
	let mut v221: u64;
	let mut v210: u32;
	let mut v212: R<1>;
	let mut v213: R<1>;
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
	let mut v251: R<1>;
	let mut v252: u32;
	let mut v253: u32;
	let mut v254: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v256: u32;
	let mut v264: u32;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v273: u64;
	let mut v274: u64;
	let mut v275: u64;
	let mut v276: u64;
	let mut v279: u64;
	let mut v281: u64;
	let mut v283: u64;
	let mut v287: u64;
	let mut v288: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v300: u64;
	let mut v303: u32;
	let mut v306: u32;
	let mut v316: u32;
	let mut v314: u32;
	let mut v320: u32;
	let mut v323: u32;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v329: u64;
	let mut v333: u64;
	let mut v360: u16;
	let mut v361: u64;
	let mut v336: u32;
	let mut v338: u32;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v347: u64;
	let mut v349: R<1>;
	let mut v350: R<1>;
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_leaves_p(cx: Cx, k: R<1>) {
	let mut v8: R<1>;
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
	let mut v23: u32;
	let mut v27: R<1>;
	let mut v43: u64;
	let mut v56: bool;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v93: R<1>;
	let mut v94: u64;
	let mut v95: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v123: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v83: u32;
	let mut v88: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v167: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: u32;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v184: u64;
	let mut v185: u64;
	let mut v187: u32;
	let mut v189: u64;
	let mut v192: R<1>;
	let mut v193: u64;
	let mut v194: R<1>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v199: bool;
	let mut v202: R<1>;
	let mut v206: R<2>;
	let mut v208: u64;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v228: u64;
	let mut v230: u32;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v238: u64;
	let mut v239: u64;
	let mut v241: u32;
	let mut v244: R<2>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v443: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v250: R<1>;
	let mut v253: R<2>;
	let mut v255: bool;
	let mut v450: R<1>;
	let mut v451: u32;
	let mut v452: R<1>;
	let mut v257: u64;
	let mut v259: u32;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v453: bool;
	let mut v267: u64;
	let mut v268: u64;
	let mut v270: u32;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v462: R<1>;
	let mut v463: u32;
	let mut v279: R<1>;
	let mut v464: R<2>;
	let mut v466: u64;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v472: R<1>;
	let mut v484: R<1>;
	let mut v485: u32;
	let mut v486: R<1>;
	let mut v282: R<2>;
	let mut v284: bool;
	let mut v476: u32;
	let mut v487: bool;
	let mut v286: u64;
	let mut v288: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v489: R<1>;
	let mut v296: u64;
	let mut v297: u64;
	let mut v299: u32;
	let mut v302: R<2>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v307: R<2>;
	let mut v499: R<1>;
	let mut v500: R<2>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v308: R<1>;
	let mut v503: R<1>;
	let mut v504: u32;
	let mut v505: R<1>;
	let mut v509: R<1>;
	let mut v311: R<2>;
	let mut v313: bool;
	let mut v506: u32;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v740: i32;
	let mut v460: bool;
	let mut v315: u64;
	let mut v317: u32;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v516: bool;
	let mut v716: u32;
	let mut v721: u32;
	let mut v764: u32;
	let mut v325: u64;
	let mut v326: u64;
	let mut v328: u32;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v521: u32;
	let mut v522: u32;
	let mut v523: u32;
	let mut v527: R<1>;
	let mut v723: u32;
	let mut v725: R<1>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v731: u64;
	let mut v733: R<1>;
	let mut v337: R<1>;
	let mut v531: R<1>;
	let mut v534: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v746: u32;
	let mut v340: R<2>;
	let mut v342: bool;
	let mut v540: bool;
	let mut v543: R<1>;
	let mut v546: R<1>;
	let mut v708: u32;
	let mut v749: bool;
	let mut v344: u64;
	let mut v346: u32;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v697: R<2>;
	let mut v699: u64;
	let mut v700: R<2>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v550: u32;
	let mut v551: u32;
	let mut v552: R<2>;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v564: R<1>;
	let mut v754: R<1>;
	let mut v757: R<1>;
	let mut v354: u64;
	let mut v355: u64;
	let mut v357: u32;
	let mut v360: R<2>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v568: R<1>;
	let mut v570: R<1>;
	let mut v759: i32;
	let mut v366: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v369: R<2>;
	let mut v371: bool;
	let mut v584: bool;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v373: u64;
	let mut v375: u32;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v586: R<1>;
	let mut v620: bool;
	let mut v646: R<1>;
	let mut v648: R<1>;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v653: u32;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v383: u64;
	let mut v384: u64;
	let mut v386: u32;
	let mut v389: R<2>;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v394: R<2>;
	let mut v595: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v587: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v622: R<1>;
	let mut v656: bool;
	let mut v395: R<1>;
	let mut v607: R<1>;
	let mut v631: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v623: R<1>;
	let mut v662: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v658: R<1>;
	let mut v398: R<2>;
	let mut v400: bool;
	let mut v643: R<1>;
	let mut v670: R<2>;
	let mut v673: R<2>;
	let mut v674: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: bool;
	let mut v659: R<1>;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v694: u32;
	let mut v412: u64;
	let mut v413: u64;
	let mut v415: u32;
	let mut v418: R<2>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v423: R<2>;
	let mut v424: R<1>;
	let mut v427: R<2>;
	let mut v429: R<2>;
	'b5: {
		v8 = k;
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v27 = R([vdupq_n_u32(0); 1]);
		v43 = 0u64;
		v56 = false;
		v58 = (((v12.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v12.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v12.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v22 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v22.wrapping_add((((v23 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v22.wrapping_add((((v23.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v22.wrapping_add((((v23.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v95 = (cx.fp as u64).wrapping_add(44544);
	(((v95.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v13);
	(((v95.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v14);
	(((v95.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v15);
	(((v95.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v95.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v95.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v95.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v95.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v95.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v21);
	v114 = (cx.fp as u64).wrapping_add(16896);
	core::ptr::copy((v95 as u64) as *const u8, (v114 as u64) as *mut u8, 72);
	v116 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v114 as u64) as *const u8, (v116 as u64) as *mut u8, 72);
	v118 = (cx.fp as u64).wrapping_add(42752);
	core::ptr::copy((v116 as u64) as *const u8, (v118 as u64) as *mut u8, 72);
	v120 = (cx.fp as u64).wrapping_add(42824);
	v123 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v120 as u64)) as *mut u64).write_unaligned(v9.wrapping_add(((((v123 & ((!63u64)))) as u64))));
	v129 = (cx.fp as u64).wrapping_add(45568);
	core::ptr::copy((v118 as u64) as *const u8, (v129 as u64) as *mut u8, 80);
	v131 = (cx.fp as u64).wrapping_add(14336);
	core::ptr::copy((v129 as u64) as *const u8, (v131 as u64) as *mut u8, 80);
	core::ptr::copy((v131 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return;
	} else {
		(v138, v139, v140) = (v8, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v141 = any(&v138);
				if v141 {
					v161 = cgt_r(sub_r(v139, v140), splat(1u32 as u32));
					v162 = and_r(v138, v161);
					v163 = any(&v162);
					if v163 {
						v167 = R(core::array::from_fn(|r| vshlq_u32(add_r(v140, v139).0[r], vdupq_n_s32(-1))));
						v172 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v162, v167), 136);
						v173 = R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-5))));
						v177 = cle_r(add_r(v173, mul_r(splat(2u32 as u32), v167)), v93);
						v178 = and_r(v162, v177);
						v179 = bic_r(v162, v177);
						v180 = bsl_r(v178, v167, v140);
						v181 = bsl_r(v179, v167, v139);
						(v138, v139, v140) = (v162, v181, v180);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v145 = add64(splat64(v9 as u64), mul64(cat_w(v140, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
				v146 = fla((cx.fp as u64).wrapping_add(24320), 152);
				v147 = fla((cx.fp as u64).wrapping_add(44544), 152);
				v149 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v8, v140), 136);
				v150 = v94.wrapping_add(64u64);
				v151 = (((v150 as u64)) as *const u64).read_unaligned();
				v153 = (((v151.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v155 = ceq_r(splat(v153 as u32), v149);
				v156 = and_r(v8, v155);
				v157 = any(&v156);
				if v157 {
					v184 = (((v94 as u64)) as *const u64).read_unaligned();
					v185 = (((v150 as u64)) as *const u64).read_unaligned();
					v187 = (((v185.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v189 = v184.wrapping_sub(((v187 as u64)));
					(v192, v193) = (v156, v189);
					break 'b20;
				} else {
					(v192, v193) = (v27, v43);
					break 'b20;
				}
			}
			'b23: {
				v194 = bic_r(v8, v192);
				if ((v153 == 0u32)) {
					v197 = bsl_w(v194, splat64(0u64 as u64), splat64(v193 as u64));
					v201 = v197;
					break 'b23;
				} else {
					v199 = any(&v194);
					if v199 {
						'b32: {
							v228 = (((v150 as u64)) as *const u64).read_unaligned();
							v230 = (((v228.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v232 = ceq_r(splat(v230 as u32), v149);
							v233 = and_r(v194, v232);
							v234 = any(&v233);
							if v234 {
								v238 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v239 = (((v150 as u64)) as *const u64).read_unaligned();
								v241 = (((v239.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v244 = bsl_w(v233, splat64(v238.wrapping_sub(((v241 as u64))) as u64), splat64(v193 as u64));
								v245 = orr_r(v192, v233);
								(v248, v249) = (v245, v244);
								break 'b32;
							} else {
								(v248, v249) = (v192, splat64(v193 as u64));
								break 'b32;
							}
						}
						v250 = bic_r(v194, v248);
						if ((v230 == 0u32)) {
							v253 = bsl_w(v250, splat64(0u64 as u64), v249);
							v201 = v253;
							break 'b23;
						} else {
							v255 = any(&v250);
							if v255 {
								'b46: {
									v257 = (((v150 as u64)) as *const u64).read_unaligned();
									v259 = (((v257.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v261 = ceq_r(splat(v259 as u32), v149);
									v262 = and_r(v250, v261);
									v263 = any(&v262);
									if v263 {
										v267 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v268 = (((v150 as u64)) as *const u64).read_unaligned();
										v270 = (((v268.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v273 = bsl_w(v262, splat64(v267.wrapping_sub(((v270 as u64))) as u64), v249);
										v274 = orr_r(v248, v262);
										(v277, v278) = (v274, v273);
										break 'b46;
									} else {
										(v277, v278) = (v248, v249);
										break 'b46;
									}
								}
								v279 = bic_r(v250, v277);
								if ((v259 == 0u32)) {
									v282 = bsl_w(v279, splat64(0u64 as u64), v278);
									v201 = v282;
									break 'b23;
								} else {
									v284 = any(&v279);
									if v284 {
										'b67: {
											v286 = (((v150 as u64)) as *const u64).read_unaligned();
											v288 = (((v286.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v290 = ceq_r(splat(v288 as u32), v149);
											v291 = and_r(v279, v290);
											v292 = any(&v291);
											if v292 {
												v296 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v297 = (((v150 as u64)) as *const u64).read_unaligned();
												v299 = (((v297.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v302 = bsl_w(v291, splat64(v296.wrapping_sub(((v299 as u64))) as u64), v278);
												v303 = orr_r(v277, v291);
												(v306, v307) = (v303, v302);
												break 'b67;
											} else {
												(v306, v307) = (v277, v278);
												break 'b67;
											}
										}
										v308 = bic_r(v279, v306);
										if ((v288 == 0u32)) {
											v311 = bsl_w(v308, splat64(0u64 as u64), v307);
											v201 = v311;
											break 'b23;
										} else {
											v313 = any(&v308);
											if v313 {
												'b96: {
													v315 = (((v150 as u64)) as *const u64).read_unaligned();
													v317 = (((v315.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v319 = ceq_r(splat(v317 as u32), v149);
													v320 = and_r(v308, v319);
													v321 = any(&v320);
													if v321 {
														v325 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v326 = (((v150 as u64)) as *const u64).read_unaligned();
														v328 = (((v326.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v331 = bsl_w(v320, splat64(v325.wrapping_sub(((v328 as u64))) as u64), v307);
														v332 = orr_r(v306, v320);
														(v335, v336) = (v332, v331);
														break 'b96;
													} else {
														(v335, v336) = (v306, v307);
														break 'b96;
													}
												}
												v337 = bic_r(v308, v335);
												if ((v317 == 0u32)) {
													v340 = bsl_w(v337, splat64(0u64 as u64), v336);
													v201 = v340;
													break 'b23;
												} else {
													v342 = any(&v337);
													if v342 {
														'b130: {
															v344 = (((v150 as u64)) as *const u64).read_unaligned();
															v346 = (((v344.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v348 = ceq_r(splat(v346 as u32), v149);
															v349 = and_r(v337, v348);
															v350 = any(&v349);
															if v350 {
																v354 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v355 = (((v150 as u64)) as *const u64).read_unaligned();
																v357 = (((v355.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v360 = bsl_w(v349, splat64(v354.wrapping_sub(((v357 as u64))) as u64), v336);
																v361 = orr_r(v335, v349);
																(v364, v365) = (v361, v360);
																break 'b130;
															} else {
																(v364, v365) = (v335, v336);
																break 'b130;
															}
														}
														v366 = bic_r(v337, v364);
														if ((v346 == 0u32)) {
															v369 = bsl_w(v366, splat64(0u64 as u64), v365);
															v201 = v369;
															break 'b23;
														} else {
															v371 = any(&v366);
															if v371 {
																'b155: {
																	v373 = (((v150 as u64)) as *const u64).read_unaligned();
																	v375 = (((v373.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v377 = ceq_r(splat(v375 as u32), v149);
																	v378 = and_r(v366, v377);
																	v379 = any(&v378);
																	if v379 {
																		v383 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v384 = (((v150 as u64)) as *const u64).read_unaligned();
																		v386 = (((v384.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v389 = bsl_w(v378, splat64(v383.wrapping_sub(((v386 as u64))) as u64), v365);
																		v390 = orr_r(v364, v378);
																		(v393, v394) = (v390, v389);
																		break 'b155;
																	} else {
																		(v393, v394) = (v364, v365);
																		break 'b155;
																	}
																}
																v395 = bic_r(v366, v393);
																if ((v375 == 0u32)) {
																	v398 = bsl_w(v395, splat64(0u64 as u64), v394);
																	v201 = v398;
																	break 'b23;
																} else {
																	v400 = any(&v395);
																	if v400 {
																		'b176: {
																			v402 = (((v150 as u64)) as *const u64).read_unaligned();
																			v404 = (((v402.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v406 = ceq_r(splat(v404 as u32), v149);
																			v407 = and_r(v395, v406);
																			v408 = any(&v407);
																			if v408 {
																				v412 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v413 = (((v150 as u64)) as *const u64).read_unaligned();
																				v415 = (((v413.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v418 = bsl_w(v407, splat64(v412.wrapping_sub(((v415 as u64))) as u64), v394);
																				v419 = orr_r(v393, v407);
																				(v422, v423) = (v419, v418);
																				break 'b176;
																			} else {
																				(v422, v423) = (v393, v394);
																				break 'b176;
																			}
																		}
																		v424 = bic_r(v395, v422);
																		if ((v404 == 0u32)) {
																			v427 = bsl_w(v424, splat64(0u64 as u64), v423);
																			v201 = v427;
																			break 'b23;
																		} else {
																			v429 = bsl_w(v424, splat64(0u64 as u64), v423);
																			v201 = v429;
																			break 'b23;
																		}
																	} else {
																		v201 = v394;
																		break 'b23;
																	}
																}
															} else {
																v201 = v365;
																break 'b23;
															}
														}
													} else {
														v201 = v336;
														break 'b23;
													}
												}
											} else {
												v201 = v307;
												break 'b23;
											}
										}
									} else {
										v201 = v278;
										break 'b23;
									}
								}
							} else {
								v201 = v249;
								break 'b23;
							}
						}
					} else {
						v201 = splat64(v193 as u64);
						break 'b23;
					}
				}
			}
			v202 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v8, v140), 136);
			{ let i = words1(iota(0)); stj_u64(v8, add64(v201, cat_w(v202, R([vdupq_n_u32(0); 1]))), |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			v206 = fla((cx.fp as u64).wrapping_add(44552), 152);
			v208 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
			{ let i = words1(iota(0)); stj_u64(v8, splat64(v208 as u64), |j| (((cx.fp as u64).wrapping_add(44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			cpy(at((cx.fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v140, 136), &v8, 136);
			v212 = fla((cx.fp as u64).wrapping_add(49664), 152);
			cpyb((cx.fp as u64).wrapping_add(49664), (cx.fp as u64).wrapping_add(44544), &v8, 152);
			v214 = fla((cx.fp as u64).wrapping_add(29184), 152);
			cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(49664), &v8, 152);
			cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(29184), &v8, 152);
			v218 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v140), 136);
			v219 = R(core::array::from_fn(|r| vshlq_u32(v218.0[r], vdupq_n_s32(-5))));
			v221 = add_r(v219, mul_r(splat(2u32 as u32), v140));
			v223 = clt_r(v93, v221);
			v224 = and_r(v8, v223);
			v225 = bic_r(v8, v224);
			v226 = any(&v225);
			if v226 {
				v431 = sub_r(v93, v221);
				v433 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v225, v140), 136);
				v434 = mul_r(v431, splat(32u32 as u32));
				v436 = cge_r(v434, v433);
				v437 = and_r(v225, v436);
				v438 = orr_r(v224, v437);
				v439 = bic_r(v225, v438);
				v440 = any(&v439);
				if v440 {
					v443 = sub_r(v433, v434);
					v445 = clt_r(splat(32u32 as u32), v443);
					v446 = bic_r(v439, v445);
					v447 = bsl_r(v446, v443, splat(32u32 as u32));
					if v440 {
						if ((0u32 < v60)) {
							(v450, v451, v452) = (v439, 0u32, splat(if v56 { u32::MAX } else { 0 }));
							'l41: loop {
								'b48: {
									v453 = any(&v450);
									if v453 {
										(v462, v463) = (v450, 0u32);
										'l47: loop {
											v464 = fla((cx.fp as u64).wrapping_add(35328), 32);
											v466 = ((v463 as u64)).wrapping_mul(4u64);
											{ let i = words1(iota(0)); stj_u32(v462, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v466 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											v469 = bic_r(v462, v438);
											v470 = any(&v469);
											if v470 {
												v476 = v463.wrapping_add(1u32);
												if v470 {
													if ((v476 < 8u32)) {
														(v462, v463) = (v469, v476);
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
								v472 = bic_r(v450, v438);
								(v484, v485, v486) = (v472, 0u32, v452);
								'l53: loop {
									'b66: {
										v487 = any(&v484);
										if v487 {
											v494 = clt_r(splat(v485 as u32), v447);
											v495 = and_r(v484, v494);
											v496 = any(&v495);
											if v496 {
												'b75: {
													v499 = add_r(v434, splat(v485 as u32));
													v500 = b9_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v495, v146, v499);
													if v496 {
														(v503, v504, v505) = (v495, 0u32, v486);
														'l74: loop {
															v506 = v451.wrapping_add(v504);
															if ((v506 >= v60)) {
																v509 = v505;
																break 'b75;
															} else {
																'b99: {
																	v516 = any(&v503);
																	if v516 {
																		'b106: {
																			v521 = (((v10.wrapping_add((((v506 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																			v522 = (v521 & 255u32);
																			v523 = v521.wrapping_shr(8u32 as u32);
																			if ((v522 == 1u32)) {
																				v531 = lda_u16(v500, v503);
																				v534 = bsl_r(v503, ceq_r(v531, splat(v523 as u32)), v505);
																				(v538, v539) = (v503, v534);
																				break 'b106;
																			} else {
																				if ((v522 == 2u32)) {
																					v543 = lda_u16(add64(v500, splat64(2u64 as u64)), v503);
																					v546 = bsl_r(v503, ceq_r(v543, splat(v523 as u32)), v505);
																					(v538, v539) = (v503, v546);
																					break 'b106;
																				} else {
																					if ((v522 == 3u32)) {
																						v550 = (v523 & 255u32);
																						v551 = v523.wrapping_shr(8u32 as u32);
																						v552 = add64(v500, splat64(4u64 as u64));
																						v553 = lda_u8(v552, v503);
																						v556 = ceq_r(and_r(v553, splat(v550 as u32)), splat(v550 as u32));
																						v557 = v556;
																						v558 = and_r(v503, v557);
																						v559 = lda_u8(v552, v558);
																						v564 = bsl_r(v503, and_r(v556, ceq_r(and_r(v559, splat(v551 as u32)), splat(0u32 as u32))), v505);
																						(v538, v539) = (v503, v564);
																						break 'b106;
																					} else {
																						if ((v522 == 18u32)) {
																							v568 = b1_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																							v570 = bsl_r(v503, cne_r(v568, splat(4294967295u32 as u32)), v505);
																							(v538, v539) = (v503, v570);
																							break 'b106;
																						} else {
																							if ((v522 == 22u32)) {
																								v574 = bsl_r(v503, splat(if false { u32::MAX } else { 0 }), v505);
																								v575 = b10_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																								v576 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499, v575);
																								(v580, v581, v582, v583) = (v503, v576, v574, v27);
																								'l137: loop {
																									'b151: {
																										v584 = any(&v580);
																										if v584 {
																											v590 = cne_r(v581, splat(4294967295u32 as u32));
																											v591 = and_r(v580, v590);
																											v592 = any(&v591);
																											if v592 {
																												v595 = b11_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v591, v146, v581);
																												v598 = cne_r(and_r(v595, splat(1u32 as u32)), splat(0u32 as u32));
																												v599 = and_r(v591, v598);
																												v600 = bsl_r(v599, splat(if true { u32::MAX } else { 0 }), v582);
																												v601 = orr_r(v583, v599);
																												v602 = bic_r(v591, v601);
																												v603 = bic_r(v602, v438);
																												v604 = any(&v603);
																												if v604 {
																													v607 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v603, v146, v581, v575);
																													(v580, v581, v582, v583) = (v603, v607, v600, v601);
																													continue 'l137;
																												} else {
																													v586 = v600;
																													break 'b151;
																												}
																											} else {
																												v586 = v582;
																												break 'b151;
																											}
																										} else {
																											v586 = v582;
																											break 'b151;
																										}
																									}
																									v587 = bic_r(v503, v438);
																									(v538, v539) = (v587, v586);
																									break 'b106;
																								}
																							} else {
																								if ((v522 == 21u32)) {
																									v610 = bsl_r(v503, splat(if false { u32::MAX } else { 0 }), v505);
																									v611 = b3_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																									v612 = b4_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																									(v616, v617, v618, v619) = (v503, v612, v610, v27);
																									'l144: loop {
																										'b160: {
																											v620 = any(&v616);
																											if v620 {
																												v626 = cne_r(v617, splat(4294967295u32 as u32));
																												v627 = and_r(v616, v626);
																												v628 = any(&v627);
																												if v628 {
																													v631 = b11_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v627, v146, v617);
																													v634 = cne_r(and_r(v631, splat(1u32 as u32)), splat(0u32 as u32));
																													v635 = and_r(v627, v634);
																													v636 = bsl_r(v635, splat(if true { u32::MAX } else { 0 }), v618);
																													v637 = orr_r(v619, v635);
																													v638 = bic_r(v627, v637);
																													v639 = bic_r(v638, v438);
																													v640 = any(&v639);
																													if v640 {
																														v643 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v639, v146, v617, v611);
																														(v616, v617, v618, v619) = (v639, v643, v636, v637);
																														continue 'l144;
																													} else {
																														v622 = v636;
																														break 'b160;
																													}
																												} else {
																													v622 = v618;
																													break 'b160;
																												}
																											} else {
																												v622 = v618;
																												break 'b160;
																											}
																										}
																										v623 = bic_r(v503, v438);
																										(v538, v539) = (v623, v622);
																										break 'b106;
																									}
																								} else {
																									if ((v522 == 19u32)) {
																										v646 = b5_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																										v648 = bsl_r(v503, cgt_r(v646, splat(1u32 as u32)), v505);
																										(v538, v539) = (v503, v648);
																										break 'b106;
																									} else {
																										v650 = bsl_r(v503, splat(if false { u32::MAX } else { 0 }), v505);
																										(v652, v653, v654, v655) = (v503, 0u32, v650, v27);
																										'l154: loop {
																											'b169: {
																												v656 = any(&v652);
																												if v656 {
																													v662 = lda_u8(add64(v500, splat64(5u64 as u64)), v652);
																													v665 = clt_r(splat(v653 as u32), v662);
																													v666 = and_r(v652, v665);
																													v667 = any(&v666);
																													if v667 {
																														v670 = add64(v500, splat64(8u64 as u64));
																														v673 = add64(v670, splat64((((v653 as u64)).wrapping_mul(2u64)) as u64));
																														v674 = lda_u16(v673, v666);
																														v677 = ceq_r(v674, splat(v523 as u32));
																														v678 = and_r(v666, v677);
																														v679 = bsl_r(v678, splat(if true { u32::MAX } else { 0 }), v654);
																														v680 = orr_r(v655, v678);
																														v681 = bic_r(v666, v680);
																														v682 = bic_r(v681, v438);
																														v683 = lda_u16(v673, v682);
																														v686 = cgt_r(v683, splat(v523 as u32));
																														v687 = and_r(v682, v686);
																														v688 = orr_r(v680, v687);
																														v689 = bic_r(v666, v688);
																														v690 = bic_r(v689, v438);
																														v691 = any(&v690);
																														if v691 {
																															v694 = v653.wrapping_add(1u32);
																															(v652, v653, v654, v655) = (v690, v694, v679, v688);
																															continue 'l154;
																														} else {
																															v658 = v679;
																															break 'b169;
																														}
																													} else {
																														v658 = v654;
																														break 'b169;
																													}
																												} else {
																													v658 = v654;
																													break 'b169;
																												}
																											}
																											v659 = bic_r(v503, v438);
																											(v538, v539) = (v659, v658);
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
																		v540 = any(&v538);
																		if v540 {
																			v697 = fla((cx.fp as u64).wrapping_add(35328), 32);
																			v699 = ((v504 as u64)).wrapping_mul(4u64);
																			v700 = add64(v697, splat64(v699 as u64));
																			v702 = R(core::array::from_fn(|r| vshlq_u32(and_r(v539, splat(1)).0[r], vdupq_n_s32((((v485 as u32) % 32) as i32)))));
																			v703 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v699 as u64))) as *const u8, iota(0), 32);
																			{ let i = words1(iota(0)); stj_u32(v538, orr_r(v703, v702), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v699 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
																			v527 = v539;
																			break 'b99;
																		} else {
																			v527 = v539;
																			break 'b99;
																		}
																	} else {
																		v527 = v505;
																		break 'b99;
																	}
																}
																v528 = bic_r(v503, v438);
																v529 = any(&v528);
																if v529 {
																	v708 = v504.wrapping_add(1u32);
																	if v529 {
																		if ((v708 < 8u32)) {
																			(v503, v504, v505) = (v528, v708, v527);
																			continue 'l74;
																		} else {
																			v509 = v527;
																			break 'b75;
																		}
																	} else {
																		v509 = v527;
																		break 'b75;
																	}
																} else {
																	v509 = v527;
																	break 'b75;
																}
															}
														}
													} else {
														v509 = v486;
														break 'b75;
													}
												}
												v510 = bic_r(v495, v438);
												v511 = any(&v510);
												if v511 {
													v716 = v485.wrapping_add(1u32);
													(v484, v485, v486) = (v510, v716, v509);
													continue 'l53;
												} else {
													v489 = v509;
													break 'b66;
												}
											} else {
												v489 = v486;
												break 'b66;
											}
										} else {
											v489 = v486;
											break 'b66;
										}
									}
									'b78: {
										v490 = bic_r(v472, v438);
										v491 = any(&v490);
										if v491 {
											if v491 {
												v740 = (words1(and_r(bsl_r(v490, splat(if ((v451.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v490) & 15] as i32);
												if ((v740 != 0)) {
													v721 = 0u32;
													'l93: loop {
														v723 = v451.wrapping_add(v721).wrapping_mul(v62);
														v725 = add_r(add_r(splat(v723 as u32), v221), v431);
														v728 = add64(splat64(v11 as u64), mul64(cat_w(v725, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v729 = fla((cx.fp as u64).wrapping_add(35328), 32);
														v731 = ((v721 as u64)).wrapping_mul(4u64);
														v733 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v731 as u64))) as *const u8, iota(0), 32);
														{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v733, v725, v490); for r in 0..1 { scatter_u32((0u64.wrapping_add((v11 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
														if v491 {
															v746 = v721.wrapping_add(1u32);
															if v491 {
																'b129: {
																	v749 = (v746 < 8u32);
																	if v749 {
																		v754 = bsl_r(v490, splat(if ((v451.wrapping_add(v746) < v60)) { u32::MAX } else { 0 }), splat(if v749 { u32::MAX } else { 0 }));
																		v757 = v754;
																		break 'b129;
																	} else {
																		v757 = splat(if v749 { u32::MAX } else { 0 });
																		break 'b129;
																	}
																}
																v759 = (words1(and_r(v757, splat(1)))[first(&v490) & 15] as i32);
																if ((v759 != 0)) {
																	v721 = v746;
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
									v460 = any(&v472);
									if v460 {
										v764 = v451.wrapping_add(8u32);
										if v460 {
											if ((v764 < v60)) {
												(v450, v451, v452) = (v472, v764, v489);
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_leaves_f(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v23: u32;
	let mut v27: R<1>;
	let mut v43: u64;
	let mut v56: bool;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v93: R<1>;
	let mut v94: u64;
	let mut v95: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v123: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v83: u32;
	let mut v88: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v168: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: u32;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v1114: u64;
	let mut v1115: u64;
	let mut v1117: u32;
	let mut v1119: u64;
	let mut v1120: R<1>;
	let mut v1124: R<2>;
	let mut v1126: u64;
	let mut v1130: R<2>;
	let mut v1132: R<2>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1139: R<1>;
	let mut v1141: R<1>;
	let mut v1142: R<1>;
	let mut v1143: bool;
	let mut v185: u64;
	let mut v186: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v193: R<1>;
	let mut v194: u64;
	let mut v772: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: bool;
	let mut v195: R<1>;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v198: R<2>;
	let mut v202: R<2>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v207: R<2>;
	let mut v209: u64;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v228: u64;
	let mut v230: u32;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v791: R<1>;
	let mut v792: u32;
	let mut v793: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v238: u64;
	let mut v239: u64;
	let mut v241: u32;
	let mut v244: R<2>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v794: bool;
	let mut v443: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v250: R<1>;
	let mut v803: R<1>;
	let mut v804: u32;
	let mut v253: R<2>;
	let mut v255: bool;
	let mut v805: R<2>;
	let mut v807: u64;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v813: R<1>;
	let mut v825: R<1>;
	let mut v826: u32;
	let mut v827: R<1>;
	let mut v450: R<1>;
	let mut v451: u32;
	let mut v452: R<1>;
	let mut v257: u64;
	let mut v259: u32;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v817: u32;
	let mut v828: bool;
	let mut v453: bool;
	let mut v267: u64;
	let mut v268: u64;
	let mut v270: u32;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: bool;
	let mut v830: R<1>;
	let mut v462: R<1>;
	let mut v463: u32;
	let mut v279: R<1>;
	let mut v840: R<1>;
	let mut v841: R<2>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v464: R<2>;
	let mut v466: u64;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v472: R<1>;
	let mut v484: R<1>;
	let mut v485: u32;
	let mut v486: R<1>;
	let mut v282: R<2>;
	let mut v284: bool;
	let mut v844: R<1>;
	let mut v845: u32;
	let mut v846: R<1>;
	let mut v850: R<1>;
	let mut v476: u32;
	let mut v487: bool;
	let mut v286: u64;
	let mut v288: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v847: u32;
	let mut v851: R<1>;
	let mut v852: bool;
	let mut v1081: i32;
	let mut v801: bool;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v489: R<1>;
	let mut v296: u64;
	let mut v297: u64;
	let mut v299: u32;
	let mut v302: R<2>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v307: R<2>;
	let mut v857: bool;
	let mut v1057: u32;
	let mut v1062: u32;
	let mut v1105: u32;
	let mut v499: R<1>;
	let mut v500: R<2>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v308: R<1>;
	let mut v862: u32;
	let mut v863: u32;
	let mut v864: u32;
	let mut v868: R<1>;
	let mut v1064: u32;
	let mut v1066: R<1>;
	let mut v1069: R<2>;
	let mut v1070: R<2>;
	let mut v1072: u64;
	let mut v1074: R<1>;
	let mut v503: R<1>;
	let mut v504: u32;
	let mut v505: R<1>;
	let mut v509: R<1>;
	let mut v311: R<2>;
	let mut v313: bool;
	let mut v872: R<1>;
	let mut v875: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v1087: u32;
	let mut v506: u32;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v740: i32;
	let mut v460: bool;
	let mut v315: u64;
	let mut v317: u32;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v881: bool;
	let mut v884: R<1>;
	let mut v887: R<1>;
	let mut v1049: u32;
	let mut v1090: bool;
	let mut v516: bool;
	let mut v716: u32;
	let mut v721: u32;
	let mut v764: u32;
	let mut v325: u64;
	let mut v326: u64;
	let mut v328: u32;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v1038: R<2>;
	let mut v1040: u64;
	let mut v1041: R<2>;
	let mut v1043: R<1>;
	let mut v1044: R<1>;
	let mut v891: u32;
	let mut v892: u32;
	let mut v893: R<2>;
	let mut v894: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v905: R<1>;
	let mut v1095: R<1>;
	let mut v1098: R<1>;
	let mut v521: u32;
	let mut v522: u32;
	let mut v523: u32;
	let mut v527: R<1>;
	let mut v723: u32;
	let mut v725: R<1>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v731: u64;
	let mut v733: R<1>;
	let mut v337: R<1>;
	let mut v909: R<1>;
	let mut v911: R<1>;
	let mut v1100: i32;
	let mut v531: R<1>;
	let mut v534: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v746: u32;
	let mut v340: R<2>;
	let mut v342: bool;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v540: bool;
	let mut v543: R<1>;
	let mut v546: R<1>;
	let mut v708: u32;
	let mut v749: bool;
	let mut v344: u64;
	let mut v346: u32;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v925: bool;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v697: R<2>;
	let mut v699: u64;
	let mut v700: R<2>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v550: u32;
	let mut v551: u32;
	let mut v552: R<2>;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v564: R<1>;
	let mut v754: R<1>;
	let mut v757: R<1>;
	let mut v354: u64;
	let mut v355: u64;
	let mut v357: u32;
	let mut v360: R<2>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: bool;
	let mut v927: R<1>;
	let mut v961: bool;
	let mut v987: R<1>;
	let mut v989: R<1>;
	let mut v991: R<1>;
	let mut v993: R<1>;
	let mut v994: u32;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v568: R<1>;
	let mut v570: R<1>;
	let mut v759: i32;
	let mut v366: R<1>;
	let mut v936: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: bool;
	let mut v928: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: bool;
	let mut v963: R<1>;
	let mut v997: bool;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v369: R<2>;
	let mut v371: bool;
	let mut v948: R<1>;
	let mut v972: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v981: bool;
	let mut v964: R<1>;
	let mut v1003: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: bool;
	let mut v999: R<1>;
	let mut v584: bool;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v373: u64;
	let mut v375: u32;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v984: R<1>;
	let mut v1011: R<2>;
	let mut v1014: R<2>;
	let mut v1015: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: bool;
	let mut v1000: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v586: R<1>;
	let mut v620: bool;
	let mut v646: R<1>;
	let mut v648: R<1>;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v653: u32;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v383: u64;
	let mut v384: u64;
	let mut v386: u32;
	let mut v389: R<2>;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v394: R<2>;
	let mut v1035: u32;
	let mut v595: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v587: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v622: R<1>;
	let mut v656: bool;
	let mut v395: R<1>;
	let mut v607: R<1>;
	let mut v631: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v623: R<1>;
	let mut v662: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v658: R<1>;
	let mut v398: R<2>;
	let mut v400: bool;
	let mut v643: R<1>;
	let mut v670: R<2>;
	let mut v673: R<2>;
	let mut v674: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: bool;
	let mut v659: R<1>;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v694: u32;
	let mut v412: u64;
	let mut v413: u64;
	let mut v415: u32;
	let mut v418: R<2>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v423: R<2>;
	let mut v424: R<1>;
	let mut v427: R<2>;
	let mut v429: R<2>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v27 = R([vdupq_n_u32(0); 1]);
		v43 = 0u64;
		v56 = false;
		v58 = (((v12.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v12.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v12.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v22 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v22.wrapping_add((((v23 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v22.wrapping_add((((v23.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v22.wrapping_add((((v23.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v95 = (cx.fp as u64).wrapping_add(44544);
	(((v95.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v13);
	(((v95.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v14);
	(((v95.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v15);
	(((v95.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v95.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v95.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v95.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v95.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v95.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v21);
	v114 = (cx.fp as u64).wrapping_add(16896);
	core::ptr::copy((v95 as u64) as *const u8, (v114 as u64) as *mut u8, 72);
	v116 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v114 as u64) as *const u8, (v116 as u64) as *mut u8, 72);
	v118 = (cx.fp as u64).wrapping_add(42752);
	core::ptr::copy((v116 as u64) as *const u8, (v118 as u64) as *mut u8, 72);
	v120 = (cx.fp as u64).wrapping_add(42824);
	v123 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v120 as u64)) as *mut u64).write_unaligned(v9.wrapping_add(((((v123 & ((!63u64)))) as u64))));
	v129 = (cx.fp as u64).wrapping_add(45568);
	core::ptr::copy((v118 as u64) as *const u8, (v129 as u64) as *mut u8, 80);
	v131 = (cx.fp as u64).wrapping_add(14336);
	core::ptr::copy((v129 as u64) as *const u8, (v131 as u64) as *mut u8, 80);
	core::ptr::copy((v131 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return;
	} else {
		(v138, v139, v140) = (v8, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v141 = any(&v138);
				if v141 {
					v162 = cgt_r(sub_r(v139, v140), splat(1u32 as u32));
					v163 = and_r(v138, v162);
					v164 = any(&v163);
					if v164 {
						v168 = R(core::array::from_fn(|r| vshlq_u32(add_r(v140, v139).0[r], vdupq_n_s32(-1))));
						v173 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v163, v168), 136);
						v174 = R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-5))));
						v178 = cle_r(add_r(v174, mul_r(splat(2u32 as u32), v168)), v93);
						v179 = and_r(v163, v178);
						v180 = bic_r(v163, v178);
						v181 = bsl_r(v179, v168, v140);
						v182 = bsl_r(v180, v168, v139);
						(v138, v139, v140) = (v163, v182, v181);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v145 = add64(splat64(v9 as u64), mul64(cat_w(v140, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
			v146 = fla((cx.fp as u64).wrapping_add(24320), 152);
			v147 = fla((cx.fp as u64).wrapping_add(44544), 152);
			v149 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(124u64)) as *const u8, v140, 136);
			v150 = v94.wrapping_add(64u64);
			v151 = (((v150 as u64)) as *const u64).read_unaligned();
			v153 = (((v151.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v155 = ceq_r(splat(v153 as u32), v149);
			v156 = any(&v155);
			v157 = bic_r(v8, v155);
			v158 = any(&v157);
			if v158 {
				'b24: {
					if v156 {
						v185 = (((v94 as u64)) as *const u64).read_unaligned();
						v186 = (((v150 as u64)) as *const u64).read_unaligned();
						v188 = (((v186.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v190 = v185.wrapping_sub(((v188 as u64)));
						(v193, v194) = (v155, v190);
						break 'b24;
					} else {
						(v193, v194) = (v27, v43);
						break 'b24;
					}
				}
				'b31: {
					v195 = bic_r(v8, v193);
					if ((v153 == 0u32)) {
						v198 = bsl_w(v195, splat64(0u64 as u64), splat64(v194 as u64));
						v202 = v198;
						break 'b31;
					} else {
						v200 = any(&v195);
						if v200 {
							'b43: {
								v228 = (((v150 as u64)) as *const u64).read_unaligned();
								v230 = (((v228.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v232 = ceq_r(splat(v230 as u32), v149);
								v233 = and_r(v195, v232);
								v234 = any(&v233);
								if v234 {
									v238 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
									v239 = (((v150 as u64)) as *const u64).read_unaligned();
									v241 = (((v239.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v244 = bsl_w(v233, splat64(v238.wrapping_sub(((v241 as u64))) as u64), splat64(v194 as u64));
									v245 = orr_r(v193, v233);
									(v248, v249) = (v245, v244);
									break 'b43;
								} else {
									(v248, v249) = (v193, splat64(v194 as u64));
									break 'b43;
								}
							}
							v250 = bic_r(v195, v248);
							if ((v230 == 0u32)) {
								v253 = bsl_w(v250, splat64(0u64 as u64), v249);
								v202 = v253;
								break 'b31;
							} else {
								v255 = any(&v250);
								if v255 {
									'b68: {
										v257 = (((v150 as u64)) as *const u64).read_unaligned();
										v259 = (((v257.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v261 = ceq_r(splat(v259 as u32), v149);
										v262 = and_r(v250, v261);
										v263 = any(&v262);
										if v263 {
											v267 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
											v268 = (((v150 as u64)) as *const u64).read_unaligned();
											v270 = (((v268.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
											v273 = bsl_w(v262, splat64(v267.wrapping_sub(((v270 as u64))) as u64), v249);
											v274 = orr_r(v248, v262);
											(v277, v278) = (v274, v273);
											break 'b68;
										} else {
											(v277, v278) = (v248, v249);
											break 'b68;
										}
									}
									v279 = bic_r(v250, v277);
									if ((v259 == 0u32)) {
										v282 = bsl_w(v279, splat64(0u64 as u64), v278);
										v202 = v282;
										break 'b31;
									} else {
										v284 = any(&v279);
										if v284 {
											'b111: {
												v286 = (((v150 as u64)) as *const u64).read_unaligned();
												v288 = (((v286.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
												v290 = ceq_r(splat(v288 as u32), v149);
												v291 = and_r(v279, v290);
												v292 = any(&v291);
												if v292 {
													v296 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
													v297 = (((v150 as u64)) as *const u64).read_unaligned();
													v299 = (((v297.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v302 = bsl_w(v291, splat64(v296.wrapping_sub(((v299 as u64))) as u64), v278);
													v303 = orr_r(v277, v291);
													(v306, v307) = (v303, v302);
													break 'b111;
												} else {
													(v306, v307) = (v277, v278);
													break 'b111;
												}
											}
											v308 = bic_r(v279, v306);
											if ((v288 == 0u32)) {
												v311 = bsl_w(v308, splat64(0u64 as u64), v307);
												v202 = v311;
												break 'b31;
											} else {
												v313 = any(&v308);
												if v313 {
													'b167: {
														v315 = (((v150 as u64)) as *const u64).read_unaligned();
														v317 = (((v315.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
														v319 = ceq_r(splat(v317 as u32), v149);
														v320 = and_r(v308, v319);
														v321 = any(&v320);
														if v321 {
															v325 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
															v326 = (((v150 as u64)) as *const u64).read_unaligned();
															v328 = (((v326.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
															v331 = bsl_w(v320, splat64(v325.wrapping_sub(((v328 as u64))) as u64), v307);
															v332 = orr_r(v306, v320);
															(v335, v336) = (v332, v331);
															break 'b167;
														} else {
															(v335, v336) = (v306, v307);
															break 'b167;
														}
													}
													v337 = bic_r(v308, v335);
													if ((v317 == 0u32)) {
														v340 = bsl_w(v337, splat64(0u64 as u64), v336);
														v202 = v340;
														break 'b31;
													} else {
														v342 = any(&v337);
														if v342 {
															'b218: {
																v344 = (((v150 as u64)) as *const u64).read_unaligned();
																v346 = (((v344.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																v348 = ceq_r(splat(v346 as u32), v149);
																v349 = and_r(v337, v348);
																v350 = any(&v349);
																if v350 {
																	v354 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																	v355 = (((v150 as u64)) as *const u64).read_unaligned();
																	v357 = (((v355.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																	v360 = bsl_w(v349, splat64(v354.wrapping_sub(((v357 as u64))) as u64), v336);
																	v361 = orr_r(v335, v349);
																	(v364, v365) = (v361, v360);
																	break 'b218;
																} else {
																	(v364, v365) = (v335, v336);
																	break 'b218;
																}
															}
															v366 = bic_r(v337, v364);
															if ((v346 == 0u32)) {
																v369 = bsl_w(v366, splat64(0u64 as u64), v365);
																v202 = v369;
																break 'b31;
															} else {
																v371 = any(&v366);
																if v371 {
																	'b263: {
																		v373 = (((v150 as u64)) as *const u64).read_unaligned();
																		v375 = (((v373.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v377 = ceq_r(splat(v375 as u32), v149);
																		v378 = and_r(v366, v377);
																		v379 = any(&v378);
																		if v379 {
																			v383 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																			v384 = (((v150 as u64)) as *const u64).read_unaligned();
																			v386 = (((v384.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																			v389 = bsl_w(v378, splat64(v383.wrapping_sub(((v386 as u64))) as u64), v365);
																			v390 = orr_r(v364, v378);
																			(v393, v394) = (v390, v389);
																			break 'b263;
																		} else {
																			(v393, v394) = (v364, v365);
																			break 'b263;
																		}
																	}
																	v395 = bic_r(v366, v393);
																	if ((v375 == 0u32)) {
																		v398 = bsl_w(v395, splat64(0u64 as u64), v394);
																		v202 = v398;
																		break 'b31;
																	} else {
																		v400 = any(&v395);
																		if v400 {
																			'b284: {
																				v402 = (((v150 as u64)) as *const u64).read_unaligned();
																				v404 = (((v402.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																				v406 = ceq_r(splat(v404 as u32), v149);
																				v407 = and_r(v395, v406);
																				v408 = any(&v407);
																				if v408 {
																					v412 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																					v413 = (((v150 as u64)) as *const u64).read_unaligned();
																					v415 = (((v413.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																					v418 = bsl_w(v407, splat64(v412.wrapping_sub(((v415 as u64))) as u64), v394);
																					v419 = orr_r(v393, v407);
																					(v422, v423) = (v419, v418);
																					break 'b284;
																				} else {
																					(v422, v423) = (v393, v394);
																					break 'b284;
																				}
																			}
																			v424 = bic_r(v395, v422);
																			if ((v404 == 0u32)) {
																				v427 = bsl_w(v424, splat64(0u64 as u64), v423);
																				v202 = v427;
																				break 'b31;
																			} else {
																				v429 = bsl_w(v424, splat64(0u64 as u64), v423);
																				v202 = v429;
																				break 'b31;
																			}
																		} else {
																			v202 = v394;
																			break 'b31;
																		}
																	}
																} else {
																	v202 = v365;
																	break 'b31;
																}
															}
														} else {
															v202 = v336;
															break 'b31;
														}
													}
												} else {
													v202 = v307;
													break 'b31;
												}
											}
										} else {
											v202 = v278;
											break 'b31;
										}
									}
								} else {
									v202 = v249;
									break 'b31;
								}
							}
						} else {
							v202 = splat64(v194 as u64);
							break 'b31;
						}
					}
				}
				v203 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, v140, 136);
				{ let i = words1(iota(0)); stjf_u64(add64(v202, cat_w(v203, R([vdupq_n_u32(0); 1]))), |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v207 = fla((cx.fp as u64).wrapping_add(44552), 152);
				v209 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				{ let i = words1(iota(0)); stjf_u64(splat64(v209 as u64), |j| (((cx.fp as u64).wrapping_add(44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v140, 136), &v8, 136);
				v213 = fla((cx.fp as u64).wrapping_add(49664), 152);
				cpyb((cx.fp as u64).wrapping_add(49664), (cx.fp as u64).wrapping_add(44544), &v8, 152);
				v215 = fla((cx.fp as u64).wrapping_add(29184), 152);
				cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(49664), &v8, 152);
				cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(29184), &v8, 152);
				v219 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, v140, 136);
				v220 = R(core::array::from_fn(|r| vshlq_u32(v219.0[r], vdupq_n_s32(-5))));
				v222 = add_r(v220, mul_r(splat(2u32 as u32), v140));
				v224 = clt_r(v93, v222);
				v225 = bic_r(v8, v224);
				v226 = any(&v225);
				if v226 {
					v431 = sub_r(v93, v222);
					v433 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v225, v140), 136);
					v434 = mul_r(v431, splat(32u32 as u32));
					v436 = cge_r(v434, v433);
					v437 = and_r(v225, v436);
					v438 = orr_r(v224, v437);
					v439 = bic_r(v225, v438);
					v440 = any(&v439);
					if v440 {
						v443 = sub_r(v433, v434);
						v445 = clt_r(splat(32u32 as u32), v443);
						v446 = bic_r(v439, v445);
						v447 = bsl_r(v446, v443, splat(32u32 as u32));
						if v440 {
							if ((0u32 < v60)) {
								(v450, v451, v452) = (v439, 0u32, splat(if v56 { u32::MAX } else { 0 }));
								'l59: loop {
									'b75: {
										v453 = any(&v450);
										if v453 {
											(v462, v463) = (v450, 0u32);
											'l74: loop {
												v464 = fla((cx.fp as u64).wrapping_add(35328), 32);
												v466 = ((v463 as u64)).wrapping_mul(4u64);
												{ let i = words1(iota(0)); stj_u32(v462, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v466 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												v469 = bic_r(v462, v438);
												v470 = any(&v469);
												if v470 {
													v476 = v463.wrapping_add(1u32);
													if v470 {
														if ((v476 < 8u32)) {
															(v462, v463) = (v469, v476);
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
									v472 = bic_r(v450, v438);
									(v484, v485, v486) = (v472, 0u32, v452);
									'l84: loop {
										'b110: {
											v487 = any(&v484);
											if v487 {
												v494 = clt_r(splat(v485 as u32), v447);
												v495 = and_r(v484, v494);
												v496 = any(&v495);
												if v496 {
													'b131: {
														v499 = add_r(v434, splat(v485 as u32));
														v500 = b9_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v495, v146, v499);
														if v496 {
															(v503, v504, v505) = (v495, 0u32, v486);
															'l130: loop {
																v506 = v451.wrapping_add(v504);
																if ((v506 >= v60)) {
																	v509 = v505;
																	break 'b131;
																} else {
																	'b175: {
																		v516 = any(&v503);
																		if v516 {
																			'b186: {
																				v521 = (((v10.wrapping_add((((v506 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v522 = (v521 & 255u32);
																				v523 = v521.wrapping_shr(8u32 as u32);
																				if ((v522 == 1u32)) {
																					v531 = lda_u16(v500, v503);
																					v534 = bsl_r(v503, ceq_r(v531, splat(v523 as u32)), v505);
																					(v538, v539) = (v503, v534);
																					break 'b186;
																				} else {
																					if ((v522 == 2u32)) {
																						v543 = lda_u16(add64(v500, splat64(2u64 as u64)), v503);
																						v546 = bsl_r(v503, ceq_r(v543, splat(v523 as u32)), v505);
																						(v538, v539) = (v503, v546);
																						break 'b186;
																					} else {
																						if ((v522 == 3u32)) {
																							v550 = (v523 & 255u32);
																							v551 = v523.wrapping_shr(8u32 as u32);
																							v552 = add64(v500, splat64(4u64 as u64));
																							v553 = lda_u8(v552, v503);
																							v556 = ceq_r(and_r(v553, splat(v550 as u32)), splat(v550 as u32));
																							v557 = v556;
																							v558 = and_r(v503, v557);
																							v559 = lda_u8(v552, v558);
																							v564 = bsl_r(v503, and_r(v556, ceq_r(and_r(v559, splat(v551 as u32)), splat(0u32 as u32))), v505);
																							(v538, v539) = (v503, v564);
																							break 'b186;
																						} else {
																							if ((v522 == 18u32)) {
																								v568 = b1_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																								v570 = bsl_r(v503, cne_r(v568, splat(4294967295u32 as u32)), v505);
																								(v538, v539) = (v503, v570);
																								break 'b186;
																							} else {
																								if ((v522 == 22u32)) {
																									v574 = bsl_r(v503, splat(if false { u32::MAX } else { 0 }), v505);
																									v575 = b10_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																									v576 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499, v575);
																									(v580, v581, v582, v583) = (v503, v576, v574, v27);
																									'l238: loop {
																										'b259: {
																											v584 = any(&v580);
																											if v584 {
																												v590 = cne_r(v581, splat(4294967295u32 as u32));
																												v591 = and_r(v580, v590);
																												v592 = any(&v591);
																												if v592 {
																													v595 = b11_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v591, v146, v581);
																													v598 = cne_r(and_r(v595, splat(1u32 as u32)), splat(0u32 as u32));
																													v599 = and_r(v591, v598);
																													v600 = bsl_r(v599, splat(if true { u32::MAX } else { 0 }), v582);
																													v601 = orr_r(v583, v599);
																													v602 = bic_r(v591, v601);
																													v603 = bic_r(v602, v438);
																													v604 = any(&v603);
																													if v604 {
																														v607 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v603, v146, v581, v575);
																														(v580, v581, v582, v583) = (v603, v607, v600, v601);
																														continue 'l238;
																													} else {
																														v586 = v600;
																														break 'b259;
																													}
																												} else {
																													v586 = v582;
																													break 'b259;
																												}
																											} else {
																												v586 = v582;
																												break 'b259;
																											}
																										}
																										v587 = bic_r(v503, v438);
																										(v538, v539) = (v587, v586);
																										break 'b186;
																									}
																								} else {
																									if ((v522 == 21u32)) {
																										v610 = bsl_r(v503, splat(if false { u32::MAX } else { 0 }), v505);
																										v611 = b3_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																										v612 = b4_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																										(v616, v617, v618, v619) = (v503, v612, v610, v27);
																										'l250: loop {
																											'b268: {
																												v620 = any(&v616);
																												if v620 {
																													v626 = cne_r(v617, splat(4294967295u32 as u32));
																													v627 = and_r(v616, v626);
																													v628 = any(&v627);
																													if v628 {
																														v631 = b11_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v627, v146, v617);
																														v634 = cne_r(and_r(v631, splat(1u32 as u32)), splat(0u32 as u32));
																														v635 = and_r(v627, v634);
																														v636 = bsl_r(v635, splat(if true { u32::MAX } else { 0 }), v618);
																														v637 = orr_r(v619, v635);
																														v638 = bic_r(v627, v637);
																														v639 = bic_r(v638, v438);
																														v640 = any(&v639);
																														if v640 {
																															v643 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v639, v146, v617, v611);
																															(v616, v617, v618, v619) = (v639, v643, v636, v637);
																															continue 'l250;
																														} else {
																															v622 = v636;
																															break 'b268;
																														}
																													} else {
																														v622 = v618;
																														break 'b268;
																													}
																												} else {
																													v622 = v618;
																													break 'b268;
																												}
																											}
																											v623 = bic_r(v503, v438);
																											(v538, v539) = (v623, v622);
																											break 'b186;
																										}
																									} else {
																										if ((v522 == 19u32)) {
																											v646 = b5_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																											v648 = bsl_r(v503, cgt_r(v646, splat(1u32 as u32)), v505);
																											(v538, v539) = (v503, v648);
																											break 'b186;
																										} else {
																											v650 = bsl_r(v503, splat(if false { u32::MAX } else { 0 }), v505);
																											(v652, v653, v654, v655) = (v503, 0u32, v650, v27);
																											'l262: loop {
																												'b277: {
																													v656 = any(&v652);
																													if v656 {
																														v662 = lda_u8(add64(v500, splat64(5u64 as u64)), v652);
																														v665 = clt_r(splat(v653 as u32), v662);
																														v666 = and_r(v652, v665);
																														v667 = any(&v666);
																														if v667 {
																															v670 = add64(v500, splat64(8u64 as u64));
																															v673 = add64(v670, splat64((((v653 as u64)).wrapping_mul(2u64)) as u64));
																															v674 = lda_u16(v673, v666);
																															v677 = ceq_r(v674, splat(v523 as u32));
																															v678 = and_r(v666, v677);
																															v679 = bsl_r(v678, splat(if true { u32::MAX } else { 0 }), v654);
																															v680 = orr_r(v655, v678);
																															v681 = bic_r(v666, v680);
																															v682 = bic_r(v681, v438);
																															v683 = lda_u16(v673, v682);
																															v686 = cgt_r(v683, splat(v523 as u32));
																															v687 = and_r(v682, v686);
																															v688 = orr_r(v680, v687);
																															v689 = bic_r(v666, v688);
																															v690 = bic_r(v689, v438);
																															v691 = any(&v690);
																															if v691 {
																																v694 = v653.wrapping_add(1u32);
																																(v652, v653, v654, v655) = (v690, v694, v679, v688);
																																continue 'l262;
																															} else {
																																v658 = v679;
																																break 'b277;
																															}
																														} else {
																															v658 = v654;
																															break 'b277;
																														}
																													} else {
																														v658 = v654;
																														break 'b277;
																													}
																												}
																												v659 = bic_r(v503, v438);
																												(v538, v539) = (v659, v658);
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
																			v540 = any(&v538);
																			if v540 {
																				v697 = fla((cx.fp as u64).wrapping_add(35328), 32);
																				v699 = ((v504 as u64)).wrapping_mul(4u64);
																				v700 = add64(v697, splat64(v699 as u64));
																				v702 = R(core::array::from_fn(|r| vshlq_u32(and_r(v539, splat(1)).0[r], vdupq_n_s32((((v485 as u32) % 32) as i32)))));
																				v703 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v699 as u64))) as *const u8, iota(0), 32);
																				{ let i = words1(iota(0)); stj_u32(v538, orr_r(v703, v702), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v699 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
																				v527 = v539;
																				break 'b175;
																			} else {
																				v527 = v539;
																				break 'b175;
																			}
																		} else {
																			v527 = v505;
																			break 'b175;
																		}
																	}
																	v528 = bic_r(v503, v438);
																	v529 = any(&v528);
																	if v529 {
																		v708 = v504.wrapping_add(1u32);
																		if v529 {
																			if ((v708 < 8u32)) {
																				(v503, v504, v505) = (v528, v708, v527);
																				continue 'l130;
																			} else {
																				v509 = v527;
																				break 'b131;
																			}
																		} else {
																			v509 = v527;
																			break 'b131;
																		}
																	} else {
																		v509 = v527;
																		break 'b131;
																	}
																}
															}
														} else {
															v509 = v486;
															break 'b131;
														}
													}
													v510 = bic_r(v495, v438);
													v511 = any(&v510);
													if v511 {
														v716 = v485.wrapping_add(1u32);
														(v484, v485, v486) = (v510, v716, v509);
														continue 'l84;
													} else {
														v489 = v509;
														break 'b110;
													}
												} else {
													v489 = v486;
													break 'b110;
												}
											} else {
												v489 = v486;
												break 'b110;
											}
										}
										'b134: {
											v490 = bic_r(v472, v438);
											v491 = any(&v490);
											if v491 {
												if v491 {
													v740 = (words1(and_r(bsl_r(v490, splat(if ((v451.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v490) & 15] as i32);
													if ((v740 != 0)) {
														v721 = 0u32;
														'l164: loop {
															v723 = v451.wrapping_add(v721).wrapping_mul(v62);
															v725 = add_r(add_r(splat(v723 as u32), v222), v431);
															v728 = add64(splat64(v11 as u64), mul64(cat_w(v725, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v729 = fla((cx.fp as u64).wrapping_add(35328), 32);
															v731 = ((v721 as u64)).wrapping_mul(4u64);
															v733 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v731 as u64))) as *const u8, iota(0), 32);
															{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v733, v725, v490); for r in 0..1 { scatter_u32((0u64.wrapping_add((v11 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
															if v491 {
																v746 = v721.wrapping_add(1u32);
																if v491 {
																	'b217: {
																		v749 = (v746 < 8u32);
																		if v749 {
																			v754 = bsl_r(v490, splat(if ((v451.wrapping_add(v746) < v60)) { u32::MAX } else { 0 }), splat(if v749 { u32::MAX } else { 0 }));
																			v757 = v754;
																			break 'b217;
																		} else {
																			v757 = splat(if v749 { u32::MAX } else { 0 });
																			break 'b217;
																		}
																	}
																	v759 = (words1(and_r(v757, splat(1)))[first(&v490) & 15] as i32);
																	if ((v759 != 0)) {
																		v721 = v746;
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
										v460 = any(&v472);
										if v460 {
											v764 = v451.wrapping_add(8u32);
											if v460 {
												if ((v764 < v60)) {
													(v450, v451, v452) = (v472, v764, v489);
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
				v1114 = (((v94 as u64)) as *const u64).read_unaligned();
				v1115 = (((v150 as u64)) as *const u64).read_unaligned();
				v1117 = (((v1115.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v1119 = v1114.wrapping_sub(((v1117 as u64)));
				v1120 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, v140, 136);
				{ let i = words1(iota(0)); stjf_u64(add64(splat64(v1119 as u64), cat_w(v1120, R([vdupq_n_u32(0); 1]))), |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v1124 = fla((cx.fp as u64).wrapping_add(44552), 152);
				v1126 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				{ let i = words1(iota(0)); stjf_u64(splat64(v1126 as u64), |j| (((cx.fp as u64).wrapping_add(44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v140, 136), &v8, 136);
				v1130 = fla((cx.fp as u64).wrapping_add(49664), 152);
				cpyb((cx.fp as u64).wrapping_add(49664), (cx.fp as u64).wrapping_add(44544), &v8, 152);
				v1132 = fla((cx.fp as u64).wrapping_add(29184), 152);
				cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(49664), &v8, 152);
				cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(29184), &v8, 152);
				v1136 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, v140, 136);
				v1137 = R(core::array::from_fn(|r| vshlq_u32(v1136.0[r], vdupq_n_s32(-5))));
				v1139 = add_r(v1137, mul_r(splat(2u32 as u32), v140));
				v1141 = clt_r(v93, v1139);
				v1142 = bic_r(v8, v1141);
				v1143 = any(&v1142);
				if v1143 {
					v772 = sub_r(v93, v1139);
					v774 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v1142, v140), 136);
					v775 = mul_r(v772, splat(32u32 as u32));
					v777 = cge_r(v775, v774);
					v778 = and_r(v1142, v777);
					v779 = orr_r(v1141, v778);
					v780 = bic_r(v1142, v779);
					v781 = any(&v780);
					if v781 {
						v784 = sub_r(v774, v775);
						v786 = clt_r(splat(32u32 as u32), v784);
						v787 = bic_r(v780, v786);
						v788 = bsl_r(v787, v784, splat(32u32 as u32));
						if v781 {
							if ((0u32 < v60)) {
								(v791, v792, v793) = (v780, 0u32, splat(if v56 { u32::MAX } else { 0 }));
								'l40: loop {
									'b51: {
										v794 = any(&v791);
										if v794 {
											(v803, v804) = (v791, 0u32);
											'l50: loop {
												v805 = fla((cx.fp as u64).wrapping_add(35328), 32);
												v807 = ((v804 as u64)).wrapping_mul(4u64);
												{ let i = words1(iota(0)); stj_u32(v803, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v807 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												v810 = bic_r(v803, v779);
												v811 = any(&v810);
												if v811 {
													v817 = v804.wrapping_add(1u32);
													if v811 {
														if ((v817 < 8u32)) {
															(v803, v804) = (v810, v817);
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
									v813 = bic_r(v791, v779);
									(v825, v826, v827) = (v813, 0u32, v793);
									'l58: loop {
										'b73: {
											v828 = any(&v825);
											if v828 {
												v835 = clt_r(splat(v826 as u32), v788);
												v836 = and_r(v825, v835);
												v837 = any(&v836);
												if v837 {
													'b88: {
														v840 = add_r(v775, splat(v826 as u32));
														v841 = b9_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v836, v146, v840);
														if v837 {
															(v844, v845, v846) = (v836, 0u32, v827);
															'l87: loop {
																v847 = v792.wrapping_add(v845);
																if ((v847 >= v60)) {
																	v850 = v846;
																	break 'b88;
																} else {
																	'b125: {
																		v857 = any(&v844);
																		if v857 {
																			'b137: {
																				v862 = (((v10.wrapping_add((((v847 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v863 = (v862 & 255u32);
																				v864 = v862.wrapping_shr(8u32 as u32);
																				if ((v863 == 1u32)) {
																					v872 = lda_u16(v841, v844);
																					v875 = bsl_r(v844, ceq_r(v872, splat(v864 as u32)), v846);
																					(v879, v880) = (v844, v875);
																					break 'b137;
																				} else {
																					if ((v863 == 2u32)) {
																						v884 = lda_u16(add64(v841, splat64(2u64 as u64)), v844);
																						v887 = bsl_r(v844, ceq_r(v884, splat(v864 as u32)), v846);
																						(v879, v880) = (v844, v887);
																						break 'b137;
																					} else {
																						if ((v863 == 3u32)) {
																							v891 = (v864 & 255u32);
																							v892 = v864.wrapping_shr(8u32 as u32);
																							v893 = add64(v841, splat64(4u64 as u64));
																							v894 = lda_u8(v893, v844);
																							v897 = ceq_r(and_r(v894, splat(v891 as u32)), splat(v891 as u32));
																							v898 = v897;
																							v899 = and_r(v844, v898);
																							v900 = lda_u8(v893, v899);
																							v905 = bsl_r(v844, and_r(v897, ceq_r(and_r(v900, splat(v892 as u32)), splat(0u32 as u32))), v846);
																							(v879, v880) = (v844, v905);
																							break 'b137;
																						} else {
																							if ((v863 == 18u32)) {
																								v909 = b1_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v844, v146, v840);
																								v911 = bsl_r(v844, cne_r(v909, splat(4294967295u32 as u32)), v846);
																								(v879, v880) = (v844, v911);
																								break 'b137;
																							} else {
																								if ((v863 == 22u32)) {
																									v915 = bsl_r(v844, splat(if false { u32::MAX } else { 0 }), v846);
																									v916 = b10_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v844, v146, v840);
																									v917 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v844, v146, v840, v916);
																									(v921, v922, v923, v924) = (v844, v917, v915, v27);
																									'l195: loop {
																										'b221: {
																											v925 = any(&v921);
																											if v925 {
																												v931 = cne_r(v922, splat(4294967295u32 as u32));
																												v932 = and_r(v921, v931);
																												v933 = any(&v932);
																												if v933 {
																													v936 = b11_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v932, v146, v922);
																													v939 = cne_r(and_r(v936, splat(1u32 as u32)), splat(0u32 as u32));
																													v940 = and_r(v932, v939);
																													v941 = bsl_r(v940, splat(if true { u32::MAX } else { 0 }), v923);
																													v942 = orr_r(v924, v940);
																													v943 = bic_r(v932, v942);
																													v944 = bic_r(v943, v779);
																													v945 = any(&v944);
																													if v945 {
																														v948 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v944, v146, v922, v916);
																														(v921, v922, v923, v924) = (v944, v948, v941, v942);
																														continue 'l195;
																													} else {
																														v927 = v941;
																														break 'b221;
																													}
																												} else {
																													v927 = v923;
																													break 'b221;
																												}
																											} else {
																												v927 = v923;
																												break 'b221;
																											}
																										}
																										v928 = bic_r(v844, v779);
																										(v879, v880) = (v928, v927);
																										break 'b137;
																									}
																								} else {
																									if ((v863 == 21u32)) {
																										v951 = bsl_r(v844, splat(if false { u32::MAX } else { 0 }), v846);
																										v952 = b3_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v844, v146, v840);
																										v953 = b4_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v844, v146, v840);
																										(v957, v958, v959, v960) = (v844, v953, v951, v27);
																										'l210: loop {
																											'b235: {
																												v961 = any(&v957);
																												if v961 {
																													v967 = cne_r(v958, splat(4294967295u32 as u32));
																													v968 = and_r(v957, v967);
																													v969 = any(&v968);
																													if v969 {
																														v972 = b11_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v968, v146, v958);
																														v975 = cne_r(and_r(v972, splat(1u32 as u32)), splat(0u32 as u32));
																														v976 = and_r(v968, v975);
																														v977 = bsl_r(v976, splat(if true { u32::MAX } else { 0 }), v959);
																														v978 = orr_r(v960, v976);
																														v979 = bic_r(v968, v978);
																														v980 = bic_r(v979, v779);
																														v981 = any(&v980);
																														if v981 {
																															v984 = b2_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v980, v146, v958, v952);
																															(v957, v958, v959, v960) = (v980, v984, v977, v978);
																															continue 'l210;
																														} else {
																															v963 = v977;
																															break 'b235;
																														}
																													} else {
																														v963 = v959;
																														break 'b235;
																													}
																												} else {
																													v963 = v959;
																													break 'b235;
																												}
																											}
																											v964 = bic_r(v844, v779);
																											(v879, v880) = (v964, v963);
																											break 'b137;
																										}
																									} else {
																										if ((v863 == 19u32)) {
																											v987 = b5_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v844, v146, v840);
																											v989 = bsl_r(v844, cgt_r(v987, splat(1u32 as u32)), v846);
																											(v879, v880) = (v844, v989);
																											break 'b137;
																										} else {
																											v991 = bsl_r(v844, splat(if false { u32::MAX } else { 0 }), v846);
																											(v993, v994, v995, v996) = (v844, 0u32, v991, v27);
																											'l224: loop {
																												'b247: {
																													v997 = any(&v993);
																													if v997 {
																														v1003 = lda_u8(add64(v841, splat64(5u64 as u64)), v993);
																														v1006 = clt_r(splat(v994 as u32), v1003);
																														v1007 = and_r(v993, v1006);
																														v1008 = any(&v1007);
																														if v1008 {
																															v1011 = add64(v841, splat64(8u64 as u64));
																															v1014 = add64(v1011, splat64((((v994 as u64)).wrapping_mul(2u64)) as u64));
																															v1015 = lda_u16(v1014, v1007);
																															v1018 = ceq_r(v1015, splat(v864 as u32));
																															v1019 = and_r(v1007, v1018);
																															v1020 = bsl_r(v1019, splat(if true { u32::MAX } else { 0 }), v995);
																															v1021 = orr_r(v996, v1019);
																															v1022 = bic_r(v1007, v1021);
																															v1023 = bic_r(v1022, v779);
																															v1024 = lda_u16(v1014, v1023);
																															v1027 = cgt_r(v1024, splat(v864 as u32));
																															v1028 = and_r(v1023, v1027);
																															v1029 = orr_r(v1021, v1028);
																															v1030 = bic_r(v1007, v1029);
																															v1031 = bic_r(v1030, v779);
																															v1032 = any(&v1031);
																															if v1032 {
																																v1035 = v994.wrapping_add(1u32);
																																(v993, v994, v995, v996) = (v1031, v1035, v1020, v1029);
																																continue 'l224;
																															} else {
																																v999 = v1020;
																																break 'b247;
																															}
																														} else {
																															v999 = v995;
																															break 'b247;
																														}
																													} else {
																														v999 = v995;
																														break 'b247;
																													}
																												}
																												v1000 = bic_r(v844, v779);
																												(v879, v880) = (v1000, v999);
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
																			v881 = any(&v879);
																			if v881 {
																				v1038 = fla((cx.fp as u64).wrapping_add(35328), 32);
																				v1040 = ((v845 as u64)).wrapping_mul(4u64);
																				v1041 = add64(v1038, splat64(v1040 as u64));
																				v1043 = R(core::array::from_fn(|r| vshlq_u32(and_r(v880, splat(1)).0[r], vdupq_n_s32((((v826 as u32) % 32) as i32)))));
																				v1044 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v1040 as u64))) as *const u8, iota(0), 32);
																				{ let i = words1(iota(0)); stj_u32(v879, orr_r(v1044, v1043), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v1040 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
																				v868 = v880;
																				break 'b125;
																			} else {
																				v868 = v880;
																				break 'b125;
																			}
																		} else {
																			v868 = v846;
																			break 'b125;
																		}
																	}
																	v869 = bic_r(v844, v779);
																	v870 = any(&v869);
																	if v870 {
																		v1049 = v845.wrapping_add(1u32);
																		if v870 {
																			if ((v1049 < 8u32)) {
																				(v844, v845, v846) = (v869, v1049, v868);
																				continue 'l87;
																			} else {
																				v850 = v868;
																				break 'b88;
																			}
																		} else {
																			v850 = v868;
																			break 'b88;
																		}
																	} else {
																		v850 = v868;
																		break 'b88;
																	}
																}
															}
														} else {
															v850 = v827;
															break 'b88;
														}
													}
													v851 = bic_r(v836, v779);
													v852 = any(&v851);
													if v852 {
														v1057 = v826.wrapping_add(1u32);
														(v825, v826, v827) = (v851, v1057, v850);
														continue 'l58;
													} else {
														v830 = v850;
														break 'b73;
													}
												} else {
													v830 = v827;
													break 'b73;
												}
											} else {
												v830 = v827;
												break 'b73;
											}
										}
										'b91: {
											v831 = bic_r(v813, v779);
											v832 = any(&v831);
											if v832 {
												if v832 {
													v1081 = (words1(and_r(bsl_r(v831, splat(if ((v792.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v831) & 15] as i32);
													if ((v1081 != 0)) {
														v1062 = 0u32;
														'l114: loop {
															v1064 = v792.wrapping_add(v1062).wrapping_mul(v62);
															v1066 = add_r(add_r(splat(v1064 as u32), v1139), v772);
															v1069 = add64(splat64(v11 as u64), mul64(cat_w(v1066, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v1070 = fla((cx.fp as u64).wrapping_add(35328), 32);
															v1072 = ((v1062 as u64)).wrapping_mul(4u64);
															v1074 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v1072 as u64))) as *const u8, iota(0), 32);
															{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v1074, v1066, v831); for r in 0..1 { scatter_u32((0u64.wrapping_add((v11 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
															if v832 {
																v1087 = v1062.wrapping_add(1u32);
																if v832 {
																	'b172: {
																		v1090 = (v1087 < 8u32);
																		if v1090 {
																			v1095 = bsl_r(v831, splat(if ((v792.wrapping_add(v1087) < v60)) { u32::MAX } else { 0 }), splat(if v1090 { u32::MAX } else { 0 }));
																			v1098 = v1095;
																			break 'b172;
																		} else {
																			v1098 = splat(if v1090 { u32::MAX } else { 0 });
																			break 'b172;
																		}
																	}
																	v1100 = (words1(and_r(v1098, splat(1)))[first(&v831) & 15] as i32);
																	if ((v1100 != 0)) {
																		v1062 = v1087;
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
										v801 = any(&v813);
										if v801 {
											v1105 = v792.wrapping_add(8u32);
											if v801 {
												if ((v1105 < v60)) {
													(v791, v792, v793) = (v813, v1105, v830);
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

/// The group `l.group`'s threads, 16 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn label_leaves_w16(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(16) as usize * 0 + 75776);
	for c in 0..n.div_ceil(16) as usize {
		let lid0 = (c * 16) as u32;
		let fp = frames;
		for lane in 0..16 { core::ptr::copy(argv.wrapping_add(0).read_unaligned(), fp.add(0 + lane * 8), 8); } 
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 16 <= n {
			b0_label_leaves_f(cx);
		} else {
			b0_label_leaves_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}
