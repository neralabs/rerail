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
	let mut v29: bool;
	let mut v35: u32;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v71: u32;
	let mut v72: u64;
	let mut v75: u32;
	let mut v77: R<8>;
	let mut v78: R<8>;
	let mut v56: u32;
	let mut v61: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v84: R<8>;
	let mut v87: R<8>;
	let mut v89: R<8>;
	let mut v90: R<8>;
	let mut v91: R<8>;
	let mut v92: R<8>;
	let mut v93: bool;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: bool;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v113: bool;
	let mut v127: R<8>;
	let mut v128: u32;
	let mut v129: bool;
	let mut v108: R<8>;
	let mut v131: u32;
	let mut v122: R<8>;
	let mut v137: R<8>;
	let mut v140: R<8>;
	let mut v141: bool;
	let mut v142: R<8>;
	let mut v143: bool;
	let mut v145: u32;
	let mut v135: bool;
	let mut v154: R<8>;
	let mut v157: R<8>;
	let mut v160: R<8>;
	let mut v161: R<8>;
	let mut v162: bool;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: bool;
	let mut v171: R<16>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v175: u64;
	let mut v176: R<8>;
	let mut v177: bool;
	let mut v296: R<8>;
	let mut v297: R<8>;
	let mut v298: u64;
	let mut v299: R<8>;
	let mut v300: bool;
	let mut v303: R<8>;
	let mut v180: R<8>;
	let mut v181: R<16>;
	let mut v184: R<8>;
	let mut v185: R<8>;
	let mut v187: R<16>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: bool;
	let mut v225: R<8>;
	let mut v226: R<16>;
	let mut v309: R<8>;
	let mut v310: R<16>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v316: R<16>;
	let mut v317: R<8>;
	let mut v318: R<8>;
	let mut v319: bool;
	let mut v322: R<16>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v307: bool;
	let mut v194: R<8>;
	let mut v197: R<8>;
	let mut v198: R<8>;
	let mut v199: R<16>;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v202: bool;
	let mut v227: bool;
	let mut v340: R<8>;
	let mut v343: R<8>;
	let mut v344: R<8>;
	let mut v345: R<16>;
	let mut v346: R<8>;
	let mut v347: R<8>;
	let mut v348: bool;
	let mut v324: R<16>;
	let mut v328: R<8>;
	let mut v329: R<8>;
	let mut v330: R<8>;
	let mut v333: R<8>;
	let mut v337: R<8>;
	let mut v371: R<8>;
	let mut v374: R<16>;
	let mut v378: R<8>;
	let mut v205: R<8>;
	let mut v208: R<8>;
	let mut v209: R<8>;
	let mut v210: R<16>;
	let mut v211: R<16>;
	let mut v212: R<8>;
	let mut v213: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v217: R<16>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v222: R<16>;
	let mut v232: u64;
	let mut v235: R<8>;
	let mut v236: R<8>;
	let mut v237: bool;
	let mut v351: R<8>;
	let mut v354: R<8>;
	let mut v355: R<8>;
	let mut v356: R<16>;
	let mut v357: R<16>;
	let mut v358: R<8>;
	let mut v359: R<8>;
	let mut v361: R<8>;
	let mut v362: R<8>;
	let mut v363: R<16>;
	let mut v364: R<8>;
	let mut v365: R<8>;
	let mut v368: R<16>;
	let mut v382: R<8>;
	let mut v383: R<8>;
	let mut v384: R<8>;
	let mut v385: bool;
	let mut v240: R<8>;
	let mut v242: R<8>;
	let mut v243: R<8>;
	let mut v244: R<8>;
	let mut v245: bool;
	let mut v230: R<8>;
	let mut v389: R<8>;
	let mut v390: u32;
	let mut v391: R<8>;
	let mut v248: R<8>;
	let mut v249: R<16>;
	let mut v252: R<8>;
	let mut v253: R<8>;
	let mut v255: R<16>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: bool;
	let mut v261: R<16>;
	let mut v392: bool;
	let mut v265: R<8>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v270: R<16>;
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: bool;
	let mut v262: R<16>;
	let mut v403: bool;
	let mut v394: R<8>;
	let mut v276: R<8>;
	let mut v279: R<8>;
	let mut v280: R<8>;
	let mut v281: R<16>;
	let mut v282: R<16>;
	let mut v283: R<8>;
	let mut v284: R<8>;
	let mut v286: R<8>;
	let mut v287: R<8>;
	let mut v288: R<16>;
	let mut v289: R<8>;
	let mut v290: R<8>;
	let mut v292: R<16>;
	let mut v407: R<8>;
	let mut v410: R<8>;
	let mut v413: R<8>;
	let mut v396: R<8>;
	let mut v399: R<8>;
	let mut v400: R<8>;
	let mut v401: bool;
	let mut v414: R<8>;
	let mut v415: R<8>;
	let mut v416: bool;
	let mut v523: R<8>;
	let mut v525: R<8>;
	let mut v526: R<8>;
	let mut v527: u64;
	let mut v528: R<8>;
	let mut v529: bool;
	let mut v532: R<8>;
	let mut v419: R<8>;
	let mut v420: R<8>;
	let mut v424: R<8>;
	let mut v425: R<8>;
	let mut v432: R<8>;
	let mut v433: R<8>;
	let mut v434: bool;
	let mut v538: R<8>;
	let mut v539: R<16>;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v545: R<16>;
	let mut v546: R<8>;
	let mut v547: R<8>;
	let mut v548: bool;
	let mut v583: R<8>;
	let mut v584: R<16>;
	let mut v536: R<8>;
	let mut v440: R<8>;
	let mut v441: R<8>;
	let mut v444: R<8>;
	let mut v552: R<8>;
	let mut v555: R<8>;
	let mut v556: R<8>;
	let mut v557: R<16>;
	let mut v558: R<8>;
	let mut v559: R<8>;
	let mut v560: bool;
	let mut v585: bool;
	let mut v446: R<8>;
	let mut v447: R<8>;
	let mut v448: bool;
	let mut v563: R<8>;
	let mut v566: R<8>;
	let mut v567: R<8>;
	let mut v568: R<16>;
	let mut v569: R<16>;
	let mut v570: R<8>;
	let mut v571: R<8>;
	let mut v573: R<8>;
	let mut v574: R<8>;
	let mut v575: R<16>;
	let mut v576: R<8>;
	let mut v577: R<8>;
	let mut v580: R<16>;
	let mut v590: u64;
	let mut v593: R<8>;
	let mut v594: R<8>;
	let mut v595: bool;
	let mut v451: R<8>;
	let mut v452: R<8>;
	let mut v453: u64;
	let mut v454: R<8>;
	let mut v455: bool;
	let mut v458: R<8>;
	let mut v598: R<8>;
	let mut v600: R<8>;
	let mut v601: R<8>;
	let mut v602: R<8>;
	let mut v603: bool;
	let mut v588: R<8>;
	let mut v463: R<8>;
	let mut v464: R<16>;
	let mut v467: R<8>;
	let mut v468: R<8>;
	let mut v470: R<16>;
	let mut v471: R<8>;
	let mut v472: R<8>;
	let mut v473: bool;
	let mut v476: R<16>;
	let mut v459: R<8>;
	let mut v460: R<8>;
	let mut v461: bool;
	let mut v606: R<8>;
	let mut v607: R<16>;
	let mut v610: R<8>;
	let mut v611: R<8>;
	let mut v613: R<16>;
	let mut v614: R<8>;
	let mut v615: R<8>;
	let mut v616: bool;
	let mut v619: R<16>;
	let mut v488: R<8>;
	let mut v491: R<8>;
	let mut v492: R<8>;
	let mut v493: R<16>;
	let mut v494: R<8>;
	let mut v495: R<8>;
	let mut v496: bool;
	let mut v480: R<8>;
	let mut v481: R<8>;
	let mut v482: R<8>;
	let mut v485: R<8>;
	let mut v519: u32;
	let mut v623: R<8>;
	let mut v626: R<8>;
	let mut v627: R<8>;
	let mut v628: R<16>;
	let mut v629: R<8>;
	let mut v630: R<8>;
	let mut v631: bool;
	let mut v620: R<16>;
	let mut v499: R<8>;
	let mut v502: R<8>;
	let mut v503: R<8>;
	let mut v504: R<16>;
	let mut v505: R<16>;
	let mut v506: R<8>;
	let mut v507: R<8>;
	let mut v509: R<8>;
	let mut v510: R<8>;
	let mut v511: R<16>;
	let mut v512: R<8>;
	let mut v513: R<8>;
	let mut v516: R<16>;
	let mut v634: R<8>;
	let mut v637: R<8>;
	let mut v638: R<8>;
	let mut v639: R<16>;
	let mut v640: R<16>;
	let mut v641: R<8>;
	let mut v642: R<8>;
	let mut v644: R<8>;
	let mut v645: R<8>;
	let mut v646: R<16>;
	let mut v647: R<8>;
	let mut v648: R<8>;
	let mut v650: R<16>;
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
		v29 = false;
		v35 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v17 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v17.wrapping_add((((v18 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v17.wrapping_add((((v18.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v17.wrapping_add((((v18.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v66 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v67 = iota(cx.lid0);
	v68 = and_r(v67, splat(31u32 as u32));
	v71 = v35.wrapping_add(1023u32).checked_div(1024u32).unwrap_or(0).wrapping_add(1u32);
	v72 = v15.wrapping_add(128u64);
	v75 = v71.wrapping_add(256u32).wrapping_sub(1u32).checked_div(256u32).unwrap_or(0);
	(v77, v78) = (v10, v22);
	'l8: loop {
		'b13: {
			v79 = v72.wrapping_add(0u64);
			v80 = (if any(&v77) { AtomicU32::from_ptr((v79 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			if ((v80 < v75)) {
				v84 = { let b = bits(&v77); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v79 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v87 = v84;
				break 'b13;
			} else {
				v87 = splat(v75 as u32);
				break 'b13;
			}
		}
		'b17: {
			v89 = cge_r(v87, splat(v75 as u32));
			v90 = and_r(v77, v89);
			v91 = orr_r(v78, v90);
			v92 = bic_r(v77, v91);
			v93 = any(&v92);
			if v93 {
				v95 = mul_r(v87, splat(256u32 as u32));
				v96 = add_r(v95, splat(256u32 as u32));
				v98 = clt_r(v96, splat(v71 as u32));
				v99 = bic_r(v92, v98);
				v100 = bsl_r(v99, splat(v71 as u32), v96);
				(v103, v104) = (v92, v95);
				'l16: loop {
					'b24: {
						v105 = any(&v103);
						if v105 {
							v111 = clt_r(v104, v100);
							v112 = and_r(v103, v111);
							v113 = any(&v112);
							if v113 {
								{ let i = words8(v104); stj_u32(v112, splat(0u32 as u32), |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								if v113 {
									v122 = add_r(v104, splat(1u32 as u32));
									(v103, v104) = (v112, v122);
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
					{ let b = bits(&v92); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v72.wrapping_add(128u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					break 'b17;
				}
			} else {
				break 'b17;
			}
		}
		if v93 {
			(v77, v78) = (v92, v91);
			continue 'l8;
		} else {
			(v127, v128, v129) = (v22, 0u32, v29);
			'l25: loop {
				'b30: {
					v131 = (if true { AtomicU32::from_ptr((v72.wrapping_add(128u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					if ((v131 >= v75)) {
						v137 = orr_r(v127, v10);
						(v140, v141) = (v137, true);
						break 'b30;
					} else {
						(v140, v141) = (v127, v129);
						break 'b30;
					}
				}
				'b35: {
					v142 = bic_r(v10, v140);
					v143 = any(&v142);
					if v143 {
						v145 = v128.wrapping_add(1u32);
						if v143 {
							if ((v145 < 65536u32)) {
								(v127, v128, v129) = (v140, v145, v141);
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
					v135 = (!(if any(&v142) { false } else { v141 }));
					if v135 {
						{ let b = bits(&v10); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15.wrapping_add(384u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v157 = sub_r(v66, v67);
				if v135 {
					v160 = clt_r(v66, splat(v35 as u32));
					v161 = and_r(v10, v160);
					v162 = any(&v161);
					if v162 {
						'b54: {
							v171 = add64(splat64(v13 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v173 = ceq_r(v66, splat(0u32 as u32));
							v174 = and_r(v161, v173);
							v175 = (4294967295u32 as u64);
							v176 = bic_r(v161, v174);
							v177 = any(&v176);
							if v177 {
								v180 = sub_r(v66, splat(1u32 as u32));
								v181 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v176[0], v176[1], v176[2], v176[3], v176[4], v176[5], v176[6], v176[7], 0u32, v180[0], v180[1], v180[2], v180[3], v180[4], v180[5], v180[6], v180[7]);
								v184 = eq64(and_r(v181, splat64(1u64 as u64)), splat64(0u64 as u64));
								v185 = and_r(v176, v184);
								v187 = bsl_w(v185, cat_w(v180, R([vdupq_n_u32(0); 8])), splat64(v175 as u64));
								v188 = orr_r(v174, v185);
								v189 = bic_r(v176, v188);
								v190 = any(&v189);
								if v190 {
									v194 = lo::<8, 16>(shr64(v181, (2u64 as u32) % 64));
									v197 = cge_r(sub_r(v194, splat(1u32 as u32)), v66);
									v198 = and_r(v189, v197);
									v199 = bsl_w(v198, splat64(v175 as u64), v187);
									v200 = orr_r(v188, v198);
									v201 = bic_r(v189, v200);
									v202 = any(&v201);
									if v202 {
										v205 = sub_r(v66, v194);
										v208 = ne64(and_r(v181, splat64(2u64 as u64)), splat64(0u64 as u64));
										v209 = and_r(v201, v208);
										v210 = cat_w(v205, R([vdupq_n_u32(0); 8]));
										v211 = bsl_w(v209, v210, v199);
										v212 = orr_r(v200, v209);
										v213 = bic_r(v201, v212);
										v215 = ceq_r(v205, splat(0u32 as u32));
										v216 = and_r(v213, v215);
										v217 = bsl_w(v216, splat64(v175 as u64), v211);
										v218 = orr_r(v212, v216);
										v219 = bic_r(v213, v218);
										v222 = bsl_w(v219, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v210), v217);
										(v225, v226) = (v161, v222);
										break 'b54;
									} else {
										(v225, v226) = (v161, v199);
										break 'b54;
									}
								} else {
									(v225, v226) = (v161, v187);
									break 'b54;
								}
							} else {
								(v225, v226) = (v161, splat64(v175 as u64));
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v227 = any(&v225);
								if v227 {
									v232 = 1u64.wrapping_shl(32u64 as u32);
									v235 = ne64(and_r(v226, splat64(v232 as u64)), splat64(0u64 as u64));
									v236 = and_r(v225, v235);
									v237 = any(&v236);
									if v237 {
										'b77: {
											v240 = lo::<8, 16>(v226);
											v242 = ceq_r(v240, splat(0u32 as u32));
											v243 = and_r(v236, v242);
											v244 = bic_r(v236, v243);
											v245 = any(&v244);
											if v245 {
												v248 = sub_r(v240, splat(1u32 as u32));
												v249 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v244[0], v244[1], v244[2], v244[3], v244[4], v244[5], v244[6], v244[7], 0u32, v248[0], v248[1], v248[2], v248[3], v248[4], v248[5], v248[6], v248[7]);
												v252 = eq64(and_r(v249, splat64(1u64 as u64)), splat64(0u64 as u64));
												v253 = and_r(v244, v252);
												v255 = bsl_w(v253, cat_w(v248, R([vdupq_n_u32(0); 8])), splat64(v175 as u64));
												v256 = orr_r(v243, v253);
												v257 = bic_r(v244, v256);
												v258 = any(&v257);
												if v258 {
													v265 = lo::<8, 16>(shr64(v249, (2u64 as u32) % 64));
													v268 = cge_r(sub_r(v265, splat(1u32 as u32)), v240);
													v269 = and_r(v257, v268);
													v270 = bsl_w(v269, splat64(v175 as u64), v255);
													v271 = orr_r(v256, v269);
													v272 = bic_r(v257, v271);
													v273 = any(&v272);
													if v273 {
														v276 = sub_r(v240, v265);
														v279 = ne64(and_r(v249, splat64(2u64 as u64)), splat64(0u64 as u64));
														v280 = and_r(v272, v279);
														v281 = cat_w(v276, R([vdupq_n_u32(0); 8]));
														v282 = bsl_w(v280, v281, v270);
														v283 = orr_r(v271, v280);
														v284 = bic_r(v272, v283);
														v286 = ceq_r(v276, splat(0u32 as u32));
														v287 = and_r(v284, v286);
														v288 = bsl_w(v287, splat64(v175 as u64), v282);
														v289 = orr_r(v283, v287);
														v290 = bic_r(v284, v289);
														v292 = bsl_w(v290, orr_r(splat64(v232 as u64), v281), v288);
														v261 = v292;
														break 'b77;
													} else {
														v261 = v270;
														break 'b77;
													}
												} else {
													v261 = v255;
													break 'b77;
												}
											} else {
												v261 = splat64(v175 as u64);
												break 'b77;
											}
										}
										v262 = bsl_w(v236, v261, v226);
										(v225, v226) = (v236, v262);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v66, 4); let xs = words8((lo::<8, 16>(v226))); let ys = [0; 32]; let b = bits(&v161); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v165 = clt_r(v66, splat(v35 as u32));
						v166 = and_r(v10, v165);
						v167 = any(&v166);
						if v167 {
							'b57: {
								v296 = ceq_r(v66, splat(0u32 as u32));
								v297 = and_r(v166, v296);
								v298 = (4294967295u32 as u64);
								v299 = bic_r(v166, v297);
								v300 = any(&v299);
								if v300 {
									v309 = sub_r(v66, splat(1u32 as u32));
									v310 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v299[0], v299[1], v299[2], v299[3], v299[4], v299[5], v299[6], v299[7], 0u32, v309[0], v309[1], v309[2], v309[3], v309[4], v309[5], v309[6], v309[7]);
									v313 = eq64(and_r(v310, splat64(1u64 as u64)), splat64(0u64 as u64));
									v314 = and_r(v299, v313);
									v316 = bsl_w(v314, cat_w(v309, R([vdupq_n_u32(0); 8])), splat64(v298 as u64));
									v317 = orr_r(v297, v314);
									v318 = bic_r(v299, v317);
									v319 = any(&v318);
									if v319 {
										v340 = lo::<8, 16>(shr64(v310, (2u64 as u32) % 64));
										v343 = cge_r(sub_r(v340, splat(1u32 as u32)), v66);
										v344 = and_r(v318, v343);
										v345 = bsl_w(v344, splat64(v298 as u64), v316);
										v346 = orr_r(v317, v344);
										v347 = bic_r(v318, v346);
										v348 = any(&v347);
										if v348 {
											v351 = sub_r(v66, v340);
											v354 = ne64(and_r(v310, splat64(2u64 as u64)), splat64(0u64 as u64));
											v355 = and_r(v347, v354);
											v356 = cat_w(v351, R([vdupq_n_u32(0); 8]));
											v357 = bsl_w(v355, v356, v345);
											v358 = orr_r(v346, v355);
											v359 = bic_r(v347, v358);
											v361 = ceq_r(v351, splat(0u32 as u32));
											v362 = and_r(v359, v361);
											v363 = bsl_w(v362, splat64(v298 as u64), v357);
											v364 = orr_r(v358, v362);
											v365 = bic_r(v359, v364);
											v368 = bsl_w(v365, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v356), v363);
											v322 = v368;
											break 'b57;
										} else {
											v322 = v345;
											break 'b57;
										}
									} else {
										v322 = v316;
										break 'b57;
									}
								} else {
									v322 = splat64(v298 as u64);
									break 'b57;
								}
							}
							v324 = v322;
							v328 = ne64(and_r(v324, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
							v329 = bic_r(v166, v328);
							v330 = lo::<8, 16>(v324);
							v333 = bsl_r(v166, bsl_r(v329, v330, orr_r(splat(2147483648u32 as u32), v330)), splat(4294967295u32 as u32));
							{ let a = at(0u64.wrapping_add((v13 as u64)), v66, 4); let xs = words8(v333); let ys = [0; 32]; let b = bits(&v166); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							v303 = v333;
							break 'b51;
						} else {
							v303 = splat(4294967295u32 as u32);
							break 'b51;
						}
					}
					'b66: {
						v305 = ceq_r(v68, splat(31u32 as u32));
						v306 = and_r(v10, v305);
						v307 = any(&v306);
						if v307 {
							v371 = R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
							v374 = add64(splat64(v14 as u64), mul64(cat_w(v371, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let a = at(0u64.wrapping_add((v14 as u64)), v371, 4); let xs = words8(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))); let ys = [0; 32]; let b = bits(&v306); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v382 = cge_r(v66, splat(v35 as u32));
					v383 = and_r(v10, v382);
					v384 = bic_r(v10, v383);
					v385 = any(&v384);
					if v385 {
						(v389, v390, v391) = (v384, 0u32, v303);
						'l74: loop {
							'b84: {
								v392 = any(&v389);
								if v392 {
									'b85: {
										v403 = (v390 < 7u32);
										if v403 {
											v407 = cne_r(and_r(v391, splat(2147483648u32 as u32)), splat(0u32 as u32));
											v410 = bsl_r(v389, and_r(v407, clt_r(v391, splat(4294967294u32 as u32))), splat(if v403 { u32::MAX } else { 0 }));
											v413 = v410;
											break 'b85;
										} else {
											v413 = splat(if v403 { u32::MAX } else { 0 });
											break 'b85;
										}
									}
									v414 = v413;
									v415 = and_r(v389, v414);
									v416 = any(&v415);
									if v416 {
										'b98: {
											v419 = and_r(v391, splat(2147483648u32.wrapping_sub(1u32) as u32));
											v420 = R(core::array::from_fn(|r| vshlq_u32(v419.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
											v424 = { let a = at(0u64.wrapping_add((v14 as u64)), v420, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v415); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v425 = cge_r(v419, v157);
											v432 = orr_r(v425, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v424.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v419.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32)));
											v433 = and_r(v415, v432);
											v434 = any(&v433);
											if v434 {
												v440 = { let a = at(0u64.wrapping_add((v13 as u64)), v419, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v433); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v441 = bsl_r(v433, v440, splat(4294967294u32 as u32));
												v444 = v441;
												break 'b98;
											} else {
												v444 = splat(4294967294u32 as u32);
												break 'b98;
											}
										}
										'b110: {
											v446 = ceq_r(v444, splat(4294967294u32 as u32));
											v447 = and_r(v415, v446);
											v448 = any(&v447);
											if v448 {
												'b115: {
													v451 = ceq_r(v419, splat(0u32 as u32));
													v452 = and_r(v447, v451);
													v453 = (4294967295u32 as u64);
													v454 = bic_r(v447, v452);
													v455 = any(&v454);
													if v455 {
														v463 = sub_r(v419, splat(1u32 as u32));
														v464 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v454[0], v454[1], v454[2], v454[3], v454[4], v454[5], v454[6], v454[7], 0u32, v463[0], v463[1], v463[2], v463[3], v463[4], v463[5], v463[6], v463[7]);
														v467 = eq64(and_r(v464, splat64(1u64 as u64)), splat64(0u64 as u64));
														v468 = and_r(v454, v467);
														v470 = bsl_w(v468, cat_w(v463, R([vdupq_n_u32(0); 8])), splat64(v453 as u64));
														v471 = orr_r(v452, v468);
														v472 = bic_r(v454, v471);
														v473 = any(&v472);
														if v473 {
															v488 = lo::<8, 16>(shr64(v464, (2u64 as u32) % 64));
															v491 = cge_r(sub_r(v488, splat(1u32 as u32)), v419);
															v492 = and_r(v472, v491);
															v493 = bsl_w(v492, splat64(v453 as u64), v470);
															v494 = orr_r(v471, v492);
															v495 = bic_r(v472, v494);
															v496 = any(&v495);
															if v496 {
																v499 = sub_r(v419, v488);
																v502 = ne64(and_r(v464, splat64(2u64 as u64)), splat64(0u64 as u64));
																v503 = and_r(v495, v502);
																v504 = cat_w(v499, R([vdupq_n_u32(0); 8]));
																v505 = bsl_w(v503, v504, v493);
																v506 = orr_r(v494, v503);
																v507 = bic_r(v495, v506);
																v509 = ceq_r(v499, splat(0u32 as u32));
																v510 = and_r(v507, v509);
																v511 = bsl_w(v510, splat64(v453 as u64), v505);
																v512 = orr_r(v506, v510);
																v513 = bic_r(v507, v512);
																v516 = bsl_w(v513, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v504), v511);
																v476 = v516;
																break 'b115;
															} else {
																v476 = v493;
																break 'b115;
															}
														} else {
															v476 = v470;
															break 'b115;
														}
													} else {
														v476 = splat64(v453 as u64);
														break 'b115;
													}
												}
												v480 = ne64(and_r(v476, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
												v481 = bic_r(v447, v480);
												v482 = lo::<8, 16>(v476);
												v485 = bsl_r(v447, bsl_r(v481, v482, orr_r(splat(2147483648u32 as u32), v482)), v444);
												v458 = v485;
												break 'b110;
											} else {
												v458 = v444;
												break 'b110;
											}
										}
										v459 = bsl_r(v415, v458, v391);
										v460 = bic_r(v415, v383);
										v461 = any(&v460);
										if v461 {
											v519 = v390.wrapping_add(1u32);
											(v389, v390, v391) = (v460, v519, v459);
											continue 'l74;
										} else {
											v394 = v459;
											break 'b84;
										}
									} else {
										v394 = v391;
										break 'b84;
									}
								} else {
									v394 = v391;
									break 'b84;
								}
							}
							'b92: {
								v396 = cne_r(and_r(v394, splat(2147483648u32 as u32)), splat(0u32 as u32));
								v399 = and_r(v396, clt_r(v394, splat(4294967294u32 as u32)));
								v400 = and_r(v384, v399);
								v401 = any(&v400);
								if v401 {
									'b97: {
										v523 = and_r(v394, splat(2147483648u32.wrapping_sub(1u32) as u32));
										v525 = ceq_r(v523, splat(0u32 as u32));
										v526 = and_r(v400, v525);
										v527 = (4294967295u32 as u64);
										v528 = bic_r(v400, v526);
										v529 = any(&v528);
										if v529 {
											v538 = sub_r(v523, splat(1u32 as u32));
											v539 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v528[0], v528[1], v528[2], v528[3], v528[4], v528[5], v528[6], v528[7], 0u32, v538[0], v538[1], v538[2], v538[3], v538[4], v538[5], v538[6], v538[7]);
											v542 = eq64(and_r(v539, splat64(1u64 as u64)), splat64(0u64 as u64));
											v543 = and_r(v528, v542);
											v545 = bsl_w(v543, cat_w(v538, R([vdupq_n_u32(0); 8])), splat64(v527 as u64));
											v546 = orr_r(v526, v543);
											v547 = bic_r(v528, v546);
											v548 = any(&v547);
											if v548 {
												v552 = lo::<8, 16>(shr64(v539, (2u64 as u32) % 64));
												v555 = cge_r(sub_r(v552, splat(1u32 as u32)), v523);
												v556 = and_r(v547, v555);
												v557 = bsl_w(v556, splat64(v527 as u64), v545);
												v558 = orr_r(v546, v556);
												v559 = bic_r(v547, v558);
												v560 = any(&v559);
												if v560 {
													v563 = sub_r(v523, v552);
													v566 = ne64(and_r(v539, splat64(2u64 as u64)), splat64(0u64 as u64));
													v567 = and_r(v559, v566);
													v568 = cat_w(v563, R([vdupq_n_u32(0); 8]));
													v569 = bsl_w(v567, v568, v557);
													v570 = orr_r(v558, v567);
													v571 = bic_r(v559, v570);
													v573 = ceq_r(v563, splat(0u32 as u32));
													v574 = and_r(v571, v573);
													v575 = bsl_w(v574, splat64(v527 as u64), v569);
													v576 = orr_r(v570, v574);
													v577 = bic_r(v571, v576);
													v580 = bsl_w(v577, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v568), v575);
													(v583, v584) = (v400, v580);
													break 'b97;
												} else {
													(v583, v584) = (v400, v557);
													break 'b97;
												}
											} else {
												(v583, v584) = (v400, v545);
												break 'b97;
											}
										} else {
											(v583, v584) = (v400, splat64(v527 as u64));
											break 'b97;
										}
									}
									'l97: loop {
										'b107: {
											v585 = any(&v583);
											if v585 {
												v590 = 1u64.wrapping_shl(32u64 as u32);
												v593 = ne64(and_r(v584, splat64(v590 as u64)), splat64(0u64 as u64));
												v594 = and_r(v583, v593);
												v595 = any(&v594);
												if v595 {
													'b120: {
														v598 = lo::<8, 16>(v584);
														v600 = ceq_r(v598, splat(0u32 as u32));
														v601 = and_r(v594, v600);
														v602 = bic_r(v594, v601);
														v603 = any(&v602);
														if v603 {
															v606 = sub_r(v598, splat(1u32 as u32));
															v607 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v602[0], v602[1], v602[2], v602[3], v602[4], v602[5], v602[6], v602[7], 0u32, v606[0], v606[1], v606[2], v606[3], v606[4], v606[5], v606[6], v606[7]);
															v610 = eq64(and_r(v607, splat64(1u64 as u64)), splat64(0u64 as u64));
															v611 = and_r(v602, v610);
															v613 = bsl_w(v611, cat_w(v606, R([vdupq_n_u32(0); 8])), splat64(v527 as u64));
															v614 = orr_r(v601, v611);
															v615 = bic_r(v602, v614);
															v616 = any(&v615);
															if v616 {
																v623 = lo::<8, 16>(shr64(v607, (2u64 as u32) % 64));
																v626 = cge_r(sub_r(v623, splat(1u32 as u32)), v598);
																v627 = and_r(v615, v626);
																v628 = bsl_w(v627, splat64(v527 as u64), v613);
																v629 = orr_r(v614, v627);
																v630 = bic_r(v615, v629);
																v631 = any(&v630);
																if v631 {
																	v634 = sub_r(v598, v623);
																	v637 = ne64(and_r(v607, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v638 = and_r(v630, v637);
																	v639 = cat_w(v634, R([vdupq_n_u32(0); 8]));
																	v640 = bsl_w(v638, v639, v628);
																	v641 = orr_r(v629, v638);
																	v642 = bic_r(v630, v641);
																	v644 = ceq_r(v634, splat(0u32 as u32));
																	v645 = and_r(v642, v644);
																	v646 = bsl_w(v645, splat64(v527 as u64), v640);
																	v647 = orr_r(v641, v645);
																	v648 = bic_r(v642, v647);
																	v650 = bsl_w(v648, orr_r(splat64(v590 as u64), v639), v646);
																	v619 = v650;
																	break 'b120;
																} else {
																	v619 = v628;
																	break 'b120;
																}
															} else {
																v619 = v613;
																break 'b120;
															}
														} else {
															v619 = splat64(v527 as u64);
															break 'b120;
														}
													}
													v620 = bsl_w(v594, v619, v584);
													(v583, v584) = (v594, v620);
													continue 'l97;
												} else {
													break 'b107;
												}
											} else {
												break 'b107;
											}
										}
										v588 = bsl_r(v400, (lo::<8, 16>(v584)), v394);
										v532 = v588;
										break 'b92;
									}
								} else {
									v532 = v394;
									break 'b92;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v66, 4); let xs = words8(v532); let ys = [0; 32]; let b = bits(&v384); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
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
	let mut v29: bool;
	let mut v35: u32;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v71: u32;
	let mut v72: u64;
	let mut v75: u32;
	let mut v77: R<8>;
	let mut v78: R<8>;
	let mut v56: u32;
	let mut v61: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v84: R<8>;
	let mut v87: R<8>;
	let mut v89: R<8>;
	let mut v90: R<8>;
	let mut v91: R<8>;
	let mut v92: R<8>;
	let mut v93: bool;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: bool;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v113: bool;
	let mut v127: R<8>;
	let mut v128: u32;
	let mut v129: bool;
	let mut v108: R<8>;
	let mut v131: u32;
	let mut v122: R<8>;
	let mut v139: R<8>;
	let mut v140: bool;
	let mut v141: R<8>;
	let mut v142: bool;
	let mut v144: u32;
	let mut v135: bool;
	let mut v153: R<8>;
	let mut v156: R<8>;
	let mut v159: R<8>;
	let mut v160: bool;
	let mut v163: R<8>;
	let mut v164: bool;
	let mut v168: R<16>;
	let mut v170: R<8>;
	let mut v171: R<8>;
	let mut v172: u64;
	let mut v173: R<8>;
	let mut v174: bool;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v295: u64;
	let mut v296: R<8>;
	let mut v297: bool;
	let mut v300: R<8>;
	let mut v177: R<8>;
	let mut v178: R<16>;
	let mut v181: R<8>;
	let mut v182: R<8>;
	let mut v184: R<16>;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v187: bool;
	let mut v222: R<8>;
	let mut v223: R<16>;
	let mut v305: R<8>;
	let mut v306: R<16>;
	let mut v309: R<8>;
	let mut v310: R<8>;
	let mut v312: R<16>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v315: bool;
	let mut v318: R<16>;
	let mut v302: R<8>;
	let mut v303: bool;
	let mut v191: R<8>;
	let mut v194: R<8>;
	let mut v195: R<8>;
	let mut v196: R<16>;
	let mut v197: R<8>;
	let mut v198: R<8>;
	let mut v199: bool;
	let mut v224: bool;
	let mut v336: R<8>;
	let mut v339: R<8>;
	let mut v340: R<8>;
	let mut v341: R<16>;
	let mut v342: R<8>;
	let mut v343: R<8>;
	let mut v344: bool;
	let mut v320: R<16>;
	let mut v324: R<8>;
	let mut v325: R<8>;
	let mut v326: R<8>;
	let mut v329: R<8>;
	let mut v333: R<8>;
	let mut v367: R<8>;
	let mut v370: R<16>;
	let mut v374: R<8>;
	let mut v202: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: R<16>;
	let mut v208: R<16>;
	let mut v209: R<8>;
	let mut v210: R<8>;
	let mut v212: R<8>;
	let mut v213: R<8>;
	let mut v214: R<16>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v219: R<16>;
	let mut v229: u64;
	let mut v232: R<8>;
	let mut v233: R<8>;
	let mut v234: bool;
	let mut v347: R<8>;
	let mut v350: R<8>;
	let mut v351: R<8>;
	let mut v352: R<16>;
	let mut v353: R<16>;
	let mut v354: R<8>;
	let mut v355: R<8>;
	let mut v357: R<8>;
	let mut v358: R<8>;
	let mut v359: R<16>;
	let mut v360: R<8>;
	let mut v361: R<8>;
	let mut v364: R<16>;
	let mut v378: R<8>;
	let mut v379: R<8>;
	let mut v380: bool;
	let mut v237: R<8>;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v241: R<8>;
	let mut v242: bool;
	let mut v227: R<8>;
	let mut v384: R<8>;
	let mut v385: u32;
	let mut v386: R<8>;
	let mut v245: R<8>;
	let mut v246: R<16>;
	let mut v249: R<8>;
	let mut v250: R<8>;
	let mut v252: R<16>;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v255: bool;
	let mut v258: R<16>;
	let mut v387: bool;
	let mut v262: R<8>;
	let mut v265: R<8>;
	let mut v266: R<8>;
	let mut v267: R<16>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v270: bool;
	let mut v259: R<16>;
	let mut v398: bool;
	let mut v389: R<8>;
	let mut v273: R<8>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: R<16>;
	let mut v279: R<16>;
	let mut v280: R<8>;
	let mut v281: R<8>;
	let mut v283: R<8>;
	let mut v284: R<8>;
	let mut v285: R<16>;
	let mut v286: R<8>;
	let mut v287: R<8>;
	let mut v289: R<16>;
	let mut v402: R<8>;
	let mut v405: R<8>;
	let mut v408: R<8>;
	let mut v391: R<8>;
	let mut v394: R<8>;
	let mut v395: R<8>;
	let mut v396: bool;
	let mut v409: R<8>;
	let mut v410: R<8>;
	let mut v411: bool;
	let mut v518: R<8>;
	let mut v520: R<8>;
	let mut v521: R<8>;
	let mut v522: u64;
	let mut v523: R<8>;
	let mut v524: bool;
	let mut v527: R<8>;
	let mut v414: R<8>;
	let mut v415: R<8>;
	let mut v419: R<8>;
	let mut v420: R<8>;
	let mut v427: R<8>;
	let mut v428: R<8>;
	let mut v429: bool;
	let mut v533: R<8>;
	let mut v534: R<16>;
	let mut v537: R<8>;
	let mut v538: R<8>;
	let mut v540: R<16>;
	let mut v541: R<8>;
	let mut v542: R<8>;
	let mut v543: bool;
	let mut v578: R<8>;
	let mut v579: R<16>;
	let mut v531: R<8>;
	let mut v435: R<8>;
	let mut v436: R<8>;
	let mut v439: R<8>;
	let mut v547: R<8>;
	let mut v550: R<8>;
	let mut v551: R<8>;
	let mut v552: R<16>;
	let mut v553: R<8>;
	let mut v554: R<8>;
	let mut v555: bool;
	let mut v580: bool;
	let mut v441: R<8>;
	let mut v442: R<8>;
	let mut v443: bool;
	let mut v558: R<8>;
	let mut v561: R<8>;
	let mut v562: R<8>;
	let mut v563: R<16>;
	let mut v564: R<16>;
	let mut v565: R<8>;
	let mut v566: R<8>;
	let mut v568: R<8>;
	let mut v569: R<8>;
	let mut v570: R<16>;
	let mut v571: R<8>;
	let mut v572: R<8>;
	let mut v575: R<16>;
	let mut v585: u64;
	let mut v588: R<8>;
	let mut v589: R<8>;
	let mut v590: bool;
	let mut v446: R<8>;
	let mut v447: R<8>;
	let mut v448: u64;
	let mut v449: R<8>;
	let mut v450: bool;
	let mut v453: R<8>;
	let mut v593: R<8>;
	let mut v595: R<8>;
	let mut v596: R<8>;
	let mut v597: R<8>;
	let mut v598: bool;
	let mut v583: R<8>;
	let mut v458: R<8>;
	let mut v459: R<16>;
	let mut v462: R<8>;
	let mut v463: R<8>;
	let mut v465: R<16>;
	let mut v466: R<8>;
	let mut v467: R<8>;
	let mut v468: bool;
	let mut v471: R<16>;
	let mut v454: R<8>;
	let mut v455: R<8>;
	let mut v456: bool;
	let mut v601: R<8>;
	let mut v602: R<16>;
	let mut v605: R<8>;
	let mut v606: R<8>;
	let mut v608: R<16>;
	let mut v609: R<8>;
	let mut v610: R<8>;
	let mut v611: bool;
	let mut v614: R<16>;
	let mut v483: R<8>;
	let mut v486: R<8>;
	let mut v487: R<8>;
	let mut v488: R<16>;
	let mut v489: R<8>;
	let mut v490: R<8>;
	let mut v491: bool;
	let mut v475: R<8>;
	let mut v476: R<8>;
	let mut v477: R<8>;
	let mut v480: R<8>;
	let mut v514: u32;
	let mut v618: R<8>;
	let mut v621: R<8>;
	let mut v622: R<8>;
	let mut v623: R<16>;
	let mut v624: R<8>;
	let mut v625: R<8>;
	let mut v626: bool;
	let mut v615: R<16>;
	let mut v494: R<8>;
	let mut v497: R<8>;
	let mut v498: R<8>;
	let mut v499: R<16>;
	let mut v500: R<16>;
	let mut v501: R<8>;
	let mut v502: R<8>;
	let mut v504: R<8>;
	let mut v505: R<8>;
	let mut v506: R<16>;
	let mut v507: R<8>;
	let mut v508: R<8>;
	let mut v511: R<16>;
	let mut v629: R<8>;
	let mut v632: R<8>;
	let mut v633: R<8>;
	let mut v634: R<16>;
	let mut v635: R<16>;
	let mut v636: R<8>;
	let mut v637: R<8>;
	let mut v639: R<8>;
	let mut v640: R<8>;
	let mut v641: R<16>;
	let mut v642: R<8>;
	let mut v643: R<8>;
	let mut v645: R<16>;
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
		v29 = false;
		v35 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v17 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v17.wrapping_add((((v18 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v17.wrapping_add((((v18.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v17.wrapping_add((((v18.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v66 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v67 = iota(cx.lid0);
	v68 = and_r(v67, splat(31u32 as u32));
	v71 = v35.wrapping_add(1023u32).checked_div(1024u32).unwrap_or(0).wrapping_add(1u32);
	v72 = v15.wrapping_add(128u64);
	v75 = v71.wrapping_add(256u32).wrapping_sub(1u32).checked_div(256u32).unwrap_or(0);
	(v77, v78) = (v10, v22);
	'l8: loop {
		'b13: {
			v79 = v72.wrapping_add(0u64);
			v80 = (if any(&v77) { AtomicU32::from_ptr((v79 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			if ((v80 < v75)) {
				v84 = { let b = bits(&v77); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v79 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v87 = v84;
				break 'b13;
			} else {
				v87 = splat(v75 as u32);
				break 'b13;
			}
		}
		'b17: {
			v89 = cge_r(v87, splat(v75 as u32));
			v90 = and_r(v77, v89);
			v91 = orr_r(v78, v90);
			v92 = bic_r(v77, v91);
			v93 = any(&v92);
			if v93 {
				v95 = mul_r(v87, splat(256u32 as u32));
				v96 = add_r(v95, splat(256u32 as u32));
				v98 = clt_r(v96, splat(v71 as u32));
				v99 = bic_r(v92, v98);
				v100 = bsl_r(v99, splat(v71 as u32), v96);
				(v103, v104) = (v92, v95);
				'l16: loop {
					'b24: {
						v105 = any(&v103);
						if v105 {
							v111 = clt_r(v104, v100);
							v112 = and_r(v103, v111);
							v113 = any(&v112);
							if v113 {
								{ let i = words8(v104); stj_u32(v112, splat(0u32 as u32), |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								if v113 {
									v122 = add_r(v104, splat(1u32 as u32));
									(v103, v104) = (v112, v122);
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
					{ let b = bits(&v92); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v72.wrapping_add(128u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					break 'b17;
				}
			} else {
				break 'b17;
			}
		}
		if v93 {
			(v77, v78) = (v92, v91);
			continue 'l8;
		} else {
			(v127, v128, v129) = (v22, 0u32, v29);
			'l25: loop {
				'b30: {
					v131 = (if true { AtomicU32::from_ptr((v72.wrapping_add(128u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					if ((v131 >= v75)) {
						(v139, v140) = (v10, true);
						break 'b30;
					} else {
						(v139, v140) = (v127, v129);
						break 'b30;
					}
				}
				'b35: {
					v141 = bic_r(v10, v139);
					v142 = any(&v141);
					if v142 {
						v144 = v128.wrapping_add(1u32);
						if v142 {
							if ((v144 < 65536u32)) {
								(v127, v128, v129) = (v139, v144, v140);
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
					v135 = (!(if any(&v141) { false } else { v140 }));
					if v135 {
						{ let b = bits(&v10); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15.wrapping_add(384u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v156 = sub_r(v66, v67);
				if v135 {
					v159 = clt_r(v66, splat(v35 as u32));
					v160 = any(&v159);
					if v160 {
						'b54: {
							v168 = add64(splat64(v13 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v170 = ceq_r(v66, splat(0u32 as u32));
							v171 = and_r(v159, v170);
							v172 = (4294967295u32 as u64);
							v173 = bic_r(v159, v171);
							v174 = any(&v173);
							if v174 {
								v177 = sub_r(v66, splat(1u32 as u32));
								v178 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v173[0], v173[1], v173[2], v173[3], v173[4], v173[5], v173[6], v173[7], 0u32, v177[0], v177[1], v177[2], v177[3], v177[4], v177[5], v177[6], v177[7]);
								v181 = eq64(and_r(v178, splat64(1u64 as u64)), splat64(0u64 as u64));
								v182 = and_r(v173, v181);
								v184 = bsl_w(v182, cat_w(v177, R([vdupq_n_u32(0); 8])), splat64(v172 as u64));
								v185 = orr_r(v171, v182);
								v186 = bic_r(v173, v185);
								v187 = any(&v186);
								if v187 {
									v191 = lo::<8, 16>(shr64(v178, (2u64 as u32) % 64));
									v194 = cge_r(sub_r(v191, splat(1u32 as u32)), v66);
									v195 = and_r(v186, v194);
									v196 = bsl_w(v195, splat64(v172 as u64), v184);
									v197 = orr_r(v185, v195);
									v198 = bic_r(v186, v197);
									v199 = any(&v198);
									if v199 {
										v202 = sub_r(v66, v191);
										v205 = ne64(and_r(v178, splat64(2u64 as u64)), splat64(0u64 as u64));
										v206 = and_r(v198, v205);
										v207 = cat_w(v202, R([vdupq_n_u32(0); 8]));
										v208 = bsl_w(v206, v207, v196);
										v209 = orr_r(v197, v206);
										v210 = bic_r(v198, v209);
										v212 = ceq_r(v202, splat(0u32 as u32));
										v213 = and_r(v210, v212);
										v214 = bsl_w(v213, splat64(v172 as u64), v208);
										v215 = orr_r(v209, v213);
										v216 = bic_r(v210, v215);
										v219 = bsl_w(v216, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v207), v214);
										(v222, v223) = (v159, v219);
										break 'b54;
									} else {
										(v222, v223) = (v159, v196);
										break 'b54;
									}
								} else {
									(v222, v223) = (v159, v184);
									break 'b54;
								}
							} else {
								(v222, v223) = (v159, splat64(v172 as u64));
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v224 = any(&v222);
								if v224 {
									v229 = 1u64.wrapping_shl(32u64 as u32);
									v232 = ne64(and_r(v223, splat64(v229 as u64)), splat64(0u64 as u64));
									v233 = and_r(v222, v232);
									v234 = any(&v233);
									if v234 {
										'b77: {
											v237 = lo::<8, 16>(v223);
											v239 = ceq_r(v237, splat(0u32 as u32));
											v240 = and_r(v233, v239);
											v241 = bic_r(v233, v240);
											v242 = any(&v241);
											if v242 {
												v245 = sub_r(v237, splat(1u32 as u32));
												v246 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v241[0], v241[1], v241[2], v241[3], v241[4], v241[5], v241[6], v241[7], 0u32, v245[0], v245[1], v245[2], v245[3], v245[4], v245[5], v245[6], v245[7]);
												v249 = eq64(and_r(v246, splat64(1u64 as u64)), splat64(0u64 as u64));
												v250 = and_r(v241, v249);
												v252 = bsl_w(v250, cat_w(v245, R([vdupq_n_u32(0); 8])), splat64(v172 as u64));
												v253 = orr_r(v240, v250);
												v254 = bic_r(v241, v253);
												v255 = any(&v254);
												if v255 {
													v262 = lo::<8, 16>(shr64(v246, (2u64 as u32) % 64));
													v265 = cge_r(sub_r(v262, splat(1u32 as u32)), v237);
													v266 = and_r(v254, v265);
													v267 = bsl_w(v266, splat64(v172 as u64), v252);
													v268 = orr_r(v253, v266);
													v269 = bic_r(v254, v268);
													v270 = any(&v269);
													if v270 {
														v273 = sub_r(v237, v262);
														v276 = ne64(and_r(v246, splat64(2u64 as u64)), splat64(0u64 as u64));
														v277 = and_r(v269, v276);
														v278 = cat_w(v273, R([vdupq_n_u32(0); 8]));
														v279 = bsl_w(v277, v278, v267);
														v280 = orr_r(v268, v277);
														v281 = bic_r(v269, v280);
														v283 = ceq_r(v273, splat(0u32 as u32));
														v284 = and_r(v281, v283);
														v285 = bsl_w(v284, splat64(v172 as u64), v279);
														v286 = orr_r(v280, v284);
														v287 = bic_r(v281, v286);
														v289 = bsl_w(v287, orr_r(splat64(v229 as u64), v278), v285);
														v258 = v289;
														break 'b77;
													} else {
														v258 = v267;
														break 'b77;
													}
												} else {
													v258 = v252;
													break 'b77;
												}
											} else {
												v258 = splat64(v172 as u64);
												break 'b77;
											}
										}
										v259 = bsl_w(v233, v258, v223);
										(v222, v223) = (v233, v259);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v66, 4); let xs = words8((lo::<8, 16>(v223))); let ys = [0; 32]; let b = bits(&v159); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v163 = clt_r(v66, splat(v35 as u32));
						v164 = any(&v163);
						if v164 {
							'b57: {
								v293 = ceq_r(v66, splat(0u32 as u32));
								v294 = and_r(v163, v293);
								v295 = (4294967295u32 as u64);
								v296 = bic_r(v163, v294);
								v297 = any(&v296);
								if v297 {
									v305 = sub_r(v66, splat(1u32 as u32));
									v306 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v296[0], v296[1], v296[2], v296[3], v296[4], v296[5], v296[6], v296[7], 0u32, v305[0], v305[1], v305[2], v305[3], v305[4], v305[5], v305[6], v305[7]);
									v309 = eq64(and_r(v306, splat64(1u64 as u64)), splat64(0u64 as u64));
									v310 = and_r(v296, v309);
									v312 = bsl_w(v310, cat_w(v305, R([vdupq_n_u32(0); 8])), splat64(v295 as u64));
									v313 = orr_r(v294, v310);
									v314 = bic_r(v296, v313);
									v315 = any(&v314);
									if v315 {
										v336 = lo::<8, 16>(shr64(v306, (2u64 as u32) % 64));
										v339 = cge_r(sub_r(v336, splat(1u32 as u32)), v66);
										v340 = and_r(v314, v339);
										v341 = bsl_w(v340, splat64(v295 as u64), v312);
										v342 = orr_r(v313, v340);
										v343 = bic_r(v314, v342);
										v344 = any(&v343);
										if v344 {
											v347 = sub_r(v66, v336);
											v350 = ne64(and_r(v306, splat64(2u64 as u64)), splat64(0u64 as u64));
											v351 = and_r(v343, v350);
											v352 = cat_w(v347, R([vdupq_n_u32(0); 8]));
											v353 = bsl_w(v351, v352, v341);
											v354 = orr_r(v342, v351);
											v355 = bic_r(v343, v354);
											v357 = ceq_r(v347, splat(0u32 as u32));
											v358 = and_r(v355, v357);
											v359 = bsl_w(v358, splat64(v295 as u64), v353);
											v360 = orr_r(v354, v358);
											v361 = bic_r(v355, v360);
											v364 = bsl_w(v361, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v352), v359);
											v318 = v364;
											break 'b57;
										} else {
											v318 = v341;
											break 'b57;
										}
									} else {
										v318 = v312;
										break 'b57;
									}
								} else {
									v318 = splat64(v295 as u64);
									break 'b57;
								}
							}
							v320 = v318;
							v324 = ne64(and_r(v320, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
							v325 = bic_r(v163, v324);
							v326 = lo::<8, 16>(v320);
							v329 = bsl_r(v163, bsl_r(v325, v326, orr_r(splat(2147483648u32 as u32), v326)), splat(4294967295u32 as u32));
							{ let a = at(0u64.wrapping_add((v13 as u64)), v66, 4); let xs = words8(v329); let ys = [0; 32]; let b = bits(&v163); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							v300 = v329;
							break 'b51;
						} else {
							v300 = splat(4294967295u32 as u32);
							break 'b51;
						}
					}
					'b66: {
						v302 = ceq_r(v68, splat(31u32 as u32));
						v303 = any(&v302);
						if v303 {
							v367 = R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
							v370 = add64(splat64(v14 as u64), mul64(cat_w(v367, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let a = at(0u64.wrapping_add((v14 as u64)), v367, 4); let xs = words8(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))); let ys = [0; 32]; let b = bits(&v302); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v378 = cge_r(v66, splat(v35 as u32));
					v379 = bic_r(v10, v378);
					v380 = any(&v379);
					if v380 {
						(v384, v385, v386) = (v379, 0u32, v300);
						'l74: loop {
							'b84: {
								v387 = any(&v384);
								if v387 {
									'b85: {
										v398 = (v385 < 7u32);
										if v398 {
											v402 = cne_r(and_r(v386, splat(2147483648u32 as u32)), splat(0u32 as u32));
											v405 = bsl_r(v384, and_r(v402, clt_r(v386, splat(4294967294u32 as u32))), splat(if v398 { u32::MAX } else { 0 }));
											v408 = v405;
											break 'b85;
										} else {
											v408 = splat(if v398 { u32::MAX } else { 0 });
											break 'b85;
										}
									}
									v409 = v408;
									v410 = and_r(v384, v409);
									v411 = any(&v410);
									if v411 {
										'b98: {
											v414 = and_r(v386, splat(2147483648u32.wrapping_sub(1u32) as u32));
											v415 = R(core::array::from_fn(|r| vshlq_u32(v414.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
											v419 = { let a = at(0u64.wrapping_add((v14 as u64)), v415, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v410); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v420 = cge_r(v414, v156);
											v427 = orr_r(v420, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v419.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v414.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32)));
											v428 = and_r(v410, v427);
											v429 = any(&v428);
											if v429 {
												v435 = { let a = at(0u64.wrapping_add((v13 as u64)), v414, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v428); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v436 = bsl_r(v428, v435, splat(4294967294u32 as u32));
												v439 = v436;
												break 'b98;
											} else {
												v439 = splat(4294967294u32 as u32);
												break 'b98;
											}
										}
										'b110: {
											v441 = ceq_r(v439, splat(4294967294u32 as u32));
											v442 = and_r(v410, v441);
											v443 = any(&v442);
											if v443 {
												'b115: {
													v446 = ceq_r(v414, splat(0u32 as u32));
													v447 = and_r(v442, v446);
													v448 = (4294967295u32 as u64);
													v449 = bic_r(v442, v447);
													v450 = any(&v449);
													if v450 {
														v458 = sub_r(v414, splat(1u32 as u32));
														v459 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v449[0], v449[1], v449[2], v449[3], v449[4], v449[5], v449[6], v449[7], 0u32, v458[0], v458[1], v458[2], v458[3], v458[4], v458[5], v458[6], v458[7]);
														v462 = eq64(and_r(v459, splat64(1u64 as u64)), splat64(0u64 as u64));
														v463 = and_r(v449, v462);
														v465 = bsl_w(v463, cat_w(v458, R([vdupq_n_u32(0); 8])), splat64(v448 as u64));
														v466 = orr_r(v447, v463);
														v467 = bic_r(v449, v466);
														v468 = any(&v467);
														if v468 {
															v483 = lo::<8, 16>(shr64(v459, (2u64 as u32) % 64));
															v486 = cge_r(sub_r(v483, splat(1u32 as u32)), v414);
															v487 = and_r(v467, v486);
															v488 = bsl_w(v487, splat64(v448 as u64), v465);
															v489 = orr_r(v466, v487);
															v490 = bic_r(v467, v489);
															v491 = any(&v490);
															if v491 {
																v494 = sub_r(v414, v483);
																v497 = ne64(and_r(v459, splat64(2u64 as u64)), splat64(0u64 as u64));
																v498 = and_r(v490, v497);
																v499 = cat_w(v494, R([vdupq_n_u32(0); 8]));
																v500 = bsl_w(v498, v499, v488);
																v501 = orr_r(v489, v498);
																v502 = bic_r(v490, v501);
																v504 = ceq_r(v494, splat(0u32 as u32));
																v505 = and_r(v502, v504);
																v506 = bsl_w(v505, splat64(v448 as u64), v500);
																v507 = orr_r(v501, v505);
																v508 = bic_r(v502, v507);
																v511 = bsl_w(v508, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v499), v506);
																v471 = v511;
																break 'b115;
															} else {
																v471 = v488;
																break 'b115;
															}
														} else {
															v471 = v465;
															break 'b115;
														}
													} else {
														v471 = splat64(v448 as u64);
														break 'b115;
													}
												}
												v475 = ne64(and_r(v471, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
												v476 = bic_r(v442, v475);
												v477 = lo::<8, 16>(v471);
												v480 = bsl_r(v442, bsl_r(v476, v477, orr_r(splat(2147483648u32 as u32), v477)), v439);
												v453 = v480;
												break 'b110;
											} else {
												v453 = v439;
												break 'b110;
											}
										}
										v454 = bsl_r(v410, v453, v386);
										v455 = bic_r(v410, v378);
										v456 = any(&v455);
										if v456 {
											v514 = v385.wrapping_add(1u32);
											(v384, v385, v386) = (v455, v514, v454);
											continue 'l74;
										} else {
											v389 = v454;
											break 'b84;
										}
									} else {
										v389 = v386;
										break 'b84;
									}
								} else {
									v389 = v386;
									break 'b84;
								}
							}
							'b92: {
								v391 = cne_r(and_r(v389, splat(2147483648u32 as u32)), splat(0u32 as u32));
								v394 = and_r(v391, clt_r(v389, splat(4294967294u32 as u32)));
								v395 = and_r(v379, v394);
								v396 = any(&v395);
								if v396 {
									'b97: {
										v518 = and_r(v389, splat(2147483648u32.wrapping_sub(1u32) as u32));
										v520 = ceq_r(v518, splat(0u32 as u32));
										v521 = and_r(v395, v520);
										v522 = (4294967295u32 as u64);
										v523 = bic_r(v395, v521);
										v524 = any(&v523);
										if v524 {
											v533 = sub_r(v518, splat(1u32 as u32));
											v534 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v523[0], v523[1], v523[2], v523[3], v523[4], v523[5], v523[6], v523[7], 0u32, v533[0], v533[1], v533[2], v533[3], v533[4], v533[5], v533[6], v533[7]);
											v537 = eq64(and_r(v534, splat64(1u64 as u64)), splat64(0u64 as u64));
											v538 = and_r(v523, v537);
											v540 = bsl_w(v538, cat_w(v533, R([vdupq_n_u32(0); 8])), splat64(v522 as u64));
											v541 = orr_r(v521, v538);
											v542 = bic_r(v523, v541);
											v543 = any(&v542);
											if v543 {
												v547 = lo::<8, 16>(shr64(v534, (2u64 as u32) % 64));
												v550 = cge_r(sub_r(v547, splat(1u32 as u32)), v518);
												v551 = and_r(v542, v550);
												v552 = bsl_w(v551, splat64(v522 as u64), v540);
												v553 = orr_r(v541, v551);
												v554 = bic_r(v542, v553);
												v555 = any(&v554);
												if v555 {
													v558 = sub_r(v518, v547);
													v561 = ne64(and_r(v534, splat64(2u64 as u64)), splat64(0u64 as u64));
													v562 = and_r(v554, v561);
													v563 = cat_w(v558, R([vdupq_n_u32(0); 8]));
													v564 = bsl_w(v562, v563, v552);
													v565 = orr_r(v553, v562);
													v566 = bic_r(v554, v565);
													v568 = ceq_r(v558, splat(0u32 as u32));
													v569 = and_r(v566, v568);
													v570 = bsl_w(v569, splat64(v522 as u64), v564);
													v571 = orr_r(v565, v569);
													v572 = bic_r(v566, v571);
													v575 = bsl_w(v572, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v563), v570);
													(v578, v579) = (v395, v575);
													break 'b97;
												} else {
													(v578, v579) = (v395, v552);
													break 'b97;
												}
											} else {
												(v578, v579) = (v395, v540);
												break 'b97;
											}
										} else {
											(v578, v579) = (v395, splat64(v522 as u64));
											break 'b97;
										}
									}
									'l97: loop {
										'b107: {
											v580 = any(&v578);
											if v580 {
												v585 = 1u64.wrapping_shl(32u64 as u32);
												v588 = ne64(and_r(v579, splat64(v585 as u64)), splat64(0u64 as u64));
												v589 = and_r(v578, v588);
												v590 = any(&v589);
												if v590 {
													'b120: {
														v593 = lo::<8, 16>(v579);
														v595 = ceq_r(v593, splat(0u32 as u32));
														v596 = and_r(v589, v595);
														v597 = bic_r(v589, v596);
														v598 = any(&v597);
														if v598 {
															v601 = sub_r(v593, splat(1u32 as u32));
															v602 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v597[0], v597[1], v597[2], v597[3], v597[4], v597[5], v597[6], v597[7], 0u32, v601[0], v601[1], v601[2], v601[3], v601[4], v601[5], v601[6], v601[7]);
															v605 = eq64(and_r(v602, splat64(1u64 as u64)), splat64(0u64 as u64));
															v606 = and_r(v597, v605);
															v608 = bsl_w(v606, cat_w(v601, R([vdupq_n_u32(0); 8])), splat64(v522 as u64));
															v609 = orr_r(v596, v606);
															v610 = bic_r(v597, v609);
															v611 = any(&v610);
															if v611 {
																v618 = lo::<8, 16>(shr64(v602, (2u64 as u32) % 64));
																v621 = cge_r(sub_r(v618, splat(1u32 as u32)), v593);
																v622 = and_r(v610, v621);
																v623 = bsl_w(v622, splat64(v522 as u64), v608);
																v624 = orr_r(v609, v622);
																v625 = bic_r(v610, v624);
																v626 = any(&v625);
																if v626 {
																	v629 = sub_r(v593, v618);
																	v632 = ne64(and_r(v602, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v633 = and_r(v625, v632);
																	v634 = cat_w(v629, R([vdupq_n_u32(0); 8]));
																	v635 = bsl_w(v633, v634, v623);
																	v636 = orr_r(v624, v633);
																	v637 = bic_r(v625, v636);
																	v639 = ceq_r(v629, splat(0u32 as u32));
																	v640 = and_r(v637, v639);
																	v641 = bsl_w(v640, splat64(v522 as u64), v635);
																	v642 = orr_r(v636, v640);
																	v643 = bic_r(v637, v642);
																	v645 = bsl_w(v643, orr_r(splat64(v585 as u64), v634), v641);
																	v614 = v645;
																	break 'b120;
																} else {
																	v614 = v623;
																	break 'b120;
																}
															} else {
																v614 = v608;
																break 'b120;
															}
														} else {
															v614 = splat64(v522 as u64);
															break 'b120;
														}
													}
													v615 = bsl_w(v589, v614, v579);
													(v578, v579) = (v589, v615);
													continue 'l97;
												} else {
													break 'b107;
												}
											} else {
												break 'b107;
											}
										}
										v583 = bsl_r(v395, (lo::<8, 16>(v579)), v389);
										v527 = v583;
										break 'b92;
									}
								} else {
									v527 = v389;
									break 'b92;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v66, 4); let xs = words8(v527); let ys = [0; 32]; let b = bits(&v379); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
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
