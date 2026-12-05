//! `parent_back` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// `clif_f16_get`, called.
#[inline(never)]
unsafe fn b1_clif_f16_get(cx: Cx, k: R<8>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<8>) -> R<16> {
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
	let mut v301: R<8>;
	let mut v306: R<16>;
	let mut v325: R<8>;
	let mut v326: R<16>;
	let mut v309: R<8>;
	let mut v311: R<8>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v320: R<16>;
	let mut v329: u64;
	let mut v336: u64;
	let mut v334: u64;
	let mut v337: R<16>;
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
								v301 = bsl_r(v254, add_r(v228, splat(8u32 as u32)), v228);
								(v227, v228, v229) = (v254, v301, v297);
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
							v325 = ld_u16((0u64.wrapping_add((v191 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v102, v248), 1);
							v326 = cat_w(v325, R([vdupq_n_u32(0); 8]));
							v306 = v326;
							break 'b41;
						} else {
							v306 = splat64(v23 as u64);
							break 'b41;
						}
					} else {
						v306 = splat64(v23 as u64);
						break 'b41;
					}
				}
				'b44: {
					v309 = add_r(v214, (lo::<8, 16>(and_r(v306, splat64(65535u64 as u64)))));
					v311 = add_r(v309, mul_r(v232, splat(v241 as u32)));
					v313 = clt_r(v311, v152);
					v314 = bic_r(v102, v313);
					v315 = bsl_r(v314, v152, v311);
					v320 = ld_u64((0u64.wrapping_add((v191 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v102, v315), 1);
					if ((v241 >= 8u32)) {
						v329 = (!0u64);
						v336 = v329;
						break 'b44;
					} else {
						v334 = 1u64.wrapping_shl(((v241.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
						v336 = v334;
						break 'b44;
					}
				}
				v337 = and_r(v320, splat64(v336 as u64));
				v126 = v337;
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
	let mut v128: R<8>;
	let mut v129: bool;
	let mut v130: R<8>;
	let mut v131: u32;
	let mut v108: R<8>;
	let mut v133: u32;
	let mut v123: R<8>;
	let mut v140: bool;
	let mut v141: R<8>;
	let mut v144: R<8>;
	let mut v145: bool;
	let mut v146: R<8>;
	let mut v147: bool;
	let mut v150: u32;
	let mut v136: R<8>;
	let mut v138: bool;
	let mut v159: R<8>;
	let mut v162: R<8>;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: bool;
	let mut v170: R<8>;
	let mut v171: R<8>;
	let mut v172: bool;
	let mut v176: R<16>;
	let mut v178: R<8>;
	let mut v179: R<8>;
	let mut v180: u64;
	let mut v181: R<8>;
	let mut v182: bool;
	let mut v301: R<8>;
	let mut v302: R<8>;
	let mut v303: u64;
	let mut v304: R<8>;
	let mut v305: bool;
	let mut v308: R<8>;
	let mut v185: R<8>;
	let mut v186: R<16>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v192: R<16>;
	let mut v193: R<8>;
	let mut v194: R<8>;
	let mut v195: bool;
	let mut v230: R<8>;
	let mut v231: R<16>;
	let mut v314: R<8>;
	let mut v315: R<16>;
	let mut v318: R<8>;
	let mut v319: R<8>;
	let mut v321: R<16>;
	let mut v322: R<8>;
	let mut v323: R<8>;
	let mut v324: bool;
	let mut v327: R<16>;
	let mut v310: R<8>;
	let mut v311: R<8>;
	let mut v312: bool;
	let mut v199: R<8>;
	let mut v202: R<8>;
	let mut v203: R<8>;
	let mut v204: R<16>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: bool;
	let mut v232: bool;
	let mut v345: R<8>;
	let mut v348: R<8>;
	let mut v349: R<8>;
	let mut v350: R<16>;
	let mut v351: R<8>;
	let mut v352: R<8>;
	let mut v353: bool;
	let mut v329: R<16>;
	let mut v333: R<8>;
	let mut v334: R<8>;
	let mut v335: R<8>;
	let mut v338: R<8>;
	let mut v342: R<8>;
	let mut v376: R<8>;
	let mut v379: R<16>;
	let mut v383: R<8>;
	let mut v210: R<8>;
	let mut v213: R<8>;
	let mut v214: R<8>;
	let mut v215: R<16>;
	let mut v216: R<16>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v220: R<8>;
	let mut v221: R<8>;
	let mut v222: R<16>;
	let mut v223: R<8>;
	let mut v224: R<8>;
	let mut v227: R<16>;
	let mut v237: u64;
	let mut v240: R<8>;
	let mut v241: R<8>;
	let mut v242: bool;
	let mut v356: R<8>;
	let mut v359: R<8>;
	let mut v360: R<8>;
	let mut v361: R<16>;
	let mut v362: R<16>;
	let mut v363: R<8>;
	let mut v364: R<8>;
	let mut v366: R<8>;
	let mut v367: R<8>;
	let mut v368: R<16>;
	let mut v369: R<8>;
	let mut v370: R<8>;
	let mut v373: R<16>;
	let mut v387: R<8>;
	let mut v388: R<8>;
	let mut v389: R<8>;
	let mut v390: bool;
	let mut v245: R<8>;
	let mut v247: R<8>;
	let mut v248: R<8>;
	let mut v249: R<8>;
	let mut v250: bool;
	let mut v235: R<8>;
	let mut v394: R<8>;
	let mut v395: R<8>;
	let mut v396: R<8>;
	let mut v253: R<8>;
	let mut v254: R<16>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v260: R<16>;
	let mut v261: R<8>;
	let mut v262: R<8>;
	let mut v263: bool;
	let mut v266: R<16>;
	let mut v397: bool;
	let mut v270: R<8>;
	let mut v273: R<8>;
	let mut v274: R<8>;
	let mut v275: R<16>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: bool;
	let mut v267: R<16>;
	let mut v409: bool;
	let mut v399: R<8>;
	let mut v281: R<8>;
	let mut v284: R<8>;
	let mut v285: R<8>;
	let mut v286: R<16>;
	let mut v287: R<16>;
	let mut v288: R<8>;
	let mut v289: R<8>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: R<16>;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v297: R<16>;
	let mut v413: R<8>;
	let mut v416: R<8>;
	let mut v419: R<8>;
	let mut v401: R<8>;
	let mut v404: R<8>;
	let mut v405: R<8>;
	let mut v406: bool;
	let mut v420: R<8>;
	let mut v421: R<8>;
	let mut v422: bool;
	let mut v530: R<8>;
	let mut v532: R<8>;
	let mut v533: R<8>;
	let mut v534: u64;
	let mut v535: R<8>;
	let mut v536: bool;
	let mut v539: R<8>;
	let mut v425: R<8>;
	let mut v426: R<8>;
	let mut v430: R<8>;
	let mut v431: R<8>;
	let mut v438: R<8>;
	let mut v439: R<8>;
	let mut v440: bool;
	let mut v545: R<8>;
	let mut v546: R<16>;
	let mut v549: R<8>;
	let mut v550: R<8>;
	let mut v552: R<16>;
	let mut v553: R<8>;
	let mut v554: R<8>;
	let mut v555: bool;
	let mut v590: R<8>;
	let mut v591: R<16>;
	let mut v543: R<8>;
	let mut v446: R<8>;
	let mut v447: R<8>;
	let mut v450: R<8>;
	let mut v559: R<8>;
	let mut v562: R<8>;
	let mut v563: R<8>;
	let mut v564: R<16>;
	let mut v565: R<8>;
	let mut v566: R<8>;
	let mut v567: bool;
	let mut v592: bool;
	let mut v452: R<8>;
	let mut v453: R<8>;
	let mut v454: bool;
	let mut v570: R<8>;
	let mut v573: R<8>;
	let mut v574: R<8>;
	let mut v575: R<16>;
	let mut v576: R<16>;
	let mut v577: R<8>;
	let mut v578: R<8>;
	let mut v580: R<8>;
	let mut v581: R<8>;
	let mut v582: R<16>;
	let mut v583: R<8>;
	let mut v584: R<8>;
	let mut v587: R<16>;
	let mut v597: u64;
	let mut v600: R<8>;
	let mut v601: R<8>;
	let mut v602: bool;
	let mut v457: R<8>;
	let mut v458: R<8>;
	let mut v459: u64;
	let mut v460: R<8>;
	let mut v461: bool;
	let mut v464: R<8>;
	let mut v605: R<8>;
	let mut v607: R<8>;
	let mut v608: R<8>;
	let mut v609: R<8>;
	let mut v610: bool;
	let mut v595: R<8>;
	let mut v469: R<8>;
	let mut v470: R<16>;
	let mut v473: R<8>;
	let mut v474: R<8>;
	let mut v476: R<16>;
	let mut v477: R<8>;
	let mut v478: R<8>;
	let mut v479: bool;
	let mut v482: R<16>;
	let mut v465: R<8>;
	let mut v466: R<8>;
	let mut v467: bool;
	let mut v613: R<8>;
	let mut v614: R<16>;
	let mut v617: R<8>;
	let mut v618: R<8>;
	let mut v620: R<16>;
	let mut v621: R<8>;
	let mut v622: R<8>;
	let mut v623: bool;
	let mut v626: R<16>;
	let mut v494: R<8>;
	let mut v497: R<8>;
	let mut v498: R<8>;
	let mut v499: R<16>;
	let mut v500: R<8>;
	let mut v501: R<8>;
	let mut v502: bool;
	let mut v486: R<8>;
	let mut v487: R<8>;
	let mut v488: R<8>;
	let mut v491: R<8>;
	let mut v526: R<8>;
	let mut v630: R<8>;
	let mut v633: R<8>;
	let mut v634: R<8>;
	let mut v635: R<16>;
	let mut v636: R<8>;
	let mut v637: R<8>;
	let mut v638: bool;
	let mut v627: R<16>;
	let mut v505: R<8>;
	let mut v508: R<8>;
	let mut v509: R<8>;
	let mut v510: R<16>;
	let mut v511: R<16>;
	let mut v512: R<8>;
	let mut v513: R<8>;
	let mut v515: R<8>;
	let mut v516: R<8>;
	let mut v517: R<16>;
	let mut v518: R<8>;
	let mut v519: R<8>;
	let mut v522: R<16>;
	let mut v641: R<8>;
	let mut v644: R<8>;
	let mut v645: R<8>;
	let mut v646: R<16>;
	let mut v647: R<16>;
	let mut v648: R<8>;
	let mut v649: R<8>;
	let mut v651: R<8>;
	let mut v652: R<8>;
	let mut v653: R<16>;
	let mut v654: R<8>;
	let mut v655: R<8>;
	let mut v657: R<16>;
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
									v123 = bsl_r(v112, add_r(v104, splat(1u32 as u32)), v104);
									(v103, v104) = (v112, v123);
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
			(v128, v129, v130, v131) = (v10, v29, v22, 0u32);
			'l25: loop {
				'b30: {
					v133 = (if any(&v128) { AtomicU32::from_ptr((v72.wrapping_add(128u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					if ((v133 >= v75)) {
						v140 = if any(&v128) { true } else { v129 };
						v141 = orr_r(v130, v128);
						(v144, v145) = (v141, v140);
						break 'b30;
					} else {
						(v144, v145) = (v130, v129);
						break 'b30;
					}
				}
				'b35: {
					v146 = bic_r(v128, v144);
					v147 = any(&v146);
					if v147 {
						v150 = if any(&v146) { v131.wrapping_add(1u32) } else { v131 };
						if v147 {
							if ((v150 < 65536u32)) {
								(v128, v129, v130, v131) = (v146, v145, v144, v150);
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
					v136 = bic_r(v10, v144);
					v138 = (!(if any(&v136) { false } else { v145 }));
					if v138 {
						{ let b = bits(&v10); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15.wrapping_add(384u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v162 = sub_r(v66, v67);
				if v138 {
					v165 = clt_r(v66, splat(v35 as u32));
					v166 = and_r(v10, v165);
					v167 = any(&v166);
					if v167 {
						'b54: {
							v176 = add64(splat64(v13 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v178 = ceq_r(v66, splat(0u32 as u32));
							v179 = and_r(v166, v178);
							v180 = (4294967295u32 as u64);
							v181 = bic_r(v166, v179);
							v182 = any(&v181);
							if v182 {
								v185 = sub_r(v66, splat(1u32 as u32));
								v186 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v181, v11, v12, v11, 0u32, v185);
								v189 = eq64(and_r(v186, splat64(1u64 as u64)), splat64(0u64 as u64));
								v190 = and_r(v181, v189);
								v192 = bsl_w(v190, cat_w(v185, R([vdupq_n_u32(0); 8])), splat64(v180 as u64));
								v193 = orr_r(v179, v190);
								v194 = bic_r(v181, v193);
								v195 = any(&v194);
								if v195 {
									v199 = lo::<8, 16>(shr64(v186, (2u64 as u32) % 64));
									v202 = cge_r(sub_r(v199, splat(1u32 as u32)), v66);
									v203 = and_r(v194, v202);
									v204 = bsl_w(v203, splat64(v180 as u64), v192);
									v205 = orr_r(v193, v203);
									v206 = bic_r(v194, v205);
									v207 = any(&v206);
									if v207 {
										v210 = sub_r(v66, v199);
										v213 = ne64(and_r(v186, splat64(2u64 as u64)), splat64(0u64 as u64));
										v214 = and_r(v206, v213);
										v215 = cat_w(v210, R([vdupq_n_u32(0); 8]));
										v216 = bsl_w(v214, v215, v204);
										v217 = orr_r(v205, v214);
										v218 = bic_r(v206, v217);
										v220 = ceq_r(v210, splat(0u32 as u32));
										v221 = and_r(v218, v220);
										v222 = bsl_w(v221, splat64(v180 as u64), v216);
										v223 = orr_r(v217, v221);
										v224 = bic_r(v218, v223);
										v227 = bsl_w(v224, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v215), v222);
										(v230, v231) = (v166, v227);
										break 'b54;
									} else {
										(v230, v231) = (v166, v204);
										break 'b54;
									}
								} else {
									(v230, v231) = (v166, v192);
									break 'b54;
								}
							} else {
								(v230, v231) = (v166, splat64(v180 as u64));
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v232 = any(&v230);
								if v232 {
									v237 = 1u64.wrapping_shl(32u64 as u32);
									v240 = ne64(and_r(v231, splat64(v237 as u64)), splat64(0u64 as u64));
									v241 = and_r(v230, v240);
									v242 = any(&v241);
									if v242 {
										'b77: {
											v245 = lo::<8, 16>(v231);
											v247 = ceq_r(v245, splat(0u32 as u32));
											v248 = and_r(v241, v247);
											v249 = bic_r(v241, v248);
											v250 = any(&v249);
											if v250 {
												v253 = sub_r(v245, splat(1u32 as u32));
												v254 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v249, v11, v12, v11, 0u32, v253);
												v257 = eq64(and_r(v254, splat64(1u64 as u64)), splat64(0u64 as u64));
												v258 = and_r(v249, v257);
												v260 = bsl_w(v258, cat_w(v253, R([vdupq_n_u32(0); 8])), splat64(v180 as u64));
												v261 = orr_r(v248, v258);
												v262 = bic_r(v249, v261);
												v263 = any(&v262);
												if v263 {
													v270 = lo::<8, 16>(shr64(v254, (2u64 as u32) % 64));
													v273 = cge_r(sub_r(v270, splat(1u32 as u32)), v245);
													v274 = and_r(v262, v273);
													v275 = bsl_w(v274, splat64(v180 as u64), v260);
													v276 = orr_r(v261, v274);
													v277 = bic_r(v262, v276);
													v278 = any(&v277);
													if v278 {
														v281 = sub_r(v245, v270);
														v284 = ne64(and_r(v254, splat64(2u64 as u64)), splat64(0u64 as u64));
														v285 = and_r(v277, v284);
														v286 = cat_w(v281, R([vdupq_n_u32(0); 8]));
														v287 = bsl_w(v285, v286, v275);
														v288 = orr_r(v276, v285);
														v289 = bic_r(v277, v288);
														v291 = ceq_r(v281, splat(0u32 as u32));
														v292 = and_r(v289, v291);
														v293 = bsl_w(v292, splat64(v180 as u64), v287);
														v294 = orr_r(v288, v292);
														v295 = bic_r(v289, v294);
														v297 = bsl_w(v295, orr_r(splat64(v237 as u64), v286), v293);
														v266 = v297;
														break 'b77;
													} else {
														v266 = v275;
														break 'b77;
													}
												} else {
													v266 = v260;
													break 'b77;
												}
											} else {
												v266 = splat64(v180 as u64);
												break 'b77;
											}
										}
										v267 = bsl_w(v241, v266, v231);
										(v230, v231) = (v241, v267);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v66, 4); let xs = words8((lo::<8, 16>(v231))); let ys = [0; 32]; let b = bits(&v166); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v170 = clt_r(v66, splat(v35 as u32));
						v171 = and_r(v10, v170);
						v172 = any(&v171);
						if v172 {
							'b57: {
								v301 = ceq_r(v66, splat(0u32 as u32));
								v302 = and_r(v171, v301);
								v303 = (4294967295u32 as u64);
								v304 = bic_r(v171, v302);
								v305 = any(&v304);
								if v305 {
									v314 = sub_r(v66, splat(1u32 as u32));
									v315 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v304, v11, v12, v11, 0u32, v314);
									v318 = eq64(and_r(v315, splat64(1u64 as u64)), splat64(0u64 as u64));
									v319 = and_r(v304, v318);
									v321 = bsl_w(v319, cat_w(v314, R([vdupq_n_u32(0); 8])), splat64(v303 as u64));
									v322 = orr_r(v302, v319);
									v323 = bic_r(v304, v322);
									v324 = any(&v323);
									if v324 {
										v345 = lo::<8, 16>(shr64(v315, (2u64 as u32) % 64));
										v348 = cge_r(sub_r(v345, splat(1u32 as u32)), v66);
										v349 = and_r(v323, v348);
										v350 = bsl_w(v349, splat64(v303 as u64), v321);
										v351 = orr_r(v322, v349);
										v352 = bic_r(v323, v351);
										v353 = any(&v352);
										if v353 {
											v356 = sub_r(v66, v345);
											v359 = ne64(and_r(v315, splat64(2u64 as u64)), splat64(0u64 as u64));
											v360 = and_r(v352, v359);
											v361 = cat_w(v356, R([vdupq_n_u32(0); 8]));
											v362 = bsl_w(v360, v361, v350);
											v363 = orr_r(v351, v360);
											v364 = bic_r(v352, v363);
											v366 = ceq_r(v356, splat(0u32 as u32));
											v367 = and_r(v364, v366);
											v368 = bsl_w(v367, splat64(v303 as u64), v362);
											v369 = orr_r(v363, v367);
											v370 = bic_r(v364, v369);
											v373 = bsl_w(v370, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v361), v368);
											v327 = v373;
											break 'b57;
										} else {
											v327 = v350;
											break 'b57;
										}
									} else {
										v327 = v321;
										break 'b57;
									}
								} else {
									v327 = splat64(v303 as u64);
									break 'b57;
								}
							}
							v329 = v327;
							v333 = ne64(and_r(v329, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
							v334 = bic_r(v171, v333);
							v335 = lo::<8, 16>(v329);
							v338 = bsl_r(v171, bsl_r(v334, v335, orr_r(splat(2147483648u32 as u32), v335)), splat(4294967295u32 as u32));
							{ let a = at(0u64.wrapping_add((v13 as u64)), v66, 4); let xs = words8(v338); let ys = [0; 32]; let b = bits(&v171); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							v308 = v338;
							break 'b51;
						} else {
							v308 = splat(4294967295u32 as u32);
							break 'b51;
						}
					}
					'b66: {
						v310 = ceq_r(v68, splat(31u32 as u32));
						v311 = and_r(v10, v310);
						v312 = any(&v311);
						if v312 {
							v376 = R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
							v379 = add64(splat64(v14 as u64), mul64(cat_w(v376, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let a = at(0u64.wrapping_add((v14 as u64)), v376, 4); let xs = words8(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))); let ys = [0; 32]; let b = bits(&v311); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v387 = cge_r(v66, splat(v35 as u32));
					v388 = and_r(v10, v387);
					v389 = bic_r(v10, v388);
					v390 = any(&v389);
					if v390 {
						(v394, v395, v396) = (v389, splat(0u32 as u32), v308);
						'l74: loop {
							'b84: {
								v397 = any(&v394);
								if v397 {
									'b85: {
										v409 = (words8(clt_r(v395, splat(7u32 as u32)))[first(&v394) & 31] != 0);
										if v409 {
											v413 = cne_r(and_r(v396, splat(2147483648u32 as u32)), splat(0u32 as u32));
											v416 = bsl_r(v394, and_r(v413, clt_r(v396, splat(4294967294u32 as u32))), splat(if v409 { u32::MAX } else { 0 }));
											v419 = v416;
											break 'b85;
										} else {
											v419 = splat(if v409 { u32::MAX } else { 0 });
											break 'b85;
										}
									}
									v420 = v419;
									v421 = and_r(v394, v420);
									v422 = any(&v421);
									if v422 {
										'b98: {
											v425 = and_r(v396, splat(2147483648u32.wrapping_sub(1u32) as u32));
											v426 = R(core::array::from_fn(|r| vshlq_u32(v425.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
											v430 = { let a = at(0u64.wrapping_add((v14 as u64)), v426, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v421); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v431 = cge_r(v425, v162);
											v438 = orr_r(v431, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v430.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v425.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32)));
											v439 = and_r(v421, v438);
											v440 = any(&v439);
											if v440 {
												v446 = { let a = at(0u64.wrapping_add((v13 as u64)), v425, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v439); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v447 = bsl_r(v439, v446, splat(4294967294u32 as u32));
												v450 = v447;
												break 'b98;
											} else {
												v450 = splat(4294967294u32 as u32);
												break 'b98;
											}
										}
										'b110: {
											v452 = ceq_r(v450, splat(4294967294u32 as u32));
											v453 = and_r(v421, v452);
											v454 = any(&v453);
											if v454 {
												'b115: {
													v457 = ceq_r(v425, splat(0u32 as u32));
													v458 = and_r(v453, v457);
													v459 = (4294967295u32 as u64);
													v460 = bic_r(v453, v458);
													v461 = any(&v460);
													if v461 {
														v469 = sub_r(v425, splat(1u32 as u32));
														v470 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v460, v11, v12, v11, 0u32, v469);
														v473 = eq64(and_r(v470, splat64(1u64 as u64)), splat64(0u64 as u64));
														v474 = and_r(v460, v473);
														v476 = bsl_w(v474, cat_w(v469, R([vdupq_n_u32(0); 8])), splat64(v459 as u64));
														v477 = orr_r(v458, v474);
														v478 = bic_r(v460, v477);
														v479 = any(&v478);
														if v479 {
															v494 = lo::<8, 16>(shr64(v470, (2u64 as u32) % 64));
															v497 = cge_r(sub_r(v494, splat(1u32 as u32)), v425);
															v498 = and_r(v478, v497);
															v499 = bsl_w(v498, splat64(v459 as u64), v476);
															v500 = orr_r(v477, v498);
															v501 = bic_r(v478, v500);
															v502 = any(&v501);
															if v502 {
																v505 = sub_r(v425, v494);
																v508 = ne64(and_r(v470, splat64(2u64 as u64)), splat64(0u64 as u64));
																v509 = and_r(v501, v508);
																v510 = cat_w(v505, R([vdupq_n_u32(0); 8]));
																v511 = bsl_w(v509, v510, v499);
																v512 = orr_r(v500, v509);
																v513 = bic_r(v501, v512);
																v515 = ceq_r(v505, splat(0u32 as u32));
																v516 = and_r(v513, v515);
																v517 = bsl_w(v516, splat64(v459 as u64), v511);
																v518 = orr_r(v512, v516);
																v519 = bic_r(v513, v518);
																v522 = bsl_w(v519, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v510), v517);
																v482 = v522;
																break 'b115;
															} else {
																v482 = v499;
																break 'b115;
															}
														} else {
															v482 = v476;
															break 'b115;
														}
													} else {
														v482 = splat64(v459 as u64);
														break 'b115;
													}
												}
												v486 = ne64(and_r(v482, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
												v487 = bic_r(v453, v486);
												v488 = lo::<8, 16>(v482);
												v491 = bsl_r(v453, bsl_r(v487, v488, orr_r(splat(2147483648u32 as u32), v488)), v450);
												v464 = v491;
												break 'b110;
											} else {
												v464 = v450;
												break 'b110;
											}
										}
										v465 = bsl_r(v421, v464, v396);
										v466 = bic_r(v421, v388);
										v467 = any(&v466);
										if v467 {
											v526 = bsl_r(v466, add_r(v395, splat(1u32 as u32)), v395);
											(v394, v395, v396) = (v466, v526, v465);
											continue 'l74;
										} else {
											v399 = v465;
											break 'b84;
										}
									} else {
										v399 = v396;
										break 'b84;
									}
								} else {
									v399 = v396;
									break 'b84;
								}
							}
							'b92: {
								v401 = cne_r(and_r(v399, splat(2147483648u32 as u32)), splat(0u32 as u32));
								v404 = and_r(v401, clt_r(v399, splat(4294967294u32 as u32)));
								v405 = and_r(v389, v404);
								v406 = any(&v405);
								if v406 {
									'b97: {
										v530 = and_r(v399, splat(2147483648u32.wrapping_sub(1u32) as u32));
										v532 = ceq_r(v530, splat(0u32 as u32));
										v533 = and_r(v405, v532);
										v534 = (4294967295u32 as u64);
										v535 = bic_r(v405, v533);
										v536 = any(&v535);
										if v536 {
											v545 = sub_r(v530, splat(1u32 as u32));
											v546 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v535, v11, v12, v11, 0u32, v545);
											v549 = eq64(and_r(v546, splat64(1u64 as u64)), splat64(0u64 as u64));
											v550 = and_r(v535, v549);
											v552 = bsl_w(v550, cat_w(v545, R([vdupq_n_u32(0); 8])), splat64(v534 as u64));
											v553 = orr_r(v533, v550);
											v554 = bic_r(v535, v553);
											v555 = any(&v554);
											if v555 {
												v559 = lo::<8, 16>(shr64(v546, (2u64 as u32) % 64));
												v562 = cge_r(sub_r(v559, splat(1u32 as u32)), v530);
												v563 = and_r(v554, v562);
												v564 = bsl_w(v563, splat64(v534 as u64), v552);
												v565 = orr_r(v553, v563);
												v566 = bic_r(v554, v565);
												v567 = any(&v566);
												if v567 {
													v570 = sub_r(v530, v559);
													v573 = ne64(and_r(v546, splat64(2u64 as u64)), splat64(0u64 as u64));
													v574 = and_r(v566, v573);
													v575 = cat_w(v570, R([vdupq_n_u32(0); 8]));
													v576 = bsl_w(v574, v575, v564);
													v577 = orr_r(v565, v574);
													v578 = bic_r(v566, v577);
													v580 = ceq_r(v570, splat(0u32 as u32));
													v581 = and_r(v578, v580);
													v582 = bsl_w(v581, splat64(v534 as u64), v576);
													v583 = orr_r(v577, v581);
													v584 = bic_r(v578, v583);
													v587 = bsl_w(v584, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v575), v582);
													(v590, v591) = (v405, v587);
													break 'b97;
												} else {
													(v590, v591) = (v405, v564);
													break 'b97;
												}
											} else {
												(v590, v591) = (v405, v552);
												break 'b97;
											}
										} else {
											(v590, v591) = (v405, splat64(v534 as u64));
											break 'b97;
										}
									}
									'l97: loop {
										'b107: {
											v592 = any(&v590);
											if v592 {
												v597 = 1u64.wrapping_shl(32u64 as u32);
												v600 = ne64(and_r(v591, splat64(v597 as u64)), splat64(0u64 as u64));
												v601 = and_r(v590, v600);
												v602 = any(&v601);
												if v602 {
													'b120: {
														v605 = lo::<8, 16>(v591);
														v607 = ceq_r(v605, splat(0u32 as u32));
														v608 = and_r(v601, v607);
														v609 = bic_r(v601, v608);
														v610 = any(&v609);
														if v610 {
															v613 = sub_r(v605, splat(1u32 as u32));
															v614 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v609, v11, v12, v11, 0u32, v613);
															v617 = eq64(and_r(v614, splat64(1u64 as u64)), splat64(0u64 as u64));
															v618 = and_r(v609, v617);
															v620 = bsl_w(v618, cat_w(v613, R([vdupq_n_u32(0); 8])), splat64(v534 as u64));
															v621 = orr_r(v608, v618);
															v622 = bic_r(v609, v621);
															v623 = any(&v622);
															if v623 {
																v630 = lo::<8, 16>(shr64(v614, (2u64 as u32) % 64));
																v633 = cge_r(sub_r(v630, splat(1u32 as u32)), v605);
																v634 = and_r(v622, v633);
																v635 = bsl_w(v634, splat64(v534 as u64), v620);
																v636 = orr_r(v621, v634);
																v637 = bic_r(v622, v636);
																v638 = any(&v637);
																if v638 {
																	v641 = sub_r(v605, v630);
																	v644 = ne64(and_r(v614, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v645 = and_r(v637, v644);
																	v646 = cat_w(v641, R([vdupq_n_u32(0); 8]));
																	v647 = bsl_w(v645, v646, v635);
																	v648 = orr_r(v636, v645);
																	v649 = bic_r(v637, v648);
																	v651 = ceq_r(v641, splat(0u32 as u32));
																	v652 = and_r(v649, v651);
																	v653 = bsl_w(v652, splat64(v534 as u64), v647);
																	v654 = orr_r(v648, v652);
																	v655 = bic_r(v649, v654);
																	v657 = bsl_w(v655, orr_r(splat64(v597 as u64), v646), v653);
																	v626 = v657;
																	break 'b120;
																} else {
																	v626 = v635;
																	break 'b120;
																}
															} else {
																v626 = v620;
																break 'b120;
															}
														} else {
															v626 = splat64(v534 as u64);
															break 'b120;
														}
													}
													v627 = bsl_w(v601, v626, v591);
													(v590, v591) = (v601, v627);
													continue 'l97;
												} else {
													break 'b107;
												}
											} else {
												break 'b107;
											}
										}
										v595 = bsl_r(v405, (lo::<8, 16>(v591)), v399);
										v539 = v595;
										break 'b92;
									}
								} else {
									v539 = v399;
									break 'b92;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v66, 4); let xs = words8(v539); let ys = [0; 32]; let b = bits(&v389); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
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
	let mut v128: R<8>;
	let mut v129: bool;
	let mut v130: R<8>;
	let mut v131: u32;
	let mut v108: R<8>;
	let mut v133: u32;
	let mut v123: R<8>;
	let mut v140: bool;
	let mut v141: R<8>;
	let mut v144: R<8>;
	let mut v145: bool;
	let mut v146: R<8>;
	let mut v147: bool;
	let mut v150: u32;
	let mut v136: R<8>;
	let mut v138: bool;
	let mut v159: R<8>;
	let mut v162: R<8>;
	let mut v165: R<8>;
	let mut v166: bool;
	let mut v169: R<8>;
	let mut v170: bool;
	let mut v174: R<16>;
	let mut v176: R<8>;
	let mut v177: R<8>;
	let mut v178: u64;
	let mut v179: R<8>;
	let mut v180: bool;
	let mut v299: R<8>;
	let mut v300: R<8>;
	let mut v301: u64;
	let mut v302: R<8>;
	let mut v303: bool;
	let mut v306: R<8>;
	let mut v183: R<8>;
	let mut v184: R<16>;
	let mut v187: R<8>;
	let mut v188: R<8>;
	let mut v190: R<16>;
	let mut v191: R<8>;
	let mut v192: R<8>;
	let mut v193: bool;
	let mut v228: R<8>;
	let mut v229: R<16>;
	let mut v311: R<8>;
	let mut v312: R<16>;
	let mut v315: R<8>;
	let mut v316: R<8>;
	let mut v318: R<16>;
	let mut v319: R<8>;
	let mut v320: R<8>;
	let mut v321: bool;
	let mut v324: R<16>;
	let mut v308: R<8>;
	let mut v309: bool;
	let mut v197: R<8>;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v202: R<16>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: bool;
	let mut v230: bool;
	let mut v342: R<8>;
	let mut v345: R<8>;
	let mut v346: R<8>;
	let mut v347: R<16>;
	let mut v348: R<8>;
	let mut v349: R<8>;
	let mut v350: bool;
	let mut v326: R<16>;
	let mut v330: R<8>;
	let mut v331: R<8>;
	let mut v332: R<8>;
	let mut v335: R<8>;
	let mut v339: R<8>;
	let mut v373: R<8>;
	let mut v376: R<16>;
	let mut v380: R<8>;
	let mut v208: R<8>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v213: R<16>;
	let mut v214: R<16>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: R<16>;
	let mut v221: R<8>;
	let mut v222: R<8>;
	let mut v225: R<16>;
	let mut v235: u64;
	let mut v238: R<8>;
	let mut v239: R<8>;
	let mut v240: bool;
	let mut v353: R<8>;
	let mut v356: R<8>;
	let mut v357: R<8>;
	let mut v358: R<16>;
	let mut v359: R<16>;
	let mut v360: R<8>;
	let mut v361: R<8>;
	let mut v363: R<8>;
	let mut v364: R<8>;
	let mut v365: R<16>;
	let mut v366: R<8>;
	let mut v367: R<8>;
	let mut v370: R<16>;
	let mut v384: R<8>;
	let mut v385: R<8>;
	let mut v386: bool;
	let mut v243: R<8>;
	let mut v245: R<8>;
	let mut v246: R<8>;
	let mut v247: R<8>;
	let mut v248: bool;
	let mut v233: R<8>;
	let mut v390: R<8>;
	let mut v391: R<8>;
	let mut v392: R<8>;
	let mut v251: R<8>;
	let mut v252: R<16>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v258: R<16>;
	let mut v259: R<8>;
	let mut v260: R<8>;
	let mut v261: bool;
	let mut v264: R<16>;
	let mut v393: bool;
	let mut v268: R<8>;
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: R<16>;
	let mut v274: R<8>;
	let mut v275: R<8>;
	let mut v276: bool;
	let mut v265: R<16>;
	let mut v405: bool;
	let mut v395: R<8>;
	let mut v279: R<8>;
	let mut v282: R<8>;
	let mut v283: R<8>;
	let mut v284: R<16>;
	let mut v285: R<16>;
	let mut v286: R<8>;
	let mut v287: R<8>;
	let mut v289: R<8>;
	let mut v290: R<8>;
	let mut v291: R<16>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v295: R<16>;
	let mut v409: R<8>;
	let mut v412: R<8>;
	let mut v415: R<8>;
	let mut v397: R<8>;
	let mut v400: R<8>;
	let mut v401: R<8>;
	let mut v402: bool;
	let mut v416: R<8>;
	let mut v417: R<8>;
	let mut v418: bool;
	let mut v526: R<8>;
	let mut v528: R<8>;
	let mut v529: R<8>;
	let mut v530: u64;
	let mut v531: R<8>;
	let mut v532: bool;
	let mut v535: R<8>;
	let mut v421: R<8>;
	let mut v422: R<8>;
	let mut v426: R<8>;
	let mut v427: R<8>;
	let mut v434: R<8>;
	let mut v435: R<8>;
	let mut v436: bool;
	let mut v541: R<8>;
	let mut v542: R<16>;
	let mut v545: R<8>;
	let mut v546: R<8>;
	let mut v548: R<16>;
	let mut v549: R<8>;
	let mut v550: R<8>;
	let mut v551: bool;
	let mut v586: R<8>;
	let mut v587: R<16>;
	let mut v539: R<8>;
	let mut v442: R<8>;
	let mut v443: R<8>;
	let mut v446: R<8>;
	let mut v555: R<8>;
	let mut v558: R<8>;
	let mut v559: R<8>;
	let mut v560: R<16>;
	let mut v561: R<8>;
	let mut v562: R<8>;
	let mut v563: bool;
	let mut v588: bool;
	let mut v448: R<8>;
	let mut v449: R<8>;
	let mut v450: bool;
	let mut v566: R<8>;
	let mut v569: R<8>;
	let mut v570: R<8>;
	let mut v571: R<16>;
	let mut v572: R<16>;
	let mut v573: R<8>;
	let mut v574: R<8>;
	let mut v576: R<8>;
	let mut v577: R<8>;
	let mut v578: R<16>;
	let mut v579: R<8>;
	let mut v580: R<8>;
	let mut v583: R<16>;
	let mut v593: u64;
	let mut v596: R<8>;
	let mut v597: R<8>;
	let mut v598: bool;
	let mut v453: R<8>;
	let mut v454: R<8>;
	let mut v455: u64;
	let mut v456: R<8>;
	let mut v457: bool;
	let mut v460: R<8>;
	let mut v601: R<8>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: R<8>;
	let mut v606: bool;
	let mut v591: R<8>;
	let mut v465: R<8>;
	let mut v466: R<16>;
	let mut v469: R<8>;
	let mut v470: R<8>;
	let mut v472: R<16>;
	let mut v473: R<8>;
	let mut v474: R<8>;
	let mut v475: bool;
	let mut v478: R<16>;
	let mut v461: R<8>;
	let mut v462: R<8>;
	let mut v463: bool;
	let mut v609: R<8>;
	let mut v610: R<16>;
	let mut v613: R<8>;
	let mut v614: R<8>;
	let mut v616: R<16>;
	let mut v617: R<8>;
	let mut v618: R<8>;
	let mut v619: bool;
	let mut v622: R<16>;
	let mut v490: R<8>;
	let mut v493: R<8>;
	let mut v494: R<8>;
	let mut v495: R<16>;
	let mut v496: R<8>;
	let mut v497: R<8>;
	let mut v498: bool;
	let mut v482: R<8>;
	let mut v483: R<8>;
	let mut v484: R<8>;
	let mut v487: R<8>;
	let mut v522: R<8>;
	let mut v626: R<8>;
	let mut v629: R<8>;
	let mut v630: R<8>;
	let mut v631: R<16>;
	let mut v632: R<8>;
	let mut v633: R<8>;
	let mut v634: bool;
	let mut v623: R<16>;
	let mut v501: R<8>;
	let mut v504: R<8>;
	let mut v505: R<8>;
	let mut v506: R<16>;
	let mut v507: R<16>;
	let mut v508: R<8>;
	let mut v509: R<8>;
	let mut v511: R<8>;
	let mut v512: R<8>;
	let mut v513: R<16>;
	let mut v514: R<8>;
	let mut v515: R<8>;
	let mut v518: R<16>;
	let mut v637: R<8>;
	let mut v640: R<8>;
	let mut v641: R<8>;
	let mut v642: R<16>;
	let mut v643: R<16>;
	let mut v644: R<8>;
	let mut v645: R<8>;
	let mut v647: R<8>;
	let mut v648: R<8>;
	let mut v649: R<16>;
	let mut v650: R<8>;
	let mut v651: R<8>;
	let mut v653: R<16>;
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
									v123 = bsl_r(v112, add_r(v104, splat(1u32 as u32)), v104);
									(v103, v104) = (v112, v123);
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
			(v128, v129, v130, v131) = (v10, v29, v22, 0u32);
			'l25: loop {
				'b30: {
					v133 = (if any(&v128) { AtomicU32::from_ptr((v72.wrapping_add(128u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					if ((v133 >= v75)) {
						v140 = if any(&v128) { true } else { v129 };
						v141 = orr_r(v130, v128);
						(v144, v145) = (v141, v140);
						break 'b30;
					} else {
						(v144, v145) = (v130, v129);
						break 'b30;
					}
				}
				'b35: {
					v146 = bic_r(v128, v144);
					v147 = any(&v146);
					if v147 {
						v150 = if any(&v146) { v131.wrapping_add(1u32) } else { v131 };
						if v147 {
							if ((v150 < 65536u32)) {
								(v128, v129, v130, v131) = (v146, v145, v144, v150);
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
					v136 = bic_r(v10, v144);
					v138 = (!(if any(&v136) { false } else { v145 }));
					if v138 {
						{ let b = bits(&v10); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15.wrapping_add(384u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v162 = sub_r(v66, v67);
				if v138 {
					v165 = clt_r(v66, splat(v35 as u32));
					v166 = any(&v165);
					if v166 {
						'b54: {
							v174 = add64(splat64(v13 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v176 = ceq_r(v66, splat(0u32 as u32));
							v177 = and_r(v165, v176);
							v178 = (4294967295u32 as u64);
							v179 = bic_r(v165, v177);
							v180 = any(&v179);
							if v180 {
								v183 = sub_r(v66, splat(1u32 as u32));
								v184 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v179, v11, v12, v11, 0u32, v183);
								v187 = eq64(and_r(v184, splat64(1u64 as u64)), splat64(0u64 as u64));
								v188 = and_r(v179, v187);
								v190 = bsl_w(v188, cat_w(v183, R([vdupq_n_u32(0); 8])), splat64(v178 as u64));
								v191 = orr_r(v177, v188);
								v192 = bic_r(v179, v191);
								v193 = any(&v192);
								if v193 {
									v197 = lo::<8, 16>(shr64(v184, (2u64 as u32) % 64));
									v200 = cge_r(sub_r(v197, splat(1u32 as u32)), v66);
									v201 = and_r(v192, v200);
									v202 = bsl_w(v201, splat64(v178 as u64), v190);
									v203 = orr_r(v191, v201);
									v204 = bic_r(v192, v203);
									v205 = any(&v204);
									if v205 {
										v208 = sub_r(v66, v197);
										v211 = ne64(and_r(v184, splat64(2u64 as u64)), splat64(0u64 as u64));
										v212 = and_r(v204, v211);
										v213 = cat_w(v208, R([vdupq_n_u32(0); 8]));
										v214 = bsl_w(v212, v213, v202);
										v215 = orr_r(v203, v212);
										v216 = bic_r(v204, v215);
										v218 = ceq_r(v208, splat(0u32 as u32));
										v219 = and_r(v216, v218);
										v220 = bsl_w(v219, splat64(v178 as u64), v214);
										v221 = orr_r(v215, v219);
										v222 = bic_r(v216, v221);
										v225 = bsl_w(v222, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v213), v220);
										(v228, v229) = (v165, v225);
										break 'b54;
									} else {
										(v228, v229) = (v165, v202);
										break 'b54;
									}
								} else {
									(v228, v229) = (v165, v190);
									break 'b54;
								}
							} else {
								(v228, v229) = (v165, splat64(v178 as u64));
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v230 = any(&v228);
								if v230 {
									v235 = 1u64.wrapping_shl(32u64 as u32);
									v238 = ne64(and_r(v229, splat64(v235 as u64)), splat64(0u64 as u64));
									v239 = and_r(v228, v238);
									v240 = any(&v239);
									if v240 {
										'b77: {
											v243 = lo::<8, 16>(v229);
											v245 = ceq_r(v243, splat(0u32 as u32));
											v246 = and_r(v239, v245);
											v247 = bic_r(v239, v246);
											v248 = any(&v247);
											if v248 {
												v251 = sub_r(v243, splat(1u32 as u32));
												v252 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v247, v11, v12, v11, 0u32, v251);
												v255 = eq64(and_r(v252, splat64(1u64 as u64)), splat64(0u64 as u64));
												v256 = and_r(v247, v255);
												v258 = bsl_w(v256, cat_w(v251, R([vdupq_n_u32(0); 8])), splat64(v178 as u64));
												v259 = orr_r(v246, v256);
												v260 = bic_r(v247, v259);
												v261 = any(&v260);
												if v261 {
													v268 = lo::<8, 16>(shr64(v252, (2u64 as u32) % 64));
													v271 = cge_r(sub_r(v268, splat(1u32 as u32)), v243);
													v272 = and_r(v260, v271);
													v273 = bsl_w(v272, splat64(v178 as u64), v258);
													v274 = orr_r(v259, v272);
													v275 = bic_r(v260, v274);
													v276 = any(&v275);
													if v276 {
														v279 = sub_r(v243, v268);
														v282 = ne64(and_r(v252, splat64(2u64 as u64)), splat64(0u64 as u64));
														v283 = and_r(v275, v282);
														v284 = cat_w(v279, R([vdupq_n_u32(0); 8]));
														v285 = bsl_w(v283, v284, v273);
														v286 = orr_r(v274, v283);
														v287 = bic_r(v275, v286);
														v289 = ceq_r(v279, splat(0u32 as u32));
														v290 = and_r(v287, v289);
														v291 = bsl_w(v290, splat64(v178 as u64), v285);
														v292 = orr_r(v286, v290);
														v293 = bic_r(v287, v292);
														v295 = bsl_w(v293, orr_r(splat64(v235 as u64), v284), v291);
														v264 = v295;
														break 'b77;
													} else {
														v264 = v273;
														break 'b77;
													}
												} else {
													v264 = v258;
													break 'b77;
												}
											} else {
												v264 = splat64(v178 as u64);
												break 'b77;
											}
										}
										v265 = bsl_w(v239, v264, v229);
										(v228, v229) = (v239, v265);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v66, 4); let xs = words8((lo::<8, 16>(v229))); let ys = [0; 32]; let b = bits(&v165); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v169 = clt_r(v66, splat(v35 as u32));
						v170 = any(&v169);
						if v170 {
							'b57: {
								v299 = ceq_r(v66, splat(0u32 as u32));
								v300 = and_r(v169, v299);
								v301 = (4294967295u32 as u64);
								v302 = bic_r(v169, v300);
								v303 = any(&v302);
								if v303 {
									v311 = sub_r(v66, splat(1u32 as u32));
									v312 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v302, v11, v12, v11, 0u32, v311);
									v315 = eq64(and_r(v312, splat64(1u64 as u64)), splat64(0u64 as u64));
									v316 = and_r(v302, v315);
									v318 = bsl_w(v316, cat_w(v311, R([vdupq_n_u32(0); 8])), splat64(v301 as u64));
									v319 = orr_r(v300, v316);
									v320 = bic_r(v302, v319);
									v321 = any(&v320);
									if v321 {
										v342 = lo::<8, 16>(shr64(v312, (2u64 as u32) % 64));
										v345 = cge_r(sub_r(v342, splat(1u32 as u32)), v66);
										v346 = and_r(v320, v345);
										v347 = bsl_w(v346, splat64(v301 as u64), v318);
										v348 = orr_r(v319, v346);
										v349 = bic_r(v320, v348);
										v350 = any(&v349);
										if v350 {
											v353 = sub_r(v66, v342);
											v356 = ne64(and_r(v312, splat64(2u64 as u64)), splat64(0u64 as u64));
											v357 = and_r(v349, v356);
											v358 = cat_w(v353, R([vdupq_n_u32(0); 8]));
											v359 = bsl_w(v357, v358, v347);
											v360 = orr_r(v348, v357);
											v361 = bic_r(v349, v360);
											v363 = ceq_r(v353, splat(0u32 as u32));
											v364 = and_r(v361, v363);
											v365 = bsl_w(v364, splat64(v301 as u64), v359);
											v366 = orr_r(v360, v364);
											v367 = bic_r(v361, v366);
											v370 = bsl_w(v367, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v358), v365);
											v324 = v370;
											break 'b57;
										} else {
											v324 = v347;
											break 'b57;
										}
									} else {
										v324 = v318;
										break 'b57;
									}
								} else {
									v324 = splat64(v301 as u64);
									break 'b57;
								}
							}
							v326 = v324;
							v330 = ne64(and_r(v326, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
							v331 = bic_r(v169, v330);
							v332 = lo::<8, 16>(v326);
							v335 = bsl_r(v169, bsl_r(v331, v332, orr_r(splat(2147483648u32 as u32), v332)), splat(4294967295u32 as u32));
							{ let a = at(0u64.wrapping_add((v13 as u64)), v66, 4); let xs = words8(v335); let ys = [0; 32]; let b = bits(&v169); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							v306 = v335;
							break 'b51;
						} else {
							v306 = splat(4294967295u32 as u32);
							break 'b51;
						}
					}
					'b66: {
						v308 = ceq_r(v68, splat(31u32 as u32));
						v309 = any(&v308);
						if v309 {
							v373 = R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
							v376 = add64(splat64(v14 as u64), mul64(cat_w(v373, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let a = at(0u64.wrapping_add((v14 as u64)), v373, 4); let xs = words8(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))); let ys = [0; 32]; let b = bits(&v308); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v384 = cge_r(v66, splat(v35 as u32));
					v385 = bic_r(v10, v384);
					v386 = any(&v385);
					if v386 {
						(v390, v391, v392) = (v385, splat(0u32 as u32), v306);
						'l74: loop {
							'b84: {
								v393 = any(&v390);
								if v393 {
									'b85: {
										v405 = (words8(clt_r(v391, splat(7u32 as u32)))[first(&v390) & 31] != 0);
										if v405 {
											v409 = cne_r(and_r(v392, splat(2147483648u32 as u32)), splat(0u32 as u32));
											v412 = bsl_r(v390, and_r(v409, clt_r(v392, splat(4294967294u32 as u32))), splat(if v405 { u32::MAX } else { 0 }));
											v415 = v412;
											break 'b85;
										} else {
											v415 = splat(if v405 { u32::MAX } else { 0 });
											break 'b85;
										}
									}
									v416 = v415;
									v417 = and_r(v390, v416);
									v418 = any(&v417);
									if v418 {
										'b98: {
											v421 = and_r(v392, splat(2147483648u32.wrapping_sub(1u32) as u32));
											v422 = R(core::array::from_fn(|r| vshlq_u32(v421.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
											v426 = { let a = at(0u64.wrapping_add((v14 as u64)), v422, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v417); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v427 = cge_r(v421, v162);
											v434 = orr_r(v427, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v426.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v421.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32)));
											v435 = and_r(v417, v434);
											v436 = any(&v435);
											if v436 {
												v442 = { let a = at(0u64.wrapping_add((v13 as u64)), v421, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v435); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v443 = bsl_r(v435, v442, splat(4294967294u32 as u32));
												v446 = v443;
												break 'b98;
											} else {
												v446 = splat(4294967294u32 as u32);
												break 'b98;
											}
										}
										'b110: {
											v448 = ceq_r(v446, splat(4294967294u32 as u32));
											v449 = and_r(v417, v448);
											v450 = any(&v449);
											if v450 {
												'b115: {
													v453 = ceq_r(v421, splat(0u32 as u32));
													v454 = and_r(v449, v453);
													v455 = (4294967295u32 as u64);
													v456 = bic_r(v449, v454);
													v457 = any(&v456);
													if v457 {
														v465 = sub_r(v421, splat(1u32 as u32));
														v466 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v456, v11, v12, v11, 0u32, v465);
														v469 = eq64(and_r(v466, splat64(1u64 as u64)), splat64(0u64 as u64));
														v470 = and_r(v456, v469);
														v472 = bsl_w(v470, cat_w(v465, R([vdupq_n_u32(0); 8])), splat64(v455 as u64));
														v473 = orr_r(v454, v470);
														v474 = bic_r(v456, v473);
														v475 = any(&v474);
														if v475 {
															v490 = lo::<8, 16>(shr64(v466, (2u64 as u32) % 64));
															v493 = cge_r(sub_r(v490, splat(1u32 as u32)), v421);
															v494 = and_r(v474, v493);
															v495 = bsl_w(v494, splat64(v455 as u64), v472);
															v496 = orr_r(v473, v494);
															v497 = bic_r(v474, v496);
															v498 = any(&v497);
															if v498 {
																v501 = sub_r(v421, v490);
																v504 = ne64(and_r(v466, splat64(2u64 as u64)), splat64(0u64 as u64));
																v505 = and_r(v497, v504);
																v506 = cat_w(v501, R([vdupq_n_u32(0); 8]));
																v507 = bsl_w(v505, v506, v495);
																v508 = orr_r(v496, v505);
																v509 = bic_r(v497, v508);
																v511 = ceq_r(v501, splat(0u32 as u32));
																v512 = and_r(v509, v511);
																v513 = bsl_w(v512, splat64(v455 as u64), v507);
																v514 = orr_r(v508, v512);
																v515 = bic_r(v509, v514);
																v518 = bsl_w(v515, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v506), v513);
																v478 = v518;
																break 'b115;
															} else {
																v478 = v495;
																break 'b115;
															}
														} else {
															v478 = v472;
															break 'b115;
														}
													} else {
														v478 = splat64(v455 as u64);
														break 'b115;
													}
												}
												v482 = ne64(and_r(v478, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
												v483 = bic_r(v449, v482);
												v484 = lo::<8, 16>(v478);
												v487 = bsl_r(v449, bsl_r(v483, v484, orr_r(splat(2147483648u32 as u32), v484)), v446);
												v460 = v487;
												break 'b110;
											} else {
												v460 = v446;
												break 'b110;
											}
										}
										v461 = bsl_r(v417, v460, v392);
										v462 = bic_r(v417, v384);
										v463 = any(&v462);
										if v463 {
											v522 = bsl_r(v462, add_r(v391, splat(1u32 as u32)), v391);
											(v390, v391, v392) = (v462, v522, v461);
											continue 'l74;
										} else {
											v395 = v461;
											break 'b84;
										}
									} else {
										v395 = v392;
										break 'b84;
									}
								} else {
									v395 = v392;
									break 'b84;
								}
							}
							'b92: {
								v397 = cne_r(and_r(v395, splat(2147483648u32 as u32)), splat(0u32 as u32));
								v400 = and_r(v397, clt_r(v395, splat(4294967294u32 as u32)));
								v401 = and_r(v385, v400);
								v402 = any(&v401);
								if v402 {
									'b97: {
										v526 = and_r(v395, splat(2147483648u32.wrapping_sub(1u32) as u32));
										v528 = ceq_r(v526, splat(0u32 as u32));
										v529 = and_r(v401, v528);
										v530 = (4294967295u32 as u64);
										v531 = bic_r(v401, v529);
										v532 = any(&v531);
										if v532 {
											v541 = sub_r(v526, splat(1u32 as u32));
											v542 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v531, v11, v12, v11, 0u32, v541);
											v545 = eq64(and_r(v542, splat64(1u64 as u64)), splat64(0u64 as u64));
											v546 = and_r(v531, v545);
											v548 = bsl_w(v546, cat_w(v541, R([vdupq_n_u32(0); 8])), splat64(v530 as u64));
											v549 = orr_r(v529, v546);
											v550 = bic_r(v531, v549);
											v551 = any(&v550);
											if v551 {
												v555 = lo::<8, 16>(shr64(v542, (2u64 as u32) % 64));
												v558 = cge_r(sub_r(v555, splat(1u32 as u32)), v526);
												v559 = and_r(v550, v558);
												v560 = bsl_w(v559, splat64(v530 as u64), v548);
												v561 = orr_r(v549, v559);
												v562 = bic_r(v550, v561);
												v563 = any(&v562);
												if v563 {
													v566 = sub_r(v526, v555);
													v569 = ne64(and_r(v542, splat64(2u64 as u64)), splat64(0u64 as u64));
													v570 = and_r(v562, v569);
													v571 = cat_w(v566, R([vdupq_n_u32(0); 8]));
													v572 = bsl_w(v570, v571, v560);
													v573 = orr_r(v561, v570);
													v574 = bic_r(v562, v573);
													v576 = ceq_r(v566, splat(0u32 as u32));
													v577 = and_r(v574, v576);
													v578 = bsl_w(v577, splat64(v530 as u64), v572);
													v579 = orr_r(v573, v577);
													v580 = bic_r(v574, v579);
													v583 = bsl_w(v580, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v571), v578);
													(v586, v587) = (v401, v583);
													break 'b97;
												} else {
													(v586, v587) = (v401, v560);
													break 'b97;
												}
											} else {
												(v586, v587) = (v401, v548);
												break 'b97;
											}
										} else {
											(v586, v587) = (v401, splat64(v530 as u64));
											break 'b97;
										}
									}
									'l97: loop {
										'b107: {
											v588 = any(&v586);
											if v588 {
												v593 = 1u64.wrapping_shl(32u64 as u32);
												v596 = ne64(and_r(v587, splat64(v593 as u64)), splat64(0u64 as u64));
												v597 = and_r(v586, v596);
												v598 = any(&v597);
												if v598 {
													'b120: {
														v601 = lo::<8, 16>(v587);
														v603 = ceq_r(v601, splat(0u32 as u32));
														v604 = and_r(v597, v603);
														v605 = bic_r(v597, v604);
														v606 = any(&v605);
														if v606 {
															v609 = sub_r(v601, splat(1u32 as u32));
															v610 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v605, v11, v12, v11, 0u32, v609);
															v613 = eq64(and_r(v610, splat64(1u64 as u64)), splat64(0u64 as u64));
															v614 = and_r(v605, v613);
															v616 = bsl_w(v614, cat_w(v609, R([vdupq_n_u32(0); 8])), splat64(v530 as u64));
															v617 = orr_r(v604, v614);
															v618 = bic_r(v605, v617);
															v619 = any(&v618);
															if v619 {
																v626 = lo::<8, 16>(shr64(v610, (2u64 as u32) % 64));
																v629 = cge_r(sub_r(v626, splat(1u32 as u32)), v601);
																v630 = and_r(v618, v629);
																v631 = bsl_w(v630, splat64(v530 as u64), v616);
																v632 = orr_r(v617, v630);
																v633 = bic_r(v618, v632);
																v634 = any(&v633);
																if v634 {
																	v637 = sub_r(v601, v626);
																	v640 = ne64(and_r(v610, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v641 = and_r(v633, v640);
																	v642 = cat_w(v637, R([vdupq_n_u32(0); 8]));
																	v643 = bsl_w(v641, v642, v631);
																	v644 = orr_r(v632, v641);
																	v645 = bic_r(v633, v644);
																	v647 = ceq_r(v637, splat(0u32 as u32));
																	v648 = and_r(v645, v647);
																	v649 = bsl_w(v648, splat64(v530 as u64), v643);
																	v650 = orr_r(v644, v648);
																	v651 = bic_r(v645, v650);
																	v653 = bsl_w(v651, orr_r(splat64(v593 as u64), v642), v649);
																	v622 = v653;
																	break 'b120;
																} else {
																	v622 = v631;
																	break 'b120;
																}
															} else {
																v622 = v616;
																break 'b120;
															}
														} else {
															v622 = splat64(v530 as u64);
															break 'b120;
														}
													}
													v623 = bsl_w(v597, v622, v587);
													(v586, v587) = (v597, v623);
													continue 'l97;
												} else {
													break 'b107;
												}
											} else {
												break 'b107;
											}
										}
										v591 = bsl_r(v401, (lo::<8, 16>(v587)), v395);
										v535 = v591;
										break 'b92;
									}
								} else {
									v535 = v395;
									break 'b92;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v66, 4); let xs = words8(v535); let ys = [0; 32]; let b = bits(&v385); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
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
