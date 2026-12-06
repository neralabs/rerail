//! `parent_back` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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
unsafe extern "C" fn b1_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a4_4: uint32x4_t, a4_5: uint32x4_t, a4_6: uint32x4_t, a4_7: uint32x4_t) -> R<16> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3, a4_4, a4_5, a4_6, a4_7]);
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

/// `parent_back`'s chunk of some lanes.
unsafe fn b0_parent_back_p(cx: Cx, k: R<8>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v10: R<8>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v22: R<8>;
	let mut v23: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v37: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v54: u32;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v73: u32;
	let mut v74: u64;
	let mut v77: u32;
	let mut v79: R<8>;
	let mut v80: R<8>;
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v58: u32;
	let mut v63: u32;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: R<8>;
	let mut v88: bool;
	let mut v90: R<8>;
	let mut v91: R<8>;
	let mut v95: R<8>;
	let mut v93: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v106: R<8>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v110: R<8>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v113: R<8>;
	let mut v117: bool;
	let mut v123: R<8>;
	let mut v124: R<8>;
	let mut v125: bool;
	let mut v139: bool;
	let mut v140: R<8>;
	let mut v141: u32;
	let mut v120: R<8>;
	let mut v143: u32;
	let mut v134: R<8>;
	let mut v149: R<8>;
	let mut v152: R<8>;
	let mut v153: bool;
	let mut v154: R<8>;
	let mut v155: bool;
	let mut v157: u32;
	let mut v147: bool;
	let mut v166: R<8>;
	let mut v169: R<8>;
	let mut v172: R<8>;
	let mut v173: R<8>;
	let mut v174: bool;
	let mut v177: R<8>;
	let mut v178: R<8>;
	let mut v179: bool;
	let mut v183: R<16>;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v187: u64;
	let mut v188: R<8>;
	let mut v189: bool;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v315: u64;
	let mut v316: R<8>;
	let mut v317: bool;
	let mut v320: R<8>;
	let mut v192: R<8>;
	let mut v193: R<16>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v199: R<16>;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v202: bool;
	let mut v237: R<8>;
	let mut v238: R<16>;
	let mut v239: R<16>;
	let mut v240: R<16>;
	let mut v326: R<8>;
	let mut v327: R<16>;
	let mut v330: R<8>;
	let mut v331: R<8>;
	let mut v333: R<16>;
	let mut v334: R<8>;
	let mut v335: R<8>;
	let mut v336: bool;
	let mut v339: R<16>;
	let mut v322: R<8>;
	let mut v323: R<8>;
	let mut v324: bool;
	let mut v206: R<8>;
	let mut v209: R<8>;
	let mut v210: R<8>;
	let mut v211: R<16>;
	let mut v212: R<8>;
	let mut v213: R<8>;
	let mut v214: bool;
	let mut v241: bool;
	let mut v357: R<8>;
	let mut v360: R<8>;
	let mut v361: R<8>;
	let mut v362: R<16>;
	let mut v363: R<8>;
	let mut v364: R<8>;
	let mut v365: bool;
	let mut v341: R<16>;
	let mut v345: R<8>;
	let mut v346: R<8>;
	let mut v347: R<8>;
	let mut v350: R<8>;
	let mut v354: R<8>;
	let mut v388: R<8>;
	let mut v391: R<16>;
	let mut v395: R<8>;
	let mut v217: R<8>;
	let mut v220: R<8>;
	let mut v221: R<8>;
	let mut v222: R<16>;
	let mut v223: R<16>;
	let mut v224: R<8>;
	let mut v225: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<16>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v234: R<16>;
	let mut v246: u64;
	let mut v249: R<8>;
	let mut v250: R<8>;
	let mut v251: bool;
	let mut v368: R<8>;
	let mut v371: R<8>;
	let mut v372: R<8>;
	let mut v373: R<16>;
	let mut v374: R<16>;
	let mut v375: R<8>;
	let mut v376: R<8>;
	let mut v378: R<8>;
	let mut v379: R<8>;
	let mut v380: R<16>;
	let mut v381: R<8>;
	let mut v382: R<8>;
	let mut v385: R<16>;
	let mut v399: R<8>;
	let mut v400: R<8>;
	let mut v401: R<8>;
	let mut v402: bool;
	let mut v254: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<16>;
	let mut v259: R<8>;
	let mut v260: bool;
	let mut v244: R<8>;
	let mut v406: R<8>;
	let mut v407: u32;
	let mut v408: R<8>;
	let mut v409: R<8>;
	let mut v410: R<8>;
	let mut v411: R<16>;
	let mut v412: R<16>;
	let mut v413: R<8>;
	let mut v263: R<8>;
	let mut v264: R<16>;
	let mut v265: R<16>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v271: R<16>;
	let mut v272: R<8>;
	let mut v273: R<8>;
	let mut v274: bool;
	let mut v277: R<16>;
	let mut v278: R<16>;
	let mut v414: bool;
	let mut v282: R<8>;
	let mut v285: R<8>;
	let mut v286: R<8>;
	let mut v287: R<16>;
	let mut v288: R<8>;
	let mut v289: R<8>;
	let mut v290: bool;
	let mut v279: R<16>;
	let mut v425: bool;
	let mut v416: R<8>;
	let mut v293: R<8>;
	let mut v296: R<8>;
	let mut v297: R<8>;
	let mut v298: R<16>;
	let mut v299: R<16>;
	let mut v300: R<8>;
	let mut v301: R<8>;
	let mut v303: R<8>;
	let mut v304: R<8>;
	let mut v305: R<16>;
	let mut v306: R<8>;
	let mut v307: R<8>;
	let mut v309: R<16>;
	let mut v429: R<8>;
	let mut v432: R<8>;
	let mut v435: R<8>;
	let mut v418: R<8>;
	let mut v421: R<8>;
	let mut v422: R<8>;
	let mut v423: bool;
	let mut v436: R<8>;
	let mut v437: R<8>;
	let mut v438: bool;
	let mut v555: R<8>;
	let mut v557: R<8>;
	let mut v558: R<8>;
	let mut v559: u64;
	let mut v560: R<8>;
	let mut v561: bool;
	let mut v564: R<8>;
	let mut v441: R<8>;
	let mut v442: R<8>;
	let mut v446: R<8>;
	let mut v447: R<8>;
	let mut v448: R<8>;
	let mut v455: R<8>;
	let mut v456: R<8>;
	let mut v457: R<8>;
	let mut v458: bool;
	let mut v570: R<8>;
	let mut v571: R<16>;
	let mut v574: R<8>;
	let mut v575: R<8>;
	let mut v577: R<16>;
	let mut v578: R<8>;
	let mut v579: R<8>;
	let mut v580: bool;
	let mut v615: R<8>;
	let mut v616: R<16>;
	let mut v617: R<16>;
	let mut v618: R<16>;
	let mut v568: R<8>;
	let mut v464: R<8>;
	let mut v465: R<8>;
	let mut v468: R<8>;
	let mut v584: R<8>;
	let mut v587: R<8>;
	let mut v588: R<8>;
	let mut v589: R<16>;
	let mut v590: R<8>;
	let mut v591: R<8>;
	let mut v592: bool;
	let mut v619: bool;
	let mut v470: R<8>;
	let mut v471: R<8>;
	let mut v472: bool;
	let mut v595: R<8>;
	let mut v598: R<8>;
	let mut v599: R<8>;
	let mut v600: R<16>;
	let mut v601: R<16>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v605: R<8>;
	let mut v606: R<8>;
	let mut v607: R<16>;
	let mut v608: R<8>;
	let mut v609: R<8>;
	let mut v612: R<16>;
	let mut v624: u64;
	let mut v627: R<8>;
	let mut v628: R<8>;
	let mut v629: bool;
	let mut v475: R<8>;
	let mut v476: R<8>;
	let mut v477: u64;
	let mut v478: R<16>;
	let mut v479: R<8>;
	let mut v480: bool;
	let mut v483: R<8>;
	let mut v484: R<16>;
	let mut v485: R<16>;
	let mut v486: R<8>;
	let mut v632: R<8>;
	let mut v634: R<8>;
	let mut v635: R<8>;
	let mut v636: R<16>;
	let mut v637: R<8>;
	let mut v638: bool;
	let mut v622: R<8>;
	let mut v491: R<8>;
	let mut v492: R<16>;
	let mut v493: R<16>;
	let mut v496: R<8>;
	let mut v497: R<8>;
	let mut v499: R<16>;
	let mut v500: R<8>;
	let mut v501: R<8>;
	let mut v502: bool;
	let mut v505: R<16>;
	let mut v506: R<16>;
	let mut v487: R<8>;
	let mut v488: R<8>;
	let mut v489: bool;
	let mut v641: R<8>;
	let mut v642: R<16>;
	let mut v643: R<16>;
	let mut v646: R<8>;
	let mut v647: R<8>;
	let mut v649: R<16>;
	let mut v650: R<8>;
	let mut v651: R<8>;
	let mut v652: bool;
	let mut v655: R<16>;
	let mut v656: R<16>;
	let mut v520: R<8>;
	let mut v523: R<8>;
	let mut v524: R<8>;
	let mut v525: R<16>;
	let mut v526: R<8>;
	let mut v527: R<8>;
	let mut v528: bool;
	let mut v510: R<8>;
	let mut v511: R<8>;
	let mut v512: R<8>;
	let mut v513: R<8>;
	let mut v516: R<8>;
	let mut v517: R<8>;
	let mut v551: u32;
	let mut v660: R<8>;
	let mut v663: R<8>;
	let mut v664: R<8>;
	let mut v665: R<16>;
	let mut v666: R<8>;
	let mut v667: R<8>;
	let mut v668: bool;
	let mut v657: R<16>;
	let mut v531: R<8>;
	let mut v534: R<8>;
	let mut v535: R<8>;
	let mut v536: R<16>;
	let mut v537: R<16>;
	let mut v538: R<8>;
	let mut v539: R<8>;
	let mut v541: R<8>;
	let mut v542: R<8>;
	let mut v543: R<16>;
	let mut v544: R<8>;
	let mut v545: R<8>;
	let mut v548: R<16>;
	let mut v671: R<8>;
	let mut v674: R<8>;
	let mut v675: R<8>;
	let mut v676: R<16>;
	let mut v677: R<16>;
	let mut v678: R<8>;
	let mut v679: R<8>;
	let mut v681: R<8>;
	let mut v682: R<8>;
	let mut v683: R<16>;
	let mut v684: R<8>;
	let mut v685: R<8>;
	let mut v687: R<16>;
	'b5: {
		v10 = k;
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as u64);
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v22 = R([vdupq_n_u32(0); 8]);
		v23 = 0u32;
		v30 = false;
		v32 = 0u64;
		v37 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v17 != 0)) {
			v40 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v44 = (((v17.wrapping_add((((v18 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v40 >= v44)) {
				return;
			} else {
				v49 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v54 = (((v17.wrapping_add((((v18.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v49 >= v54)) {
					return;
				} else {
					v58 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v63 = (((v17.wrapping_add((((v18.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v58 >= v63)) {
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
	v68 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v69 = iota(cx.lid0);
	v70 = and_r(v69, splat(31u32 as u32));
	v73 = v37.wrapping_add(1023u32).checked_div(1024u32).unwrap_or(0).wrapping_add(1u32);
	v74 = v15.wrapping_add(128u64);
	v77 = v73.wrapping_add(256u32).wrapping_sub(1u32).checked_div(256u32).unwrap_or(0);
	(v79, v80, v81, v82, v83) = (v10, splat(v23 as u32), splat(v23 as u32), v22, splat(v23 as u32));
	'l8: loop {
		'b13: {
			v84 = v74.wrapping_add(0u64);
			v85 = (if any(&v79) { AtomicU32::from_ptr((v84 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			v86 = bsl_r(v79, splat(v85 as u32), v80);
			v88 = (words8(clt_r(v86, splat(v77 as u32)))[first(&v79) & 31] != 0);
			if v88 {
				v90 = { let b = bits(&v79); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v84 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v91 = bsl_r(v79, v90, v81);
				v95 = v91;
				break 'b13;
			} else {
				v93 = bsl_r(v79, splat(v77 as u32), v81);
				v95 = v93;
				break 'b13;
			}
		}
		'b17: {
			v97 = cge_r(v95, splat(v77 as u32));
			v98 = and_r(v79, v97);
			v99 = orr_r(v82, v98);
			v100 = bic_r(v79, v99);
			v101 = any(&v100);
			if v101 {
				v103 = mul_r(v95, splat(256u32 as u32));
				v104 = add_r(v103, splat(256u32 as u32));
				v106 = clt_r(v104, splat(v73 as u32));
				v107 = and_r(v100, v106);
				v108 = bic_r(v100, v106);
				v110 = bsl_r(v108, splat(v73 as u32), bsl_r(v107, v104, v83));
				(v115, v116) = (v100, v103);
				'l16: loop {
					'b24: {
						v117 = any(&v115);
						if v117 {
							v123 = clt_r(v116, v110);
							v124 = and_r(v115, v123);
							v125 = any(&v124);
							if v125 {
								{ let i = words8(v116); stj_u32(v124, splat(0u32 as u32), |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								if v125 {
									v134 = add_r(v116, splat(1u32 as u32));
									(v115, v116) = (v124, v134);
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
					{ let b = bits(&v100); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v74.wrapping_add(128u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					v113 = v110;
					break 'b17;
				}
			} else {
				v113 = v83;
				break 'b17;
			}
		}
		if v101 {
			(v79, v80, v81, v82, v83) = (v100, v86, v95, v99, v113);
			continue 'l8;
		} else {
			(v139, v140, v141) = (v30, v22, 0u32);
			'l25: loop {
				'b30: {
					v143 = (if true { AtomicU32::from_ptr((v74.wrapping_add(128u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					if ((v143 >= v77)) {
						v149 = orr_r(v140, v10);
						(v152, v153) = (v149, true);
						break 'b30;
					} else {
						(v152, v153) = (v140, v139);
						break 'b30;
					}
				}
				'b35: {
					v154 = bic_r(v10, v152);
					v155 = any(&v154);
					if v155 {
						v157 = v141.wrapping_add(1u32);
						if v155 {
							if ((v157 < 65536u32)) {
								(v139, v140, v141) = (v153, v152, v157);
								continue 'l25;
							} else {
								break 'b35;
							}
						} else {
							break 'b35;
						}
					} else {
						break 'b35;
					}
				}
				'b40: {
					v147 = (!(if any(&v154) { false } else { v153 }));
					if v147 {
						{ let b = bits(&v10); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15.wrapping_add(384u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v169 = sub_r(v68, v69);
				if v147 {
					v172 = clt_r(v68, splat(v37 as u32));
					v173 = and_r(v10, v172);
					v174 = any(&v173);
					if v174 {
						'b54: {
							v183 = add64(splat64(v13 as u64), mul64(cat_w(v68, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v185 = ceq_r(v68, splat(0u32 as u32));
							v186 = and_r(v173, v185);
							v187 = (4294967295u32 as u64);
							v188 = bic_r(v173, v186);
							v189 = any(&v188);
							if v189 {
								v192 = sub_r(v68, splat(1u32 as u32));
								v193 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v188[0], v188[1], v188[2], v188[3], v188[4], v188[5], v188[6], v188[7], v11, v12, v11, 0u32, v192[0], v192[1], v192[2], v192[3], v192[4], v192[5], v192[6], v192[7]);
								v196 = eq64(and_r(v193, splat64(1u64 as u64)), splat64(0u64 as u64));
								v197 = and_r(v188, v196);
								v199 = bsl_w(v197, cat_w(v192, R([vdupq_n_u32(0); 8])), splat64(v187 as u64));
								v200 = orr_r(v186, v197);
								v201 = bic_r(v188, v200);
								v202 = any(&v201);
								if v202 {
									v206 = lo::<8, 16>(shr64(v193, (2u64 as u32) % 64));
									v209 = cge_r(sub_r(v206, splat(1u32 as u32)), v68);
									v210 = and_r(v201, v209);
									v211 = bsl_w(v210, splat64(v187 as u64), v199);
									v212 = orr_r(v200, v210);
									v213 = bic_r(v201, v212);
									v214 = any(&v213);
									if v214 {
										v217 = sub_r(v68, v206);
										v220 = ne64(and_r(v193, splat64(2u64 as u64)), splat64(0u64 as u64));
										v221 = and_r(v213, v220);
										v222 = cat_w(v217, R([vdupq_n_u32(0); 8]));
										v223 = bsl_w(v221, v222, v211);
										v224 = orr_r(v212, v221);
										v225 = bic_r(v213, v224);
										v227 = ceq_r(v217, splat(0u32 as u32));
										v228 = and_r(v225, v227);
										v229 = bsl_w(v228, splat64(v187 as u64), v223);
										v230 = orr_r(v224, v228);
										v231 = bic_r(v225, v230);
										v234 = bsl_w(v231, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v222), v229);
										(v237, v238, v239, v240) = (v173, v234, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									} else {
										(v237, v238, v239, v240) = (v173, v211, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									}
								} else {
									(v237, v238, v239, v240) = (v173, v199, splat64(v32 as u64), splat64(v32 as u64));
									break 'b54;
								}
							} else {
								(v237, v238, v239, v240) = (v173, splat64(v187 as u64), splat64(v32 as u64), splat64(v32 as u64));
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v241 = any(&v237);
								if v241 {
									v246 = 1u64.wrapping_shl(32u64 as u32);
									v249 = ne64(and_r(v238, splat64(v246 as u64)), splat64(0u64 as u64));
									v250 = and_r(v237, v249);
									v251 = any(&v250);
									if v251 {
										'b77: {
											v254 = lo::<8, 16>(v238);
											v256 = ceq_r(v254, splat(0u32 as u32));
											v257 = and_r(v250, v256);
											v258 = bsl_w(v257, splat64(v187 as u64), v239);
											v259 = bic_r(v250, v257);
											v260 = any(&v259);
											if v260 {
												v263 = sub_r(v254, splat(1u32 as u32));
												v264 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v259[0], v259[1], v259[2], v259[3], v259[4], v259[5], v259[6], v259[7], v11, v12, v11, 0u32, v263[0], v263[1], v263[2], v263[3], v263[4], v263[5], v263[6], v263[7]);
												v265 = bsl_w(v259, v264, v240);
												v268 = eq64(and_r(v265, splat64(1u64 as u64)), splat64(0u64 as u64));
												v269 = and_r(v259, v268);
												v271 = bsl_w(v269, cat_w(v263, R([vdupq_n_u32(0); 8])), v258);
												v272 = orr_r(v257, v269);
												v273 = bic_r(v259, v272);
												v274 = any(&v273);
												if v274 {
													v282 = lo::<8, 16>(shr64(v265, (2u64 as u32) % 64));
													v285 = cge_r(sub_r(v282, splat(1u32 as u32)), v254);
													v286 = and_r(v273, v285);
													v287 = bsl_w(v286, splat64(v187 as u64), v271);
													v288 = orr_r(v272, v286);
													v289 = bic_r(v273, v288);
													v290 = any(&v289);
													if v290 {
														v293 = sub_r(v254, v282);
														v296 = ne64(and_r(v265, splat64(2u64 as u64)), splat64(0u64 as u64));
														v297 = and_r(v289, v296);
														v298 = cat_w(v293, R([vdupq_n_u32(0); 8]));
														v299 = bsl_w(v297, v298, v287);
														v300 = orr_r(v288, v297);
														v301 = bic_r(v289, v300);
														v303 = ceq_r(v293, splat(0u32 as u32));
														v304 = and_r(v301, v303);
														v305 = bsl_w(v304, splat64(v187 as u64), v299);
														v306 = orr_r(v300, v304);
														v307 = bic_r(v301, v306);
														v309 = bsl_w(v307, orr_r(splat64(v246 as u64), v298), v305);
														(v277, v278) = (v309, v265);
														break 'b77;
													} else {
														(v277, v278) = (v287, v265);
														break 'b77;
													}
												} else {
													(v277, v278) = (v271, v265);
													break 'b77;
												}
											} else {
												(v277, v278) = (v258, v240);
												break 'b77;
											}
										}
										v279 = bsl_w(v250, v277, v238);
										(v237, v238, v239, v240) = (v250, v279, v277, v278);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8((lo::<8, 16>(v238))); let ys = [0; 32]; let b = bits(&v173); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v177 = clt_r(v68, splat(v37 as u32));
						v178 = and_r(v10, v177);
						v179 = any(&v178);
						if v179 {
							'b57: {
								v313 = ceq_r(v68, splat(0u32 as u32));
								v314 = and_r(v178, v313);
								v315 = (4294967295u32 as u64);
								v316 = bic_r(v178, v314);
								v317 = any(&v316);
								if v317 {
									v326 = sub_r(v68, splat(1u32 as u32));
									v327 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v316[0], v316[1], v316[2], v316[3], v316[4], v316[5], v316[6], v316[7], v11, v12, v11, 0u32, v326[0], v326[1], v326[2], v326[3], v326[4], v326[5], v326[6], v326[7]);
									v330 = eq64(and_r(v327, splat64(1u64 as u64)), splat64(0u64 as u64));
									v331 = and_r(v316, v330);
									v333 = bsl_w(v331, cat_w(v326, R([vdupq_n_u32(0); 8])), splat64(v315 as u64));
									v334 = orr_r(v314, v331);
									v335 = bic_r(v316, v334);
									v336 = any(&v335);
									if v336 {
										v357 = lo::<8, 16>(shr64(v327, (2u64 as u32) % 64));
										v360 = cge_r(sub_r(v357, splat(1u32 as u32)), v68);
										v361 = and_r(v335, v360);
										v362 = bsl_w(v361, splat64(v315 as u64), v333);
										v363 = orr_r(v334, v361);
										v364 = bic_r(v335, v363);
										v365 = any(&v364);
										if v365 {
											v368 = sub_r(v68, v357);
											v371 = ne64(and_r(v327, splat64(2u64 as u64)), splat64(0u64 as u64));
											v372 = and_r(v364, v371);
											v373 = cat_w(v368, R([vdupq_n_u32(0); 8]));
											v374 = bsl_w(v372, v373, v362);
											v375 = orr_r(v363, v372);
											v376 = bic_r(v364, v375);
											v378 = ceq_r(v368, splat(0u32 as u32));
											v379 = and_r(v376, v378);
											v380 = bsl_w(v379, splat64(v315 as u64), v374);
											v381 = orr_r(v375, v379);
											v382 = bic_r(v376, v381);
											v385 = bsl_w(v382, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v373), v380);
											v339 = v385;
											break 'b57;
										} else {
											v339 = v362;
											break 'b57;
										}
									} else {
										v339 = v333;
										break 'b57;
									}
								} else {
									v339 = splat64(v315 as u64);
									break 'b57;
								}
							}
							v341 = v339;
							v345 = ne64(and_r(v341, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
							v346 = bic_r(v178, v345);
							v347 = lo::<8, 16>(v341);
							v350 = bsl_r(v178, bsl_r(v346, v347, orr_r(splat(2147483648u32 as u32), v347)), splat(4294967295u32 as u32));
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8(v350); let ys = [0; 32]; let b = bits(&v178); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							v320 = v350;
							break 'b51;
						} else {
							v320 = splat(4294967295u32 as u32);
							break 'b51;
						}
					}
					'b66: {
						v322 = ceq_r(v70, splat(31u32 as u32));
						v323 = and_r(v10, v322);
						v324 = any(&v323);
						if v324 {
							v388 = R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
							v391 = add64(splat64(v14 as u64), mul64(cat_w(v388, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let a = at(0u64.wrapping_add((v14 as u64)), v388, 4); let xs = words8(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))); let ys = [0; 32]; let b = bits(&v323); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v399 = cge_r(v68, splat(v37 as u32));
					v400 = and_r(v10, v399);
					v401 = bic_r(v10, v400);
					v402 = any(&v401);
					if v402 {
						(v406, v407, v408, v409, v410, v411, v412, v413) = (v401, 0u32, v320, splat(v23 as u32), splat(if v30 { u32::MAX } else { 0 }), splat64(v32 as u64), splat64(v32 as u64), splat(v23 as u32));
						'l74: loop {
							'b84: {
								v414 = any(&v406);
								if v414 {
									'b85: {
										v425 = (v407 < 7u32);
										if v425 {
											v429 = cne_r(and_r(v408, splat(2147483648u32 as u32)), splat(0u32 as u32));
											v432 = bsl_r(v406, and_r(v429, clt_r(v408, splat(4294967294u32 as u32))), splat(if v425 { u32::MAX } else { 0 }));
											v435 = v432;
											break 'b85;
										} else {
											v435 = splat(if v425 { u32::MAX } else { 0 });
											break 'b85;
										}
									}
									v436 = v435;
									v437 = and_r(v406, v436);
									v438 = any(&v437);
									if v438 {
										'b98: {
											v441 = and_r(v408, splat(2147483648u32.wrapping_sub(1u32) as u32));
											v442 = R(core::array::from_fn(|r| vshlq_u32(v441.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
											v446 = { let a = at(0u64.wrapping_add((v14 as u64)), v442, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v437); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v447 = bsl_r(v437, v446, v409);
											v448 = cge_r(v441, v169);
											v455 = bsl_r(v437, orr_r(v448, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v447.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v441.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v410);
											v456 = v455;
											v457 = and_r(v437, v456);
											v458 = any(&v457);
											if v458 {
												v464 = { let a = at(0u64.wrapping_add((v13 as u64)), v441, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v457); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v465 = bsl_r(v457, v464, splat(4294967294u32 as u32));
												v468 = v465;
												break 'b98;
											} else {
												v468 = splat(4294967294u32 as u32);
												break 'b98;
											}
										}
										'b110: {
											v470 = ceq_r(v468, splat(4294967294u32 as u32));
											v471 = and_r(v437, v470);
											v472 = any(&v471);
											if v472 {
												'b115: {
													v475 = ceq_r(v441, splat(0u32 as u32));
													v476 = and_r(v471, v475);
													v477 = (4294967295u32 as u64);
													v478 = bsl_w(v476, splat64(v477 as u64), v411);
													v479 = bic_r(v471, v476);
													v480 = any(&v479);
													if v480 {
														v491 = sub_r(v441, splat(1u32 as u32));
														v492 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v479[0], v479[1], v479[2], v479[3], v479[4], v479[5], v479[6], v479[7], v11, v12, v11, 0u32, v491[0], v491[1], v491[2], v491[3], v491[4], v491[5], v491[6], v491[7]);
														v493 = bsl_w(v479, v492, v412);
														v496 = eq64(and_r(v493, splat64(1u64 as u64)), splat64(0u64 as u64));
														v497 = and_r(v479, v496);
														v499 = bsl_w(v497, cat_w(v491, R([vdupq_n_u32(0); 8])), v478);
														v500 = orr_r(v476, v497);
														v501 = bic_r(v479, v500);
														v502 = any(&v501);
														if v502 {
															v520 = lo::<8, 16>(shr64(v493, (2u64 as u32) % 64));
															v523 = cge_r(sub_r(v520, splat(1u32 as u32)), v441);
															v524 = and_r(v501, v523);
															v525 = bsl_w(v524, splat64(v477 as u64), v499);
															v526 = orr_r(v500, v524);
															v527 = bic_r(v501, v526);
															v528 = any(&v527);
															if v528 {
																v531 = sub_r(v441, v520);
																v534 = ne64(and_r(v493, splat64(2u64 as u64)), splat64(0u64 as u64));
																v535 = and_r(v527, v534);
																v536 = cat_w(v531, R([vdupq_n_u32(0); 8]));
																v537 = bsl_w(v535, v536, v525);
																v538 = orr_r(v526, v535);
																v539 = bic_r(v527, v538);
																v541 = ceq_r(v531, splat(0u32 as u32));
																v542 = and_r(v539, v541);
																v543 = bsl_w(v542, splat64(v477 as u64), v537);
																v544 = orr_r(v538, v542);
																v545 = bic_r(v539, v544);
																v548 = bsl_w(v545, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v536), v543);
																(v505, v506) = (v548, v493);
																break 'b115;
															} else {
																(v505, v506) = (v525, v493);
																break 'b115;
															}
														} else {
															(v505, v506) = (v499, v493);
															break 'b115;
														}
													} else {
														(v505, v506) = (v478, v412);
														break 'b115;
													}
												}
												v510 = ne64(and_r(v505, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
												v511 = and_r(v471, v510);
												v512 = bic_r(v471, v510);
												v513 = lo::<8, 16>(v505);
												v516 = bsl_r(v512, v513, bsl_r(v511, orr_r(splat(2147483648u32 as u32), v513), v413));
												v517 = bsl_r(v471, v516, v468);
												(v483, v484, v485, v486) = (v517, v505, v506, v516);
												break 'b110;
											} else {
												(v483, v484, v485, v486) = (v468, v411, v412, v413);
												break 'b110;
											}
										}
										v487 = bsl_r(v437, v483, v408);
										v488 = bic_r(v437, v400);
										v489 = any(&v488);
										if v489 {
											v551 = v407.wrapping_add(1u32);
											(v406, v407, v408, v409, v410, v411, v412, v413) = (v488, v551, v487, v447, v455, v484, v485, v486);
											continue 'l74;
										} else {
											v416 = v487;
											break 'b84;
										}
									} else {
										v416 = v408;
										break 'b84;
									}
								} else {
									v416 = v408;
									break 'b84;
								}
							}
							'b92: {
								v418 = cne_r(and_r(v416, splat(2147483648u32 as u32)), splat(0u32 as u32));
								v421 = and_r(v418, clt_r(v416, splat(4294967294u32 as u32)));
								v422 = and_r(v401, v421);
								v423 = any(&v422);
								if v423 {
									'b97: {
										v555 = and_r(v416, splat(2147483648u32.wrapping_sub(1u32) as u32));
										v557 = ceq_r(v555, splat(0u32 as u32));
										v558 = and_r(v422, v557);
										v559 = (4294967295u32 as u64);
										v560 = bic_r(v422, v558);
										v561 = any(&v560);
										if v561 {
											v570 = sub_r(v555, splat(1u32 as u32));
											v571 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v560[0], v560[1], v560[2], v560[3], v560[4], v560[5], v560[6], v560[7], v11, v12, v11, 0u32, v570[0], v570[1], v570[2], v570[3], v570[4], v570[5], v570[6], v570[7]);
											v574 = eq64(and_r(v571, splat64(1u64 as u64)), splat64(0u64 as u64));
											v575 = and_r(v560, v574);
											v577 = bsl_w(v575, cat_w(v570, R([vdupq_n_u32(0); 8])), splat64(v559 as u64));
											v578 = orr_r(v558, v575);
											v579 = bic_r(v560, v578);
											v580 = any(&v579);
											if v580 {
												v584 = lo::<8, 16>(shr64(v571, (2u64 as u32) % 64));
												v587 = cge_r(sub_r(v584, splat(1u32 as u32)), v555);
												v588 = and_r(v579, v587);
												v589 = bsl_w(v588, splat64(v559 as u64), v577);
												v590 = orr_r(v578, v588);
												v591 = bic_r(v579, v590);
												v592 = any(&v591);
												if v592 {
													v595 = sub_r(v555, v584);
													v598 = ne64(and_r(v571, splat64(2u64 as u64)), splat64(0u64 as u64));
													v599 = and_r(v591, v598);
													v600 = cat_w(v595, R([vdupq_n_u32(0); 8]));
													v601 = bsl_w(v599, v600, v589);
													v602 = orr_r(v590, v599);
													v603 = bic_r(v591, v602);
													v605 = ceq_r(v595, splat(0u32 as u32));
													v606 = and_r(v603, v605);
													v607 = bsl_w(v606, splat64(v559 as u64), v601);
													v608 = orr_r(v602, v606);
													v609 = bic_r(v603, v608);
													v612 = bsl_w(v609, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v600), v607);
													(v615, v616, v617, v618) = (v422, v612, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												} else {
													(v615, v616, v617, v618) = (v422, v589, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												}
											} else {
												(v615, v616, v617, v618) = (v422, v577, splat64(v32 as u64), splat64(v32 as u64));
												break 'b97;
											}
										} else {
											(v615, v616, v617, v618) = (v422, splat64(v559 as u64), splat64(v32 as u64), splat64(v32 as u64));
											break 'b97;
										}
									}
									'l97: loop {
										'b107: {
											v619 = any(&v615);
											if v619 {
												v624 = 1u64.wrapping_shl(32u64 as u32);
												v627 = ne64(and_r(v616, splat64(v624 as u64)), splat64(0u64 as u64));
												v628 = and_r(v615, v627);
												v629 = any(&v628);
												if v629 {
													'b120: {
														v632 = lo::<8, 16>(v616);
														v634 = ceq_r(v632, splat(0u32 as u32));
														v635 = and_r(v628, v634);
														v636 = bsl_w(v635, splat64(v559 as u64), v617);
														v637 = bic_r(v628, v635);
														v638 = any(&v637);
														if v638 {
															v641 = sub_r(v632, splat(1u32 as u32));
															v642 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v637[0], v637[1], v637[2], v637[3], v637[4], v637[5], v637[6], v637[7], v11, v12, v11, 0u32, v641[0], v641[1], v641[2], v641[3], v641[4], v641[5], v641[6], v641[7]);
															v643 = bsl_w(v637, v642, v618);
															v646 = eq64(and_r(v643, splat64(1u64 as u64)), splat64(0u64 as u64));
															v647 = and_r(v637, v646);
															v649 = bsl_w(v647, cat_w(v641, R([vdupq_n_u32(0); 8])), v636);
															v650 = orr_r(v635, v647);
															v651 = bic_r(v637, v650);
															v652 = any(&v651);
															if v652 {
																v660 = lo::<8, 16>(shr64(v643, (2u64 as u32) % 64));
																v663 = cge_r(sub_r(v660, splat(1u32 as u32)), v632);
																v664 = and_r(v651, v663);
																v665 = bsl_w(v664, splat64(v559 as u64), v649);
																v666 = orr_r(v650, v664);
																v667 = bic_r(v651, v666);
																v668 = any(&v667);
																if v668 {
																	v671 = sub_r(v632, v660);
																	v674 = ne64(and_r(v643, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v675 = and_r(v667, v674);
																	v676 = cat_w(v671, R([vdupq_n_u32(0); 8]));
																	v677 = bsl_w(v675, v676, v665);
																	v678 = orr_r(v666, v675);
																	v679 = bic_r(v667, v678);
																	v681 = ceq_r(v671, splat(0u32 as u32));
																	v682 = and_r(v679, v681);
																	v683 = bsl_w(v682, splat64(v559 as u64), v677);
																	v684 = orr_r(v678, v682);
																	v685 = bic_r(v679, v684);
																	v687 = bsl_w(v685, orr_r(splat64(v624 as u64), v676), v683);
																	(v655, v656) = (v687, v643);
																	break 'b120;
																} else {
																	(v655, v656) = (v665, v643);
																	break 'b120;
																}
															} else {
																(v655, v656) = (v649, v643);
																break 'b120;
															}
														} else {
															(v655, v656) = (v636, v618);
															break 'b120;
														}
													}
													v657 = bsl_w(v628, v655, v616);
													(v615, v616, v617, v618) = (v628, v657, v655, v656);
													continue 'l97;
												} else {
													break 'b107;
												}
											} else {
												break 'b107;
											}
										}
										v622 = bsl_r(v422, (lo::<8, 16>(v616)), v416);
										v564 = v622;
										break 'b92;
									}
								} else {
									v564 = v416;
									break 'b92;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8(v564); let ys = [0; 32]; let b = bits(&v401); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `parent_back`'s chunk of every lane.
unsafe fn b0_parent_back_f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v10: R<8>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v22: R<8>;
	let mut v23: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v37: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v54: u32;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v73: u32;
	let mut v74: u64;
	let mut v77: u32;
	let mut v79: R<8>;
	let mut v80: R<8>;
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v58: u32;
	let mut v63: u32;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: R<8>;
	let mut v88: bool;
	let mut v90: R<8>;
	let mut v91: R<8>;
	let mut v95: R<8>;
	let mut v93: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v106: R<8>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v110: R<8>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v113: R<8>;
	let mut v117: bool;
	let mut v123: R<8>;
	let mut v124: R<8>;
	let mut v125: bool;
	let mut v139: bool;
	let mut v140: R<8>;
	let mut v141: u32;
	let mut v120: R<8>;
	let mut v143: u32;
	let mut v134: R<8>;
	let mut v151: R<8>;
	let mut v152: bool;
	let mut v153: R<8>;
	let mut v154: bool;
	let mut v156: u32;
	let mut v147: bool;
	let mut v165: R<8>;
	let mut v168: R<8>;
	let mut v171: R<8>;
	let mut v172: bool;
	let mut v175: R<8>;
	let mut v176: bool;
	let mut v180: R<16>;
	let mut v182: R<8>;
	let mut v183: R<8>;
	let mut v184: u64;
	let mut v185: R<8>;
	let mut v186: bool;
	let mut v310: R<8>;
	let mut v311: R<8>;
	let mut v312: u64;
	let mut v313: R<8>;
	let mut v314: bool;
	let mut v317: R<8>;
	let mut v189: R<8>;
	let mut v190: R<16>;
	let mut v193: R<8>;
	let mut v194: R<8>;
	let mut v196: R<16>;
	let mut v197: R<8>;
	let mut v198: R<8>;
	let mut v199: bool;
	let mut v234: R<8>;
	let mut v235: R<16>;
	let mut v236: R<16>;
	let mut v237: R<16>;
	let mut v322: R<8>;
	let mut v323: R<16>;
	let mut v326: R<8>;
	let mut v327: R<8>;
	let mut v329: R<16>;
	let mut v330: R<8>;
	let mut v331: R<8>;
	let mut v332: bool;
	let mut v335: R<16>;
	let mut v319: R<8>;
	let mut v320: bool;
	let mut v203: R<8>;
	let mut v206: R<8>;
	let mut v207: R<8>;
	let mut v208: R<16>;
	let mut v209: R<8>;
	let mut v210: R<8>;
	let mut v211: bool;
	let mut v238: bool;
	let mut v353: R<8>;
	let mut v356: R<8>;
	let mut v357: R<8>;
	let mut v358: R<16>;
	let mut v359: R<8>;
	let mut v360: R<8>;
	let mut v361: bool;
	let mut v337: R<16>;
	let mut v341: R<8>;
	let mut v342: R<8>;
	let mut v343: R<8>;
	let mut v346: R<8>;
	let mut v350: R<8>;
	let mut v384: R<8>;
	let mut v387: R<16>;
	let mut v391: R<8>;
	let mut v214: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<16>;
	let mut v220: R<16>;
	let mut v221: R<8>;
	let mut v222: R<8>;
	let mut v224: R<8>;
	let mut v225: R<8>;
	let mut v226: R<16>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v231: R<16>;
	let mut v243: u64;
	let mut v246: R<8>;
	let mut v247: R<8>;
	let mut v248: bool;
	let mut v364: R<8>;
	let mut v367: R<8>;
	let mut v368: R<8>;
	let mut v369: R<16>;
	let mut v370: R<16>;
	let mut v371: R<8>;
	let mut v372: R<8>;
	let mut v374: R<8>;
	let mut v375: R<8>;
	let mut v376: R<16>;
	let mut v377: R<8>;
	let mut v378: R<8>;
	let mut v381: R<16>;
	let mut v395: R<8>;
	let mut v396: R<8>;
	let mut v397: bool;
	let mut v251: R<8>;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v255: R<16>;
	let mut v256: R<8>;
	let mut v257: bool;
	let mut v241: R<8>;
	let mut v401: R<8>;
	let mut v402: u32;
	let mut v403: R<8>;
	let mut v404: R<8>;
	let mut v405: R<8>;
	let mut v406: R<16>;
	let mut v407: R<16>;
	let mut v408: R<8>;
	let mut v260: R<8>;
	let mut v261: R<16>;
	let mut v262: R<16>;
	let mut v265: R<8>;
	let mut v266: R<8>;
	let mut v268: R<16>;
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v271: bool;
	let mut v274: R<16>;
	let mut v275: R<16>;
	let mut v409: bool;
	let mut v279: R<8>;
	let mut v282: R<8>;
	let mut v283: R<8>;
	let mut v284: R<16>;
	let mut v285: R<8>;
	let mut v286: R<8>;
	let mut v287: bool;
	let mut v276: R<16>;
	let mut v420: bool;
	let mut v411: R<8>;
	let mut v290: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v295: R<16>;
	let mut v296: R<16>;
	let mut v297: R<8>;
	let mut v298: R<8>;
	let mut v300: R<8>;
	let mut v301: R<8>;
	let mut v302: R<16>;
	let mut v303: R<8>;
	let mut v304: R<8>;
	let mut v306: R<16>;
	let mut v424: R<8>;
	let mut v427: R<8>;
	let mut v430: R<8>;
	let mut v413: R<8>;
	let mut v416: R<8>;
	let mut v417: R<8>;
	let mut v418: bool;
	let mut v431: R<8>;
	let mut v432: R<8>;
	let mut v433: bool;
	let mut v550: R<8>;
	let mut v552: R<8>;
	let mut v553: R<8>;
	let mut v554: u64;
	let mut v555: R<8>;
	let mut v556: bool;
	let mut v559: R<8>;
	let mut v436: R<8>;
	let mut v437: R<8>;
	let mut v441: R<8>;
	let mut v442: R<8>;
	let mut v443: R<8>;
	let mut v450: R<8>;
	let mut v451: R<8>;
	let mut v452: R<8>;
	let mut v453: bool;
	let mut v565: R<8>;
	let mut v566: R<16>;
	let mut v569: R<8>;
	let mut v570: R<8>;
	let mut v572: R<16>;
	let mut v573: R<8>;
	let mut v574: R<8>;
	let mut v575: bool;
	let mut v610: R<8>;
	let mut v611: R<16>;
	let mut v612: R<16>;
	let mut v613: R<16>;
	let mut v563: R<8>;
	let mut v459: R<8>;
	let mut v460: R<8>;
	let mut v463: R<8>;
	let mut v579: R<8>;
	let mut v582: R<8>;
	let mut v583: R<8>;
	let mut v584: R<16>;
	let mut v585: R<8>;
	let mut v586: R<8>;
	let mut v587: bool;
	let mut v614: bool;
	let mut v465: R<8>;
	let mut v466: R<8>;
	let mut v467: bool;
	let mut v590: R<8>;
	let mut v593: R<8>;
	let mut v594: R<8>;
	let mut v595: R<16>;
	let mut v596: R<16>;
	let mut v597: R<8>;
	let mut v598: R<8>;
	let mut v600: R<8>;
	let mut v601: R<8>;
	let mut v602: R<16>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v607: R<16>;
	let mut v619: u64;
	let mut v622: R<8>;
	let mut v623: R<8>;
	let mut v624: bool;
	let mut v470: R<8>;
	let mut v471: R<8>;
	let mut v472: u64;
	let mut v473: R<16>;
	let mut v474: R<8>;
	let mut v475: bool;
	let mut v478: R<8>;
	let mut v479: R<16>;
	let mut v480: R<16>;
	let mut v481: R<8>;
	let mut v627: R<8>;
	let mut v629: R<8>;
	let mut v630: R<8>;
	let mut v631: R<16>;
	let mut v632: R<8>;
	let mut v633: bool;
	let mut v617: R<8>;
	let mut v486: R<8>;
	let mut v487: R<16>;
	let mut v488: R<16>;
	let mut v491: R<8>;
	let mut v492: R<8>;
	let mut v494: R<16>;
	let mut v495: R<8>;
	let mut v496: R<8>;
	let mut v497: bool;
	let mut v500: R<16>;
	let mut v501: R<16>;
	let mut v482: R<8>;
	let mut v483: R<8>;
	let mut v484: bool;
	let mut v636: R<8>;
	let mut v637: R<16>;
	let mut v638: R<16>;
	let mut v641: R<8>;
	let mut v642: R<8>;
	let mut v644: R<16>;
	let mut v645: R<8>;
	let mut v646: R<8>;
	let mut v647: bool;
	let mut v650: R<16>;
	let mut v651: R<16>;
	let mut v515: R<8>;
	let mut v518: R<8>;
	let mut v519: R<8>;
	let mut v520: R<16>;
	let mut v521: R<8>;
	let mut v522: R<8>;
	let mut v523: bool;
	let mut v505: R<8>;
	let mut v506: R<8>;
	let mut v507: R<8>;
	let mut v508: R<8>;
	let mut v511: R<8>;
	let mut v512: R<8>;
	let mut v546: u32;
	let mut v655: R<8>;
	let mut v658: R<8>;
	let mut v659: R<8>;
	let mut v660: R<16>;
	let mut v661: R<8>;
	let mut v662: R<8>;
	let mut v663: bool;
	let mut v652: R<16>;
	let mut v526: R<8>;
	let mut v529: R<8>;
	let mut v530: R<8>;
	let mut v531: R<16>;
	let mut v532: R<16>;
	let mut v533: R<8>;
	let mut v534: R<8>;
	let mut v536: R<8>;
	let mut v537: R<8>;
	let mut v538: R<16>;
	let mut v539: R<8>;
	let mut v540: R<8>;
	let mut v543: R<16>;
	let mut v666: R<8>;
	let mut v669: R<8>;
	let mut v670: R<8>;
	let mut v671: R<16>;
	let mut v672: R<16>;
	let mut v673: R<8>;
	let mut v674: R<8>;
	let mut v676: R<8>;
	let mut v677: R<8>;
	let mut v678: R<16>;
	let mut v679: R<8>;
	let mut v680: R<8>;
	let mut v682: R<16>;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 8]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as u64);
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v22 = R([vdupq_n_u32(0); 8]);
		v23 = 0u32;
		v30 = false;
		v32 = 0u64;
		v37 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v17 != 0)) {
			v40 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v44 = (((v17.wrapping_add((((v18 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v40 >= v44)) {
				return;
			} else {
				v49 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v54 = (((v17.wrapping_add((((v18.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v49 >= v54)) {
					return;
				} else {
					v58 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v63 = (((v17.wrapping_add((((v18.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v58 >= v63)) {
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
	v68 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v69 = iota(cx.lid0);
	v70 = and_r(v69, splat(31u32 as u32));
	v73 = v37.wrapping_add(1023u32).checked_div(1024u32).unwrap_or(0).wrapping_add(1u32);
	v74 = v15.wrapping_add(128u64);
	v77 = v73.wrapping_add(256u32).wrapping_sub(1u32).checked_div(256u32).unwrap_or(0);
	(v79, v80, v81, v82, v83) = (v10, splat(v23 as u32), splat(v23 as u32), v22, splat(v23 as u32));
	'l8: loop {
		'b13: {
			v84 = v74.wrapping_add(0u64);
			v85 = (if any(&v79) { AtomicU32::from_ptr((v84 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			v86 = bsl_r(v79, splat(v85 as u32), v80);
			v88 = (words8(clt_r(v86, splat(v77 as u32)))[first(&v79) & 31] != 0);
			if v88 {
				v90 = { let b = bits(&v79); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v84 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v91 = bsl_r(v79, v90, v81);
				v95 = v91;
				break 'b13;
			} else {
				v93 = bsl_r(v79, splat(v77 as u32), v81);
				v95 = v93;
				break 'b13;
			}
		}
		'b17: {
			v97 = cge_r(v95, splat(v77 as u32));
			v98 = and_r(v79, v97);
			v99 = orr_r(v82, v98);
			v100 = bic_r(v79, v99);
			v101 = any(&v100);
			if v101 {
				v103 = mul_r(v95, splat(256u32 as u32));
				v104 = add_r(v103, splat(256u32 as u32));
				v106 = clt_r(v104, splat(v73 as u32));
				v107 = and_r(v100, v106);
				v108 = bic_r(v100, v106);
				v110 = bsl_r(v108, splat(v73 as u32), bsl_r(v107, v104, v83));
				(v115, v116) = (v100, v103);
				'l16: loop {
					'b24: {
						v117 = any(&v115);
						if v117 {
							v123 = clt_r(v116, v110);
							v124 = and_r(v115, v123);
							v125 = any(&v124);
							if v125 {
								{ let i = words8(v116); stj_u32(v124, splat(0u32 as u32), |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								if v125 {
									v134 = add_r(v116, splat(1u32 as u32));
									(v115, v116) = (v124, v134);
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
					{ let b = bits(&v100); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v74.wrapping_add(128u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					v113 = v110;
					break 'b17;
				}
			} else {
				v113 = v83;
				break 'b17;
			}
		}
		if v101 {
			(v79, v80, v81, v82, v83) = (v100, v86, v95, v99, v113);
			continue 'l8;
		} else {
			(v139, v140, v141) = (v30, v22, 0u32);
			'l25: loop {
				'b30: {
					v143 = (if true { AtomicU32::from_ptr((v74.wrapping_add(128u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					if ((v143 >= v77)) {
						(v151, v152) = (v10, true);
						break 'b30;
					} else {
						(v151, v152) = (v140, v139);
						break 'b30;
					}
				}
				'b35: {
					v153 = bic_r(v10, v151);
					v154 = any(&v153);
					if v154 {
						v156 = v141.wrapping_add(1u32);
						if v154 {
							if ((v156 < 65536u32)) {
								(v139, v140, v141) = (v152, v151, v156);
								continue 'l25;
							} else {
								break 'b35;
							}
						} else {
							break 'b35;
						}
					} else {
						break 'b35;
					}
				}
				'b40: {
					v147 = (!(if any(&v153) { false } else { v152 }));
					if v147 {
						{ let b = bits(&v10); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15.wrapping_add(384u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v168 = sub_r(v68, v69);
				if v147 {
					v171 = clt_r(v68, splat(v37 as u32));
					v172 = any(&v171);
					if v172 {
						'b54: {
							v180 = add64(splat64(v13 as u64), mul64(cat_w(v68, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v182 = ceq_r(v68, splat(0u32 as u32));
							v183 = and_r(v171, v182);
							v184 = (4294967295u32 as u64);
							v185 = bic_r(v171, v183);
							v186 = any(&v185);
							if v186 {
								v189 = sub_r(v68, splat(1u32 as u32));
								v190 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v185[0], v185[1], v185[2], v185[3], v185[4], v185[5], v185[6], v185[7], v11, v12, v11, 0u32, v189[0], v189[1], v189[2], v189[3], v189[4], v189[5], v189[6], v189[7]);
								v193 = eq64(and_r(v190, splat64(1u64 as u64)), splat64(0u64 as u64));
								v194 = and_r(v185, v193);
								v196 = bsl_w(v194, cat_w(v189, R([vdupq_n_u32(0); 8])), splat64(v184 as u64));
								v197 = orr_r(v183, v194);
								v198 = bic_r(v185, v197);
								v199 = any(&v198);
								if v199 {
									v203 = lo::<8, 16>(shr64(v190, (2u64 as u32) % 64));
									v206 = cge_r(sub_r(v203, splat(1u32 as u32)), v68);
									v207 = and_r(v198, v206);
									v208 = bsl_w(v207, splat64(v184 as u64), v196);
									v209 = orr_r(v197, v207);
									v210 = bic_r(v198, v209);
									v211 = any(&v210);
									if v211 {
										v214 = sub_r(v68, v203);
										v217 = ne64(and_r(v190, splat64(2u64 as u64)), splat64(0u64 as u64));
										v218 = and_r(v210, v217);
										v219 = cat_w(v214, R([vdupq_n_u32(0); 8]));
										v220 = bsl_w(v218, v219, v208);
										v221 = orr_r(v209, v218);
										v222 = bic_r(v210, v221);
										v224 = ceq_r(v214, splat(0u32 as u32));
										v225 = and_r(v222, v224);
										v226 = bsl_w(v225, splat64(v184 as u64), v220);
										v227 = orr_r(v221, v225);
										v228 = bic_r(v222, v227);
										v231 = bsl_w(v228, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v219), v226);
										(v234, v235, v236, v237) = (v171, v231, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									} else {
										(v234, v235, v236, v237) = (v171, v208, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									}
								} else {
									(v234, v235, v236, v237) = (v171, v196, splat64(v32 as u64), splat64(v32 as u64));
									break 'b54;
								}
							} else {
								(v234, v235, v236, v237) = (v171, splat64(v184 as u64), splat64(v32 as u64), splat64(v32 as u64));
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v238 = any(&v234);
								if v238 {
									v243 = 1u64.wrapping_shl(32u64 as u32);
									v246 = ne64(and_r(v235, splat64(v243 as u64)), splat64(0u64 as u64));
									v247 = and_r(v234, v246);
									v248 = any(&v247);
									if v248 {
										'b77: {
											v251 = lo::<8, 16>(v235);
											v253 = ceq_r(v251, splat(0u32 as u32));
											v254 = and_r(v247, v253);
											v255 = bsl_w(v254, splat64(v184 as u64), v236);
											v256 = bic_r(v247, v254);
											v257 = any(&v256);
											if v257 {
												v260 = sub_r(v251, splat(1u32 as u32));
												v261 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v256[0], v256[1], v256[2], v256[3], v256[4], v256[5], v256[6], v256[7], v11, v12, v11, 0u32, v260[0], v260[1], v260[2], v260[3], v260[4], v260[5], v260[6], v260[7]);
												v262 = bsl_w(v256, v261, v237);
												v265 = eq64(and_r(v262, splat64(1u64 as u64)), splat64(0u64 as u64));
												v266 = and_r(v256, v265);
												v268 = bsl_w(v266, cat_w(v260, R([vdupq_n_u32(0); 8])), v255);
												v269 = orr_r(v254, v266);
												v270 = bic_r(v256, v269);
												v271 = any(&v270);
												if v271 {
													v279 = lo::<8, 16>(shr64(v262, (2u64 as u32) % 64));
													v282 = cge_r(sub_r(v279, splat(1u32 as u32)), v251);
													v283 = and_r(v270, v282);
													v284 = bsl_w(v283, splat64(v184 as u64), v268);
													v285 = orr_r(v269, v283);
													v286 = bic_r(v270, v285);
													v287 = any(&v286);
													if v287 {
														v290 = sub_r(v251, v279);
														v293 = ne64(and_r(v262, splat64(2u64 as u64)), splat64(0u64 as u64));
														v294 = and_r(v286, v293);
														v295 = cat_w(v290, R([vdupq_n_u32(0); 8]));
														v296 = bsl_w(v294, v295, v284);
														v297 = orr_r(v285, v294);
														v298 = bic_r(v286, v297);
														v300 = ceq_r(v290, splat(0u32 as u32));
														v301 = and_r(v298, v300);
														v302 = bsl_w(v301, splat64(v184 as u64), v296);
														v303 = orr_r(v297, v301);
														v304 = bic_r(v298, v303);
														v306 = bsl_w(v304, orr_r(splat64(v243 as u64), v295), v302);
														(v274, v275) = (v306, v262);
														break 'b77;
													} else {
														(v274, v275) = (v284, v262);
														break 'b77;
													}
												} else {
													(v274, v275) = (v268, v262);
													break 'b77;
												}
											} else {
												(v274, v275) = (v255, v237);
												break 'b77;
											}
										}
										v276 = bsl_w(v247, v274, v235);
										(v234, v235, v236, v237) = (v247, v276, v274, v275);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8((lo::<8, 16>(v235))); let ys = [0; 32]; let b = bits(&v171); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v175 = clt_r(v68, splat(v37 as u32));
						v176 = any(&v175);
						if v176 {
							'b57: {
								v310 = ceq_r(v68, splat(0u32 as u32));
								v311 = and_r(v175, v310);
								v312 = (4294967295u32 as u64);
								v313 = bic_r(v175, v311);
								v314 = any(&v313);
								if v314 {
									v322 = sub_r(v68, splat(1u32 as u32));
									v323 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v313[0], v313[1], v313[2], v313[3], v313[4], v313[5], v313[6], v313[7], v11, v12, v11, 0u32, v322[0], v322[1], v322[2], v322[3], v322[4], v322[5], v322[6], v322[7]);
									v326 = eq64(and_r(v323, splat64(1u64 as u64)), splat64(0u64 as u64));
									v327 = and_r(v313, v326);
									v329 = bsl_w(v327, cat_w(v322, R([vdupq_n_u32(0); 8])), splat64(v312 as u64));
									v330 = orr_r(v311, v327);
									v331 = bic_r(v313, v330);
									v332 = any(&v331);
									if v332 {
										v353 = lo::<8, 16>(shr64(v323, (2u64 as u32) % 64));
										v356 = cge_r(sub_r(v353, splat(1u32 as u32)), v68);
										v357 = and_r(v331, v356);
										v358 = bsl_w(v357, splat64(v312 as u64), v329);
										v359 = orr_r(v330, v357);
										v360 = bic_r(v331, v359);
										v361 = any(&v360);
										if v361 {
											v364 = sub_r(v68, v353);
											v367 = ne64(and_r(v323, splat64(2u64 as u64)), splat64(0u64 as u64));
											v368 = and_r(v360, v367);
											v369 = cat_w(v364, R([vdupq_n_u32(0); 8]));
											v370 = bsl_w(v368, v369, v358);
											v371 = orr_r(v359, v368);
											v372 = bic_r(v360, v371);
											v374 = ceq_r(v364, splat(0u32 as u32));
											v375 = and_r(v372, v374);
											v376 = bsl_w(v375, splat64(v312 as u64), v370);
											v377 = orr_r(v371, v375);
											v378 = bic_r(v372, v377);
											v381 = bsl_w(v378, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v369), v376);
											v335 = v381;
											break 'b57;
										} else {
											v335 = v358;
											break 'b57;
										}
									} else {
										v335 = v329;
										break 'b57;
									}
								} else {
									v335 = splat64(v312 as u64);
									break 'b57;
								}
							}
							v337 = v335;
							v341 = ne64(and_r(v337, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
							v342 = bic_r(v175, v341);
							v343 = lo::<8, 16>(v337);
							v346 = bsl_r(v175, bsl_r(v342, v343, orr_r(splat(2147483648u32 as u32), v343)), splat(4294967295u32 as u32));
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8(v346); let ys = [0; 32]; let b = bits(&v175); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							v317 = v346;
							break 'b51;
						} else {
							v317 = splat(4294967295u32 as u32);
							break 'b51;
						}
					}
					'b66: {
						v319 = ceq_r(v70, splat(31u32 as u32));
						v320 = any(&v319);
						if v320 {
							v384 = R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
							v387 = add64(splat64(v14 as u64), mul64(cat_w(v384, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let a = at(0u64.wrapping_add((v14 as u64)), v384, 4); let xs = words8(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))); let ys = [0; 32]; let b = bits(&v319); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v395 = cge_r(v68, splat(v37 as u32));
					v396 = bic_r(v10, v395);
					v397 = any(&v396);
					if v397 {
						(v401, v402, v403, v404, v405, v406, v407, v408) = (v396, 0u32, v317, splat(v23 as u32), splat(if v30 { u32::MAX } else { 0 }), splat64(v32 as u64), splat64(v32 as u64), splat(v23 as u32));
						'l74: loop {
							'b84: {
								v409 = any(&v401);
								if v409 {
									'b85: {
										v420 = (v402 < 7u32);
										if v420 {
											v424 = cne_r(and_r(v403, splat(2147483648u32 as u32)), splat(0u32 as u32));
											v427 = bsl_r(v401, and_r(v424, clt_r(v403, splat(4294967294u32 as u32))), splat(if v420 { u32::MAX } else { 0 }));
											v430 = v427;
											break 'b85;
										} else {
											v430 = splat(if v420 { u32::MAX } else { 0 });
											break 'b85;
										}
									}
									v431 = v430;
									v432 = and_r(v401, v431);
									v433 = any(&v432);
									if v433 {
										'b98: {
											v436 = and_r(v403, splat(2147483648u32.wrapping_sub(1u32) as u32));
											v437 = R(core::array::from_fn(|r| vshlq_u32(v436.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
											v441 = { let a = at(0u64.wrapping_add((v14 as u64)), v437, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v432); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v442 = bsl_r(v432, v441, v404);
											v443 = cge_r(v436, v168);
											v450 = bsl_r(v432, orr_r(v443, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v442.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v436.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v405);
											v451 = v450;
											v452 = and_r(v432, v451);
											v453 = any(&v452);
											if v453 {
												v459 = { let a = at(0u64.wrapping_add((v13 as u64)), v436, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v452); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v460 = bsl_r(v452, v459, splat(4294967294u32 as u32));
												v463 = v460;
												break 'b98;
											} else {
												v463 = splat(4294967294u32 as u32);
												break 'b98;
											}
										}
										'b110: {
											v465 = ceq_r(v463, splat(4294967294u32 as u32));
											v466 = and_r(v432, v465);
											v467 = any(&v466);
											if v467 {
												'b115: {
													v470 = ceq_r(v436, splat(0u32 as u32));
													v471 = and_r(v466, v470);
													v472 = (4294967295u32 as u64);
													v473 = bsl_w(v471, splat64(v472 as u64), v406);
													v474 = bic_r(v466, v471);
													v475 = any(&v474);
													if v475 {
														v486 = sub_r(v436, splat(1u32 as u32));
														v487 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v474[0], v474[1], v474[2], v474[3], v474[4], v474[5], v474[6], v474[7], v11, v12, v11, 0u32, v486[0], v486[1], v486[2], v486[3], v486[4], v486[5], v486[6], v486[7]);
														v488 = bsl_w(v474, v487, v407);
														v491 = eq64(and_r(v488, splat64(1u64 as u64)), splat64(0u64 as u64));
														v492 = and_r(v474, v491);
														v494 = bsl_w(v492, cat_w(v486, R([vdupq_n_u32(0); 8])), v473);
														v495 = orr_r(v471, v492);
														v496 = bic_r(v474, v495);
														v497 = any(&v496);
														if v497 {
															v515 = lo::<8, 16>(shr64(v488, (2u64 as u32) % 64));
															v518 = cge_r(sub_r(v515, splat(1u32 as u32)), v436);
															v519 = and_r(v496, v518);
															v520 = bsl_w(v519, splat64(v472 as u64), v494);
															v521 = orr_r(v495, v519);
															v522 = bic_r(v496, v521);
															v523 = any(&v522);
															if v523 {
																v526 = sub_r(v436, v515);
																v529 = ne64(and_r(v488, splat64(2u64 as u64)), splat64(0u64 as u64));
																v530 = and_r(v522, v529);
																v531 = cat_w(v526, R([vdupq_n_u32(0); 8]));
																v532 = bsl_w(v530, v531, v520);
																v533 = orr_r(v521, v530);
																v534 = bic_r(v522, v533);
																v536 = ceq_r(v526, splat(0u32 as u32));
																v537 = and_r(v534, v536);
																v538 = bsl_w(v537, splat64(v472 as u64), v532);
																v539 = orr_r(v533, v537);
																v540 = bic_r(v534, v539);
																v543 = bsl_w(v540, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v531), v538);
																(v500, v501) = (v543, v488);
																break 'b115;
															} else {
																(v500, v501) = (v520, v488);
																break 'b115;
															}
														} else {
															(v500, v501) = (v494, v488);
															break 'b115;
														}
													} else {
														(v500, v501) = (v473, v407);
														break 'b115;
													}
												}
												v505 = ne64(and_r(v500, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
												v506 = and_r(v466, v505);
												v507 = bic_r(v466, v505);
												v508 = lo::<8, 16>(v500);
												v511 = bsl_r(v507, v508, bsl_r(v506, orr_r(splat(2147483648u32 as u32), v508), v408));
												v512 = bsl_r(v466, v511, v463);
												(v478, v479, v480, v481) = (v512, v500, v501, v511);
												break 'b110;
											} else {
												(v478, v479, v480, v481) = (v463, v406, v407, v408);
												break 'b110;
											}
										}
										v482 = bsl_r(v432, v478, v403);
										v483 = bic_r(v432, v395);
										v484 = any(&v483);
										if v484 {
											v546 = v402.wrapping_add(1u32);
											(v401, v402, v403, v404, v405, v406, v407, v408) = (v483, v546, v482, v442, v450, v479, v480, v481);
											continue 'l74;
										} else {
											v411 = v482;
											break 'b84;
										}
									} else {
										v411 = v403;
										break 'b84;
									}
								} else {
									v411 = v403;
									break 'b84;
								}
							}
							'b92: {
								v413 = cne_r(and_r(v411, splat(2147483648u32 as u32)), splat(0u32 as u32));
								v416 = and_r(v413, clt_r(v411, splat(4294967294u32 as u32)));
								v417 = and_r(v396, v416);
								v418 = any(&v417);
								if v418 {
									'b97: {
										v550 = and_r(v411, splat(2147483648u32.wrapping_sub(1u32) as u32));
										v552 = ceq_r(v550, splat(0u32 as u32));
										v553 = and_r(v417, v552);
										v554 = (4294967295u32 as u64);
										v555 = bic_r(v417, v553);
										v556 = any(&v555);
										if v556 {
											v565 = sub_r(v550, splat(1u32 as u32));
											v566 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v555[0], v555[1], v555[2], v555[3], v555[4], v555[5], v555[6], v555[7], v11, v12, v11, 0u32, v565[0], v565[1], v565[2], v565[3], v565[4], v565[5], v565[6], v565[7]);
											v569 = eq64(and_r(v566, splat64(1u64 as u64)), splat64(0u64 as u64));
											v570 = and_r(v555, v569);
											v572 = bsl_w(v570, cat_w(v565, R([vdupq_n_u32(0); 8])), splat64(v554 as u64));
											v573 = orr_r(v553, v570);
											v574 = bic_r(v555, v573);
											v575 = any(&v574);
											if v575 {
												v579 = lo::<8, 16>(shr64(v566, (2u64 as u32) % 64));
												v582 = cge_r(sub_r(v579, splat(1u32 as u32)), v550);
												v583 = and_r(v574, v582);
												v584 = bsl_w(v583, splat64(v554 as u64), v572);
												v585 = orr_r(v573, v583);
												v586 = bic_r(v574, v585);
												v587 = any(&v586);
												if v587 {
													v590 = sub_r(v550, v579);
													v593 = ne64(and_r(v566, splat64(2u64 as u64)), splat64(0u64 as u64));
													v594 = and_r(v586, v593);
													v595 = cat_w(v590, R([vdupq_n_u32(0); 8]));
													v596 = bsl_w(v594, v595, v584);
													v597 = orr_r(v585, v594);
													v598 = bic_r(v586, v597);
													v600 = ceq_r(v590, splat(0u32 as u32));
													v601 = and_r(v598, v600);
													v602 = bsl_w(v601, splat64(v554 as u64), v596);
													v603 = orr_r(v597, v601);
													v604 = bic_r(v598, v603);
													v607 = bsl_w(v604, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v595), v602);
													(v610, v611, v612, v613) = (v417, v607, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												} else {
													(v610, v611, v612, v613) = (v417, v584, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												}
											} else {
												(v610, v611, v612, v613) = (v417, v572, splat64(v32 as u64), splat64(v32 as u64));
												break 'b97;
											}
										} else {
											(v610, v611, v612, v613) = (v417, splat64(v554 as u64), splat64(v32 as u64), splat64(v32 as u64));
											break 'b97;
										}
									}
									'l97: loop {
										'b107: {
											v614 = any(&v610);
											if v614 {
												v619 = 1u64.wrapping_shl(32u64 as u32);
												v622 = ne64(and_r(v611, splat64(v619 as u64)), splat64(0u64 as u64));
												v623 = and_r(v610, v622);
												v624 = any(&v623);
												if v624 {
													'b120: {
														v627 = lo::<8, 16>(v611);
														v629 = ceq_r(v627, splat(0u32 as u32));
														v630 = and_r(v623, v629);
														v631 = bsl_w(v630, splat64(v554 as u64), v612);
														v632 = bic_r(v623, v630);
														v633 = any(&v632);
														if v633 {
															v636 = sub_r(v627, splat(1u32 as u32));
															v637 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v632[0], v632[1], v632[2], v632[3], v632[4], v632[5], v632[6], v632[7], v11, v12, v11, 0u32, v636[0], v636[1], v636[2], v636[3], v636[4], v636[5], v636[6], v636[7]);
															v638 = bsl_w(v632, v637, v613);
															v641 = eq64(and_r(v638, splat64(1u64 as u64)), splat64(0u64 as u64));
															v642 = and_r(v632, v641);
															v644 = bsl_w(v642, cat_w(v636, R([vdupq_n_u32(0); 8])), v631);
															v645 = orr_r(v630, v642);
															v646 = bic_r(v632, v645);
															v647 = any(&v646);
															if v647 {
																v655 = lo::<8, 16>(shr64(v638, (2u64 as u32) % 64));
																v658 = cge_r(sub_r(v655, splat(1u32 as u32)), v627);
																v659 = and_r(v646, v658);
																v660 = bsl_w(v659, splat64(v554 as u64), v644);
																v661 = orr_r(v645, v659);
																v662 = bic_r(v646, v661);
																v663 = any(&v662);
																if v663 {
																	v666 = sub_r(v627, v655);
																	v669 = ne64(and_r(v638, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v670 = and_r(v662, v669);
																	v671 = cat_w(v666, R([vdupq_n_u32(0); 8]));
																	v672 = bsl_w(v670, v671, v660);
																	v673 = orr_r(v661, v670);
																	v674 = bic_r(v662, v673);
																	v676 = ceq_r(v666, splat(0u32 as u32));
																	v677 = and_r(v674, v676);
																	v678 = bsl_w(v677, splat64(v554 as u64), v672);
																	v679 = orr_r(v673, v677);
																	v680 = bic_r(v674, v679);
																	v682 = bsl_w(v680, orr_r(splat64(v619 as u64), v671), v678);
																	(v650, v651) = (v682, v638);
																	break 'b120;
																} else {
																	(v650, v651) = (v660, v638);
																	break 'b120;
																}
															} else {
																(v650, v651) = (v644, v638);
																break 'b120;
															}
														} else {
															(v650, v651) = (v631, v613);
															break 'b120;
														}
													}
													v652 = bsl_w(v623, v650, v611);
													(v610, v611, v612, v613) = (v623, v652, v650, v651);
													continue 'l97;
												} else {
													break 'b107;
												}
											} else {
												break 'b107;
											}
										}
										v617 = bsl_r(v417, (lo::<8, 16>(v611)), v411);
										v559 = v617;
										break 'b92;
									}
								} else {
									v559 = v411;
									break 'b92;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8(v559); let ys = [0; 32]; let b = bits(&v396); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_back_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 0 + 32768);
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_parent_back_f(cx);
		} else {
			b0_parent_back_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}
