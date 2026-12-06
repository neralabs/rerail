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
	let mut v192: R<16>;
	let mut v194: R<16>;
	let mut v198: R<8>;
	let mut v199: R<8>;
	let mut v200: bool;
	let mut v174: R<16>;
	let mut v203: R<16>;
	let mut v204: R<16>;
	let mut v211: R<16>;
	let mut v214: R<16>;
	let mut v218: R<8>;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: u32;
	let mut v222: R<8>;
	let mut v223: bool;
	let mut v225: R<16>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<16>;
	let mut v237: R<16>;
	let mut v240: R<16>;
	let mut v244: R<16>;
	let mut v245: R<16>;
	let mut v248: R<8>;
	let mut v250: R<8>;
	let mut v252: R<8>;
	let mut v254: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v260: R<16>;
	let mut v263: R<8>;
	let mut v265: R<8>;
	let mut v271: R<8>;
	let mut v274: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v280: bool;
	let mut v285: R<8>;
	let mut v287: R<16>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v295: bool;
	let mut v301: u64;
	let mut v304: u32;
	let mut v307: R<8>;
	let mut v327: R<8>;
	let mut v328: R<8>;
	let mut v308: R<8>;
	let mut v311: R<16>;
	let mut v316: R<8>;
	let mut v317: u32;
	let mut v318: R<8>;
	let mut v319: R<8>;
	let mut v329: R<8>;
	let mut v331: i32;
	let mut v332: R<8>;
	let mut v320: u32;
	let mut v324: u32;
	let mut v339: R<8>;
	let mut v340: R<8>;
	let mut v345: bool;
	let mut v341: R<8>;
	let mut v342: bool;
	let mut v350: u64;
	let mut v351: u32;
	let mut v368: u32;
	let mut v355: R<8>;
	let mut v356: R<8>;
	let mut v359: u32;
	let mut v362: u32;
	let mut v364: R<8>;
	let mut v365: R<8>;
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
					v192 = fla((cx.fp as u64).wrapping_add(9484), 20);
					{ let i = words8(iota(0)); stj_u32(v73, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v194 = fla((cx.fp as u64).wrapping_add(9488), 20);
					{ let i = words8(iota(0)); stj_u32(v73, v79, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v198 = ceq_r(({ let w0 = words8(v79); let w1 = words8(splat(3u32 as u32)); regs8(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) }), splat(0u32 as u32));
					v199 = and_r(v73, v198);
					v200 = any(&v199);
					if v200 {
						{ let i = words8(iota(0)); stj_u32(v199, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
						v203 = fla((cx.fp as u64).wrapping_add(9472), 20);
						v204 = fla((cx.fp as u64).wrapping_add(12800), 12);
						{ let i = words8(iota(0)); stj_u32(v199, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						{ let i = words8(iota(0)); stj_u32(v199, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						{ let i = words8(iota(0)); stj_u32(v199, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v211 = fla((cx.fp as u64).wrapping_add(10240), 12);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12800), &v199, 12);
						cpy(at((cx.fp as u64).wrapping_add(9472), iota(0), 20), at((cx.fp as u64).wrapping_add(10240), iota(0), 12), &v199, 12);
						v214 = fla((cx.fp as u64).wrapping_add(10752), 20);
						cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(9472), &v199, 20);
						(v218, v219, v220, v221) = (v199, 0u32, 0u32, 0u32);
						break 'b48;
					} else {
						(v218, v219, v220, v221) = (v16, v19, v19, v19);
						break 'b48;
					}
				}
				'b51: {
					v222 = bic_r(v73, v218);
					v223 = any(&v222);
					if v223 {
						v225 = fla((cx.fp as u64).wrapping_add(9472), 20);
						v226 = add_r(v79, splat(5u32 as u32));
						v227 = bsl_r(v222, v79, splat(v219 as u32));
						v228 = bsl_r(v222, v226, splat(v220 as u32));
						v229 = bsl_r(v222, splat(0u32 as u32), splat(v221 as u32));
						v230 = fla((cx.fp as u64).wrapping_add(12800), 12);
						{ let i = words8(iota(0)); stj_u32(v222, v227, |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						{ let i = words8(iota(0)); stj_u32(v222, v228, |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						{ let i = words8(iota(0)); stj_u32(v222, v229, |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v237 = fla((cx.fp as u64).wrapping_add(10240), 12);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12800), &v222, 12);
						cpy(at((cx.fp as u64).wrapping_add(9472), iota(0), 20), at((cx.fp as u64).wrapping_add(10240), iota(0), 12), &v222, 12);
						v240 = fla((cx.fp as u64).wrapping_add(10752), 20);
						cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(9472), &v222, 20);
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v244 = fla((cx.fp as u64).wrapping_add(10752), 20);
					v245 = fla((cx.fp as u64).wrapping_add(6912), 20);
					cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(10752), &v73, 20);
					v248 = ld_u32(((cx.fp as u64).wrapping_add(6912).wrapping_add(0u64)) as *const u8, iota(0), 20);
					v250 = ld_u32(((cx.fp as u64).wrapping_add(6912).wrapping_add(4u64)) as *const u8, iota(0), 20);
					v252 = ld_u32(((cx.fp as u64).wrapping_add(6912).wrapping_add(8u64)) as *const u8, iota(0), 20);
					v254 = ld_u32(((cx.fp as u64).wrapping_add(6912).wrapping_add(12u64)) as *const u8, iota(0), 20);
					v256 = ld_u32(((cx.fp as u64).wrapping_add(6912).wrapping_add(16u64)) as *const u8, iota(0), 20);
					v257 = add_r(v80, splat(2u32 as u32));
					v260 = add64(splat64(v9 as u64), mul64(cat_w(v257, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v263 = add_r(v254, mul_r(splat(2u32 as u32), sub_r(v250, v248)));
					v265 = add_r(v263, mul_r(splat(16u32 as u32), v252));
					{ let i = words8(v257); stj_u32(v73, add_r(v265, mul_r(splat(64u32 as u32), v256)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v271 = add_r(mul_r(splat(16u32 as u32), sub_r(v67, v68)), splat(10u32 as u32));
					if v152 {
						v274 = bsl_r(v73, ceq_r(v68, splat(0u32 as u32)), splat(if v152 { u32::MAX } else { 0 }));
						v277 = v274;
						break 'b54;
					} else {
						v277 = splat(if v152 { u32::MAX } else { 0 });
						break 'b54;
					}
				}
				'b57: {
					v278 = v277;
					v279 = and_r(v73, v278);
					v280 = any(&v279);
					if v280 {
						{ let i = words8(v271); stj_u8(v279, splat(7u8 as u32), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v285 = add_r(v271, splat(1u32 as u32));
						v287 = add64(splat64(v8 as u64), cat_w(v285, R([vdupq_n_u32(0); 8])));
						{ let i = words8(v285); stj_u8(v279, and_r(v79, splat(0xff)), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b62: {
					v293 = ceq_r(v68, splat(0u32 as u32));
					v294 = and_r(v73, v293);
					v295 = any(&v294);
					if v295 {
						'b65: {
							v301 = v7.wrapping_add((((2u32.wrapping_mul(v36).wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
							v304 = 5u32.wrapping_mul(v69).wrapping_add(3u32).checked_rem(v36).unwrap_or(0);
							if v295 {
								if ((0u32 < v36)) {
									(v316, v317, v318, v319) = (v294, 0u32, splat(v33 as u32), v16);
									'l66: loop {
										'b69: {
											v320 = 2u32.wrapping_mul(v317);
											v324 = (((base_on(&v316, (v301.wrapping_add((((v320 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
											if ((v324 != v304)) {
												(v339, v340) = (v319, v318);
												break 'b69;
											} else {
												v345 = any(&v316);
												if v345 {
													v350 = v301.wrapping_add((((v320.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
													v351 = (((v350 as u64)) as *const u32).read_unaligned();
													if ((v351 == 0u32)) {
														v355 = bsl_r(v316, splat((-1i64 as i32) as u32), v318);
														v356 = orr_r(v319, v316);
														(v339, v340) = (v356, v355);
														break 'b69;
													} else {
														if v345 {
															v359 = (((v350 as u64)) as *const u32).read_unaligned();
															(((v350 as u64)) as *mut u32).write_unaligned(v359.wrapping_sub(1u32));
															v362 = (((v350 as u64)) as *const u32).read_unaligned();
															v364 = bsl_r(v316, splat(((v362 as i32)) as u32), v318);
															v365 = orr_r(v319, v316);
															(v339, v340) = (v365, v364);
															break 'b69;
														} else {
															(v339, v340) = (v319, v318);
															break 'b69;
														}
													}
												} else {
													(v339, v340) = (v319, v318);
													break 'b69;
												}
											}
										}
										v341 = bic_r(v316, v339);
										v342 = any(&v341);
										if v342 {
											v368 = v317.wrapping_add(1u32);
											if v342 {
												if ((v368 < v36)) {
													(v316, v317, v318, v319) = (v341, v368, v340, v339);
													continue 'l66;
												} else {
													(v327, v328) = (v339, v340);
													break 'b65;
												}
											} else {
												(v327, v328) = (v339, v340);
												break 'b65;
											}
										} else {
											(v327, v328) = (v339, v340);
											break 'b65;
										}
									}
								} else {
									(v327, v328) = (v16, splat(v33 as u32));
									break 'b65;
								}
							} else {
								(v327, v328) = (v16, splat(v33 as u32));
								break 'b65;
							}
						}
						v329 = bic_r(v294, v327);
						v331 = (words8(bsl_r(v329, splat((-1i64 as i32) as u32), v328))[first(&v294) & 31] as i32);
						v332 = bsl_r(v294, splat(v331 as u32), splat((-2i64 as i32) as u32));
						v307 = v332;
						break 'b62;
					} else {
						v307 = splat((-2i64 as i32) as u32);
						break 'b62;
					}
				}
				v308 = add_r(v80, splat(3u32 as u32));
				v311 = add64(splat64(v9 as u64), mul64(cat_w(v308, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
				{ let i = words8(v308); stj_u32(v73, add_r(v307, splat(4u32 as u32)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				return;
			}
		}
	} else {
		return;
	}
}

/// `exits_lanes`'s chunk of every lane.
unsafe fn b0_exits_lanes_f(cx: Cx) {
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
	let mut v191: R<16>;
	let mut v193: R<16>;
	let mut v197: R<8>;
	let mut v198: R<8>;
	let mut v199: bool;
	let mut v173: R<16>;
	let mut v202: R<16>;
	let mut v203: R<16>;
	let mut v210: R<16>;
	let mut v213: R<16>;
	let mut v217: R<8>;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: R<8>;
	let mut v222: bool;
	let mut v224: R<16>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<16>;
	let mut v236: R<16>;
	let mut v239: R<16>;
	let mut v243: R<16>;
	let mut v244: R<16>;
	let mut v247: R<8>;
	let mut v249: R<8>;
	let mut v251: R<8>;
	let mut v253: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v259: R<16>;
	let mut v262: R<8>;
	let mut v264: R<8>;
	let mut v270: R<8>;
	let mut v273: R<8>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: bool;
	let mut v284: R<8>;
	let mut v286: R<16>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: bool;
	let mut v300: u64;
	let mut v303: u32;
	let mut v306: R<8>;
	let mut v326: R<8>;
	let mut v327: R<8>;
	let mut v307: R<8>;
	let mut v310: R<16>;
	let mut v315: R<8>;
	let mut v316: u32;
	let mut v317: R<8>;
	let mut v318: R<8>;
	let mut v328: R<8>;
	let mut v330: i32;
	let mut v331: R<8>;
	let mut v319: u32;
	let mut v323: u32;
	let mut v338: R<8>;
	let mut v339: R<8>;
	let mut v344: bool;
	let mut v340: R<8>;
	let mut v341: bool;
	let mut v349: u64;
	let mut v350: u32;
	let mut v367: u32;
	let mut v354: R<8>;
	let mut v355: R<8>;
	let mut v358: u32;
	let mut v361: u32;
	let mut v363: R<8>;
	let mut v364: R<8>;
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
					v191 = fla((cx.fp as u64).wrapping_add(9484), 20);
					{ let i = words8(iota(0)); stj_u32(v72, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v193 = fla((cx.fp as u64).wrapping_add(9488), 20);
					{ let i = words8(iota(0)); stj_u32(v72, v78, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v197 = ceq_r(({ let w0 = words8(v78); let w1 = words8(splat(3u32 as u32)); regs8(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) }), splat(0u32 as u32));
					v198 = and_r(v72, v197);
					v199 = any(&v198);
					if v199 {
						{ let i = words8(iota(0)); stj_u32(v198, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
						v202 = fla((cx.fp as u64).wrapping_add(9472), 20);
						v203 = fla((cx.fp as u64).wrapping_add(12800), 12);
						{ let i = words8(iota(0)); stj_u32(v198, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						{ let i = words8(iota(0)); stj_u32(v198, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						{ let i = words8(iota(0)); stj_u32(v198, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v210 = fla((cx.fp as u64).wrapping_add(10240), 12);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12800), &v198, 12);
						cpy(at((cx.fp as u64).wrapping_add(9472), iota(0), 20), at((cx.fp as u64).wrapping_add(10240), iota(0), 12), &v198, 12);
						v213 = fla((cx.fp as u64).wrapping_add(10752), 20);
						cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(9472), &v198, 20);
						(v217, v218, v219, v220) = (v198, 0u32, 0u32, 0u32);
						break 'b48;
					} else {
						(v217, v218, v219, v220) = (v16, v19, v19, v19);
						break 'b48;
					}
				}
				'b51: {
					v221 = bic_r(v72, v217);
					v222 = any(&v221);
					if v222 {
						v224 = fla((cx.fp as u64).wrapping_add(9472), 20);
						v225 = add_r(v78, splat(5u32 as u32));
						v226 = bsl_r(v221, v78, splat(v218 as u32));
						v227 = bsl_r(v221, v225, splat(v219 as u32));
						v228 = bsl_r(v221, splat(0u32 as u32), splat(v220 as u32));
						v229 = fla((cx.fp as u64).wrapping_add(12800), 12);
						{ let i = words8(iota(0)); stj_u32(v221, v226, |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						{ let i = words8(iota(0)); stj_u32(v221, v227, |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						{ let i = words8(iota(0)); stj_u32(v221, v228, |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v236 = fla((cx.fp as u64).wrapping_add(10240), 12);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12800), &v221, 12);
						cpy(at((cx.fp as u64).wrapping_add(9472), iota(0), 20), at((cx.fp as u64).wrapping_add(10240), iota(0), 12), &v221, 12);
						v239 = fla((cx.fp as u64).wrapping_add(10752), 20);
						cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(9472), &v221, 20);
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v243 = fla((cx.fp as u64).wrapping_add(10752), 20);
					v244 = fla((cx.fp as u64).wrapping_add(6912), 20);
					cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(10752), &v72, 20);
					v247 = ld_u32(((cx.fp as u64).wrapping_add(6912).wrapping_add(0u64)) as *const u8, iota(0), 20);
					v249 = ld_u32(((cx.fp as u64).wrapping_add(6912).wrapping_add(4u64)) as *const u8, iota(0), 20);
					v251 = ld_u32(((cx.fp as u64).wrapping_add(6912).wrapping_add(8u64)) as *const u8, iota(0), 20);
					v253 = ld_u32(((cx.fp as u64).wrapping_add(6912).wrapping_add(12u64)) as *const u8, iota(0), 20);
					v255 = ld_u32(((cx.fp as u64).wrapping_add(6912).wrapping_add(16u64)) as *const u8, iota(0), 20);
					v256 = add_r(v79, splat(2u32 as u32));
					v259 = add64(splat64(v9 as u64), mul64(cat_w(v256, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v262 = add_r(v253, mul_r(splat(2u32 as u32), sub_r(v249, v247)));
					v264 = add_r(v262, mul_r(splat(16u32 as u32), v251));
					{ let i = words8(v256); stj_u32(v72, add_r(v264, mul_r(splat(64u32 as u32), v255)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v270 = add_r(mul_r(splat(16u32 as u32), sub_r(v67, v68)), splat(10u32 as u32));
					if v151 {
						v273 = bsl_r(v72, ceq_r(v68, splat(0u32 as u32)), splat(if v151 { u32::MAX } else { 0 }));
						v276 = v273;
						break 'b54;
					} else {
						v276 = splat(if v151 { u32::MAX } else { 0 });
						break 'b54;
					}
				}
				'b57: {
					v277 = v276;
					v278 = and_r(v72, v277);
					v279 = any(&v278);
					if v279 {
						{ let i = words8(v270); stj_u8(v278, splat(7u8 as u32), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v284 = add_r(v270, splat(1u32 as u32));
						v286 = add64(splat64(v8 as u64), cat_w(v284, R([vdupq_n_u32(0); 8])));
						{ let i = words8(v284); stj_u8(v278, and_r(v78, splat(0xff)), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b62: {
					v292 = ceq_r(v68, splat(0u32 as u32));
					v293 = and_r(v72, v292);
					v294 = any(&v293);
					if v294 {
						'b65: {
							v300 = v7.wrapping_add((((2u32.wrapping_mul(v36).wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
							v303 = 5u32.wrapping_mul(v69).wrapping_add(3u32).checked_rem(v36).unwrap_or(0);
							if v294 {
								if ((0u32 < v36)) {
									(v315, v316, v317, v318) = (v293, 0u32, splat(v33 as u32), v16);
									'l66: loop {
										'b69: {
											v319 = 2u32.wrapping_mul(v316);
											v323 = (((base_on(&v315, (v300.wrapping_add((((v319 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
											if ((v323 != v303)) {
												(v338, v339) = (v318, v317);
												break 'b69;
											} else {
												v344 = any(&v315);
												if v344 {
													v349 = v300.wrapping_add((((v319.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
													v350 = (((v349 as u64)) as *const u32).read_unaligned();
													if ((v350 == 0u32)) {
														v354 = bsl_r(v315, splat((-1i64 as i32) as u32), v317);
														v355 = orr_r(v318, v315);
														(v338, v339) = (v355, v354);
														break 'b69;
													} else {
														if v344 {
															v358 = (((v349 as u64)) as *const u32).read_unaligned();
															(((v349 as u64)) as *mut u32).write_unaligned(v358.wrapping_sub(1u32));
															v361 = (((v349 as u64)) as *const u32).read_unaligned();
															v363 = bsl_r(v315, splat(((v361 as i32)) as u32), v317);
															v364 = orr_r(v318, v315);
															(v338, v339) = (v364, v363);
															break 'b69;
														} else {
															(v338, v339) = (v318, v317);
															break 'b69;
														}
													}
												} else {
													(v338, v339) = (v318, v317);
													break 'b69;
												}
											}
										}
										v340 = bic_r(v315, v338);
										v341 = any(&v340);
										if v341 {
											v367 = v316.wrapping_add(1u32);
											if v341 {
												if ((v367 < v36)) {
													(v315, v316, v317, v318) = (v340, v367, v339, v338);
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
									(v326, v327) = (v16, splat(v33 as u32));
									break 'b65;
								}
							} else {
								(v326, v327) = (v16, splat(v33 as u32));
								break 'b65;
							}
						}
						v328 = bic_r(v293, v326);
						v330 = (words8(bsl_r(v328, splat((-1i64 as i32) as u32), v327))[first(&v293) & 31] as i32);
						v331 = bsl_r(v293, splat(v330 as u32), splat((-2i64 as i32) as u32));
						v306 = v331;
						break 'b62;
					} else {
						v306 = splat((-2i64 as i32) as u32);
						break 'b62;
					}
				}
				v307 = add_r(v79, splat(3u32 as u32));
				v310 = add64(splat64(v9 as u64), mul64(cat_w(v307, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
				{ let i = words8(v307); stj_u32(v72, add_r(v306, splat(4u32 as u32)), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
