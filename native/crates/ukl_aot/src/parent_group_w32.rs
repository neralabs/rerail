//! `parent_group` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// `parent_group`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_p0(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v14: u64;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v56: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v61: u64;
	let mut v62: R<8>;
	let mut v63: bool;
	let mut v66: R<8>;
	let mut v78: R<8>;
	let mut v79: R<16>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v85: R<16>;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v88: bool;
	let mut v91: R<16>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: bool;
	let mut v103: R<8>;
	let mut v106: R<8>;
	let mut v107: R<8>;
	let mut v108: R<16>;
	let mut v109: R<8>;
	let mut v110: R<8>;
	let mut v111: bool;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v100: R<8>;
	let mut v114: R<8>;
	let mut v117: R<8>;
	let mut v118: R<8>;
	let mut v119: R<16>;
	let mut v120: R<16>;
	let mut v121: R<8>;
	let mut v122: R<8>;
	let mut v124: R<8>;
	let mut v125: R<8>;
	let mut v126: R<16>;
	let mut v127: R<8>;
	let mut v128: R<8>;
	let mut v131: R<16>;
	'b5: {
		v4 = k;
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as u64);
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (cx.tg as u64).wrapping_add(0);
		v19 = (((v8 as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v22 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v26 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 >= v26)) {
				return 4294967295;
			} else {
				v31 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v36 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v31 >= v36)) {
					return 4294967295;
				} else {
					v40 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v45 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v40 >= v45)) {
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
		v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v51 = iota(cx.lid0);
		v52 = sub_r(v50, v51);
		v54 = clt_r(v50, splat(v19 as u32));
		v55 = and_r(v4, v54);
		v56 = any(&v55);
		if v56 {
			'b17: {
				v59 = ceq_r(v50, splat(0u32 as u32));
				v60 = and_r(v55, v59);
				v61 = (4294967295u32 as u64);
				v62 = bic_r(v55, v60);
				v63 = any(&v62);
				if v63 {
					v78 = sub_r(v50, splat(1u32 as u32));
					v79 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v62, v5, v6, v5, 0u32, v78);
					v82 = eq64(and_r(v79, splat64(1u64 as u64)), splat64(0u64 as u64));
					v83 = and_r(v62, v82);
					v85 = bsl_w(v83, cat_w(v78, R([vdupq_n_u32(0); 8])), splat64(v61 as u64));
					v86 = orr_r(v60, v83);
					v87 = bic_r(v62, v86);
					v88 = any(&v87);
					if v88 {
						v103 = lo::<8, 16>(shr64(v79, (2u64 as u32) % 64));
						v106 = cge_r(sub_r(v103, splat(1u32 as u32)), v50);
						v107 = and_r(v87, v106);
						v108 = bsl_w(v107, splat64(v61 as u64), v85);
						v109 = orr_r(v86, v107);
						v110 = bic_r(v87, v109);
						v111 = any(&v110);
						if v111 {
							v114 = sub_r(v50, v103);
							v117 = ne64(and_r(v79, splat64(2u64 as u64)), splat64(0u64 as u64));
							v118 = and_r(v110, v117);
							v119 = cat_w(v114, R([vdupq_n_u32(0); 8]));
							v120 = bsl_w(v118, v119, v108);
							v121 = orr_r(v109, v118);
							v122 = bic_r(v110, v121);
							v124 = ceq_r(v114, splat(0u32 as u32));
							v125 = and_r(v122, v124);
							v126 = bsl_w(v125, splat64(v61 as u64), v120);
							v127 = orr_r(v121, v125);
							v128 = bic_r(v122, v127);
							v131 = bsl_w(v128, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v119), v126);
							v91 = v131;
							break 'b17;
						} else {
							v91 = v108;
							break 'b17;
						}
					} else {
						v91 = v85;
						break 'b17;
					}
				} else {
					v91 = splat64(v61 as u64);
					break 'b17;
				}
			}
			v95 = ne64(and_r(v91, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
			v96 = bic_r(v55, v95);
			v97 = lo::<8, 16>(v91);
			v100 = bsl_r(v55, bsl_r(v96, v97, orr_r(splat(2147483648u32 as u32), v97)), splat(4294967295u32 as u32));
			v66 = v100;
			break 'b14;
		} else {
			v66 = splat(4294967295u32 as u32);
			break 'b14;
		}
	}
	stj_u32(v4, v66, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(((((cx.lid0 as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
	(st.add(16) as *mut R<8>).write_unaligned(v4);
	(st.add(144) as *mut u32).write_unaligned(v19);
	(st.add(160) as *mut R<8>).write_unaligned(v52);
	(st.add(288) as *mut R<8>).write_unaligned(v66);
	return 1;
}

/// `parent_group`'s region 1 (Split(71, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_p1(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let mut v4: R<8>;
	let mut v19: u32;
	let mut v52: R<8>;
	let mut v66: R<8>;
	let mut v50: R<8>;
	let mut v14: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: bool;
	let mut v136: R<8>;
	let mut v137: R<8>;
	let mut v138: R<8>;
	let mut v139: bool;
	let mut v151: bool;
	let mut v141: R<8>;
	let mut v155: R<8>;
	let mut v158: R<8>;
	let mut v142: R<8>;
	let mut v146: R<8>;
	let mut v147: R<8>;
	let mut v148: bool;
	let mut v161: R<8>;
	let mut v163: R<8>;
	let mut v166: R<8>;
	let mut v167: R<8>;
	let mut v168: bool;
	let mut v185: R<8>;
	let mut v187: R<8>;
	let mut v188: R<8>;
	let mut v189: u64;
	let mut v190: R<8>;
	let mut v191: bool;
	let mut v194: R<8>;
	let mut v170: R<8>;
	let mut v174: R<8>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v177: bool;
	let mut v200: R<8>;
	let mut v201: R<16>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v207: R<16>;
	let mut v208: R<8>;
	let mut v209: R<8>;
	let mut v210: bool;
	let mut v245: R<8>;
	let mut v246: R<16>;
	let mut v181: R<8>;
	let mut v214: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<16>;
	let mut v220: R<8>;
	let mut v221: R<8>;
	let mut v222: bool;
	let mut v247: bool;
	let mut v225: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<16>;
	let mut v231: R<16>;
	let mut v232: R<8>;
	let mut v233: R<8>;
	let mut v235: R<8>;
	let mut v236: R<8>;
	let mut v237: R<16>;
	let mut v238: R<8>;
	let mut v239: R<8>;
	let mut v242: R<16>;
	let mut v252: u64;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: bool;
	let mut v260: R<8>;
	let mut v262: R<8>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: bool;
	let mut v250: R<8>;
	let mut v268: R<8>;
	let mut v269: R<16>;
	let mut v272: R<8>;
	let mut v273: R<8>;
	let mut v275: R<16>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: bool;
	let mut v281: R<16>;
	let mut v285: R<8>;
	let mut v288: R<8>;
	let mut v289: R<8>;
	let mut v290: R<16>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: bool;
	let mut v282: R<16>;
	let mut v296: R<8>;
	let mut v299: R<8>;
	let mut v300: R<8>;
	let mut v301: R<16>;
	let mut v302: R<16>;
	let mut v303: R<8>;
	let mut v304: R<8>;
	let mut v306: R<8>;
	let mut v307: R<8>;
	let mut v308: R<16>;
	let mut v309: R<8>;
	let mut v310: R<8>;
	let mut v312: R<16>;
	v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v14 = (cx.tg as u64).wrapping_add(0);
	v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
	v4 = (st.add(16) as *const R<8>).read_unaligned();
	v19 = (st.add(144) as *const u32).read_unaligned();
	v52 = (st.add(160) as *const R<8>).read_unaligned();
	v66 = (st.add(288) as *const R<8>).read_unaligned();
	v73 = cge_r(v50, splat(v19 as u32));
	v74 = and_r(v4, v73);
	v75 = bic_r(v4, v74);
	v76 = any(&v75);
	if v76 {
		(v136, v137, v138) = (v75, splat(0u32 as u32), v66);
		'l3: loop {
			'b8: {
				v139 = any(&v136);
				if v139 {
					'b9: {
						v151 = (words8(clt_r(v137, splat(7u32 as u32)))[first(&v136) & 31] != 0);
						if v151 {
							v155 = bsl_r(v136, cne_r(v138, splat(4294967295u32 as u32)), splat(if v151 { u32::MAX } else { 0 }));
							v158 = v155;
							break 'b9;
						} else {
							v158 = splat(if v151 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v161 = and_r(v158, cne_r(and_r(v138, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v163 = and_r(v138, splat(2147483648u32.wrapping_sub(1u32) as u32));
					v166 = and_r(v161, cge_r(v163, v52));
					v167 = and_r(v136, v166);
					v168 = any(&v167);
					if v168 {
						v170 = sub_r(v163, v52);
						v174 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v167, v170), 4);
						v175 = bsl_r(v167, v174, v138);
						v176 = bic_r(v167, v74);
						v177 = any(&v176);
						if v177 {
							v181 = bsl_r(v176, add_r(v137, splat(1u32 as u32)), v137);
							(v136, v137, v138) = (v176, v181, v175);
							continue 'l3;
						} else {
							v141 = v175;
							break 'b8;
						}
					} else {
						v141 = v138;
						break 'b8;
					}
				} else {
					v141 = v138;
					break 'b8;
				}
			}
			'b16: {
				v142 = cne_r(v141, splat(4294967295u32 as u32));
				v146 = and_r(v142, cne_r(and_r(v141, splat(2147483648u32 as u32)), splat(0u32 as u32)));
				v147 = and_r(v75, v146);
				v148 = any(&v147);
				if v148 {
					'b21: {
						v185 = and_r(v141, splat(2147483648u32.wrapping_sub(1u32) as u32));
						v187 = ceq_r(v185, splat(0u32 as u32));
						v188 = and_r(v147, v187);
						v189 = (4294967295u32 as u64);
						v190 = bic_r(v147, v188);
						v191 = any(&v190);
						if v191 {
							v200 = sub_r(v185, splat(1u32 as u32));
							v201 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v190, v5, v6, v5, 0u32, v200);
							v204 = eq64(and_r(v201, splat64(1u64 as u64)), splat64(0u64 as u64));
							v205 = and_r(v190, v204);
							v207 = bsl_w(v205, cat_w(v200, R([vdupq_n_u32(0); 8])), splat64(v189 as u64));
							v208 = orr_r(v188, v205);
							v209 = bic_r(v190, v208);
							v210 = any(&v209);
							if v210 {
								v214 = lo::<8, 16>(shr64(v201, (2u64 as u32) % 64));
								v217 = cge_r(sub_r(v214, splat(1u32 as u32)), v185);
								v218 = and_r(v209, v217);
								v219 = bsl_w(v218, splat64(v189 as u64), v207);
								v220 = orr_r(v208, v218);
								v221 = bic_r(v209, v220);
								v222 = any(&v221);
								if v222 {
									v225 = sub_r(v185, v214);
									v228 = ne64(and_r(v201, splat64(2u64 as u64)), splat64(0u64 as u64));
									v229 = and_r(v221, v228);
									v230 = cat_w(v225, R([vdupq_n_u32(0); 8]));
									v231 = bsl_w(v229, v230, v219);
									v232 = orr_r(v220, v229);
									v233 = bic_r(v221, v232);
									v235 = ceq_r(v225, splat(0u32 as u32));
									v236 = and_r(v233, v235);
									v237 = bsl_w(v236, splat64(v189 as u64), v231);
									v238 = orr_r(v232, v236);
									v239 = bic_r(v233, v238);
									v242 = bsl_w(v239, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v230), v237);
									(v245, v246) = (v147, v242);
									break 'b21;
								} else {
									(v245, v246) = (v147, v219);
									break 'b21;
								}
							} else {
								(v245, v246) = (v147, v207);
								break 'b21;
							}
						} else {
							(v245, v246) = (v147, splat64(v189 as u64));
							break 'b21;
						}
					}
					'l21: loop {
						'b28: {
							v247 = any(&v245);
							if v247 {
								v252 = 1u64.wrapping_shl(32u64 as u32);
								v255 = ne64(and_r(v246, splat64(v252 as u64)), splat64(0u64 as u64));
								v256 = and_r(v245, v255);
								v257 = any(&v256);
								if v257 {
									'b33: {
										v260 = lo::<8, 16>(v246);
										v262 = ceq_r(v260, splat(0u32 as u32));
										v263 = and_r(v256, v262);
										v264 = bic_r(v256, v263);
										v265 = any(&v264);
										if v265 {
											v268 = sub_r(v260, splat(1u32 as u32));
											v269 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v264, v5, v6, v5, 0u32, v268);
											v272 = eq64(and_r(v269, splat64(1u64 as u64)), splat64(0u64 as u64));
											v273 = and_r(v264, v272);
											v275 = bsl_w(v273, cat_w(v268, R([vdupq_n_u32(0); 8])), splat64(v189 as u64));
											v276 = orr_r(v263, v273);
											v277 = bic_r(v264, v276);
											v278 = any(&v277);
											if v278 {
												v285 = lo::<8, 16>(shr64(v269, (2u64 as u32) % 64));
												v288 = cge_r(sub_r(v285, splat(1u32 as u32)), v260);
												v289 = and_r(v277, v288);
												v290 = bsl_w(v289, splat64(v189 as u64), v275);
												v291 = orr_r(v276, v289);
												v292 = bic_r(v277, v291);
												v293 = any(&v292);
												if v293 {
													v296 = sub_r(v260, v285);
													v299 = ne64(and_r(v269, splat64(2u64 as u64)), splat64(0u64 as u64));
													v300 = and_r(v292, v299);
													v301 = cat_w(v296, R([vdupq_n_u32(0); 8]));
													v302 = bsl_w(v300, v301, v290);
													v303 = orr_r(v291, v300);
													v304 = bic_r(v292, v303);
													v306 = ceq_r(v296, splat(0u32 as u32));
													v307 = and_r(v304, v306);
													v308 = bsl_w(v307, splat64(v189 as u64), v302);
													v309 = orr_r(v303, v307);
													v310 = bic_r(v304, v309);
													v312 = bsl_w(v310, orr_r(splat64(v252 as u64), v301), v308);
													v281 = v312;
													break 'b33;
												} else {
													v281 = v290;
													break 'b33;
												}
											} else {
												v281 = v275;
												break 'b33;
											}
										} else {
											v281 = splat64(v189 as u64);
											break 'b33;
										}
									}
									v282 = bsl_w(v256, v281, v246);
									(v245, v246) = (v256, v282);
									continue 'l21;
								} else {
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v250 = bsl_r(v147, (lo::<8, 16>(v246)), v141);
						v194 = v250;
						break 'b16;
					}
				} else {
					v194 = v141;
					break 'b16;
				}
			}
			{ let i = words8(v50); stj_u32(v75, v194, |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v14: u64;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v54: R<8>;
	let mut v55: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v58: R<8>;
	let mut v59: R<8>;
	let mut v60: u64;
	let mut v61: R<8>;
	let mut v62: bool;
	let mut v65: R<8>;
	let mut v76: R<8>;
	let mut v77: R<16>;
	let mut v80: R<8>;
	let mut v81: R<8>;
	let mut v83: R<16>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: bool;
	let mut v89: R<16>;
	let mut v72: R<8>;
	let mut v73: R<8>;
	let mut v74: bool;
	let mut v101: R<8>;
	let mut v104: R<8>;
	let mut v105: R<8>;
	let mut v106: R<16>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v109: bool;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v98: R<8>;
	let mut v112: R<8>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v117: R<16>;
	let mut v118: R<16>;
	let mut v119: R<8>;
	let mut v120: R<8>;
	let mut v122: R<8>;
	let mut v123: R<8>;
	let mut v124: R<16>;
	let mut v125: R<8>;
	let mut v126: R<8>;
	let mut v129: R<16>;
	'b5: {
		v4 = R([vdupq_n_u32(u32::MAX); 8]);
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as u64);
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (cx.tg as u64).wrapping_add(0);
		v19 = (((v8 as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v22 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v26 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 >= v26)) {
				return 4294967295;
			} else {
				v31 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v36 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v31 >= v36)) {
					return 4294967295;
				} else {
					v40 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v45 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v40 >= v45)) {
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
		v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v51 = iota(cx.lid0);
		v52 = sub_r(v50, v51);
		v54 = clt_r(v50, splat(v19 as u32));
		v55 = any(&v54);
		if v55 {
			'b17: {
				v58 = ceq_r(v50, splat(0u32 as u32));
				v59 = and_r(v54, v58);
				v60 = (4294967295u32 as u64);
				v61 = bic_r(v54, v59);
				v62 = any(&v61);
				if v62 {
					v76 = sub_r(v50, splat(1u32 as u32));
					v77 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v61, v5, v6, v5, 0u32, v76);
					v80 = eq64(and_r(v77, splat64(1u64 as u64)), splat64(0u64 as u64));
					v81 = and_r(v61, v80);
					v83 = bsl_w(v81, cat_w(v76, R([vdupq_n_u32(0); 8])), splat64(v60 as u64));
					v84 = orr_r(v59, v81);
					v85 = bic_r(v61, v84);
					v86 = any(&v85);
					if v86 {
						v101 = lo::<8, 16>(shr64(v77, (2u64 as u32) % 64));
						v104 = cge_r(sub_r(v101, splat(1u32 as u32)), v50);
						v105 = and_r(v85, v104);
						v106 = bsl_w(v105, splat64(v60 as u64), v83);
						v107 = orr_r(v84, v105);
						v108 = bic_r(v85, v107);
						v109 = any(&v108);
						if v109 {
							v112 = sub_r(v50, v101);
							v115 = ne64(and_r(v77, splat64(2u64 as u64)), splat64(0u64 as u64));
							v116 = and_r(v108, v115);
							v117 = cat_w(v112, R([vdupq_n_u32(0); 8]));
							v118 = bsl_w(v116, v117, v106);
							v119 = orr_r(v107, v116);
							v120 = bic_r(v108, v119);
							v122 = ceq_r(v112, splat(0u32 as u32));
							v123 = and_r(v120, v122);
							v124 = bsl_w(v123, splat64(v60 as u64), v118);
							v125 = orr_r(v119, v123);
							v126 = bic_r(v120, v125);
							v129 = bsl_w(v126, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v117), v124);
							v89 = v129;
							break 'b17;
						} else {
							v89 = v106;
							break 'b17;
						}
					} else {
						v89 = v83;
						break 'b17;
					}
				} else {
					v89 = splat64(v60 as u64);
					break 'b17;
				}
			}
			v93 = ne64(and_r(v89, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
			v94 = bic_r(v54, v93);
			v95 = lo::<8, 16>(v89);
			v98 = bsl_r(v54, bsl_r(v94, v95, orr_r(splat(2147483648u32 as u32), v95)), splat(4294967295u32 as u32));
			v65 = v98;
			break 'b14;
		} else {
			v65 = splat(4294967295u32 as u32);
			break 'b14;
		}
	}
	{ let v: R<8> = v65; for r in 0..8 { vst1q_u32(((0u64.wrapping_add((v14 as u64)).wrapping_add((cx.lid0 as u64).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r]); } }
	(st.add(416) as *mut u32).write_unaligned(v19);
	(st.add(432) as *mut R<8>).write_unaligned(v52);
	(st.add(560) as *mut R<8>).write_unaligned(v65);
	return 1;
}

/// `parent_group`'s region 1 (Split(70, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_f1(cx: Cx, st: *mut u8) -> u32 {
	let mut v19: u32;
	let mut v52: R<8>;
	let mut v65: R<8>;
	let mut v50: R<8>;
	let mut v4: R<8>;
	let mut v14: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v72: R<8>;
	let mut v73: R<8>;
	let mut v74: bool;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v136: R<8>;
	let mut v137: bool;
	let mut v149: bool;
	let mut v139: R<8>;
	let mut v153: R<8>;
	let mut v156: R<8>;
	let mut v140: R<8>;
	let mut v144: R<8>;
	let mut v145: R<8>;
	let mut v146: bool;
	let mut v159: R<8>;
	let mut v161: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: bool;
	let mut v183: R<8>;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v187: u64;
	let mut v188: R<8>;
	let mut v189: bool;
	let mut v192: R<8>;
	let mut v168: R<8>;
	let mut v172: R<8>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v175: bool;
	let mut v198: R<8>;
	let mut v199: R<16>;
	let mut v202: R<8>;
	let mut v203: R<8>;
	let mut v205: R<16>;
	let mut v206: R<8>;
	let mut v207: R<8>;
	let mut v208: bool;
	let mut v243: R<8>;
	let mut v244: R<16>;
	let mut v179: R<8>;
	let mut v212: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v217: R<16>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: bool;
	let mut v245: bool;
	let mut v223: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<16>;
	let mut v229: R<16>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v233: R<8>;
	let mut v234: R<8>;
	let mut v235: R<16>;
	let mut v236: R<8>;
	let mut v237: R<8>;
	let mut v240: R<16>;
	let mut v250: u64;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v255: bool;
	let mut v258: R<8>;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v262: R<8>;
	let mut v263: bool;
	let mut v248: R<8>;
	let mut v266: R<8>;
	let mut v267: R<16>;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v273: R<16>;
	let mut v274: R<8>;
	let mut v275: R<8>;
	let mut v276: bool;
	let mut v279: R<16>;
	let mut v283: R<8>;
	let mut v286: R<8>;
	let mut v287: R<8>;
	let mut v288: R<16>;
	let mut v289: R<8>;
	let mut v290: R<8>;
	let mut v291: bool;
	let mut v280: R<16>;
	let mut v294: R<8>;
	let mut v297: R<8>;
	let mut v298: R<8>;
	let mut v299: R<16>;
	let mut v300: R<16>;
	let mut v301: R<8>;
	let mut v302: R<8>;
	let mut v304: R<8>;
	let mut v305: R<8>;
	let mut v306: R<16>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v310: R<16>;
	v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v4 = R([vdupq_n_u32(u32::MAX); 8]);
	v14 = (cx.tg as u64).wrapping_add(0);
	v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
	v19 = (st.add(416) as *const u32).read_unaligned();
	v52 = (st.add(432) as *const R<8>).read_unaligned();
	v65 = (st.add(560) as *const R<8>).read_unaligned();
	v72 = cge_r(v50, splat(v19 as u32));
	v73 = bic_r(v4, v72);
	v74 = any(&v73);
	if v74 {
		(v134, v135, v136) = (v73, splat(0u32 as u32), v65);
		'l3: loop {
			'b8: {
				v137 = any(&v134);
				if v137 {
					'b9: {
						v149 = (words8(clt_r(v135, splat(7u32 as u32)))[first(&v134) & 31] != 0);
						if v149 {
							v153 = bsl_r(v134, cne_r(v136, splat(4294967295u32 as u32)), splat(if v149 { u32::MAX } else { 0 }));
							v156 = v153;
							break 'b9;
						} else {
							v156 = splat(if v149 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v159 = and_r(v156, cne_r(and_r(v136, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v161 = and_r(v136, splat(2147483648u32.wrapping_sub(1u32) as u32));
					v164 = and_r(v159, cge_r(v161, v52));
					v165 = and_r(v134, v164);
					v166 = any(&v165);
					if v166 {
						v168 = sub_r(v161, v52);
						v172 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v165, v168), 4);
						v173 = bsl_r(v165, v172, v136);
						v174 = bic_r(v165, v72);
						v175 = any(&v174);
						if v175 {
							v179 = bsl_r(v174, add_r(v135, splat(1u32 as u32)), v135);
							(v134, v135, v136) = (v174, v179, v173);
							continue 'l3;
						} else {
							v139 = v173;
							break 'b8;
						}
					} else {
						v139 = v136;
						break 'b8;
					}
				} else {
					v139 = v136;
					break 'b8;
				}
			}
			'b16: {
				v140 = cne_r(v139, splat(4294967295u32 as u32));
				v144 = and_r(v140, cne_r(and_r(v139, splat(2147483648u32 as u32)), splat(0u32 as u32)));
				v145 = and_r(v73, v144);
				v146 = any(&v145);
				if v146 {
					'b21: {
						v183 = and_r(v139, splat(2147483648u32.wrapping_sub(1u32) as u32));
						v185 = ceq_r(v183, splat(0u32 as u32));
						v186 = and_r(v145, v185);
						v187 = (4294967295u32 as u64);
						v188 = bic_r(v145, v186);
						v189 = any(&v188);
						if v189 {
							v198 = sub_r(v183, splat(1u32 as u32));
							v199 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v188, v5, v6, v5, 0u32, v198);
							v202 = eq64(and_r(v199, splat64(1u64 as u64)), splat64(0u64 as u64));
							v203 = and_r(v188, v202);
							v205 = bsl_w(v203, cat_w(v198, R([vdupq_n_u32(0); 8])), splat64(v187 as u64));
							v206 = orr_r(v186, v203);
							v207 = bic_r(v188, v206);
							v208 = any(&v207);
							if v208 {
								v212 = lo::<8, 16>(shr64(v199, (2u64 as u32) % 64));
								v215 = cge_r(sub_r(v212, splat(1u32 as u32)), v183);
								v216 = and_r(v207, v215);
								v217 = bsl_w(v216, splat64(v187 as u64), v205);
								v218 = orr_r(v206, v216);
								v219 = bic_r(v207, v218);
								v220 = any(&v219);
								if v220 {
									v223 = sub_r(v183, v212);
									v226 = ne64(and_r(v199, splat64(2u64 as u64)), splat64(0u64 as u64));
									v227 = and_r(v219, v226);
									v228 = cat_w(v223, R([vdupq_n_u32(0); 8]));
									v229 = bsl_w(v227, v228, v217);
									v230 = orr_r(v218, v227);
									v231 = bic_r(v219, v230);
									v233 = ceq_r(v223, splat(0u32 as u32));
									v234 = and_r(v231, v233);
									v235 = bsl_w(v234, splat64(v187 as u64), v229);
									v236 = orr_r(v230, v234);
									v237 = bic_r(v231, v236);
									v240 = bsl_w(v237, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v228), v235);
									(v243, v244) = (v145, v240);
									break 'b21;
								} else {
									(v243, v244) = (v145, v217);
									break 'b21;
								}
							} else {
								(v243, v244) = (v145, v205);
								break 'b21;
							}
						} else {
							(v243, v244) = (v145, splat64(v187 as u64));
							break 'b21;
						}
					}
					'l21: loop {
						'b28: {
							v245 = any(&v243);
							if v245 {
								v250 = 1u64.wrapping_shl(32u64 as u32);
								v253 = ne64(and_r(v244, splat64(v250 as u64)), splat64(0u64 as u64));
								v254 = and_r(v243, v253);
								v255 = any(&v254);
								if v255 {
									'b33: {
										v258 = lo::<8, 16>(v244);
										v260 = ceq_r(v258, splat(0u32 as u32));
										v261 = and_r(v254, v260);
										v262 = bic_r(v254, v261);
										v263 = any(&v262);
										if v263 {
											v266 = sub_r(v258, splat(1u32 as u32));
											v267 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v262, v5, v6, v5, 0u32, v266);
											v270 = eq64(and_r(v267, splat64(1u64 as u64)), splat64(0u64 as u64));
											v271 = and_r(v262, v270);
											v273 = bsl_w(v271, cat_w(v266, R([vdupq_n_u32(0); 8])), splat64(v187 as u64));
											v274 = orr_r(v261, v271);
											v275 = bic_r(v262, v274);
											v276 = any(&v275);
											if v276 {
												v283 = lo::<8, 16>(shr64(v267, (2u64 as u32) % 64));
												v286 = cge_r(sub_r(v283, splat(1u32 as u32)), v258);
												v287 = and_r(v275, v286);
												v288 = bsl_w(v287, splat64(v187 as u64), v273);
												v289 = orr_r(v274, v287);
												v290 = bic_r(v275, v289);
												v291 = any(&v290);
												if v291 {
													v294 = sub_r(v258, v283);
													v297 = ne64(and_r(v267, splat64(2u64 as u64)), splat64(0u64 as u64));
													v298 = and_r(v290, v297);
													v299 = cat_w(v294, R([vdupq_n_u32(0); 8]));
													v300 = bsl_w(v298, v299, v288);
													v301 = orr_r(v289, v298);
													v302 = bic_r(v290, v301);
													v304 = ceq_r(v294, splat(0u32 as u32));
													v305 = and_r(v302, v304);
													v306 = bsl_w(v305, splat64(v187 as u64), v300);
													v307 = orr_r(v301, v305);
													v308 = bic_r(v302, v307);
													v310 = bsl_w(v308, orr_r(splat64(v250 as u64), v299), v306);
													v279 = v310;
													break 'b33;
												} else {
													v279 = v288;
													break 'b33;
												}
											} else {
												v279 = v273;
												break 'b33;
											}
										} else {
											v279 = splat64(v187 as u64);
											break 'b33;
										}
									}
									v280 = bsl_w(v254, v279, v244);
									(v243, v244) = (v254, v280);
									continue 'l21;
								} else {
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v248 = bsl_r(v145, (lo::<8, 16>(v244)), v139);
						v192 = v248;
						break 'b16;
					}
				} else {
					v192 = v139;
					break 'b16;
				}
			}
			{ let i = words8(v50); stj_u32(v73, v192, |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
