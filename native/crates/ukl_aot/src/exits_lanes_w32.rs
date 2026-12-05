//! `exits_lanes` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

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
	let mut v5: R<8>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v17: R<8>;
	let mut v18: u32;
	let mut v29: i32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: u32;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: bool;
	let mut v54: u32;
	let mut v59: u32;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v80: R<16>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v83: R<8>;
	let mut v84: u32;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v101: R<8>;
	let mut v105: R<16>;
	let mut v120: R<8>;
	let mut v121: R<16>;
	let mut v122: R<8>;
	let mut v90: u32;
	let mut v92: R<8>;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: bool;
	let mut v123: bool;
	let mut v112: u32;
	let mut v130: R<8>;
	let mut v131: R<8>;
	let mut v132: bool;
	let mut v125: R<8>;
	let mut v136: R<8>;
	let mut v126: R<8>;
	let mut v127: R<8>;
	let mut v143: R<8>;
	let mut v144: R<16>;
	let mut v145: R<8>;
	let mut v140: R<16>;
	let mut v146: bool;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: bool;
	let mut v148: R<8>;
	let mut v149: bool;
	let mut v161: R<16>;
	let mut v175: R<16>;
	let mut v168: R<8>;
	let mut v180: R<8>;
	let mut v181: R<8>;
	let mut v184: R<16>;
	let mut v185: R<8>;
	let mut v189: R<16>;
	let mut v190: R<16>;
	let mut v192: R<16>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v198: bool;
	let mut v171: R<16>;
	let mut v201: R<16>;
	let mut v202: R<16>;
	let mut v204: R<16>;
	let mut v206: R<16>;
	let mut v208: R<16>;
	let mut v210: R<16>;
	let mut v213: R<16>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: bool;
	let mut v221: R<16>;
	let mut v222: R<8>;
	let mut v223: R<16>;
	let mut v225: R<16>;
	let mut v227: R<16>;
	let mut v229: R<16>;
	let mut v231: R<16>;
	let mut v234: R<16>;
	let mut v238: R<16>;
	let mut v239: R<16>;
	let mut v242: R<8>;
	let mut v245: R<16>;
	let mut v246: R<16>;
	let mut v247: R<8>;
	let mut v248: R<16>;
	let mut v249: R<8>;
	let mut v250: R<8>;
	let mut v253: R<8>;
	let mut v254: R<16>;
	let mut v255: R<8>;
	let mut v257: R<8>;
	let mut v258: R<16>;
	let mut v259: R<8>;
	let mut v265: R<8>;
	let mut v268: R<8>;
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: R<8>;
	let mut v274: bool;
	let mut v279: R<8>;
	let mut v281: R<16>;
	let mut v287: R<8>;
	let mut v288: R<8>;
	let mut v289: bool;
	let mut v295: u64;
	let mut v298: u32;
	let mut v301: R<8>;
	let mut v321: R<8>;
	let mut v322: R<8>;
	let mut v302: R<8>;
	let mut v305: R<16>;
	let mut v310: R<8>;
	let mut v311: u32;
	let mut v312: R<8>;
	let mut v313: R<8>;
	let mut v323: R<8>;
	let mut v325: i32;
	let mut v326: R<8>;
	let mut v314: u32;
	let mut v318: u32;
	let mut v333: R<8>;
	let mut v334: R<8>;
	let mut v339: bool;
	let mut v335: R<8>;
	let mut v336: bool;
	let mut v344: u64;
	let mut v345: u32;
	let mut v362: u32;
	let mut v349: R<8>;
	let mut v350: R<8>;
	let mut v353: u32;
	let mut v356: u32;
	let mut v358: R<8>;
	let mut v359: R<8>;
	'b5: {
		v5 = k;
		v6 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(5) as u64);
		v12 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v17 = R([vdupq_n_u32(0); 8]);
		v18 = 0u32;
		v29 = 0i32;
		v31 = (((v11 as u64)) as *const u32).read_unaligned();
		v33 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v12.wrapping_add((((v13 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v12.wrapping_add((((v13.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v12.wrapping_add((((v13.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v65 = iota(cx.lid0);
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v68 = cge_r(v64, splat(v31 as u32));
	v69 = and_r(v5, v68);
	v70 = bic_r(v5, v69);
	v71 = any(&v70);
	if v71 {
		'b16: {
			v76 = ld_u32((0u64.wrapping_add((v6 as u64))) as *const u8, ix_on(v70, v64), 4);
			v77 = mul_r(splat(4u32 as u32), v64);
			v80 = add64(splat64(v10 as u64), mul64(cat_w(v77, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
			if v71 {
				if ((0u32 < v33)) {
					(v83, v84, v85, v86) = (v70, 0u32, splat(v18 as u32), v17);
					'l17: loop {
						v90 = (((base_on(&v83, (v7.wrapping_add((((v84 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
						v92 = ceq_r(splat(v90 as u32), v76);
						v93 = and_r(v83, v92);
						v94 = bsl_r(v93, splat(v84 as u32), v85);
						v95 = orr_r(v86, v93);
						v96 = bic_r(v83, v95);
						v97 = any(&v96);
						if v97 {
							v112 = v84.wrapping_add(1u32);
							if v97 {
								if ((v112 < v33)) {
									(v83, v84, v85, v86) = (v96, v112, v94, v95);
									continue 'l17;
								} else {
									(v99, v100) = (v95, v94);
									break 'b16;
								}
							} else {
								(v99, v100) = (v95, v94);
								break 'b16;
							}
						} else {
							(v99, v100) = (v95, v94);
							break 'b16;
						}
					}
				} else {
					(v99, v100) = (v17, splat(v18 as u32));
					break 'b16;
				}
			} else {
				(v99, v100) = (v17, splat(v18 as u32));
				break 'b16;
			}
		}
		v101 = bic_r(v70, v99);
		{ let i = words8(v77); stj_u32(v70, bsl_r(v101, splat(4294967295u32 as u32), v100), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v105 = mul64(cat_w(v76, R([vdupq_n_u32(0); 8])), splat64(977u64 as u64));
		(v120, v121, v122) = (v70, v105, splat(0u32 as u32));
		'l18: loop {
			'b27: {
				v123 = any(&v120);
				if v123 {
					v130 = ge64(v121, splat64(128u64 as u64));
					v131 = and_r(v120, v130);
					v132 = any(&v131);
					if v132 {
						v136 = bsl_r(v131, add_r(v122, splat(1u32 as u32)), v122);
						if v132 {
							v140 = bsl_w(v131, shr64(v121, (7u64 as u32) % 64), v121);
							(v120, v121, v122) = (v131, v140, v136);
							continue 'l18;
						} else {
							v125 = v136;
							break 'b27;
						}
					} else {
						v125 = v122;
						break 'b27;
					}
				} else {
					v125 = v122;
					break 'b27;
				}
			}
			v126 = add_r(v125, splat(1u32 as u32));
			v127 = mul_r(splat(16u32 as u32), v64);
			(v143, v144, v145) = (v70, v105, v127);
			'l32: loop {
				'b37: {
					v146 = any(&v143);
					if v146 {
						v152 = ge64(v144, splat64(128u64 as u64));
						v153 = and_r(v143, v152);
						v154 = any(&v153);
						if v154 {
							'b42: {
								if ((v9 != 0u64)) {
									v161 = add64(splat64(v9 as u64), cat_w(v145, R([vdupq_n_u32(0); 8])));
									{ let i = words8(v145); stj_u8(v153, and_r(lo::<8, 16>(orr_r(v144, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b42;
								} else {
									break 'b42;
								}
							}
							v168 = bsl_r(v153, add_r(v145, splat(1u32 as u32)), v145);
							if v154 {
								v171 = bsl_w(v153, shr64(v144, (7u64 as u32) % 64), v144);
								(v143, v144, v145) = (v153, v171, v168);
								continue 'l32;
							} else {
								v148 = v168;
								break 'b37;
							}
						} else {
							v148 = v145;
							break 'b37;
						}
					} else {
						v148 = v145;
						break 'b37;
					}
				}
				'b43: {
					v149 = (v9 != 0u64);
					if v149 {
						v175 = add64(splat64(v9 as u64), cat_w(v148, R([vdupq_n_u32(0); 8])));
						{ let i = words8(v148); stj_u8(v70, and_r(lo::<8, 16>(v144), splat(0xff)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b43;
					} else {
						break 'b43;
					}
				}
				'b48: {
					v180 = add_r(v148, splat(1u32 as u32));
					v181 = add_r(v77, splat(1u32 as u32));
					v184 = add64(splat64(v10 as u64), mul64(cat_w(v181, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v185 = mul_r(v126, splat(100u32 as u32));
					{ let i = words8(v181); stj_u32(v70, add_r(v185, sub_r(v180, v127)), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v189 = fla((cx.fp as u64).wrapping_add(6144), 20);
					v190 = fla((cx.fp as u64).wrapping_add(9484), 20);
					{ let i = words8(iota(0)); stj_u32(v70, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v192 = fla((cx.fp as u64).wrapping_add(9488), 20);
					{ let i = words8(iota(0)); stj_u32(v70, v76, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v196 = ceq_r(({ let w0 = words8(v76); let w1 = words8(splat(3u32 as u32)); regs8(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) }), splat(0u32 as u32));
					v197 = and_r(v70, v196);
					v198 = any(&v197);
					if v198 {
						{ let i = words8(iota(0)); stj_u32(v197, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
						v201 = fla((cx.fp as u64).wrapping_add(9472), 20);
						v202 = fla((cx.fp as u64).wrapping_add(12288), 12);
						{ let i = words8(iota(0)); stj_u32(v197, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v204 = fla((cx.fp as u64).wrapping_add(12292), 12);
						{ let i = words8(iota(0)); stj_u32(v197, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12292)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v206 = fla((cx.fp as u64).wrapping_add(12296), 12);
						{ let i = words8(iota(0)); stj_u32(v197, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12296)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v208 = fla((cx.fp as u64).wrapping_add(12800), 12);
						cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(12288), &v197, 12);
						v210 = fla((cx.fp as u64).wrapping_add(10240), 12);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12800), &v197, 12);
						cpy(at((cx.fp as u64).wrapping_add(9472), iota(0), 20), at((cx.fp as u64).wrapping_add(10240), iota(0), 12), &v197, 12);
						v213 = fla((cx.fp as u64).wrapping_add(10752), 20);
						cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(9472), &v197, 20);
						v217 = v197;
						break 'b48;
					} else {
						v217 = v17;
						break 'b48;
					}
				}
				'b51: {
					v218 = bic_r(v70, v217);
					v219 = any(&v218);
					if v219 {
						v221 = fla((cx.fp as u64).wrapping_add(9472), 20);
						v222 = add_r(v76, splat(5u32 as u32));
						v223 = fla((cx.fp as u64).wrapping_add(12288), 12);
						{ let i = words8(iota(0)); stj_u32(v218, v76, |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v225 = fla((cx.fp as u64).wrapping_add(12292), 12);
						{ let i = words8(iota(0)); stj_u32(v218, v222, |j| (((cx.fp as u64).wrapping_add(12292)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v227 = fla((cx.fp as u64).wrapping_add(12296), 12);
						{ let i = words8(iota(0)); stj_u32(v218, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12296)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v229 = fla((cx.fp as u64).wrapping_add(12800), 12);
						cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(12288), &v218, 12);
						v231 = fla((cx.fp as u64).wrapping_add(10240), 12);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12800), &v218, 12);
						cpy(at((cx.fp as u64).wrapping_add(9472), iota(0), 20), at((cx.fp as u64).wrapping_add(10240), iota(0), 12), &v218, 12);
						v234 = fla((cx.fp as u64).wrapping_add(10752), 20);
						cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(9472), &v218, 20);
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v238 = fla((cx.fp as u64).wrapping_add(10752), 20);
					v239 = fla((cx.fp as u64).wrapping_add(6912), 20);
					cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(10752), &v70, 20);
					cpyb((cx.fp as u64).wrapping_add(6144), (cx.fp as u64).wrapping_add(6912), &v70, 20);
					v242 = add_r(v77, splat(2u32 as u32));
					v245 = add64(splat64(v10 as u64), mul64(cat_w(v242, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v246 = fla((cx.fp as u64).wrapping_add(6156), 20);
					v247 = ld_u32(((cx.fp as u64).wrapping_add(6156)) as *const u8, iota(0), 20);
					v248 = fla((cx.fp as u64).wrapping_add(6148), 20);
					v249 = ld_u32(((cx.fp as u64).wrapping_add(6148)) as *const u8, iota(0), 20);
					v250 = ld_u32(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 20);
					v253 = add_r(v247, mul_r(splat(2u32 as u32), sub_r(v249, v250)));
					v254 = fla((cx.fp as u64).wrapping_add(6152), 20);
					v255 = ld_u32(((cx.fp as u64).wrapping_add(6152)) as *const u8, iota(0), 20);
					v257 = add_r(v253, mul_r(splat(16u32 as u32), v255));
					v258 = fla((cx.fp as u64).wrapping_add(6160), 20);
					v259 = ld_u32(((cx.fp as u64).wrapping_add(6160)) as *const u8, iota(0), 20);
					{ let i = words8(v242); stj_u32(v70, add_r(v257, mul_r(splat(64u32 as u32), v259)), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v265 = add_r(mul_r(splat(16u32 as u32), sub_r(v64, v65)), splat(10u32 as u32));
					if v149 {
						v268 = bsl_r(v70, ceq_r(v65, splat(0u32 as u32)), splat(if v149 { u32::MAX } else { 0 }));
						v271 = v268;
						break 'b54;
					} else {
						v271 = splat(if v149 { u32::MAX } else { 0 });
						break 'b54;
					}
				}
				'b57: {
					v272 = v271;
					v273 = and_r(v70, v272);
					v274 = any(&v273);
					if v274 {
						{ let i = words8(v265); stj_u8(v273, splat(7u8 as u32), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v279 = add_r(v265, splat(1u32 as u32));
						v281 = add64(splat64(v9 as u64), cat_w(v279, R([vdupq_n_u32(0); 8])));
						{ let i = words8(v279); stj_u8(v273, and_r(v76, splat(0xff)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b62: {
					v287 = ceq_r(v65, splat(0u32 as u32));
					v288 = and_r(v70, v287);
					v289 = any(&v288);
					if v289 {
						'b65: {
							v295 = v8.wrapping_add((((2u32.wrapping_mul(v33).wrapping_mul(v66) as u64)).wrapping_mul(4u64)));
							v298 = 5u32.wrapping_mul(v66).wrapping_add(3u32).checked_rem(v33).unwrap_or(0);
							if v289 {
								if ((0u32 < v33)) {
									(v310, v311, v312, v313) = (v288, 0u32, splat(v29 as u32), v17);
									'l66: loop {
										'b69: {
											v314 = 2u32.wrapping_mul(v311);
											v318 = (((base_on(&v310, (v295.wrapping_add((((v314 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
											if ((v318 != v298)) {
												(v333, v334) = (v313, v312);
												break 'b69;
											} else {
												v339 = any(&v310);
												if v339 {
													v344 = v295.wrapping_add((((v314.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
													v345 = (((v344 as u64)) as *const u32).read_unaligned();
													if ((v345 == 0u32)) {
														v349 = bsl_r(v310, splat((-1i64 as i32) as u32), v312);
														v350 = orr_r(v313, v310);
														(v333, v334) = (v350, v349);
														break 'b69;
													} else {
														if v339 {
															v353 = (((v344 as u64)) as *const u32).read_unaligned();
															(((v344 as u64)) as *mut u32).write_unaligned(v353.wrapping_sub(1u32));
															v356 = (((v344 as u64)) as *const u32).read_unaligned();
															v358 = bsl_r(v310, splat(((v356 as i32)) as u32), v312);
															v359 = orr_r(v313, v310);
															(v333, v334) = (v359, v358);
															break 'b69;
														} else {
															(v333, v334) = (v313, v312);
															break 'b69;
														}
													}
												} else {
													(v333, v334) = (v313, v312);
													break 'b69;
												}
											}
										}
										v335 = bic_r(v310, v333);
										v336 = any(&v335);
										if v336 {
											v362 = v311.wrapping_add(1u32);
											if v336 {
												if ((v362 < v33)) {
													(v310, v311, v312, v313) = (v335, v362, v334, v333);
													continue 'l66;
												} else {
													(v321, v322) = (v333, v334);
													break 'b65;
												}
											} else {
												(v321, v322) = (v333, v334);
												break 'b65;
											}
										} else {
											(v321, v322) = (v333, v334);
											break 'b65;
										}
									}
								} else {
									(v321, v322) = (v17, splat(v29 as u32));
									break 'b65;
								}
							} else {
								(v321, v322) = (v17, splat(v29 as u32));
								break 'b65;
							}
						}
						v323 = bic_r(v288, v321);
						v325 = (words8(bsl_r(v323, splat((-1i64 as i32) as u32), v322))[first(&v288) & 31] as i32);
						v326 = bsl_r(v288, splat(v325 as u32), splat((-2i64 as i32) as u32));
						v301 = v326;
						break 'b62;
					} else {
						v301 = splat((-2i64 as i32) as u32);
						break 'b62;
					}
				}
				v302 = add_r(v77, splat(3u32 as u32));
				v305 = add64(splat64(v10 as u64), mul64(cat_w(v302, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
				{ let i = words8(v302); stj_u32(v70, add_r(v301, splat(4u32 as u32)), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				return;
			}
		}
	} else {
		return;
	}
}

/// `exits_lanes`'s chunk of every lane.
unsafe fn b0_exits_lanes_f(cx: Cx) {
	let mut v5: R<8>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v17: R<8>;
	let mut v18: u32;
	let mut v29: i32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: u32;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: bool;
	let mut v54: u32;
	let mut v59: u32;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v79: R<16>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v82: R<8>;
	let mut v83: u32;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v100: R<8>;
	let mut v104: R<16>;
	let mut v119: R<8>;
	let mut v120: R<16>;
	let mut v121: R<8>;
	let mut v89: u32;
	let mut v91: R<8>;
	let mut v92: R<8>;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: bool;
	let mut v122: bool;
	let mut v111: u32;
	let mut v129: R<8>;
	let mut v130: R<8>;
	let mut v131: bool;
	let mut v124: R<8>;
	let mut v135: R<8>;
	let mut v125: R<8>;
	let mut v126: R<8>;
	let mut v142: R<8>;
	let mut v143: R<16>;
	let mut v144: R<8>;
	let mut v139: R<16>;
	let mut v145: bool;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: bool;
	let mut v147: R<8>;
	let mut v148: bool;
	let mut v160: R<16>;
	let mut v174: R<16>;
	let mut v167: R<8>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v183: R<16>;
	let mut v184: R<8>;
	let mut v188: R<16>;
	let mut v189: R<16>;
	let mut v191: R<16>;
	let mut v195: R<8>;
	let mut v196: R<8>;
	let mut v197: bool;
	let mut v170: R<16>;
	let mut v200: R<16>;
	let mut v201: R<16>;
	let mut v203: R<16>;
	let mut v205: R<16>;
	let mut v207: R<16>;
	let mut v209: R<16>;
	let mut v212: R<16>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: bool;
	let mut v220: R<16>;
	let mut v221: R<8>;
	let mut v222: R<16>;
	let mut v224: R<16>;
	let mut v226: R<16>;
	let mut v228: R<16>;
	let mut v230: R<16>;
	let mut v233: R<16>;
	let mut v237: R<16>;
	let mut v238: R<16>;
	let mut v241: R<8>;
	let mut v244: R<16>;
	let mut v245: R<16>;
	let mut v246: R<8>;
	let mut v247: R<16>;
	let mut v248: R<8>;
	let mut v249: R<8>;
	let mut v252: R<8>;
	let mut v253: R<16>;
	let mut v254: R<8>;
	let mut v256: R<8>;
	let mut v257: R<16>;
	let mut v258: R<8>;
	let mut v264: R<8>;
	let mut v267: R<8>;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: bool;
	let mut v278: R<8>;
	let mut v280: R<16>;
	let mut v286: R<8>;
	let mut v287: R<8>;
	let mut v288: bool;
	let mut v294: u64;
	let mut v297: u32;
	let mut v300: R<8>;
	let mut v320: R<8>;
	let mut v321: R<8>;
	let mut v301: R<8>;
	let mut v304: R<16>;
	let mut v309: R<8>;
	let mut v310: u32;
	let mut v311: R<8>;
	let mut v312: R<8>;
	let mut v322: R<8>;
	let mut v324: i32;
	let mut v325: R<8>;
	let mut v313: u32;
	let mut v317: u32;
	let mut v332: R<8>;
	let mut v333: R<8>;
	let mut v338: bool;
	let mut v334: R<8>;
	let mut v335: bool;
	let mut v343: u64;
	let mut v344: u32;
	let mut v361: u32;
	let mut v348: R<8>;
	let mut v349: R<8>;
	let mut v352: u32;
	let mut v355: u32;
	let mut v357: R<8>;
	let mut v358: R<8>;
	'b5: {
		v5 = R([vdupq_n_u32(u32::MAX); 8]);
		v6 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(5) as u64);
		v12 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v17 = R([vdupq_n_u32(0); 8]);
		v18 = 0u32;
		v29 = 0i32;
		v31 = (((v11 as u64)) as *const u32).read_unaligned();
		v33 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v12.wrapping_add((((v13 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v12.wrapping_add((((v13.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v12.wrapping_add((((v13.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v65 = iota(cx.lid0);
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v68 = cge_r(v64, splat(v31 as u32));
	v69 = bic_r(v5, v68);
	v70 = any(&v69);
	if v70 {
		'b16: {
			v75 = ld_u32((0u64.wrapping_add((v6 as u64))) as *const u8, ix_on(v69, v64), 4);
			v76 = mul_r(splat(4u32 as u32), v64);
			v79 = add64(splat64(v10 as u64), mul64(cat_w(v76, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
			if v70 {
				if ((0u32 < v33)) {
					(v82, v83, v84, v85) = (v69, 0u32, splat(v18 as u32), v17);
					'l17: loop {
						v89 = (((base_on(&v82, (v7.wrapping_add((((v83 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
						v91 = ceq_r(splat(v89 as u32), v75);
						v92 = and_r(v82, v91);
						v93 = bsl_r(v92, splat(v83 as u32), v84);
						v94 = orr_r(v85, v92);
						v95 = bic_r(v82, v94);
						v96 = any(&v95);
						if v96 {
							v111 = v83.wrapping_add(1u32);
							if v96 {
								if ((v111 < v33)) {
									(v82, v83, v84, v85) = (v95, v111, v93, v94);
									continue 'l17;
								} else {
									(v98, v99) = (v94, v93);
									break 'b16;
								}
							} else {
								(v98, v99) = (v94, v93);
								break 'b16;
							}
						} else {
							(v98, v99) = (v94, v93);
							break 'b16;
						}
					}
				} else {
					(v98, v99) = (v17, splat(v18 as u32));
					break 'b16;
				}
			} else {
				(v98, v99) = (v17, splat(v18 as u32));
				break 'b16;
			}
		}
		v100 = bic_r(v69, v98);
		{ let i = words8(v76); stj_u32(v69, bsl_r(v100, splat(4294967295u32 as u32), v99), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v104 = mul64(cat_w(v75, R([vdupq_n_u32(0); 8])), splat64(977u64 as u64));
		(v119, v120, v121) = (v69, v104, splat(0u32 as u32));
		'l18: loop {
			'b27: {
				v122 = any(&v119);
				if v122 {
					v129 = ge64(v120, splat64(128u64 as u64));
					v130 = and_r(v119, v129);
					v131 = any(&v130);
					if v131 {
						v135 = bsl_r(v130, add_r(v121, splat(1u32 as u32)), v121);
						if v131 {
							v139 = bsl_w(v130, shr64(v120, (7u64 as u32) % 64), v120);
							(v119, v120, v121) = (v130, v139, v135);
							continue 'l18;
						} else {
							v124 = v135;
							break 'b27;
						}
					} else {
						v124 = v121;
						break 'b27;
					}
				} else {
					v124 = v121;
					break 'b27;
				}
			}
			v125 = add_r(v124, splat(1u32 as u32));
			v126 = mul_r(splat(16u32 as u32), v64);
			(v142, v143, v144) = (v69, v104, v126);
			'l32: loop {
				'b37: {
					v145 = any(&v142);
					if v145 {
						v151 = ge64(v143, splat64(128u64 as u64));
						v152 = and_r(v142, v151);
						v153 = any(&v152);
						if v153 {
							'b42: {
								if ((v9 != 0u64)) {
									v160 = add64(splat64(v9 as u64), cat_w(v144, R([vdupq_n_u32(0); 8])));
									{ let i = words8(v144); stj_u8(v152, and_r(lo::<8, 16>(orr_r(v143, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b42;
								} else {
									break 'b42;
								}
							}
							v167 = bsl_r(v152, add_r(v144, splat(1u32 as u32)), v144);
							if v153 {
								v170 = bsl_w(v152, shr64(v143, (7u64 as u32) % 64), v143);
								(v142, v143, v144) = (v152, v170, v167);
								continue 'l32;
							} else {
								v147 = v167;
								break 'b37;
							}
						} else {
							v147 = v144;
							break 'b37;
						}
					} else {
						v147 = v144;
						break 'b37;
					}
				}
				'b43: {
					v148 = (v9 != 0u64);
					if v148 {
						v174 = add64(splat64(v9 as u64), cat_w(v147, R([vdupq_n_u32(0); 8])));
						{ let i = words8(v147); stj_u8(v69, and_r(lo::<8, 16>(v143), splat(0xff)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b43;
					} else {
						break 'b43;
					}
				}
				'b48: {
					v179 = add_r(v147, splat(1u32 as u32));
					v180 = add_r(v76, splat(1u32 as u32));
					v183 = add64(splat64(v10 as u64), mul64(cat_w(v180, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v184 = mul_r(v125, splat(100u32 as u32));
					{ let i = words8(v180); stj_u32(v69, add_r(v184, sub_r(v179, v126)), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v188 = fla((cx.fp as u64).wrapping_add(6144), 20);
					v189 = fla((cx.fp as u64).wrapping_add(9484), 20);
					{ let i = words8(iota(0)); stj_u32(v69, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v191 = fla((cx.fp as u64).wrapping_add(9488), 20);
					{ let i = words8(iota(0)); stj_u32(v69, v75, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v195 = ceq_r(({ let w0 = words8(v75); let w1 = words8(splat(3u32 as u32)); regs8(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) }), splat(0u32 as u32));
					v196 = and_r(v69, v195);
					v197 = any(&v196);
					if v197 {
						{ let i = words8(iota(0)); stj_u32(v196, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
						v200 = fla((cx.fp as u64).wrapping_add(9472), 20);
						v201 = fla((cx.fp as u64).wrapping_add(12288), 12);
						{ let i = words8(iota(0)); stj_u32(v196, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v203 = fla((cx.fp as u64).wrapping_add(12292), 12);
						{ let i = words8(iota(0)); stj_u32(v196, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12292)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v205 = fla((cx.fp as u64).wrapping_add(12296), 12);
						{ let i = words8(iota(0)); stj_u32(v196, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12296)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v207 = fla((cx.fp as u64).wrapping_add(12800), 12);
						cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(12288), &v196, 12);
						v209 = fla((cx.fp as u64).wrapping_add(10240), 12);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12800), &v196, 12);
						cpy(at((cx.fp as u64).wrapping_add(9472), iota(0), 20), at((cx.fp as u64).wrapping_add(10240), iota(0), 12), &v196, 12);
						v212 = fla((cx.fp as u64).wrapping_add(10752), 20);
						cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(9472), &v196, 20);
						v216 = v196;
						break 'b48;
					} else {
						v216 = v17;
						break 'b48;
					}
				}
				'b51: {
					v217 = bic_r(v69, v216);
					v218 = any(&v217);
					if v218 {
						v220 = fla((cx.fp as u64).wrapping_add(9472), 20);
						v221 = add_r(v75, splat(5u32 as u32));
						v222 = fla((cx.fp as u64).wrapping_add(12288), 12);
						{ let i = words8(iota(0)); stj_u32(v217, v75, |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v224 = fla((cx.fp as u64).wrapping_add(12292), 12);
						{ let i = words8(iota(0)); stj_u32(v217, v221, |j| (((cx.fp as u64).wrapping_add(12292)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v226 = fla((cx.fp as u64).wrapping_add(12296), 12);
						{ let i = words8(iota(0)); stj_u32(v217, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12296)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v228 = fla((cx.fp as u64).wrapping_add(12800), 12);
						cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(12288), &v217, 12);
						v230 = fla((cx.fp as u64).wrapping_add(10240), 12);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12800), &v217, 12);
						cpy(at((cx.fp as u64).wrapping_add(9472), iota(0), 20), at((cx.fp as u64).wrapping_add(10240), iota(0), 12), &v217, 12);
						v233 = fla((cx.fp as u64).wrapping_add(10752), 20);
						cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(9472), &v217, 20);
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v237 = fla((cx.fp as u64).wrapping_add(10752), 20);
					v238 = fla((cx.fp as u64).wrapping_add(6912), 20);
					cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(10752), &v69, 20);
					cpyb((cx.fp as u64).wrapping_add(6144), (cx.fp as u64).wrapping_add(6912), &v69, 20);
					v241 = add_r(v76, splat(2u32 as u32));
					v244 = add64(splat64(v10 as u64), mul64(cat_w(v241, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v245 = fla((cx.fp as u64).wrapping_add(6156), 20);
					v246 = ld_u32(((cx.fp as u64).wrapping_add(6156)) as *const u8, iota(0), 20);
					v247 = fla((cx.fp as u64).wrapping_add(6148), 20);
					v248 = ld_u32(((cx.fp as u64).wrapping_add(6148)) as *const u8, iota(0), 20);
					v249 = ld_u32(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 20);
					v252 = add_r(v246, mul_r(splat(2u32 as u32), sub_r(v248, v249)));
					v253 = fla((cx.fp as u64).wrapping_add(6152), 20);
					v254 = ld_u32(((cx.fp as u64).wrapping_add(6152)) as *const u8, iota(0), 20);
					v256 = add_r(v252, mul_r(splat(16u32 as u32), v254));
					v257 = fla((cx.fp as u64).wrapping_add(6160), 20);
					v258 = ld_u32(((cx.fp as u64).wrapping_add(6160)) as *const u8, iota(0), 20);
					{ let i = words8(v241); stj_u32(v69, add_r(v256, mul_r(splat(64u32 as u32), v258)), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v264 = add_r(mul_r(splat(16u32 as u32), sub_r(v64, v65)), splat(10u32 as u32));
					if v148 {
						v267 = bsl_r(v69, ceq_r(v65, splat(0u32 as u32)), splat(if v148 { u32::MAX } else { 0 }));
						v270 = v267;
						break 'b54;
					} else {
						v270 = splat(if v148 { u32::MAX } else { 0 });
						break 'b54;
					}
				}
				'b57: {
					v271 = v270;
					v272 = and_r(v69, v271);
					v273 = any(&v272);
					if v273 {
						{ let i = words8(v264); stj_u8(v272, splat(7u8 as u32), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v278 = add_r(v264, splat(1u32 as u32));
						v280 = add64(splat64(v9 as u64), cat_w(v278, R([vdupq_n_u32(0); 8])));
						{ let i = words8(v278); stj_u8(v272, and_r(v75, splat(0xff)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b62: {
					v286 = ceq_r(v65, splat(0u32 as u32));
					v287 = and_r(v69, v286);
					v288 = any(&v287);
					if v288 {
						'b65: {
							v294 = v8.wrapping_add((((2u32.wrapping_mul(v33).wrapping_mul(v66) as u64)).wrapping_mul(4u64)));
							v297 = 5u32.wrapping_mul(v66).wrapping_add(3u32).checked_rem(v33).unwrap_or(0);
							if v288 {
								if ((0u32 < v33)) {
									(v309, v310, v311, v312) = (v287, 0u32, splat(v29 as u32), v17);
									'l66: loop {
										'b69: {
											v313 = 2u32.wrapping_mul(v310);
											v317 = (((base_on(&v309, (v294.wrapping_add((((v313 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
											if ((v317 != v297)) {
												(v332, v333) = (v312, v311);
												break 'b69;
											} else {
												v338 = any(&v309);
												if v338 {
													v343 = v294.wrapping_add((((v313.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
													v344 = (((v343 as u64)) as *const u32).read_unaligned();
													if ((v344 == 0u32)) {
														v348 = bsl_r(v309, splat((-1i64 as i32) as u32), v311);
														v349 = orr_r(v312, v309);
														(v332, v333) = (v349, v348);
														break 'b69;
													} else {
														if v338 {
															v352 = (((v343 as u64)) as *const u32).read_unaligned();
															(((v343 as u64)) as *mut u32).write_unaligned(v352.wrapping_sub(1u32));
															v355 = (((v343 as u64)) as *const u32).read_unaligned();
															v357 = bsl_r(v309, splat(((v355 as i32)) as u32), v311);
															v358 = orr_r(v312, v309);
															(v332, v333) = (v358, v357);
															break 'b69;
														} else {
															(v332, v333) = (v312, v311);
															break 'b69;
														}
													}
												} else {
													(v332, v333) = (v312, v311);
													break 'b69;
												}
											}
										}
										v334 = bic_r(v309, v332);
										v335 = any(&v334);
										if v335 {
											v361 = v310.wrapping_add(1u32);
											if v335 {
												if ((v361 < v33)) {
													(v309, v310, v311, v312) = (v334, v361, v333, v332);
													continue 'l66;
												} else {
													(v320, v321) = (v332, v333);
													break 'b65;
												}
											} else {
												(v320, v321) = (v332, v333);
												break 'b65;
											}
										} else {
											(v320, v321) = (v332, v333);
											break 'b65;
										}
									}
								} else {
									(v320, v321) = (v17, splat(v29 as u32));
									break 'b65;
								}
							} else {
								(v320, v321) = (v17, splat(v29 as u32));
								break 'b65;
							}
						}
						v322 = bic_r(v287, v320);
						v324 = (words8(bsl_r(v322, splat((-1i64 as i32) as u32), v321))[first(&v287) & 31] as i32);
						v325 = bsl_r(v287, splat(v324 as u32), splat((-2i64 as i32) as u32));
						v300 = v325;
						break 'b62;
					} else {
						v300 = splat((-2i64 as i32) as u32);
						break 'b62;
					}
				}
				v301 = add_r(v76, splat(3u32 as u32));
				v304 = add64(splat64(v10 as u64), mul64(cat_w(v301, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
				{ let i = words8(v301); stj_u32(v69, add_r(v300, splat(4u32 as u32)), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
