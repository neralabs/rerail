//! `label_parents` at 16 lanes (1 registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// Woven places (`weave`): lane `j`'s `n` bytes word by word, its word at byte `c` at `t + 32 c + 4 j`, from
/// `f`'s: each word's lanes a run, the lanes of `k` its, the others' as they were.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn cpyw(t: u64, f: u64, k: &R<1>, n: usize) {
	for c in (0..n).step_by(4) {
		let (s, d) = ((f as usize + 32 * c) as *const u32, (t as usize + 32 * c) as *mut u32);
		let a: R<1> = R(core::array::from_fn(|r| vld1q_u32(s.add(16 * r))));
		let o: R<1> = R(core::array::from_fn(|r| vld1q_u32(d.add(16 * r))));
		let v: R<1> = bsl_r(*k, a, o);
		for r in 0..1 {
			vst1q_u32(d.add(16 * r), v.0[r]);
		}
	}
}
/// Woven places zeroed (`cpyw`).
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn zrow(t: u64, k: &R<1>, n: usize) {
	for c in (0..n).step_by(4) {
		let d = (t as usize + 32 * c) as *mut u32;
		let o: R<1> = R(core::array::from_fn(|r| vld1q_u32(d.add(16 * r))));
		let v: R<1> = bsl_r(*k, R([vdupq_n_u32(0); 1]), o);
		for r in 0..1 {
			vst1q_u32(d.add(16 * r), v.0[r]);
		}
	}
}
/// Woven places at each lane's own address (`cpyw`).
#[inline(always)]
unsafe fn cpywg(t: [u64; 16], f: [u64; 16], k: &R<1>, n: usize) {
	let b = bits(k);
	for j in 0..16 {
		if b >> j & 1 != 0 {
			for c in (0..n).step_by(4) {
				core::ptr::copy((f[j] as usize + 32 * c) as *const u8, (t[j] as usize + 32 * c) as *mut u8, 4);
			}
		}
	}
}
#[inline(always)]
unsafe fn zrowg(t: [u64; 16], k: &R<1>, n: usize) {
	let b = bits(k);
	for j in 0..16 {
		if b >> j & 1 != 0 {
			for c in (0..n).step_by(4) {
				core::ptr::write_bytes((t[j] as usize + 32 * c) as *mut u8, 0, 4);
			}
		}
	}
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

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b1_clif_f16_get(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u32, a4: R<1>) -> R<2> {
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

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b2_clif_f16_get(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v10: R<1>;
	let mut v26: u64;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v47: u32;
	let mut v48: R<1>;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v73: R<1>;
	let mut v62: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v82: u64;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: u32;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v111: R<1>;
	let mut v131: u32;
	let mut v129: u32;
	let mut v132: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v144: u32;
	let mut v142: u32;
	let mut v145: R<1>;
	let mut v146: u64;
	let mut v148: R<2>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v158: u64;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v175: bool;
	let mut v184: u32;
	let mut v182: u32;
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
	let mut v206: u64;
	let mut v208: R<2>;
	let mut v211: R<1>;
	let mut v224: R<2>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: u64;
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
	let mut v271: R<1>;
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
	let mut v319: u32;
	let mut v317: u32;
	let mut v323: u32;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v332: R<2>;
	let mut v336: R<2>;
	let mut v363: R<1>;
	let mut v364: R<2>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v359: R<2>;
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
		v85 = cat_w(v73, R([vdupq_n_u32(0); 1]));
		v92 = lda_u64(add64(splat64(a0 as u64), add64(v85, cat_w(v84, R([vdupq_n_u32(0); 1])))), v10);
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
				v148 = add64(splat64(v146 as u64), cat_w(v145, R([vdupq_n_u32(0); 1])));
				if v100 {
					v152 = ld_u32((0u64.wrapping_add((v146 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v145), 1);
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
				v161 = add_r(v145, splat(4u32 as u32));
				v163 = add64(splat64(v146 as u64), cat_w(v161, R([vdupq_n_u32(0); 1])));
				if v100 {
					v167 = ld_u32((0u64.wrapping_add((v146 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v161), 1);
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
						v208 = add64(splat64(v206 as u64), cat_w(v205, R([vdupq_n_u32(0); 1])));
						if v197 {
							if v197 {
								v231 = ld_u16((0u64.wrapping_add((v206 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v196, v205), 1);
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
				v218 = (v131 as u64);
				v220 = add64(splat64(v218 as u64), cat_w(v217, R([vdupq_n_u32(0); 1])));
				if v100 {
					if v100 {
						v250 = ld_u16((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v217), 1);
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
						v319 = 16u32;
						break 'b48;
					} else {
						v317 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v319 = v317;
						break 'b48;
					}
				}
				'b53: {
					v323 = (v319.wrapping_shr(((v114.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v326 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v191, splat(1u32 as u32))));
					v328 = clt_r(v326, v173);
					v329 = bic_r(v98, v328);
					v330 = bsl_r(v329, v173, v326);
					v332 = add64(splat64(v218 as u64), cat_w(v330, R([vdupq_n_u32(0); 1])));
					if v100 {
						if v100 {
							v363 = ld_u16((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v330), 1);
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
				v341 = add_r(v339, mul_r(v259, splat(v323 as u32)));
				v343 = clt_r(v341, v173);
				v344 = bic_r(v98, v343);
				v345 = bsl_r(v344, v173, v341);
				v350 = ld_u64((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v345), 1);
				v352 = splat(if ((v323 >= 8u32)) { u32::MAX } else { 0 });
				v353 = bic_r(v98, v352);
				v359 = and_r(v350, bsl_w(v353, splat64(1u64.wrapping_shl(((v323.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v77 as u64)));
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

/// `label_parents`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p0(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v12: R<1>;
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
	let mut v26: u32;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v49: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v121: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v79: u32;
	let mut v84: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v189: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: u32;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v206: u64;
	let mut v207: u64;
	let mut v209: u32;
	let mut v211: u64;
	let mut v214: R<1>;
	let mut v215: u64;
	let mut v216: R<1>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v226: R<2>;
	let mut v227: u32;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v233: u64;
	let mut v235: u32;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v437: R<1>;
	let mut v243: u64;
	let mut v244: u64;
	let mut v246: u32;
	let mut v249: R<2>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v442: u32;
	let mut v255: R<1>;
	let mut v258: R<2>;
	let mut v260: bool;
	let mut v262: u64;
	let mut v264: u32;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v272: u64;
	let mut v273: u64;
	let mut v275: u32;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v287: R<2>;
	let mut v289: bool;
	let mut v291: u64;
	let mut v293: u32;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: u32;
	let mut v307: R<2>;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v316: R<2>;
	let mut v318: bool;
	let mut v320: u64;
	let mut v322: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v330: u64;
	let mut v331: u64;
	let mut v333: u32;
	let mut v336: R<2>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v345: R<2>;
	let mut v347: bool;
	let mut v349: u64;
	let mut v351: u32;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v359: u64;
	let mut v360: u64;
	let mut v362: u32;
	let mut v365: R<2>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v374: R<2>;
	let mut v376: bool;
	let mut v378: u64;
	let mut v380: u32;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v388: u64;
	let mut v389: u64;
	let mut v391: u32;
	let mut v394: R<2>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v400: R<1>;
	let mut v403: R<2>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v409: u32;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v417: u64;
	let mut v418: u64;
	let mut v420: u32;
	let mut v423: R<2>;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	'b5: {
		v12 = k;
		v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(2) as u64);
		v16 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v30 = R([vdupq_n_u32(0); 1]);
		v31 = (cx.tg as u64).wrapping_add(0);
		v32 = (cx.tg as u64).wrapping_add(8192);
		v49 = 0u64;
		v56 = (((v15.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v15.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return 4294967295;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return 4294967295;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v89 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v90 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v91 = iota(cx.lid0);
	v92 = (cx.fp as u64).wrapping_add(12032);
	v93 = (cx.fp as u64).wrapping_add(31744);
	(((v93.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v93.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v93.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v93.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v93.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v93.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v21);
	(((v93.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v22);
	(((v93.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v93.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v24);
	v112 = (cx.fp as u64).wrapping_add(17152);
	core::ptr::copy((v93 as u64) as *const u8, (v112 as u64) as *mut u8, 72);
	v114 = (cx.fp as u64).wrapping_add(27136);
	core::ptr::copy((v112 as u64) as *const u8, (v114 as u64) as *mut u8, 72);
	v116 = (cx.fp as u64).wrapping_add(29952);
	core::ptr::copy((v114 as u64) as *const u8, (v116 as u64) as *mut u8, 72);
	v118 = (cx.fp as u64).wrapping_add(30024);
	v121 = (((v56 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v118 as u64)) as *mut u64).write_unaligned(v13.wrapping_add(((((v121 & ((!63u64)))) as u64))));
	v127 = (cx.fp as u64).wrapping_add(32768);
	core::ptr::copy((v116 as u64) as *const u8, (v127 as u64) as *mut u8, 80);
	v129 = (cx.fp as u64).wrapping_add(14592);
	core::ptr::copy((v127 as u64) as *const u8, (v129 as u64) as *mut u8, 80);
	core::ptr::copy((v129 as u64) as *const u8, (v92 as u64) as *mut u8, 80);
	if ((v56 == 0u32)) {
		return 4294967295;
	} else {
		(v136, v137, v138) = (v12, splat(v56 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v139 = any(&v136);
				if v139 {
					v183 = cgt_r(sub_r(v137, v138), splat(1u32 as u32));
					v184 = and_r(v136, v183);
					v185 = any(&v184);
					if v185 {
						v189 = R(core::array::from_fn(|r| vshlq_u32(add_r(v138, v137).0[r], vdupq_n_s32(-1))));
						v194 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v184, v189), 136);
						v195 = R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32(-5))));
						v199 = cle_r(add_r(v195, mul_r(splat(2u32 as u32), v189)), v89);
						v200 = and_r(v184, v199);
						v201 = bic_r(v184, v199);
						v202 = bsl_r(v200, v189, v138);
						v203 = bsl_r(v201, v189, v137);
						(v136, v137, v138) = (v184, v203, v202);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v143 = add64(splat64(v13 as u64), mul64(cat_w(v138, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
				v145 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v12, v138), 136);
				v146 = R(core::array::from_fn(|r| vshlq_u32(v145.0[r], vdupq_n_s32(-5))));
				v148 = add_r(v146, mul_r(splat(2u32 as u32), v138));
				v150 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v12, v138), 136);
				v151 = sub_r(v89, v148);
				v152 = cge_r(v89, v148);
				v153 = clt_r(v89, splat(v58 as u32));
				v154 = and_r(v152, v153);
				v155 = mul_r(v151, splat(32u32 as u32));
				v159 = ceq_r(and_r(v154, clt_r(v155, v150)), R([vdupq_n_u32(0); 1]));
				v160 = bic_r(v12, v159);
				v163 = cle_r(add_r(v155, splat(32u32 as u32)), v150);
				v164 = bic_r(v160, v163);
				v169 = bsl_r(v160, bsl_r(v164, sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v150, v155).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v171 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v12, v138), 136);
				v172 = v92.wrapping_add(64u64);
				v173 = (((v172 as u64)) as *const u64).read_unaligned();
				v175 = (((v173.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v177 = ceq_r(splat(v175 as u32), v171);
				v178 = and_r(v12, v177);
				v179 = any(&v178);
				if v179 {
					v206 = (((v92 as u64)) as *const u64).read_unaligned();
					v207 = (((v172 as u64)) as *const u64).read_unaligned();
					v209 = (((v207.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v211 = v206.wrapping_sub(((v209 as u64)));
					(v214, v215) = (v178, v211);
					break 'b20;
				} else {
					(v214, v215) = (v30, v49);
					break 'b20;
				}
			}
			'b23: {
				v216 = bic_r(v12, v214);
				if ((v175 == 0u32)) {
					v219 = bsl_w(v216, splat64(0u64 as u64), splat64(v215 as u64));
					v223 = v219;
					break 'b23;
				} else {
					v221 = any(&v216);
					if v221 {
						'b31: {
							v233 = (((v172 as u64)) as *const u64).read_unaligned();
							v235 = (((v233.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v237 = ceq_r(splat(v235 as u32), v171);
							v238 = and_r(v216, v237);
							v239 = any(&v238);
							if v239 {
								v243 = (((v92.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v244 = (((v172 as u64)) as *const u64).read_unaligned();
								v246 = (((v244.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v249 = bsl_w(v238, splat64(v243.wrapping_sub(((v246 as u64))) as u64), splat64(v215 as u64));
								v250 = orr_r(v214, v238);
								(v253, v254) = (v250, v249);
								break 'b31;
							} else {
								(v253, v254) = (v214, splat64(v215 as u64));
								break 'b31;
							}
						}
						v255 = bic_r(v216, v253);
						if ((v235 == 0u32)) {
							v258 = bsl_w(v255, splat64(0u64 as u64), v254);
							v223 = v258;
							break 'b23;
						} else {
							v260 = any(&v255);
							if v260 {
								'b38: {
									v262 = (((v172 as u64)) as *const u64).read_unaligned();
									v264 = (((v262.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v266 = ceq_r(splat(v264 as u32), v171);
									v267 = and_r(v255, v266);
									v268 = any(&v267);
									if v268 {
										v272 = (((v92.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v273 = (((v172 as u64)) as *const u64).read_unaligned();
										v275 = (((v273.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v278 = bsl_w(v267, splat64(v272.wrapping_sub(((v275 as u64))) as u64), v254);
										v279 = orr_r(v253, v267);
										(v282, v283) = (v279, v278);
										break 'b38;
									} else {
										(v282, v283) = (v253, v254);
										break 'b38;
									}
								}
								v284 = bic_r(v255, v282);
								if ((v264 == 0u32)) {
									v287 = bsl_w(v284, splat64(0u64 as u64), v283);
									v223 = v287;
									break 'b23;
								} else {
									v289 = any(&v284);
									if v289 {
										'b45: {
											v291 = (((v172 as u64)) as *const u64).read_unaligned();
											v293 = (((v291.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v295 = ceq_r(splat(v293 as u32), v171);
											v296 = and_r(v284, v295);
											v297 = any(&v296);
											if v297 {
												v301 = (((v92.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v302 = (((v172 as u64)) as *const u64).read_unaligned();
												v304 = (((v302.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v307 = bsl_w(v296, splat64(v301.wrapping_sub(((v304 as u64))) as u64), v283);
												v308 = orr_r(v282, v296);
												(v311, v312) = (v308, v307);
												break 'b45;
											} else {
												(v311, v312) = (v282, v283);
												break 'b45;
											}
										}
										v313 = bic_r(v284, v311);
										if ((v293 == 0u32)) {
											v316 = bsl_w(v313, splat64(0u64 as u64), v312);
											v223 = v316;
											break 'b23;
										} else {
											v318 = any(&v313);
											if v318 {
												'b52: {
													v320 = (((v172 as u64)) as *const u64).read_unaligned();
													v322 = (((v320.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v324 = ceq_r(splat(v322 as u32), v171);
													v325 = and_r(v313, v324);
													v326 = any(&v325);
													if v326 {
														v330 = (((v92.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v331 = (((v172 as u64)) as *const u64).read_unaligned();
														v333 = (((v331.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v336 = bsl_w(v325, splat64(v330.wrapping_sub(((v333 as u64))) as u64), v312);
														v337 = orr_r(v311, v325);
														(v340, v341) = (v337, v336);
														break 'b52;
													} else {
														(v340, v341) = (v311, v312);
														break 'b52;
													}
												}
												v342 = bic_r(v313, v340);
												if ((v322 == 0u32)) {
													v345 = bsl_w(v342, splat64(0u64 as u64), v341);
													v223 = v345;
													break 'b23;
												} else {
													v347 = any(&v342);
													if v347 {
														'b59: {
															v349 = (((v172 as u64)) as *const u64).read_unaligned();
															v351 = (((v349.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v353 = ceq_r(splat(v351 as u32), v171);
															v354 = and_r(v342, v353);
															v355 = any(&v354);
															if v355 {
																v359 = (((v92.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v360 = (((v172 as u64)) as *const u64).read_unaligned();
																v362 = (((v360.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v365 = bsl_w(v354, splat64(v359.wrapping_sub(((v362 as u64))) as u64), v341);
																v366 = orr_r(v340, v354);
																(v369, v370) = (v366, v365);
																break 'b59;
															} else {
																(v369, v370) = (v340, v341);
																break 'b59;
															}
														}
														v371 = bic_r(v342, v369);
														if ((v351 == 0u32)) {
															v374 = bsl_w(v371, splat64(0u64 as u64), v370);
															v223 = v374;
															break 'b23;
														} else {
															v376 = any(&v371);
															if v376 {
																'b66: {
																	v378 = (((v172 as u64)) as *const u64).read_unaligned();
																	v380 = (((v378.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v382 = ceq_r(splat(v380 as u32), v171);
																	v383 = and_r(v371, v382);
																	v384 = any(&v383);
																	if v384 {
																		v388 = (((v92.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v389 = (((v172 as u64)) as *const u64).read_unaligned();
																		v391 = (((v389.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v394 = bsl_w(v383, splat64(v388.wrapping_sub(((v391 as u64))) as u64), v370);
																		v395 = orr_r(v369, v383);
																		(v398, v399) = (v395, v394);
																		break 'b66;
																	} else {
																		(v398, v399) = (v369, v370);
																		break 'b66;
																	}
																}
																v400 = bic_r(v371, v398);
																if ((v380 == 0u32)) {
																	v403 = bsl_w(v400, splat64(0u64 as u64), v399);
																	v223 = v403;
																	break 'b23;
																} else {
																	v405 = any(&v400);
																	if v405 {
																		'b73: {
																			v407 = (((v172 as u64)) as *const u64).read_unaligned();
																			v409 = (((v407.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v411 = ceq_r(splat(v409 as u32), v171);
																			v412 = and_r(v400, v411);
																			v413 = any(&v412);
																			if v413 {
																				v417 = (((v92.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v418 = (((v172 as u64)) as *const u64).read_unaligned();
																				v420 = (((v418.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v423 = bsl_w(v412, splat64(v417.wrapping_sub(((v420 as u64))) as u64), v399);
																				v424 = orr_r(v398, v412);
																				(v427, v428) = (v424, v423);
																				break 'b73;
																			} else {
																				(v427, v428) = (v398, v399);
																				break 'b73;
																			}
																		}
																		v429 = bic_r(v400, v427);
																		if ((v409 == 0u32)) {
																			v432 = bsl_w(v429, splat64(0u64 as u64), v428);
																			v223 = v432;
																			break 'b23;
																		} else {
																			v434 = bsl_w(v429, splat64(0u64 as u64), v428);
																			v223 = v434;
																			break 'b23;
																		}
																	} else {
																		v223 = v399;
																		break 'b23;
																	}
																}
															} else {
																v223 = v370;
																break 'b23;
															}
														}
													} else {
														v223 = v341;
														break 'b23;
													}
												}
											} else {
												v223 = v312;
												break 'b23;
											}
										}
									} else {
										v223 = v283;
										break 'b23;
									}
								}
							} else {
								v223 = v254;
								break 'b23;
							}
						}
					} else {
						v223 = splat64(v215 as u64);
						break 'b23;
					}
				}
			}
			'b30: {
				v224 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v12, v138), 136);
				v226 = add64(v223, cat_w(v224, R([vdupq_n_u32(0); 1])));
				v227 = v90.wrapping_mul(64u32);
				v229 = ceq_r(v91, splat(0u32 as u32));
				v230 = and_r(v12, v229);
				v231 = any(&v230);
				if v231 {
					{ let a = [(v32.wrapping_add(1024u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = [0; 16]; let b = bits(&v230); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(16) as *mut R<1>).write_unaligned(v12);
			(st.add(80) as *mut u32).write_unaligned(v56);
			(st.add(96) as *mut u64).write_unaligned(v92);
			(st.add(112) as *mut R<2>).write_unaligned(v143);
			(st.add(240) as *mut R<1>).write_unaligned(v148);
			(st.add(304) as *mut R<1>).write_unaligned(v153);
			(st.add(368) as *mut R<1>).write_unaligned(v155);
			(st.add(432) as *mut R<1>).write_unaligned(v169);
			(st.add(496) as *mut u64).write_unaligned(v172);
			(st.add(512) as *mut R<2>).write_unaligned(v226);
			(st.add(640) as *mut u32).write_unaligned(v227);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(440, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p1(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v12: R<1>;
	let mut v56: u32;
	let mut v92: u64;
	let mut v143: R<2>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v169: R<1>;
	let mut v172: u64;
	let mut v226: R<2>;
	let mut v227: u32;
	let mut v91: R<1>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v442: u32;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v458: u64;
	let mut v459: u64;
	let mut v460: R<1>;
	let mut v461: u64;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: u64;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v473: R<1>;
	let mut v482: R<2>;
	let mut v486: R<2>;
	let mut v484: R<2>;
	let mut v474: u32;
	let mut v480: bool;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v689: u32;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v455: u32;
	let mut v527: R<2>;
	let mut v533: bool;
	let mut v535: u64;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: u64;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v544: R<1>;
	let mut v545: u64;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: u64;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v604: R<1>;
	let mut v605: R<2>;
	let mut v557: R<2>;
	let mut v561: R<2>;
	let mut v559: R<2>;
	let mut v606: bool;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v567: R<2>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v611: u64;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: bool;
	let mut v573: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v619: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v609: R<1>;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<2>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v601: R<2>;
	let mut v627: R<1>;
	let mut v628: u64;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: u64;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v640: R<2>;
	let mut v643: R<2>;
	let mut v647: R<2>;
	let mut v645: R<2>;
	let mut v641: R<2>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v653: R<2>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v659: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<2>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v670: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<2>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v686: R<2>;
	v91 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v32 = (cx.tg as u64).wrapping_add(8192);
	v12 = (st.add(16) as *const R<1>).read_unaligned();
	v56 = (st.add(80) as *const u32).read_unaligned();
	v92 = (st.add(96) as *const u64).read_unaligned();
	v143 = (st.add(112) as *const R<2>).read_unaligned();
	v148 = (st.add(240) as *const R<1>).read_unaligned();
	v153 = (st.add(304) as *const R<1>).read_unaligned();
	v155 = (st.add(368) as *const R<1>).read_unaligned();
	v169 = (st.add(432) as *const R<1>).read_unaligned();
	v172 = (st.add(496) as *const u64).read_unaligned();
	v226 = (st.add(512) as *const R<2>).read_unaligned();
	v227 = (st.add(640) as *const u32).read_unaligned();
	v442 = 0u32;
	'l1: loop {
		'b6: {
			v443 = add_r(v155, splat(v442 as u32));
			v446 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((v442 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v449 = and_r(v446, cgt_r(v443, splat(0u32 as u32)));
			v450 = and_r(v12, v449);
			v451 = any(&v450);
			if v451 {
				'b7: {
					v458 = v92.wrapping_add(72u64);
					v459 = (((v458 as u64)) as *const u64).read_unaligned();
					v460 = sub_r(v443, splat(1u32 as u32));
					v461 = (l64(v226)[first(&v450) & 15] as u64);
					v463 = eq64(v226, splat64(v461 as u64));
					v464 = bic_r(v450, v463);
					v465 = (l64(v143)[first(&v450) & 15] as u64);
					v467 = eq64(v143, splat64(v465 as u64));
					v468 = bic_r(v450, v467);
					v469 = orr_r(v464, v468);
					v470 = any(&v469);
					if v470 {
						v482 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v450, v226, v143, v459, 0u32, v460);
						v486 = v482;
						break 'b7;
					} else {
						v484 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v450, v461, v465, v459, 0u32, v460);
						v486 = v484;
						break 'b7;
					}
				}
				v487 = lo::<1, 2>(v486);
				v490 = ceq_r(and_r(v487, splat(1u32 as u32)), splat(0u32 as u32));
				v491 = bic_r(v450, v490);
				v494 = cne_r(and_r(v487, splat(2u32 as u32)), splat(0u32 as u32));
				v495 = bic_r(v491, v494);
				v497 = sub_r(v443, R(core::array::from_fn(|r| vshlq_u32(v487.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))));
				v501 = bsl_r(v450, bsl_r(v491, bsl_r(v495, orr_r(splat(2147483648u32 as u32), v497), v497), v460), splat(4294967295u32 as u32));
				v503 = cne_r(and_r(v501, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v504 = v503;
				v505 = and_r(v450, v504);
				v507 = and_r(v501, splat(((!2147483648u32)) as u32));
				v512 = and_r(v503, clt_r(add_r(v148, R(core::array::from_fn(|r| vshlq_u32(v507.0[r], vdupq_n_s32(-5))))), splat(v227 as u32)));
				v513 = and_r(v450, v512);
				v514 = any(&v513);
				if v514 {
					'b19: {
						v517 = { let b = bits(&v513); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v519 = clt_r(v517, splat(256u32 as u32));
						v520 = and_r(v513, v519);
						v521 = bic_r(v513, v519);
						v522 = any(&v520);
						if v522 {
							v527 = add64(splat64(v32 as u64), mul64(cat_w(v517, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							{ let (v, ix, km): (R<1>, R<1>, R<1>) = (add_r(mul_r(v91, splat(32u32 as u32)), splat(v442 as u32)), v517, v520); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v533 = any(&v521);
					if v533 {
						'b26: {
							v535 = (((v458 as u64)) as *const u64).read_unaligned();
							v537 = ceq_r(v507, splat(0u32 as u32));
							v538 = and_r(v521, v537);
							v539 = (4294967295u32 as u64);
							v540 = bic_r(v521, v538);
							v541 = any(&v540);
							if v541 {
								'b27: {
									v544 = sub_r(v507, splat(1u32 as u32));
									v545 = (l64(v226)[first(&v540) & 15] as u64);
									v547 = eq64(v226, splat64(v545 as u64));
									v548 = bic_r(v540, v547);
									v549 = (l64(v143)[first(&v540) & 15] as u64);
									v551 = eq64(v143, splat64(v549 as u64));
									v552 = bic_r(v540, v551);
									v553 = orr_r(v548, v552);
									v554 = any(&v553);
									if v554 {
										v557 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v540, v226, v143, v535, 0u32, v544);
										v561 = v557;
										break 'b27;
									} else {
										v559 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v540, v545, v549, v535, 0u32, v544);
										v561 = v559;
										break 'b27;
									}
								}
								v564 = eq64(and_r(v561, splat64(1u64 as u64)), splat64(0u64 as u64));
								v565 = and_r(v540, v564);
								v567 = bsl_w(v565, cat_w(v544, R([vdupq_n_u32(0); 1])), splat64(v539 as u64));
								v568 = orr_r(v538, v565);
								v569 = bic_r(v540, v568);
								v570 = any(&v569);
								if v570 {
									v573 = lo::<1, 2>(shr64(v561, (2u64 as u32) % 64));
									v576 = cge_r(sub_r(v573, splat(1u32 as u32)), v507);
									v577 = and_r(v569, v576);
									v578 = bsl_w(v577, splat64(v539 as u64), v567);
									v579 = orr_r(v568, v577);
									v580 = bic_r(v569, v579);
									v581 = any(&v580);
									if v581 {
										v584 = sub_r(v507, v573);
										v587 = ne64(and_r(v561, splat64(2u64 as u64)), splat64(0u64 as u64));
										v588 = and_r(v580, v587);
										v589 = cat_w(v584, R([vdupq_n_u32(0); 1]));
										v590 = bsl_w(v588, v589, v578);
										v591 = orr_r(v579, v588);
										v592 = bic_r(v580, v591);
										v594 = ceq_r(v584, splat(0u32 as u32));
										v595 = and_r(v592, v594);
										v596 = bsl_w(v595, splat64(v539 as u64), v590);
										v597 = orr_r(v591, v595);
										v598 = bic_r(v592, v597);
										v601 = bsl_w(v598, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v589), v596);
										(v604, v605) = (v521, v601);
										break 'b26;
									} else {
										(v604, v605) = (v521, v578);
										break 'b26;
									}
								} else {
									(v604, v605) = (v521, v567);
									break 'b26;
								}
							} else {
								(v604, v605) = (v521, splat64(v539 as u64));
								break 'b26;
							}
						}
						'l26: loop {
							'b34: {
								v606 = any(&v604);
								if v606 {
									v611 = 1u64.wrapping_shl(32u64 as u32);
									v614 = ne64(and_r(v605, splat64(v611 as u64)), splat64(0u64 as u64));
									v615 = and_r(v604, v614);
									v616 = any(&v615);
									if v616 {
										'b41: {
											v619 = lo::<1, 2>(v605);
											v621 = ceq_r(v619, splat(0u32 as u32));
											v622 = and_r(v615, v621);
											v623 = bic_r(v615, v622);
											v624 = any(&v623);
											if v624 {
												'b42: {
													v627 = sub_r(v619, splat(1u32 as u32));
													v628 = (l64(v226)[first(&v623) & 15] as u64);
													v630 = eq64(v226, splat64(v628 as u64));
													v631 = bic_r(v623, v630);
													v632 = (l64(v143)[first(&v623) & 15] as u64);
													v634 = eq64(v143, splat64(v632 as u64));
													v635 = bic_r(v623, v634);
													v636 = orr_r(v631, v635);
													v637 = any(&v636);
													if v637 {
														v643 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v623, v226, v143, v535, 0u32, v627);
														v647 = v643;
														break 'b42;
													} else {
														v645 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v623, v628, v632, v535, 0u32, v627);
														v647 = v645;
														break 'b42;
													}
												}
												v650 = eq64(and_r(v647, splat64(1u64 as u64)), splat64(0u64 as u64));
												v651 = and_r(v623, v650);
												v653 = bsl_w(v651, cat_w(v627, R([vdupq_n_u32(0); 1])), splat64(v539 as u64));
												v654 = orr_r(v622, v651);
												v655 = bic_r(v623, v654);
												v656 = any(&v655);
												if v656 {
													v659 = lo::<1, 2>(shr64(v647, (2u64 as u32) % 64));
													v662 = cge_r(sub_r(v659, splat(1u32 as u32)), v619);
													v663 = and_r(v655, v662);
													v664 = bsl_w(v663, splat64(v539 as u64), v653);
													v665 = orr_r(v654, v663);
													v666 = bic_r(v655, v665);
													v667 = any(&v666);
													if v667 {
														v670 = sub_r(v619, v659);
														v673 = ne64(and_r(v647, splat64(2u64 as u64)), splat64(0u64 as u64));
														v674 = and_r(v666, v673);
														v675 = cat_w(v670, R([vdupq_n_u32(0); 1]));
														v676 = bsl_w(v674, v675, v664);
														v677 = orr_r(v665, v674);
														v678 = bic_r(v666, v677);
														v680 = ceq_r(v670, splat(0u32 as u32));
														v681 = and_r(v678, v680);
														v682 = bsl_w(v681, splat64(v539 as u64), v676);
														v683 = orr_r(v677, v681);
														v684 = bic_r(v678, v683);
														v686 = bsl_w(v684, orr_r(splat64(v611 as u64), v675), v682);
														v640 = v686;
														break 'b41;
													} else {
														v640 = v664;
														break 'b41;
													}
												} else {
													v640 = v653;
													break 'b41;
												}
											} else {
												v640 = splat64(v539 as u64);
												break 'b41;
											}
										}
										v641 = bsl_w(v615, v640, v605);
										(v604, v605) = (v615, v641);
										continue 'l26;
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v609 = bsl_r(v521, (lo::<1, 2>(v605)), v501);
							v473 = v609;
							break 'b6;
						}
					} else {
						v473 = v501;
						break 'b6;
					}
				} else {
					v473 = v501;
					break 'b6;
				}
			} else {
				v473 = splat(4294967295u32 as u32);
				break 'b6;
			}
		}
		'b14: {
			v474 = v442.wrapping_mul(64u32);
			{ let v: R<1> = v473; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v474 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v12.0[r]); } }
			v480 = any(&v12);
			if v480 {
				v689 = v442.wrapping_add(1u32);
				if v480 {
					if ((v689 < 32u32)) {
						v442 = v689;
						continue 'l1;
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
		(st.add(16) as *mut R<1>).write_unaligned(v12);
		(st.add(80) as *mut u32).write_unaligned(v56);
		(st.add(96) as *mut u64).write_unaligned(v92);
		(st.add(240) as *mut R<1>).write_unaligned(v148);
		(st.add(304) as *mut R<1>).write_unaligned(v153);
		(st.add(496) as *mut u64).write_unaligned(v172);
		(st.add(640) as *mut u32).write_unaligned(v227);
		(st.add(656) as *mut bool).write_unaligned(v480);
		return 2;
	}
}

/// `label_parents`'s region 2 (Split(453, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p2(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v12: R<1>;
	let mut v56: u32;
	let mut v92: u64;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v172: u64;
	let mut v227: u32;
	let mut v480: bool;
	let mut v32: u64;
	let mut v91: R<1>;
	let mut v13: u64;
	let mut v31: u64;
	let mut v30: R<1>;
	let mut v49: u64;
	let mut v455: u32;
	let mut v699: u32;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v1154: u32;
	let mut v724: bool;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: bool;
	let mut v753: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v728: R<2>;
	let mut v731: R<1>;
	let mut v734: R<2>;
	let mut v736: R<1>;
	let mut v737: u64;
	let mut v739: u32;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v770: u64;
	let mut v771: u64;
	let mut v773: u32;
	let mut v775: u64;
	let mut v778: R<1>;
	let mut v779: u64;
	let mut v780: R<1>;
	let mut v783: R<2>;
	let mut v787: R<2>;
	let mut v785: bool;
	let mut v788: R<1>;
	let mut v790: R<2>;
	let mut v792: u64;
	let mut v793: R<1>;
	let mut v795: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: u64;
	let mut v800: R<1>;
	let mut v801: bool;
	let mut v803: u64;
	let mut v805: u32;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: bool;
	let mut v1006: R<1>;
	let mut v1007: u64;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: u64;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: bool;
	let mut v1066: R<1>;
	let mut v1067: R<2>;
	let mut v813: u64;
	let mut v814: u64;
	let mut v816: u32;
	let mut v819: R<2>;
	let mut v820: R<1>;
	let mut v823: R<1>;
	let mut v824: R<2>;
	let mut v1019: R<2>;
	let mut v1023: R<2>;
	let mut v1021: R<2>;
	let mut v1068: bool;
	let mut v825: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1029: R<2>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: bool;
	let mut v1073: u64;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: bool;
	let mut v828: R<2>;
	let mut v830: bool;
	let mut v1035: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<2>;
	let mut v1041: R<1>;
	let mut v1042: R<1>;
	let mut v1043: bool;
	let mut v1081: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1086: bool;
	let mut v832: u64;
	let mut v834: u32;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: bool;
	let mut v1046: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1051: R<2>;
	let mut v1052: R<2>;
	let mut v1053: R<1>;
	let mut v1054: R<1>;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<2>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1063: R<2>;
	let mut v1089: R<1>;
	let mut v1090: u64;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1094: u64;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1099: bool;
	let mut v1102: R<2>;
	let mut v1151: R<1>;
	let mut v842: u64;
	let mut v843: u64;
	let mut v845: u32;
	let mut v848: R<2>;
	let mut v849: R<1>;
	let mut v852: R<1>;
	let mut v853: R<2>;
	let mut v1105: R<2>;
	let mut v1109: R<2>;
	let mut v1107: R<2>;
	let mut v1103: R<2>;
	let mut v854: R<1>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1115: R<2>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1118: bool;
	let mut v857: R<2>;
	let mut v859: bool;
	let mut v1121: R<1>;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<2>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: bool;
	let mut v861: u64;
	let mut v863: u32;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: bool;
	let mut v1132: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<2>;
	let mut v1138: R<2>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1142: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<2>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1148: R<2>;
	let mut v871: u64;
	let mut v872: u64;
	let mut v874: u32;
	let mut v877: R<2>;
	let mut v878: R<1>;
	let mut v881: R<1>;
	let mut v882: R<2>;
	let mut v883: R<1>;
	let mut v886: R<2>;
	let mut v888: bool;
	let mut v890: u64;
	let mut v892: u32;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v900: u64;
	let mut v901: u64;
	let mut v903: u32;
	let mut v906: R<2>;
	let mut v907: R<1>;
	let mut v910: R<1>;
	let mut v911: R<2>;
	let mut v912: R<1>;
	let mut v915: R<2>;
	let mut v917: bool;
	let mut v919: u64;
	let mut v921: u32;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v929: u64;
	let mut v930: u64;
	let mut v932: u32;
	let mut v935: R<2>;
	let mut v936: R<1>;
	let mut v939: R<1>;
	let mut v940: R<2>;
	let mut v941: R<1>;
	let mut v944: R<2>;
	let mut v946: bool;
	let mut v948: u64;
	let mut v950: u32;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: bool;
	let mut v958: u64;
	let mut v959: u64;
	let mut v961: u32;
	let mut v964: R<2>;
	let mut v965: R<1>;
	let mut v968: R<1>;
	let mut v969: R<2>;
	let mut v970: R<1>;
	let mut v973: R<2>;
	let mut v975: bool;
	let mut v977: u64;
	let mut v979: u32;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v983: bool;
	let mut v987: u64;
	let mut v988: u64;
	let mut v990: u32;
	let mut v993: R<2>;
	let mut v994: R<1>;
	let mut v997: R<1>;
	let mut v998: R<2>;
	let mut v999: R<1>;
	let mut v1002: R<2>;
	let mut v1004: R<2>;
	v32 = (cx.tg as u64).wrapping_add(8192);
	v91 = iota(cx.lid0);
	v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v31 = (cx.tg as u64).wrapping_add(0);
	v30 = R([vdupq_n_u32(0); 1]);
	v49 = 0u64;
	v12 = (st.add(16) as *const R<1>).read_unaligned();
	v56 = (st.add(80) as *const u32).read_unaligned();
	v92 = (st.add(96) as *const u64).read_unaligned();
	v148 = (st.add(240) as *const R<1>).read_unaligned();
	v153 = (st.add(304) as *const R<1>).read_unaligned();
	v172 = (st.add(496) as *const u64).read_unaligned();
	v227 = (st.add(640) as *const u32).read_unaligned();
	v480 = (st.add(656) as *const bool).read_unaligned();
	'b3: {
		v455 = (if true { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v455 < 256u32)) {
			v699 = v455;
			break 'b3;
		} else {
			v699 = 256u32;
			break 'b3;
		}
	}
	(v701, v702) = (v12, v91);
	'l4: loop {
		'b9: {
			v703 = any(&v701);
			if v703 {
				v708 = clt_r(v702, splat(v699 as u32));
				v709 = and_r(v701, v708);
				v710 = any(&v709);
				if v710 {
					v716 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v32 as u64))) as *const u32, v702.0[r], v709.0[r])));
					v717 = R(core::array::from_fn(|r| vshlq_u32(v716.0[r], vdupq_n_s32(-5))));
					v718 = add_r(splat(v227 as u32), v717);
					(v721, v722, v723) = (v709, splat(v56 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v724 = any(&v721);
							if v724 {
								v747 = cgt_r(sub_r(v722, v723), splat(1u32 as u32));
								v748 = and_r(v721, v747);
								v749 = any(&v748);
								if v749 {
									v753 = R(core::array::from_fn(|r| vshlq_u32(add_r(v723, v722).0[r], vdupq_n_s32(-1))));
									v758 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v748, v753), 136);
									v759 = R(core::array::from_fn(|r| vshlq_u32(v758.0[r], vdupq_n_s32(-5))));
									v763 = cle_r(add_r(v759, mul_r(splat(2u32 as u32), v753)), v718);
									v764 = and_r(v748, v763);
									v765 = bic_r(v748, v763);
									v766 = bsl_r(v764, v753, v723);
									v767 = bsl_r(v765, v753, v722);
									(v721, v722, v723) = (v748, v767, v766);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v728 = add64(splat64(v13 as u64), mul64(cat_w(v723, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
							v731 = add_r(mul_r(and_r(v716, splat(31)), splat(64u32 as u32)), v717);
							v734 = add64(splat64(v31 as u64), mul64(cat_w(v731, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v736 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v709, v723), 136);
							v737 = (((v172 as u64)) as *const u64).read_unaligned();
							v739 = (((v737.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v741 = ceq_r(splat(v739 as u32), v736);
							v742 = and_r(v709, v741);
							v743 = any(&v742);
							if v743 {
								v770 = (((v92 as u64)) as *const u64).read_unaligned();
								v771 = (((v172 as u64)) as *const u64).read_unaligned();
								v773 = (((v771.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v775 = v770.wrapping_sub(((v773 as u64)));
								(v778, v779) = (v742, v775);
								break 'b18;
							} else {
								(v778, v779) = (v30, v49);
								break 'b18;
							}
						}
						'b21: {
							v780 = bic_r(v709, v778);
							if ((v739 == 0u32)) {
								v783 = bsl_w(v780, splat64(0u64 as u64), splat64(v779 as u64));
								v787 = v783;
								break 'b21;
							} else {
								v785 = any(&v780);
								if v785 {
									'b31: {
										v803 = (((v172 as u64)) as *const u64).read_unaligned();
										v805 = (((v803.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v807 = ceq_r(splat(v805 as u32), v736);
										v808 = and_r(v780, v807);
										v809 = any(&v808);
										if v809 {
											v813 = (((v92.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
											v814 = (((v172 as u64)) as *const u64).read_unaligned();
											v816 = (((v814.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v819 = bsl_w(v808, splat64(v813.wrapping_sub(((v816 as u64))) as u64), splat64(v779 as u64));
											v820 = orr_r(v778, v808);
											(v823, v824) = (v820, v819);
											break 'b31;
										} else {
											(v823, v824) = (v778, splat64(v779 as u64));
											break 'b31;
										}
									}
									v825 = bic_r(v780, v823);
									if ((v805 == 0u32)) {
										v828 = bsl_w(v825, splat64(0u64 as u64), v824);
										v787 = v828;
										break 'b21;
									} else {
										v830 = any(&v825);
										if v830 {
											'b55: {
												v832 = (((v172 as u64)) as *const u64).read_unaligned();
												v834 = (((v832.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v836 = ceq_r(splat(v834 as u32), v736);
												v837 = and_r(v825, v836);
												v838 = any(&v837);
												if v838 {
													v842 = (((v92.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
													v843 = (((v172 as u64)) as *const u64).read_unaligned();
													v845 = (((v843.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v848 = bsl_w(v837, splat64(v842.wrapping_sub(((v845 as u64))) as u64), v824);
													v849 = orr_r(v823, v837);
													(v852, v853) = (v849, v848);
													break 'b55;
												} else {
													(v852, v853) = (v823, v824);
													break 'b55;
												}
											}
											v854 = bic_r(v825, v852);
											if ((v834 == 0u32)) {
												v857 = bsl_w(v854, splat64(0u64 as u64), v853);
												v787 = v857;
												break 'b21;
											} else {
												v859 = any(&v854);
												if v859 {
													'b67: {
														v861 = (((v172 as u64)) as *const u64).read_unaligned();
														v863 = (((v861.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v865 = ceq_r(splat(v863 as u32), v736);
														v866 = and_r(v854, v865);
														v867 = any(&v866);
														if v867 {
															v871 = (((v92.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
															v872 = (((v172 as u64)) as *const u64).read_unaligned();
															v874 = (((v872.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v877 = bsl_w(v866, splat64(v871.wrapping_sub(((v874 as u64))) as u64), v853);
															v878 = orr_r(v852, v866);
															(v881, v882) = (v878, v877);
															break 'b67;
														} else {
															(v881, v882) = (v852, v853);
															break 'b67;
														}
													}
													v883 = bic_r(v854, v881);
													if ((v863 == 0u32)) {
														v886 = bsl_w(v883, splat64(0u64 as u64), v882);
														v787 = v886;
														break 'b21;
													} else {
														v888 = any(&v883);
														if v888 {
															'b74: {
																v890 = (((v172 as u64)) as *const u64).read_unaligned();
																v892 = (((v890.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v894 = ceq_r(splat(v892 as u32), v736);
																v895 = and_r(v883, v894);
																v896 = any(&v895);
																if v896 {
																	v900 = (((v92.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
																	v901 = (((v172 as u64)) as *const u64).read_unaligned();
																	v903 = (((v901.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v906 = bsl_w(v895, splat64(v900.wrapping_sub(((v903 as u64))) as u64), v882);
																	v907 = orr_r(v881, v895);
																	(v910, v911) = (v907, v906);
																	break 'b74;
																} else {
																	(v910, v911) = (v881, v882);
																	break 'b74;
																}
															}
															v912 = bic_r(v883, v910);
															if ((v892 == 0u32)) {
																v915 = bsl_w(v912, splat64(0u64 as u64), v911);
																v787 = v915;
																break 'b21;
															} else {
																v917 = any(&v912);
																if v917 {
																	'b81: {
																		v919 = (((v172 as u64)) as *const u64).read_unaligned();
																		v921 = (((v919.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v923 = ceq_r(splat(v921 as u32), v736);
																		v924 = and_r(v912, v923);
																		v925 = any(&v924);
																		if v925 {
																			v929 = (((v92.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																			v930 = (((v172 as u64)) as *const u64).read_unaligned();
																			v932 = (((v930.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v935 = bsl_w(v924, splat64(v929.wrapping_sub(((v932 as u64))) as u64), v911);
																			v936 = orr_r(v910, v924);
																			(v939, v940) = (v936, v935);
																			break 'b81;
																		} else {
																			(v939, v940) = (v910, v911);
																			break 'b81;
																		}
																	}
																	v941 = bic_r(v912, v939);
																	if ((v921 == 0u32)) {
																		v944 = bsl_w(v941, splat64(0u64 as u64), v940);
																		v787 = v944;
																		break 'b21;
																	} else {
																		v946 = any(&v941);
																		if v946 {
																			'b88: {
																				v948 = (((v172 as u64)) as *const u64).read_unaligned();
																				v950 = (((v948.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v952 = ceq_r(splat(v950 as u32), v736);
																				v953 = and_r(v941, v952);
																				v954 = any(&v953);
																				if v954 {
																					v958 = (((v92.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																					v959 = (((v172 as u64)) as *const u64).read_unaligned();
																					v961 = (((v959.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v964 = bsl_w(v953, splat64(v958.wrapping_sub(((v961 as u64))) as u64), v940);
																					v965 = orr_r(v939, v953);
																					(v968, v969) = (v965, v964);
																					break 'b88;
																				} else {
																					(v968, v969) = (v939, v940);
																					break 'b88;
																				}
																			}
																			v970 = bic_r(v941, v968);
																			if ((v950 == 0u32)) {
																				v973 = bsl_w(v970, splat64(0u64 as u64), v969);
																				v787 = v973;
																				break 'b21;
																			} else {
																				v975 = any(&v970);
																				if v975 {
																					'b95: {
																						v977 = (((v172 as u64)) as *const u64).read_unaligned();
																						v979 = (((v977.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v981 = ceq_r(splat(v979 as u32), v736);
																						v982 = and_r(v970, v981);
																						v983 = any(&v982);
																						if v983 {
																							v987 = (((v92.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																							v988 = (((v172 as u64)) as *const u64).read_unaligned();
																							v990 = (((v988.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v993 = bsl_w(v982, splat64(v987.wrapping_sub(((v990 as u64))) as u64), v969);
																							v994 = orr_r(v968, v982);
																							(v997, v998) = (v994, v993);
																							break 'b95;
																						} else {
																							(v997, v998) = (v968, v969);
																							break 'b95;
																						}
																					}
																					v999 = bic_r(v970, v997);
																					if ((v979 == 0u32)) {
																						v1002 = bsl_w(v999, splat64(0u64 as u64), v998);
																						v787 = v1002;
																						break 'b21;
																					} else {
																						v1004 = bsl_w(v999, splat64(0u64 as u64), v998);
																						v787 = v1004;
																						break 'b21;
																					}
																				} else {
																					v787 = v969;
																					break 'b21;
																				}
																			}
																		} else {
																			v787 = v940;
																			break 'b21;
																		}
																	}
																} else {
																	v787 = v911;
																	break 'b21;
																}
															}
														} else {
															v787 = v882;
															break 'b21;
														}
													}
												} else {
													v787 = v853;
													break 'b21;
												}
											}
										} else {
											v787 = v824;
											break 'b21;
										}
									}
								} else {
									v787 = splat64(v779 as u64);
									break 'b21;
								}
							}
						}
						'b30: {
							v788 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v709, v723), 136);
							v790 = add64(v787, cat_w(v788, R([vdupq_n_u32(0); 1])));
							v792 = (((v92.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
							v793 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v731.0[r], v709.0[r])));
							v795 = and_r(v793, splat(((!2147483648u32)) as u32));
							v797 = ceq_r(v795, splat(0u32 as u32));
							v798 = and_r(v709, v797);
							v799 = (4294967295u32 as u64);
							v800 = bic_r(v709, v798);
							v801 = any(&v800);
							if v801 {
								'b32: {
									v1006 = sub_r(v795, splat(1u32 as u32));
									v1007 = (l64(v790)[first(&v800) & 15] as u64);
									v1009 = eq64(v790, splat64(v1007 as u64));
									v1010 = bic_r(v800, v1009);
									v1011 = (l64(v728)[first(&v800) & 15] as u64);
									v1013 = eq64(v728, splat64(v1011 as u64));
									v1014 = bic_r(v800, v1013);
									v1015 = orr_r(v1010, v1014);
									v1016 = any(&v1015);
									if v1016 {
										v1019 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v800, v790, v728, v792, 0u32, v1006);
										v1023 = v1019;
										break 'b32;
									} else {
										v1021 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v800, v1007, v1011, v792, 0u32, v1006);
										v1023 = v1021;
										break 'b32;
									}
								}
								v1026 = eq64(and_r(v1023, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1027 = and_r(v800, v1026);
								v1029 = bsl_w(v1027, cat_w(v1006, R([vdupq_n_u32(0); 1])), splat64(v799 as u64));
								v1030 = orr_r(v798, v1027);
								v1031 = bic_r(v800, v1030);
								v1032 = any(&v1031);
								if v1032 {
									v1035 = lo::<1, 2>(shr64(v1023, (2u64 as u32) % 64));
									v1038 = cge_r(sub_r(v1035, splat(1u32 as u32)), v795);
									v1039 = and_r(v1031, v1038);
									v1040 = bsl_w(v1039, splat64(v799 as u64), v1029);
									v1041 = orr_r(v1030, v1039);
									v1042 = bic_r(v1031, v1041);
									v1043 = any(&v1042);
									if v1043 {
										v1046 = sub_r(v795, v1035);
										v1049 = ne64(and_r(v1023, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1050 = and_r(v1042, v1049);
										v1051 = cat_w(v1046, R([vdupq_n_u32(0); 1]));
										v1052 = bsl_w(v1050, v1051, v1040);
										v1053 = orr_r(v1041, v1050);
										v1054 = bic_r(v1042, v1053);
										v1056 = ceq_r(v1046, splat(0u32 as u32));
										v1057 = and_r(v1054, v1056);
										v1058 = bsl_w(v1057, splat64(v799 as u64), v1052);
										v1059 = orr_r(v1053, v1057);
										v1060 = bic_r(v1054, v1059);
										v1063 = bsl_w(v1060, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1051), v1058);
										(v1066, v1067) = (v709, v1063);
										break 'b30;
									} else {
										(v1066, v1067) = (v709, v1040);
										break 'b30;
									}
								} else {
									(v1066, v1067) = (v709, v1029);
									break 'b30;
								}
							} else {
								(v1066, v1067) = (v709, splat64(v799 as u64));
								break 'b30;
							}
						}
						'l30: loop {
							'b41: {
								v1068 = any(&v1066);
								if v1068 {
									v1073 = 1u64.wrapping_shl(32u64 as u32);
									v1076 = ne64(and_r(v1067, splat64(v1073 as u64)), splat64(0u64 as u64));
									v1077 = and_r(v1066, v1076);
									v1078 = any(&v1077);
									if v1078 {
										'b54: {
											v1081 = lo::<1, 2>(v1067);
											v1083 = ceq_r(v1081, splat(0u32 as u32));
											v1084 = and_r(v1077, v1083);
											v1085 = bic_r(v1077, v1084);
											v1086 = any(&v1085);
											if v1086 {
												'b56: {
													v1089 = sub_r(v1081, splat(1u32 as u32));
													v1090 = (l64(v790)[first(&v1085) & 15] as u64);
													v1092 = eq64(v790, splat64(v1090 as u64));
													v1093 = bic_r(v1085, v1092);
													v1094 = (l64(v728)[first(&v1085) & 15] as u64);
													v1096 = eq64(v728, splat64(v1094 as u64));
													v1097 = bic_r(v1085, v1096);
													v1098 = orr_r(v1093, v1097);
													v1099 = any(&v1098);
													if v1099 {
														v1105 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1085, v790, v728, v792, 0u32, v1089);
														v1109 = v1105;
														break 'b56;
													} else {
														v1107 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1085, v1090, v1094, v792, 0u32, v1089);
														v1109 = v1107;
														break 'b56;
													}
												}
												v1112 = eq64(and_r(v1109, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1113 = and_r(v1085, v1112);
												v1115 = bsl_w(v1113, cat_w(v1089, R([vdupq_n_u32(0); 1])), splat64(v799 as u64));
												v1116 = orr_r(v1084, v1113);
												v1117 = bic_r(v1085, v1116);
												v1118 = any(&v1117);
												if v1118 {
													v1121 = lo::<1, 2>(shr64(v1109, (2u64 as u32) % 64));
													v1124 = cge_r(sub_r(v1121, splat(1u32 as u32)), v1081);
													v1125 = and_r(v1117, v1124);
													v1126 = bsl_w(v1125, splat64(v799 as u64), v1115);
													v1127 = orr_r(v1116, v1125);
													v1128 = bic_r(v1117, v1127);
													v1129 = any(&v1128);
													if v1129 {
														v1132 = sub_r(v1081, v1121);
														v1135 = ne64(and_r(v1109, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1136 = and_r(v1128, v1135);
														v1137 = cat_w(v1132, R([vdupq_n_u32(0); 1]));
														v1138 = bsl_w(v1136, v1137, v1126);
														v1139 = orr_r(v1127, v1136);
														v1140 = bic_r(v1128, v1139);
														v1142 = ceq_r(v1132, splat(0u32 as u32));
														v1143 = and_r(v1140, v1142);
														v1144 = bsl_w(v1143, splat64(v799 as u64), v1138);
														v1145 = orr_r(v1139, v1143);
														v1146 = bic_r(v1140, v1145);
														v1148 = bsl_w(v1146, orr_r(splat64(v1073 as u64), v1137), v1144);
														v1102 = v1148;
														break 'b54;
													} else {
														v1102 = v1126;
														break 'b54;
													}
												} else {
													v1102 = v1115;
													break 'b54;
												}
											} else {
												v1102 = splat64(v799 as u64);
												break 'b54;
											}
										}
										v1103 = bsl_w(v1077, v1102, v1067);
										(v1066, v1067) = (v1077, v1103);
										continue 'l30;
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
							{ let (v, ix, km): (R<1>, R<1>, R<1>) = ((lo::<1, 2>(v1067)), v731, v709); for r in 0..1 { scatter_u32((0u64.wrapping_add((v31 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
							if v710 {
								v1151 = add_r(v702, splat(64u32 as u32));
								(v701, v702) = (v709, v1151);
								continue 'l4;
							} else {
								break 'b9;
							}
						}
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		(st.add(16) as *mut R<1>).write_unaligned(v12);
		(st.add(240) as *mut R<1>).write_unaligned(v148);
		(st.add(304) as *mut R<1>).write_unaligned(v153);
		(st.add(640) as *mut u32).write_unaligned(v227);
		(st.add(656) as *mut bool).write_unaligned(v480);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(705, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p3(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v12: R<1>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v227: u32;
	let mut v480: bool;
	let mut v1154: u32;
	v12 = (st.add(16) as *const R<1>).read_unaligned();
	v148 = (st.add(240) as *const R<1>).read_unaligned();
	v153 = (st.add(304) as *const R<1>).read_unaligned();
	v227 = (st.add(640) as *const u32).read_unaligned();
	v480 = (st.add(656) as *const bool).read_unaligned();
	v1154 = 0u32;
	(st.add(16) as *mut R<1>).write_unaligned(v12);
	(st.add(240) as *mut R<1>).write_unaligned(v148);
	(st.add(304) as *mut R<1>).write_unaligned(v153);
	(st.add(640) as *mut u32).write_unaligned(v227);
	(st.add(656) as *mut bool).write_unaligned(v480);
	(st.add(672) as *mut u32).write_unaligned(v1154);
	return 4;
}

/// `label_parents`'s region 4 (Join(219)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p4(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v12: R<1>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v227: u32;
	let mut v480: bool;
	let mut v1154: u32;
	let mut v91: R<1>;
	let mut v31: u64;
	let mut v1161: u32;
	let mut v1162: u32;
	let mut v1166: R<2>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: bool;
	let mut v1182: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1191: bool;
	let mut v1195: R<1>;
	let mut v1197: R<1>;
	let mut v1201: R<1>;
	let mut v1205: u32;
	v91 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = (st.add(16) as *const R<1>).read_unaligned();
	v148 = (st.add(240) as *const R<1>).read_unaligned();
	v153 = (st.add(304) as *const R<1>).read_unaligned();
	v227 = (st.add(640) as *const u32).read_unaligned();
	v480 = (st.add(656) as *const bool).read_unaligned();
	v1154 = (st.add(672) as *const u32).read_unaligned();
	'b4: {
		if v480 {
			v1161 = 0u32;
			'l3: loop {
				'b11: {
					v1162 = v1161.wrapping_mul(64u32);
					v1166 = add64(splat64(v31 as u64), mul64(cat_w(add_r(splat(v1162 as u32), v91), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v1167 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v1162 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *const u32).add(16 * r), v12.0[r])));
					v1168 = ceq_r(v1167, splat(4294967295u32 as u32));
					v1172 = orr_r(v1168, ceq_r(and_r(v1167, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v1173 = and_r(v12, v1172);
					v1174 = bic_r(v12, v1173);
					v1175 = any(&v1174);
					if v1175 {
						v1182 = and_r(v1167, splat(((!2147483648u32)) as u32));
						v1184 = add_r(v148, R(core::array::from_fn(|r| vshlq_u32(v1182.0[r], vdupq_n_s32(-5)))));
						v1185 = cge_r(v1184, splat(v227 as u32));
						v1189 = and_r(v1185, clt_r(v1184, splat(v227.wrapping_add(64u32) as u32)));
						v1190 = and_r(v1174, v1189);
						v1191 = any(&v1190);
						if v1191 {
							v1195 = mul_r(and_r(v1182, splat(31)), splat(64u32 as u32));
							v1197 = add_r(v1195, sub_r(v1184, splat(v227 as u32)));
							v1201 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v1197.0[r], v1190.0[r])));
							{ let v: R<1> = v1201; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v1162 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v1190.0[r]); } }
							break 'b11;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				if v480 {
					v1205 = v1161.wrapping_add(1u32);
					if v480 {
						if ((v1205 < 32u32)) {
							v1161 = v1205;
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
	if v480 {
		(st.add(16) as *mut R<1>).write_unaligned(v12);
		(st.add(240) as *mut R<1>).write_unaligned(v148);
		(st.add(304) as *mut R<1>).write_unaligned(v153);
		(st.add(640) as *mut u32).write_unaligned(v227);
		(st.add(656) as *mut bool).write_unaligned(v480);
		(st.add(672) as *mut u32).write_unaligned(v1154);
		return 6;
	} else {
		(st.add(16) as *mut R<1>).write_unaligned(v12);
		(st.add(240) as *mut R<1>).write_unaligned(v148);
		(st.add(304) as *mut R<1>).write_unaligned(v153);
		(st.add(640) as *mut u32).write_unaligned(v227);
		(st.add(656) as *mut bool).write_unaligned(v480);
		(st.add(672) as *mut u32).write_unaligned(v1154);
		return 5;
	}
}

/// `label_parents`'s region 5 (Join(221)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p5(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v12: R<1>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v227: u32;
	let mut v480: bool;
	let mut v1154: u32;
	let mut v89: R<1>;
	let mut v14: u64;
	let mut v91: R<1>;
	let mut v31: u64;
	let mut v1216: u32;
	let mut v1156: R<1>;
	let mut v1157: R<1>;
	let mut v1158: bool;
	let mut v1226: u32;
	let mut v1228: R<1>;
	let mut v1231: R<2>;
	let mut v1232: u32;
	let mut v1237: R<1>;
	let mut v1242: u32;
	v89 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v91 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = (st.add(16) as *const R<1>).read_unaligned();
	v148 = (st.add(240) as *const R<1>).read_unaligned();
	v153 = (st.add(304) as *const R<1>).read_unaligned();
	v227 = (st.add(640) as *const u32).read_unaligned();
	v480 = (st.add(656) as *const bool).read_unaligned();
	v1154 = (st.add(672) as *const u32).read_unaligned();
	'b5: {
		if v480 {
			v1216 = v1154.wrapping_add(1u32);
			if v480 {
				if ((v1216 < 3u32)) {
					v1154 = v1216;
					(st.add(16) as *mut R<1>).write_unaligned(v12);
					(st.add(240) as *mut R<1>).write_unaligned(v148);
					(st.add(304) as *mut R<1>).write_unaligned(v153);
					(st.add(640) as *mut u32).write_unaligned(v227);
					(st.add(656) as *mut bool).write_unaligned(v480);
					(st.add(672) as *mut u32).write_unaligned(v1154);
					return 4;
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
	v1156 = v153;
	v1157 = and_r(v12, v1156);
	v1158 = any(&v1157);
	if v1158 {
		if v1158 {
			v1226 = 0u32;
			'l12: loop {
				v1228 = add_r(mul_r(v89, splat(32u32 as u32)), splat(v1226 as u32));
				v1231 = add64(splat64(v14 as u64), mul64(cat_w(v1228, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v1232 = v1226.wrapping_mul(64u32);
				v1237 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v1232 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *const u32).add(16 * r), v1157.0[r])));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v1237, v1228, v1157); for r in 0..1 { scatter_u32((0u64.wrapping_add((v14 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				if v1158 {
					v1242 = v1226.wrapping_add(1u32);
					if v1158 {
						if ((v1242 < 32u32)) {
							v1226 = v1242;
							continue 'l12;
						} else {
							return 4294967295;
						}
					} else {
						return 4294967295;
					}
				} else {
					return 4294967295;
				}
			}
		} else {
			return 4294967295;
		}
	} else {
		return 4294967295;
	}
}

/// `label_parents`'s region 6 (Split(1213, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p6(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v12: R<1>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v227: u32;
	let mut v480: bool;
	let mut v1154: u32;
	v12 = (st.add(16) as *const R<1>).read_unaligned();
	v148 = (st.add(240) as *const R<1>).read_unaligned();
	v153 = (st.add(304) as *const R<1>).read_unaligned();
	v227 = (st.add(640) as *const u32).read_unaligned();
	v480 = (st.add(656) as *const bool).read_unaligned();
	v1154 = (st.add(672) as *const u32).read_unaligned();
	(st.add(16) as *mut R<1>).write_unaligned(v12);
	(st.add(240) as *mut R<1>).write_unaligned(v148);
	(st.add(304) as *mut R<1>).write_unaligned(v153);
	(st.add(640) as *mut u32).write_unaligned(v227);
	(st.add(656) as *mut bool).write_unaligned(v480);
	(st.add(672) as *mut u32).write_unaligned(v1154);
	return 5;
}

/// `label_parents`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_label_parents_p0(cx, k, st),
		1 => b0_label_parents_p1(cx, k, st),
		2 => b0_label_parents_p2(cx, k, st),
		3 => b0_label_parents_p3(cx, k, st),
		4 => b0_label_parents_p4(cx, k, st),
		5 => b0_label_parents_p5(cx, k, st),
		6 => b0_label_parents_p6(cx, k, st),
		_ => 4294967295,
	}
}

/// `label_parents`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f0(cx: Cx, st: *mut u8) -> u32 {
	let mut v12: R<1>;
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
	let mut v26: u32;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v49: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v121: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v79: u32;
	let mut v84: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v188: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: u32;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v205: u64;
	let mut v206: u64;
	let mut v208: u32;
	let mut v210: u64;
	let mut v213: R<1>;
	let mut v214: u64;
	let mut v215: R<1>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v220: bool;
	let mut v223: R<1>;
	let mut v225: R<2>;
	let mut v226: u32;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v231: u64;
	let mut v233: u32;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v435: R<1>;
	let mut v241: u64;
	let mut v242: u64;
	let mut v244: u32;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v440: u32;
	let mut v253: R<1>;
	let mut v256: R<2>;
	let mut v258: bool;
	let mut v260: u64;
	let mut v262: u32;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v270: u64;
	let mut v271: u64;
	let mut v273: u32;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v285: R<2>;
	let mut v287: bool;
	let mut v289: u64;
	let mut v291: u32;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v299: u64;
	let mut v300: u64;
	let mut v302: u32;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v314: R<2>;
	let mut v316: bool;
	let mut v318: u64;
	let mut v320: u32;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v328: u64;
	let mut v329: u64;
	let mut v331: u32;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v339: R<2>;
	let mut v340: R<1>;
	let mut v343: R<2>;
	let mut v345: bool;
	let mut v347: u64;
	let mut v349: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v357: u64;
	let mut v358: u64;
	let mut v360: u32;
	let mut v363: R<2>;
	let mut v364: R<1>;
	let mut v367: R<1>;
	let mut v368: R<2>;
	let mut v369: R<1>;
	let mut v372: R<2>;
	let mut v374: bool;
	let mut v376: u64;
	let mut v378: u32;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v386: u64;
	let mut v387: u64;
	let mut v389: u32;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v401: R<2>;
	let mut v403: bool;
	let mut v405: u64;
	let mut v407: u32;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v415: u64;
	let mut v416: u64;
	let mut v418: u32;
	let mut v421: R<2>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v426: R<2>;
	let mut v427: R<1>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	'b5: {
		v12 = R([vdupq_n_u32(u32::MAX); 1]);
		v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(2) as u64);
		v16 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v30 = R([vdupq_n_u32(0); 1]);
		v31 = (cx.tg as u64).wrapping_add(0);
		v32 = (cx.tg as u64).wrapping_add(8192);
		v49 = 0u64;
		v56 = (((v15.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v15.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return 4294967295;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return 4294967295;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v89 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v90 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v91 = iota(cx.lid0);
	v92 = (cx.fp as u64).wrapping_add(12032);
	v93 = (cx.fp as u64).wrapping_add(31744);
	(((v93.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v93.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v93.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v93.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v93.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v93.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v21);
	(((v93.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v22);
	(((v93.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v93.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v24);
	v112 = (cx.fp as u64).wrapping_add(17152);
	core::ptr::copy((v93 as u64) as *const u8, (v112 as u64) as *mut u8, 72);
	v114 = (cx.fp as u64).wrapping_add(27136);
	core::ptr::copy((v112 as u64) as *const u8, (v114 as u64) as *mut u8, 72);
	v116 = (cx.fp as u64).wrapping_add(29952);
	core::ptr::copy((v114 as u64) as *const u8, (v116 as u64) as *mut u8, 72);
	v118 = (cx.fp as u64).wrapping_add(30024);
	v121 = (((v56 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v118 as u64)) as *mut u64).write_unaligned(v13.wrapping_add(((((v121 & ((!63u64)))) as u64))));
	v127 = (cx.fp as u64).wrapping_add(32768);
	core::ptr::copy((v116 as u64) as *const u8, (v127 as u64) as *mut u8, 80);
	v129 = (cx.fp as u64).wrapping_add(14592);
	core::ptr::copy((v127 as u64) as *const u8, (v129 as u64) as *mut u8, 80);
	core::ptr::copy((v129 as u64) as *const u8, (v92 as u64) as *mut u8, 80);
	if ((v56 == 0u32)) {
		return 4294967295;
	} else {
		(v136, v137, v138) = (v12, splat(v56 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v139 = any(&v136);
				if v139 {
					v182 = cgt_r(sub_r(v137, v138), splat(1u32 as u32));
					v183 = and_r(v136, v182);
					v184 = any(&v183);
					if v184 {
						v188 = R(core::array::from_fn(|r| vshlq_u32(add_r(v138, v137).0[r], vdupq_n_s32(-1))));
						v193 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v183, v188), 136);
						v194 = R(core::array::from_fn(|r| vshlq_u32(v193.0[r], vdupq_n_s32(-5))));
						v198 = cle_r(add_r(v194, mul_r(splat(2u32 as u32), v188)), v89);
						v199 = and_r(v183, v198);
						v200 = bic_r(v183, v198);
						v201 = bsl_r(v199, v188, v138);
						v202 = bsl_r(v200, v188, v137);
						(v136, v137, v138) = (v183, v202, v201);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v143 = add64(splat64(v13 as u64), mul64(cat_w(v138, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
				v145 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, v138, 136);
				v146 = R(core::array::from_fn(|r| vshlq_u32(v145.0[r], vdupq_n_s32(-5))));
				v148 = add_r(v146, mul_r(splat(2u32 as u32), v138));
				v150 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(4u64)) as *const u8, v138, 136);
				v151 = sub_r(v89, v148);
				v152 = cge_r(v89, v148);
				v153 = clt_r(v89, splat(v58 as u32));
				v154 = and_r(v152, v153);
				v155 = mul_r(v151, splat(32u32 as u32));
				v159 = ceq_r(and_r(v154, clt_r(v155, v150)), R([vdupq_n_u32(0); 1]));
				v160 = bic_r(v12, v159);
				v163 = cle_r(add_r(v155, splat(32u32 as u32)), v150);
				v164 = bic_r(v160, v163);
				v169 = bsl_r(v160, bsl_r(v164, sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v150, v155).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v171 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, v138, 136);
				v172 = v92.wrapping_add(64u64);
				v173 = (((v172 as u64)) as *const u64).read_unaligned();
				v175 = (((v173.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v177 = ceq_r(splat(v175 as u32), v171);
				v178 = any(&v177);
				if v178 {
					v205 = (((v92 as u64)) as *const u64).read_unaligned();
					v206 = (((v172 as u64)) as *const u64).read_unaligned();
					v208 = (((v206.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v210 = v205.wrapping_sub(((v208 as u64)));
					(v213, v214) = (v177, v210);
					break 'b20;
				} else {
					(v213, v214) = (v30, v49);
					break 'b20;
				}
			}
			'b23: {
				v215 = bic_r(v12, v213);
				if ((v175 == 0u32)) {
					v218 = bsl_w(v215, splat64(0u64 as u64), splat64(v214 as u64));
					v222 = v218;
					break 'b23;
				} else {
					v220 = any(&v215);
					if v220 {
						'b31: {
							v231 = (((v172 as u64)) as *const u64).read_unaligned();
							v233 = (((v231.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v235 = ceq_r(splat(v233 as u32), v171);
							v236 = and_r(v215, v235);
							v237 = any(&v236);
							if v237 {
								v241 = (((v92.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v242 = (((v172 as u64)) as *const u64).read_unaligned();
								v244 = (((v242.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v247 = bsl_w(v236, splat64(v241.wrapping_sub(((v244 as u64))) as u64), splat64(v214 as u64));
								v248 = orr_r(v213, v236);
								(v251, v252) = (v248, v247);
								break 'b31;
							} else {
								(v251, v252) = (v213, splat64(v214 as u64));
								break 'b31;
							}
						}
						v253 = bic_r(v215, v251);
						if ((v233 == 0u32)) {
							v256 = bsl_w(v253, splat64(0u64 as u64), v252);
							v222 = v256;
							break 'b23;
						} else {
							v258 = any(&v253);
							if v258 {
								'b38: {
									v260 = (((v172 as u64)) as *const u64).read_unaligned();
									v262 = (((v260.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v264 = ceq_r(splat(v262 as u32), v171);
									v265 = and_r(v253, v264);
									v266 = any(&v265);
									if v266 {
										v270 = (((v92.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v271 = (((v172 as u64)) as *const u64).read_unaligned();
										v273 = (((v271.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v276 = bsl_w(v265, splat64(v270.wrapping_sub(((v273 as u64))) as u64), v252);
										v277 = orr_r(v251, v265);
										(v280, v281) = (v277, v276);
										break 'b38;
									} else {
										(v280, v281) = (v251, v252);
										break 'b38;
									}
								}
								v282 = bic_r(v253, v280);
								if ((v262 == 0u32)) {
									v285 = bsl_w(v282, splat64(0u64 as u64), v281);
									v222 = v285;
									break 'b23;
								} else {
									v287 = any(&v282);
									if v287 {
										'b45: {
											v289 = (((v172 as u64)) as *const u64).read_unaligned();
											v291 = (((v289.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v293 = ceq_r(splat(v291 as u32), v171);
											v294 = and_r(v282, v293);
											v295 = any(&v294);
											if v295 {
												v299 = (((v92.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v300 = (((v172 as u64)) as *const u64).read_unaligned();
												v302 = (((v300.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v305 = bsl_w(v294, splat64(v299.wrapping_sub(((v302 as u64))) as u64), v281);
												v306 = orr_r(v280, v294);
												(v309, v310) = (v306, v305);
												break 'b45;
											} else {
												(v309, v310) = (v280, v281);
												break 'b45;
											}
										}
										v311 = bic_r(v282, v309);
										if ((v291 == 0u32)) {
											v314 = bsl_w(v311, splat64(0u64 as u64), v310);
											v222 = v314;
											break 'b23;
										} else {
											v316 = any(&v311);
											if v316 {
												'b52: {
													v318 = (((v172 as u64)) as *const u64).read_unaligned();
													v320 = (((v318.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v322 = ceq_r(splat(v320 as u32), v171);
													v323 = and_r(v311, v322);
													v324 = any(&v323);
													if v324 {
														v328 = (((v92.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v329 = (((v172 as u64)) as *const u64).read_unaligned();
														v331 = (((v329.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v334 = bsl_w(v323, splat64(v328.wrapping_sub(((v331 as u64))) as u64), v310);
														v335 = orr_r(v309, v323);
														(v338, v339) = (v335, v334);
														break 'b52;
													} else {
														(v338, v339) = (v309, v310);
														break 'b52;
													}
												}
												v340 = bic_r(v311, v338);
												if ((v320 == 0u32)) {
													v343 = bsl_w(v340, splat64(0u64 as u64), v339);
													v222 = v343;
													break 'b23;
												} else {
													v345 = any(&v340);
													if v345 {
														'b59: {
															v347 = (((v172 as u64)) as *const u64).read_unaligned();
															v349 = (((v347.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v351 = ceq_r(splat(v349 as u32), v171);
															v352 = and_r(v340, v351);
															v353 = any(&v352);
															if v353 {
																v357 = (((v92.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v358 = (((v172 as u64)) as *const u64).read_unaligned();
																v360 = (((v358.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v363 = bsl_w(v352, splat64(v357.wrapping_sub(((v360 as u64))) as u64), v339);
																v364 = orr_r(v338, v352);
																(v367, v368) = (v364, v363);
																break 'b59;
															} else {
																(v367, v368) = (v338, v339);
																break 'b59;
															}
														}
														v369 = bic_r(v340, v367);
														if ((v349 == 0u32)) {
															v372 = bsl_w(v369, splat64(0u64 as u64), v368);
															v222 = v372;
															break 'b23;
														} else {
															v374 = any(&v369);
															if v374 {
																'b66: {
																	v376 = (((v172 as u64)) as *const u64).read_unaligned();
																	v378 = (((v376.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v380 = ceq_r(splat(v378 as u32), v171);
																	v381 = and_r(v369, v380);
																	v382 = any(&v381);
																	if v382 {
																		v386 = (((v92.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v387 = (((v172 as u64)) as *const u64).read_unaligned();
																		v389 = (((v387.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v392 = bsl_w(v381, splat64(v386.wrapping_sub(((v389 as u64))) as u64), v368);
																		v393 = orr_r(v367, v381);
																		(v396, v397) = (v393, v392);
																		break 'b66;
																	} else {
																		(v396, v397) = (v367, v368);
																		break 'b66;
																	}
																}
																v398 = bic_r(v369, v396);
																if ((v378 == 0u32)) {
																	v401 = bsl_w(v398, splat64(0u64 as u64), v397);
																	v222 = v401;
																	break 'b23;
																} else {
																	v403 = any(&v398);
																	if v403 {
																		'b73: {
																			v405 = (((v172 as u64)) as *const u64).read_unaligned();
																			v407 = (((v405.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v409 = ceq_r(splat(v407 as u32), v171);
																			v410 = and_r(v398, v409);
																			v411 = any(&v410);
																			if v411 {
																				v415 = (((v92.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v416 = (((v172 as u64)) as *const u64).read_unaligned();
																				v418 = (((v416.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v421 = bsl_w(v410, splat64(v415.wrapping_sub(((v418 as u64))) as u64), v397);
																				v422 = orr_r(v396, v410);
																				(v425, v426) = (v422, v421);
																				break 'b73;
																			} else {
																				(v425, v426) = (v396, v397);
																				break 'b73;
																			}
																		}
																		v427 = bic_r(v398, v425);
																		if ((v407 == 0u32)) {
																			v430 = bsl_w(v427, splat64(0u64 as u64), v426);
																			v222 = v430;
																			break 'b23;
																		} else {
																			v432 = bsl_w(v427, splat64(0u64 as u64), v426);
																			v222 = v432;
																			break 'b23;
																		}
																	} else {
																		v222 = v397;
																		break 'b23;
																	}
																}
															} else {
																v222 = v368;
																break 'b23;
															}
														}
													} else {
														v222 = v339;
														break 'b23;
													}
												}
											} else {
												v222 = v310;
												break 'b23;
											}
										}
									} else {
										v222 = v281;
										break 'b23;
									}
								}
							} else {
								v222 = v252;
								break 'b23;
							}
						}
					} else {
						v222 = splat64(v214 as u64);
						break 'b23;
					}
				}
			}
			'b30: {
				v223 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, v138, 136);
				v225 = add64(v222, cat_w(v223, R([vdupq_n_u32(0); 1])));
				v226 = v90.wrapping_mul(64u32);
				v228 = ceq_r(v91, splat(0u32 as u32));
				v229 = any(&v228);
				if v229 {
					{ let a = [(v32.wrapping_add(1024u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = [0; 16]; let b = bits(&v228); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(688) as *mut u32).write_unaligned(v56);
			(st.add(704) as *mut u64).write_unaligned(v92);
			(st.add(720) as *mut R<2>).write_unaligned(v143);
			(st.add(848) as *mut R<1>).write_unaligned(v148);
			(st.add(912) as *mut R<1>).write_unaligned(v153);
			(st.add(976) as *mut R<1>).write_unaligned(v155);
			(st.add(1040) as *mut R<1>).write_unaligned(v169);
			(st.add(1104) as *mut u64).write_unaligned(v172);
			(st.add(1120) as *mut R<2>).write_unaligned(v225);
			(st.add(1248) as *mut u32).write_unaligned(v226);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(438, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f1(cx: Cx, st: *mut u8) -> u32 {
	let mut v56: u32;
	let mut v92: u64;
	let mut v143: R<2>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v169: R<1>;
	let mut v172: u64;
	let mut v225: R<2>;
	let mut v226: u32;
	let mut v91: R<1>;
	let mut v31: u64;
	let mut v12: R<1>;
	let mut v32: u64;
	let mut v440: u32;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v450: u64;
	let mut v451: u64;
	let mut v452: R<1>;
	let mut v453: u64;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: u64;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v465: R<1>;
	let mut v475: R<2>;
	let mut v479: R<2>;
	let mut v477: R<2>;
	let mut v466: u32;
	let mut v472: u32;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v685: u32;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v520: R<2>;
	let mut v526: bool;
	let mut v528: u64;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: u64;
	let mut v533: R<1>;
	let mut v534: bool;
	let mut v537: R<1>;
	let mut v538: u64;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: u64;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v597: R<1>;
	let mut v598: R<2>;
	let mut v550: R<2>;
	let mut v554: R<2>;
	let mut v552: R<2>;
	let mut v599: bool;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v560: R<2>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v604: u64;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: bool;
	let mut v566: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v612: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v602: R<1>;
	let mut v577: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<2>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v594: R<2>;
	let mut v620: R<1>;
	let mut v621: u64;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: u64;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v633: R<2>;
	let mut v636: R<2>;
	let mut v640: R<2>;
	let mut v638: R<2>;
	let mut v634: R<2>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v646: R<2>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v652: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<2>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: bool;
	let mut v663: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<2>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v679: R<2>;
	v91 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = R([vdupq_n_u32(u32::MAX); 1]);
	v32 = (cx.tg as u64).wrapping_add(8192);
	v56 = (st.add(688) as *const u32).read_unaligned();
	v92 = (st.add(704) as *const u64).read_unaligned();
	v143 = (st.add(720) as *const R<2>).read_unaligned();
	v148 = (st.add(848) as *const R<1>).read_unaligned();
	v153 = (st.add(912) as *const R<1>).read_unaligned();
	v155 = (st.add(976) as *const R<1>).read_unaligned();
	v169 = (st.add(1040) as *const R<1>).read_unaligned();
	v172 = (st.add(1104) as *const u64).read_unaligned();
	v225 = (st.add(1120) as *const R<2>).read_unaligned();
	v226 = (st.add(1248) as *const u32).read_unaligned();
	v440 = 0u32;
	'l1: loop {
		'b6: {
			v441 = add_r(v155, splat(v440 as u32));
			v444 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((v440 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v447 = and_r(v444, cgt_r(v441, splat(0u32 as u32)));
			v448 = any(&v447);
			if v448 {
				'b7: {
					v450 = v92.wrapping_add(72u64);
					v451 = (((v450 as u64)) as *const u64).read_unaligned();
					v452 = sub_r(v441, splat(1u32 as u32));
					v453 = (l64(v225)[first(&v447) & 15] as u64);
					v455 = eq64(v225, splat64(v453 as u64));
					v456 = bic_r(v447, v455);
					v457 = (l64(v143)[first(&v447) & 15] as u64);
					v459 = eq64(v143, splat64(v457 as u64));
					v460 = bic_r(v447, v459);
					v461 = orr_r(v456, v460);
					v462 = any(&v461);
					if v462 {
						v475 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v447, v225, v143, v451, 0u32, v452);
						v479 = v475;
						break 'b7;
					} else {
						v477 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v447, v453, v457, v451, 0u32, v452);
						v479 = v477;
						break 'b7;
					}
				}
				v480 = lo::<1, 2>(v479);
				v483 = ceq_r(and_r(v480, splat(1u32 as u32)), splat(0u32 as u32));
				v484 = bic_r(v447, v483);
				v487 = cne_r(and_r(v480, splat(2u32 as u32)), splat(0u32 as u32));
				v488 = bic_r(v484, v487);
				v490 = sub_r(v441, R(core::array::from_fn(|r| vshlq_u32(v480.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))));
				v494 = bsl_r(v447, bsl_r(v484, bsl_r(v488, orr_r(splat(2147483648u32 as u32), v490), v490), v452), splat(4294967295u32 as u32));
				v496 = cne_r(and_r(v494, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v497 = v496;
				v498 = and_r(v447, v497);
				v500 = and_r(v494, splat(((!2147483648u32)) as u32));
				v505 = and_r(v496, clt_r(add_r(v148, R(core::array::from_fn(|r| vshlq_u32(v500.0[r], vdupq_n_s32(-5))))), splat(v226 as u32)));
				v506 = and_r(v447, v505);
				v507 = any(&v506);
				if v507 {
					'b14: {
						v510 = { let b = bits(&v506); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v512 = clt_r(v510, splat(256u32 as u32));
						v513 = and_r(v506, v512);
						v514 = bic_r(v506, v512);
						v515 = any(&v513);
						if v515 {
							v520 = add64(splat64(v32 as u64), mul64(cat_w(v510, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							{ let (v, ix, km): (R<1>, R<1>, R<1>) = (add_r(mul_r(v91, splat(32u32 as u32)), splat(v440 as u32)), v510, v513); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					v526 = any(&v514);
					if v526 {
						'b21: {
							v528 = (((v450 as u64)) as *const u64).read_unaligned();
							v530 = ceq_r(v500, splat(0u32 as u32));
							v531 = and_r(v514, v530);
							v532 = (4294967295u32 as u64);
							v533 = bic_r(v514, v531);
							v534 = any(&v533);
							if v534 {
								'b22: {
									v537 = sub_r(v500, splat(1u32 as u32));
									v538 = (l64(v225)[first(&v533) & 15] as u64);
									v540 = eq64(v225, splat64(v538 as u64));
									v541 = bic_r(v533, v540);
									v542 = (l64(v143)[first(&v533) & 15] as u64);
									v544 = eq64(v143, splat64(v542 as u64));
									v545 = bic_r(v533, v544);
									v546 = orr_r(v541, v545);
									v547 = any(&v546);
									if v547 {
										v550 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v533, v225, v143, v528, 0u32, v537);
										v554 = v550;
										break 'b22;
									} else {
										v552 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v533, v538, v542, v528, 0u32, v537);
										v554 = v552;
										break 'b22;
									}
								}
								v557 = eq64(and_r(v554, splat64(1u64 as u64)), splat64(0u64 as u64));
								v558 = and_r(v533, v557);
								v560 = bsl_w(v558, cat_w(v537, R([vdupq_n_u32(0); 1])), splat64(v532 as u64));
								v561 = orr_r(v531, v558);
								v562 = bic_r(v533, v561);
								v563 = any(&v562);
								if v563 {
									v566 = lo::<1, 2>(shr64(v554, (2u64 as u32) % 64));
									v569 = cge_r(sub_r(v566, splat(1u32 as u32)), v500);
									v570 = and_r(v562, v569);
									v571 = bsl_w(v570, splat64(v532 as u64), v560);
									v572 = orr_r(v561, v570);
									v573 = bic_r(v562, v572);
									v574 = any(&v573);
									if v574 {
										v577 = sub_r(v500, v566);
										v580 = ne64(and_r(v554, splat64(2u64 as u64)), splat64(0u64 as u64));
										v581 = and_r(v573, v580);
										v582 = cat_w(v577, R([vdupq_n_u32(0); 1]));
										v583 = bsl_w(v581, v582, v571);
										v584 = orr_r(v572, v581);
										v585 = bic_r(v573, v584);
										v587 = ceq_r(v577, splat(0u32 as u32));
										v588 = and_r(v585, v587);
										v589 = bsl_w(v588, splat64(v532 as u64), v583);
										v590 = orr_r(v584, v588);
										v591 = bic_r(v585, v590);
										v594 = bsl_w(v591, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v582), v589);
										(v597, v598) = (v514, v594);
										break 'b21;
									} else {
										(v597, v598) = (v514, v571);
										break 'b21;
									}
								} else {
									(v597, v598) = (v514, v560);
									break 'b21;
								}
							} else {
								(v597, v598) = (v514, splat64(v532 as u64));
								break 'b21;
							}
						}
						'l21: loop {
							'b29: {
								v599 = any(&v597);
								if v599 {
									v604 = 1u64.wrapping_shl(32u64 as u32);
									v607 = ne64(and_r(v598, splat64(v604 as u64)), splat64(0u64 as u64));
									v608 = and_r(v597, v607);
									v609 = any(&v608);
									if v609 {
										'b36: {
											v612 = lo::<1, 2>(v598);
											v614 = ceq_r(v612, splat(0u32 as u32));
											v615 = and_r(v608, v614);
											v616 = bic_r(v608, v615);
											v617 = any(&v616);
											if v617 {
												'b37: {
													v620 = sub_r(v612, splat(1u32 as u32));
													v621 = (l64(v225)[first(&v616) & 15] as u64);
													v623 = eq64(v225, splat64(v621 as u64));
													v624 = bic_r(v616, v623);
													v625 = (l64(v143)[first(&v616) & 15] as u64);
													v627 = eq64(v143, splat64(v625 as u64));
													v628 = bic_r(v616, v627);
													v629 = orr_r(v624, v628);
													v630 = any(&v629);
													if v630 {
														v636 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v616, v225, v143, v528, 0u32, v620);
														v640 = v636;
														break 'b37;
													} else {
														v638 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v616, v621, v625, v528, 0u32, v620);
														v640 = v638;
														break 'b37;
													}
												}
												v643 = eq64(and_r(v640, splat64(1u64 as u64)), splat64(0u64 as u64));
												v644 = and_r(v616, v643);
												v646 = bsl_w(v644, cat_w(v620, R([vdupq_n_u32(0); 1])), splat64(v532 as u64));
												v647 = orr_r(v615, v644);
												v648 = bic_r(v616, v647);
												v649 = any(&v648);
												if v649 {
													v652 = lo::<1, 2>(shr64(v640, (2u64 as u32) % 64));
													v655 = cge_r(sub_r(v652, splat(1u32 as u32)), v612);
													v656 = and_r(v648, v655);
													v657 = bsl_w(v656, splat64(v532 as u64), v646);
													v658 = orr_r(v647, v656);
													v659 = bic_r(v648, v658);
													v660 = any(&v659);
													if v660 {
														v663 = sub_r(v612, v652);
														v666 = ne64(and_r(v640, splat64(2u64 as u64)), splat64(0u64 as u64));
														v667 = and_r(v659, v666);
														v668 = cat_w(v663, R([vdupq_n_u32(0); 1]));
														v669 = bsl_w(v667, v668, v657);
														v670 = orr_r(v658, v667);
														v671 = bic_r(v659, v670);
														v673 = ceq_r(v663, splat(0u32 as u32));
														v674 = and_r(v671, v673);
														v675 = bsl_w(v674, splat64(v532 as u64), v669);
														v676 = orr_r(v670, v674);
														v677 = bic_r(v671, v676);
														v679 = bsl_w(v677, orr_r(splat64(v604 as u64), v668), v675);
														v633 = v679;
														break 'b36;
													} else {
														v633 = v657;
														break 'b36;
													}
												} else {
													v633 = v646;
													break 'b36;
												}
											} else {
												v633 = splat64(v532 as u64);
												break 'b36;
											}
										}
										v634 = bsl_w(v608, v633, v598);
										(v597, v598) = (v608, v634);
										continue 'l21;
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
							v602 = bsl_r(v514, (lo::<1, 2>(v598)), v494);
							v465 = v602;
							break 'b6;
						}
					} else {
						v465 = v494;
						break 'b6;
					}
				} else {
					v465 = v494;
					break 'b6;
				}
			} else {
				v465 = splat(4294967295u32 as u32);
				break 'b6;
			}
		}
		v466 = v440.wrapping_mul(64u32);
		{ let v: R<1> = v465; for r in 0..1 { vst1q_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v466 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r]); } }
		v472 = v440.wrapping_add(1u32);
		if ((v472 < 32u32)) {
			v440 = v472;
			continue 'l1;
		} else {
			(st.add(688) as *mut u32).write_unaligned(v56);
			(st.add(704) as *mut u64).write_unaligned(v92);
			(st.add(848) as *mut R<1>).write_unaligned(v148);
			(st.add(912) as *mut R<1>).write_unaligned(v153);
			(st.add(1104) as *mut u64).write_unaligned(v172);
			(st.add(1248) as *mut u32).write_unaligned(v226);
			return 2;
		}
	}
}

/// `label_parents`'s region 2 (Split(683, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f2(cx: Cx, st: *mut u8) -> u32 {
	let mut v56: u32;
	let mut v92: u64;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v172: u64;
	let mut v226: u32;
	let mut v32: u64;
	let mut v12: R<1>;
	let mut v91: R<1>;
	let mut v13: u64;
	let mut v31: u64;
	let mut v30: R<1>;
	let mut v49: u64;
	let mut v685: u32;
	let mut v690: u32;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: bool;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v1145: u32;
	let mut v715: bool;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: bool;
	let mut v744: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v719: R<2>;
	let mut v722: R<1>;
	let mut v725: R<2>;
	let mut v727: R<1>;
	let mut v728: u64;
	let mut v730: u32;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v761: u64;
	let mut v762: u64;
	let mut v764: u32;
	let mut v766: u64;
	let mut v769: R<1>;
	let mut v770: u64;
	let mut v771: R<1>;
	let mut v774: R<2>;
	let mut v778: R<2>;
	let mut v776: bool;
	let mut v779: R<1>;
	let mut v781: R<2>;
	let mut v783: u64;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: u64;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v794: u64;
	let mut v796: u32;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: bool;
	let mut v997: R<1>;
	let mut v998: u64;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1002: u64;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: bool;
	let mut v1057: R<1>;
	let mut v1058: R<2>;
	let mut v804: u64;
	let mut v805: u64;
	let mut v807: u32;
	let mut v810: R<2>;
	let mut v811: R<1>;
	let mut v814: R<1>;
	let mut v815: R<2>;
	let mut v1010: R<2>;
	let mut v1014: R<2>;
	let mut v1012: R<2>;
	let mut v1059: bool;
	let mut v816: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1020: R<2>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1023: bool;
	let mut v1064: u64;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1069: bool;
	let mut v819: R<2>;
	let mut v821: bool;
	let mut v1026: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<2>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: bool;
	let mut v1072: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1077: bool;
	let mut v823: u64;
	let mut v825: u32;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v1037: R<1>;
	let mut v1040: R<1>;
	let mut v1041: R<1>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<2>;
	let mut v1050: R<1>;
	let mut v1051: R<1>;
	let mut v1054: R<2>;
	let mut v1080: R<1>;
	let mut v1081: u64;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: u64;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1090: bool;
	let mut v1093: R<2>;
	let mut v1142: R<1>;
	let mut v833: u64;
	let mut v834: u64;
	let mut v836: u32;
	let mut v839: R<2>;
	let mut v840: R<1>;
	let mut v843: R<1>;
	let mut v844: R<2>;
	let mut v1096: R<2>;
	let mut v1100: R<2>;
	let mut v1098: R<2>;
	let mut v1094: R<2>;
	let mut v845: R<1>;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1106: R<2>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1109: bool;
	let mut v848: R<2>;
	let mut v850: bool;
	let mut v1112: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<2>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1120: bool;
	let mut v852: u64;
	let mut v854: u32;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: bool;
	let mut v1123: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<2>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1139: R<2>;
	let mut v862: u64;
	let mut v863: u64;
	let mut v865: u32;
	let mut v868: R<2>;
	let mut v869: R<1>;
	let mut v872: R<1>;
	let mut v873: R<2>;
	let mut v874: R<1>;
	let mut v877: R<2>;
	let mut v879: bool;
	let mut v881: u64;
	let mut v883: u32;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: bool;
	let mut v891: u64;
	let mut v892: u64;
	let mut v894: u32;
	let mut v897: R<2>;
	let mut v898: R<1>;
	let mut v901: R<1>;
	let mut v902: R<2>;
	let mut v903: R<1>;
	let mut v906: R<2>;
	let mut v908: bool;
	let mut v910: u64;
	let mut v912: u32;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: bool;
	let mut v920: u64;
	let mut v921: u64;
	let mut v923: u32;
	let mut v926: R<2>;
	let mut v927: R<1>;
	let mut v930: R<1>;
	let mut v931: R<2>;
	let mut v932: R<1>;
	let mut v935: R<2>;
	let mut v937: bool;
	let mut v939: u64;
	let mut v941: u32;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: bool;
	let mut v949: u64;
	let mut v950: u64;
	let mut v952: u32;
	let mut v955: R<2>;
	let mut v956: R<1>;
	let mut v959: R<1>;
	let mut v960: R<2>;
	let mut v961: R<1>;
	let mut v964: R<2>;
	let mut v966: bool;
	let mut v968: u64;
	let mut v970: u32;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: bool;
	let mut v978: u64;
	let mut v979: u64;
	let mut v981: u32;
	let mut v984: R<2>;
	let mut v985: R<1>;
	let mut v988: R<1>;
	let mut v989: R<2>;
	let mut v990: R<1>;
	let mut v993: R<2>;
	let mut v995: R<2>;
	v32 = (cx.tg as u64).wrapping_add(8192);
	v12 = R([vdupq_n_u32(u32::MAX); 1]);
	v91 = iota(cx.lid0);
	v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v31 = (cx.tg as u64).wrapping_add(0);
	v30 = R([vdupq_n_u32(0); 1]);
	v49 = 0u64;
	v56 = (st.add(688) as *const u32).read_unaligned();
	v92 = (st.add(704) as *const u64).read_unaligned();
	v148 = (st.add(848) as *const R<1>).read_unaligned();
	v153 = (st.add(912) as *const R<1>).read_unaligned();
	v172 = (st.add(1104) as *const u64).read_unaligned();
	v226 = (st.add(1248) as *const u32).read_unaligned();
	'b3: {
		v685 = (if true { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v685 < 256u32)) {
			v690 = v685;
			break 'b3;
		} else {
			v690 = 256u32;
			break 'b3;
		}
	}
	(v692, v693) = (v12, v91);
	'l4: loop {
		'b9: {
			v694 = any(&v692);
			if v694 {
				v699 = clt_r(v693, splat(v690 as u32));
				v700 = and_r(v692, v699);
				v701 = any(&v700);
				if v701 {
					v707 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v32 as u64))) as *const u32, v693.0[r], v700.0[r])));
					v708 = R(core::array::from_fn(|r| vshlq_u32(v707.0[r], vdupq_n_s32(-5))));
					v709 = add_r(splat(v226 as u32), v708);
					(v712, v713, v714) = (v700, splat(v56 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v715 = any(&v712);
							if v715 {
								v738 = cgt_r(sub_r(v713, v714), splat(1u32 as u32));
								v739 = and_r(v712, v738);
								v740 = any(&v739);
								if v740 {
									v744 = R(core::array::from_fn(|r| vshlq_u32(add_r(v714, v713).0[r], vdupq_n_s32(-1))));
									v749 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v739, v744), 136);
									v750 = R(core::array::from_fn(|r| vshlq_u32(v749.0[r], vdupq_n_s32(-5))));
									v754 = cle_r(add_r(v750, mul_r(splat(2u32 as u32), v744)), v709);
									v755 = and_r(v739, v754);
									v756 = bic_r(v739, v754);
									v757 = bsl_r(v755, v744, v714);
									v758 = bsl_r(v756, v744, v713);
									(v712, v713, v714) = (v739, v758, v757);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v719 = add64(splat64(v13 as u64), mul64(cat_w(v714, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
							v722 = add_r(mul_r(and_r(v707, splat(31)), splat(64u32 as u32)), v708);
							v725 = add64(splat64(v31 as u64), mul64(cat_w(v722, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v727 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v700, v714), 136);
							v728 = (((v172 as u64)) as *const u64).read_unaligned();
							v730 = (((v728.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v732 = ceq_r(splat(v730 as u32), v727);
							v733 = and_r(v700, v732);
							v734 = any(&v733);
							if v734 {
								v761 = (((v92 as u64)) as *const u64).read_unaligned();
								v762 = (((v172 as u64)) as *const u64).read_unaligned();
								v764 = (((v762.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v766 = v761.wrapping_sub(((v764 as u64)));
								(v769, v770) = (v733, v766);
								break 'b18;
							} else {
								(v769, v770) = (v30, v49);
								break 'b18;
							}
						}
						'b21: {
							v771 = bic_r(v700, v769);
							if ((v730 == 0u32)) {
								v774 = bsl_w(v771, splat64(0u64 as u64), splat64(v770 as u64));
								v778 = v774;
								break 'b21;
							} else {
								v776 = any(&v771);
								if v776 {
									'b31: {
										v794 = (((v172 as u64)) as *const u64).read_unaligned();
										v796 = (((v794.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v798 = ceq_r(splat(v796 as u32), v727);
										v799 = and_r(v771, v798);
										v800 = any(&v799);
										if v800 {
											v804 = (((v92.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
											v805 = (((v172 as u64)) as *const u64).read_unaligned();
											v807 = (((v805.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v810 = bsl_w(v799, splat64(v804.wrapping_sub(((v807 as u64))) as u64), splat64(v770 as u64));
											v811 = orr_r(v769, v799);
											(v814, v815) = (v811, v810);
											break 'b31;
										} else {
											(v814, v815) = (v769, splat64(v770 as u64));
											break 'b31;
										}
									}
									v816 = bic_r(v771, v814);
									if ((v796 == 0u32)) {
										v819 = bsl_w(v816, splat64(0u64 as u64), v815);
										v778 = v819;
										break 'b21;
									} else {
										v821 = any(&v816);
										if v821 {
											'b55: {
												v823 = (((v172 as u64)) as *const u64).read_unaligned();
												v825 = (((v823.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v827 = ceq_r(splat(v825 as u32), v727);
												v828 = and_r(v816, v827);
												v829 = any(&v828);
												if v829 {
													v833 = (((v92.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
													v834 = (((v172 as u64)) as *const u64).read_unaligned();
													v836 = (((v834.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v839 = bsl_w(v828, splat64(v833.wrapping_sub(((v836 as u64))) as u64), v815);
													v840 = orr_r(v814, v828);
													(v843, v844) = (v840, v839);
													break 'b55;
												} else {
													(v843, v844) = (v814, v815);
													break 'b55;
												}
											}
											v845 = bic_r(v816, v843);
											if ((v825 == 0u32)) {
												v848 = bsl_w(v845, splat64(0u64 as u64), v844);
												v778 = v848;
												break 'b21;
											} else {
												v850 = any(&v845);
												if v850 {
													'b67: {
														v852 = (((v172 as u64)) as *const u64).read_unaligned();
														v854 = (((v852.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v856 = ceq_r(splat(v854 as u32), v727);
														v857 = and_r(v845, v856);
														v858 = any(&v857);
														if v858 {
															v862 = (((v92.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
															v863 = (((v172 as u64)) as *const u64).read_unaligned();
															v865 = (((v863.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v868 = bsl_w(v857, splat64(v862.wrapping_sub(((v865 as u64))) as u64), v844);
															v869 = orr_r(v843, v857);
															(v872, v873) = (v869, v868);
															break 'b67;
														} else {
															(v872, v873) = (v843, v844);
															break 'b67;
														}
													}
													v874 = bic_r(v845, v872);
													if ((v854 == 0u32)) {
														v877 = bsl_w(v874, splat64(0u64 as u64), v873);
														v778 = v877;
														break 'b21;
													} else {
														v879 = any(&v874);
														if v879 {
															'b74: {
																v881 = (((v172 as u64)) as *const u64).read_unaligned();
																v883 = (((v881.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v885 = ceq_r(splat(v883 as u32), v727);
																v886 = and_r(v874, v885);
																v887 = any(&v886);
																if v887 {
																	v891 = (((v92.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
																	v892 = (((v172 as u64)) as *const u64).read_unaligned();
																	v894 = (((v892.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v897 = bsl_w(v886, splat64(v891.wrapping_sub(((v894 as u64))) as u64), v873);
																	v898 = orr_r(v872, v886);
																	(v901, v902) = (v898, v897);
																	break 'b74;
																} else {
																	(v901, v902) = (v872, v873);
																	break 'b74;
																}
															}
															v903 = bic_r(v874, v901);
															if ((v883 == 0u32)) {
																v906 = bsl_w(v903, splat64(0u64 as u64), v902);
																v778 = v906;
																break 'b21;
															} else {
																v908 = any(&v903);
																if v908 {
																	'b81: {
																		v910 = (((v172 as u64)) as *const u64).read_unaligned();
																		v912 = (((v910.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v914 = ceq_r(splat(v912 as u32), v727);
																		v915 = and_r(v903, v914);
																		v916 = any(&v915);
																		if v916 {
																			v920 = (((v92.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																			v921 = (((v172 as u64)) as *const u64).read_unaligned();
																			v923 = (((v921.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v926 = bsl_w(v915, splat64(v920.wrapping_sub(((v923 as u64))) as u64), v902);
																			v927 = orr_r(v901, v915);
																			(v930, v931) = (v927, v926);
																			break 'b81;
																		} else {
																			(v930, v931) = (v901, v902);
																			break 'b81;
																		}
																	}
																	v932 = bic_r(v903, v930);
																	if ((v912 == 0u32)) {
																		v935 = bsl_w(v932, splat64(0u64 as u64), v931);
																		v778 = v935;
																		break 'b21;
																	} else {
																		v937 = any(&v932);
																		if v937 {
																			'b88: {
																				v939 = (((v172 as u64)) as *const u64).read_unaligned();
																				v941 = (((v939.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v943 = ceq_r(splat(v941 as u32), v727);
																				v944 = and_r(v932, v943);
																				v945 = any(&v944);
																				if v945 {
																					v949 = (((v92.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																					v950 = (((v172 as u64)) as *const u64).read_unaligned();
																					v952 = (((v950.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v955 = bsl_w(v944, splat64(v949.wrapping_sub(((v952 as u64))) as u64), v931);
																					v956 = orr_r(v930, v944);
																					(v959, v960) = (v956, v955);
																					break 'b88;
																				} else {
																					(v959, v960) = (v930, v931);
																					break 'b88;
																				}
																			}
																			v961 = bic_r(v932, v959);
																			if ((v941 == 0u32)) {
																				v964 = bsl_w(v961, splat64(0u64 as u64), v960);
																				v778 = v964;
																				break 'b21;
																			} else {
																				v966 = any(&v961);
																				if v966 {
																					'b95: {
																						v968 = (((v172 as u64)) as *const u64).read_unaligned();
																						v970 = (((v968.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v972 = ceq_r(splat(v970 as u32), v727);
																						v973 = and_r(v961, v972);
																						v974 = any(&v973);
																						if v974 {
																							v978 = (((v92.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																							v979 = (((v172 as u64)) as *const u64).read_unaligned();
																							v981 = (((v979.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v984 = bsl_w(v973, splat64(v978.wrapping_sub(((v981 as u64))) as u64), v960);
																							v985 = orr_r(v959, v973);
																							(v988, v989) = (v985, v984);
																							break 'b95;
																						} else {
																							(v988, v989) = (v959, v960);
																							break 'b95;
																						}
																					}
																					v990 = bic_r(v961, v988);
																					if ((v970 == 0u32)) {
																						v993 = bsl_w(v990, splat64(0u64 as u64), v989);
																						v778 = v993;
																						break 'b21;
																					} else {
																						v995 = bsl_w(v990, splat64(0u64 as u64), v989);
																						v778 = v995;
																						break 'b21;
																					}
																				} else {
																					v778 = v960;
																					break 'b21;
																				}
																			}
																		} else {
																			v778 = v931;
																			break 'b21;
																		}
																	}
																} else {
																	v778 = v902;
																	break 'b21;
																}
															}
														} else {
															v778 = v873;
															break 'b21;
														}
													}
												} else {
													v778 = v844;
													break 'b21;
												}
											}
										} else {
											v778 = v815;
											break 'b21;
										}
									}
								} else {
									v778 = splat64(v770 as u64);
									break 'b21;
								}
							}
						}
						'b30: {
							v779 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v700, v714), 136);
							v781 = add64(v778, cat_w(v779, R([vdupq_n_u32(0); 1])));
							v783 = (((v92.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
							v784 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v722.0[r], v700.0[r])));
							v786 = and_r(v784, splat(((!2147483648u32)) as u32));
							v788 = ceq_r(v786, splat(0u32 as u32));
							v789 = and_r(v700, v788);
							v790 = (4294967295u32 as u64);
							v791 = bic_r(v700, v789);
							v792 = any(&v791);
							if v792 {
								'b32: {
									v997 = sub_r(v786, splat(1u32 as u32));
									v998 = (l64(v781)[first(&v791) & 15] as u64);
									v1000 = eq64(v781, splat64(v998 as u64));
									v1001 = bic_r(v791, v1000);
									v1002 = (l64(v719)[first(&v791) & 15] as u64);
									v1004 = eq64(v719, splat64(v1002 as u64));
									v1005 = bic_r(v791, v1004);
									v1006 = orr_r(v1001, v1005);
									v1007 = any(&v1006);
									if v1007 {
										v1010 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v791, v781, v719, v783, 0u32, v997);
										v1014 = v1010;
										break 'b32;
									} else {
										v1012 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v791, v998, v1002, v783, 0u32, v997);
										v1014 = v1012;
										break 'b32;
									}
								}
								v1017 = eq64(and_r(v1014, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1018 = and_r(v791, v1017);
								v1020 = bsl_w(v1018, cat_w(v997, R([vdupq_n_u32(0); 1])), splat64(v790 as u64));
								v1021 = orr_r(v789, v1018);
								v1022 = bic_r(v791, v1021);
								v1023 = any(&v1022);
								if v1023 {
									v1026 = lo::<1, 2>(shr64(v1014, (2u64 as u32) % 64));
									v1029 = cge_r(sub_r(v1026, splat(1u32 as u32)), v786);
									v1030 = and_r(v1022, v1029);
									v1031 = bsl_w(v1030, splat64(v790 as u64), v1020);
									v1032 = orr_r(v1021, v1030);
									v1033 = bic_r(v1022, v1032);
									v1034 = any(&v1033);
									if v1034 {
										v1037 = sub_r(v786, v1026);
										v1040 = ne64(and_r(v1014, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1041 = and_r(v1033, v1040);
										v1042 = cat_w(v1037, R([vdupq_n_u32(0); 1]));
										v1043 = bsl_w(v1041, v1042, v1031);
										v1044 = orr_r(v1032, v1041);
										v1045 = bic_r(v1033, v1044);
										v1047 = ceq_r(v1037, splat(0u32 as u32));
										v1048 = and_r(v1045, v1047);
										v1049 = bsl_w(v1048, splat64(v790 as u64), v1043);
										v1050 = orr_r(v1044, v1048);
										v1051 = bic_r(v1045, v1050);
										v1054 = bsl_w(v1051, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1042), v1049);
										(v1057, v1058) = (v700, v1054);
										break 'b30;
									} else {
										(v1057, v1058) = (v700, v1031);
										break 'b30;
									}
								} else {
									(v1057, v1058) = (v700, v1020);
									break 'b30;
								}
							} else {
								(v1057, v1058) = (v700, splat64(v790 as u64));
								break 'b30;
							}
						}
						'l30: loop {
							'b41: {
								v1059 = any(&v1057);
								if v1059 {
									v1064 = 1u64.wrapping_shl(32u64 as u32);
									v1067 = ne64(and_r(v1058, splat64(v1064 as u64)), splat64(0u64 as u64));
									v1068 = and_r(v1057, v1067);
									v1069 = any(&v1068);
									if v1069 {
										'b54: {
											v1072 = lo::<1, 2>(v1058);
											v1074 = ceq_r(v1072, splat(0u32 as u32));
											v1075 = and_r(v1068, v1074);
											v1076 = bic_r(v1068, v1075);
											v1077 = any(&v1076);
											if v1077 {
												'b56: {
													v1080 = sub_r(v1072, splat(1u32 as u32));
													v1081 = (l64(v781)[first(&v1076) & 15] as u64);
													v1083 = eq64(v781, splat64(v1081 as u64));
													v1084 = bic_r(v1076, v1083);
													v1085 = (l64(v719)[first(&v1076) & 15] as u64);
													v1087 = eq64(v719, splat64(v1085 as u64));
													v1088 = bic_r(v1076, v1087);
													v1089 = orr_r(v1084, v1088);
													v1090 = any(&v1089);
													if v1090 {
														v1096 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1076, v781, v719, v783, 0u32, v1080);
														v1100 = v1096;
														break 'b56;
													} else {
														v1098 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1076, v1081, v1085, v783, 0u32, v1080);
														v1100 = v1098;
														break 'b56;
													}
												}
												v1103 = eq64(and_r(v1100, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1104 = and_r(v1076, v1103);
												v1106 = bsl_w(v1104, cat_w(v1080, R([vdupq_n_u32(0); 1])), splat64(v790 as u64));
												v1107 = orr_r(v1075, v1104);
												v1108 = bic_r(v1076, v1107);
												v1109 = any(&v1108);
												if v1109 {
													v1112 = lo::<1, 2>(shr64(v1100, (2u64 as u32) % 64));
													v1115 = cge_r(sub_r(v1112, splat(1u32 as u32)), v1072);
													v1116 = and_r(v1108, v1115);
													v1117 = bsl_w(v1116, splat64(v790 as u64), v1106);
													v1118 = orr_r(v1107, v1116);
													v1119 = bic_r(v1108, v1118);
													v1120 = any(&v1119);
													if v1120 {
														v1123 = sub_r(v1072, v1112);
														v1126 = ne64(and_r(v1100, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1127 = and_r(v1119, v1126);
														v1128 = cat_w(v1123, R([vdupq_n_u32(0); 1]));
														v1129 = bsl_w(v1127, v1128, v1117);
														v1130 = orr_r(v1118, v1127);
														v1131 = bic_r(v1119, v1130);
														v1133 = ceq_r(v1123, splat(0u32 as u32));
														v1134 = and_r(v1131, v1133);
														v1135 = bsl_w(v1134, splat64(v790 as u64), v1129);
														v1136 = orr_r(v1130, v1134);
														v1137 = bic_r(v1131, v1136);
														v1139 = bsl_w(v1137, orr_r(splat64(v1064 as u64), v1128), v1135);
														v1093 = v1139;
														break 'b54;
													} else {
														v1093 = v1117;
														break 'b54;
													}
												} else {
													v1093 = v1106;
													break 'b54;
												}
											} else {
												v1093 = splat64(v790 as u64);
												break 'b54;
											}
										}
										v1094 = bsl_w(v1068, v1093, v1058);
										(v1057, v1058) = (v1068, v1094);
										continue 'l30;
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
							{ let (v, ix, km): (R<1>, R<1>, R<1>) = ((lo::<1, 2>(v1058)), v722, v700); for r in 0..1 { scatter_u32((0u64.wrapping_add((v31 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
							if v701 {
								v1142 = add_r(v693, splat(64u32 as u32));
								(v692, v693) = (v700, v1142);
								continue 'l4;
							} else {
								break 'b9;
							}
						}
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		(st.add(848) as *mut R<1>).write_unaligned(v148);
		(st.add(912) as *mut R<1>).write_unaligned(v153);
		(st.add(1248) as *mut u32).write_unaligned(v226);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(696, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f3(cx: Cx, st: *mut u8) -> u32 {
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v226: u32;
	let mut v1145: u32;
	v148 = (st.add(848) as *const R<1>).read_unaligned();
	v153 = (st.add(912) as *const R<1>).read_unaligned();
	v226 = (st.add(1248) as *const u32).read_unaligned();
	v1145 = 0u32;
	(st.add(848) as *mut R<1>).write_unaligned(v148);
	(st.add(912) as *mut R<1>).write_unaligned(v153);
	(st.add(1248) as *mut u32).write_unaligned(v226);
	(st.add(1264) as *mut u32).write_unaligned(v1145);
	return 4;
}

/// `label_parents`'s region 4 (Join(214)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f4(cx: Cx, st: *mut u8) -> u32 {
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v226: u32;
	let mut v1145: u32;
	let mut v91: R<1>;
	let mut v31: u64;
	let mut v12: R<1>;
	let mut v1147: u32;
	let mut v1148: u32;
	let mut v1152: R<2>;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1160: bool;
	let mut v1163: R<1>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1172: bool;
	let mut v1176: R<1>;
	let mut v1178: R<1>;
	let mut v1182: R<1>;
	let mut v1186: u32;
	let mut v1191: u32;
	v91 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = R([vdupq_n_u32(u32::MAX); 1]);
	v148 = (st.add(848) as *const R<1>).read_unaligned();
	v153 = (st.add(912) as *const R<1>).read_unaligned();
	v226 = (st.add(1248) as *const u32).read_unaligned();
	v1145 = (st.add(1264) as *const u32).read_unaligned();
	v1147 = 0u32;
	'l1: loop {
		'b6: {
			v1148 = v1147.wrapping_mul(64u32);
			v1152 = add64(splat64(v31 as u64), mul64(cat_w(add_r(splat(v1148 as u32), v91), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v1153 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v1148 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *const u32).add(16 * r))));
			v1154 = ceq_r(v1153, splat(4294967295u32 as u32));
			v1158 = orr_r(v1154, ceq_r(and_r(v1153, splat(2147483648u32 as u32)), splat(0u32 as u32)));
			v1159 = bic_r(v12, v1158);
			v1160 = any(&v1159);
			if v1160 {
				v1163 = and_r(v1153, splat(((!2147483648u32)) as u32));
				v1165 = add_r(v148, R(core::array::from_fn(|r| vshlq_u32(v1163.0[r], vdupq_n_s32(-5)))));
				v1166 = cge_r(v1165, splat(v226 as u32));
				v1170 = and_r(v1166, clt_r(v1165, splat(v226.wrapping_add(64u32) as u32)));
				v1171 = and_r(v1159, v1170);
				v1172 = any(&v1171);
				if v1172 {
					v1176 = mul_r(and_r(v1163, splat(31)), splat(64u32 as u32));
					v1178 = add_r(v1176, sub_r(v1165, splat(v226 as u32)));
					v1182 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v1178.0[r], v1171.0[r])));
					{ let v: R<1> = bsl_r(v1171, v1182, v1153); for r in 0..1 { vst1q_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v1148 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v1186 = v1147.wrapping_add(1u32);
		if ((v1186 < 32u32)) {
			v1147 = v1186;
			continue 'l1;
		} else {
			(st.add(848) as *mut R<1>).write_unaligned(v148);
			(st.add(912) as *mut R<1>).write_unaligned(v153);
			(st.add(1248) as *mut u32).write_unaligned(v226);
			(st.add(1264) as *mut u32).write_unaligned(v1145);
			return 5;
		}
	}
}

/// `label_parents`'s region 5 (Split(1190, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f5(cx: Cx, st: *mut u8) -> u32 {
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v226: u32;
	let mut v1145: u32;
	let mut v12: R<1>;
	let mut v89: R<1>;
	let mut v14: u64;
	let mut v91: R<1>;
	let mut v31: u64;
	let mut v1191: u32;
	let mut v1195: R<1>;
	let mut v1196: bool;
	let mut v1200: u32;
	let mut v1202: R<1>;
	let mut v1205: R<2>;
	let mut v1206: u32;
	let mut v1211: R<1>;
	let mut v1216: u32;
	v12 = R([vdupq_n_u32(u32::MAX); 1]);
	v89 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v91 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v148 = (st.add(848) as *const R<1>).read_unaligned();
	v153 = (st.add(912) as *const R<1>).read_unaligned();
	v226 = (st.add(1248) as *const u32).read_unaligned();
	v1145 = (st.add(1264) as *const u32).read_unaligned();
	v1191 = v1145.wrapping_add(1u32);
	if ((v1191 < 3u32)) {
		v1145 = v1191;
		(st.add(848) as *mut R<1>).write_unaligned(v148);
		(st.add(912) as *mut R<1>).write_unaligned(v153);
		(st.add(1248) as *mut u32).write_unaligned(v226);
		(st.add(1264) as *mut u32).write_unaligned(v1145);
		return 4;
	} else {
		v1195 = v153;
		v1196 = any(&v1195);
		if v1196 {
			if v1196 {
				v1200 = 0u32;
				'l7: loop {
					v1202 = add_r(mul_r(v89, splat(32u32 as u32)), splat(v1200 as u32));
					v1205 = add64(splat64(v14 as u64), mul64(cat_w(v1202, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v1206 = v1200.wrapping_mul(64u32);
					v1211 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v1206 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *const u32).add(16 * r), v1195.0[r])));
					{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v1211, v1202, v1195); for r in 0..1 { scatter_u32((0u64.wrapping_add((v14 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					if v1196 {
						v1216 = v1200.wrapping_add(1u32);
						if v1196 {
							if ((v1216 < 32u32)) {
								v1200 = v1216;
								continue 'l7;
							} else {
								return 4294967295;
							}
						} else {
							return 4294967295;
						}
					} else {
						return 4294967295;
					}
				}
			} else {
				return 4294967295;
			}
		} else {
			return 4294967295;
		}
	}
}

/// `label_parents`'s chunk of every lane: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_label_parents_f0(cx, st),
		1 => b0_label_parents_f1(cx, st),
		2 => b0_label_parents_f2(cx, st),
		3 => b0_label_parents_f3(cx, st),
		4 => b0_label_parents_f4(cx, st),
		5 => b0_label_parents_f5(cx, st),
		_ => 4294967295,
	}
}

/// The group `l.group`'s threads, 16 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn label_parents_w16(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1153]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(16) as usize * 66304 + 65024);
	let states = frames.add(n.div_ceil(16) as usize * 65024 + 65024);
	for c in 0..n.div_ceil(16) as usize {
		let fp = frames.add(c * 65024);
		
		(states.add(c * 1280) as *mut u32).write(0);
	}
	loop {
		let mut more = false;
		for c in 0..n.div_ceil(16) as usize {
			let lid0 = (c * 16) as u32;
			let st = states.add(c * 1280);
			if (st as *const u32).read() == 4294967295 {
				continue;
			}
			let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 65024), tg, argv };
			let next = if lid0 + 16 <= n { b0_label_parents_f(cx, st) } else { b0_label_parents_p(cx, clt_r(iota(lid0), splat(n)), st) };
			(st as *mut u32).write(next);
			more |= next != 4294967295;
		}
		if !more {
			break;
		}
	}
}
