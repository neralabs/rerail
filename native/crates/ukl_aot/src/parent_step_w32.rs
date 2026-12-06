//! `parent_step` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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
/// The kernel's arguments into its frame (`argv`'s each): `(argument, offset, bytes, each lane's, a pointer)`, each
/// lane's at its place and the lane times its bytes, else once, in the first lane's. A pointer is the host's `usize`
/// widened to the device's 8 bytes (wasm32's 4-byte pointers; elsewhere the same 8 bytes).
#[inline(never)]
unsafe fn fill(fp: *mut u8, argv: *const *const u8, at: &[(usize, usize, usize, bool, bool)]) {
	for &(j, off, n, each, ptr) in at {
		let a = argv.wrapping_add(j).read_unaligned();
		let wide = if ptr { (a as *const usize).read_unaligned() as u64 } else { 0 };
		let s = if ptr { &wide as *const u64 as *const u8 } else { a };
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
	let mut v23: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: R<8>;
	let mut v44: u32;
	let mut v45: R<8>;
	let mut v50: u32;
	let mut v51: R<8>;
	let mut v76: R<8>;
	let mut v59: u32;
	let mut v61: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v72: u32;
	let mut v74: R<8>;
	let mut v79: u64;
	let mut v86: u64;
	let mut v84: u64;
	let mut v88: R<8>;
	let mut v89: R<16>;
	let mut v96: R<16>;
	let mut v99: R<16>;
	let mut v101: R<8>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v113: u32;
	let mut v119: u32;
	let mut v120: R<8>;
	let mut v121: u64;
	let mut v123: R<16>;
	let mut v126: R<16>;
	let mut v131: R<8>;
	let mut v132: R<16>;
	let mut v135: R<16>;
	let mut v137: u64;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v142: R<16>;
	let mut v146: R<8>;
	let mut v147: R<16>;
	let mut v150: R<16>;
	let mut v152: R<8>;
	let mut v157: u32;
	let mut v160: R<8>;
	let mut v162: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v166: R<8>;
	let mut v168: R<8>;
	let mut v169: R<8>;
	let mut v170: bool;
	let mut v174: R<8>;
	let mut v176: R<8>;
	let mut v177: R<8>;
	let mut v178: R<8>;
	let mut v179: u64;
	let mut v181: R<16>;
	let mut v184: R<8>;
	let mut v197: R<16>;
	let mut v186: R<8>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: u64;
	let mut v193: R<16>;
	let mut v204: R<8>;
	let mut v205: R<16>;
	let mut v200: R<8>;
	let mut v210: R<16>;
	let mut v223: R<8>;
	let mut v224: R<16>;
	let mut v212: R<8>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v216: u64;
	let mut v219: R<16>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: bool;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v255: bool;
	let mut v232: R<8>;
	let mut v258: R<8>;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v262: R<8>;
	let mut v267: R<16>;
	let mut v268: u64;
	let mut v269: R<16>;
	let mut v270: R<16>;
	let mut v273: R<16>;
	let mut v275: R<16>;
	let mut v277: R<16>;
	let mut v281: R<16>;
	let mut v282: R<8>;
	let mut v284: R<8>;
	let mut v285: R<8>;
	let mut v293: R<16>;
	let mut v294: R<16>;
	let mut v297: R<8>;
	let mut v237: u32;
	let mut v241: u32;
	let mut v244: R<8>;
	let mut v246: R<8>;
	let mut v247: R<8>;
	let mut v248: R<8>;
	let mut v250: R<16>;
	let mut v300: R<8>;
	let mut v305: R<16>;
	let mut v324: R<8>;
	let mut v325: R<16>;
	let mut v308: R<8>;
	let mut v310: R<8>;
	let mut v312: R<8>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v319: R<16>;
	let mut v328: u64;
	let mut v335: u64;
	let mut v333: u64;
	let mut v336: R<16>;
	'b3: {
		v8 = k;
		v23 = 0u64;
		v34 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = (v34.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v38 = 1u32.wrapping_add(a3);
		v39 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v44 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v45 = mul_r(v39, splat(v44 as u32));
		v50 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v51 = add_r(v45, splat(v50 as u32));
		if ((v38 == 0u32)) {
			v76 = v51;
			break 'b3;
		} else {
			v59 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v61 = sub_r(splat(v59 as u32), R(core::array::from_fn(|r| vshlq_u32(v39.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v63 = clt_r(v61, splat(1024u32 as u32));
			v64 = bic_r(v8, v63);
			v65 = bsl_r(v64, splat(1024u32 as u32), v61);
			v72 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(v38)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v74 = add_r(v51, mul_r(v65, splat(v72 as u32)));
			v76 = v74;
			break 'b3;
		}
	}
	'b6: {
		if ((v37 >= 8u32)) {
			v79 = (!0u64);
			v86 = v79;
			break 'b6;
		} else {
			v84 = 1u64.wrapping_shl(((v37.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v86 = v84;
			break 'b6;
		}
	}
	'b11: {
		v88 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v37 as u32));
		v89 = cat_w(v76, R([vdupq_n_u32(0); 8]));
		v96 = lda_u64(add64(splat64(a0 as u64), add64(v89, cat_w(v88, R([vdupq_n_u32(0); 8])))), v8);
		v99 = and_r(v96, splat64(v86 as u64));
		v101 = eq64(v99, splat64(v86 as u64));
		v102 = and_r(v8, v101);
		v103 = bic_r(v8, v101);
		v104 = any(&v102);
		if v104 {
			'b12: {
				v107 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v113 = (((a1.wrapping_add((((44u32.wrapping_add(v107).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v119 = (((a1.wrapping_add((((60u32.wrapping_add(v107).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v120 = mul_r(v39, splat(4u32 as u32));
				v121 = (v119 as u64);
				v123 = add64(splat64(v121 as u64), cat_w(v120, R([vdupq_n_u32(0); 8])));
				if v104 {
					v131 = ld_u32((0u64.wrapping_add((v121 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v102, v120), 1);
					v132 = cat_w(v131, R([vdupq_n_u32(0); 8]));
					v135 = v132;
					break 'b12;
				} else {
					v135 = splat64(v23 as u64);
					break 'b12;
				}
			}
			'b15: {
				v137 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v139 = lo::<8, 16>(and_r(v135, splat64(v137 as u64)));
				v140 = add_r(v120, splat(4u32 as u32));
				v142 = add64(splat64(v121 as u64), cat_w(v140, R([vdupq_n_u32(0); 8])));
				if v104 {
					v146 = ld_u32((0u64.wrapping_add((v121 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v102, v140), 1);
					v147 = cat_w(v146, R([vdupq_n_u32(0); 8]));
					v150 = v147;
					break 'b15;
				} else {
					v150 = splat64(v23 as u64);
					break 'b15;
				}
			}
			'b20: {
				v152 = lo::<8, 16>(and_r(v150, splat64(v137 as u64)));
				v157 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v160 = sub_r(splat(v157.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v120);
				v162 = clt_r(splat(4u32 as u32), v160);
				v163 = bic_r(v102, v162);
				v164 = bsl_r(v163, v160, splat(4u32 as u32));
				v166 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v168 = ceq_r(v166, splat(0u32 as u32));
				v169 = bic_r(v102, v168);
				v170 = any(&v169);
				if v170 {
					'b23: {
						v174 = add_r(v139, mul_r(splat(2u32 as u32), sub_r(v166, splat(1u32 as u32))));
						v176 = clt_r(v174, v152);
						v177 = bic_r(v169, v176);
						v178 = bsl_r(v177, v152, v174);
						v179 = (v113 as u64);
						v181 = add64(splat64(v179 as u64), cat_w(v178, R([vdupq_n_u32(0); 8])));
						if v170 {
							if v170 {
								v204 = ld_u16((0u64.wrapping_add((v179 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v169, v178), 1);
								v205 = cat_w(v204, R([vdupq_n_u32(0); 8]));
								v197 = v205;
								break 'b23;
							} else {
								v197 = splat64(v23 as u64);
								break 'b23;
							}
						} else {
							v197 = splat64(v23 as u64);
							break 'b23;
						}
					}
					v200 = bsl_r(v169, (lo::<8, 16>(and_r(v197, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v184 = v200;
					break 'b20;
				} else {
					v184 = splat(0u32 as u32);
					break 'b20;
				}
			}
			'b28: {
				v186 = add_r(v139, mul_r(splat(2u32 as u32), v166));
				v188 = clt_r(v186, v152);
				v189 = bic_r(v102, v188);
				v190 = bsl_r(v189, v152, v186);
				v191 = (v113 as u64);
				v193 = add64(splat64(v191 as u64), cat_w(v190, R([vdupq_n_u32(0); 8])));
				if v104 {
					if v104 {
						v223 = ld_u16((0u64.wrapping_add((v191 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v102, v190), 1);
						v224 = cat_w(v223, R([vdupq_n_u32(0); 8]));
						v210 = v224;
						break 'b28;
					} else {
						v210 = splat64(v23 as u64);
						break 'b28;
					}
				} else {
					v210 = splat64(v23 as u64);
					break 'b28;
				}
			}
			v212 = lo::<8, 16>(and_r(v210, splat64(65535u64 as u64)));
			v214 = add_r(v139, mul_r(splat(2u32 as u32), v164));
			v215 = and_r(a4, splat(255u32 as u32));
			v216 = (9259542123273814144u64 as u64);
			v219 = mul64(cat_w(v215, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v227, v228, v229) = (v102, v184, v184);
			'l29: loop {
				'b34: {
					v230 = any(&v227);
					if v230 {
						v253 = clt_r(v228, v212);
						v254 = and_r(v227, v253);
						v255 = any(&v254);
						if v255 {
							v258 = add_r(v214, v228);
							v260 = clt_r(v258, v152);
							v261 = bic_r(v254, v260);
							v262 = bsl_r(v261, v152, v258);
							v267 = ld_u64((0u64.wrapping_add((v191 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v254, v262), 1);
							v268 = (v216 as u64);
							v269 = orr_r(v267, splat64(v268 as u64));
							v270 = v219;
							v273 = sub64(v269, and_r(v270, splat64(((!v268)) as u64)));
							v275 = and_r(mvn_r(v267), v270);
							v277 = mvn_r(eor_r(v267, v270));
							v281 = and_r(splat64(v268 as u64), orr_r(v275, and_r(v277, mvn_r(v273))));
							v282 = sub_r(v212, v228);
							v284 = cge_r(v282, splat(8u32 as u32));
							v285 = bic_r(v254, v284);
							v293 = bsl_w(v285, and_r(v281, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v282), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v281);
							v294 = { let w0 = l64(v293); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v297 = bsl_r(v254, add_r(v229, (lo::<8, 16>(v294))), v229);
							if v255 {
								v300 = add_r(v228, splat(8u32 as u32));
								(v227, v228, v229) = (v254, v300, v297);
								continue 'l29;
							} else {
								v232 = v297;
								break 'b34;
							}
						} else {
							v232 = v229;
							break 'b34;
						}
					} else {
						v232 = v229;
						break 'b34;
					}
				}
				'b41: {
					v237 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v241 = (v237.wrapping_shr(((v107.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v244 = add_r(v139, mul_r(splat(2u32 as u32), sub_r(v164, splat(1u32 as u32))));
					v246 = clt_r(v244, v152);
					v247 = bic_r(v102, v246);
					v248 = bsl_r(v247, v152, v244);
					v250 = add64(splat64(v191 as u64), cat_w(v248, R([vdupq_n_u32(0); 8])));
					if v104 {
						if v104 {
							v324 = ld_u16((0u64.wrapping_add((v191 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v102, v248), 1);
							v325 = cat_w(v324, R([vdupq_n_u32(0); 8]));
							v305 = v325;
							break 'b41;
						} else {
							v305 = splat64(v23 as u64);
							break 'b41;
						}
					} else {
						v305 = splat64(v23 as u64);
						break 'b41;
					}
				}
				'b44: {
					v308 = add_r(v214, (lo::<8, 16>(and_r(v305, splat64(65535u64 as u64)))));
					v310 = add_r(v308, mul_r(v232, splat(v241 as u32)));
					v312 = clt_r(v310, v152);
					v313 = bic_r(v102, v312);
					v314 = bsl_r(v313, v152, v310);
					v319 = ld_u64((0u64.wrapping_add((v191 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v102, v314), 1);
					if ((v241 >= 8u32)) {
						v328 = (!0u64);
						v335 = v328;
						break 'b44;
					} else {
						v333 = 1u64.wrapping_shl(((v241.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
						v335 = v333;
						break 'b44;
					}
				}
				v336 = and_r(v319, splat64(v335 as u64));
				v126 = v336;
				break 'b11;
			}
		} else {
			v126 = splat64(v23 as u64);
			break 'b11;
		}
	}
	return bsl_w(v103, v99, v126);
}

/// `parent_step`'s chunk of some lanes.
unsafe fn b0_parent_step_p(cx: Cx, k: R<8>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v17: u32;
	let mut v20: u32;
	let mut v24: u32;
	let mut v29: u32;
	let mut v34: u32;
	let mut v48: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: bool;
	let mut v38: u32;
	let mut v43: u32;
	let mut v56: R<8>;
	let mut v57: R<8>;
	let mut v58: u64;
	let mut v59: R<8>;
	let mut v60: bool;
	let mut v63: R<8>;
	let mut v64: R<16>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v70: R<16>;
	let mut v71: R<8>;
	let mut v72: R<8>;
	let mut v73: bool;
	let mut v76: R<16>;
	let mut v91: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: R<16>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: bool;
	let mut v79: R<16>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v102: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<16>;
	let mut v108: R<16>;
	let mut v109: R<8>;
	let mut v110: R<8>;
	let mut v112: R<8>;
	let mut v113: R<8>;
	let mut v114: R<16>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v119: R<16>;
	'b5: {
		v4 = k;
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as u64);
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v17 = (((v8 as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v20 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v24 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v20 >= v24)) {
				return;
			} else {
				v29 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v34 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v29 >= v34)) {
					return;
				} else {
					v38 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v43 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v38 >= v43)) {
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
	v48 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v50 = cge_r(v48, splat(v17 as u32));
	v51 = and_r(v4, v50);
	v52 = bic_r(v4, v51);
	v53 = any(&v52);
	if v53 {
		'b16: {
			v56 = ceq_r(v48, splat(0u32 as u32));
			v57 = and_r(v52, v56);
			v58 = (4294967295u32 as u64);
			v59 = bic_r(v52, v57);
			v60 = any(&v59);
			if v60 {
				v63 = sub_r(v48, splat(1u32 as u32));
				v64 = b1_clif_f16_get(cx, fp.wrapping_add(8704), v59[0], v59[1], v59[2], v59[3], v59[4], v59[5], v59[6], v59[7], 0u32, v63[0], v63[1], v63[2], v63[3], v63[4], v63[5], v63[6], v63[7]);
				v67 = eq64(and_r(v64, splat64(1u64 as u64)), splat64(0u64 as u64));
				v68 = and_r(v59, v67);
				v70 = bsl_w(v68, cat_w(v63, R([vdupq_n_u32(0); 8])), splat64(v58 as u64));
				v71 = orr_r(v57, v68);
				v72 = bic_r(v59, v71);
				v73 = any(&v72);
				if v73 {
					v91 = lo::<8, 16>(shr64(v64, (2u64 as u32) % 64));
					v94 = cge_r(sub_r(v91, splat(1u32 as u32)), v48);
					v95 = and_r(v72, v94);
					v96 = bsl_w(v95, splat64(v58 as u64), v70);
					v97 = orr_r(v71, v95);
					v98 = bic_r(v72, v97);
					v99 = any(&v98);
					if v99 {
						v102 = sub_r(v48, v91);
						v105 = ne64(and_r(v64, splat64(2u64 as u64)), splat64(0u64 as u64));
						v106 = and_r(v98, v105);
						v107 = cat_w(v102, R([vdupq_n_u32(0); 8]));
						v108 = bsl_w(v106, v107, v96);
						v109 = orr_r(v97, v106);
						v110 = bic_r(v98, v109);
						v112 = ceq_r(v102, splat(0u32 as u32));
						v113 = and_r(v110, v112);
						v114 = bsl_w(v113, splat64(v58 as u64), v108);
						v115 = orr_r(v109, v113);
						v116 = bic_r(v110, v115);
						v119 = bsl_w(v116, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v107), v114);
						v76 = v119;
						break 'b16;
					} else {
						v76 = v96;
						break 'b16;
					}
				} else {
					v76 = v70;
					break 'b16;
				}
			} else {
				v76 = splat64(v58 as u64);
				break 'b16;
			}
		}
		v79 = add64(splat64(v7 as u64), mul64(cat_w(v48, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
		v83 = ne64(and_r(v76, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
		v84 = bic_r(v52, v83);
		v85 = lo::<8, 16>(v76);
		stj_u32(v52, bsl_r(v84, v85, orr_r(splat(2147483648u32 as u32), v85)), |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
		return;
	} else {
		return;
	}
}

/// `parent_step`'s chunk of every lane.
unsafe fn b0_parent_step_f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v17: u32;
	let mut v20: u32;
	let mut v24: u32;
	let mut v29: u32;
	let mut v34: u32;
	let mut v48: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: bool;
	let mut v38: u32;
	let mut v43: u32;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: u64;
	let mut v58: R<8>;
	let mut v59: bool;
	let mut v62: R<8>;
	let mut v63: R<16>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v69: R<16>;
	let mut v70: R<8>;
	let mut v71: R<8>;
	let mut v72: bool;
	let mut v75: R<16>;
	let mut v90: R<8>;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: R<16>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: bool;
	let mut v78: R<16>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v101: R<8>;
	let mut v104: R<8>;
	let mut v105: R<8>;
	let mut v106: R<16>;
	let mut v107: R<16>;
	let mut v108: R<8>;
	let mut v109: R<8>;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v113: R<16>;
	let mut v114: R<8>;
	let mut v115: R<8>;
	let mut v118: R<16>;
	'b5: {
		v4 = R([vdupq_n_u32(u32::MAX); 8]);
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as u64);
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v17 = (((v8 as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v20 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v24 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v20 >= v24)) {
				return;
			} else {
				v29 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v34 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v29 >= v34)) {
					return;
				} else {
					v38 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v43 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v38 >= v43)) {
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
	v48 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v50 = cge_r(v48, splat(v17 as u32));
	v51 = bic_r(v4, v50);
	v52 = any(&v51);
	if v52 {
		'b16: {
			v55 = ceq_r(v48, splat(0u32 as u32));
			v56 = and_r(v51, v55);
			v57 = (4294967295u32 as u64);
			v58 = bic_r(v51, v56);
			v59 = any(&v58);
			if v59 {
				v62 = sub_r(v48, splat(1u32 as u32));
				v63 = b1_clif_f16_get(cx, fp.wrapping_add(8704), v58[0], v58[1], v58[2], v58[3], v58[4], v58[5], v58[6], v58[7], 0u32, v62[0], v62[1], v62[2], v62[3], v62[4], v62[5], v62[6], v62[7]);
				v66 = eq64(and_r(v63, splat64(1u64 as u64)), splat64(0u64 as u64));
				v67 = and_r(v58, v66);
				v69 = bsl_w(v67, cat_w(v62, R([vdupq_n_u32(0); 8])), splat64(v57 as u64));
				v70 = orr_r(v56, v67);
				v71 = bic_r(v58, v70);
				v72 = any(&v71);
				if v72 {
					v90 = lo::<8, 16>(shr64(v63, (2u64 as u32) % 64));
					v93 = cge_r(sub_r(v90, splat(1u32 as u32)), v48);
					v94 = and_r(v71, v93);
					v95 = bsl_w(v94, splat64(v57 as u64), v69);
					v96 = orr_r(v70, v94);
					v97 = bic_r(v71, v96);
					v98 = any(&v97);
					if v98 {
						v101 = sub_r(v48, v90);
						v104 = ne64(and_r(v63, splat64(2u64 as u64)), splat64(0u64 as u64));
						v105 = and_r(v97, v104);
						v106 = cat_w(v101, R([vdupq_n_u32(0); 8]));
						v107 = bsl_w(v105, v106, v95);
						v108 = orr_r(v96, v105);
						v109 = bic_r(v97, v108);
						v111 = ceq_r(v101, splat(0u32 as u32));
						v112 = and_r(v109, v111);
						v113 = bsl_w(v112, splat64(v57 as u64), v107);
						v114 = orr_r(v108, v112);
						v115 = bic_r(v109, v114);
						v118 = bsl_w(v115, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v106), v113);
						v75 = v118;
						break 'b16;
					} else {
						v75 = v95;
						break 'b16;
					}
				} else {
					v75 = v69;
					break 'b16;
				}
			} else {
				v75 = splat64(v57 as u64);
				break 'b16;
			}
		}
		v78 = add64(splat64(v7 as u64), mul64(cat_w(v48, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
		v82 = ne64(and_r(v75, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
		v83 = bic_r(v51, v82);
		v84 = lo::<8, 16>(v75);
		stj_u32(v51, bsl_r(v83, v84, orr_r(splat(2147483648u32 as u32), v84)), |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
		return;
	} else {
		return;
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_step_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 0 + 25088);
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_parent_step_f(cx);
		} else {
			b0_parent_step_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}
