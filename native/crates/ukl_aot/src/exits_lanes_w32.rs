//! `exits_lanes` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = x[j] as u64 | (x[j + 32] as u64) << 32; j += 1; }
	_o
}
#[inline(always)]
unsafe fn r64(a: [u64; 32]) -> R<16> {
	let mut _o = [0u32; 64];
	let mut j = 0usize;
	while j < 32 { _o[j] = a[j] as u32; _o[j + 32] = (a[j] >> 32) as u32; j += 1; }
	regs16(_o)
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
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = b.wrapping_add((i[j] as u64).wrapping_mul(s)); j += 1; }
	_o
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
unsafe fn ld64n(b: u64) -> R<16> {
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = (b.wrapping_add(8 * j as u64) as *const u64).read_unaligned(); j += 1; }
	r64(_o)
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
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = b.wrapping_add((j as u64).wrapping_mul(s)); j += 1; }
	r64(_o)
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
		let a: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32(s.add(4 * r)); r += 1; } R(_o) };
		let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32(d.add(4 * r)); r += 1; } R(_o) };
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
		let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32(d.add(4 * r)); r += 1; } R(_o) };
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

/// `exits_lanes`'s chunk of some lanes.
unsafe fn b0_exits_lanes_p(cx: Cx, k: R<8>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u32;
	let mut v16: R<8>;
	let mut v19: u32;
	let mut v33: i32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: u32;
	let mut v71: R<8>;
	let mut v72: R<8>;
	let mut v73: R<8>;
	let mut v74: bool;
	let mut v57: u32;
	let mut v62: u32;
	let mut v79: R<8>;
	let mut v80: R<8>;
	let mut v83: R<16>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v86: R<8>;
	let mut v87: u32;
	let mut v88: R<8>;
	let mut v89: R<8>;
	let mut v104: R<8>;
	let mut v108: R<16>;
	let mut v123: R<8>;
	let mut v124: R<16>;
	let mut v125: R<8>;
	let mut v93: u32;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: bool;
	let mut v126: bool;
	let mut v115: u32;
	let mut v133: R<8>;
	let mut v134: R<8>;
	let mut v135: bool;
	let mut v128: R<8>;
	let mut v139: R<8>;
	let mut v129: R<8>;
	let mut v130: R<8>;
	let mut v146: R<8>;
	let mut v147: R<16>;
	let mut v148: R<8>;
	let mut v143: R<16>;
	let mut v149: bool;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: bool;
	let mut v151: R<8>;
	let mut v152: bool;
	let mut v164: R<16>;
	let mut v178: R<16>;
	let mut v171: R<8>;
	let mut v183: R<8>;
	let mut v184: R<8>;
	let mut v187: R<16>;
	let mut v188: R<8>;
	let mut v194: R<8>;
	let mut v195: R<8>;
	let mut v196: bool;
	let mut v174: R<16>;
	let mut v198: R<8>;
	let mut v199: R<16>;
	let mut v200: R<16>;
	let mut v207: R<16>;
	let mut v210: R<16>;
	let mut v211: R<16>;
	let mut v220: R<8>;
	let mut v221: u32;
	let mut v222: u32;
	let mut v223: u32;
	let mut v224: R<8>;
	let mut v225: R<8>;
	let mut v226: bool;
	let mut v228: R<16>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v232: R<8>;
	let mut v233: R<16>;
	let mut v240: R<16>;
	let mut v243: R<16>;
	let mut v244: R<16>;
	let mut v253: R<16>;
	let mut v254: R<16>;
	let mut v257: R<8>;
	let mut v259: R<8>;
	let mut v261: R<8>;
	let mut v263: R<8>;
	let mut v265: R<8>;
	let mut v266: R<8>;
	let mut v269: R<16>;
	let mut v272: R<8>;
	let mut v274: R<8>;
	let mut v280: R<8>;
	let mut v283: R<8>;
	let mut v286: R<8>;
	let mut v287: R<8>;
	let mut v288: R<8>;
	let mut v289: bool;
	let mut v294: R<8>;
	let mut v296: R<16>;
	let mut v302: R<8>;
	let mut v303: R<8>;
	let mut v304: bool;
	let mut v310: u64;
	let mut v313: u32;
	let mut v316: R<8>;
	let mut v336: R<8>;
	let mut v337: R<8>;
	let mut v317: R<8>;
	let mut v320: R<16>;
	let mut v325: R<8>;
	let mut v326: u32;
	let mut v327: R<8>;
	let mut v328: R<8>;
	let mut v338: R<8>;
	let mut v340: i32;
	let mut v341: R<8>;
	let mut v329: u32;
	let mut v333: u32;
	let mut v348: R<8>;
	let mut v349: R<8>;
	let mut v354: bool;
	let mut v350: R<8>;
	let mut v351: bool;
	let mut v359: u64;
	let mut v360: u32;
	let mut v377: u32;
	let mut v364: R<8>;
	let mut v365: R<8>;
	let mut v368: u32;
	let mut v371: u32;
	let mut v373: R<8>;
	let mut v374: R<8>;
	'b5: {
		v4 = k;
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as u64);
		v11 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v16 = R([vdupq_n_u32(0); 8]);
		v19 = 0u32;
		v33 = 0i32;
		v34 = (((v10 as u64)) as *const u32).read_unaligned();
		v36 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v11 != 0)) {
			v39 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v43 = (((v11.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v39 >= v43)) {
				return;
			} else {
				v48 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v53 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v48 >= v53)) {
					return;
				} else {
					v57 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v62 = (((v11.wrapping_add((((v12.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v57 >= v62)) {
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
	v67 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v68 = iota(cx.lid0);
	v69 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v71 = cge_r(v67, splat(v34 as u32));
	v72 = and_r(v4, v71);
	v73 = bic_r(v4, v72);
	v74 = any(&v73);
	if v74 {
		'b16: {
			v79 = ld_u32((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v73, v67), 4);
			v80 = mul_r(splat(4u32 as u32), v67);
			v83 = add64(splat64(v9 as u64), mul64(cat_w(v80, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
			if v74 {
				if ((0u32 < v36)) {
					(v86, v87, v88, v89) = (v73, 0u32, splat(v19 as u32), v16);
					'l17: loop {
						v93 = (((base_on(&v86, (v6.wrapping_add((((v87 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
						v95 = ceq_r(splat(v93 as u32), v79);
						v96 = and_r(v86, v95);
						v97 = bsl_r(v96, splat(v87 as u32), v88);
						v98 = orr_r(v89, v96);
						v99 = bic_r(v86, v98);
						v100 = any(&v99);
						if v100 {
							v115 = v87.wrapping_add(1u32);
							if v100 {
								if ((v115 < v36)) {
									(v86, v87, v88, v89) = (v99, v115, v97, v98);
									continue 'l17;
								} else {
									(v102, v103) = (v98, v97);
									break 'b16;
								}
							} else {
								(v102, v103) = (v98, v97);
								break 'b16;
							}
						} else {
							(v102, v103) = (v98, v97);
							break 'b16;
						}
					}
				} else {
					(v102, v103) = (v16, splat(v19 as u32));
					break 'b16;
				}
			} else {
				(v102, v103) = (v16, splat(v19 as u32));
				break 'b16;
			}
		}
		v104 = bic_r(v73, v102);
		{ let i = words8(v80); stj_u32(v73, bsl_r(v104, splat(4294967295u32 as u32), v103), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v108 = mul64(cat_w(v79, R([vdupq_n_u32(0); 8])), splat64(977u64 as u64));
		(v123, v124, v125) = (v73, v108, splat(0u32 as u32));
		'l18: loop {
			'b27: {
				v126 = any(&v123);
				if v126 {
					v133 = ge64(v124, splat64(128u64 as u64));
					v134 = and_r(v123, v133);
					v135 = any(&v134);
					if v135 {
						v139 = bsl_r(v134, add_r(v125, splat(1u32 as u32)), v125);
						if v135 {
							v143 = bsl_w(v134, shr64(v124, (7u64 as u32) % 64), v124);
							(v123, v124, v125) = (v134, v143, v139);
							continue 'l18;
						} else {
							v128 = v139;
							break 'b27;
						}
					} else {
						v128 = v125;
						break 'b27;
					}
				} else {
					v128 = v125;
					break 'b27;
				}
			}
			v129 = add_r(v128, splat(1u32 as u32));
			v130 = mul_r(splat(16u32 as u32), v67);
			(v146, v147, v148) = (v73, v108, v130);
			'l32: loop {
				'b37: {
					v149 = any(&v146);
					if v149 {
						v155 = ge64(v147, splat64(128u64 as u64));
						v156 = and_r(v146, v155);
						v157 = any(&v156);
						if v157 {
							'b42: {
								if ((v8 != 0u64)) {
									v164 = add64(splat64(v8 as u64), cat_w(v148, R([vdupq_n_u32(0); 8])));
									{ let i = words8(v148); stj_u8(v156, and_r(lo::<8, 16>(orr_r(v147, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b42;
								} else {
									break 'b42;
								}
							}
							v171 = bsl_r(v156, add_r(v148, splat(1u32 as u32)), v148);
							if v157 {
								v174 = bsl_w(v156, shr64(v147, (7u64 as u32) % 64), v147);
								(v146, v147, v148) = (v156, v174, v171);
								continue 'l32;
							} else {
								v151 = v171;
								break 'b37;
							}
						} else {
							v151 = v148;
							break 'b37;
						}
					} else {
						v151 = v148;
						break 'b37;
					}
				}
				'b43: {
					v152 = (v8 != 0u64);
					if v152 {
						v178 = add64(splat64(v8 as u64), cat_w(v151, R([vdupq_n_u32(0); 8])));
						{ let i = words8(v151); stj_u8(v73, and_r(lo::<8, 16>(v147), splat(0xff)), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b43;
					} else {
						break 'b43;
					}
				}
				'b48: {
					v183 = add_r(v151, splat(1u32 as u32));
					v184 = add_r(v80, splat(1u32 as u32));
					v187 = add64(splat64(v9 as u64), mul64(cat_w(v184, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v188 = mul_r(v129, splat(100u32 as u32));
					{ let i = words8(v184); stj_u32(v73, add_r(v188, sub_r(v183, v130)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v194 = ceq_r(({ let w0 = words8(v79); let w1 = words8(splat(3u32 as u32)); regs8({ let mut _o = [0u32; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u32)) % ((w1[j] as u32))) as u32); j += 1; } _o }) }), splat(0u32 as u32));
					v195 = and_r(v73, v194);
					v196 = any(&v195);
					if v196 {
						v198 = bsl_r(v195, splat(0u32 as u32), splat(1u32 as u32));
						v199 = fla((fp as u64).wrapping_add(9472), 4);
						v200 = fla((fp as u64).wrapping_add(12800), 4);
						{ let v = splat(0u32 as u32); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v195, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = splat(0u32 as u32); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v195, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = splat(0u32 as u32); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v195, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v207 = fla((fp as u64).wrapping_add(10240), 4);
						cpyw((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(12800), &v195, 12);
						cpyw((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(12800), &v195, 12);
						v210 = fla((fp as u64).wrapping_add(10752), 4);
						v211 = add64(v210, splat64(0u64 as u64));
						cpyw((fp as u64).wrapping_add(10752).wrapping_add(0u64), (fp as u64).wrapping_add(9472).wrapping_add(0u64), &v195, 12);
						{ let v = v198; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v195, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v79; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v195, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						(v220, v221, v222, v223, v224) = (v195, 0u32, 0u32, 0u32, v198);
						break 'b48;
					} else {
						(v220, v221, v222, v223, v224) = (v16, v19, v19, v19, splat(1u32 as u32));
						break 'b48;
					}
				}
				'b51: {
					v225 = bic_r(v73, v220);
					v226 = any(&v225);
					if v226 {
						v228 = fla((fp as u64).wrapping_add(9472), 4);
						v229 = add_r(v79, splat(5u32 as u32));
						v230 = bsl_r(v225, v79, splat(v221 as u32));
						v231 = bsl_r(v225, v229, splat(v222 as u32));
						v232 = bsl_r(v225, splat(0u32 as u32), splat(v223 as u32));
						v233 = fla((fp as u64).wrapping_add(12800), 4);
						{ let v = v230; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v225, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v231; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v225, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v232; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v225, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v240 = fla((fp as u64).wrapping_add(10240), 4);
						cpyw((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(12800), &v225, 12);
						cpyw((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(12800), &v225, 12);
						v243 = fla((fp as u64).wrapping_add(10752), 4);
						v244 = add64(v243, splat64(0u64 as u64));
						cpyw((fp as u64).wrapping_add(10752).wrapping_add(0u64), (fp as u64).wrapping_add(9472).wrapping_add(0u64), &v225, 12);
						{ let v = v224; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v225, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v79; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v225, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v253 = fla((fp as u64).wrapping_add(10752), 4);
					v254 = fla((fp as u64).wrapping_add(6912), 4);
					cpyw((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(10752), &v73, 20);
					v257 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v259 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v261 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v263 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v265 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v266 = add_r(v80, splat(2u32 as u32));
					v269 = add64(splat64(v9 as u64), mul64(cat_w(v266, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v272 = add_r(v263, mul_r(splat(2u32 as u32), sub_r(v259, v257)));
					v274 = add_r(v272, mul_r(splat(16u32 as u32), v261));
					{ let i = words8(v266); stj_u32(v73, add_r(v274, mul_r(splat(64u32 as u32), v265)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v280 = add_r(mul_r(splat(16u32 as u32), sub_r(v67, v68)), splat(10u32 as u32));
					if v152 {
						v283 = bsl_r(v73, ceq_r(v68, splat(0u32 as u32)), splat(if v152 { u32::MAX } else { 0 }));
						v286 = v283;
						break 'b54;
					} else {
						v286 = splat(if v152 { u32::MAX } else { 0 });
						break 'b54;
					}
				}
				'b57: {
					v287 = v286;
					v288 = and_r(v73, v287);
					v289 = any(&v288);
					if v289 {
						{ let i = words8(v280); stj_u8(v288, splat(7u8 as u32), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v294 = add_r(v280, splat(1u32 as u32));
						v296 = add64(splat64(v8 as u64), cat_w(v294, R([vdupq_n_u32(0); 8])));
						{ let i = words8(v294); stj_u8(v288, and_r(v79, splat(0xff)), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b62: {
					v302 = ceq_r(v68, splat(0u32 as u32));
					v303 = and_r(v73, v302);
					v304 = any(&v303);
					if v304 {
						'b65: {
							v310 = v7.wrapping_add((((2u32.wrapping_mul(v36).wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
							v313 = 5u32.wrapping_mul(v69).wrapping_add(3u32).checked_rem(v36).unwrap_or(0);
							if v304 {
								if ((0u32 < v36)) {
									(v325, v326, v327, v328) = (v303, 0u32, splat(v33 as u32), v16);
									'l66: loop {
										'b69: {
											v329 = 2u32.wrapping_mul(v326);
											v333 = (((base_on(&v325, (v310.wrapping_add((((v329 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
											if ((v333 != v313)) {
												(v348, v349) = (v328, v327);
												break 'b69;
											} else {
												v354 = any(&v325);
												if v354 {
													v359 = v310.wrapping_add((((v329.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
													v360 = (((v359 as u64)) as *const u32).read_unaligned();
													if ((v360 == 0u32)) {
														v364 = bsl_r(v325, splat((-1i64 as i32) as u32), v327);
														v365 = orr_r(v328, v325);
														(v348, v349) = (v365, v364);
														break 'b69;
													} else {
														if v354 {
															v368 = (((v359 as u64)) as *const u32).read_unaligned();
															(((v359 as u64)) as *mut u32).write_unaligned(v368.wrapping_sub(1u32));
															v371 = (((v359 as u64)) as *const u32).read_unaligned();
															v373 = bsl_r(v325, splat(((v371 as i32)) as u32), v327);
															v374 = orr_r(v328, v325);
															(v348, v349) = (v374, v373);
															break 'b69;
														} else {
															(v348, v349) = (v328, v327);
															break 'b69;
														}
													}
												} else {
													(v348, v349) = (v328, v327);
													break 'b69;
												}
											}
										}
										v350 = bic_r(v325, v348);
										v351 = any(&v350);
										if v351 {
											v377 = v326.wrapping_add(1u32);
											if v351 {
												if ((v377 < v36)) {
													(v325, v326, v327, v328) = (v350, v377, v349, v348);
													continue 'l66;
												} else {
													(v336, v337) = (v348, v349);
													break 'b65;
												}
											} else {
												(v336, v337) = (v348, v349);
												break 'b65;
											}
										} else {
											(v336, v337) = (v348, v349);
											break 'b65;
										}
									}
								} else {
									(v336, v337) = (v16, splat(v33 as u32));
									break 'b65;
								}
							} else {
								(v336, v337) = (v16, splat(v33 as u32));
								break 'b65;
							}
						}
						v338 = bic_r(v303, v336);
						v340 = (words8(bsl_r(v338, splat((-1i64 as i32) as u32), v337))[first(&v303) & 31] as i32);
						v341 = bsl_r(v303, splat(v340 as u32), splat((-2i64 as i32) as u32));
						v316 = v341;
						break 'b62;
					} else {
						v316 = splat((-2i64 as i32) as u32);
						break 'b62;
					}
				}
				v317 = add_r(v80, splat(3u32 as u32));
				v320 = add64(splat64(v9 as u64), mul64(cat_w(v317, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
				{ let i = words8(v317); stj_u32(v73, add_r(v316, splat(4u32 as u32)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				return;
			}
		}
	} else {
		return;
	}
}

/// `exits_lanes`'s chunk of every lane.
unsafe fn b0_exits_lanes_f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u32;
	let mut v16: R<8>;
	let mut v19: u32;
	let mut v33: i32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: u32;
	let mut v71: R<8>;
	let mut v72: R<8>;
	let mut v73: bool;
	let mut v57: u32;
	let mut v62: u32;
	let mut v78: R<8>;
	let mut v79: R<8>;
	let mut v82: R<16>;
	let mut v101: R<8>;
	let mut v102: R<8>;
	let mut v85: R<8>;
	let mut v86: u32;
	let mut v87: R<8>;
	let mut v88: R<8>;
	let mut v103: R<8>;
	let mut v107: R<16>;
	let mut v122: R<8>;
	let mut v123: R<16>;
	let mut v124: R<8>;
	let mut v92: u32;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: bool;
	let mut v125: bool;
	let mut v114: u32;
	let mut v132: R<8>;
	let mut v133: R<8>;
	let mut v134: bool;
	let mut v127: R<8>;
	let mut v138: R<8>;
	let mut v128: R<8>;
	let mut v129: R<8>;
	let mut v145: R<8>;
	let mut v146: R<16>;
	let mut v147: R<8>;
	let mut v142: R<16>;
	let mut v148: bool;
	let mut v154: R<8>;
	let mut v155: R<8>;
	let mut v156: bool;
	let mut v150: R<8>;
	let mut v151: bool;
	let mut v163: R<16>;
	let mut v177: R<16>;
	let mut v170: R<8>;
	let mut v182: R<8>;
	let mut v183: R<8>;
	let mut v186: R<16>;
	let mut v187: R<8>;
	let mut v193: R<8>;
	let mut v194: R<8>;
	let mut v195: bool;
	let mut v173: R<16>;
	let mut v197: R<8>;
	let mut v198: R<16>;
	let mut v199: R<16>;
	let mut v206: R<16>;
	let mut v209: R<16>;
	let mut v210: R<16>;
	let mut v219: R<8>;
	let mut v220: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v223: R<8>;
	let mut v224: R<8>;
	let mut v225: bool;
	let mut v227: R<16>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v232: R<16>;
	let mut v239: R<16>;
	let mut v242: R<16>;
	let mut v243: R<16>;
	let mut v252: R<16>;
	let mut v253: R<16>;
	let mut v256: R<8>;
	let mut v258: R<8>;
	let mut v260: R<8>;
	let mut v262: R<8>;
	let mut v264: R<8>;
	let mut v265: R<8>;
	let mut v268: R<16>;
	let mut v271: R<8>;
	let mut v273: R<8>;
	let mut v279: R<8>;
	let mut v282: R<8>;
	let mut v285: R<8>;
	let mut v286: R<8>;
	let mut v287: R<8>;
	let mut v288: bool;
	let mut v293: R<8>;
	let mut v295: R<16>;
	let mut v301: R<8>;
	let mut v302: R<8>;
	let mut v303: bool;
	let mut v309: u64;
	let mut v312: u32;
	let mut v315: R<8>;
	let mut v335: R<8>;
	let mut v336: R<8>;
	let mut v316: R<8>;
	let mut v319: R<16>;
	let mut v324: R<8>;
	let mut v325: u32;
	let mut v326: R<8>;
	let mut v327: R<8>;
	let mut v337: R<8>;
	let mut v339: i32;
	let mut v340: R<8>;
	let mut v328: u32;
	let mut v332: u32;
	let mut v347: R<8>;
	let mut v348: R<8>;
	let mut v353: bool;
	let mut v349: R<8>;
	let mut v350: bool;
	let mut v358: u64;
	let mut v359: u32;
	let mut v376: u32;
	let mut v363: R<8>;
	let mut v364: R<8>;
	let mut v367: u32;
	let mut v370: u32;
	let mut v372: R<8>;
	let mut v373: R<8>;
	'b5: {
		v4 = R([vdupq_n_u32(u32::MAX); 8]);
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as u64);
		v11 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v16 = R([vdupq_n_u32(0); 8]);
		v19 = 0u32;
		v33 = 0i32;
		v34 = (((v10 as u64)) as *const u32).read_unaligned();
		v36 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v11 != 0)) {
			v39 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v43 = (((v11.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v39 >= v43)) {
				return;
			} else {
				v48 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v53 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v48 >= v53)) {
					return;
				} else {
					v57 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v62 = (((v11.wrapping_add((((v12.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v57 >= v62)) {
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
	v67 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v68 = iota(cx.lid0);
	v69 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v71 = cge_r(v67, splat(v34 as u32));
	v72 = bic_r(v4, v71);
	v73 = any(&v72);
	if v73 {
		'b16: {
			v78 = ld_u32((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v72, v67), 4);
			v79 = mul_r(splat(4u32 as u32), v67);
			v82 = add64(splat64(v9 as u64), mul64(cat_w(v79, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
			if v73 {
				if ((0u32 < v36)) {
					(v85, v86, v87, v88) = (v72, 0u32, splat(v19 as u32), v16);
					'l17: loop {
						v92 = (((base_on(&v85, (v6.wrapping_add((((v86 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
						v94 = ceq_r(splat(v92 as u32), v78);
						v95 = and_r(v85, v94);
						v96 = bsl_r(v95, splat(v86 as u32), v87);
						v97 = orr_r(v88, v95);
						v98 = bic_r(v85, v97);
						v99 = any(&v98);
						if v99 {
							v114 = v86.wrapping_add(1u32);
							if v99 {
								if ((v114 < v36)) {
									(v85, v86, v87, v88) = (v98, v114, v96, v97);
									continue 'l17;
								} else {
									(v101, v102) = (v97, v96);
									break 'b16;
								}
							} else {
								(v101, v102) = (v97, v96);
								break 'b16;
							}
						} else {
							(v101, v102) = (v97, v96);
							break 'b16;
						}
					}
				} else {
					(v101, v102) = (v16, splat(v19 as u32));
					break 'b16;
				}
			} else {
				(v101, v102) = (v16, splat(v19 as u32));
				break 'b16;
			}
		}
		v103 = bic_r(v72, v101);
		{ let i = words8(v79); stj_u32(v72, bsl_r(v103, splat(4294967295u32 as u32), v102), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v107 = mul64(cat_w(v78, R([vdupq_n_u32(0); 8])), splat64(977u64 as u64));
		(v122, v123, v124) = (v72, v107, splat(0u32 as u32));
		'l18: loop {
			'b27: {
				v125 = any(&v122);
				if v125 {
					v132 = ge64(v123, splat64(128u64 as u64));
					v133 = and_r(v122, v132);
					v134 = any(&v133);
					if v134 {
						v138 = bsl_r(v133, add_r(v124, splat(1u32 as u32)), v124);
						if v134 {
							v142 = bsl_w(v133, shr64(v123, (7u64 as u32) % 64), v123);
							(v122, v123, v124) = (v133, v142, v138);
							continue 'l18;
						} else {
							v127 = v138;
							break 'b27;
						}
					} else {
						v127 = v124;
						break 'b27;
					}
				} else {
					v127 = v124;
					break 'b27;
				}
			}
			v128 = add_r(v127, splat(1u32 as u32));
			v129 = mul_r(splat(16u32 as u32), v67);
			(v145, v146, v147) = (v72, v107, v129);
			'l32: loop {
				'b37: {
					v148 = any(&v145);
					if v148 {
						v154 = ge64(v146, splat64(128u64 as u64));
						v155 = and_r(v145, v154);
						v156 = any(&v155);
						if v156 {
							'b42: {
								if ((v8 != 0u64)) {
									v163 = add64(splat64(v8 as u64), cat_w(v147, R([vdupq_n_u32(0); 8])));
									{ let i = words8(v147); stj_u8(v155, and_r(lo::<8, 16>(orr_r(v146, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b42;
								} else {
									break 'b42;
								}
							}
							v170 = bsl_r(v155, add_r(v147, splat(1u32 as u32)), v147);
							if v156 {
								v173 = bsl_w(v155, shr64(v146, (7u64 as u32) % 64), v146);
								(v145, v146, v147) = (v155, v173, v170);
								continue 'l32;
							} else {
								v150 = v170;
								break 'b37;
							}
						} else {
							v150 = v147;
							break 'b37;
						}
					} else {
						v150 = v147;
						break 'b37;
					}
				}
				'b43: {
					v151 = (v8 != 0u64);
					if v151 {
						v177 = add64(splat64(v8 as u64), cat_w(v150, R([vdupq_n_u32(0); 8])));
						{ let i = words8(v150); stj_u8(v72, and_r(lo::<8, 16>(v146), splat(0xff)), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b43;
					} else {
						break 'b43;
					}
				}
				'b48: {
					v182 = add_r(v150, splat(1u32 as u32));
					v183 = add_r(v79, splat(1u32 as u32));
					v186 = add64(splat64(v9 as u64), mul64(cat_w(v183, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v187 = mul_r(v128, splat(100u32 as u32));
					{ let i = words8(v183); stj_u32(v72, add_r(v187, sub_r(v182, v129)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v193 = ceq_r(({ let w0 = words8(v78); let w1 = words8(splat(3u32 as u32)); regs8({ let mut _o = [0u32; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u32)) % ((w1[j] as u32))) as u32); j += 1; } _o }) }), splat(0u32 as u32));
					v194 = and_r(v72, v193);
					v195 = any(&v194);
					if v195 {
						v197 = bsl_r(v194, splat(0u32 as u32), splat(1u32 as u32));
						v198 = fla((fp as u64).wrapping_add(9472), 4);
						v199 = fla((fp as u64).wrapping_add(12800), 4);
						{ let v = splat(0u32 as u32); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v194, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = splat(0u32 as u32); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v194, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = splat(0u32 as u32); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v194, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v206 = fla((fp as u64).wrapping_add(10240), 4);
						cpyw((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(12800), &v194, 12);
						cpyw((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(12800), &v194, 12);
						v209 = fla((fp as u64).wrapping_add(10752), 4);
						v210 = add64(v209, splat64(0u64 as u64));
						cpyw((fp as u64).wrapping_add(10752).wrapping_add(0u64), (fp as u64).wrapping_add(9472).wrapping_add(0u64), &v194, 12);
						{ let v = v197; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v194, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v78; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v194, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						(v219, v220, v221, v222, v223) = (v194, 0u32, 0u32, 0u32, v197);
						break 'b48;
					} else {
						(v219, v220, v221, v222, v223) = (v16, v19, v19, v19, splat(1u32 as u32));
						break 'b48;
					}
				}
				'b51: {
					v224 = bic_r(v72, v219);
					v225 = any(&v224);
					if v225 {
						v227 = fla((fp as u64).wrapping_add(9472), 4);
						v228 = add_r(v78, splat(5u32 as u32));
						v229 = bsl_r(v224, v78, splat(v220 as u32));
						v230 = bsl_r(v224, v228, splat(v221 as u32));
						v231 = bsl_r(v224, splat(0u32 as u32), splat(v222 as u32));
						v232 = fla((fp as u64).wrapping_add(12800), 4);
						{ let v = v229; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v224, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v230; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v224, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v231; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v224, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(12800).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v239 = fla((fp as u64).wrapping_add(10240), 4);
						cpyw((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(12800), &v224, 12);
						cpyw((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(12800), &v224, 12);
						v242 = fla((fp as u64).wrapping_add(10752), 4);
						v243 = add64(v242, splat64(0u64 as u64));
						cpyw((fp as u64).wrapping_add(10752).wrapping_add(0u64), (fp as u64).wrapping_add(9472).wrapping_add(0u64), &v224, 12);
						{ let v = v223; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v224, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v78; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v224, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(10752).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v252 = fla((fp as u64).wrapping_add(10752), 4);
					v253 = fla((fp as u64).wrapping_add(6912), 4);
					cpyw((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(10752), &v72, 20);
					v256 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v258 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v260 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v262 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v264 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v265 = add_r(v79, splat(2u32 as u32));
					v268 = add64(splat64(v9 as u64), mul64(cat_w(v265, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v271 = add_r(v262, mul_r(splat(2u32 as u32), sub_r(v258, v256)));
					v273 = add_r(v271, mul_r(splat(16u32 as u32), v260));
					{ let i = words8(v265); stj_u32(v72, add_r(v273, mul_r(splat(64u32 as u32), v264)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v279 = add_r(mul_r(splat(16u32 as u32), sub_r(v67, v68)), splat(10u32 as u32));
					if v151 {
						v282 = bsl_r(v72, ceq_r(v68, splat(0u32 as u32)), splat(if v151 { u32::MAX } else { 0 }));
						v285 = v282;
						break 'b54;
					} else {
						v285 = splat(if v151 { u32::MAX } else { 0 });
						break 'b54;
					}
				}
				'b57: {
					v286 = v285;
					v287 = and_r(v72, v286);
					v288 = any(&v287);
					if v288 {
						{ let i = words8(v279); stj_u8(v287, splat(7u8 as u32), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v293 = add_r(v279, splat(1u32 as u32));
						v295 = add64(splat64(v8 as u64), cat_w(v293, R([vdupq_n_u32(0); 8])));
						{ let i = words8(v293); stj_u8(v287, and_r(v78, splat(0xff)), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b62: {
					v301 = ceq_r(v68, splat(0u32 as u32));
					v302 = and_r(v72, v301);
					v303 = any(&v302);
					if v303 {
						'b65: {
							v309 = v7.wrapping_add((((2u32.wrapping_mul(v36).wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
							v312 = 5u32.wrapping_mul(v69).wrapping_add(3u32).checked_rem(v36).unwrap_or(0);
							if v303 {
								if ((0u32 < v36)) {
									(v324, v325, v326, v327) = (v302, 0u32, splat(v33 as u32), v16);
									'l66: loop {
										'b69: {
											v328 = 2u32.wrapping_mul(v325);
											v332 = (((base_on(&v324, (v309.wrapping_add((((v328 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
											if ((v332 != v312)) {
												(v347, v348) = (v327, v326);
												break 'b69;
											} else {
												v353 = any(&v324);
												if v353 {
													v358 = v309.wrapping_add((((v328.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
													v359 = (((v358 as u64)) as *const u32).read_unaligned();
													if ((v359 == 0u32)) {
														v363 = bsl_r(v324, splat((-1i64 as i32) as u32), v326);
														v364 = orr_r(v327, v324);
														(v347, v348) = (v364, v363);
														break 'b69;
													} else {
														if v353 {
															v367 = (((v358 as u64)) as *const u32).read_unaligned();
															(((v358 as u64)) as *mut u32).write_unaligned(v367.wrapping_sub(1u32));
															v370 = (((v358 as u64)) as *const u32).read_unaligned();
															v372 = bsl_r(v324, splat(((v370 as i32)) as u32), v326);
															v373 = orr_r(v327, v324);
															(v347, v348) = (v373, v372);
															break 'b69;
														} else {
															(v347, v348) = (v327, v326);
															break 'b69;
														}
													}
												} else {
													(v347, v348) = (v327, v326);
													break 'b69;
												}
											}
										}
										v349 = bic_r(v324, v347);
										v350 = any(&v349);
										if v350 {
											v376 = v325.wrapping_add(1u32);
											if v350 {
												if ((v376 < v36)) {
													(v324, v325, v326, v327) = (v349, v376, v348, v347);
													continue 'l66;
												} else {
													(v335, v336) = (v347, v348);
													break 'b65;
												}
											} else {
												(v335, v336) = (v347, v348);
												break 'b65;
											}
										} else {
											(v335, v336) = (v347, v348);
											break 'b65;
										}
									}
								} else {
									(v335, v336) = (v16, splat(v33 as u32));
									break 'b65;
								}
							} else {
								(v335, v336) = (v16, splat(v33 as u32));
								break 'b65;
							}
						}
						v337 = bic_r(v302, v335);
						v339 = (words8(bsl_r(v337, splat((-1i64 as i32) as u32), v336))[first(&v302) & 31] as i32);
						v340 = bsl_r(v302, splat(v339 as u32), splat((-2i64 as i32) as u32));
						v315 = v340;
						break 'b62;
					} else {
						v315 = splat((-2i64 as i32) as u32);
						break 'b62;
					}
				}
				v316 = add_r(v79, splat(3u32 as u32));
				v319 = add64(splat64(v9 as u64), mul64(cat_w(v316, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
				{ let i = words8(v316); stj_u32(v72, add_r(v315, splat(4u32 as u32)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				return;
			}
		}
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
pub unsafe fn exits_lanes_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 0 + 13312);
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_exits_lanes_f(cx);
		} else {
			b0_exits_lanes_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}
