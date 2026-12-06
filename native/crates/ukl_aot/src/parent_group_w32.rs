//! `parent_group` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w32::*;

/// Each lane's 64-bit value of its halves' registers, and back.
#[inline(always)]
unsafe fn l64(a: R<16>) -> [u64; 32] {
	let x = words16(a);
	core::array::from_fn(|j| x[j] as u64 | (x[j + 32] as u64) << 32)
}
#[inline(always)]
unsafe fn r64(a: [u64; 32]) -> R<16> {
	regs16(core::array::from_fn(|j| if j < 32 { a[j] as u32 } else { (a[j - 32] >> 32) as u32 }))
}
/// The first lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn first(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { b.trailing_zeros() as usize }
}
/// The last lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn last(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { 31 - b.leading_zeros() as usize }
}
/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.
#[inline(always)]
unsafe fn base_on(k: &R<8>, b: u64) -> *const u8 {
	if any(k) { b as *const u8 } else { NO_LANE.as_ptr() }
}
/// Each lane's address: base `b` and its index of `i` times `s`.
#[inline(always)]
unsafe fn at(b: u64, i: R<8>, s: u64) -> [u64; 32] {
	let i = words8(i);
	core::array::from_fn(|j| b.wrapping_add((i[j] as u64).wrapping_mul(s)))
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
unsafe fn ld64n(b: u64) -> R<16> {
	r64(core::array::from_fn(|j| (b.wrapping_add(8 * j as u64) as *const u64).read_unaligned()))
}
#[inline(always)]
unsafe fn st64n(b: u64, v: R<16>) {
	let a = l64(v);
	for j in 0..32 {
		(b.wrapping_add(8 * j as u64) as *mut u64).write_unaligned(a[j]);
	}
}
/// Each lane's address `b` and its lane times `s`, as lanes of 64 bits.
#[inline(always)]
unsafe fn fla(b: u64, s: u64) -> R<16> {
	r64(core::array::from_fn(|j| b.wrapping_add((j as u64).wrapping_mul(s))))
}
/// Each running lane of `k`'s `n` bytes copied from `f[j]` to `t[j]`, in lane order.
#[inline(always)]
unsafe fn cpy(t: [u64; 32], f: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
		if b >> j & 1 != 0 {
			core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, n);
		}
	}
}
/// Each running lane of `k`'s `n` bytes at `t[j]` zeroed.
#[inline(always)]
unsafe fn zro(t: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
		if b >> j & 1 != 0 {
			core::ptr::write_bytes(t[j] as *mut u8, 0, n);
		}
	}
}
/// Lanes' places a block: lane `j`'s `n` bytes at `t + j n`, from `f + j n`. Every lane of `k` running, one copy of the
/// block; else each running lane's.
#[inline(always)]
unsafe fn cpyb(t: u64, f: u64, k: &R<8>, n: usize) {
	if all(k) {
		core::ptr::copy(f as *const u8, t as *mut u8, 32 * n);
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
unsafe fn zrob(t: u64, k: &R<8>, n: usize) {
	if all(k) {
		core::ptr::write_bytes(t as *mut u8, 0, 32 * n);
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
unsafe fn cpyw(t: u64, f: u64, k: &R<8>, n: usize) {
	for c in (0..n).step_by(4) {
		let (s, d) = ((f as usize + 32 * c) as *const u32, (t as usize + 32 * c) as *mut u32);
		let a: R<8> = R(core::array::from_fn(|r| vld1q_u32(s.add(4 * r))));
		let o: R<8> = R(core::array::from_fn(|r| vld1q_u32(d.add(4 * r))));
		let v: R<8> = bsl_r(*k, a, o);
		for r in 0..8 {
			vst1q_u32(d.add(4 * r), v.0[r]);
		}
	}
}
/// Woven places zeroed (`cpyw`).
unsafe fn zrow(t: u64, k: &R<8>, n: usize) {
	for c in (0..n).step_by(4) {
		let d = (t as usize + 32 * c) as *mut u32;
		let o: R<8> = R(core::array::from_fn(|r| vld1q_u32(d.add(4 * r))));
		let v: R<8> = bsl_r(*k, R([vdupq_n_u32(0); 8]), o);
		for r in 0..8 {
			vst1q_u32(d.add(4 * r), v.0[r]);
		}
	}
}
/// Woven places at each lane's own address (`cpyw`).
#[inline(always)]
unsafe fn cpywg(t: [u64; 32], f: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
		if b >> j & 1 != 0 {
			for c in (0..n).step_by(4) {
				core::ptr::copy((f[j] as usize + 32 * c) as *const u8, (t[j] as usize + 32 * c) as *mut u8, 4);
			}
		}
	}
}
#[inline(always)]
unsafe fn zrowg(t: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
		if b >> j & 1 != 0 {
			for c in (0..n).step_by(4) {
				core::ptr::write_bytes((t[j] as usize + 32 * c) as *mut u8, 0, 4);
			}
		}
	}
}
/// The kernel's arguments into its frame (`argv`'s each): `(argument, offset, bytes, each lane's)`, each lane's at
/// its place and the lane times its bytes, else once, in the first lane's.
#[inline(never)]
unsafe fn fill(fp: *mut u8, argv: *const *const u8, at: &[(usize, usize, usize, bool)]) {
	for &(j, off, n, each) in at {
		let s = argv.wrapping_add(j).read_unaligned();
		if each {
			for lane in 0..32 {
				core::ptr::copy(s, fp.add(off + lane * n), n);
			}
		} else {
			core::ptr::copy(s, fp.add(off), n);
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
unsafe extern "C" fn b1_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a4_4: uint32x4_t, a4_5: uint32x4_t, a4_6: uint32x4_t, a4_7: uint32x4_t) -> R<16> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3, a4_4, a4_5, a4_6, a4_7]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let mut v8: R<8>;
	let mut v16: u32;
	let mut v24: u64;
	let mut v35: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: R<8>;
	let mut v45: u32;
	let mut v46: R<8>;
	let mut v51: u32;
	let mut v52: R<8>;
	let mut v77: R<8>;
	let mut v60: u32;
	let mut v62: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v73: u32;
	let mut v75: R<8>;
	let mut v80: u64;
	let mut v87: u64;
	let mut v85: u64;
	let mut v89: R<8>;
	let mut v90: R<16>;
	let mut v97: R<16>;
	let mut v100: R<16>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: bool;
	let mut v108: u32;
	let mut v114: u32;
	let mut v120: u32;
	let mut v121: R<8>;
	let mut v122: u64;
	let mut v124: R<16>;
	let mut v127: R<16>;
	let mut v141: R<8>;
	let mut v142: R<16>;
	let mut v130: R<16>;
	let mut v132: u64;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v137: R<16>;
	let mut v169: R<8>;
	let mut v170: R<16>;
	let mut v145: R<16>;
	let mut v147: R<8>;
	let mut v152: u32;
	let mut v155: R<8>;
	let mut v157: R<8>;
	let mut v158: R<8>;
	let mut v159: R<8>;
	let mut v161: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: bool;
	let mut v175: R<8>;
	let mut v177: R<8>;
	let mut v178: R<8>;
	let mut v179: R<8>;
	let mut v180: u64;
	let mut v182: R<16>;
	let mut v185: R<8>;
	let mut v196: R<16>;
	let mut v187: R<8>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: u64;
	let mut v194: R<16>;
	let mut v205: R<8>;
	let mut v206: R<16>;
	let mut v199: R<8>;
	let mut v209: R<16>;
	let mut v224: R<8>;
	let mut v225: R<16>;
	let mut v211: R<8>;
	let mut v213: R<8>;
	let mut v214: R<8>;
	let mut v215: u64;
	let mut v218: R<16>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v232: R<16>;
	let mut v233: R<16>;
	let mut v234: R<16>;
	let mut v235: R<16>;
	let mut v236: R<8>;
	let mut v237: R<8>;
	let mut v238: bool;
	let mut v261: R<8>;
	let mut v262: R<8>;
	let mut v263: bool;
	let mut v240: R<8>;
	let mut v266: R<8>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v272: R<8>;
	let mut v273: R<8>;
	let mut v278: R<16>;
	let mut v279: R<16>;
	let mut v280: R<16>;
	let mut v281: R<16>;
	let mut v282: u64;
	let mut v283: R<16>;
	let mut v284: R<16>;
	let mut v287: R<16>;
	let mut v289: R<16>;
	let mut v291: R<16>;
	let mut v295: R<16>;
	let mut v296: R<8>;
	let mut v298: R<8>;
	let mut v299: R<8>;
	let mut v300: R<8>;
	let mut v301: R<16>;
	let mut v307: R<16>;
	let mut v309: R<16>;
	let mut v310: R<16>;
	let mut v312: R<8>;
	let mut v314: R<8>;
	let mut v245: u32;
	let mut v249: u32;
	let mut v252: R<8>;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v258: R<16>;
	let mut v317: R<8>;
	let mut v320: R<16>;
	let mut v341: R<8>;
	let mut v342: R<16>;
	let mut v323: R<8>;
	let mut v325: R<8>;
	let mut v327: R<8>;
	let mut v328: R<8>;
	let mut v329: R<8>;
	let mut v334: R<16>;
	let mut v345: u64;
	let mut v352: u64;
	let mut v350: u64;
	let mut v353: R<16>;
	'b3: {
		v8 = k;
		v16 = 0u32;
		v24 = 0u64;
		v35 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v38 = (v35.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v39 = 1u32.wrapping_add(a3);
		v40 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v45 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v46 = mul_r(v40, splat(v45 as u32));
		v51 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v52 = add_r(v46, splat(v51 as u32));
		if ((v39 == 0u32)) {
			v77 = v52;
			break 'b3;
		} else {
			v60 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v62 = sub_r(splat(v60 as u32), R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v64 = clt_r(v62, splat(1024u32 as u32));
			v65 = bic_r(v8, v64);
			v66 = bsl_r(v65, splat(1024u32 as u32), v62);
			v73 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(v39)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v75 = add_r(v52, mul_r(v66, splat(v73 as u32)));
			v77 = v75;
			break 'b3;
		}
	}
	'b6: {
		if ((v38 >= 8u32)) {
			v80 = (!0u64);
			v87 = v80;
			break 'b6;
		} else {
			v85 = 1u64.wrapping_shl(((v38.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v87 = v85;
			break 'b6;
		}
	}
	'b11: {
		v89 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v38 as u32));
		v90 = cat_w(v77, R([vdupq_n_u32(0); 8]));
		v97 = lda_u64(add64(splat64(a0 as u64), add64(v90, cat_w(v89, R([vdupq_n_u32(0); 8])))), v8);
		v100 = and_r(v97, splat64(v87 as u64));
		v102 = eq64(v100, splat64(v87 as u64));
		v103 = and_r(v8, v102);
		v104 = bic_r(v8, v102);
		v105 = any(&v103);
		if v105 {
			'b12: {
				v108 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v114 = (((a1.wrapping_add((((44u32.wrapping_add(v108).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v120 = (((a1.wrapping_add((((60u32.wrapping_add(v108).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v121 = mul_r(v40, splat(4u32 as u32));
				v122 = (v120 as u64);
				v124 = add64(splat64(v122 as u64), cat_w(v121, R([vdupq_n_u32(0); 8])));
				if v105 {
					v141 = ld_u32((0u64.wrapping_add((v122 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v103, v121), 1);
					v142 = cat_w(v141, R([vdupq_n_u32(0); 8]));
					v130 = v142;
					break 'b12;
				} else {
					v130 = splat64(v24 as u64);
					break 'b12;
				}
			}
			'b15: {
				v132 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v134 = lo::<8, 16>(and_r(v130, splat64(v132 as u64)));
				v135 = add_r(v121, splat(4u32 as u32));
				v137 = add64(splat64(v122 as u64), cat_w(v135, R([vdupq_n_u32(0); 8])));
				if v105 {
					v169 = ld_u32((0u64.wrapping_add((v122 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v103, v135), 1);
					v170 = cat_w(v169, R([vdupq_n_u32(0); 8]));
					v145 = v170;
					break 'b15;
				} else {
					v145 = splat64(v24 as u64);
					break 'b15;
				}
			}
			'b20: {
				v147 = lo::<8, 16>(and_r(v145, splat64(v132 as u64)));
				v152 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v155 = sub_r(splat(v152.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v121);
				v157 = clt_r(splat(4u32 as u32), v155);
				v158 = bic_r(v103, v157);
				v159 = bsl_r(v158, v155, splat(4u32 as u32));
				v161 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v163 = ceq_r(v161, splat(0u32 as u32));
				v164 = bic_r(v103, v163);
				v165 = any(&v164);
				if v165 {
					'b23: {
						v175 = add_r(v134, mul_r(splat(2u32 as u32), sub_r(v161, splat(1u32 as u32))));
						v177 = clt_r(v175, v147);
						v178 = bic_r(v164, v177);
						v179 = bsl_r(v178, v147, v175);
						v180 = (v114 as u64);
						v182 = add64(splat64(v180 as u64), cat_w(v179, R([vdupq_n_u32(0); 8])));
						if v165 {
							if v165 {
								v205 = ld_u16((0u64.wrapping_add((v180 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v164, v179), 1);
								v206 = cat_w(v205, R([vdupq_n_u32(0); 8]));
								v196 = v206;
								break 'b23;
							} else {
								v196 = splat64(v24 as u64);
								break 'b23;
							}
						} else {
							v196 = splat64(v24 as u64);
							break 'b23;
						}
					}
					v199 = bsl_r(v164, (lo::<8, 16>(and_r(v196, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v185 = v199;
					break 'b20;
				} else {
					v185 = splat(0u32 as u32);
					break 'b20;
				}
			}
			'b28: {
				v187 = add_r(v134, mul_r(splat(2u32 as u32), v161));
				v189 = clt_r(v187, v147);
				v190 = bic_r(v103, v189);
				v191 = bsl_r(v190, v147, v187);
				v192 = (v114 as u64);
				v194 = add64(splat64(v192 as u64), cat_w(v191, R([vdupq_n_u32(0); 8])));
				if v105 {
					if v105 {
						v224 = ld_u16((0u64.wrapping_add((v192 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v103, v191), 1);
						v225 = cat_w(v224, R([vdupq_n_u32(0); 8]));
						v209 = v225;
						break 'b28;
					} else {
						v209 = splat64(v24 as u64);
						break 'b28;
					}
				} else {
					v209 = splat64(v24 as u64);
					break 'b28;
				}
			}
			v211 = lo::<8, 16>(and_r(v209, splat64(65535u64 as u64)));
			v213 = add_r(v134, mul_r(splat(2u32 as u32), v159));
			v214 = and_r(a4, splat(255u32 as u32));
			v215 = (9259542123273814144u64 as u64);
			v218 = mul64(cat_w(v214, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v228, v229, v230, v231, v232, v233, v234, v235, v236, v237) = (v103, v185, splat(v16 as u32), splat(v16 as u32), splat64(v24 as u64), splat64(v24 as u64), splat64(v24 as u64), splat64(v24 as u64), splat(v16 as u32), v185);
			'l29: loop {
				'b34: {
					v238 = any(&v228);
					if v238 {
						v261 = clt_r(v229, v211);
						v262 = and_r(v228, v261);
						v263 = any(&v262);
						if v263 {
							v266 = add_r(v213, v229);
							v268 = clt_r(v266, v147);
							v269 = and_r(v262, v268);
							v270 = bic_r(v262, v268);
							v272 = bsl_r(v270, v147, bsl_r(v269, v266, v230));
							v273 = bsl_r(v262, v272, v231);
							v278 = ld_u64((0u64.wrapping_add((v192 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v262, v273), 1);
							v279 = bsl_w(v262, v278, v232);
							v280 = bsl_w(v262, v279, v233);
							v281 = bsl_w(v262, v280, v234);
							v282 = (v215 as u64);
							v283 = orr_r(v281, splat64(v282 as u64));
							v284 = v218;
							v287 = sub64(v283, and_r(v284, splat64(((!v282)) as u64)));
							v289 = and_r(mvn_r(v281), v284);
							v291 = mvn_r(eor_r(v281, v284));
							v295 = and_r(splat64(v282 as u64), orr_r(v289, and_r(v291, mvn_r(v287))));
							v296 = sub_r(v211, v229);
							v298 = cge_r(v296, splat(8u32 as u32));
							v299 = and_r(v262, v298);
							v300 = bic_r(v262, v298);
							v301 = bsl_w(v299, v295, v235);
							v307 = bsl_w(v300, and_r(v295, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v296), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v301);
							v309 = v307;
							v310 = { let w0 = l64(v309); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v312 = bsl_r(v262, (lo::<8, 16>(v310)), v236);
							v314 = bsl_r(v262, add_r(v237, v312), v237);
							if v263 {
								v317 = add_r(v229, splat(8u32 as u32));
								(v228, v229, v230, v231, v232, v233, v234, v235, v236, v237) = (v262, v317, v272, v273, v279, v280, v281, v307, v312, v314);
								continue 'l29;
							} else {
								v240 = v314;
								break 'b34;
							}
						} else {
							v240 = v237;
							break 'b34;
						}
					} else {
						v240 = v237;
						break 'b34;
					}
				}
				'b41: {
					v245 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v249 = (v245.wrapping_shr(((v108.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v252 = add_r(v134, mul_r(splat(2u32 as u32), sub_r(v159, splat(1u32 as u32))));
					v254 = clt_r(v252, v147);
					v255 = bic_r(v103, v254);
					v256 = bsl_r(v255, v147, v252);
					v258 = add64(splat64(v192 as u64), cat_w(v256, R([vdupq_n_u32(0); 8])));
					if v105 {
						if v105 {
							v341 = ld_u16((0u64.wrapping_add((v192 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v103, v256), 1);
							v342 = cat_w(v341, R([vdupq_n_u32(0); 8]));
							v320 = v342;
							break 'b41;
						} else {
							v320 = splat64(v24 as u64);
							break 'b41;
						}
					} else {
						v320 = splat64(v24 as u64);
						break 'b41;
					}
				}
				'b44: {
					v323 = add_r(v213, (lo::<8, 16>(and_r(v320, splat64(65535u64 as u64)))));
					v325 = add_r(v323, mul_r(v240, splat(v249 as u32)));
					v327 = clt_r(v325, v147);
					v328 = bic_r(v103, v327);
					v329 = bsl_r(v328, v147, v325);
					v334 = ld_u64((0u64.wrapping_add((v192 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v103, v329), 1);
					if ((v249 >= 8u32)) {
						v345 = (!0u64);
						v352 = v345;
						break 'b44;
					} else {
						v350 = 1u64.wrapping_shl(((v249.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
						v352 = v350;
						break 'b44;
					}
				}
				v353 = and_r(v334, splat64(v352 as u64));
				v127 = v353;
				break 'b11;
			}
		} else {
			v127 = splat64(v24 as u64);
			break 'b11;
		}
	}
	return bsl_w(v104, v100, v127);
}

/// `parent_group`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_p0(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v14: u64;
	let mut v17: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v27: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: bool;
	let mut v41: u32;
	let mut v46: u32;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v62: u64;
	let mut v63: R<8>;
	let mut v64: bool;
	let mut v67: R<8>;
	let mut v79: R<8>;
	let mut v80: R<16>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v86: R<16>;
	let mut v87: R<8>;
	let mut v88: R<8>;
	let mut v89: bool;
	let mut v92: R<16>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: bool;
	let mut v104: R<8>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v109: R<16>;
	let mut v110: R<8>;
	let mut v111: R<8>;
	let mut v112: bool;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v101: R<8>;
	let mut v115: R<8>;
	let mut v118: R<8>;
	let mut v119: R<8>;
	let mut v120: R<16>;
	let mut v121: R<16>;
	let mut v122: R<8>;
	let mut v123: R<8>;
	let mut v125: R<8>;
	let mut v126: R<8>;
	let mut v127: R<16>;
	let mut v128: R<8>;
	let mut v129: R<8>;
	let mut v132: R<16>;
	'b5: {
		v4 = k;
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as u64);
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (cx.tg as u64).wrapping_add(0);
		v17 = 0u64;
		v20 = (((v8 as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v23 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v27 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v23 >= v27)) {
				return 4294967295;
			} else {
				v32 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v37 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v32 >= v37)) {
					return 4294967295;
				} else {
					v41 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v46 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v41 >= v46)) {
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
	'b14: {
		v51 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v52 = iota(cx.lid0);
		v53 = sub_r(v51, v52);
		v55 = clt_r(v51, splat(v20 as u32));
		v56 = and_r(v4, v55);
		v57 = any(&v56);
		if v57 {
			'b17: {
				v60 = ceq_r(v51, splat(0u32 as u32));
				v61 = and_r(v56, v60);
				v62 = (4294967295u32 as u64);
				v63 = bic_r(v56, v61);
				v64 = any(&v63);
				if v64 {
					v79 = sub_r(v51, splat(1u32 as u32));
					v80 = b1_clif_f16_get(cx, fp.wrapping_add(9728), v63[0], v63[1], v63[2], v63[3], v63[4], v63[5], v63[6], v63[7], 0u32, v79[0], v79[1], v79[2], v79[3], v79[4], v79[5], v79[6], v79[7]);
					v83 = eq64(and_r(v80, splat64(1u64 as u64)), splat64(0u64 as u64));
					v84 = and_r(v63, v83);
					v86 = bsl_w(v84, cat_w(v79, R([vdupq_n_u32(0); 8])), splat64(v62 as u64));
					v87 = orr_r(v61, v84);
					v88 = bic_r(v63, v87);
					v89 = any(&v88);
					if v89 {
						v104 = lo::<8, 16>(shr64(v80, (2u64 as u32) % 64));
						v107 = cge_r(sub_r(v104, splat(1u32 as u32)), v51);
						v108 = and_r(v88, v107);
						v109 = bsl_w(v108, splat64(v62 as u64), v86);
						v110 = orr_r(v87, v108);
						v111 = bic_r(v88, v110);
						v112 = any(&v111);
						if v112 {
							v115 = sub_r(v51, v104);
							v118 = ne64(and_r(v80, splat64(2u64 as u64)), splat64(0u64 as u64));
							v119 = and_r(v111, v118);
							v120 = cat_w(v115, R([vdupq_n_u32(0); 8]));
							v121 = bsl_w(v119, v120, v109);
							v122 = orr_r(v110, v119);
							v123 = bic_r(v111, v122);
							v125 = ceq_r(v115, splat(0u32 as u32));
							v126 = and_r(v123, v125);
							v127 = bsl_w(v126, splat64(v62 as u64), v121);
							v128 = orr_r(v122, v126);
							v129 = bic_r(v123, v128);
							v132 = bsl_w(v129, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v120), v127);
							v92 = v132;
							break 'b17;
						} else {
							v92 = v109;
							break 'b17;
						}
					} else {
						v92 = v86;
						break 'b17;
					}
				} else {
					v92 = splat64(v62 as u64);
					break 'b17;
				}
			}
			v96 = ne64(and_r(v92, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
			v97 = bic_r(v56, v96);
			v98 = lo::<8, 16>(v92);
			v101 = bsl_r(v56, bsl_r(v97, v98, orr_r(splat(2147483648u32 as u32), v98)), splat(4294967295u32 as u32));
			v67 = v101;
			break 'b14;
		} else {
			v67 = splat(4294967295u32 as u32);
			break 'b14;
		}
	}
	stj_u32(v4, v67, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(((((cx.lid0 as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
	(st.add(16) as *mut R<8>).write_unaligned(v4);
	(st.add(144) as *mut u32).write_unaligned(v20);
	(st.add(160) as *mut R<8>).write_unaligned(v53);
	(st.add(288) as *mut R<8>).write_unaligned(v67);
	return 1;
}

/// `parent_group`'s region 1 (Split(72, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_p1(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v4: R<8>;
	let mut v20: u32;
	let mut v53: R<8>;
	let mut v67: R<8>;
	let mut v51: R<8>;
	let mut v14: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v17: u64;
	let mut v7: u64;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: bool;
	let mut v137: R<8>;
	let mut v138: u32;
	let mut v139: R<8>;
	let mut v140: bool;
	let mut v151: bool;
	let mut v142: R<8>;
	let mut v155: R<8>;
	let mut v158: R<8>;
	let mut v143: R<8>;
	let mut v147: R<8>;
	let mut v148: R<8>;
	let mut v149: bool;
	let mut v161: R<8>;
	let mut v163: R<8>;
	let mut v166: R<8>;
	let mut v167: R<8>;
	let mut v168: bool;
	let mut v184: R<8>;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v188: u64;
	let mut v189: R<8>;
	let mut v190: bool;
	let mut v193: R<8>;
	let mut v170: R<8>;
	let mut v174: R<8>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v177: bool;
	let mut v199: R<8>;
	let mut v200: R<16>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v206: R<16>;
	let mut v207: R<8>;
	let mut v208: R<8>;
	let mut v209: bool;
	let mut v244: R<8>;
	let mut v245: R<16>;
	let mut v246: R<16>;
	let mut v247: R<16>;
	let mut v180: u32;
	let mut v213: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<16>;
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v221: bool;
	let mut v248: bool;
	let mut v224: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<16>;
	let mut v230: R<16>;
	let mut v231: R<8>;
	let mut v232: R<8>;
	let mut v234: R<8>;
	let mut v235: R<8>;
	let mut v236: R<16>;
	let mut v237: R<8>;
	let mut v238: R<8>;
	let mut v241: R<16>;
	let mut v253: u64;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: bool;
	let mut v261: R<8>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: R<16>;
	let mut v266: R<8>;
	let mut v267: bool;
	let mut v251: R<8>;
	let mut v270: R<8>;
	let mut v271: R<16>;
	let mut v272: R<16>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v278: R<16>;
	let mut v279: R<8>;
	let mut v280: R<8>;
	let mut v281: bool;
	let mut v284: R<16>;
	let mut v285: R<16>;
	let mut v289: R<8>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: R<16>;
	let mut v295: R<8>;
	let mut v296: R<8>;
	let mut v297: bool;
	let mut v286: R<16>;
	let mut v300: R<8>;
	let mut v303: R<8>;
	let mut v304: R<8>;
	let mut v305: R<16>;
	let mut v306: R<16>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v310: R<8>;
	let mut v311: R<8>;
	let mut v312: R<16>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v316: R<16>;
	v51 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v14 = (cx.tg as u64).wrapping_add(0);
	v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v17 = 0u64;
	v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
	v4 = (st.add(16) as *const R<8>).read_unaligned();
	v20 = (st.add(144) as *const u32).read_unaligned();
	v53 = (st.add(160) as *const R<8>).read_unaligned();
	v67 = (st.add(288) as *const R<8>).read_unaligned();
	v74 = cge_r(v51, splat(v20 as u32));
	v75 = and_r(v4, v74);
	v76 = bic_r(v4, v75);
	v77 = any(&v76);
	if v77 {
		(v137, v138, v139) = (v76, 0u32, v67);
		'l3: loop {
			'b8: {
				v140 = any(&v137);
				if v140 {
					'b9: {
						v151 = (v138 < 7u32);
						if v151 {
							v155 = bsl_r(v137, cne_r(v139, splat(4294967295u32 as u32)), splat(if v151 { u32::MAX } else { 0 }));
							v158 = v155;
							break 'b9;
						} else {
							v158 = splat(if v151 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v161 = and_r(v158, cne_r(and_r(v139, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v163 = and_r(v139, splat(2147483648u32.wrapping_sub(1u32) as u32));
					v166 = and_r(v161, cge_r(v163, v53));
					v167 = and_r(v137, v166);
					v168 = any(&v167);
					if v168 {
						v170 = sub_r(v163, v53);
						v174 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v167, v170), 4);
						v175 = bsl_r(v167, v174, v139);
						v176 = bic_r(v167, v75);
						v177 = any(&v176);
						if v177 {
							v180 = v138.wrapping_add(1u32);
							(v137, v138, v139) = (v176, v180, v175);
							continue 'l3;
						} else {
							v142 = v175;
							break 'b8;
						}
					} else {
						v142 = v139;
						break 'b8;
					}
				} else {
					v142 = v139;
					break 'b8;
				}
			}
			'b16: {
				v143 = cne_r(v142, splat(4294967295u32 as u32));
				v147 = and_r(v143, cne_r(and_r(v142, splat(2147483648u32 as u32)), splat(0u32 as u32)));
				v148 = and_r(v76, v147);
				v149 = any(&v148);
				if v149 {
					'b21: {
						v184 = and_r(v142, splat(2147483648u32.wrapping_sub(1u32) as u32));
						v186 = ceq_r(v184, splat(0u32 as u32));
						v187 = and_r(v148, v186);
						v188 = (4294967295u32 as u64);
						v189 = bic_r(v148, v187);
						v190 = any(&v189);
						if v190 {
							v199 = sub_r(v184, splat(1u32 as u32));
							v200 = b1_clif_f16_get(cx, fp.wrapping_add(11776), v189[0], v189[1], v189[2], v189[3], v189[4], v189[5], v189[6], v189[7], 0u32, v199[0], v199[1], v199[2], v199[3], v199[4], v199[5], v199[6], v199[7]);
							v203 = eq64(and_r(v200, splat64(1u64 as u64)), splat64(0u64 as u64));
							v204 = and_r(v189, v203);
							v206 = bsl_w(v204, cat_w(v199, R([vdupq_n_u32(0); 8])), splat64(v188 as u64));
							v207 = orr_r(v187, v204);
							v208 = bic_r(v189, v207);
							v209 = any(&v208);
							if v209 {
								v213 = lo::<8, 16>(shr64(v200, (2u64 as u32) % 64));
								v216 = cge_r(sub_r(v213, splat(1u32 as u32)), v184);
								v217 = and_r(v208, v216);
								v218 = bsl_w(v217, splat64(v188 as u64), v206);
								v219 = orr_r(v207, v217);
								v220 = bic_r(v208, v219);
								v221 = any(&v220);
								if v221 {
									v224 = sub_r(v184, v213);
									v227 = ne64(and_r(v200, splat64(2u64 as u64)), splat64(0u64 as u64));
									v228 = and_r(v220, v227);
									v229 = cat_w(v224, R([vdupq_n_u32(0); 8]));
									v230 = bsl_w(v228, v229, v218);
									v231 = orr_r(v219, v228);
									v232 = bic_r(v220, v231);
									v234 = ceq_r(v224, splat(0u32 as u32));
									v235 = and_r(v232, v234);
									v236 = bsl_w(v235, splat64(v188 as u64), v230);
									v237 = orr_r(v231, v235);
									v238 = bic_r(v232, v237);
									v241 = bsl_w(v238, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v229), v236);
									(v244, v245, v246, v247) = (v148, v241, splat64(v17 as u64), splat64(v17 as u64));
									break 'b21;
								} else {
									(v244, v245, v246, v247) = (v148, v218, splat64(v17 as u64), splat64(v17 as u64));
									break 'b21;
								}
							} else {
								(v244, v245, v246, v247) = (v148, v206, splat64(v17 as u64), splat64(v17 as u64));
								break 'b21;
							}
						} else {
							(v244, v245, v246, v247) = (v148, splat64(v188 as u64), splat64(v17 as u64), splat64(v17 as u64));
							break 'b21;
						}
					}
					'l21: loop {
						'b28: {
							v248 = any(&v244);
							if v248 {
								v253 = 1u64.wrapping_shl(32u64 as u32);
								v256 = ne64(and_r(v245, splat64(v253 as u64)), splat64(0u64 as u64));
								v257 = and_r(v244, v256);
								v258 = any(&v257);
								if v258 {
									'b33: {
										v261 = lo::<8, 16>(v245);
										v263 = ceq_r(v261, splat(0u32 as u32));
										v264 = and_r(v257, v263);
										v265 = bsl_w(v264, splat64(v188 as u64), v246);
										v266 = bic_r(v257, v264);
										v267 = any(&v266);
										if v267 {
											v270 = sub_r(v261, splat(1u32 as u32));
											v271 = b1_clif_f16_get(cx, fp.wrapping_add(11776), v266[0], v266[1], v266[2], v266[3], v266[4], v266[5], v266[6], v266[7], 0u32, v270[0], v270[1], v270[2], v270[3], v270[4], v270[5], v270[6], v270[7]);
											v272 = bsl_w(v266, v271, v247);
											v275 = eq64(and_r(v272, splat64(1u64 as u64)), splat64(0u64 as u64));
											v276 = and_r(v266, v275);
											v278 = bsl_w(v276, cat_w(v270, R([vdupq_n_u32(0); 8])), v265);
											v279 = orr_r(v264, v276);
											v280 = bic_r(v266, v279);
											v281 = any(&v280);
											if v281 {
												v289 = lo::<8, 16>(shr64(v272, (2u64 as u32) % 64));
												v292 = cge_r(sub_r(v289, splat(1u32 as u32)), v261);
												v293 = and_r(v280, v292);
												v294 = bsl_w(v293, splat64(v188 as u64), v278);
												v295 = orr_r(v279, v293);
												v296 = bic_r(v280, v295);
												v297 = any(&v296);
												if v297 {
													v300 = sub_r(v261, v289);
													v303 = ne64(and_r(v272, splat64(2u64 as u64)), splat64(0u64 as u64));
													v304 = and_r(v296, v303);
													v305 = cat_w(v300, R([vdupq_n_u32(0); 8]));
													v306 = bsl_w(v304, v305, v294);
													v307 = orr_r(v295, v304);
													v308 = bic_r(v296, v307);
													v310 = ceq_r(v300, splat(0u32 as u32));
													v311 = and_r(v308, v310);
													v312 = bsl_w(v311, splat64(v188 as u64), v306);
													v313 = orr_r(v307, v311);
													v314 = bic_r(v308, v313);
													v316 = bsl_w(v314, orr_r(splat64(v253 as u64), v305), v312);
													(v284, v285) = (v316, v272);
													break 'b33;
												} else {
													(v284, v285) = (v294, v272);
													break 'b33;
												}
											} else {
												(v284, v285) = (v278, v272);
												break 'b33;
											}
										} else {
											(v284, v285) = (v265, v247);
											break 'b33;
										}
									}
									v286 = bsl_w(v257, v284, v245);
									(v244, v245, v246, v247) = (v257, v286, v284, v285);
									continue 'l21;
								} else {
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v251 = bsl_r(v148, (lo::<8, 16>(v245)), v142);
						v193 = v251;
						break 'b16;
					}
				} else {
					v193 = v142;
					break 'b16;
				}
			}
			{ let i = words8(v51); stj_u32(v76, v193, |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		}
	} else {
		return 4294967295;
	}
}

/// `parent_group`'s chunk of some lanes: its next region.
unsafe fn b0_parent_group_p(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_parent_group_p0(cx, k, st),
		1 => b0_parent_group_p1(cx, k, st),
		_ => 4294967295,
	}
}

/// `parent_group`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_f0(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v14: u64;
	let mut v17: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v27: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v55: R<8>;
	let mut v56: bool;
	let mut v41: u32;
	let mut v46: u32;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v61: u64;
	let mut v62: R<8>;
	let mut v63: bool;
	let mut v66: R<8>;
	let mut v77: R<8>;
	let mut v78: R<16>;
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v84: R<16>;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v87: bool;
	let mut v90: R<16>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: bool;
	let mut v102: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<16>;
	let mut v108: R<8>;
	let mut v109: R<8>;
	let mut v110: bool;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v99: R<8>;
	let mut v113: R<8>;
	let mut v116: R<8>;
	let mut v117: R<8>;
	let mut v118: R<16>;
	let mut v119: R<16>;
	let mut v120: R<8>;
	let mut v121: R<8>;
	let mut v123: R<8>;
	let mut v124: R<8>;
	let mut v125: R<16>;
	let mut v126: R<8>;
	let mut v127: R<8>;
	let mut v130: R<16>;
	'b5: {
		v4 = R([vdupq_n_u32(u32::MAX); 8]);
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as u64);
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (cx.tg as u64).wrapping_add(0);
		v17 = 0u64;
		v20 = (((v8 as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v23 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v27 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v23 >= v27)) {
				return 4294967295;
			} else {
				v32 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v37 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v32 >= v37)) {
					return 4294967295;
				} else {
					v41 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v46 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v41 >= v46)) {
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
	'b14: {
		v51 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v52 = iota(cx.lid0);
		v53 = sub_r(v51, v52);
		v55 = clt_r(v51, splat(v20 as u32));
		v56 = any(&v55);
		if v56 {
			'b17: {
				v59 = ceq_r(v51, splat(0u32 as u32));
				v60 = and_r(v55, v59);
				v61 = (4294967295u32 as u64);
				v62 = bic_r(v55, v60);
				v63 = any(&v62);
				if v63 {
					v77 = sub_r(v51, splat(1u32 as u32));
					v78 = b1_clif_f16_get(cx, fp.wrapping_add(9728), v62[0], v62[1], v62[2], v62[3], v62[4], v62[5], v62[6], v62[7], 0u32, v77[0], v77[1], v77[2], v77[3], v77[4], v77[5], v77[6], v77[7]);
					v81 = eq64(and_r(v78, splat64(1u64 as u64)), splat64(0u64 as u64));
					v82 = and_r(v62, v81);
					v84 = bsl_w(v82, cat_w(v77, R([vdupq_n_u32(0); 8])), splat64(v61 as u64));
					v85 = orr_r(v60, v82);
					v86 = bic_r(v62, v85);
					v87 = any(&v86);
					if v87 {
						v102 = lo::<8, 16>(shr64(v78, (2u64 as u32) % 64));
						v105 = cge_r(sub_r(v102, splat(1u32 as u32)), v51);
						v106 = and_r(v86, v105);
						v107 = bsl_w(v106, splat64(v61 as u64), v84);
						v108 = orr_r(v85, v106);
						v109 = bic_r(v86, v108);
						v110 = any(&v109);
						if v110 {
							v113 = sub_r(v51, v102);
							v116 = ne64(and_r(v78, splat64(2u64 as u64)), splat64(0u64 as u64));
							v117 = and_r(v109, v116);
							v118 = cat_w(v113, R([vdupq_n_u32(0); 8]));
							v119 = bsl_w(v117, v118, v107);
							v120 = orr_r(v108, v117);
							v121 = bic_r(v109, v120);
							v123 = ceq_r(v113, splat(0u32 as u32));
							v124 = and_r(v121, v123);
							v125 = bsl_w(v124, splat64(v61 as u64), v119);
							v126 = orr_r(v120, v124);
							v127 = bic_r(v121, v126);
							v130 = bsl_w(v127, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v118), v125);
							v90 = v130;
							break 'b17;
						} else {
							v90 = v107;
							break 'b17;
						}
					} else {
						v90 = v84;
						break 'b17;
					}
				} else {
					v90 = splat64(v61 as u64);
					break 'b17;
				}
			}
			v94 = ne64(and_r(v90, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
			v95 = bic_r(v55, v94);
			v96 = lo::<8, 16>(v90);
			v99 = bsl_r(v55, bsl_r(v95, v96, orr_r(splat(2147483648u32 as u32), v96)), splat(4294967295u32 as u32));
			v66 = v99;
			break 'b14;
		} else {
			v66 = splat(4294967295u32 as u32);
			break 'b14;
		}
	}
	{ let v: R<8> = v66; for r in 0..8 { vst1q_u32(((0u64.wrapping_add((v14 as u64)).wrapping_add((cx.lid0 as u64).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r]); } }
	(st.add(416) as *mut u32).write_unaligned(v20);
	(st.add(432) as *mut R<8>).write_unaligned(v53);
	(st.add(560) as *mut R<8>).write_unaligned(v66);
	return 1;
}

/// `parent_group`'s region 1 (Split(71, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_f1(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v20: u32;
	let mut v53: R<8>;
	let mut v66: R<8>;
	let mut v51: R<8>;
	let mut v4: R<8>;
	let mut v14: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v17: u64;
	let mut v7: u64;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: bool;
	let mut v135: R<8>;
	let mut v136: u32;
	let mut v137: R<8>;
	let mut v138: bool;
	let mut v149: bool;
	let mut v140: R<8>;
	let mut v153: R<8>;
	let mut v156: R<8>;
	let mut v141: R<8>;
	let mut v145: R<8>;
	let mut v146: R<8>;
	let mut v147: bool;
	let mut v159: R<8>;
	let mut v161: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: bool;
	let mut v182: R<8>;
	let mut v184: R<8>;
	let mut v185: R<8>;
	let mut v186: u64;
	let mut v187: R<8>;
	let mut v188: bool;
	let mut v191: R<8>;
	let mut v168: R<8>;
	let mut v172: R<8>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v175: bool;
	let mut v197: R<8>;
	let mut v198: R<16>;
	let mut v201: R<8>;
	let mut v202: R<8>;
	let mut v204: R<16>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: bool;
	let mut v242: R<8>;
	let mut v243: R<16>;
	let mut v244: R<16>;
	let mut v245: R<16>;
	let mut v178: u32;
	let mut v211: R<8>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v216: R<16>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: bool;
	let mut v246: bool;
	let mut v222: R<8>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: R<16>;
	let mut v228: R<16>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v232: R<8>;
	let mut v233: R<8>;
	let mut v234: R<16>;
	let mut v235: R<8>;
	let mut v236: R<8>;
	let mut v239: R<16>;
	let mut v251: u64;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v256: bool;
	let mut v259: R<8>;
	let mut v261: R<8>;
	let mut v262: R<8>;
	let mut v263: R<16>;
	let mut v264: R<8>;
	let mut v265: bool;
	let mut v249: R<8>;
	let mut v268: R<8>;
	let mut v269: R<16>;
	let mut v270: R<16>;
	let mut v273: R<8>;
	let mut v274: R<8>;
	let mut v276: R<16>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: bool;
	let mut v282: R<16>;
	let mut v283: R<16>;
	let mut v287: R<8>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: R<16>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v295: bool;
	let mut v284: R<16>;
	let mut v298: R<8>;
	let mut v301: R<8>;
	let mut v302: R<8>;
	let mut v303: R<16>;
	let mut v304: R<16>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<16>;
	let mut v311: R<8>;
	let mut v312: R<8>;
	let mut v314: R<16>;
	v51 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v4 = R([vdupq_n_u32(u32::MAX); 8]);
	v14 = (cx.tg as u64).wrapping_add(0);
	v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v17 = 0u64;
	v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
	v20 = (st.add(416) as *const u32).read_unaligned();
	v53 = (st.add(432) as *const R<8>).read_unaligned();
	v66 = (st.add(560) as *const R<8>).read_unaligned();
	v73 = cge_r(v51, splat(v20 as u32));
	v74 = bic_r(v4, v73);
	v75 = any(&v74);
	if v75 {
		(v135, v136, v137) = (v74, 0u32, v66);
		'l3: loop {
			'b8: {
				v138 = any(&v135);
				if v138 {
					'b9: {
						v149 = (v136 < 7u32);
						if v149 {
							v153 = bsl_r(v135, cne_r(v137, splat(4294967295u32 as u32)), splat(if v149 { u32::MAX } else { 0 }));
							v156 = v153;
							break 'b9;
						} else {
							v156 = splat(if v149 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v159 = and_r(v156, cne_r(and_r(v137, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v161 = and_r(v137, splat(2147483648u32.wrapping_sub(1u32) as u32));
					v164 = and_r(v159, cge_r(v161, v53));
					v165 = and_r(v135, v164);
					v166 = any(&v165);
					if v166 {
						v168 = sub_r(v161, v53);
						v172 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v165, v168), 4);
						v173 = bsl_r(v165, v172, v137);
						v174 = bic_r(v165, v73);
						v175 = any(&v174);
						if v175 {
							v178 = v136.wrapping_add(1u32);
							(v135, v136, v137) = (v174, v178, v173);
							continue 'l3;
						} else {
							v140 = v173;
							break 'b8;
						}
					} else {
						v140 = v137;
						break 'b8;
					}
				} else {
					v140 = v137;
					break 'b8;
				}
			}
			'b16: {
				v141 = cne_r(v140, splat(4294967295u32 as u32));
				v145 = and_r(v141, cne_r(and_r(v140, splat(2147483648u32 as u32)), splat(0u32 as u32)));
				v146 = and_r(v74, v145);
				v147 = any(&v146);
				if v147 {
					'b21: {
						v182 = and_r(v140, splat(2147483648u32.wrapping_sub(1u32) as u32));
						v184 = ceq_r(v182, splat(0u32 as u32));
						v185 = and_r(v146, v184);
						v186 = (4294967295u32 as u64);
						v187 = bic_r(v146, v185);
						v188 = any(&v187);
						if v188 {
							v197 = sub_r(v182, splat(1u32 as u32));
							v198 = b1_clif_f16_get(cx, fp.wrapping_add(11776), v187[0], v187[1], v187[2], v187[3], v187[4], v187[5], v187[6], v187[7], 0u32, v197[0], v197[1], v197[2], v197[3], v197[4], v197[5], v197[6], v197[7]);
							v201 = eq64(and_r(v198, splat64(1u64 as u64)), splat64(0u64 as u64));
							v202 = and_r(v187, v201);
							v204 = bsl_w(v202, cat_w(v197, R([vdupq_n_u32(0); 8])), splat64(v186 as u64));
							v205 = orr_r(v185, v202);
							v206 = bic_r(v187, v205);
							v207 = any(&v206);
							if v207 {
								v211 = lo::<8, 16>(shr64(v198, (2u64 as u32) % 64));
								v214 = cge_r(sub_r(v211, splat(1u32 as u32)), v182);
								v215 = and_r(v206, v214);
								v216 = bsl_w(v215, splat64(v186 as u64), v204);
								v217 = orr_r(v205, v215);
								v218 = bic_r(v206, v217);
								v219 = any(&v218);
								if v219 {
									v222 = sub_r(v182, v211);
									v225 = ne64(and_r(v198, splat64(2u64 as u64)), splat64(0u64 as u64));
									v226 = and_r(v218, v225);
									v227 = cat_w(v222, R([vdupq_n_u32(0); 8]));
									v228 = bsl_w(v226, v227, v216);
									v229 = orr_r(v217, v226);
									v230 = bic_r(v218, v229);
									v232 = ceq_r(v222, splat(0u32 as u32));
									v233 = and_r(v230, v232);
									v234 = bsl_w(v233, splat64(v186 as u64), v228);
									v235 = orr_r(v229, v233);
									v236 = bic_r(v230, v235);
									v239 = bsl_w(v236, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v227), v234);
									(v242, v243, v244, v245) = (v146, v239, splat64(v17 as u64), splat64(v17 as u64));
									break 'b21;
								} else {
									(v242, v243, v244, v245) = (v146, v216, splat64(v17 as u64), splat64(v17 as u64));
									break 'b21;
								}
							} else {
								(v242, v243, v244, v245) = (v146, v204, splat64(v17 as u64), splat64(v17 as u64));
								break 'b21;
							}
						} else {
							(v242, v243, v244, v245) = (v146, splat64(v186 as u64), splat64(v17 as u64), splat64(v17 as u64));
							break 'b21;
						}
					}
					'l21: loop {
						'b28: {
							v246 = any(&v242);
							if v246 {
								v251 = 1u64.wrapping_shl(32u64 as u32);
								v254 = ne64(and_r(v243, splat64(v251 as u64)), splat64(0u64 as u64));
								v255 = and_r(v242, v254);
								v256 = any(&v255);
								if v256 {
									'b33: {
										v259 = lo::<8, 16>(v243);
										v261 = ceq_r(v259, splat(0u32 as u32));
										v262 = and_r(v255, v261);
										v263 = bsl_w(v262, splat64(v186 as u64), v244);
										v264 = bic_r(v255, v262);
										v265 = any(&v264);
										if v265 {
											v268 = sub_r(v259, splat(1u32 as u32));
											v269 = b1_clif_f16_get(cx, fp.wrapping_add(11776), v264[0], v264[1], v264[2], v264[3], v264[4], v264[5], v264[6], v264[7], 0u32, v268[0], v268[1], v268[2], v268[3], v268[4], v268[5], v268[6], v268[7]);
											v270 = bsl_w(v264, v269, v245);
											v273 = eq64(and_r(v270, splat64(1u64 as u64)), splat64(0u64 as u64));
											v274 = and_r(v264, v273);
											v276 = bsl_w(v274, cat_w(v268, R([vdupq_n_u32(0); 8])), v263);
											v277 = orr_r(v262, v274);
											v278 = bic_r(v264, v277);
											v279 = any(&v278);
											if v279 {
												v287 = lo::<8, 16>(shr64(v270, (2u64 as u32) % 64));
												v290 = cge_r(sub_r(v287, splat(1u32 as u32)), v259);
												v291 = and_r(v278, v290);
												v292 = bsl_w(v291, splat64(v186 as u64), v276);
												v293 = orr_r(v277, v291);
												v294 = bic_r(v278, v293);
												v295 = any(&v294);
												if v295 {
													v298 = sub_r(v259, v287);
													v301 = ne64(and_r(v270, splat64(2u64 as u64)), splat64(0u64 as u64));
													v302 = and_r(v294, v301);
													v303 = cat_w(v298, R([vdupq_n_u32(0); 8]));
													v304 = bsl_w(v302, v303, v292);
													v305 = orr_r(v293, v302);
													v306 = bic_r(v294, v305);
													v308 = ceq_r(v298, splat(0u32 as u32));
													v309 = and_r(v306, v308);
													v310 = bsl_w(v309, splat64(v186 as u64), v304);
													v311 = orr_r(v305, v309);
													v312 = bic_r(v306, v311);
													v314 = bsl_w(v312, orr_r(splat64(v251 as u64), v303), v310);
													(v282, v283) = (v314, v270);
													break 'b33;
												} else {
													(v282, v283) = (v292, v270);
													break 'b33;
												}
											} else {
												(v282, v283) = (v276, v270);
												break 'b33;
											}
										} else {
											(v282, v283) = (v263, v245);
											break 'b33;
										}
									}
									v284 = bsl_w(v255, v282, v243);
									(v242, v243, v244, v245) = (v255, v284, v282, v283);
									continue 'l21;
								} else {
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v249 = bsl_r(v146, (lo::<8, 16>(v243)), v140);
						v191 = v249;
						break 'b16;
					}
				} else {
					v191 = v140;
					break 'b16;
				}
			}
			{ let i = words8(v51); stj_u32(v74, v191, |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		}
	} else {
		return 4294967295;
	}
}

/// `parent_group`'s chunk of every lane: its next region.
unsafe fn b0_parent_group_f(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_parent_group_f0(cx, st),
		1 => b0_parent_group_f1(cx, st),
		_ => 4294967295,
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_group_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 128]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 28848 + 28160);
	let states = frames.add(n.div_ceil(32) as usize * 28160 + 28160);
	for c in 0..n.div_ceil(32) as usize {
		let fp = frames.add(c * 28160);
		
		(states.add(c * 688) as *mut u32).write(0);
	}
	loop {
		let mut more = false;
		for c in 0..n.div_ceil(32) as usize {
			let lid0 = (c * 32) as u32;
			let st = states.add(c * 688);
			if (st as *const u32).read() == 4294967295 {
				continue;
			}
			let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 28160), tg, argv };
			let next = if lid0 + 32 <= n { b0_parent_group_f(cx, st) } else { b0_parent_group_p(cx, clt_r(iota(lid0), splat(n)), st) };
			(st as *mut u32).write(next);
			more |= next != 4294967295;
		}
		if !more {
			break;
		}
	}
}
