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
	let mut v101: R<8>;
	let mut v102: R<8>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v103: R<8>;
	let mut v107: R<16>;
	let mut v124: R<8>;
	let mut v125: R<16>;
	let mut v126: R<8>;
	let mut v87: u32;
	let mut v91: u32;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: u32;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: bool;
	let mut v127: bool;
	let mut v115: R<8>;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v136: bool;
	let mut v129: R<8>;
	let mut v118: u32;
	let mut v140: R<8>;
	let mut v130: R<8>;
	let mut v131: R<8>;
	let mut v147: R<8>;
	let mut v148: R<16>;
	let mut v149: R<8>;
	let mut v144: R<16>;
	let mut v150: bool;
	let mut v156: R<8>;
	let mut v157: R<8>;
	let mut v158: bool;
	let mut v152: R<8>;
	let mut v153: bool;
	let mut v165: R<16>;
	let mut v179: R<16>;
	let mut v172: R<8>;
	let mut v184: R<8>;
	let mut v185: R<8>;
	let mut v188: R<16>;
	let mut v189: R<8>;
	let mut v193: R<16>;
	let mut v194: R<16>;
	let mut v196: R<16>;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v202: bool;
	let mut v175: R<16>;
	let mut v205: R<16>;
	let mut v206: R<16>;
	let mut v208: R<16>;
	let mut v210: R<16>;
	let mut v212: R<16>;
	let mut v214: R<16>;
	let mut v217: R<16>;
	let mut v221: R<8>;
	let mut v222: R<8>;
	let mut v223: bool;
	let mut v225: R<16>;
	let mut v226: R<8>;
	let mut v227: R<16>;
	let mut v229: R<16>;
	let mut v231: R<16>;
	let mut v233: R<16>;
	let mut v235: R<16>;
	let mut v238: R<16>;
	let mut v242: R<16>;
	let mut v243: R<16>;
	let mut v246: R<8>;
	let mut v249: R<16>;
	let mut v250: R<16>;
	let mut v251: R<8>;
	let mut v252: R<16>;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v257: R<8>;
	let mut v258: R<16>;
	let mut v259: R<8>;
	let mut v261: R<8>;
	let mut v262: R<16>;
	let mut v263: R<8>;
	let mut v269: R<8>;
	let mut v272: R<8>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: bool;
	let mut v283: R<8>;
	let mut v285: R<16>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: bool;
	let mut v299: u64;
	let mut v302: u32;
	let mut v305: R<8>;
	let mut v326: R<8>;
	let mut v327: R<8>;
	let mut v306: R<8>;
	let mut v309: R<16>;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v316: R<8>;
	let mut v317: R<8>;
	let mut v328: R<8>;
	let mut v330: i32;
	let mut v331: R<8>;
	let mut v318: u32;
	let mut v319: u32;
	let mut v323: u32;
	let mut v338: R<8>;
	let mut v339: R<8>;
	let mut v344: bool;
	let mut v340: R<8>;
	let mut v341: bool;
	let mut v349: u64;
	let mut v350: u32;
	let mut v368: R<8>;
	let mut v354: R<8>;
	let mut v355: R<8>;
	let mut v371: u32;
	let mut v358: u32;
	let mut v361: u32;
	let mut v363: R<8>;
	let mut v364: R<8>;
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
					(v83, v84, v85, v86) = (v70, splat(0u32 as u32), splat(v18 as u32), v17);
					'l17: loop {
						v87 = (words8(v84)[first(&v83) & 31] as u32);
						v91 = (((base_on(&v83, (v7.wrapping_add((((v87 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
						v93 = ceq_r(splat(v91 as u32), v76);
						v94 = and_r(v83, v93);
						v95 = (words8(v84)[first(&v94) & 31] as u32);
						v96 = bsl_r(v94, splat(v95 as u32), v85);
						v97 = orr_r(v86, v94);
						v98 = bic_r(v83, v97);
						v99 = any(&v98);
						if v99 {
							v115 = bsl_r(v98, add_r(v84, splat(1u32 as u32)), v84);
							if v99 {
								v118 = (words8(v115)[first(&v98) & 31] as u32);
								if ((v118 < v33)) {
									(v83, v84, v85, v86) = (v98, v115, v96, v97);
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
					(v101, v102) = (v17, splat(v18 as u32));
					break 'b16;
				}
			} else {
				(v101, v102) = (v17, splat(v18 as u32));
				break 'b16;
			}
		}
		v103 = bic_r(v70, v101);
		{ let i = words8(v77); stj_u32(v70, bsl_r(v103, splat(4294967295u32 as u32), v102), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v107 = mul64(cat_w(v76, R([vdupq_n_u32(0); 8])), splat64(977u64 as u64));
		(v124, v125, v126) = (v70, v107, splat(0u32 as u32));
		'l18: loop {
			'b27: {
				v127 = any(&v124);
				if v127 {
					v134 = ge64(v125, splat64(128u64 as u64));
					v135 = and_r(v124, v134);
					v136 = any(&v135);
					if v136 {
						v140 = bsl_r(v135, add_r(v126, splat(1u32 as u32)), v126);
						if v136 {
							v144 = bsl_w(v135, shr64(v125, (7u64 as u32) % 64), v125);
							(v124, v125, v126) = (v135, v144, v140);
							continue 'l18;
						} else {
							v129 = v140;
							break 'b27;
						}
					} else {
						v129 = v126;
						break 'b27;
					}
				} else {
					v129 = v126;
					break 'b27;
				}
			}
			v130 = add_r(v129, splat(1u32 as u32));
			v131 = mul_r(splat(16u32 as u32), v64);
			(v147, v148, v149) = (v70, v107, v131);
			'l32: loop {
				'b37: {
					v150 = any(&v147);
					if v150 {
						v156 = ge64(v148, splat64(128u64 as u64));
						v157 = and_r(v147, v156);
						v158 = any(&v157);
						if v158 {
							'b42: {
								if ((v9 != 0u64)) {
									v165 = add64(splat64(v9 as u64), cat_w(v149, R([vdupq_n_u32(0); 8])));
									{ let i = words8(v149); stj_u8(v157, and_r(lo::<8, 16>(orr_r(v148, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b42;
								} else {
									break 'b42;
								}
							}
							v172 = bsl_r(v157, add_r(v149, splat(1u32 as u32)), v149);
							if v158 {
								v175 = bsl_w(v157, shr64(v148, (7u64 as u32) % 64), v148);
								(v147, v148, v149) = (v157, v175, v172);
								continue 'l32;
							} else {
								v152 = v172;
								break 'b37;
							}
						} else {
							v152 = v149;
							break 'b37;
						}
					} else {
						v152 = v149;
						break 'b37;
					}
				}
				'b43: {
					v153 = (v9 != 0u64);
					if v153 {
						v179 = add64(splat64(v9 as u64), cat_w(v152, R([vdupq_n_u32(0); 8])));
						{ let i = words8(v152); stj_u8(v70, and_r(lo::<8, 16>(v148), splat(0xff)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b43;
					} else {
						break 'b43;
					}
				}
				'b48: {
					v184 = add_r(v152, splat(1u32 as u32));
					v185 = add_r(v77, splat(1u32 as u32));
					v188 = add64(splat64(v10 as u64), mul64(cat_w(v185, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v189 = mul_r(v130, splat(100u32 as u32));
					{ let i = words8(v185); stj_u32(v70, add_r(v189, sub_r(v184, v131)), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v193 = fla((cx.fp as u64).wrapping_add(6144), 20);
					v194 = fla((cx.fp as u64).wrapping_add(9484), 20);
					{ let i = words8(iota(0)); stj_u32(v70, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v196 = fla((cx.fp as u64).wrapping_add(9488), 20);
					{ let i = words8(iota(0)); stj_u32(v70, v76, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v200 = ceq_r(({ let w0 = words8(v76); let w1 = words8(splat(3u32 as u32)); regs8(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) }), splat(0u32 as u32));
					v201 = and_r(v70, v200);
					v202 = any(&v201);
					if v202 {
						{ let i = words8(iota(0)); stj_u32(v201, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
						v205 = fla((cx.fp as u64).wrapping_add(9472), 20);
						v206 = fla((cx.fp as u64).wrapping_add(12288), 12);
						{ let i = words8(iota(0)); stj_u32(v201, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v208 = fla((cx.fp as u64).wrapping_add(12292), 12);
						{ let i = words8(iota(0)); stj_u32(v201, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12292)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v210 = fla((cx.fp as u64).wrapping_add(12296), 12);
						{ let i = words8(iota(0)); stj_u32(v201, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12296)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v212 = fla((cx.fp as u64).wrapping_add(12800), 12);
						cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(12288), &v201, 12);
						v214 = fla((cx.fp as u64).wrapping_add(10240), 12);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12800), &v201, 12);
						cpy(at((cx.fp as u64).wrapping_add(9472), iota(0), 20), at((cx.fp as u64).wrapping_add(10240), iota(0), 12), &v201, 12);
						v217 = fla((cx.fp as u64).wrapping_add(10752), 20);
						cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(9472), &v201, 20);
						v221 = v201;
						break 'b48;
					} else {
						v221 = v17;
						break 'b48;
					}
				}
				'b51: {
					v222 = bic_r(v70, v221);
					v223 = any(&v222);
					if v223 {
						v225 = fla((cx.fp as u64).wrapping_add(9472), 20);
						v226 = add_r(v76, splat(5u32 as u32));
						v227 = fla((cx.fp as u64).wrapping_add(12288), 12);
						{ let i = words8(iota(0)); stj_u32(v222, v76, |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v229 = fla((cx.fp as u64).wrapping_add(12292), 12);
						{ let i = words8(iota(0)); stj_u32(v222, v226, |j| (((cx.fp as u64).wrapping_add(12292)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v231 = fla((cx.fp as u64).wrapping_add(12296), 12);
						{ let i = words8(iota(0)); stj_u32(v222, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12296)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v233 = fla((cx.fp as u64).wrapping_add(12800), 12);
						cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(12288), &v222, 12);
						v235 = fla((cx.fp as u64).wrapping_add(10240), 12);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12800), &v222, 12);
						cpy(at((cx.fp as u64).wrapping_add(9472), iota(0), 20), at((cx.fp as u64).wrapping_add(10240), iota(0), 12), &v222, 12);
						v238 = fla((cx.fp as u64).wrapping_add(10752), 20);
						cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(9472), &v222, 20);
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v242 = fla((cx.fp as u64).wrapping_add(10752), 20);
					v243 = fla((cx.fp as u64).wrapping_add(6912), 20);
					cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(10752), &v70, 20);
					cpyb((cx.fp as u64).wrapping_add(6144), (cx.fp as u64).wrapping_add(6912), &v70, 20);
					v246 = add_r(v77, splat(2u32 as u32));
					v249 = add64(splat64(v10 as u64), mul64(cat_w(v246, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v250 = fla((cx.fp as u64).wrapping_add(6156), 20);
					v251 = ld_u32(((cx.fp as u64).wrapping_add(6156)) as *const u8, iota(0), 20);
					v252 = fla((cx.fp as u64).wrapping_add(6148), 20);
					v253 = ld_u32(((cx.fp as u64).wrapping_add(6148)) as *const u8, iota(0), 20);
					v254 = ld_u32(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 20);
					v257 = add_r(v251, mul_r(splat(2u32 as u32), sub_r(v253, v254)));
					v258 = fla((cx.fp as u64).wrapping_add(6152), 20);
					v259 = ld_u32(((cx.fp as u64).wrapping_add(6152)) as *const u8, iota(0), 20);
					v261 = add_r(v257, mul_r(splat(16u32 as u32), v259));
					v262 = fla((cx.fp as u64).wrapping_add(6160), 20);
					v263 = ld_u32(((cx.fp as u64).wrapping_add(6160)) as *const u8, iota(0), 20);
					{ let i = words8(v246); stj_u32(v70, add_r(v261, mul_r(splat(64u32 as u32), v263)), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v269 = add_r(mul_r(splat(16u32 as u32), sub_r(v64, v65)), splat(10u32 as u32));
					if v153 {
						v272 = bsl_r(v70, ceq_r(v65, splat(0u32 as u32)), splat(if v153 { u32::MAX } else { 0 }));
						v275 = v272;
						break 'b54;
					} else {
						v275 = splat(if v153 { u32::MAX } else { 0 });
						break 'b54;
					}
				}
				'b57: {
					v276 = v275;
					v277 = and_r(v70, v276);
					v278 = any(&v277);
					if v278 {
						{ let i = words8(v269); stj_u8(v277, splat(7u8 as u32), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v283 = add_r(v269, splat(1u32 as u32));
						v285 = add64(splat64(v9 as u64), cat_w(v283, R([vdupq_n_u32(0); 8])));
						{ let i = words8(v283); stj_u8(v277, and_r(v76, splat(0xff)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b62: {
					v291 = ceq_r(v65, splat(0u32 as u32));
					v292 = and_r(v70, v291);
					v293 = any(&v292);
					if v293 {
						'b65: {
							v299 = v8.wrapping_add((((2u32.wrapping_mul(v33).wrapping_mul(v66) as u64)).wrapping_mul(4u64)));
							v302 = 5u32.wrapping_mul(v66).wrapping_add(3u32).checked_rem(v33).unwrap_or(0);
							if v293 {
								if ((0u32 < v33)) {
									(v314, v315, v316, v317) = (v292, splat(0u32 as u32), splat(v29 as u32), v17);
									'l66: loop {
										'b69: {
											v318 = (words8(v315)[first(&v314) & 31] as u32);
											v319 = 2u32.wrapping_mul(v318);
											v323 = (((base_on(&v314, (v299.wrapping_add((((v319 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
											if ((v323 != v302)) {
												(v338, v339) = (v317, v316);
												break 'b69;
											} else {
												v344 = any(&v314);
												if v344 {
													v349 = v299.wrapping_add((((v319.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
													v350 = (((v349 as u64)) as *const u32).read_unaligned();
													if ((v350 == 0u32)) {
														v354 = bsl_r(v314, splat((-1i64 as i32) as u32), v316);
														v355 = orr_r(v317, v314);
														(v338, v339) = (v355, v354);
														break 'b69;
													} else {
														if v344 {
															v358 = (((v349 as u64)) as *const u32).read_unaligned();
															(((v349 as u64)) as *mut u32).write_unaligned(v358.wrapping_sub(1u32));
															v361 = (((v349 as u64)) as *const u32).read_unaligned();
															v363 = bsl_r(v314, splat(((v361 as i32)) as u32), v316);
															v364 = orr_r(v317, v314);
															(v338, v339) = (v364, v363);
															break 'b69;
														} else {
															(v338, v339) = (v317, v316);
															break 'b69;
														}
													}
												} else {
													(v338, v339) = (v317, v316);
													break 'b69;
												}
											}
										}
										v340 = bic_r(v314, v338);
										v341 = any(&v340);
										if v341 {
											v368 = bsl_r(v340, add_r(v315, splat(1u32 as u32)), v315);
											if v341 {
												v371 = (words8(v368)[first(&v340) & 31] as u32);
												if ((v371 < v33)) {
													(v314, v315, v316, v317) = (v340, v368, v339, v338);
													continue 'l66;
												} else {
													(v326, v327) = (v338, v339);
													break 'b65;
												}
											} else {
												(v326, v327) = (v338, v339);
												break 'b65;
											}
										} else {
											(v326, v327) = (v338, v339);
											break 'b65;
										}
									}
								} else {
									(v326, v327) = (v17, splat(v29 as u32));
									break 'b65;
								}
							} else {
								(v326, v327) = (v17, splat(v29 as u32));
								break 'b65;
							}
						}
						v328 = bic_r(v292, v326);
						v330 = (words8(bsl_r(v328, splat((-1i64 as i32) as u32), v327))[first(&v292) & 31] as i32);
						v331 = bsl_r(v292, splat(v330 as u32), splat((-2i64 as i32) as u32));
						v305 = v331;
						break 'b62;
					} else {
						v305 = splat((-2i64 as i32) as u32);
						break 'b62;
					}
				}
				v306 = add_r(v77, splat(3u32 as u32));
				v309 = add64(splat64(v10 as u64), mul64(cat_w(v306, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
				{ let i = words8(v306); stj_u32(v70, add_r(v305, splat(4u32 as u32)), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
	let mut v100: R<8>;
	let mut v101: R<8>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v102: R<8>;
	let mut v106: R<16>;
	let mut v123: R<8>;
	let mut v124: R<16>;
	let mut v125: R<8>;
	let mut v86: u32;
	let mut v90: u32;
	let mut v92: R<8>;
	let mut v93: R<8>;
	let mut v94: u32;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: bool;
	let mut v126: bool;
	let mut v114: R<8>;
	let mut v133: R<8>;
	let mut v134: R<8>;
	let mut v135: bool;
	let mut v128: R<8>;
	let mut v117: u32;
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
	let mut v192: R<16>;
	let mut v193: R<16>;
	let mut v195: R<16>;
	let mut v199: R<8>;
	let mut v200: R<8>;
	let mut v201: bool;
	let mut v174: R<16>;
	let mut v204: R<16>;
	let mut v205: R<16>;
	let mut v207: R<16>;
	let mut v209: R<16>;
	let mut v211: R<16>;
	let mut v213: R<16>;
	let mut v216: R<16>;
	let mut v220: R<8>;
	let mut v221: R<8>;
	let mut v222: bool;
	let mut v224: R<16>;
	let mut v225: R<8>;
	let mut v226: R<16>;
	let mut v228: R<16>;
	let mut v230: R<16>;
	let mut v232: R<16>;
	let mut v234: R<16>;
	let mut v237: R<16>;
	let mut v241: R<16>;
	let mut v242: R<16>;
	let mut v245: R<8>;
	let mut v248: R<16>;
	let mut v249: R<16>;
	let mut v250: R<8>;
	let mut v251: R<16>;
	let mut v252: R<8>;
	let mut v253: R<8>;
	let mut v256: R<8>;
	let mut v257: R<16>;
	let mut v258: R<8>;
	let mut v260: R<8>;
	let mut v261: R<16>;
	let mut v262: R<8>;
	let mut v268: R<8>;
	let mut v271: R<8>;
	let mut v274: R<8>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v277: bool;
	let mut v282: R<8>;
	let mut v284: R<16>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: bool;
	let mut v298: u64;
	let mut v301: u32;
	let mut v304: R<8>;
	let mut v325: R<8>;
	let mut v326: R<8>;
	let mut v305: R<8>;
	let mut v308: R<16>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v316: R<8>;
	let mut v327: R<8>;
	let mut v329: i32;
	let mut v330: R<8>;
	let mut v317: u32;
	let mut v318: u32;
	let mut v322: u32;
	let mut v337: R<8>;
	let mut v338: R<8>;
	let mut v343: bool;
	let mut v339: R<8>;
	let mut v340: bool;
	let mut v348: u64;
	let mut v349: u32;
	let mut v367: R<8>;
	let mut v353: R<8>;
	let mut v354: R<8>;
	let mut v370: u32;
	let mut v357: u32;
	let mut v360: u32;
	let mut v362: R<8>;
	let mut v363: R<8>;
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
					(v82, v83, v84, v85) = (v69, splat(0u32 as u32), splat(v18 as u32), v17);
					'l17: loop {
						v86 = (words8(v83)[first(&v82) & 31] as u32);
						v90 = (((base_on(&v82, (v7.wrapping_add((((v86 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
						v92 = ceq_r(splat(v90 as u32), v75);
						v93 = and_r(v82, v92);
						v94 = (words8(v83)[first(&v93) & 31] as u32);
						v95 = bsl_r(v93, splat(v94 as u32), v84);
						v96 = orr_r(v85, v93);
						v97 = bic_r(v82, v96);
						v98 = any(&v97);
						if v98 {
							v114 = bsl_r(v97, add_r(v83, splat(1u32 as u32)), v83);
							if v98 {
								v117 = (words8(v114)[first(&v97) & 31] as u32);
								if ((v117 < v33)) {
									(v82, v83, v84, v85) = (v97, v114, v95, v96);
									continue 'l17;
								} else {
									(v100, v101) = (v96, v95);
									break 'b16;
								}
							} else {
								(v100, v101) = (v96, v95);
								break 'b16;
							}
						} else {
							(v100, v101) = (v96, v95);
							break 'b16;
						}
					}
				} else {
					(v100, v101) = (v17, splat(v18 as u32));
					break 'b16;
				}
			} else {
				(v100, v101) = (v17, splat(v18 as u32));
				break 'b16;
			}
		}
		v102 = bic_r(v69, v100);
		{ let i = words8(v76); stj_u32(v69, bsl_r(v102, splat(4294967295u32 as u32), v101), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v106 = mul64(cat_w(v75, R([vdupq_n_u32(0); 8])), splat64(977u64 as u64));
		(v123, v124, v125) = (v69, v106, splat(0u32 as u32));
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
			v130 = mul_r(splat(16u32 as u32), v64);
			(v146, v147, v148) = (v69, v106, v130);
			'l32: loop {
				'b37: {
					v149 = any(&v146);
					if v149 {
						v155 = ge64(v147, splat64(128u64 as u64));
						v156 = and_r(v146, v155);
						v157 = any(&v156);
						if v157 {
							'b42: {
								if ((v9 != 0u64)) {
									v164 = add64(splat64(v9 as u64), cat_w(v148, R([vdupq_n_u32(0); 8])));
									{ let i = words8(v148); stj_u8(v156, and_r(lo::<8, 16>(orr_r(v147, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
					v152 = (v9 != 0u64);
					if v152 {
						v178 = add64(splat64(v9 as u64), cat_w(v151, R([vdupq_n_u32(0); 8])));
						{ let i = words8(v151); stj_u8(v69, and_r(lo::<8, 16>(v147), splat(0xff)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b43;
					} else {
						break 'b43;
					}
				}
				'b48: {
					v183 = add_r(v151, splat(1u32 as u32));
					v184 = add_r(v76, splat(1u32 as u32));
					v187 = add64(splat64(v10 as u64), mul64(cat_w(v184, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v188 = mul_r(v129, splat(100u32 as u32));
					{ let i = words8(v184); stj_u32(v69, add_r(v188, sub_r(v183, v130)), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v192 = fla((cx.fp as u64).wrapping_add(6144), 20);
					v193 = fla((cx.fp as u64).wrapping_add(9484), 20);
					{ let i = words8(iota(0)); stj_u32(v69, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v195 = fla((cx.fp as u64).wrapping_add(9488), 20);
					{ let i = words8(iota(0)); stj_u32(v69, v75, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v199 = ceq_r(({ let w0 = words8(v75); let w1 = words8(splat(3u32 as u32)); regs8(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) }), splat(0u32 as u32));
					v200 = and_r(v69, v199);
					v201 = any(&v200);
					if v201 {
						{ let i = words8(iota(0)); stj_u32(v200, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
						v204 = fla((cx.fp as u64).wrapping_add(9472), 20);
						v205 = fla((cx.fp as u64).wrapping_add(12288), 12);
						{ let i = words8(iota(0)); stj_u32(v200, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v207 = fla((cx.fp as u64).wrapping_add(12292), 12);
						{ let i = words8(iota(0)); stj_u32(v200, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12292)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v209 = fla((cx.fp as u64).wrapping_add(12296), 12);
						{ let i = words8(iota(0)); stj_u32(v200, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12296)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v211 = fla((cx.fp as u64).wrapping_add(12800), 12);
						cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(12288), &v200, 12);
						v213 = fla((cx.fp as u64).wrapping_add(10240), 12);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12800), &v200, 12);
						cpy(at((cx.fp as u64).wrapping_add(9472), iota(0), 20), at((cx.fp as u64).wrapping_add(10240), iota(0), 12), &v200, 12);
						v216 = fla((cx.fp as u64).wrapping_add(10752), 20);
						cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(9472), &v200, 20);
						v220 = v200;
						break 'b48;
					} else {
						v220 = v17;
						break 'b48;
					}
				}
				'b51: {
					v221 = bic_r(v69, v220);
					v222 = any(&v221);
					if v222 {
						v224 = fla((cx.fp as u64).wrapping_add(9472), 20);
						v225 = add_r(v75, splat(5u32 as u32));
						v226 = fla((cx.fp as u64).wrapping_add(12288), 12);
						{ let i = words8(iota(0)); stj_u32(v221, v75, |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v228 = fla((cx.fp as u64).wrapping_add(12292), 12);
						{ let i = words8(iota(0)); stj_u32(v221, v225, |j| (((cx.fp as u64).wrapping_add(12292)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v230 = fla((cx.fp as u64).wrapping_add(12296), 12);
						{ let i = words8(iota(0)); stj_u32(v221, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12296)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v232 = fla((cx.fp as u64).wrapping_add(12800), 12);
						cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(12288), &v221, 12);
						v234 = fla((cx.fp as u64).wrapping_add(10240), 12);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12800), &v221, 12);
						cpy(at((cx.fp as u64).wrapping_add(9472), iota(0), 20), at((cx.fp as u64).wrapping_add(10240), iota(0), 12), &v221, 12);
						v237 = fla((cx.fp as u64).wrapping_add(10752), 20);
						cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(9472), &v221, 20);
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v241 = fla((cx.fp as u64).wrapping_add(10752), 20);
					v242 = fla((cx.fp as u64).wrapping_add(6912), 20);
					cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(10752), &v69, 20);
					cpyb((cx.fp as u64).wrapping_add(6144), (cx.fp as u64).wrapping_add(6912), &v69, 20);
					v245 = add_r(v76, splat(2u32 as u32));
					v248 = add64(splat64(v10 as u64), mul64(cat_w(v245, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v249 = fla((cx.fp as u64).wrapping_add(6156), 20);
					v250 = ld_u32(((cx.fp as u64).wrapping_add(6156)) as *const u8, iota(0), 20);
					v251 = fla((cx.fp as u64).wrapping_add(6148), 20);
					v252 = ld_u32(((cx.fp as u64).wrapping_add(6148)) as *const u8, iota(0), 20);
					v253 = ld_u32(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 20);
					v256 = add_r(v250, mul_r(splat(2u32 as u32), sub_r(v252, v253)));
					v257 = fla((cx.fp as u64).wrapping_add(6152), 20);
					v258 = ld_u32(((cx.fp as u64).wrapping_add(6152)) as *const u8, iota(0), 20);
					v260 = add_r(v256, mul_r(splat(16u32 as u32), v258));
					v261 = fla((cx.fp as u64).wrapping_add(6160), 20);
					v262 = ld_u32(((cx.fp as u64).wrapping_add(6160)) as *const u8, iota(0), 20);
					{ let i = words8(v245); stj_u32(v69, add_r(v260, mul_r(splat(64u32 as u32), v262)), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v268 = add_r(mul_r(splat(16u32 as u32), sub_r(v64, v65)), splat(10u32 as u32));
					if v152 {
						v271 = bsl_r(v69, ceq_r(v65, splat(0u32 as u32)), splat(if v152 { u32::MAX } else { 0 }));
						v274 = v271;
						break 'b54;
					} else {
						v274 = splat(if v152 { u32::MAX } else { 0 });
						break 'b54;
					}
				}
				'b57: {
					v275 = v274;
					v276 = and_r(v69, v275);
					v277 = any(&v276);
					if v277 {
						{ let i = words8(v268); stj_u8(v276, splat(7u8 as u32), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v282 = add_r(v268, splat(1u32 as u32));
						v284 = add64(splat64(v9 as u64), cat_w(v282, R([vdupq_n_u32(0); 8])));
						{ let i = words8(v282); stj_u8(v276, and_r(v75, splat(0xff)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b62: {
					v290 = ceq_r(v65, splat(0u32 as u32));
					v291 = and_r(v69, v290);
					v292 = any(&v291);
					if v292 {
						'b65: {
							v298 = v8.wrapping_add((((2u32.wrapping_mul(v33).wrapping_mul(v66) as u64)).wrapping_mul(4u64)));
							v301 = 5u32.wrapping_mul(v66).wrapping_add(3u32).checked_rem(v33).unwrap_or(0);
							if v292 {
								if ((0u32 < v33)) {
									(v313, v314, v315, v316) = (v291, splat(0u32 as u32), splat(v29 as u32), v17);
									'l66: loop {
										'b69: {
											v317 = (words8(v314)[first(&v313) & 31] as u32);
											v318 = 2u32.wrapping_mul(v317);
											v322 = (((base_on(&v313, (v298.wrapping_add((((v318 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
											if ((v322 != v301)) {
												(v337, v338) = (v316, v315);
												break 'b69;
											} else {
												v343 = any(&v313);
												if v343 {
													v348 = v298.wrapping_add((((v318.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
													v349 = (((v348 as u64)) as *const u32).read_unaligned();
													if ((v349 == 0u32)) {
														v353 = bsl_r(v313, splat((-1i64 as i32) as u32), v315);
														v354 = orr_r(v316, v313);
														(v337, v338) = (v354, v353);
														break 'b69;
													} else {
														if v343 {
															v357 = (((v348 as u64)) as *const u32).read_unaligned();
															(((v348 as u64)) as *mut u32).write_unaligned(v357.wrapping_sub(1u32));
															v360 = (((v348 as u64)) as *const u32).read_unaligned();
															v362 = bsl_r(v313, splat(((v360 as i32)) as u32), v315);
															v363 = orr_r(v316, v313);
															(v337, v338) = (v363, v362);
															break 'b69;
														} else {
															(v337, v338) = (v316, v315);
															break 'b69;
														}
													}
												} else {
													(v337, v338) = (v316, v315);
													break 'b69;
												}
											}
										}
										v339 = bic_r(v313, v337);
										v340 = any(&v339);
										if v340 {
											v367 = bsl_r(v339, add_r(v314, splat(1u32 as u32)), v314);
											if v340 {
												v370 = (words8(v367)[first(&v339) & 31] as u32);
												if ((v370 < v33)) {
													(v313, v314, v315, v316) = (v339, v367, v338, v337);
													continue 'l66;
												} else {
													(v325, v326) = (v337, v338);
													break 'b65;
												}
											} else {
												(v325, v326) = (v337, v338);
												break 'b65;
											}
										} else {
											(v325, v326) = (v337, v338);
											break 'b65;
										}
									}
								} else {
									(v325, v326) = (v17, splat(v29 as u32));
									break 'b65;
								}
							} else {
								(v325, v326) = (v17, splat(v29 as u32));
								break 'b65;
							}
						}
						v327 = bic_r(v291, v325);
						v329 = (words8(bsl_r(v327, splat((-1i64 as i32) as u32), v326))[first(&v291) & 31] as i32);
						v330 = bsl_r(v291, splat(v329 as u32), splat((-2i64 as i32) as u32));
						v304 = v330;
						break 'b62;
					} else {
						v304 = splat((-2i64 as i32) as u32);
						break 'b62;
					}
				}
				v305 = add_r(v76, splat(3u32 as u32));
				v308 = add64(splat64(v10 as u64), mul64(cat_w(v305, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
				{ let i = words8(v305); stj_u32(v69, add_r(v304, splat(4u32 as u32)), |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
