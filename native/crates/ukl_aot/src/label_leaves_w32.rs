//! `label_leaves` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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
	core::array::from_fn(|j| b.wrapping_add(i[j] as u64 * s))
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
unsafe fn ld64n(b: u64) -> R<16> {
	r64(core::array::from_fn(|j| ((b + 8 * j as u64) as *const u64).read_unaligned()))
}
#[inline(always)]
unsafe fn st64n(b: u64, v: R<16>) {
	let a = l64(v);
	for j in 0..32 {
		((b + 8 * j as u64) as *mut u64).write_unaligned(a[j]);
	}
}
/// Each lane's address `b` and its lane times `s`, as lanes of 64 bits.
#[inline(always)]
unsafe fn fla(b: u64, s: u64) -> R<16> {
	r64(core::array::from_fn(|j| b + j as u64 * s))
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
			core::ptr::copy((f as usize + j * n) as *const u8, (t as usize + j * n) as *mut u8, n);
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
			core::ptr::write_bytes((t as usize + j * n) as *mut u8, 0, n);
			b &= b - 1;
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

/// `tape_code`, called.
#[inline(never)]
unsafe fn b1_tape_code(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<16> {
	let mut v0: R<8>;
	let mut v5: R<16>;
	let mut v7: R<8>;
	let mut v10: R<16>;
	let mut v11: u64;
	let mut v13: R<8>;
	let mut v14: R<8>;
	let mut v15: bool;
	let mut v17: R<8>;
	let mut v21: R<8>;
	let mut v19: R<8>;
	'b3: {
		v0 = k;
		v5 = lda_u64(a0, v0);
		v7 = lda_u32(add64(a0, splat64(100u64 as u64)), v0);
		v10 = add64(v5, sx64(v7));
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v17 = b9_tape_number(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
			v21 = v17;
			break 'b3;
		} else {
			v19 = b21_tape_number(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v11, a1);
			v21 = v19;
			break 'b3;
		}
	}
	return add64(v10, mul64(cat_w(v21, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64)));
}

/// `tape_next`, called.
#[inline(never)]
unsafe fn b2_tape_next(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
	let mut v6: R<8>;
	let mut v12: u64;
	let mut v17: R<16>;
	let mut v19: R<16>;
	let mut v20: R<16>;
	let mut v21: R<16>;
	let mut v22: R<16>;
	let mut v23: u64;
	let mut v25: R<8>;
	let mut v26: R<8>;
	let mut v27: u64;
	let mut v28: R<8>;
	let mut v29: bool;
	let mut v31: R<8>;
	let mut v32: u64;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: u64;
	let mut v38: R<8>;
	let mut v39: R<8>;
	let mut v40: R<8>;
	let mut v41: bool;
	let mut v91: R<8>;
	let mut v92: R<16>;
	let mut v93: R<16>;
	let mut v94: R<16>;
	let mut v95: R<16>;
	let mut v44: R<16>;
	let mut v48: R<16>;
	let mut v46: R<16>;
	let mut v96: bool;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v54: R<16>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: bool;
	let mut v104: u64;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v109: bool;
	let mut v60: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<16>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: bool;
	let mut v112: R<8>;
	let mut v114: R<8>;
	let mut v115: R<8>;
	let mut v116: R<16>;
	let mut v117: R<8>;
	let mut v118: bool;
	let mut v98: R<8>;
	let mut v100: R<8>;
	let mut v101: R<8>;
	let mut v102: bool;
	let mut v71: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: R<16>;
	let mut v77: R<16>;
	let mut v78: R<8>;
	let mut v79: R<8>;
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: R<16>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v88: R<16>;
	let mut v121: R<8>;
	let mut v122: u64;
	let mut v124: R<8>;
	let mut v125: R<8>;
	let mut v126: u64;
	let mut v128: R<8>;
	let mut v129: R<8>;
	let mut v130: R<8>;
	let mut v131: bool;
	let mut v134: R<16>;
	let mut v135: R<16>;
	let mut v136: R<16>;
	let mut v188: u64;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: u64;
	let mut v194: R<8>;
	let mut v195: R<8>;
	let mut v196: R<8>;
	let mut v197: bool;
	let mut v200: R<8>;
	let mut v139: R<16>;
	let mut v140: R<16>;
	let mut v145: R<16>;
	let mut v142: R<16>;
	let mut v143: R<16>;
	let mut v137: R<16>;
	let mut v202: R<16>;
	let mut v206: R<16>;
	let mut v204: R<16>;
	let mut v146: R<16>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v152: R<16>;
	let mut v153: R<8>;
	let mut v154: R<8>;
	let mut v155: bool;
	let mut v208: R<16>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v213: bool;
	let mut v158: R<8>;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v163: R<16>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: bool;
	let mut v216: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v221: R<8>;
	let mut v224: R<8>;
	let mut v169: R<8>;
	let mut v172: R<8>;
	let mut v173: R<8>;
	let mut v174: R<16>;
	let mut v175: R<16>;
	let mut v176: R<8>;
	let mut v177: R<8>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: R<16>;
	let mut v182: R<8>;
	let mut v183: R<8>;
	let mut v185: R<16>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v232: bool;
	let mut v241: R<8>;
	let mut v237: u64;
	let mut v239: R<8>;
	let mut v243: R<8>;
	let mut v244: R<8>;
	let mut v245: R<8>;
	let mut v247: R<8>;
	let mut v248: R<8>;
	let mut v249: R<8>;
	let mut v251: R<16>;
	let mut v255: R<16>;
	let mut v253: R<16>;
	let mut v257: R<16>;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v262: bool;
	let mut v265: R<8>;
	let mut v267: R<8>;
	let mut v268: R<8>;
	let mut v270: R<8>;
	let mut v273: R<8>;
	let mut v274: R<8>;
	let mut v275: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v288: R<8>;
	let mut v284: u64;
	let mut v286: R<8>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v296: R<8>;
	let mut v298: R<8>;
	let mut v299: R<8>;
	let mut v301: R<8>;
	'b5: {
		v6 = k;
		v12 = 0u64;
		v17 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v6, 152);
		v19 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v20 = add64(v17, splat64(16u64 as u64));
		v21 = fla(cx.fp as u64 + 8, 152);
		v22 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v23 = (((cx.fp as u64 + 8).wrapping_add(first(&v6) as u64 * 152)) as *const u64).read_unaligned();
		v25 = ceq_r(a1, splat(0u32 as u32));
		v26 = and_r(v6, v25);
		v27 = (4294967295u32 as u64);
		v28 = bic_r(v6, v26);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = sub_r(a1, splat(1u32 as u32));
				v32 = (((cx.fp as u64 + 0).wrapping_add(first(&v28) as u64 * 152)) as *const u64).read_unaligned();
				v34 = eq64(v19, splat64(v32 as u64));
				v35 = bic_r(v28, v34);
				v36 = (l64(v20)[first(&v28)] as u64);
				v38 = eq64(v20, splat64(v36 as u64));
				v39 = bic_r(v28, v38);
				v40 = orr_r(v35, v39);
				v41 = any(&v40);
				if v41 {
					v44 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v28, v19, v20, v23, 0u32, v31);
					v48 = v44;
					break 'b6;
				} else {
					v46 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v28, v32, v36, v23, 0u32, v31);
					v48 = v46;
					break 'b6;
				}
			}
			v51 = eq64(and_r(v48, splat64(1u64 as u64)), splat64(0u64 as u64));
			v52 = and_r(v28, v51);
			v54 = bsl_w(v52, cat_w(v31, R([vdupq_n_u32(0); 8])), splat64(v27 as u64));
			v55 = orr_r(v26, v52);
			v56 = bic_r(v28, v55);
			v57 = any(&v56);
			if v57 {
				v60 = lo::<8, 16>(shr64(v48, (2u64 as u32) % 64));
				v63 = cge_r(sub_r(v60, splat(1u32 as u32)), a1);
				v64 = and_r(v56, v63);
				v65 = bsl_w(v64, splat64(v27 as u64), v54);
				v66 = orr_r(v55, v64);
				v67 = bic_r(v56, v66);
				v68 = any(&v67);
				if v68 {
					v71 = sub_r(a1, v60);
					v74 = ne64(and_r(v48, splat64(2u64 as u64)), splat64(0u64 as u64));
					v75 = and_r(v67, v74);
					v76 = cat_w(v71, R([vdupq_n_u32(0); 8]));
					v77 = bsl_w(v75, v76, v65);
					v78 = orr_r(v66, v75);
					v79 = bic_r(v67, v78);
					v81 = ceq_r(v71, splat(0u32 as u32));
					v82 = and_r(v79, v81);
					v83 = bsl_w(v82, splat64(v27 as u64), v77);
					v84 = orr_r(v78, v82);
					v85 = bic_r(v79, v84);
					v88 = bsl_w(v85, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v76), v83);
					(v91, v92, v93, v94, v95) = (v6, v88, splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
					break 'b5;
				} else {
					(v91, v92, v93, v94, v95) = (v6, v65, splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
					break 'b5;
				}
			} else {
				(v91, v92, v93, v94, v95) = (v6, v54, splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
				break 'b5;
			}
		} else {
			(v91, v92, v93, v94, v95) = (v6, splat64(v27 as u64), splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b13: {
			v96 = any(&v91);
			if v96 {
				v104 = 1u64.wrapping_shl(32u64 as u32);
				v107 = ne64(and_r(v92, splat64(v104 as u64)), splat64(0u64 as u64));
				v108 = and_r(v91, v107);
				v109 = any(&v108);
				if v109 {
					'b22: {
						v112 = lo::<8, 16>(v92);
						v114 = ceq_r(v112, splat(0u32 as u32));
						v115 = and_r(v108, v114);
						v116 = bsl_w(v115, splat64(v27 as u64), v93);
						v117 = bic_r(v108, v115);
						v118 = any(&v117);
						if v118 {
							'b26: {
								v121 = sub_r(v112, splat(1u32 as u32));
								v122 = (((cx.fp as u64 + 0).wrapping_add(first(&v117) as u64 * 152)) as *const u64).read_unaligned();
								v124 = eq64(v19, splat64(v122 as u64));
								v125 = bic_r(v117, v124);
								v126 = (l64(v20)[first(&v117)] as u64);
								v128 = eq64(v20, splat64(v126 as u64));
								v129 = bic_r(v117, v128);
								v130 = orr_r(v125, v129);
								v131 = any(&v130);
								if v131 {
									v139 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v117, v19, v20, v23, 0u32, v121);
									v140 = bsl_w(v117, v139, v94);
									v145 = v140;
									break 'b26;
								} else {
									v142 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v117, v122, v126, v23, 0u32, v121);
									v143 = bsl_w(v117, v142, v94);
									v145 = v143;
									break 'b26;
								}
							}
							v146 = bsl_w(v117, v145, v95);
							v149 = eq64(and_r(v146, splat64(1u64 as u64)), splat64(0u64 as u64));
							v150 = and_r(v117, v149);
							v152 = bsl_w(v150, cat_w(v121, R([vdupq_n_u32(0); 8])), v116);
							v153 = orr_r(v115, v150);
							v154 = bic_r(v117, v153);
							v155 = any(&v154);
							if v155 {
								v158 = lo::<8, 16>(shr64(v146, (2u64 as u32) % 64));
								v161 = cge_r(sub_r(v158, splat(1u32 as u32)), v112);
								v162 = and_r(v154, v161);
								v163 = bsl_w(v162, splat64(v27 as u64), v152);
								v164 = orr_r(v153, v162);
								v165 = bic_r(v154, v164);
								v166 = any(&v165);
								if v166 {
									v169 = sub_r(v112, v158);
									v172 = ne64(and_r(v146, splat64(2u64 as u64)), splat64(0u64 as u64));
									v173 = and_r(v165, v172);
									v174 = cat_w(v169, R([vdupq_n_u32(0); 8]));
									v175 = bsl_w(v173, v174, v163);
									v176 = orr_r(v164, v173);
									v177 = bic_r(v165, v176);
									v179 = ceq_r(v169, splat(0u32 as u32));
									v180 = and_r(v177, v179);
									v181 = bsl_w(v180, splat64(v27 as u64), v175);
									v182 = orr_r(v176, v180);
									v183 = bic_r(v177, v182);
									v185 = bsl_w(v183, orr_r(splat64(v104 as u64), v174), v181);
									(v134, v135, v136) = (v185, v145, v146);
									break 'b22;
								} else {
									(v134, v135, v136) = (v163, v145, v146);
									break 'b22;
								}
							} else {
								(v134, v135, v136) = (v152, v145, v146);
								break 'b22;
							}
						} else {
							(v134, v135, v136) = (v116, v94, v95);
							break 'b22;
						}
					}
					v137 = bsl_w(v108, v134, v92);
					(v91, v92, v93, v94, v95) = (v108, v137, v134, v135, v136);
					continue 'l5;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b25: {
			v98 = lo::<8, 16>(v92);
			v100 = ceq_r(v98, splat(4294967295u32 as u32));
			v101 = bic_r(v6, v100);
			v102 = any(&v101);
			if v102 {
				'b27: {
					v188 = (((cx.fp as u64 + 0).wrapping_add(first(&v101) as u64 * 152)) as *const u64).read_unaligned();
					v190 = eq64(v19, splat64(v188 as u64));
					v191 = bic_r(v101, v190);
					v192 = (l64(v20)[first(&v101)] as u64);
					v194 = eq64(v20, splat64(v192 as u64));
					v195 = bic_r(v101, v194);
					v196 = orr_r(v191, v195);
					v197 = any(&v196);
					if v197 {
						v202 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v101, v19, v20, v23, 0u32, v98);
						v206 = v202;
						break 'b27;
					} else {
						v204 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v101, v188, v192, v23, 0u32, v98);
						v206 = v204;
						break 'b27;
					}
				}
				'b34: {
					v208 = v206;
					v211 = ne64(and_r(v208, splat64(1u64 as u64)), splat64(0u64 as u64));
					v212 = bic_r(v101, v211);
					v213 = any(&v212);
					if v213 {
						v216 = lo::<8, 16>(shr64(v208, (1u64 as u32) % 64));
						v218 = clt_r(v216, splat(1u32 as u32));
						v219 = bic_r(v212, v218);
						v221 = bsl_r(v212, bsl_r(v219, v216, splat(1u32 as u32)), splat(1u32 as u32));
						v224 = v221;
						break 'b34;
					} else {
						v224 = splat(1u32 as u32);
						break 'b34;
					}
				}
				'b37: {
					v225 = add_r(v98, v224);
					v226 = add_r(v98, splat(1u32 as u32));
					v228 = clt_r(v225, v226);
					v229 = bic_r(v101, v228);
					v230 = bsl_r(v229, v225, v226);
					v232 = false;
					if v232 {
						v241 = splat(16u32 as u32);
						break 'b37;
					} else {
						v237 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v239 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v237 as u64))) as *const u8, iota(0), 152);
						v241 = v239;
						break 'b37;
					}
				}
				'b40: {
					v243 = clt_r(v230, v241);
					v244 = bic_r(v101, v243);
					v245 = bsl_r(v244, v241, v230);
					v247 = clt_r(v245, v226);
					v248 = bic_r(v101, v247);
					v249 = bsl_r(v248, v245, v226);
					if v197 {
						v251 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v101, v19, v20, v23, 0u32, a1);
						v255 = v251;
						break 'b40;
					} else {
						v253 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v101, v188, v192, v23, 0u32, a1);
						v255 = v253;
						break 'b40;
					}
				}
				'b43: {
					v257 = v255;
					v260 = ne64(and_r(v257, splat64(1u64 as u64)), splat64(0u64 as u64));
					v261 = bic_r(v101, v260);
					v262 = any(&v261);
					if v262 {
						v265 = lo::<8, 16>(shr64(v257, (1u64 as u32) % 64));
						v267 = clt_r(v265, splat(1u32 as u32));
						v268 = bic_r(v261, v267);
						v270 = bsl_r(v261, bsl_r(v268, v265, splat(1u32 as u32)), splat(1u32 as u32));
						v273 = v270;
						break 'b43;
					} else {
						v273 = splat(1u32 as u32);
						break 'b43;
					}
				}
				'b46: {
					v274 = add_r(a1, v273);
					v275 = add_r(a1, splat(1u32 as u32));
					v277 = clt_r(v274, v275);
					v278 = bic_r(v101, v277);
					v279 = bsl_r(v278, v274, v275);
					if v232 {
						v288 = splat(16u32 as u32);
						break 'b46;
					} else {
						v284 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v286 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v284 as u64))) as *const u8, iota(0), 152);
						v288 = v286;
						break 'b46;
					}
				}
				v290 = clt_r(v279, v288);
				v291 = bic_r(v101, v290);
				v292 = bsl_r(v291, v288, v279);
				v294 = clt_r(v292, v275);
				v295 = bic_r(v101, v294);
				v296 = bsl_r(v295, v292, v275);
				v298 = clt_r(v296, v249);
				v299 = bic_r(v101, v298);
				v301 = bsl_r(v101, bsl_r(v299, splat(4294967295u32 as u32), v296), splat(4294967295u32 as u32));
				v200 = v301;
				break 'b25;
			} else {
				v200 = splat(4294967295u32 as u32);
				break 'b25;
			}
		}
		return v200;
	}
}

/// `tape_siblings_end`, called.
#[inline(never)]
unsafe fn b3_tape_siblings_end(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v5: u64;
	let mut v7: R<8>;
	let mut v8: R<8>;
	let mut v9: bool;
	let mut v11: R<8>;
	let mut v15: R<8>;
	let mut v13: R<8>;
	let mut v17: R<8>;
	let mut v18: R<8>;
	let mut v19: bool;
	let mut v21: u64;
	let mut v23: R<8>;
	let mut v24: R<8>;
	let mut v25: bool;
	let mut v28: R<8>;
	let mut v30: R<8>;
	let mut v34: R<8>;
	let mut v32: R<8>;
	let mut v35: R<8>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = b10_tape_parent(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a1);
			v15 = v11;
			break 'b3;
		} else {
			v13 = b22_tape_parent(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, v5, a1);
			v15 = v13;
			break 'b3;
		}
	}
	'b8: {
		v17 = ceq_r(v15, splat(4294967295u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b9: {
				v21 = (l64(a0)[first(&v18)] as u64);
				v23 = eq64(a0, splat64(v21 as u64));
				v24 = bic_r(v18, v23);
				v25 = any(&v24);
				if v25 {
					v30 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v18, a0, v15);
					v34 = v30;
					break 'b9;
				} else {
					v32 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v18, v21, v15);
					v34 = v32;
					break 'b9;
				}
			}
			v35 = bsl_r(v18, v34, splat(0u32 as u32));
			v28 = v35;
			break 'b8;
		} else {
			v28 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v28;
}

/// `tape_next_in`, called.
#[inline(never)]
unsafe fn b4_tape_next_in(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>, a2: R<8>) -> R<8> {
	let mut v2: R<8>;
	let mut v12: R<16>;
	let mut v14: R<16>;
	let mut v15: R<16>;
	let mut v16: R<16>;
	let mut v17: R<16>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: R<8>;
	let mut v22: R<8>;
	let mut v23: u64;
	let mut v25: R<8>;
	let mut v26: R<8>;
	let mut v27: R<8>;
	let mut v28: bool;
	let mut v30: R<16>;
	let mut v34: R<16>;
	let mut v32: R<16>;
	let mut v37: R<8>;
	let mut v38: R<8>;
	let mut v39: bool;
	let mut v42: R<8>;
	let mut v44: R<8>;
	let mut v45: R<8>;
	let mut v47: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v59: u64;
	let mut v61: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v71: R<8>;
	let mut v72: R<8>;
	'b3: {
		v2 = k;
		v12 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v2, 152);
		v14 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v15 = add64(v12, splat64(16u64 as u64));
		v16 = fla(cx.fp as u64 + 8, 152);
		v17 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v18 = (((cx.fp as u64 + 8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v19 = (((cx.fp as u64 + 0).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v21 = eq64(v14, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = (l64(v15)[first(&v2)] as u64);
		v25 = eq64(v15, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v30 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v2, v14, v15, v18, 0u32, a1);
			v34 = v30;
			break 'b3;
		} else {
			v32 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v2, v19, v23, v18, 0u32, a1);
			v34 = v32;
			break 'b3;
		}
	}
	'b6: {
		v37 = ne64(and_r(v34, splat64(1u64 as u64)), splat64(0u64 as u64));
		v38 = bic_r(v2, v37);
		v39 = any(&v38);
		if v39 {
			v42 = lo::<8, 16>(shr64(v34, (1u64 as u32) % 64));
			v44 = clt_r(v42, splat(1u32 as u32));
			v45 = bic_r(v38, v44);
			v47 = bsl_r(v38, bsl_r(v45, v42, splat(1u32 as u32)), splat(1u32 as u32));
			v50 = v47;
			break 'b6;
		} else {
			v50 = splat(1u32 as u32);
			break 'b6;
		}
	}
	v51 = add_r(a1, v50);
	v52 = add_r(a1, splat(1u32 as u32));
	v54 = clt_r(v51, v52);
	v55 = bic_r(v2, v54);
	v56 = bsl_r(v55, v51, v52);
	v59 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
	v61 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v59 as u64))) as *const u8, iota(0), 152);
	v63 = clt_r(v56, v61);
	v64 = bic_r(v2, v63);
	v65 = bsl_r(v64, v61, v56);
	v67 = clt_r(v65, v52);
	v68 = bic_r(v2, v67);
	v69 = bsl_r(v68, v65, v52);
	v71 = clt_r(v69, a2);
	v72 = bic_r(v2, v71);
	return bsl_r(v72, splat(4294967295u32 as u32), v69);
}

/// `tape_flags`, called.
#[inline(never)]
unsafe fn b5_tape_flags(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v4: u64;
	let mut v6: R<8>;
	let mut v7: R<8>;
	let mut v8: bool;
	let mut v10: R<16>;
	let mut v14: R<16>;
	let mut v12: R<16>;
	let mut v16: R<8>;
	'b3: {
		v0 = k;
		v4 = (l64(a0)[first(&v0)] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v0, v6);
		v8 = any(&v7);
		if v8 {
			v10 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
			v14 = v10;
			break 'b3;
		} else {
			v12 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v4, a1);
			v14 = v12;
			break 'b3;
		}
	}
	v16 = lda_u8(add64(v14, splat64(4u64 as u64)), v0);
	return v16;
}

/// `tape_end_of`, called.
#[inline(never)]
unsafe fn b6_tape_end_of(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
	let mut v2: R<8>;
	let mut v10: R<16>;
	let mut v12: R<16>;
	let mut v13: R<16>;
	let mut v14: R<16>;
	let mut v15: R<16>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v21: u64;
	let mut v23: R<8>;
	let mut v24: R<8>;
	let mut v25: R<8>;
	let mut v26: bool;
	let mut v28: R<16>;
	let mut v32: R<16>;
	let mut v30: R<16>;
	let mut v35: R<8>;
	let mut v36: R<8>;
	let mut v37: bool;
	let mut v40: R<8>;
	let mut v42: R<8>;
	let mut v43: R<8>;
	let mut v45: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v57: u64;
	let mut v59: R<8>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	'b3: {
		v2 = k;
		v10 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v2, 152);
		v12 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v13 = add64(v10, splat64(16u64 as u64));
		v14 = fla(cx.fp as u64 + 8, 152);
		v15 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v16 = (((cx.fp as u64 + 8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v17 = (((cx.fp as u64 + 0).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v19 = eq64(v12, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = (l64(v13)[first(&v2)] as u64);
		v23 = eq64(v13, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v28 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v12, v13, v16, 0u32, a1);
			v32 = v28;
			break 'b3;
		} else {
			v30 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v17, v21, v16, 0u32, a1);
			v32 = v30;
			break 'b3;
		}
	}
	'b6: {
		v35 = ne64(and_r(v32, splat64(1u64 as u64)), splat64(0u64 as u64));
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			v40 = lo::<8, 16>(shr64(v32, (1u64 as u32) % 64));
			v42 = clt_r(v40, splat(1u32 as u32));
			v43 = bic_r(v36, v42);
			v45 = bsl_r(v36, bsl_r(v43, v40, splat(1u32 as u32)), splat(1u32 as u32));
			v48 = v45;
			break 'b6;
		} else {
			v48 = splat(1u32 as u32);
			break 'b6;
		}
	}
	v49 = add_r(a1, v48);
	v50 = add_r(a1, splat(1u32 as u32));
	v52 = clt_r(v49, v50);
	v53 = bic_r(v2, v52);
	v54 = bsl_r(v53, v49, v50);
	v57 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
	v59 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v57 as u64))) as *const u8, iota(0), 152);
	v61 = clt_r(v54, v59);
	v62 = bic_r(v2, v61);
	v63 = bsl_r(v62, v59, v54);
	v65 = clt_r(v63, v50);
	v66 = bic_r(v2, v65);
	return bsl_r(v66, v63, v50);
}

/// `tape_first_child`, called.
#[inline(never)]
unsafe fn b7_tape_first_child(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
	let mut v2: R<8>;
	let mut v9: R<16>;
	let mut v11: R<16>;
	let mut v12: R<16>;
	let mut v13: R<16>;
	let mut v14: R<16>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: u64;
	let mut v22: R<8>;
	let mut v23: R<8>;
	let mut v24: R<8>;
	let mut v25: bool;
	let mut v27: R<16>;
	let mut v31: R<16>;
	let mut v29: R<16>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: bool;
	let mut v39: R<8>;
	let mut v41: R<8>;
	let mut v42: R<8>;
	let mut v44: R<8>;
	let mut v47: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v2, 152);
		v11 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v12 = add64(v9, splat64(16u64 as u64));
		v13 = fla(cx.fp as u64 + 8, 152);
		v14 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v15 = (((cx.fp as u64 + 8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v16 = (((cx.fp as u64 + 0).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v18 = eq64(v11, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(v12)[first(&v2)] as u64);
		v22 = eq64(v12, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v11, v12, v15, 0u32, a1);
			v31 = v27;
			break 'b3;
		} else {
			v29 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v16, v20, v15, 0u32, a1);
			v31 = v29;
			break 'b3;
		}
	}
	'b6: {
		v34 = ne64(and_r(v31, splat64(1u64 as u64)), splat64(0u64 as u64));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			v39 = lo::<8, 16>(shr64(v31, (1u64 as u32) % 64));
			v41 = clt_r(v39, splat(1u32 as u32));
			v42 = bic_r(v35, v41);
			v44 = bsl_r(v35, bsl_r(v42, v39, splat(1u32 as u32)), splat(1u32 as u32));
			v47 = v44;
			break 'b6;
		} else {
			v47 = splat(1u32 as u32);
			break 'b6;
		}
	}
	v49 = cgt_r(v47, splat(1u32 as u32));
	v50 = bic_r(v2, v49);
	return bsl_r(v50, splat(4294967295u32 as u32), add_r(a1, splat(1u32 as u32)));
}

/// `tape_size`, called.
#[inline(never)]
unsafe fn b8_tape_size(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v4: R<16>;
	let mut v6: R<16>;
	let mut v7: R<16>;
	let mut v8: R<16>;
	let mut v9: R<16>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: R<8>;
	let mut v14: R<8>;
	let mut v15: u64;
	let mut v17: R<8>;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: bool;
	let mut v22: R<8>;
	let mut v26: R<8>;
	let mut v24: R<8>;
	'b3: {
		v0 = k;
		v4 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v0, 152);
		v6 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v7 = add64(v4, splat64(16u64 as u64));
		v8 = fla(cx.fp as u64 + 8, 152);
		v9 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v10 = (((cx.fp as u64 + 8).wrapping_add(first(&v0) as u64 * 152)) as *const u64).read_unaligned();
		v11 = (((cx.fp as u64 + 0).wrapping_add(first(&v0) as u64 * 152)) as *const u64).read_unaligned();
		v13 = eq64(v6, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(v7)[first(&v0)] as u64);
		v17 = eq64(v7, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = b11_clif_tape_size(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v6, v7, v10, a1);
			v26 = v22;
			break 'b3;
		} else {
			v24 = b23_clif_tape_size(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v11, v15, v10, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `tape_number`, called.
#[inline(never)]
unsafe fn b9_tape_number(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
	let mut v11: R<8>;
	let mut v18: u32;
	let mut v24: u64;
	let mut v33: R<16>;
	let mut v35: R<16>;
	let mut v36: R<16>;
	let mut v37: R<8>;
	let mut v40: u64;
	let mut v42: R<8>;
	let mut v43: R<8>;
	let mut v46: u64;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: R<16>;
	let mut v58: R<8>;
	let mut v61: R<8>;
	let mut v64: u64;
	let mut v66: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: R<8>;
	let mut v86: R<8>;
	let mut v82: u64;
	let mut v84: R<8>;
	let mut v95: R<8>;
	let mut v91: u64;
	let mut v93: R<8>;
	let mut v96: R<8>;
	let mut v97: R<16>;
	let mut v99: R<16>;
	let mut v112: R<8>;
	let mut v113: R<16>;
	let mut v101: R<16>;
	let mut v103: u64;
	let mut v105: R<8>;
	let mut v108: R<16>;
	let mut v122: R<8>;
	let mut v123: R<16>;
	let mut v116: R<16>;
	let mut v118: R<8>;
	let mut v133: R<8>;
	let mut v129: u64;
	let mut v131: R<8>;
	let mut v136: R<8>;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v142: R<8>;
	let mut v144: R<8>;
	let mut v145: R<8>;
	let mut v146: bool;
	let mut v150: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: R<8>;
	let mut v155: R<16>;
	let mut v157: R<16>;
	let mut v160: R<8>;
	let mut v171: R<16>;
	let mut v162: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: R<16>;
	let mut v169: R<16>;
	let mut v180: R<8>;
	let mut v181: R<16>;
	let mut v174: R<8>;
	let mut v184: R<16>;
	let mut v199: R<8>;
	let mut v200: R<16>;
	let mut v186: R<8>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: u64;
	let mut v193: R<16>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: R<16>;
	let mut v208: R<16>;
	let mut v209: R<16>;
	let mut v210: R<16>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v213: bool;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: bool;
	let mut v215: R<8>;
	let mut v223: R<8>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v235: R<16>;
	let mut v236: R<16>;
	let mut v237: R<16>;
	let mut v238: R<16>;
	let mut v239: u64;
	let mut v240: R<16>;
	let mut v241: R<16>;
	let mut v244: R<16>;
	let mut v246: R<16>;
	let mut v248: R<16>;
	let mut v252: R<16>;
	let mut v253: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<16>;
	let mut v264: R<16>;
	let mut v266: R<16>;
	let mut v267: R<16>;
	let mut v269: R<8>;
	let mut v271: R<8>;
	let mut v275: R<8>;
	let mut v285: R<8>;
	let mut v281: u64;
	let mut v283: R<8>;
	let mut v287: R<8>;
	let mut v290: R<8>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v296: R<16>;
	let mut v298: R<16>;
	let mut v330: R<8>;
	let mut v331: R<16>;
	let mut v301: R<8>;
	let mut v303: R<8>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v312: R<16>;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v316: u64;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v341: R<8>;
	let mut v337: u64;
	let mut v339: R<8>;
	let mut v345: R<8>;
	'b5: {
		v11 = k;
		v18 = 0u32;
		v24 = 0u64;
		v33 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v11, 152);
		v35 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v36 = add64(v33, splat64(16u64 as u64));
		v37 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v40 = ((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v42 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v40 as u64))) as *const u8, iota(0), 152);
		v43 = mul_r(v37, v42);
		v46 = ((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v48 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v46 as u64))) as *const u8, iota(0), 152);
		v49 = add_r(v43, v48);
		v50 = and_r(a1, splat(1023u32 as u32));
		v51 = cat_w(v49, R([vdupq_n_u32(0); 8]));
		v58 = lda_u8(add64(v35, add64(v51, cat_w(v50, R([vdupq_n_u32(0); 8])))), v11);
		v61 = lo::<8, 16>(and_r(cat_w(v58, R([vdupq_n_u32(0); 8])), splat64(255u64 as u64)));
		v64 = ((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v66 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v64 as u64))) as *const u8, iota(0), 152);
		v68 = clt_r(v61, v66);
		v69 = and_r(v11, v68);
		v70 = bic_r(v11, v69);
		v71 = any(&v70);
		if v71 {
			'b6: {
				v74 = false;
				if v74 {
					v86 = splat(16u32 as u32);
					break 'b6;
				} else {
					v82 = ((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
					v84 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v82 as u64))) as *const u8, iota(0), 152);
					v86 = v84;
					break 'b6;
				}
			}
			'b9: {
				if v74 {
					v95 = splat(16u32 as u32);
					break 'b9;
				} else {
					v91 = ((60u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
					v93 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v91 as u64))) as *const u8, iota(0), 152);
					v95 = v93;
					break 'b9;
				}
			}
			'b12: {
				v96 = mul_r(v37, splat(4u32 as u32));
				v97 = cat_w(v95, R([vdupq_n_u32(0); 8]));
				v99 = add64(v97, cat_w(v96, R([vdupq_n_u32(0); 8])));
				if v71 {
					v112 = lda_u32(add64(v35, v99), v70);
					v113 = cat_w(v112, R([vdupq_n_u32(0); 8]));
					v101 = v113;
					break 'b12;
				} else {
					v101 = splat64(v24 as u64);
					break 'b12;
				}
			}
			'b15: {
				v103 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v105 = lo::<8, 16>(and_r(v101, splat64(v103 as u64)));
				v108 = add64(v97, cat_w(add_r(v96, splat(4u32 as u32)), R([vdupq_n_u32(0); 8])));
				if v71 {
					v122 = lda_u32(add64(v35, v108), v70);
					v123 = cat_w(v122, R([vdupq_n_u32(0); 8]));
					v116 = v123;
					break 'b15;
				} else {
					v116 = splat64(v24 as u64);
					break 'b15;
				}
			}
			'b18: {
				v118 = lo::<8, 16>(and_r(v116, splat64(v103 as u64)));
				if v74 {
					v133 = splat(16u32 as u32);
					break 'b18;
				} else {
					v129 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
					v131 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v129 as u64))) as *const u8, iota(0), 152);
					v133 = v131;
					break 'b18;
				}
			}
			'b23: {
				v136 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v133, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v96);
				v138 = clt_r(splat(4u32 as u32), v136);
				v139 = bic_r(v70, v138);
				v140 = bsl_r(v139, v136, splat(4u32 as u32));
				v142 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v144 = ceq_r(v142, splat(0u32 as u32));
				v145 = bic_r(v70, v144);
				v146 = any(&v145);
				if v146 {
					'b26: {
						v150 = add_r(v105, mul_r(splat(2u32 as u32), sub_r(v142, splat(1u32 as u32))));
						v152 = clt_r(v150, v118);
						v153 = bic_r(v145, v152);
						v154 = bsl_r(v153, v118, v150);
						v155 = cat_w(v86, R([vdupq_n_u32(0); 8]));
						v157 = add64(v155, cat_w(v154, R([vdupq_n_u32(0); 8])));
						if v146 {
							if v146 {
								v180 = lda_u16(add64(v35, v157), v145);
								v181 = cat_w(v180, R([vdupq_n_u32(0); 8]));
								v171 = v181;
								break 'b26;
							} else {
								v171 = splat64(v24 as u64);
								break 'b26;
							}
						} else {
							v171 = splat64(v24 as u64);
							break 'b26;
						}
					}
					v174 = bsl_r(v145, (lo::<8, 16>(and_r(v171, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v160 = v174;
					break 'b23;
				} else {
					v160 = splat(0u32 as u32);
					break 'b23;
				}
			}
			'b31: {
				v162 = add_r(v105, mul_r(splat(2u32 as u32), v142));
				v164 = clt_r(v162, v118);
				v165 = bic_r(v70, v164);
				v166 = bsl_r(v165, v118, v162);
				v167 = cat_w(v86, R([vdupq_n_u32(0); 8]));
				v169 = add64(v167, cat_w(v166, R([vdupq_n_u32(0); 8])));
				if v71 {
					if v71 {
						v199 = lda_u16(add64(v35, v169), v70);
						v200 = cat_w(v199, R([vdupq_n_u32(0); 8]));
						v184 = v200;
						break 'b31;
					} else {
						v184 = splat64(v24 as u64);
						break 'b31;
					}
				} else {
					v184 = splat64(v24 as u64);
					break 'b31;
				}
			}
			v186 = lo::<8, 16>(and_r(v184, splat64(65535u64 as u64)));
			v188 = add_r(v105, mul_r(splat(2u32 as u32), v140));
			v189 = and_r(a1, splat(255u32 as u32));
			v190 = (9259542123273814144u64 as u64);
			v193 = mul64(cat_w(v189, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (v70, v160, splat(v18 as u32), splat(v18 as u32), splat64(v24 as u64), splat64(v24 as u64), splat64(v24 as u64), splat64(v24 as u64), splat(v18 as u32), v160);
			'l32: loop {
				'b37: {
					v213 = any(&v203);
					if v213 {
						v218 = clt_r(v204, v186);
						v219 = and_r(v203, v218);
						v220 = any(&v219);
						if v220 {
							v223 = add_r(v188, v204);
							v225 = clt_r(v223, v118);
							v226 = and_r(v219, v225);
							v227 = bic_r(v219, v225);
							v229 = bsl_r(v227, v118, bsl_r(v226, v223, v205));
							v230 = bsl_r(v219, v229, v206);
							v235 = lda_u64(add64(v35, add64(v167, cat_w(v230, R([vdupq_n_u32(0); 8])))), v219);
							v236 = bsl_w(v219, v235, v207);
							v237 = bsl_w(v219, v236, v208);
							v238 = bsl_w(v219, v237, v209);
							v239 = (v190 as u64);
							v240 = orr_r(v238, splat64(v239 as u64));
							v241 = v193;
							v244 = sub64(v240, and_r(v241, splat64(((!v239)) as u64)));
							v246 = and_r(mvn_r(v238), v241);
							v248 = mvn_r(eor_r(v238, v241));
							v252 = and_r(splat64(v239 as u64), orr_r(v246, and_r(v248, mvn_r(v244))));
							v253 = sub_r(v186, v204);
							v255 = cge_r(v253, splat(8u32 as u32));
							v256 = and_r(v219, v255);
							v257 = bic_r(v219, v255);
							v258 = bsl_w(v256, v252, v210);
							v264 = bsl_w(v257, and_r(v252, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v253), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v258);
							v266 = v264;
							v267 = { let w0 = l64(v266); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v269 = bsl_r(v219, (lo::<8, 16>(v267)), v211);
							v271 = bsl_r(v219, add_r(v212, v269), v212);
							if v220 {
								v275 = bsl_r(v219, add_r(v204, splat(8u32 as u32)), v204);
								(v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (v219, v275, v229, v230, v236, v237, v238, v264, v269, v271);
								continue 'l32;
							} else {
								v215 = v271;
								break 'b37;
							}
						} else {
							v215 = v212;
							break 'b37;
						}
					} else {
						v215 = v212;
						break 'b37;
					}
				}
				'b42: {
					if v74 {
						v285 = splat(16u32 as u32);
						break 'b42;
					} else {
						v281 = ((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v283 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v281 as u64))) as *const u8, iota(0), 152);
						v285 = v283;
						break 'b42;
					}
				}
				'b47: {
					v287 = and_r(R(core::array::from_fn(|r| vshlq_u32(v285.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v290 = add_r(v105, mul_r(splat(2u32 as u32), sub_r(v140, splat(1u32 as u32))));
					v292 = clt_r(v290, v118);
					v293 = bic_r(v70, v292);
					v296 = add64(v167, cat_w(bsl_r(v293, v118, v290), R([vdupq_n_u32(0); 8])));
					if v71 {
						if v71 {
							v330 = lda_u16(add64(v35, v296), v70);
							v331 = cat_w(v330, R([vdupq_n_u32(0); 8]));
							v298 = v331;
							break 'b47;
						} else {
							v298 = splat64(v24 as u64);
							break 'b47;
						}
					} else {
						v298 = splat64(v24 as u64);
						break 'b47;
					}
				}
				'b50: {
					v301 = add_r(v188, (lo::<8, 16>(and_r(v298, splat64(65535u64 as u64)))));
					v303 = add_r(v301, mul_r(v215, v287));
					v305 = clt_r(v303, v118);
					v306 = bic_r(v70, v305);
					v312 = lda_u64(add64(v35, add64(v167, cat_w(bsl_r(v306, v118, v303), R([vdupq_n_u32(0); 8])))), v70);
					v314 = cge_r(v287, splat(8u32 as u32));
					v315 = bic_r(v70, v314);
					v316 = (!0u64);
					v323 = lo::<8, 16>(and_r(v312, bsl_w(v315, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v287, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v316 as u64))));
					v324 = sub_r(v61, v66);
					if v74 {
						v341 = splat(16u32 as u32);
						break 'b50;
					} else {
						v337 = ((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v339 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v337 as u64))) as *const u8, iota(0), 152);
						v341 = v339;
						break 'b50;
					}
				}
				v345 = bsl_r(v70, add_r(add_r(v66, mul_r(v324, v341)), v323), v61);
				v77 = v345;
				break 'b5;
			}
		} else {
			v77 = v61;
			break 'b5;
		}
	}
	return v77;
}

/// `tape_parent`, called.
#[inline(never)]
unsafe fn b10_tape_parent(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
	let mut v4: R<8>;
	let mut v10: u64;
	let mut v12: R<16>;
	let mut v14: R<16>;
	let mut v15: R<16>;
	let mut v16: R<16>;
	let mut v17: R<16>;
	let mut v18: u64;
	let mut v20: R<8>;
	let mut v21: R<8>;
	let mut v22: u64;
	let mut v23: R<8>;
	let mut v24: bool;
	let mut v26: R<8>;
	let mut v27: u64;
	let mut v29: R<8>;
	let mut v30: R<8>;
	let mut v31: u64;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: bool;
	let mut v86: R<8>;
	let mut v87: R<16>;
	let mut v88: R<16>;
	let mut v89: R<16>;
	let mut v90: R<16>;
	let mut v39: R<16>;
	let mut v43: R<16>;
	let mut v41: R<16>;
	let mut v91: bool;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v49: R<16>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: bool;
	let mut v95: u64;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: bool;
	let mut v55: R<8>;
	let mut v58: R<8>;
	let mut v59: R<8>;
	let mut v60: R<16>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: bool;
	let mut v103: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<16>;
	let mut v108: R<8>;
	let mut v109: bool;
	let mut v66: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: R<16>;
	let mut v72: R<16>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: R<16>;
	let mut v79: R<8>;
	let mut v80: R<8>;
	let mut v83: R<16>;
	let mut v112: R<8>;
	let mut v113: u64;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v117: u64;
	let mut v119: R<8>;
	let mut v120: R<8>;
	let mut v121: R<8>;
	let mut v122: bool;
	let mut v125: R<16>;
	let mut v126: R<16>;
	let mut v127: R<16>;
	let mut v130: R<16>;
	let mut v131: R<16>;
	let mut v136: R<16>;
	let mut v133: R<16>;
	let mut v134: R<16>;
	let mut v128: R<16>;
	let mut v137: R<16>;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v143: R<16>;
	let mut v144: R<8>;
	let mut v145: R<8>;
	let mut v146: bool;
	let mut v149: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: R<16>;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: bool;
	let mut v160: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: R<16>;
	let mut v166: R<16>;
	let mut v167: R<8>;
	let mut v168: R<8>;
	let mut v170: R<8>;
	let mut v171: R<8>;
	let mut v172: R<16>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v176: R<16>;
	'b5: {
		v4 = k;
		v10 = 0u64;
		v12 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v4, 152);
		v14 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v15 = add64(v12, splat64(16u64 as u64));
		v16 = fla(cx.fp as u64 + 8, 152);
		v17 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v18 = (((cx.fp as u64 + 8).wrapping_add(first(&v4) as u64 * 152)) as *const u64).read_unaligned();
		v20 = ceq_r(a1, splat(0u32 as u32));
		v21 = and_r(v4, v20);
		v22 = (4294967295u32 as u64);
		v23 = bic_r(v4, v21);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = sub_r(a1, splat(1u32 as u32));
				v27 = (((cx.fp as u64 + 0).wrapping_add(first(&v23) as u64 * 152)) as *const u64).read_unaligned();
				v29 = eq64(v14, splat64(v27 as u64));
				v30 = bic_r(v23, v29);
				v31 = (l64(v15)[first(&v23)] as u64);
				v33 = eq64(v15, splat64(v31 as u64));
				v34 = bic_r(v23, v33);
				v35 = orr_r(v30, v34);
				v36 = any(&v35);
				if v36 {
					v39 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, v14, v15, v18, 0u32, v26);
					v43 = v39;
					break 'b6;
				} else {
					v41 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, v27, v31, v18, 0u32, v26);
					v43 = v41;
					break 'b6;
				}
			}
			v46 = eq64(and_r(v43, splat64(1u64 as u64)), splat64(0u64 as u64));
			v47 = and_r(v23, v46);
			v49 = bsl_w(v47, cat_w(v26, R([vdupq_n_u32(0); 8])), splat64(v22 as u64));
			v50 = orr_r(v21, v47);
			v51 = bic_r(v23, v50);
			v52 = any(&v51);
			if v52 {
				v55 = lo::<8, 16>(shr64(v43, (2u64 as u32) % 64));
				v58 = cge_r(sub_r(v55, splat(1u32 as u32)), a1);
				v59 = and_r(v51, v58);
				v60 = bsl_w(v59, splat64(v22 as u64), v49);
				v61 = orr_r(v50, v59);
				v62 = bic_r(v51, v61);
				v63 = any(&v62);
				if v63 {
					v66 = sub_r(a1, v55);
					v69 = ne64(and_r(v43, splat64(2u64 as u64)), splat64(0u64 as u64));
					v70 = and_r(v62, v69);
					v71 = cat_w(v66, R([vdupq_n_u32(0); 8]));
					v72 = bsl_w(v70, v71, v60);
					v73 = orr_r(v61, v70);
					v74 = bic_r(v62, v73);
					v76 = ceq_r(v66, splat(0u32 as u32));
					v77 = and_r(v74, v76);
					v78 = bsl_w(v77, splat64(v22 as u64), v72);
					v79 = orr_r(v73, v77);
					v80 = bic_r(v74, v79);
					v83 = bsl_w(v80, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v71), v78);
					(v86, v87, v88, v89, v90) = (v4, v83, splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
					break 'b5;
				} else {
					(v86, v87, v88, v89, v90) = (v4, v60, splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
					break 'b5;
				}
			} else {
				(v86, v87, v88, v89, v90) = (v4, v49, splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
				break 'b5;
			}
		} else {
			(v86, v87, v88, v89, v90) = (v4, splat64(v22 as u64), splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b13: {
			v91 = any(&v86);
			if v91 {
				v95 = 1u64.wrapping_shl(32u64 as u32);
				v98 = ne64(and_r(v87, splat64(v95 as u64)), splat64(0u64 as u64));
				v99 = and_r(v86, v98);
				v100 = any(&v99);
				if v100 {
					'b20: {
						v103 = lo::<8, 16>(v87);
						v105 = ceq_r(v103, splat(0u32 as u32));
						v106 = and_r(v99, v105);
						v107 = bsl_w(v106, splat64(v22 as u64), v88);
						v108 = bic_r(v99, v106);
						v109 = any(&v108);
						if v109 {
							'b21: {
								v112 = sub_r(v103, splat(1u32 as u32));
								v113 = (((cx.fp as u64 + 0).wrapping_add(first(&v108) as u64 * 152)) as *const u64).read_unaligned();
								v115 = eq64(v14, splat64(v113 as u64));
								v116 = bic_r(v108, v115);
								v117 = (l64(v15)[first(&v108)] as u64);
								v119 = eq64(v15, splat64(v117 as u64));
								v120 = bic_r(v108, v119);
								v121 = orr_r(v116, v120);
								v122 = any(&v121);
								if v122 {
									v130 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v108, v14, v15, v18, 0u32, v112);
									v131 = bsl_w(v108, v130, v89);
									v136 = v131;
									break 'b21;
								} else {
									v133 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v108, v113, v117, v18, 0u32, v112);
									v134 = bsl_w(v108, v133, v89);
									v136 = v134;
									break 'b21;
								}
							}
							v137 = bsl_w(v108, v136, v90);
							v140 = eq64(and_r(v137, splat64(1u64 as u64)), splat64(0u64 as u64));
							v141 = and_r(v108, v140);
							v143 = bsl_w(v141, cat_w(v112, R([vdupq_n_u32(0); 8])), v107);
							v144 = orr_r(v106, v141);
							v145 = bic_r(v108, v144);
							v146 = any(&v145);
							if v146 {
								v149 = lo::<8, 16>(shr64(v137, (2u64 as u32) % 64));
								v152 = cge_r(sub_r(v149, splat(1u32 as u32)), v103);
								v153 = and_r(v145, v152);
								v154 = bsl_w(v153, splat64(v22 as u64), v143);
								v155 = orr_r(v144, v153);
								v156 = bic_r(v145, v155);
								v157 = any(&v156);
								if v157 {
									v160 = sub_r(v103, v149);
									v163 = ne64(and_r(v137, splat64(2u64 as u64)), splat64(0u64 as u64));
									v164 = and_r(v156, v163);
									v165 = cat_w(v160, R([vdupq_n_u32(0); 8]));
									v166 = bsl_w(v164, v165, v154);
									v167 = orr_r(v155, v164);
									v168 = bic_r(v156, v167);
									v170 = ceq_r(v160, splat(0u32 as u32));
									v171 = and_r(v168, v170);
									v172 = bsl_w(v171, splat64(v22 as u64), v166);
									v173 = orr_r(v167, v171);
									v174 = bic_r(v168, v173);
									v176 = bsl_w(v174, orr_r(splat64(v95 as u64), v165), v172);
									(v125, v126, v127) = (v176, v136, v137);
									break 'b20;
								} else {
									(v125, v126, v127) = (v154, v136, v137);
									break 'b20;
								}
							} else {
								(v125, v126, v127) = (v143, v136, v137);
								break 'b20;
							}
						} else {
							(v125, v126, v127) = (v107, v89, v90);
							break 'b20;
						}
					}
					v128 = bsl_w(v99, v125, v87);
					(v86, v87, v88, v89, v90) = (v99, v128, v125, v126, v127);
					continue 'l5;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		return (lo::<8, 16>(v87));
	}
}

/// `clif_tape_size`, called.
#[inline(never)]
unsafe fn b11_clif_tape_size(cx: Cx, k: R<8>, a0: R<16>, a1: R<16>, a2: u64, a3: R<8>) -> R<8> {
	let mut v2: R<8>;
	let mut v9: u64;
	let mut v11: R<8>;
	let mut v12: R<8>;
	let mut v13: u64;
	let mut v15: R<8>;
	let mut v16: R<8>;
	let mut v17: R<8>;
	let mut v18: bool;
	let mut v20: R<16>;
	let mut v24: R<16>;
	let mut v22: R<16>;
	let mut v27: R<8>;
	let mut v28: R<8>;
	let mut v29: bool;
	let mut v32: R<8>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v37: R<8>;
	let mut v40: R<8>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v20 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, a0, a1, a2, 0u32, a3);
			v24 = v20;
			break 'b3;
		} else {
			v22 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v9, v13, a2, 0u32, a3);
			v24 = v22;
			break 'b3;
		}
	}
	'b6: {
		v27 = ne64(and_r(v24, splat64(1u64 as u64)), splat64(0u64 as u64));
		v28 = bic_r(v2, v27);
		v29 = any(&v28);
		if v29 {
			v32 = lo::<8, 16>(shr64(v24, (1u64 as u32) % 64));
			v34 = clt_r(v32, splat(1u32 as u32));
			v35 = bic_r(v28, v34);
			v37 = bsl_r(v28, bsl_r(v35, v32, splat(1u32 as u32)), splat(1u32 as u32));
			v40 = v37;
			break 'b6;
		} else {
			v40 = splat(1u32 as u32);
			break 'b6;
		}
	}
	return v40;
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe fn b12_clif_f16_get(cx: Cx, k: R<8>, a0: R<16>, a1: R<16>, a2: u64, a3: u32, a4: R<8>) -> R<16> {
	let mut v10: R<8>;
	let mut v18: u32;
	let mut v27: u64;
	let mut v38: R<8>;
	let mut v39: u32;
	let mut v41: R<8>;
	let mut v42: u32;
	let mut v43: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v74: R<8>;
	let mut v63: R<8>;
	let mut v65: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v71: u32;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: u64;
	let mut v83: R<16>;
	let mut v85: R<8>;
	let mut v86: R<16>;
	let mut v93: R<16>;
	let mut v96: R<16>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v110: R<8>;
	let mut v108: R<8>;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: bool;
	let mut v122: R<16>;
	let mut v112: R<8>;
	let mut v132: R<8>;
	let mut v130: R<8>;
	let mut v133: u32;
	let mut v134: bool;
	let mut v136: bool;
	let mut v145: R<8>;
	let mut v143: R<8>;
	let mut v146: R<8>;
	let mut v147: R<16>;
	let mut v149: R<16>;
	let mut v162: R<8>;
	let mut v163: R<16>;
	let mut v151: R<16>;
	let mut v153: u64;
	let mut v155: R<8>;
	let mut v158: R<16>;
	let mut v174: R<8>;
	let mut v175: R<16>;
	let mut v166: R<16>;
	let mut v168: R<8>;
	let mut v170: bool;
	let mut v185: R<8>;
	let mut v183: R<8>;
	let mut v188: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: R<8>;
	let mut v194: R<8>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v198: bool;
	let mut v202: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: R<16>;
	let mut v209: R<16>;
	let mut v212: R<8>;
	let mut v223: R<16>;
	let mut v214: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<16>;
	let mut v221: R<16>;
	let mut v232: R<8>;
	let mut v233: R<16>;
	let mut v226: R<8>;
	let mut v236: R<16>;
	let mut v251: R<8>;
	let mut v252: R<16>;
	let mut v238: R<8>;
	let mut v240: R<8>;
	let mut v241: R<8>;
	let mut v242: u64;
	let mut v245: R<16>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v259: R<16>;
	let mut v260: R<16>;
	let mut v261: R<16>;
	let mut v262: R<16>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: bool;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v272: bool;
	let mut v267: R<8>;
	let mut v275: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v281: R<8>;
	let mut v282: R<8>;
	let mut v287: R<16>;
	let mut v288: R<16>;
	let mut v289: R<16>;
	let mut v290: R<16>;
	let mut v291: u64;
	let mut v292: R<16>;
	let mut v293: R<16>;
	let mut v296: R<16>;
	let mut v298: R<16>;
	let mut v300: R<16>;
	let mut v304: R<16>;
	let mut v305: R<8>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<16>;
	let mut v316: R<16>;
	let mut v318: R<16>;
	let mut v319: R<16>;
	let mut v321: R<8>;
	let mut v323: R<8>;
	let mut v327: R<8>;
	let mut v337: R<8>;
	let mut v335: R<8>;
	let mut v339: u32;
	let mut v341: R<8>;
	let mut v344: R<8>;
	let mut v346: R<8>;
	let mut v347: R<8>;
	let mut v350: R<16>;
	let mut v352: R<16>;
	let mut v381: R<8>;
	let mut v382: R<16>;
	let mut v355: R<8>;
	let mut v357: R<8>;
	let mut v359: R<8>;
	let mut v360: R<8>;
	let mut v366: R<16>;
	let mut v368: R<8>;
	let mut v369: R<8>;
	let mut v375: R<16>;
	'b3: {
		v10 = k;
		v18 = 0u32;
		v27 = 0u64;
		v38 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v39 = 4u32.wrapping_mul(a3);
		v41 = and_r(R(core::array::from_fn(|r| vshlq_u32(v38.0[r], vdupq_n_s32(-(((v39 as u32) % 32) as i32))))), splat(15u32 as u32));
		v42 = 1u32.wrapping_add(a3);
		v43 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v48 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v49 = mul_r(v43, v48);
		v54 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v55 = add_r(v49, v54);
		if ((v42 == 0u32)) {
			v74 = v55;
			break 'b3;
		} else {
			'b8: {
				v63 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
				v65 = sub_r(v63, R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v67 = clt_r(v65, splat(1024u32 as u32));
				v68 = bic_r(v10, v67);
				v69 = bsl_r(v68, splat(1024u32 as u32), v65);
				v71 = 20u32.wrapping_add(4u32.wrapping_mul(v42));
				if ((v71 == 12u32)) {
					v110 = splat(16u32 as u32);
					break 'b8;
				} else {
					v108 = lda_u32(add64(a1, splat64((((v71.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
					v110 = v108;
					break 'b8;
				}
			}
			v112 = add_r(v55, mul_r(v69, v110));
			v74 = v112;
			break 'b3;
		}
	}
	'b11: {
		v76 = cge_r(v41, splat(8u32 as u32));
		v77 = bic_r(v10, v76);
		v78 = (!0u64);
		v83 = bsl_w(v77, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v41, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v78 as u64));
		v85 = mul_r(and_r(a4, splat(1023u32 as u32)), v41);
		v86 = cat_w(v74, R([vdupq_n_u32(0); 8]));
		v93 = lda_u64(add64(a0, add64(v86, cat_w(v85, R([vdupq_n_u32(0); 8])))), v10);
		v96 = and_r(v93, v83);
		v98 = eq64(v96, v83);
		v99 = and_r(v10, v98);
		v100 = bic_r(v10, v98);
		v101 = any(&v99);
		if v101 {
			'b12: {
				v115 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v116 = 44u32.wrapping_add(v115);
				v117 = (v116 == 12u32);
				v119 = v117;
				if v119 {
					v132 = splat(16u32 as u32);
					break 'b12;
				} else {
					v130 = lda_u32(add64(a1, splat64((((v116.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
					v132 = v130;
					break 'b12;
				}
			}
			'b15: {
				v133 = 60u32.wrapping_add(v115);
				v134 = (v133 == 12u32);
				v136 = v134;
				if v136 {
					v145 = splat(16u32 as u32);
					break 'b15;
				} else {
					v143 = lda_u32(add64(a1, splat64((((v133.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
					v145 = v143;
					break 'b15;
				}
			}
			'b18: {
				v146 = mul_r(v43, splat(4u32 as u32));
				v147 = cat_w(v145, R([vdupq_n_u32(0); 8]));
				v149 = add64(v147, cat_w(v146, R([vdupq_n_u32(0); 8])));
				if v101 {
					v162 = lda_u32(add64(a0, v149), v99);
					v163 = cat_w(v162, R([vdupq_n_u32(0); 8]));
					v151 = v163;
					break 'b18;
				} else {
					v151 = splat64(v27 as u64);
					break 'b18;
				}
			}
			'b21: {
				v153 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v155 = lo::<8, 16>(and_r(v151, splat64(v153 as u64)));
				v158 = add64(v147, cat_w(add_r(v146, splat(4u32 as u32)), R([vdupq_n_u32(0); 8])));
				if v101 {
					v174 = lda_u32(add64(a0, v158), v99);
					v175 = cat_w(v174, R([vdupq_n_u32(0); 8]));
					v166 = v175;
					break 'b21;
				} else {
					v166 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v168 = lo::<8, 16>(and_r(v166, splat64(v153 as u64)));
				v170 = false;
				if v170 {
					v185 = splat(16u32 as u32);
					break 'b24;
				} else {
					v183 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
					v185 = v183;
					break 'b24;
				}
			}
			'b29: {
				v188 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v185, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v146);
				v190 = clt_r(splat(4u32 as u32), v188);
				v191 = bic_r(v99, v190);
				v192 = bsl_r(v191, v188, splat(4u32 as u32));
				v194 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v196 = ceq_r(v194, splat(0u32 as u32));
				v197 = bic_r(v99, v196);
				v198 = any(&v197);
				if v198 {
					'b32: {
						v202 = add_r(v155, mul_r(splat(2u32 as u32), sub_r(v194, splat(1u32 as u32))));
						v204 = clt_r(v202, v168);
						v205 = bic_r(v197, v204);
						v206 = bsl_r(v205, v168, v202);
						v207 = cat_w(v132, R([vdupq_n_u32(0); 8]));
						v209 = add64(v207, cat_w(v206, R([vdupq_n_u32(0); 8])));
						if v198 {
							if v198 {
								v232 = lda_u16(add64(a0, v209), v197);
								v233 = cat_w(v232, R([vdupq_n_u32(0); 8]));
								v223 = v233;
								break 'b32;
							} else {
								v223 = splat64(v27 as u64);
								break 'b32;
							}
						} else {
							v223 = splat64(v27 as u64);
							break 'b32;
						}
					}
					v226 = bsl_r(v197, (lo::<8, 16>(and_r(v223, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v212 = v226;
					break 'b29;
				} else {
					v212 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v214 = add_r(v155, mul_r(splat(2u32 as u32), v194));
				v216 = clt_r(v214, v168);
				v217 = bic_r(v99, v216);
				v218 = bsl_r(v217, v168, v214);
				v219 = cat_w(v132, R([vdupq_n_u32(0); 8]));
				v221 = add64(v219, cat_w(v218, R([vdupq_n_u32(0); 8])));
				if v101 {
					if v101 {
						v251 = lda_u16(add64(a0, v221), v99);
						v252 = cat_w(v251, R([vdupq_n_u32(0); 8]));
						v236 = v252;
						break 'b37;
					} else {
						v236 = splat64(v27 as u64);
						break 'b37;
					}
				} else {
					v236 = splat64(v27 as u64);
					break 'b37;
				}
			}
			v238 = lo::<8, 16>(and_r(v236, splat64(65535u64 as u64)));
			v240 = add_r(v155, mul_r(splat(2u32 as u32), v192));
			v241 = and_r(a4, splat(255u32 as u32));
			v242 = (9259542123273814144u64 as u64);
			v245 = mul64(cat_w(v241, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v99, v212, splat(v18 as u32), splat(v18 as u32), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat(v18 as u32), v212);
			'l38: loop {
				'b43: {
					v265 = any(&v255);
					if v265 {
						v270 = clt_r(v256, v238);
						v271 = and_r(v255, v270);
						v272 = any(&v271);
						if v272 {
							v275 = add_r(v240, v256);
							v277 = clt_r(v275, v168);
							v278 = and_r(v271, v277);
							v279 = bic_r(v271, v277);
							v281 = bsl_r(v279, v168, bsl_r(v278, v275, v257));
							v282 = bsl_r(v271, v281, v258);
							v287 = lda_u64(add64(a0, add64(v219, cat_w(v282, R([vdupq_n_u32(0); 8])))), v271);
							v288 = bsl_w(v271, v287, v259);
							v289 = bsl_w(v271, v288, v260);
							v290 = bsl_w(v271, v289, v261);
							v291 = (v242 as u64);
							v292 = orr_r(v290, splat64(v291 as u64));
							v293 = v245;
							v296 = sub64(v292, and_r(v293, splat64(((!v291)) as u64)));
							v298 = and_r(mvn_r(v290), v293);
							v300 = mvn_r(eor_r(v290, v293));
							v304 = and_r(splat64(v291 as u64), orr_r(v298, and_r(v300, mvn_r(v296))));
							v305 = sub_r(v238, v256);
							v307 = cge_r(v305, splat(8u32 as u32));
							v308 = and_r(v271, v307);
							v309 = bic_r(v271, v307);
							v310 = bsl_w(v308, v304, v262);
							v316 = bsl_w(v309, and_r(v304, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v305), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v310);
							v318 = v316;
							v319 = { let w0 = l64(v318); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v321 = bsl_r(v271, (lo::<8, 16>(v319)), v263);
							v323 = bsl_r(v271, add_r(v264, v321), v264);
							if v272 {
								v327 = bsl_r(v271, add_r(v256, splat(8u32 as u32)), v256);
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v271, v327, v281, v282, v288, v289, v290, v316, v321, v323);
								continue 'l38;
							} else {
								v267 = v323;
								break 'b43;
							}
						} else {
							v267 = v264;
							break 'b43;
						}
					} else {
						v267 = v264;
						break 'b43;
					}
				}
				'b48: {
					if v170 {
						v337 = splat(16u32 as u32);
						break 'b48;
					} else {
						v335 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
						v337 = v335;
						break 'b48;
					}
				}
				'b53: {
					v339 = (v115.wrapping_add(16u32) & 31u32);
					v341 = and_r(R(core::array::from_fn(|r| vshlq_u32(v337.0[r], vdupq_n_s32(-(((v339 as u32) % 32) as i32))))), splat(15u32 as u32));
					v344 = add_r(v155, mul_r(splat(2u32 as u32), sub_r(v192, splat(1u32 as u32))));
					v346 = clt_r(v344, v168);
					v347 = bic_r(v99, v346);
					v350 = add64(v219, cat_w(bsl_r(v347, v168, v344), R([vdupq_n_u32(0); 8])));
					if v101 {
						if v101 {
							v381 = lda_u16(add64(a0, v350), v99);
							v382 = cat_w(v381, R([vdupq_n_u32(0); 8]));
							v352 = v382;
							break 'b53;
						} else {
							v352 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v352 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v355 = add_r(v240, (lo::<8, 16>(and_r(v352, splat64(65535u64 as u64)))));
				v357 = add_r(v355, mul_r(v267, v341));
				v359 = clt_r(v357, v168);
				v360 = bic_r(v99, v359);
				v366 = lda_u64(add64(a0, add64(v219, cat_w(bsl_r(v360, v168, v357), R([vdupq_n_u32(0); 8])))), v99);
				v368 = cge_r(v341, splat(8u32 as u32));
				v369 = bic_r(v99, v368);
				v375 = and_r(v366, bsl_w(v369, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v341, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v78 as u64)));
				v122 = v375;
				break 'b11;
			}
		} else {
			v122 = splat64(v27 as u64);
			break 'b11;
		}
	}
	return bsl_w(v100, v96, v122);
}

/// `tape_code`, called.
#[inline(never)]
unsafe fn b13_tape_code(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<16> {
	let mut v0: R<8>;
	let mut v5: u64;
	let mut v7: u32;
	let mut v10: u64;
	let mut v11: R<8>;
	v0 = k;
	v5 = (((a0 as u64)) as *const u64).read_unaligned();
	v7 = (((a0.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
	v10 = v5.wrapping_add(((((v7 as i32)) as u64)));
	v11 = b21_tape_number(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
	return add64(splat64(v10 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64)));
}

/// `tape_next`, called.
#[inline(never)]
unsafe fn b14_tape_next(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v6: R<8>;
	let mut v12: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: R<8>;
	let mut v25: R<8>;
	let mut v26: u64;
	let mut v27: R<8>;
	let mut v28: bool;
	let mut v30: R<8>;
	let mut v31: R<16>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v37: R<16>;
	let mut v38: R<8>;
	let mut v39: R<8>;
	let mut v40: bool;
	let mut v75: R<8>;
	let mut v76: R<16>;
	let mut v77: R<16>;
	let mut v78: R<16>;
	let mut v79: R<16>;
	let mut v44: R<8>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: R<16>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: bool;
	let mut v80: bool;
	let mut v55: R<8>;
	let mut v58: R<8>;
	let mut v59: R<8>;
	let mut v60: R<16>;
	let mut v61: R<16>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: R<16>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v72: R<16>;
	let mut v88: u64;
	let mut v91: R<8>;
	let mut v92: R<8>;
	let mut v93: bool;
	let mut v96: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<16>;
	let mut v101: R<8>;
	let mut v102: bool;
	let mut v82: R<8>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: bool;
	let mut v105: R<8>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v110: R<8>;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v113: bool;
	let mut v116: R<16>;
	let mut v117: R<16>;
	let mut v118: R<16>;
	let mut v170: R<16>;
	let mut v172: R<16>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v177: bool;
	let mut v180: R<8>;
	let mut v121: R<16>;
	let mut v122: R<16>;
	let mut v127: R<16>;
	let mut v124: R<16>;
	let mut v125: R<16>;
	let mut v119: R<16>;
	let mut v183: R<8>;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v188: R<8>;
	let mut v191: R<8>;
	let mut v128: R<16>;
	let mut v131: R<8>;
	let mut v132: R<8>;
	let mut v134: R<16>;
	let mut v135: R<8>;
	let mut v136: R<8>;
	let mut v137: bool;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v195: R<8>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v199: bool;
	let mut v140: R<8>;
	let mut v143: R<8>;
	let mut v144: R<8>;
	let mut v145: R<16>;
	let mut v146: R<8>;
	let mut v147: R<8>;
	let mut v148: bool;
	let mut v208: u32;
	let mut v206: u32;
	let mut v151: R<8>;
	let mut v154: R<8>;
	let mut v155: R<8>;
	let mut v156: R<16>;
	let mut v157: R<16>;
	let mut v158: R<8>;
	let mut v159: R<8>;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v163: R<16>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v167: R<16>;
	let mut v210: R<8>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v217: R<16>;
	let mut v219: R<16>;
	let mut v222: R<8>;
	let mut v223: R<8>;
	let mut v224: bool;
	let mut v227: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v232: R<8>;
	let mut v235: R<8>;
	let mut v236: R<8>;
	let mut v237: R<8>;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v241: R<8>;
	let mut v250: u32;
	let mut v248: u32;
	let mut v252: R<8>;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v263: R<8>;
	'b5: {
		v6 = k;
		v12 = 0u64;
		v17 = (cx.fp as u64 + 0);
		{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v6)] as *const u8, (v17 as u64) as *mut u8, 152); }
		v19 = (((v17 as u64)) as *const u64).read_unaligned();
		v20 = v17.wrapping_add(16u64);
		v21 = (cx.fp as u64 + 8);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v24 = ceq_r(a1, splat(0u32 as u32));
		v25 = and_r(v6, v24);
		v26 = (4294967295u32 as u64);
		v27 = bic_r(v6, v25);
		v28 = any(&v27);
		if v28 {
			v30 = sub_r(a1, splat(1u32 as u32));
			v31 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v27, v19, v20, v22, 0u32, v30);
			v34 = eq64(and_r(v31, splat64(1u64 as u64)), splat64(0u64 as u64));
			v35 = and_r(v27, v34);
			v37 = bsl_w(v35, cat_w(v30, R([vdupq_n_u32(0); 8])), splat64(v26 as u64));
			v38 = orr_r(v25, v35);
			v39 = bic_r(v27, v38);
			v40 = any(&v39);
			if v40 {
				v44 = lo::<8, 16>(shr64(v31, (2u64 as u32) % 64));
				v47 = cge_r(sub_r(v44, splat(1u32 as u32)), a1);
				v48 = and_r(v39, v47);
				v49 = bsl_w(v48, splat64(v26 as u64), v37);
				v50 = orr_r(v38, v48);
				v51 = bic_r(v39, v50);
				v52 = any(&v51);
				if v52 {
					v55 = sub_r(a1, v44);
					v58 = ne64(and_r(v31, splat64(2u64 as u64)), splat64(0u64 as u64));
					v59 = and_r(v51, v58);
					v60 = cat_w(v55, R([vdupq_n_u32(0); 8]));
					v61 = bsl_w(v59, v60, v49);
					v62 = orr_r(v50, v59);
					v63 = bic_r(v51, v62);
					v65 = ceq_r(v55, splat(0u32 as u32));
					v66 = and_r(v63, v65);
					v67 = bsl_w(v66, splat64(v26 as u64), v61);
					v68 = orr_r(v62, v66);
					v69 = bic_r(v63, v68);
					v72 = bsl_w(v69, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v60), v67);
					(v75, v76, v77, v78, v79) = (v6, v72, splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
					break 'b5;
				} else {
					(v75, v76, v77, v78, v79) = (v6, v49, splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
					break 'b5;
				}
			} else {
				(v75, v76, v77, v78, v79) = (v6, v37, splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
				break 'b5;
			}
		} else {
			(v75, v76, v77, v78, v79) = (v6, splat64(v26 as u64), splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v80 = any(&v75);
			if v80 {
				v88 = 1u64.wrapping_shl(32u64 as u32);
				v91 = ne64(and_r(v76, splat64(v88 as u64)), splat64(0u64 as u64));
				v92 = and_r(v75, v91);
				v93 = any(&v92);
				if v93 {
					'b19: {
						v96 = lo::<8, 16>(v76);
						v98 = ceq_r(v96, splat(0u32 as u32));
						v99 = and_r(v92, v98);
						v100 = bsl_w(v99, splat64(v26 as u64), v77);
						v101 = bic_r(v92, v99);
						v102 = any(&v101);
						if v102 {
							'b23: {
								v105 = sub_r(v96, splat(1u32 as u32));
								v107 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
								v108 = bic_r(v101, v107);
								v110 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
								v111 = bic_r(v101, v110);
								v112 = orr_r(v108, v111);
								v113 = any(&v112);
								if v113 {
									v121 = b25_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v101, v19, v20, v22, 0u32, v105);
									v122 = bsl_w(v101, v121, v78);
									v127 = v122;
									break 'b23;
								} else {
									v124 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v101, v19, v20, v22, 0u32, v105);
									v125 = bsl_w(v101, v124, v78);
									v127 = v125;
									break 'b23;
								}
							}
							v128 = bsl_w(v101, v127, v79);
							v131 = eq64(and_r(v128, splat64(1u64 as u64)), splat64(0u64 as u64));
							v132 = and_r(v101, v131);
							v134 = bsl_w(v132, cat_w(v105, R([vdupq_n_u32(0); 8])), v100);
							v135 = orr_r(v99, v132);
							v136 = bic_r(v101, v135);
							v137 = any(&v136);
							if v137 {
								v140 = lo::<8, 16>(shr64(v128, (2u64 as u32) % 64));
								v143 = cge_r(sub_r(v140, splat(1u32 as u32)), v96);
								v144 = and_r(v136, v143);
								v145 = bsl_w(v144, splat64(v26 as u64), v134);
								v146 = orr_r(v135, v144);
								v147 = bic_r(v136, v146);
								v148 = any(&v147);
								if v148 {
									v151 = sub_r(v96, v140);
									v154 = ne64(and_r(v128, splat64(2u64 as u64)), splat64(0u64 as u64));
									v155 = and_r(v147, v154);
									v156 = cat_w(v151, R([vdupq_n_u32(0); 8]));
									v157 = bsl_w(v155, v156, v145);
									v158 = orr_r(v146, v155);
									v159 = bic_r(v147, v158);
									v161 = ceq_r(v151, splat(0u32 as u32));
									v162 = and_r(v159, v161);
									v163 = bsl_w(v162, splat64(v26 as u64), v157);
									v164 = orr_r(v158, v162);
									v165 = bic_r(v159, v164);
									v167 = bsl_w(v165, orr_r(splat64(v88 as u64), v156), v163);
									(v116, v117, v118) = (v167, v127, v128);
									break 'b19;
								} else {
									(v116, v117, v118) = (v145, v127, v128);
									break 'b19;
								}
							} else {
								(v116, v117, v118) = (v134, v127, v128);
								break 'b19;
							}
						} else {
							(v116, v117, v118) = (v100, v78, v79);
							break 'b19;
						}
					}
					v119 = bsl_w(v92, v116, v76);
					(v75, v76, v77, v78, v79) = (v92, v119, v116, v117, v118);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		'b22: {
			v82 = lo::<8, 16>(v76);
			v84 = ceq_r(v82, splat(4294967295u32 as u32));
			v85 = bic_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b24: {
					v170 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v85, v19, v20, v22, 0u32, v82);
					v172 = v170;
					v175 = ne64(and_r(v172, splat64(1u64 as u64)), splat64(0u64 as u64));
					v176 = bic_r(v85, v175);
					v177 = any(&v176);
					if v177 {
						v183 = lo::<8, 16>(shr64(v172, (1u64 as u32) % 64));
						v185 = clt_r(v183, splat(1u32 as u32));
						v186 = bic_r(v176, v185);
						v188 = bsl_r(v176, bsl_r(v186, v183, splat(1u32 as u32)), splat(1u32 as u32));
						v191 = v188;
						break 'b24;
					} else {
						v191 = splat(1u32 as u32);
						break 'b24;
					}
				}
				'b31: {
					v192 = add_r(v82, v191);
					v193 = add_r(v82, splat(1u32 as u32));
					v195 = clt_r(v192, v193);
					v196 = bic_r(v85, v195);
					v197 = bsl_r(v196, v192, v193);
					v199 = false;
					if v199 {
						v208 = 16u32;
						break 'b31;
					} else {
						v206 = (((v20.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v208 = v206;
						break 'b31;
					}
				}
				'b34: {
					v210 = clt_r(v197, splat(v208 as u32));
					v211 = bic_r(v85, v210);
					v212 = bsl_r(v211, splat(v208 as u32), v197);
					v214 = clt_r(v212, v193);
					v215 = bic_r(v85, v214);
					v216 = bsl_r(v215, v212, v193);
					v217 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v85, v19, v20, v22, 0u32, a1);
					v219 = v217;
					v222 = ne64(and_r(v219, splat64(1u64 as u64)), splat64(0u64 as u64));
					v223 = bic_r(v85, v222);
					v224 = any(&v223);
					if v224 {
						v227 = lo::<8, 16>(shr64(v219, (1u64 as u32) % 64));
						v229 = clt_r(v227, splat(1u32 as u32));
						v230 = bic_r(v223, v229);
						v232 = bsl_r(v223, bsl_r(v230, v227, splat(1u32 as u32)), splat(1u32 as u32));
						v235 = v232;
						break 'b34;
					} else {
						v235 = splat(1u32 as u32);
						break 'b34;
					}
				}
				'b37: {
					v236 = add_r(a1, v235);
					v237 = add_r(a1, splat(1u32 as u32));
					v239 = clt_r(v236, v237);
					v240 = bic_r(v85, v239);
					v241 = bsl_r(v240, v236, v237);
					if v199 {
						v250 = 16u32;
						break 'b37;
					} else {
						v248 = (((v20.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v250 = v248;
						break 'b37;
					}
				}
				v252 = clt_r(v241, splat(v250 as u32));
				v253 = bic_r(v85, v252);
				v254 = bsl_r(v253, splat(v250 as u32), v241);
				v256 = clt_r(v254, v237);
				v257 = bic_r(v85, v256);
				v258 = bsl_r(v257, v254, v237);
				v260 = clt_r(v258, v216);
				v261 = bic_r(v85, v260);
				v263 = bsl_r(v85, bsl_r(v261, splat(4294967295u32 as u32), v258), splat(4294967295u32 as u32));
				v180 = v263;
				break 'b22;
			} else {
				v180 = splat(4294967295u32 as u32);
				break 'b22;
			}
		}
		return v180;
	}
}

/// `tape_siblings_end`, called.
#[inline(never)]
unsafe fn b15_tape_siblings_end(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v5: R<8>;
	let mut v7: R<8>;
	let mut v8: R<8>;
	let mut v9: bool;
	let mut v11: R<8>;
	let mut v12: R<8>;
	let mut v15: R<8>;
	'b3: {
		v0 = k;
		v5 = b22_tape_parent(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a1);
		v7 = ceq_r(v5, splat(4294967295u32 as u32));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v8, a0, v5);
			v12 = bsl_r(v8, v11, splat(0u32 as u32));
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v15;
}

/// `tape_next_in`, called.
#[inline(never)]
unsafe fn b16_tape_next_in(cx: Cx, k: R<8>, a0: u64, a1: R<8>, a2: R<8>) -> R<8> {
	let mut v2: R<8>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: R<16>;
	let mut v21: R<8>;
	let mut v22: R<8>;
	let mut v23: bool;
	let mut v26: R<8>;
	let mut v28: R<8>;
	let mut v29: R<8>;
	let mut v31: R<8>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: R<8>;
	let mut v38: R<8>;
	let mut v39: R<8>;
	let mut v40: R<8>;
	let mut v45: u32;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	'b3: {
		v2 = k;
		v12 = (cx.fp as u64 + 0);
		{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v2)] as *const u8, (v12 as u64) as *mut u8, 152); }
		v14 = (((v12 as u64)) as *const u64).read_unaligned();
		v15 = v12.wrapping_add(16u64);
		v16 = (cx.fp as u64 + 8);
		v17 = (((v16 as u64)) as *const u64).read_unaligned();
		v18 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v2, v14, v15, v17, 0u32, a1);
		v21 = ne64(and_r(v18, splat64(1u64 as u64)), splat64(0u64 as u64));
		v22 = bic_r(v2, v21);
		v23 = any(&v22);
		if v23 {
			v26 = lo::<8, 16>(shr64(v18, (1u64 as u32) % 64));
			v28 = clt_r(v26, splat(1u32 as u32));
			v29 = bic_r(v22, v28);
			v31 = bsl_r(v22, bsl_r(v29, v26, splat(1u32 as u32)), splat(1u32 as u32));
			v34 = v31;
			break 'b3;
		} else {
			v34 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v35 = add_r(a1, v34);
	v36 = add_r(a1, splat(1u32 as u32));
	v38 = clt_r(v35, v36);
	v39 = bic_r(v2, v38);
	v40 = bsl_r(v39, v35, v36);
	v45 = (((v15.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v47 = clt_r(v40, splat(v45 as u32));
	v48 = bic_r(v2, v47);
	v49 = bsl_r(v48, splat(v45 as u32), v40);
	v51 = clt_r(v49, v36);
	v52 = bic_r(v2, v51);
	v53 = bsl_r(v52, v49, v36);
	v55 = clt_r(v53, a2);
	v56 = bic_r(v2, v55);
	return bsl_r(v56, splat(4294967295u32 as u32), v53);
}

/// `tape_flags`, called.
#[inline(never)]
unsafe fn b17_tape_flags(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v4: R<16>;
	let mut v6: R<8>;
	v0 = k;
	v4 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
	v6 = lda_u8(add64(v4, splat64(4u64 as u64)), v0);
	return v6;
}

/// `tape_end_of`, called.
#[inline(never)]
unsafe fn b18_tape_end_of(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v2: R<8>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: R<16>;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v21: bool;
	let mut v24: R<8>;
	let mut v26: R<8>;
	let mut v27: R<8>;
	let mut v29: R<8>;
	let mut v32: R<8>;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v36: R<8>;
	let mut v37: R<8>;
	let mut v38: R<8>;
	let mut v43: u32;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64 + 0);
		{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v2)] as *const u8, (v10 as u64) as *mut u8, 152); }
		v12 = (((v10 as u64)) as *const u64).read_unaligned();
		v13 = v10.wrapping_add(16u64);
		v14 = (cx.fp as u64 + 8);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v12, v13, v15, 0u32, a1);
		v19 = ne64(and_r(v16, splat64(1u64 as u64)), splat64(0u64 as u64));
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			v24 = lo::<8, 16>(shr64(v16, (1u64 as u32) % 64));
			v26 = clt_r(v24, splat(1u32 as u32));
			v27 = bic_r(v20, v26);
			v29 = bsl_r(v20, bsl_r(v27, v24, splat(1u32 as u32)), splat(1u32 as u32));
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v33 = add_r(a1, v32);
	v34 = add_r(a1, splat(1u32 as u32));
	v36 = clt_r(v33, v34);
	v37 = bic_r(v2, v36);
	v38 = bsl_r(v37, v33, v34);
	v43 = (((v13.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v45 = clt_r(v38, splat(v43 as u32));
	v46 = bic_r(v2, v45);
	v47 = bsl_r(v46, splat(v43 as u32), v38);
	v49 = clt_r(v47, v34);
	v50 = bic_r(v2, v49);
	return bsl_r(v50, v47, v34);
}

/// `tape_first_child`, called.
#[inline(never)]
unsafe fn b19_tape_first_child(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v2: R<8>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<16>;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: bool;
	let mut v23: R<8>;
	let mut v25: R<8>;
	let mut v26: R<8>;
	let mut v28: R<8>;
	let mut v31: R<8>;
	let mut v33: R<8>;
	let mut v34: R<8>;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64 + 0);
		{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v2)] as *const u8, (v9 as u64) as *mut u8, 152); }
		v11 = (((v9 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(16u64);
		v13 = (cx.fp as u64 + 8);
		v14 = (((v13 as u64)) as *const u64).read_unaligned();
		v15 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v11, v12, v14, 0u32, a1);
		v18 = ne64(and_r(v15, splat64(1u64 as u64)), splat64(0u64 as u64));
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v23 = lo::<8, 16>(shr64(v15, (1u64 as u32) % 64));
			v25 = clt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v19, v25);
			v28 = bsl_r(v19, bsl_r(v26, v23, splat(1u32 as u32)), splat(1u32 as u32));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v33 = cgt_r(v31, splat(1u32 as u32));
	v34 = bic_r(v2, v33);
	return bsl_r(v34, splat(4294967295u32 as u32), add_r(a1, splat(1u32 as u32)));
}

/// `tape_size`, called.
#[inline(never)]
unsafe fn b20_tape_size(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v4: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: R<8>;
	v0 = k;
	v4 = (cx.fp as u64 + 0);
	{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v0)] as *const u8, (v4 as u64) as *mut u8, 152); }
	v6 = (((v4 as u64)) as *const u64).read_unaligned();
	v7 = v4.wrapping_add(16u64);
	v8 = (cx.fp as u64 + 8);
	v9 = (((v8 as u64)) as *const u64).read_unaligned();
	v10 = b23_clif_tape_size(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v6, v7, v9, a1);
	return v10;
}

/// `tape_number`, called.
#[inline(never)]
unsafe fn b21_tape_number(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v11: R<8>;
	let mut v18: u32;
	let mut v24: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: R<8>;
	let mut v42: u32;
	let mut v43: R<8>;
	let mut v48: u32;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: R<16>;
	let mut v58: R<8>;
	let mut v61: R<8>;
	let mut v66: u32;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: R<8>;
	let mut v86: u32;
	let mut v84: u32;
	let mut v95: u32;
	let mut v93: u32;
	let mut v96: R<8>;
	let mut v97: u64;
	let mut v99: R<16>;
	let mut v112: R<8>;
	let mut v113: R<16>;
	let mut v101: R<16>;
	let mut v103: u64;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v108: R<16>;
	let mut v122: R<8>;
	let mut v123: R<16>;
	let mut v116: R<16>;
	let mut v118: R<8>;
	let mut v133: u32;
	let mut v131: u32;
	let mut v136: R<8>;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v142: R<8>;
	let mut v144: R<8>;
	let mut v145: R<8>;
	let mut v146: bool;
	let mut v150: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: R<8>;
	let mut v155: u64;
	let mut v157: R<16>;
	let mut v160: R<8>;
	let mut v171: R<16>;
	let mut v162: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: u64;
	let mut v169: R<16>;
	let mut v180: R<8>;
	let mut v181: R<16>;
	let mut v174: R<8>;
	let mut v184: R<16>;
	let mut v199: R<8>;
	let mut v200: R<16>;
	let mut v186: R<8>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: u64;
	let mut v193: R<16>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: R<16>;
	let mut v208: R<16>;
	let mut v209: R<16>;
	let mut v210: R<16>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v213: bool;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: bool;
	let mut v215: R<8>;
	let mut v223: R<8>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v235: R<16>;
	let mut v236: R<16>;
	let mut v237: R<16>;
	let mut v238: R<16>;
	let mut v239: u64;
	let mut v240: R<16>;
	let mut v241: R<16>;
	let mut v244: R<16>;
	let mut v246: R<16>;
	let mut v248: R<16>;
	let mut v252: R<16>;
	let mut v253: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<16>;
	let mut v264: R<16>;
	let mut v266: R<16>;
	let mut v267: R<16>;
	let mut v269: R<8>;
	let mut v271: R<8>;
	let mut v275: R<8>;
	let mut v285: u32;
	let mut v283: u32;
	let mut v287: u32;
	let mut v290: R<8>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v296: R<16>;
	let mut v298: R<16>;
	let mut v330: R<8>;
	let mut v331: R<16>;
	let mut v301: R<8>;
	let mut v303: R<8>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v307: R<8>;
	let mut v312: R<16>;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v316: u64;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v341: u32;
	let mut v339: u32;
	let mut v345: R<8>;
	'b5: {
		v11 = k;
		v18 = 0u32;
		v24 = 0u64;
		v33 = (cx.fp as u64 + 0);
		{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v11)] as *const u8, (v33 as u64) as *mut u8, 152); }
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v36 = v33.wrapping_add(16u64);
		v37 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v42 = (((v36.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v43 = mul_r(v37, splat(v42 as u32));
		v48 = (((v36.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v49 = add_r(v43, splat(v48 as u32));
		v50 = and_r(a1, splat(1023u32 as u32));
		v51 = cat_w(v49, R([vdupq_n_u32(0); 8]));
		v58 = lda_u8(add64(splat64(v35 as u64), add64(v51, cat_w(v50, R([vdupq_n_u32(0); 8])))), v11);
		v61 = lo::<8, 16>(and_r(cat_w(v58, R([vdupq_n_u32(0); 8])), splat64(255u64 as u64)));
		v66 = (((v36.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v68 = clt_r(v61, splat(v66 as u32));
		v69 = and_r(v11, v68);
		v70 = bic_r(v11, v69);
		v71 = any(&v70);
		if v71 {
			'b6: {
				v74 = false;
				if v74 {
					v86 = 16u32;
					break 'b6;
				} else {
					v84 = (((v36.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v86 = v84;
					break 'b6;
				}
			}
			'b9: {
				if v74 {
					v95 = 16u32;
					break 'b9;
				} else {
					v93 = (((v36.wrapping_add((((60u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = v93;
					break 'b9;
				}
			}
			'b12: {
				v96 = mul_r(v37, splat(4u32 as u32));
				v97 = (v95 as u64);
				v99 = add64(splat64(v97 as u64), cat_w(v96, R([vdupq_n_u32(0); 8])));
				if v71 {
					v112 = ld_u32((0u64.wrapping_add((v97 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v70, v96), 1);
					v113 = cat_w(v112, R([vdupq_n_u32(0); 8]));
					v101 = v113;
					break 'b12;
				} else {
					v101 = splat64(v24 as u64);
					break 'b12;
				}
			}
			'b15: {
				v103 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v105 = lo::<8, 16>(and_r(v101, splat64(v103 as u64)));
				v106 = add_r(v96, splat(4u32 as u32));
				v108 = add64(splat64(v97 as u64), cat_w(v106, R([vdupq_n_u32(0); 8])));
				if v71 {
					v122 = ld_u32((0u64.wrapping_add((v97 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v70, v106), 1);
					v123 = cat_w(v122, R([vdupq_n_u32(0); 8]));
					v116 = v123;
					break 'b15;
				} else {
					v116 = splat64(v24 as u64);
					break 'b15;
				}
			}
			'b18: {
				v118 = lo::<8, 16>(and_r(v116, splat64(v103 as u64)));
				if v74 {
					v133 = 16u32;
					break 'b18;
				} else {
					v131 = (((v36.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v133 = v131;
					break 'b18;
				}
			}
			'b23: {
				v136 = sub_r(splat(v133.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v96);
				v138 = clt_r(splat(4u32 as u32), v136);
				v139 = bic_r(v70, v138);
				v140 = bsl_r(v139, v136, splat(4u32 as u32));
				v142 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v144 = ceq_r(v142, splat(0u32 as u32));
				v145 = bic_r(v70, v144);
				v146 = any(&v145);
				if v146 {
					'b26: {
						v150 = add_r(v105, mul_r(splat(2u32 as u32), sub_r(v142, splat(1u32 as u32))));
						v152 = clt_r(v150, v118);
						v153 = bic_r(v145, v152);
						v154 = bsl_r(v153, v118, v150);
						v155 = (v86 as u64);
						v157 = add64(splat64(v155 as u64), cat_w(v154, R([vdupq_n_u32(0); 8])));
						if v146 {
							if v146 {
								v180 = ld_u16((0u64.wrapping_add((v155 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v145, v154), 1);
								v181 = cat_w(v180, R([vdupq_n_u32(0); 8]));
								v171 = v181;
								break 'b26;
							} else {
								v171 = splat64(v24 as u64);
								break 'b26;
							}
						} else {
							v171 = splat64(v24 as u64);
							break 'b26;
						}
					}
					v174 = bsl_r(v145, (lo::<8, 16>(and_r(v171, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v160 = v174;
					break 'b23;
				} else {
					v160 = splat(0u32 as u32);
					break 'b23;
				}
			}
			'b31: {
				v162 = add_r(v105, mul_r(splat(2u32 as u32), v142));
				v164 = clt_r(v162, v118);
				v165 = bic_r(v70, v164);
				v166 = bsl_r(v165, v118, v162);
				v167 = (v86 as u64);
				v169 = add64(splat64(v167 as u64), cat_w(v166, R([vdupq_n_u32(0); 8])));
				if v71 {
					if v71 {
						v199 = ld_u16((0u64.wrapping_add((v167 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v70, v166), 1);
						v200 = cat_w(v199, R([vdupq_n_u32(0); 8]));
						v184 = v200;
						break 'b31;
					} else {
						v184 = splat64(v24 as u64);
						break 'b31;
					}
				} else {
					v184 = splat64(v24 as u64);
					break 'b31;
				}
			}
			v186 = lo::<8, 16>(and_r(v184, splat64(65535u64 as u64)));
			v188 = add_r(v105, mul_r(splat(2u32 as u32), v140));
			v189 = and_r(a1, splat(255u32 as u32));
			v190 = (9259542123273814144u64 as u64);
			v193 = mul64(cat_w(v189, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (v70, v160, splat(v18 as u32), splat(v18 as u32), splat64(v24 as u64), splat64(v24 as u64), splat64(v24 as u64), splat64(v24 as u64), splat(v18 as u32), v160);
			'l32: loop {
				'b37: {
					v213 = any(&v203);
					if v213 {
						v218 = clt_r(v204, v186);
						v219 = and_r(v203, v218);
						v220 = any(&v219);
						if v220 {
							v223 = add_r(v188, v204);
							v225 = clt_r(v223, v118);
							v226 = and_r(v219, v225);
							v227 = bic_r(v219, v225);
							v229 = bsl_r(v227, v118, bsl_r(v226, v223, v205));
							v230 = bsl_r(v219, v229, v206);
							v235 = ld_u64((0u64.wrapping_add((v167 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v219, v230), 1);
							v236 = bsl_w(v219, v235, v207);
							v237 = bsl_w(v219, v236, v208);
							v238 = bsl_w(v219, v237, v209);
							v239 = (v190 as u64);
							v240 = orr_r(v238, splat64(v239 as u64));
							v241 = v193;
							v244 = sub64(v240, and_r(v241, splat64(((!v239)) as u64)));
							v246 = and_r(mvn_r(v238), v241);
							v248 = mvn_r(eor_r(v238, v241));
							v252 = and_r(splat64(v239 as u64), orr_r(v246, and_r(v248, mvn_r(v244))));
							v253 = sub_r(v186, v204);
							v255 = cge_r(v253, splat(8u32 as u32));
							v256 = and_r(v219, v255);
							v257 = bic_r(v219, v255);
							v258 = bsl_w(v256, v252, v210);
							v264 = bsl_w(v257, and_r(v252, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v253), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v258);
							v266 = v264;
							v267 = { let w0 = l64(v266); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v269 = bsl_r(v219, (lo::<8, 16>(v267)), v211);
							v271 = bsl_r(v219, add_r(v212, v269), v212);
							if v220 {
								v275 = bsl_r(v219, add_r(v204, splat(8u32 as u32)), v204);
								(v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (v219, v275, v229, v230, v236, v237, v238, v264, v269, v271);
								continue 'l32;
							} else {
								v215 = v271;
								break 'b37;
							}
						} else {
							v215 = v212;
							break 'b37;
						}
					} else {
						v215 = v212;
						break 'b37;
					}
				}
				'b42: {
					if v74 {
						v285 = 16u32;
						break 'b42;
					} else {
						v283 = (((v36.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v285 = v283;
						break 'b42;
					}
				}
				'b47: {
					v287 = (v285.wrapping_shr(16u32 as u32) & 15u32);
					v290 = add_r(v105, mul_r(splat(2u32 as u32), sub_r(v140, splat(1u32 as u32))));
					v292 = clt_r(v290, v118);
					v293 = bic_r(v70, v292);
					v294 = bsl_r(v293, v118, v290);
					v296 = add64(splat64(v167 as u64), cat_w(v294, R([vdupq_n_u32(0); 8])));
					if v71 {
						if v71 {
							v330 = ld_u16((0u64.wrapping_add((v167 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v70, v294), 1);
							v331 = cat_w(v330, R([vdupq_n_u32(0); 8]));
							v298 = v331;
							break 'b47;
						} else {
							v298 = splat64(v24 as u64);
							break 'b47;
						}
					} else {
						v298 = splat64(v24 as u64);
						break 'b47;
					}
				}
				'b50: {
					v301 = add_r(v188, (lo::<8, 16>(and_r(v298, splat64(65535u64 as u64)))));
					v303 = add_r(v301, mul_r(v215, splat(v287 as u32)));
					v305 = clt_r(v303, v118);
					v306 = bic_r(v70, v305);
					v307 = bsl_r(v306, v118, v303);
					v312 = ld_u64((0u64.wrapping_add((v167 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v70, v307), 1);
					v314 = splat(if ((v287 >= 8u32)) { u32::MAX } else { 0 });
					v315 = bic_r(v70, v314);
					v316 = (!0u64);
					v323 = lo::<8, 16>(and_r(v312, bsl_w(v315, splat64(1u64.wrapping_shl(((v287.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v316 as u64))));
					v324 = sub_r(v61, splat(v66 as u32));
					if v74 {
						v341 = 16u32;
						break 'b50;
					} else {
						v339 = (((v36.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v341 = v339;
						break 'b50;
					}
				}
				v345 = bsl_r(v70, add_r(add_r(splat(v66 as u32), mul_r(v324, splat(v341 as u32))), v323), v61);
				v77 = v345;
				break 'b5;
			}
		} else {
			v77 = v61;
			break 'b5;
		}
	}
	return v77;
}

/// `tape_parent`, called.
#[inline(never)]
unsafe fn b22_tape_parent(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v4: R<8>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v21: u64;
	let mut v22: R<8>;
	let mut v23: bool;
	let mut v25: R<8>;
	let mut v26: R<16>;
	let mut v29: R<8>;
	let mut v30: R<8>;
	let mut v32: R<16>;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v35: bool;
	let mut v70: R<8>;
	let mut v71: R<16>;
	let mut v72: R<16>;
	let mut v73: R<16>;
	let mut v74: R<16>;
	let mut v39: R<8>;
	let mut v42: R<8>;
	let mut v43: R<8>;
	let mut v44: R<16>;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v47: bool;
	let mut v75: bool;
	let mut v50: R<8>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v55: R<16>;
	let mut v56: R<16>;
	let mut v57: R<8>;
	let mut v58: R<8>;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v62: R<16>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v67: R<16>;
	let mut v79: u64;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v84: bool;
	let mut v87: R<8>;
	let mut v89: R<8>;
	let mut v90: R<8>;
	let mut v91: R<16>;
	let mut v92: R<8>;
	let mut v93: bool;
	let mut v96: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v101: R<8>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v104: bool;
	let mut v107: R<16>;
	let mut v108: R<16>;
	let mut v109: R<16>;
	let mut v112: R<16>;
	let mut v113: R<16>;
	let mut v118: R<16>;
	let mut v115: R<16>;
	let mut v116: R<16>;
	let mut v110: R<16>;
	let mut v119: R<16>;
	let mut v122: R<8>;
	let mut v123: R<8>;
	let mut v125: R<16>;
	let mut v126: R<8>;
	let mut v127: R<8>;
	let mut v128: bool;
	let mut v131: R<8>;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v136: R<16>;
	let mut v137: R<8>;
	let mut v138: R<8>;
	let mut v139: bool;
	let mut v142: R<8>;
	let mut v145: R<8>;
	let mut v146: R<8>;
	let mut v147: R<16>;
	let mut v148: R<16>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: R<16>;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v158: R<16>;
	'b5: {
		v4 = k;
		v10 = 0u64;
		v12 = (cx.fp as u64 + 0);
		{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v4)] as *const u8, (v12 as u64) as *mut u8, 152); }
		v14 = (((v12 as u64)) as *const u64).read_unaligned();
		v15 = v12.wrapping_add(16u64);
		v16 = (cx.fp as u64 + 8);
		v17 = (((v16 as u64)) as *const u64).read_unaligned();
		v19 = ceq_r(a1, splat(0u32 as u32));
		v20 = and_r(v4, v19);
		v21 = (4294967295u32 as u64);
		v22 = bic_r(v4, v20);
		v23 = any(&v22);
		if v23 {
			v25 = sub_r(a1, splat(1u32 as u32));
			v26 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v22, v14, v15, v17, 0u32, v25);
			v29 = eq64(and_r(v26, splat64(1u64 as u64)), splat64(0u64 as u64));
			v30 = and_r(v22, v29);
			v32 = bsl_w(v30, cat_w(v25, R([vdupq_n_u32(0); 8])), splat64(v21 as u64));
			v33 = orr_r(v20, v30);
			v34 = bic_r(v22, v33);
			v35 = any(&v34);
			if v35 {
				v39 = lo::<8, 16>(shr64(v26, (2u64 as u32) % 64));
				v42 = cge_r(sub_r(v39, splat(1u32 as u32)), a1);
				v43 = and_r(v34, v42);
				v44 = bsl_w(v43, splat64(v21 as u64), v32);
				v45 = orr_r(v33, v43);
				v46 = bic_r(v34, v45);
				v47 = any(&v46);
				if v47 {
					v50 = sub_r(a1, v39);
					v53 = ne64(and_r(v26, splat64(2u64 as u64)), splat64(0u64 as u64));
					v54 = and_r(v46, v53);
					v55 = cat_w(v50, R([vdupq_n_u32(0); 8]));
					v56 = bsl_w(v54, v55, v44);
					v57 = orr_r(v45, v54);
					v58 = bic_r(v46, v57);
					v60 = ceq_r(v50, splat(0u32 as u32));
					v61 = and_r(v58, v60);
					v62 = bsl_w(v61, splat64(v21 as u64), v56);
					v63 = orr_r(v57, v61);
					v64 = bic_r(v58, v63);
					v67 = bsl_w(v64, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v55), v62);
					(v70, v71, v72, v73, v74) = (v4, v67, splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
					break 'b5;
				} else {
					(v70, v71, v72, v73, v74) = (v4, v44, splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
					break 'b5;
				}
			} else {
				(v70, v71, v72, v73, v74) = (v4, v32, splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
				break 'b5;
			}
		} else {
			(v70, v71, v72, v73, v74) = (v4, splat64(v21 as u64), splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v75 = any(&v70);
			if v75 {
				v79 = 1u64.wrapping_shl(32u64 as u32);
				v82 = ne64(and_r(v71, splat64(v79 as u64)), splat64(0u64 as u64));
				v83 = and_r(v70, v82);
				v84 = any(&v83);
				if v84 {
					'b17: {
						v87 = lo::<8, 16>(v71);
						v89 = ceq_r(v87, splat(0u32 as u32));
						v90 = and_r(v83, v89);
						v91 = bsl_w(v90, splat64(v21 as u64), v72);
						v92 = bic_r(v83, v90);
						v93 = any(&v92);
						if v93 {
							'b18: {
								v96 = sub_r(v87, splat(1u32 as u32));
								v98 = splat(if ((v14 == v14)) { u32::MAX } else { 0 });
								v99 = bic_r(v92, v98);
								v101 = splat(if ((v15 == v15)) { u32::MAX } else { 0 });
								v102 = bic_r(v92, v101);
								v103 = orr_r(v99, v102);
								v104 = any(&v103);
								if v104 {
									v112 = b25_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v92, v14, v15, v17, 0u32, v96);
									v113 = bsl_w(v92, v112, v73);
									v118 = v113;
									break 'b18;
								} else {
									v115 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v92, v14, v15, v17, 0u32, v96);
									v116 = bsl_w(v92, v115, v73);
									v118 = v116;
									break 'b18;
								}
							}
							v119 = bsl_w(v92, v118, v74);
							v122 = eq64(and_r(v119, splat64(1u64 as u64)), splat64(0u64 as u64));
							v123 = and_r(v92, v122);
							v125 = bsl_w(v123, cat_w(v96, R([vdupq_n_u32(0); 8])), v91);
							v126 = orr_r(v90, v123);
							v127 = bic_r(v92, v126);
							v128 = any(&v127);
							if v128 {
								v131 = lo::<8, 16>(shr64(v119, (2u64 as u32) % 64));
								v134 = cge_r(sub_r(v131, splat(1u32 as u32)), v87);
								v135 = and_r(v127, v134);
								v136 = bsl_w(v135, splat64(v21 as u64), v125);
								v137 = orr_r(v126, v135);
								v138 = bic_r(v127, v137);
								v139 = any(&v138);
								if v139 {
									v142 = sub_r(v87, v131);
									v145 = ne64(and_r(v119, splat64(2u64 as u64)), splat64(0u64 as u64));
									v146 = and_r(v138, v145);
									v147 = cat_w(v142, R([vdupq_n_u32(0); 8]));
									v148 = bsl_w(v146, v147, v136);
									v149 = orr_r(v137, v146);
									v150 = bic_r(v138, v149);
									v152 = ceq_r(v142, splat(0u32 as u32));
									v153 = and_r(v150, v152);
									v154 = bsl_w(v153, splat64(v21 as u64), v148);
									v155 = orr_r(v149, v153);
									v156 = bic_r(v150, v155);
									v158 = bsl_w(v156, orr_r(splat64(v79 as u64), v147), v154);
									(v107, v108, v109) = (v158, v118, v119);
									break 'b17;
								} else {
									(v107, v108, v109) = (v136, v118, v119);
									break 'b17;
								}
							} else {
								(v107, v108, v109) = (v125, v118, v119);
								break 'b17;
							}
						} else {
							(v107, v108, v109) = (v91, v73, v74);
							break 'b17;
						}
					}
					v110 = bsl_w(v83, v107, v71);
					(v70, v71, v72, v73, v74) = (v83, v110, v107, v108, v109);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		return (lo::<8, 16>(v71));
	}
}

/// `clif_tape_size`, called.
#[inline(never)]
unsafe fn b23_clif_tape_size(cx: Cx, k: R<8>, a0: u64, a1: u64, a2: u64, a3: R<8>) -> R<8> {
	let mut v2: R<8>;
	let mut v9: R<16>;
	let mut v12: R<8>;
	let mut v13: R<8>;
	let mut v14: bool;
	let mut v17: R<8>;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v22: R<8>;
	let mut v25: R<8>;
	'b3: {
		v2 = k;
		v9 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, a0, a1, a2, 0u32, a3);
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<8, 16>(shr64(v9, (1u64 as u32) % 64));
			v19 = clt_r(v17, splat(1u32 as u32));
			v20 = bic_r(v13, v19);
			v22 = bsl_r(v13, bsl_r(v20, v17, splat(1u32 as u32)), splat(1u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(1u32 as u32);
			break 'b3;
		}
	}
	return v25;
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe fn b24_clif_f16_get(cx: Cx, k: R<8>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<8>) -> R<16> {
	let mut v10: R<8>;
	let mut v18: u32;
	let mut v27: u64;
	let mut v38: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: R<8>;
	let mut v48: u32;
	let mut v49: R<8>;
	let mut v54: u32;
	let mut v55: R<8>;
	let mut v74: R<8>;
	let mut v63: u32;
	let mut v65: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v71: u32;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: u64;
	let mut v83: u64;
	let mut v85: R<8>;
	let mut v86: R<16>;
	let mut v93: R<16>;
	let mut v96: R<16>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v110: u32;
	let mut v108: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: bool;
	let mut v122: R<16>;
	let mut v112: R<8>;
	let mut v132: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v134: bool;
	let mut v136: bool;
	let mut v145: u32;
	let mut v143: u32;
	let mut v146: R<8>;
	let mut v147: u64;
	let mut v149: R<16>;
	let mut v162: R<8>;
	let mut v163: R<16>;
	let mut v151: R<16>;
	let mut v153: u64;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v158: R<16>;
	let mut v174: R<8>;
	let mut v175: R<16>;
	let mut v166: R<16>;
	let mut v168: R<8>;
	let mut v170: bool;
	let mut v185: u32;
	let mut v183: u32;
	let mut v188: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: R<8>;
	let mut v194: R<8>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v198: bool;
	let mut v202: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: u64;
	let mut v209: R<16>;
	let mut v212: R<8>;
	let mut v223: R<16>;
	let mut v214: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: u64;
	let mut v221: R<16>;
	let mut v232: R<8>;
	let mut v233: R<16>;
	let mut v226: R<8>;
	let mut v236: R<16>;
	let mut v251: R<8>;
	let mut v252: R<16>;
	let mut v238: R<8>;
	let mut v240: R<8>;
	let mut v241: R<8>;
	let mut v242: u64;
	let mut v245: R<16>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v259: R<16>;
	let mut v260: R<16>;
	let mut v261: R<16>;
	let mut v262: R<16>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: bool;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v272: bool;
	let mut v267: R<8>;
	let mut v275: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v281: R<8>;
	let mut v282: R<8>;
	let mut v287: R<16>;
	let mut v288: R<16>;
	let mut v289: R<16>;
	let mut v290: R<16>;
	let mut v291: u64;
	let mut v292: R<16>;
	let mut v293: R<16>;
	let mut v296: R<16>;
	let mut v298: R<16>;
	let mut v300: R<16>;
	let mut v304: R<16>;
	let mut v305: R<8>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<16>;
	let mut v316: R<16>;
	let mut v318: R<16>;
	let mut v319: R<16>;
	let mut v321: R<8>;
	let mut v323: R<8>;
	let mut v327: R<8>;
	let mut v337: u32;
	let mut v335: u32;
	let mut v341: u32;
	let mut v344: R<8>;
	let mut v346: R<8>;
	let mut v347: R<8>;
	let mut v348: R<8>;
	let mut v350: R<16>;
	let mut v352: R<16>;
	let mut v381: R<8>;
	let mut v382: R<16>;
	let mut v355: R<8>;
	let mut v357: R<8>;
	let mut v359: R<8>;
	let mut v360: R<8>;
	let mut v361: R<8>;
	let mut v366: R<16>;
	let mut v368: R<8>;
	let mut v369: R<8>;
	let mut v375: R<16>;
	'b3: {
		v10 = k;
		v18 = 0u32;
		v27 = 0u64;
		v38 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v41 = (v38.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v42 = 1u32.wrapping_add(a3);
		v43 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v48 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v49 = mul_r(v43, splat(v48 as u32));
		v54 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v55 = add_r(v49, splat(v54 as u32));
		if ((v42 == 0u32)) {
			v74 = v55;
			break 'b3;
		} else {
			'b8: {
				v63 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v65 = sub_r(splat(v63 as u32), R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v67 = clt_r(v65, splat(1024u32 as u32));
				v68 = bic_r(v10, v67);
				v69 = bsl_r(v68, splat(1024u32 as u32), v65);
				v71 = 20u32.wrapping_add(4u32.wrapping_mul(v42));
				if ((v71 == 12u32)) {
					v110 = 16u32;
					break 'b8;
				} else {
					v108 = (((a1.wrapping_add((((v71.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v110 = v108;
					break 'b8;
				}
			}
			v112 = add_r(v55, mul_r(v69, splat(v110 as u32)));
			v74 = v112;
			break 'b3;
		}
	}
	'b11: {
		v76 = splat(if ((v41 >= 8u32)) { u32::MAX } else { 0 });
		v77 = bic_r(v10, v76);
		v78 = (!0u64);
		v83 = if any(&v77) { 1u64.wrapping_shl(((v41.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) } else { v78 };
		v85 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v41 as u32));
		v86 = cat_w(v74, R([vdupq_n_u32(0); 8]));
		v93 = lda_u64(add64(splat64(a0 as u64), add64(v86, cat_w(v85, R([vdupq_n_u32(0); 8])))), v10);
		v96 = and_r(v93, splat64(v83 as u64));
		v98 = eq64(v96, splat64(v83 as u64));
		v99 = and_r(v10, v98);
		v100 = bic_r(v10, v98);
		v101 = any(&v99);
		if v101 {
			'b12: {
				v115 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v116 = 44u32.wrapping_add(v115);
				v117 = (v116 == 12u32);
				v119 = v117;
				if v119 {
					v132 = 16u32;
					break 'b12;
				} else {
					v130 = (((a1.wrapping_add((((v116.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v132 = v130;
					break 'b12;
				}
			}
			'b15: {
				v133 = 60u32.wrapping_add(v115);
				v134 = (v133 == 12u32);
				v136 = v134;
				if v136 {
					v145 = 16u32;
					break 'b15;
				} else {
					v143 = (((a1.wrapping_add((((v133.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v145 = v143;
					break 'b15;
				}
			}
			'b18: {
				v146 = mul_r(v43, splat(4u32 as u32));
				v147 = (v145 as u64);
				v149 = add64(splat64(v147 as u64), cat_w(v146, R([vdupq_n_u32(0); 8])));
				if v101 {
					v162 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v146), 1);
					v163 = cat_w(v162, R([vdupq_n_u32(0); 8]));
					v151 = v163;
					break 'b18;
				} else {
					v151 = splat64(v27 as u64);
					break 'b18;
				}
			}
			'b21: {
				v153 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v155 = lo::<8, 16>(and_r(v151, splat64(v153 as u64)));
				v156 = add_r(v146, splat(4u32 as u32));
				v158 = add64(splat64(v147 as u64), cat_w(v156, R([vdupq_n_u32(0); 8])));
				if v101 {
					v174 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v156), 1);
					v175 = cat_w(v174, R([vdupq_n_u32(0); 8]));
					v166 = v175;
					break 'b21;
				} else {
					v166 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v168 = lo::<8, 16>(and_r(v166, splat64(v153 as u64)));
				v170 = false;
				if v170 {
					v185 = 16u32;
					break 'b24;
				} else {
					v183 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v185 = v183;
					break 'b24;
				}
			}
			'b29: {
				v188 = sub_r(splat(v185.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v146);
				v190 = clt_r(splat(4u32 as u32), v188);
				v191 = bic_r(v99, v190);
				v192 = bsl_r(v191, v188, splat(4u32 as u32));
				v194 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v196 = ceq_r(v194, splat(0u32 as u32));
				v197 = bic_r(v99, v196);
				v198 = any(&v197);
				if v198 {
					'b32: {
						v202 = add_r(v155, mul_r(splat(2u32 as u32), sub_r(v194, splat(1u32 as u32))));
						v204 = clt_r(v202, v168);
						v205 = bic_r(v197, v204);
						v206 = bsl_r(v205, v168, v202);
						v207 = (v132 as u64);
						v209 = add64(splat64(v207 as u64), cat_w(v206, R([vdupq_n_u32(0); 8])));
						if v198 {
							if v198 {
								v232 = ld_u16((0u64.wrapping_add((v207 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v206), 1);
								v233 = cat_w(v232, R([vdupq_n_u32(0); 8]));
								v223 = v233;
								break 'b32;
							} else {
								v223 = splat64(v27 as u64);
								break 'b32;
							}
						} else {
							v223 = splat64(v27 as u64);
							break 'b32;
						}
					}
					v226 = bsl_r(v197, (lo::<8, 16>(and_r(v223, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v212 = v226;
					break 'b29;
				} else {
					v212 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v214 = add_r(v155, mul_r(splat(2u32 as u32), v194));
				v216 = clt_r(v214, v168);
				v217 = bic_r(v99, v216);
				v218 = bsl_r(v217, v168, v214);
				v219 = (v132 as u64);
				v221 = add64(splat64(v219 as u64), cat_w(v218, R([vdupq_n_u32(0); 8])));
				if v101 {
					if v101 {
						v251 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v218), 1);
						v252 = cat_w(v251, R([vdupq_n_u32(0); 8]));
						v236 = v252;
						break 'b37;
					} else {
						v236 = splat64(v27 as u64);
						break 'b37;
					}
				} else {
					v236 = splat64(v27 as u64);
					break 'b37;
				}
			}
			v238 = lo::<8, 16>(and_r(v236, splat64(65535u64 as u64)));
			v240 = add_r(v155, mul_r(splat(2u32 as u32), v192));
			v241 = and_r(a4, splat(255u32 as u32));
			v242 = (9259542123273814144u64 as u64);
			v245 = mul64(cat_w(v241, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v99, v212, splat(v18 as u32), splat(v18 as u32), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat(v18 as u32), v212);
			'l38: loop {
				'b43: {
					v265 = any(&v255);
					if v265 {
						v270 = clt_r(v256, v238);
						v271 = and_r(v255, v270);
						v272 = any(&v271);
						if v272 {
							v275 = add_r(v240, v256);
							v277 = clt_r(v275, v168);
							v278 = and_r(v271, v277);
							v279 = bic_r(v271, v277);
							v281 = bsl_r(v279, v168, bsl_r(v278, v275, v257));
							v282 = bsl_r(v271, v281, v258);
							v287 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v271, v282), 1);
							v288 = bsl_w(v271, v287, v259);
							v289 = bsl_w(v271, v288, v260);
							v290 = bsl_w(v271, v289, v261);
							v291 = (v242 as u64);
							v292 = orr_r(v290, splat64(v291 as u64));
							v293 = v245;
							v296 = sub64(v292, and_r(v293, splat64(((!v291)) as u64)));
							v298 = and_r(mvn_r(v290), v293);
							v300 = mvn_r(eor_r(v290, v293));
							v304 = and_r(splat64(v291 as u64), orr_r(v298, and_r(v300, mvn_r(v296))));
							v305 = sub_r(v238, v256);
							v307 = cge_r(v305, splat(8u32 as u32));
							v308 = and_r(v271, v307);
							v309 = bic_r(v271, v307);
							v310 = bsl_w(v308, v304, v262);
							v316 = bsl_w(v309, and_r(v304, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v305), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v310);
							v318 = v316;
							v319 = { let w0 = l64(v318); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v321 = bsl_r(v271, (lo::<8, 16>(v319)), v263);
							v323 = bsl_r(v271, add_r(v264, v321), v264);
							if v272 {
								v327 = bsl_r(v271, add_r(v256, splat(8u32 as u32)), v256);
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v271, v327, v281, v282, v288, v289, v290, v316, v321, v323);
								continue 'l38;
							} else {
								v267 = v323;
								break 'b43;
							}
						} else {
							v267 = v264;
							break 'b43;
						}
					} else {
						v267 = v264;
						break 'b43;
					}
				}
				'b48: {
					if v170 {
						v337 = 16u32;
						break 'b48;
					} else {
						v335 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v337 = v335;
						break 'b48;
					}
				}
				'b53: {
					v341 = (v337.wrapping_shr(((v115.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v344 = add_r(v155, mul_r(splat(2u32 as u32), sub_r(v192, splat(1u32 as u32))));
					v346 = clt_r(v344, v168);
					v347 = bic_r(v99, v346);
					v348 = bsl_r(v347, v168, v344);
					v350 = add64(splat64(v219 as u64), cat_w(v348, R([vdupq_n_u32(0); 8])));
					if v101 {
						if v101 {
							v381 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v348), 1);
							v382 = cat_w(v381, R([vdupq_n_u32(0); 8]));
							v352 = v382;
							break 'b53;
						} else {
							v352 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v352 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v355 = add_r(v240, (lo::<8, 16>(and_r(v352, splat64(65535u64 as u64)))));
				v357 = add_r(v355, mul_r(v267, splat(v341 as u32)));
				v359 = clt_r(v357, v168);
				v360 = bic_r(v99, v359);
				v361 = bsl_r(v360, v168, v357);
				v366 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v361), 1);
				v368 = splat(if ((v341 >= 8u32)) { u32::MAX } else { 0 });
				v369 = bic_r(v99, v368);
				v375 = and_r(v366, bsl_w(v369, splat64(1u64.wrapping_shl(((v341.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v78 as u64)));
				v122 = v375;
				break 'b11;
			}
		} else {
			v122 = splat64(v27 as u64);
			break 'b11;
		}
	}
	return bsl_w(v100, v96, v122);
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe fn b25_clif_f16_get(cx: Cx, k: R<8>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<8>) -> R<16> {
	let mut v10: R<8>;
	let mut v18: u32;
	let mut v27: u64;
	let mut v38: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: R<8>;
	let mut v48: u32;
	let mut v49: R<8>;
	let mut v54: u32;
	let mut v55: R<8>;
	let mut v74: R<8>;
	let mut v63: u32;
	let mut v65: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v71: u32;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: u64;
	let mut v83: u64;
	let mut v85: R<8>;
	let mut v86: R<16>;
	let mut v93: R<16>;
	let mut v96: R<16>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v110: u32;
	let mut v108: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: bool;
	let mut v122: R<16>;
	let mut v112: R<8>;
	let mut v132: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v134: bool;
	let mut v136: bool;
	let mut v145: u32;
	let mut v143: u32;
	let mut v146: R<8>;
	let mut v147: u64;
	let mut v149: R<16>;
	let mut v162: R<8>;
	let mut v163: R<16>;
	let mut v151: R<16>;
	let mut v153: u64;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v158: R<16>;
	let mut v174: R<8>;
	let mut v175: R<16>;
	let mut v166: R<16>;
	let mut v168: R<8>;
	let mut v170: bool;
	let mut v185: u32;
	let mut v183: u32;
	let mut v188: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: R<8>;
	let mut v194: R<8>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v198: bool;
	let mut v202: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: u64;
	let mut v209: R<16>;
	let mut v212: R<8>;
	let mut v223: R<16>;
	let mut v214: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: u64;
	let mut v221: R<16>;
	let mut v232: R<8>;
	let mut v233: R<16>;
	let mut v226: R<8>;
	let mut v236: R<16>;
	let mut v251: R<8>;
	let mut v252: R<16>;
	let mut v238: R<8>;
	let mut v240: R<8>;
	let mut v241: R<8>;
	let mut v242: u64;
	let mut v245: R<16>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v259: R<16>;
	let mut v260: R<16>;
	let mut v261: R<16>;
	let mut v262: R<16>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: bool;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v272: bool;
	let mut v267: R<8>;
	let mut v275: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v281: R<8>;
	let mut v282: R<8>;
	let mut v287: R<16>;
	let mut v288: R<16>;
	let mut v289: R<16>;
	let mut v290: R<16>;
	let mut v291: u64;
	let mut v292: R<16>;
	let mut v293: R<16>;
	let mut v296: R<16>;
	let mut v298: R<16>;
	let mut v300: R<16>;
	let mut v304: R<16>;
	let mut v305: R<8>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<16>;
	let mut v316: R<16>;
	let mut v318: R<16>;
	let mut v319: R<16>;
	let mut v321: R<8>;
	let mut v323: R<8>;
	let mut v327: R<8>;
	let mut v337: u32;
	let mut v335: u32;
	let mut v341: u32;
	let mut v344: R<8>;
	let mut v346: R<8>;
	let mut v347: R<8>;
	let mut v348: R<8>;
	let mut v350: R<16>;
	let mut v352: R<16>;
	let mut v381: R<8>;
	let mut v382: R<16>;
	let mut v355: R<8>;
	let mut v357: R<8>;
	let mut v359: R<8>;
	let mut v360: R<8>;
	let mut v361: R<8>;
	let mut v366: R<16>;
	let mut v368: R<8>;
	let mut v369: R<8>;
	let mut v375: R<16>;
	'b3: {
		v10 = k;
		v18 = 0u32;
		v27 = 0u64;
		v38 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v41 = (v38.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v42 = 1u32.wrapping_add(a3);
		v43 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v48 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v49 = mul_r(v43, splat(v48 as u32));
		v54 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v55 = add_r(v49, splat(v54 as u32));
		if ((v42 == 0u32)) {
			v74 = v55;
			break 'b3;
		} else {
			'b8: {
				v63 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v65 = sub_r(splat(v63 as u32), R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v67 = clt_r(v65, splat(1024u32 as u32));
				v68 = bic_r(v10, v67);
				v69 = bsl_r(v68, splat(1024u32 as u32), v65);
				v71 = 20u32.wrapping_add(4u32.wrapping_mul(v42));
				if ((v71 == 12u32)) {
					v110 = 16u32;
					break 'b8;
				} else {
					v108 = (((a1.wrapping_add((((v71.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v110 = v108;
					break 'b8;
				}
			}
			v112 = add_r(v55, mul_r(v69, splat(v110 as u32)));
			v74 = v112;
			break 'b3;
		}
	}
	'b11: {
		v76 = splat(if ((v41 >= 8u32)) { u32::MAX } else { 0 });
		v77 = bic_r(v10, v76);
		v78 = (!0u64);
		v83 = if any(&v77) { 1u64.wrapping_shl(((v41.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) } else { v78 };
		v85 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v41 as u32));
		v86 = cat_w(v74, R([vdupq_n_u32(0); 8]));
		v93 = lda_u64(add64(splat64(a0 as u64), add64(v86, cat_w(v85, R([vdupq_n_u32(0); 8])))), v10);
		v96 = and_r(v93, splat64(v83 as u64));
		v98 = eq64(v96, splat64(v83 as u64));
		v99 = and_r(v10, v98);
		v100 = bic_r(v10, v98);
		v101 = any(&v99);
		if v101 {
			'b12: {
				v115 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v116 = 44u32.wrapping_add(v115);
				v117 = (v116 == 12u32);
				v119 = v117;
				if v119 {
					v132 = 16u32;
					break 'b12;
				} else {
					v130 = (((a1.wrapping_add((((v116.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v132 = v130;
					break 'b12;
				}
			}
			'b15: {
				v133 = 60u32.wrapping_add(v115);
				v134 = (v133 == 12u32);
				v136 = v134;
				if v136 {
					v145 = 16u32;
					break 'b15;
				} else {
					v143 = (((a1.wrapping_add((((v133.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v145 = v143;
					break 'b15;
				}
			}
			'b18: {
				v146 = mul_r(v43, splat(4u32 as u32));
				v147 = (v145 as u64);
				v149 = add64(splat64(v147 as u64), cat_w(v146, R([vdupq_n_u32(0); 8])));
				if v101 {
					v162 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v146), 1);
					v163 = cat_w(v162, R([vdupq_n_u32(0); 8]));
					v151 = v163;
					break 'b18;
				} else {
					v151 = splat64(v27 as u64);
					break 'b18;
				}
			}
			'b21: {
				v153 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v155 = lo::<8, 16>(and_r(v151, splat64(v153 as u64)));
				v156 = add_r(v146, splat(4u32 as u32));
				v158 = add64(splat64(v147 as u64), cat_w(v156, R([vdupq_n_u32(0); 8])));
				if v101 {
					v174 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v156), 1);
					v175 = cat_w(v174, R([vdupq_n_u32(0); 8]));
					v166 = v175;
					break 'b21;
				} else {
					v166 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v168 = lo::<8, 16>(and_r(v166, splat64(v153 as u64)));
				v170 = false;
				if v170 {
					v185 = 16u32;
					break 'b24;
				} else {
					v183 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v185 = v183;
					break 'b24;
				}
			}
			'b29: {
				v188 = sub_r(splat(v185.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v146);
				v190 = clt_r(splat(4u32 as u32), v188);
				v191 = bic_r(v99, v190);
				v192 = bsl_r(v191, v188, splat(4u32 as u32));
				v194 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v196 = ceq_r(v194, splat(0u32 as u32));
				v197 = bic_r(v99, v196);
				v198 = any(&v197);
				if v198 {
					'b32: {
						v202 = add_r(v155, mul_r(splat(2u32 as u32), sub_r(v194, splat(1u32 as u32))));
						v204 = clt_r(v202, v168);
						v205 = bic_r(v197, v204);
						v206 = bsl_r(v205, v168, v202);
						v207 = (v132 as u64);
						v209 = add64(splat64(v207 as u64), cat_w(v206, R([vdupq_n_u32(0); 8])));
						if v198 {
							if v198 {
								v232 = ld_u16((0u64.wrapping_add((v207 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v206), 1);
								v233 = cat_w(v232, R([vdupq_n_u32(0); 8]));
								v223 = v233;
								break 'b32;
							} else {
								v223 = splat64(v27 as u64);
								break 'b32;
							}
						} else {
							v223 = splat64(v27 as u64);
							break 'b32;
						}
					}
					v226 = bsl_r(v197, (lo::<8, 16>(and_r(v223, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v212 = v226;
					break 'b29;
				} else {
					v212 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v214 = add_r(v155, mul_r(splat(2u32 as u32), v194));
				v216 = clt_r(v214, v168);
				v217 = bic_r(v99, v216);
				v218 = bsl_r(v217, v168, v214);
				v219 = (v132 as u64);
				v221 = add64(splat64(v219 as u64), cat_w(v218, R([vdupq_n_u32(0); 8])));
				if v101 {
					if v101 {
						v251 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v218), 1);
						v252 = cat_w(v251, R([vdupq_n_u32(0); 8]));
						v236 = v252;
						break 'b37;
					} else {
						v236 = splat64(v27 as u64);
						break 'b37;
					}
				} else {
					v236 = splat64(v27 as u64);
					break 'b37;
				}
			}
			v238 = lo::<8, 16>(and_r(v236, splat64(65535u64 as u64)));
			v240 = add_r(v155, mul_r(splat(2u32 as u32), v192));
			v241 = and_r(a4, splat(255u32 as u32));
			v242 = (9259542123273814144u64 as u64);
			v245 = mul64(cat_w(v241, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v99, v212, splat(v18 as u32), splat(v18 as u32), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat(v18 as u32), v212);
			'l38: loop {
				'b43: {
					v265 = any(&v255);
					if v265 {
						v270 = clt_r(v256, v238);
						v271 = and_r(v255, v270);
						v272 = any(&v271);
						if v272 {
							v275 = add_r(v240, v256);
							v277 = clt_r(v275, v168);
							v278 = and_r(v271, v277);
							v279 = bic_r(v271, v277);
							v281 = bsl_r(v279, v168, bsl_r(v278, v275, v257));
							v282 = bsl_r(v271, v281, v258);
							v287 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v271, v282), 1);
							v288 = bsl_w(v271, v287, v259);
							v289 = bsl_w(v271, v288, v260);
							v290 = bsl_w(v271, v289, v261);
							v291 = (v242 as u64);
							v292 = orr_r(v290, splat64(v291 as u64));
							v293 = v245;
							v296 = sub64(v292, and_r(v293, splat64(((!v291)) as u64)));
							v298 = and_r(mvn_r(v290), v293);
							v300 = mvn_r(eor_r(v290, v293));
							v304 = and_r(splat64(v291 as u64), orr_r(v298, and_r(v300, mvn_r(v296))));
							v305 = sub_r(v238, v256);
							v307 = cge_r(v305, splat(8u32 as u32));
							v308 = and_r(v271, v307);
							v309 = bic_r(v271, v307);
							v310 = bsl_w(v308, v304, v262);
							v316 = bsl_w(v309, and_r(v304, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v305), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v310);
							v318 = v316;
							v319 = { let w0 = l64(v318); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v321 = bsl_r(v271, (lo::<8, 16>(v319)), v263);
							v323 = bsl_r(v271, add_r(v264, v321), v264);
							if v272 {
								v327 = bsl_r(v271, add_r(v256, splat(8u32 as u32)), v256);
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v271, v327, v281, v282, v288, v289, v290, v316, v321, v323);
								continue 'l38;
							} else {
								v267 = v323;
								break 'b43;
							}
						} else {
							v267 = v264;
							break 'b43;
						}
					} else {
						v267 = v264;
						break 'b43;
					}
				}
				'b48: {
					if v170 {
						v337 = 16u32;
						break 'b48;
					} else {
						v335 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v337 = v335;
						break 'b48;
					}
				}
				'b53: {
					v341 = (v337.wrapping_shr(((v115.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v344 = add_r(v155, mul_r(splat(2u32 as u32), sub_r(v192, splat(1u32 as u32))));
					v346 = clt_r(v344, v168);
					v347 = bic_r(v99, v346);
					v348 = bsl_r(v347, v168, v344);
					v350 = add64(splat64(v219 as u64), cat_w(v348, R([vdupq_n_u32(0); 8])));
					if v101 {
						if v101 {
							v381 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v348), 1);
							v382 = cat_w(v381, R([vdupq_n_u32(0); 8]));
							v352 = v382;
							break 'b53;
						} else {
							v352 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v352 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v355 = add_r(v240, (lo::<8, 16>(and_r(v352, splat64(65535u64 as u64)))));
				v357 = add_r(v355, mul_r(v267, splat(v341 as u32)));
				v359 = clt_r(v357, v168);
				v360 = bic_r(v99, v359);
				v361 = bsl_r(v360, v168, v357);
				v366 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v361), 1);
				v368 = splat(if ((v341 >= 8u32)) { u32::MAX } else { 0 });
				v369 = bic_r(v99, v368);
				v375 = and_r(v366, bsl_w(v369, splat64(1u64.wrapping_shl(((v341.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v78 as u64)));
				v122 = v375;
				break 'b11;
			}
		} else {
			v122 = splat64(v27 as u64);
			break 'b11;
		}
	}
	return bsl_w(v100, v96, v122);
}

/// `label_leaves`'s chunk of some lanes.
unsafe fn b0_label_leaves_p(cx: Cx, k: R<8>) {
	let mut v9: R<8>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v28: R<8>;
	let mut v32: u64;
	let mut v34: u32;
	let mut v57: bool;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v94: R<8>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v84: u32;
	let mut v89: u32;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v143: bool;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: bool;
	let mut v169: R<8>;
	let mut v174: R<8>;
	let mut v175: R<8>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: R<8>;
	let mut v182: R<8>;
	let mut v183: R<8>;
	let mut v147: R<16>;
	let mut v148: R<16>;
	let mut v149: R<16>;
	let mut v151: R<8>;
	let mut v152: u64;
	let mut v153: u64;
	let mut v155: u32;
	let mut v157: R<8>;
	let mut v158: R<8>;
	let mut v159: bool;
	let mut v186: u64;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: R<8>;
	let mut v195: u64;
	let mut v196: R<8>;
	let mut v199: R<16>;
	let mut v203: R<16>;
	let mut v201: bool;
	let mut v204: R<8>;
	let mut v208: R<16>;
	let mut v210: u64;
	let mut v214: R<16>;
	let mut v216: R<16>;
	let mut v220: R<8>;
	let mut v221: R<8>;
	let mut v223: R<8>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: bool;
	let mut v230: u64;
	let mut v232: u32;
	let mut v234: R<8>;
	let mut v235: R<8>;
	let mut v236: bool;
	let mut v433: R<8>;
	let mut v435: R<8>;
	let mut v436: R<8>;
	let mut v438: R<8>;
	let mut v439: R<8>;
	let mut v440: R<8>;
	let mut v441: R<8>;
	let mut v442: bool;
	let mut v240: u64;
	let mut v241: u64;
	let mut v243: u32;
	let mut v246: R<16>;
	let mut v247: R<8>;
	let mut v250: R<8>;
	let mut v251: R<16>;
	let mut v445: R<8>;
	let mut v447: R<8>;
	let mut v448: R<8>;
	let mut v449: R<8>;
	let mut v252: R<8>;
	let mut v255: R<16>;
	let mut v257: bool;
	let mut v452: R<8>;
	let mut v453: R<16>;
	let mut v454: R<8>;
	let mut v455: R<8>;
	let mut v456: R<8>;
	let mut v457: R<8>;
	let mut v458: R<8>;
	let mut v459: R<8>;
	let mut v460: R<8>;
	let mut v461: R<8>;
	let mut v462: R<8>;
	let mut v463: R<8>;
	let mut v464: R<8>;
	let mut v465: R<8>;
	let mut v259: u64;
	let mut v261: u32;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: bool;
	let mut v466: bool;
	let mut v269: u64;
	let mut v270: u64;
	let mut v272: u32;
	let mut v275: R<16>;
	let mut v276: R<8>;
	let mut v279: R<8>;
	let mut v280: R<16>;
	let mut v475: R<8>;
	let mut v476: R<8>;
	let mut v281: R<8>;
	let mut v477: R<16>;
	let mut v482: R<8>;
	let mut v483: bool;
	let mut v485: R<8>;
	let mut v499: R<8>;
	let mut v500: R<8>;
	let mut v501: R<16>;
	let mut v502: R<8>;
	let mut v503: R<8>;
	let mut v504: R<8>;
	let mut v505: R<8>;
	let mut v506: R<8>;
	let mut v507: R<8>;
	let mut v508: R<8>;
	let mut v509: R<8>;
	let mut v510: R<8>;
	let mut v511: R<8>;
	let mut v512: R<8>;
	let mut v284: R<16>;
	let mut v286: bool;
	let mut v490: R<8>;
	let mut v513: bool;
	let mut v288: u64;
	let mut v290: u32;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: bool;
	let mut v493: u32;
	let mut v531: R<8>;
	let mut v532: R<8>;
	let mut v533: bool;
	let mut v515: R<16>;
	let mut v516: R<8>;
	let mut v517: R<8>;
	let mut v518: R<8>;
	let mut v519: R<8>;
	let mut v520: R<8>;
	let mut v521: R<8>;
	let mut v522: R<8>;
	let mut v523: R<8>;
	let mut v524: R<8>;
	let mut v525: R<8>;
	let mut v526: R<8>;
	let mut v298: u64;
	let mut v299: u64;
	let mut v301: u32;
	let mut v304: R<16>;
	let mut v305: R<8>;
	let mut v308: R<8>;
	let mut v309: R<16>;
	let mut v536: R<8>;
	let mut v537: u64;
	let mut v539: R<8>;
	let mut v540: R<8>;
	let mut v541: bool;
	let mut v527: R<8>;
	let mut v528: bool;
	let mut v310: R<8>;
	let mut v544: R<16>;
	let mut v545: R<16>;
	let mut v550: R<16>;
	let mut v547: R<16>;
	let mut v548: R<16>;
	let mut v313: R<16>;
	let mut v315: bool;
	let mut v952: u32;
	let mut v957: i32;
	let mut v473: bool;
	let mut v317: u64;
	let mut v319: u32;
	let mut v321: R<8>;
	let mut v322: R<8>;
	let mut v323: bool;
	let mut v552: R<8>;
	let mut v553: R<8>;
	let mut v554: R<8>;
	let mut v555: R<8>;
	let mut v556: R<8>;
	let mut v557: R<8>;
	let mut v558: R<8>;
	let mut v559: R<8>;
	let mut v560: R<8>;
	let mut v561: R<8>;
	let mut v562: R<8>;
	let mut v563: R<8>;
	let mut v564: R<8>;
	let mut v570: R<8>;
	let mut v571: R<8>;
	let mut v572: R<8>;
	let mut v573: R<8>;
	let mut v574: R<8>;
	let mut v575: R<8>;
	let mut v576: R<8>;
	let mut v577: R<8>;
	let mut v578: R<8>;
	let mut v579: R<8>;
	let mut v580: R<8>;
	let mut v934: R<8>;
	let mut v935: R<8>;
	let mut v985: R<8>;
	let mut v327: u64;
	let mut v328: u64;
	let mut v330: u32;
	let mut v333: R<16>;
	let mut v334: R<8>;
	let mut v337: R<8>;
	let mut v338: R<16>;
	let mut v565: u32;
	let mut v566: u32;
	let mut v567: u32;
	let mut v581: R<8>;
	let mut v582: bool;
	let mut v939: R<8>;
	let mut v942: R<16>;
	let mut v943: R<16>;
	let mut v947: R<8>;
	let mut v949: R<8>;
	let mut v950: bool;
	let mut v988: u32;
	let mut v339: R<8>;
	let mut v587: bool;
	let mut v929: R<8>;
	let mut v964: R<8>;
	let mut v342: R<16>;
	let mut v344: bool;
	let mut v592: u32;
	let mut v593: u32;
	let mut v594: u32;
	let mut v598: R<8>;
	let mut v599: R<8>;
	let mut v600: R<8>;
	let mut v601: R<8>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: R<8>;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v608: R<8>;
	let mut v967: u32;
	let mut v968: bool;
	let mut v346: u64;
	let mut v348: u32;
	let mut v350: R<8>;
	let mut v351: R<8>;
	let mut v352: bool;
	let mut v612: R<8>;
	let mut v615: R<8>;
	let mut v619: R<8>;
	let mut v620: R<8>;
	let mut v621: R<8>;
	let mut v622: R<8>;
	let mut v623: R<8>;
	let mut v624: R<8>;
	let mut v625: R<8>;
	let mut v626: R<8>;
	let mut v627: R<8>;
	let mut v628: R<8>;
	let mut v629: R<8>;
	let mut v630: R<8>;
	let mut v609: R<8>;
	let mut v610: bool;
	let mut v971: u32;
	let mut v974: R<8>;
	let mut v977: R<8>;
	let mut v356: u64;
	let mut v357: u64;
	let mut v359: u32;
	let mut v362: R<16>;
	let mut v363: R<8>;
	let mut v366: R<8>;
	let mut v367: R<16>;
	let mut v631: bool;
	let mut v634: R<8>;
	let mut v637: R<8>;
	let mut v919: R<8>;
	let mut v979: i32;
	let mut v368: R<8>;
	let mut v907: R<16>;
	let mut v910: R<16>;
	let mut v912: R<8>;
	let mut v913: R<8>;
	let mut v641: u32;
	let mut v642: u32;
	let mut v643: R<16>;
	let mut v644: R<8>;
	let mut v647: R<8>;
	let mut v648: R<8>;
	let mut v649: R<8>;
	let mut v650: R<8>;
	let mut v655: R<8>;
	let mut v922: u32;
	let mut v371: R<16>;
	let mut v373: bool;
	let mut v659: u64;
	let mut v661: R<8>;
	let mut v662: R<8>;
	let mut v663: bool;
	let mut v375: u64;
	let mut v377: u32;
	let mut v379: R<8>;
	let mut v380: R<8>;
	let mut v381: bool;
	let mut v667: R<8>;
	let mut v668: R<8>;
	let mut v673: R<8>;
	let mut v670: R<8>;
	let mut v671: R<8>;
	let mut v677: R<8>;
	let mut v678: u64;
	let mut v680: R<8>;
	let mut v681: R<8>;
	let mut v682: bool;
	let mut v385: u64;
	let mut v386: u64;
	let mut v388: u32;
	let mut v391: R<16>;
	let mut v392: R<8>;
	let mut v395: R<8>;
	let mut v396: R<16>;
	let mut v675: R<8>;
	let mut v686: R<8>;
	let mut v687: R<8>;
	let mut v692: R<8>;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v760: R<8>;
	let mut v761: u64;
	let mut v763: R<8>;
	let mut v764: R<8>;
	let mut v765: bool;
	let mut v397: R<8>;
	let mut v769: R<8>;
	let mut v770: R<8>;
	let mut v775: R<8>;
	let mut v772: R<8>;
	let mut v773: R<8>;
	let mut v843: u64;
	let mut v845: R<8>;
	let mut v846: R<8>;
	let mut v847: bool;
	let mut v849: R<8>;
	let mut v861: R<8>;
	let mut v862: R<8>;
	let mut v863: R<8>;
	let mut v864: R<8>;
	let mut v400: R<16>;
	let mut v402: bool;
	let mut v694: R<8>;
	let mut v695: R<8>;
	let mut v700: R<8>;
	let mut v697: R<8>;
	let mut v698: R<8>;
	let mut v851: R<8>;
	let mut v852: R<8>;
	let mut v857: R<8>;
	let mut v854: R<8>;
	let mut v855: R<8>;
	let mut v865: bool;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: R<8>;
	let mut v409: R<8>;
	let mut v410: bool;
	let mut v702: R<8>;
	let mut v703: R<8>;
	let mut v704: R<8>;
	let mut v705: R<8>;
	let mut v706: R<8>;
	let mut v707: R<8>;
	let mut v777: R<8>;
	let mut v778: R<8>;
	let mut v783: R<8>;
	let mut v780: R<8>;
	let mut v781: R<8>;
	let mut v859: R<8>;
	let mut v871: R<8>;
	let mut v874: R<8>;
	let mut v875: R<8>;
	let mut v876: bool;
	let mut v867: R<8>;
	let mut v414: u64;
	let mut v415: u64;
	let mut v417: u32;
	let mut v420: R<16>;
	let mut v421: R<8>;
	let mut v424: R<8>;
	let mut v425: R<16>;
	let mut v708: bool;
	let mut v785: R<8>;
	let mut v786: R<8>;
	let mut v787: R<8>;
	let mut v788: R<8>;
	let mut v789: R<8>;
	let mut v790: R<8>;
	let mut v879: R<16>;
	let mut v882: R<16>;
	let mut v883: R<8>;
	let mut v886: R<8>;
	let mut v887: R<8>;
	let mut v888: R<8>;
	let mut v889: R<8>;
	let mut v890: R<8>;
	let mut v891: R<8>;
	let mut v892: R<8>;
	let mut v895: R<8>;
	let mut v896: R<8>;
	let mut v897: R<8>;
	let mut v898: R<8>;
	let mut v899: R<8>;
	let mut v900: bool;
	let mut v868: R<8>;
	let mut v426: R<8>;
	let mut v715: R<8>;
	let mut v716: R<8>;
	let mut v717: bool;
	let mut v710: R<8>;
	let mut v711: R<8>;
	let mut v791: bool;
	let mut v904: R<8>;
	let mut v429: R<16>;
	let mut v431: R<16>;
	let mut v720: u64;
	let mut v722: R<8>;
	let mut v723: R<8>;
	let mut v724: bool;
	let mut v712: R<8>;
	let mut v798: R<8>;
	let mut v799: R<8>;
	let mut v800: bool;
	let mut v793: R<8>;
	let mut v794: R<8>;
	let mut v727: R<8>;
	let mut v728: R<8>;
	let mut v733: R<8>;
	let mut v730: R<8>;
	let mut v731: R<8>;
	let mut v803: u64;
	let mut v805: R<8>;
	let mut v806: R<8>;
	let mut v807: bool;
	let mut v795: R<8>;
	let mut v736: R<8>;
	let mut v737: R<8>;
	let mut v738: R<8>;
	let mut v739: R<8>;
	let mut v740: R<8>;
	let mut v741: R<8>;
	let mut v742: bool;
	let mut v810: R<8>;
	let mut v811: R<8>;
	let mut v816: R<8>;
	let mut v813: R<8>;
	let mut v814: R<8>;
	let mut v744: u64;
	let mut v746: R<8>;
	let mut v747: R<8>;
	let mut v748: bool;
	let mut v819: R<8>;
	let mut v820: R<8>;
	let mut v821: R<8>;
	let mut v822: R<8>;
	let mut v823: R<8>;
	let mut v824: R<8>;
	let mut v825: bool;
	let mut v751: R<8>;
	let mut v752: R<8>;
	let mut v757: R<8>;
	let mut v754: R<8>;
	let mut v755: R<8>;
	let mut v827: u64;
	let mut v829: R<8>;
	let mut v830: R<8>;
	let mut v831: bool;
	let mut v758: R<8>;
	let mut v834: R<8>;
	let mut v835: R<8>;
	let mut v840: R<8>;
	let mut v837: R<8>;
	let mut v838: R<8>;
	let mut v841: R<8>;
	'b5: {
		v9 = k;
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v28 = R([vdupq_n_u32(0); 8]);
		v32 = 0u64;
		v34 = 0u32;
		v57 = false;
		v59 = (((v13.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v13.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v13.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v23 != 0)) {
			v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v70 = (((v23.wrapping_add((((v24 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v66 >= v70)) {
				return;
			} else {
				v75 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v80 = (((v23.wrapping_add((((v24.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v75 >= v80)) {
					return;
				} else {
					v84 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v89 = (((v23.wrapping_add((((v24.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v84 >= v89)) {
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
	v94 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v95 = (cx.fp as u64 + 11776);
	v96 = (cx.fp as u64 + 42240);
	(((v96 as u64)) as *mut u64).write_unaligned(v14);
	v98 = (cx.fp as u64 + 42248);
	(((v98 as u64)) as *mut u64).write_unaligned(v15);
	v100 = (cx.fp as u64 + 42256);
	(((v100 as u64)) as *mut u64).write_unaligned(v16);
	v102 = (cx.fp as u64 + 42264);
	(((v102 as u64)) as *mut u64).write_unaligned(v17);
	v104 = (cx.fp as u64 + 42272);
	(((v104 as u64)) as *mut u64).write_unaligned(v18);
	v106 = (cx.fp as u64 + 42280);
	(((v106 as u64)) as *mut u64).write_unaligned(v19);
	v108 = (cx.fp as u64 + 42288);
	(((v108 as u64)) as *mut u64).write_unaligned(v20);
	v110 = (cx.fp as u64 + 42296);
	(((v110 as u64)) as *mut u64).write_unaligned(v21);
	v112 = (cx.fp as u64 + 42304);
	(((v112 as u64)) as *mut u64).write_unaligned(v22);
	v114 = (cx.fp as u64 + 44544);
	{ let f = [(v96 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v114 as u64) as *mut u8, 72); }
	v116 = (cx.fp as u64 + 16896);
	{ let f = [(v114 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v116 as u64) as *mut u8, 72); }
	v118 = (cx.fp as u64 + 39936);
	{ let f = [(v116 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v118 as u64) as *mut u8, 72); }
	v120 = (cx.fp as u64 + 42752);
	{ let f = [(v118 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v120 as u64) as *mut u8, 72); }
	v122 = (cx.fp as u64 + 42824);
	v125 = (((v59 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v122 as u64)) as *mut u64).write_unaligned(v10.wrapping_add(((((v125 & ((!63u64)))) as u64))));
	v131 = (cx.fp as u64 + 45568);
	{ let f = [(v120 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v131 as u64) as *mut u8, 80); }
	v133 = (cx.fp as u64 + 14336);
	{ let f = [(v131 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v133 as u64) as *mut u8, 80); }
	{ let f = [(v133 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v95 as u64) as *mut u8, 80); }
	if ((v59 == 0u32)) {
		return;
	} else {
		(v140, v141, v142) = (v9, splat(v59 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v143 = any(&v140);
				if v143 {
					v163 = cgt_r(sub_r(v141, v142), splat(1u32 as u32));
					v164 = and_r(v140, v163);
					v165 = any(&v164);
					if v165 {
						v169 = R(core::array::from_fn(|r| vshlq_u32(add_r(v142, v141).0[r], vdupq_n_s32(-1))));
						v174 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v164, v169), 136);
						v175 = R(core::array::from_fn(|r| vshlq_u32(v174.0[r], vdupq_n_s32(-5))));
						v179 = cle_r(add_r(v175, mul_r(splat(2u32 as u32), v169)), v94);
						v180 = and_r(v164, v179);
						v181 = bic_r(v164, v179);
						v182 = bsl_r(v180, v169, v142);
						v183 = bsl_r(v181, v169, v141);
						(v140, v141, v142) = (v164, v183, v182);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v147 = add64(splat64(v10 as u64), mul64(cat_w(v142, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
				v148 = fla(cx.fp as u64 + 24320, 152);
				v149 = fla(cx.fp as u64 + 44544, 152);
				v151 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v9, v142), 136);
				v152 = v95.wrapping_add(64u64);
				v153 = (((v152 as u64)) as *const u64).read_unaligned();
				v155 = (((v153.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v157 = ceq_r(splat(v155 as u32), v151);
				v158 = and_r(v9, v157);
				v159 = any(&v158);
				if v159 {
					v186 = (((v95 as u64)) as *const u64).read_unaligned();
					v187 = (((v152 as u64)) as *const u64).read_unaligned();
					v189 = (((v187.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v191 = v186.wrapping_sub(((v189 as u64)));
					(v194, v195) = (v158, v191);
					break 'b20;
				} else {
					(v194, v195) = (v28, v32);
					break 'b20;
				}
			}
			'b23: {
				v196 = bic_r(v9, v194);
				if ((v155 == 0u32)) {
					v199 = bsl_w(v196, splat64(0u64 as u64), splat64(v195 as u64));
					v203 = v199;
					break 'b23;
				} else {
					v201 = any(&v196);
					if v201 {
						'b32: {
							v230 = (((v152 as u64)) as *const u64).read_unaligned();
							v232 = (((v230.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v234 = ceq_r(splat(v232 as u32), v151);
							v235 = and_r(v196, v234);
							v236 = any(&v235);
							if v236 {
								v240 = (((v95.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v241 = (((v152 as u64)) as *const u64).read_unaligned();
								v243 = (((v241.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v246 = bsl_w(v235, splat64(v240.wrapping_sub(((v243 as u64))) as u64), splat64(v195 as u64));
								v247 = orr_r(v194, v235);
								(v250, v251) = (v247, v246);
								break 'b32;
							} else {
								(v250, v251) = (v194, splat64(v195 as u64));
								break 'b32;
							}
						}
						v252 = bic_r(v196, v250);
						if ((v232 == 0u32)) {
							v255 = bsl_w(v252, splat64(0u64 as u64), v251);
							v203 = v255;
							break 'b23;
						} else {
							v257 = any(&v252);
							if v257 {
								'b46: {
									v259 = (((v152 as u64)) as *const u64).read_unaligned();
									v261 = (((v259.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v263 = ceq_r(splat(v261 as u32), v151);
									v264 = and_r(v252, v263);
									v265 = any(&v264);
									if v265 {
										v269 = (((v95.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v270 = (((v152 as u64)) as *const u64).read_unaligned();
										v272 = (((v270.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v275 = bsl_w(v264, splat64(v269.wrapping_sub(((v272 as u64))) as u64), v251);
										v276 = orr_r(v250, v264);
										(v279, v280) = (v276, v275);
										break 'b46;
									} else {
										(v279, v280) = (v250, v251);
										break 'b46;
									}
								}
								v281 = bic_r(v252, v279);
								if ((v261 == 0u32)) {
									v284 = bsl_w(v281, splat64(0u64 as u64), v280);
									v203 = v284;
									break 'b23;
								} else {
									v286 = any(&v281);
									if v286 {
										'b67: {
											v288 = (((v152 as u64)) as *const u64).read_unaligned();
											v290 = (((v288.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v292 = ceq_r(splat(v290 as u32), v151);
											v293 = and_r(v281, v292);
											v294 = any(&v293);
											if v294 {
												v298 = (((v95.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v299 = (((v152 as u64)) as *const u64).read_unaligned();
												v301 = (((v299.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v304 = bsl_w(v293, splat64(v298.wrapping_sub(((v301 as u64))) as u64), v280);
												v305 = orr_r(v279, v293);
												(v308, v309) = (v305, v304);
												break 'b67;
											} else {
												(v308, v309) = (v279, v280);
												break 'b67;
											}
										}
										v310 = bic_r(v281, v308);
										if ((v290 == 0u32)) {
											v313 = bsl_w(v310, splat64(0u64 as u64), v309);
											v203 = v313;
											break 'b23;
										} else {
											v315 = any(&v310);
											if v315 {
												'b93: {
													v317 = (((v152 as u64)) as *const u64).read_unaligned();
													v319 = (((v317.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v321 = ceq_r(splat(v319 as u32), v151);
													v322 = and_r(v310, v321);
													v323 = any(&v322);
													if v323 {
														v327 = (((v95.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v328 = (((v152 as u64)) as *const u64).read_unaligned();
														v330 = (((v328.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v333 = bsl_w(v322, splat64(v327.wrapping_sub(((v330 as u64))) as u64), v309);
														v334 = orr_r(v308, v322);
														(v337, v338) = (v334, v333);
														break 'b93;
													} else {
														(v337, v338) = (v308, v309);
														break 'b93;
													}
												}
												v339 = bic_r(v310, v337);
												if ((v319 == 0u32)) {
													v342 = bsl_w(v339, splat64(0u64 as u64), v338);
													v203 = v342;
													break 'b23;
												} else {
													v344 = any(&v339);
													if v344 {
														'b123: {
															v346 = (((v152 as u64)) as *const u64).read_unaligned();
															v348 = (((v346.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v350 = ceq_r(splat(v348 as u32), v151);
															v351 = and_r(v339, v350);
															v352 = any(&v351);
															if v352 {
																v356 = (((v95.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v357 = (((v152 as u64)) as *const u64).read_unaligned();
																v359 = (((v357.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v362 = bsl_w(v351, splat64(v356.wrapping_sub(((v359 as u64))) as u64), v338);
																v363 = orr_r(v337, v351);
																(v366, v367) = (v363, v362);
																break 'b123;
															} else {
																(v366, v367) = (v337, v338);
																break 'b123;
															}
														}
														v368 = bic_r(v339, v366);
														if ((v348 == 0u32)) {
															v371 = bsl_w(v368, splat64(0u64 as u64), v367);
															v203 = v371;
															break 'b23;
														} else {
															v373 = any(&v368);
															if v373 {
																'b151: {
																	v375 = (((v152 as u64)) as *const u64).read_unaligned();
																	v377 = (((v375.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v379 = ceq_r(splat(v377 as u32), v151);
																	v380 = and_r(v368, v379);
																	v381 = any(&v380);
																	if v381 {
																		v385 = (((v95.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v386 = (((v152 as u64)) as *const u64).read_unaligned();
																		v388 = (((v386.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v391 = bsl_w(v380, splat64(v385.wrapping_sub(((v388 as u64))) as u64), v367);
																		v392 = orr_r(v366, v380);
																		(v395, v396) = (v392, v391);
																		break 'b151;
																	} else {
																		(v395, v396) = (v366, v367);
																		break 'b151;
																	}
																}
																v397 = bic_r(v368, v395);
																if ((v377 == 0u32)) {
																	v400 = bsl_w(v397, splat64(0u64 as u64), v396);
																	v203 = v400;
																	break 'b23;
																} else {
																	v402 = any(&v397);
																	if v402 {
																		'b180: {
																			v404 = (((v152 as u64)) as *const u64).read_unaligned();
																			v406 = (((v404.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v408 = ceq_r(splat(v406 as u32), v151);
																			v409 = and_r(v397, v408);
																			v410 = any(&v409);
																			if v410 {
																				v414 = (((v95.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v415 = (((v152 as u64)) as *const u64).read_unaligned();
																				v417 = (((v415.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v420 = bsl_w(v409, splat64(v414.wrapping_sub(((v417 as u64))) as u64), v396);
																				v421 = orr_r(v395, v409);
																				(v424, v425) = (v421, v420);
																				break 'b180;
																			} else {
																				(v424, v425) = (v395, v396);
																				break 'b180;
																			}
																		}
																		v426 = bic_r(v397, v424);
																		if ((v406 == 0u32)) {
																			v429 = bsl_w(v426, splat64(0u64 as u64), v425);
																			v203 = v429;
																			break 'b23;
																		} else {
																			v431 = bsl_w(v426, splat64(0u64 as u64), v425);
																			v203 = v431;
																			break 'b23;
																		}
																	} else {
																		v203 = v396;
																		break 'b23;
																	}
																}
															} else {
																v203 = v367;
																break 'b23;
															}
														}
													} else {
														v203 = v338;
														break 'b23;
													}
												}
											} else {
												v203 = v309;
												break 'b23;
											}
										}
									} else {
										v203 = v280;
										break 'b23;
									}
								}
							} else {
								v203 = v251;
								break 'b23;
							}
						}
					} else {
						v203 = splat64(v195 as u64);
						break 'b23;
					}
				}
			}
			v204 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v9, v142), 136);
			{ let i = words8(iota(0)); stj_u64(v9, add64(v203, cat_w(v204, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			v208 = fla(cx.fp as u64 + 44552, 152);
			v210 = (((v95.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
			{ let i = words8(iota(0)); stj_u64(v9, splat64(v210 as u64), |j| (((cx.fp as u64 + 44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			cpy(at((cx.fp as u64 + 44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v142, 136), &v9, 136);
			v214 = fla(cx.fp as u64 + 49664, 152);
			cpyb((cx.fp as u64 + 49664), (cx.fp as u64 + 44544), &v9, 152);
			v216 = fla(cx.fp as u64 + 29184, 152);
			cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 49664), &v9, 152);
			cpyb((cx.fp as u64 + 24320), (cx.fp as u64 + 29184), &v9, 152);
			v220 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v9, v142), 136);
			v221 = R(core::array::from_fn(|r| vshlq_u32(v220.0[r], vdupq_n_s32(-5))));
			v223 = add_r(v221, mul_r(splat(2u32 as u32), v142));
			v225 = clt_r(v94, v223);
			v226 = and_r(v9, v225);
			v227 = bic_r(v9, v226);
			v228 = any(&v227);
			if v228 {
				v433 = sub_r(v94, v223);
				v435 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v227, v142), 136);
				v436 = mul_r(v433, splat(32u32 as u32));
				v438 = cge_r(v436, v435);
				v439 = and_r(v227, v438);
				v440 = orr_r(v226, v439);
				v441 = bic_r(v227, v440);
				v442 = any(&v441);
				if v442 {
					v445 = sub_r(v435, v436);
					v447 = clt_r(splat(32u32 as u32), v445);
					v448 = bic_r(v441, v447);
					v449 = bsl_r(v448, v445, splat(32u32 as u32));
					if v442 {
						if ((0u32 < v61)) {
							(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465) = (v441, splat64(v32 as u64), splat(0u32 as u32), splat(if v57 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32));
							'l41: loop {
								'b48: {
									v466 = any(&v452);
									if v466 {
										(v475, v476) = (v452, splat(0u32 as u32));
										'l47: loop {
											v477 = fla(cx.fp as u64 + 35328, 32);
											sta_u32(add64(v477, mul64(cat_w(v476, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v475, splat(0u32 as u32));
											v482 = bic_r(v475, v440);
											v483 = any(&v482);
											if v483 {
												v490 = bsl_r(v482, add_r(v476, splat(1u32 as u32)), v476);
												if v483 {
													v493 = (words8(v490)[first(&v482)] as u32);
													if ((v493 < 8u32)) {
														(v475, v476) = (v482, v490);
														continue 'l47;
													} else {
														break 'b48;
													}
												} else {
													break 'b48;
												}
											} else {
												break 'b48;
											}
										}
									} else {
										break 'b48;
									}
								}
								v485 = bic_r(v452, v440);
								(v499, v500, v501, v502, v503, v504, v505, v506, v507, v508, v509, v510, v511, v512) = (v485, splat(0u32 as u32), v453, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465);
								'l53: loop {
									'b66: {
										v513 = any(&v499);
										if v513 {
											v531 = clt_r(v500, v449);
											v532 = and_r(v499, v531);
											v533 = any(&v532);
											if v533 {
												'b74: {
													v536 = add_r(v436, v500);
													v537 = (l64(v148)[first(&v532)] as u64);
													v539 = eq64(v148, splat64(v537 as u64));
													v540 = bic_r(v532, v539);
													v541 = any(&v540);
													if v541 {
														v544 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v532, v148, v536);
														v545 = bsl_w(v532, v544, v501);
														v550 = v545;
														break 'b74;
													} else {
														v547 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v532, v537, v536);
														v548 = bsl_w(v532, v547, v501);
														v550 = v548;
														break 'b74;
													}
												}
												'b89: {
													if v533 {
														(v552, v553, v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564) = (v532, splat(0u32 as u32), v502, v503, v504, v505, v506, v507, v508, v509, v510, v511, v512);
														'l88: loop {
															v565 = (words8(v454)[first(&v552)] as u32);
															v566 = (words8(v553)[first(&v552)] as u32);
															v567 = v565.wrapping_add(v566);
															if ((v567 >= v61)) {
																(v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580) = (v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564);
																break 'b89;
															} else {
																'b112: {
																	v587 = any(&v552);
																	if v587 {
																		'b117: {
																			v592 = (((v11.wrapping_add((((v567 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																			v593 = (v592 & 255u32);
																			v594 = v592.wrapping_shr(8u32 as u32);
																			if ((v593 == 1u32)) {
																				v612 = lda_u16(v550, v552);
																				v615 = bsl_r(v552, ceq_r(v612, splat(v594 as u32)), v554);
																				(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v552, v615, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564);
																				break 'b117;
																			} else {
																				if ((v593 == 2u32)) {
																					v634 = lda_u16(add64(v550, splat64(2u64 as u64)), v552);
																					v637 = bsl_r(v552, ceq_r(v634, splat(v594 as u32)), v554);
																					(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v552, v637, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564);
																					break 'b117;
																				} else {
																					if ((v593 == 3u32)) {
																						v641 = (v594 & 255u32);
																						v642 = v594.wrapping_shr(8u32 as u32);
																						v643 = add64(v550, splat64(4u64 as u64));
																						v644 = lda_u8(v643, v552);
																						v647 = ceq_r(and_r(v644, splat(v641 as u32)), splat(v641 as u32));
																						v648 = v647;
																						v649 = and_r(v552, v648);
																						v650 = lda_u8(v643, v649);
																						v655 = bsl_r(v552, and_r(v647, ceq_r(and_r(v650, splat(v642 as u32)), splat(0u32 as u32))), v554);
																						(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v552, v655, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564);
																						break 'b117;
																					} else {
																						if ((v593 == 18u32)) {
																							'b146: {
																								v659 = (l64(v148)[first(&v552)] as u64);
																								v661 = eq64(v148, splat64(v659 as u64));
																								v662 = bic_r(v552, v661);
																								v663 = any(&v662);
																								if v663 {
																									v667 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v148, v536);
																									v668 = bsl_r(v552, v667, v555);
																									v673 = v668;
																									break 'b146;
																								} else {
																									v670 = b14_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v659, v536);
																									v671 = bsl_r(v552, v670, v555);
																									v673 = v671;
																									break 'b146;
																								}
																							}
																							v675 = bsl_r(v552, cne_r(v673, splat(4294967295u32 as u32)), v554);
																							(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v552, v675, v673, v556, v557, v558, v559, v560, v561, v562, v563, v564);
																							break 'b117;
																						} else {
																							if ((v593 == 22u32)) {
																								'b152: {
																									v677 = bsl_r(v552, splat(if false { u32::MAX } else { 0 }), v554);
																									v678 = (l64(v148)[first(&v552)] as u64);
																									v680 = eq64(v148, splat64(v678 as u64));
																									v681 = bic_r(v552, v680);
																									v682 = any(&v681);
																									if v682 {
																										v686 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v148, v536);
																										v687 = bsl_r(v552, v686, v556);
																										v692 = v687;
																										break 'b152;
																									} else {
																										v689 = b15_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v678, v536);
																										v690 = bsl_r(v552, v689, v556);
																										v692 = v690;
																										break 'b152;
																									}
																								}
																								'b167: {
																									if v682 {
																										v694 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v148, v536, v692);
																										v695 = bsl_r(v552, v694, v557);
																										v700 = v695;
																										break 'b167;
																									} else {
																										v697 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v678, v536, v692);
																										v698 = bsl_r(v552, v697, v557);
																										v700 = v698;
																										break 'b167;
																									}
																								}
																								(v702, v703, v704, v705, v706, v707) = (v552, v700, v558, v677, v28, v559);
																								'l175: loop {
																									'b190: {
																										v708 = any(&v702);
																										if v708 {
																											v715 = cne_r(v703, splat(4294967295u32 as u32));
																											v716 = and_r(v702, v715);
																											v717 = any(&v716);
																											if v717 {
																												'b198: {
																													v720 = (l64(v148)[first(&v716)] as u64);
																													v722 = eq64(v148, splat64(v720 as u64));
																													v723 = bic_r(v716, v722);
																													v724 = any(&v723);
																													if v724 {
																														v727 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v716, v148, v703);
																														v728 = bsl_r(v716, v727, v704);
																														v733 = v728;
																														break 'b198;
																													} else {
																														v730 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v716, v720, v703);
																														v731 = bsl_r(v716, v730, v704);
																														v733 = v731;
																														break 'b198;
																													}
																												}
																												v736 = cne_r(and_r(v733, splat(1u32 as u32)), splat(0u32 as u32));
																												v737 = and_r(v716, v736);
																												v738 = bsl_r(v737, splat(if true { u32::MAX } else { 0 }), v705);
																												v739 = orr_r(v706, v737);
																												v740 = bic_r(v716, v739);
																												v741 = bic_r(v740, v440);
																												v742 = any(&v741);
																												if v742 {
																													'b208: {
																														v744 = (l64(v148)[first(&v741)] as u64);
																														v746 = eq64(v148, splat64(v744 as u64));
																														v747 = bic_r(v741, v746);
																														v748 = any(&v747);
																														if v748 {
																															v751 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v741, v148, v703, v692);
																															v752 = bsl_r(v741, v751, v707);
																															v757 = v752;
																															break 'b208;
																														} else {
																															v754 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v741, v744, v703, v692);
																															v755 = bsl_r(v741, v754, v707);
																															v757 = v755;
																															break 'b208;
																														}
																													}
																													v758 = bsl_r(v741, v757, v703);
																													(v702, v703, v704, v705, v706, v707) = (v741, v758, v733, v738, v739, v757);
																													continue 'l175;
																												} else {
																													(v710, v711) = (v738, v733);
																													break 'b190;
																												}
																											} else {
																												(v710, v711) = (v705, v704);
																												break 'b190;
																											}
																										} else {
																											(v710, v711) = (v705, v704);
																											break 'b190;
																										}
																									}
																									v712 = bic_r(v552, v440);
																									(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v712, v710, v555, v692, v700, v711, v707, v560, v561, v562, v563, v564);
																									break 'b117;
																								}
																							} else {
																								if ((v593 == 21u32)) {
																									'b161: {
																										v760 = bsl_r(v552, splat(if false { u32::MAX } else { 0 }), v554);
																										v761 = (l64(v148)[first(&v552)] as u64);
																										v763 = eq64(v148, splat64(v761 as u64));
																										v764 = bic_r(v552, v763);
																										v765 = any(&v764);
																										if v765 {
																											v769 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v148, v536);
																											v770 = bsl_r(v552, v769, v560);
																											v775 = v770;
																											break 'b161;
																										} else {
																											v772 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v761, v536);
																											v773 = bsl_r(v552, v772, v560);
																											v775 = v773;
																											break 'b161;
																										}
																									}
																									'b176: {
																										if v765 {
																											v777 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v148, v536);
																											v778 = bsl_r(v552, v777, v561);
																											v783 = v778;
																											break 'b176;
																										} else {
																											v780 = b19_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v761, v536);
																											v781 = bsl_r(v552, v780, v561);
																											v783 = v781;
																											break 'b176;
																										}
																									}
																									(v785, v786, v787, v788, v789, v790) = (v552, v783, v562, v760, v28, v563);
																									'l183: loop {
																										'b197: {
																											v791 = any(&v785);
																											if v791 {
																												v798 = cne_r(v786, splat(4294967295u32 as u32));
																												v799 = and_r(v785, v798);
																												v800 = any(&v799);
																												if v800 {
																													'b203: {
																														v803 = (l64(v148)[first(&v799)] as u64);
																														v805 = eq64(v148, splat64(v803 as u64));
																														v806 = bic_r(v799, v805);
																														v807 = any(&v806);
																														if v807 {
																															v810 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v799, v148, v786);
																															v811 = bsl_r(v799, v810, v787);
																															v816 = v811;
																															break 'b203;
																														} else {
																															v813 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v799, v803, v786);
																															v814 = bsl_r(v799, v813, v787);
																															v816 = v814;
																															break 'b203;
																														}
																													}
																													v819 = cne_r(and_r(v816, splat(1u32 as u32)), splat(0u32 as u32));
																													v820 = and_r(v799, v819);
																													v821 = bsl_r(v820, splat(if true { u32::MAX } else { 0 }), v788);
																													v822 = orr_r(v789, v820);
																													v823 = bic_r(v799, v822);
																													v824 = bic_r(v823, v440);
																													v825 = any(&v824);
																													if v825 {
																														'b211: {
																															v827 = (l64(v148)[first(&v824)] as u64);
																															v829 = eq64(v148, splat64(v827 as u64));
																															v830 = bic_r(v824, v829);
																															v831 = any(&v830);
																															if v831 {
																																v834 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v824, v148, v786, v775);
																																v835 = bsl_r(v824, v834, v790);
																																v840 = v835;
																																break 'b211;
																															} else {
																																v837 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v824, v827, v786, v775);
																																v838 = bsl_r(v824, v837, v790);
																																v840 = v838;
																																break 'b211;
																															}
																														}
																														v841 = bsl_r(v824, v840, v786);
																														(v785, v786, v787, v788, v789, v790) = (v824, v841, v816, v821, v822, v840);
																														continue 'l183;
																													} else {
																														(v793, v794) = (v821, v816);
																														break 'b197;
																													}
																												} else {
																													(v793, v794) = (v788, v787);
																													break 'b197;
																												}
																											} else {
																												(v793, v794) = (v788, v787);
																												break 'b197;
																											}
																										}
																										v795 = bic_r(v552, v440);
																										(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v795, v793, v555, v556, v557, v558, v559, v775, v783, v794, v790, v564);
																										break 'b117;
																									}
																								} else {
																									if ((v593 == 19u32)) {
																										'b170: {
																											v843 = (l64(v148)[first(&v552)] as u64);
																											v845 = eq64(v148, splat64(v843 as u64));
																											v846 = bic_r(v552, v845);
																											v847 = any(&v846);
																											if v847 {
																												v851 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v148, v536);
																												v852 = bsl_r(v552, v851, v564);
																												v857 = v852;
																												break 'b170;
																											} else {
																												v854 = b20_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v843, v536);
																												v855 = bsl_r(v552, v854, v564);
																												v857 = v855;
																												break 'b170;
																											}
																										}
																										v859 = bsl_r(v552, cgt_r(v857, splat(1u32 as u32)), v554);
																										(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v552, v859, v555, v556, v557, v558, v559, v560, v561, v562, v563, v857);
																										break 'b117;
																									} else {
																										v849 = bsl_r(v552, splat(if false { u32::MAX } else { 0 }), v554);
																										(v861, v862, v863, v864) = (v552, splat(0u32 as u32), v849, v28);
																										'l164: loop {
																											'b179: {
																												v865 = any(&v861);
																												if v865 {
																													v871 = lda_u8(add64(v550, splat64(5u64 as u64)), v861);
																													v874 = clt_r(v862, v871);
																													v875 = and_r(v861, v874);
																													v876 = any(&v875);
																													if v876 {
																														v879 = add64(v550, splat64(8u64 as u64));
																														v882 = add64(v879, mul64(cat_w(v862, R([vdupq_n_u32(0); 8])), splat64(2u64 as u64)));
																														v883 = lda_u16(v882, v875);
																														v886 = ceq_r(v883, splat(v594 as u32));
																														v887 = and_r(v875, v886);
																														v888 = bsl_r(v887, splat(if true { u32::MAX } else { 0 }), v863);
																														v889 = orr_r(v864, v887);
																														v890 = bic_r(v875, v889);
																														v891 = bic_r(v890, v440);
																														v892 = lda_u16(v882, v891);
																														v895 = cgt_r(v892, splat(v594 as u32));
																														v896 = and_r(v891, v895);
																														v897 = orr_r(v889, v896);
																														v898 = bic_r(v875, v897);
																														v899 = bic_r(v898, v440);
																														v900 = any(&v899);
																														if v900 {
																															v904 = bsl_r(v899, add_r(v862, splat(1u32 as u32)), v862);
																															(v861, v862, v863, v864) = (v899, v904, v888, v897);
																															continue 'l164;
																														} else {
																															v867 = v888;
																															break 'b179;
																														}
																													} else {
																														v867 = v863;
																														break 'b179;
																													}
																												} else {
																													v867 = v863;
																													break 'b179;
																												}
																											}
																											v868 = bic_r(v552, v440);
																											(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v868, v867, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564);
																											break 'b117;
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																		v631 = any(&v619);
																		if v631 {
																			v907 = fla(cx.fp as u64 + 35328, 32);
																			v910 = add64(v907, mul64(cat_w(v553, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
																			v912 = R(core::array::from_fn(|r| vshlq_u32(and_r(v620, splat(1)).0[r], vreinterpretq_s32_u32(vandq_u32(v500.0[r], vdupq_n_u32(31))))));
																			v913 = lda_u32(v910, v619);
																			sta_u32(v910, v619, orr_r(v913, v912));
																			(v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608) = (v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630);
																			break 'b112;
																		} else {
																			(v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608) = (v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630);
																			break 'b112;
																		}
																	} else {
																		(v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608) = (v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564);
																		break 'b112;
																	}
																}
																v609 = bic_r(v552, v440);
																v610 = any(&v609);
																if v610 {
																	v919 = bsl_r(v609, add_r(v553, splat(1u32 as u32)), v553);
																	if v610 {
																		v922 = (words8(v919)[first(&v609)] as u32);
																		if ((v922 < 8u32)) {
																			(v552, v553, v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564) = (v609, v919, v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608);
																			continue 'l88;
																		} else {
																			(v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580) = (v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608);
																			break 'b89;
																		}
																	} else {
																		(v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580) = (v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608);
																		break 'b89;
																	}
																} else {
																	(v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580) = (v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608);
																	break 'b89;
																}
															}
														}
													} else {
														(v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580) = (v502, v503, v504, v505, v506, v507, v508, v509, v510, v511, v512);
														break 'b89;
													}
												}
												v581 = bic_r(v532, v440);
												v582 = any(&v581);
												if v582 {
													v929 = bsl_r(v581, add_r(v500, splat(1u32 as u32)), v500);
													(v499, v500, v501, v502, v503, v504, v505, v506, v507, v508, v509, v510, v511, v512) = (v581, v929, v550, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580);
													continue 'l53;
												} else {
													(v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v550, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580);
													break 'b66;
												}
											} else {
												(v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v501, v502, v503, v504, v505, v506, v507, v508, v509, v510, v511, v512);
												break 'b66;
											}
										} else {
											(v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v501, v502, v503, v504, v505, v506, v507, v508, v509, v510, v511, v512);
											break 'b66;
										}
									}
									'b77: {
										v527 = bic_r(v485, v440);
										v528 = any(&v527);
										if v528 {
											if v528 {
												v952 = (words8(v454)[first(&v527)] as u32);
												v957 = (words8(and_r(bsl_r(v527, splat(if ((v952.wrapping_add(0u32) < v61)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v527)] as i32);
												if ((v957 != 0)) {
													(v934, v935) = (v527, splat(0u32 as u32));
													'l90: loop {
														v939 = add_r(add_r(mul_r(add_r(v454, v935), splat(v63 as u32)), v223), v433);
														v942 = add64(splat64(v12 as u64), mul64(cat_w(v939, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
														v943 = fla(cx.fp as u64 + 35328, 32);
														v947 = lda_u32(add64(v943, mul64(cat_w(v935, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v934);
														{ let i = words8(v939); stj_u32(v934, v947, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v949 = bic_r(v934, v440);
														v950 = any(&v949);
														if v950 {
															v964 = bsl_r(v949, add_r(v935, splat(1u32 as u32)), v935);
															if v950 {
																'b122: {
																	v967 = (words8(v964)[first(&v949)] as u32);
																	v968 = (v967 < 8u32);
																	if v968 {
																		v971 = (words8(v454)[first(&v949)] as u32);
																		v974 = bsl_r(v949, splat(if ((v971.wrapping_add(v967) < v61)) { u32::MAX } else { 0 }), splat(if v968 { u32::MAX } else { 0 }));
																		v977 = v974;
																		break 'b122;
																	} else {
																		v977 = splat(if v968 { u32::MAX } else { 0 });
																		break 'b122;
																	}
																}
																v979 = (words8(and_r(v977, splat(1)))[first(&v949)] as i32);
																if ((v979 != 0)) {
																	(v934, v935) = (v949, v964);
																	continue 'l90;
																} else {
																	break 'b77;
																}
															} else {
																break 'b77;
															}
														} else {
															break 'b77;
														}
													}
												} else {
													break 'b77;
												}
											} else {
												break 'b77;
											}
										} else {
											break 'b77;
										}
									}
									v473 = any(&v485);
									if v473 {
										v985 = bsl_r(v485, add_r(v454, splat(8u32 as u32)), v454);
										if v473 {
											v988 = (words8(v985)[first(&v485)] as u32);
											if ((v988 < v61)) {
												(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465) = (v485, v515, v985, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526);
												continue 'l41;
											} else {
												return;
											}
										} else {
											return;
										}
									} else {
										return;
									}
								}
							}
						} else {
							return;
						}
					} else {
						return;
					}
				} else {
					return;
				}
			} else {
				return;
			}
		}
	}
}

/// `label_leaves`'s chunk of every lane.
unsafe fn b0_label_leaves_f(cx: Cx) {
	let mut v9: R<8>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v28: R<8>;
	let mut v32: u64;
	let mut v34: u32;
	let mut v57: bool;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v94: R<8>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v84: u32;
	let mut v89: u32;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v143: bool;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: bool;
	let mut v170: R<8>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v180: R<8>;
	let mut v181: R<8>;
	let mut v182: R<8>;
	let mut v183: R<8>;
	let mut v184: R<8>;
	let mut v147: R<16>;
	let mut v148: R<16>;
	let mut v149: R<16>;
	let mut v151: R<8>;
	let mut v152: u64;
	let mut v153: u64;
	let mut v155: u32;
	let mut v157: R<8>;
	let mut v158: bool;
	let mut v159: R<8>;
	let mut v160: bool;
	let mut v1556: u64;
	let mut v1557: u64;
	let mut v1559: u32;
	let mut v1561: u64;
	let mut v1562: R<8>;
	let mut v1566: R<16>;
	let mut v1568: u64;
	let mut v1572: R<16>;
	let mut v1574: R<16>;
	let mut v1578: R<8>;
	let mut v1579: R<8>;
	let mut v1581: R<8>;
	let mut v1583: R<8>;
	let mut v1584: R<8>;
	let mut v1585: bool;
	let mut v187: u64;
	let mut v188: u64;
	let mut v190: u32;
	let mut v192: u64;
	let mut v195: R<8>;
	let mut v196: u64;
	let mut v994: R<8>;
	let mut v996: R<8>;
	let mut v997: R<8>;
	let mut v999: R<8>;
	let mut v1000: R<8>;
	let mut v1001: R<8>;
	let mut v1002: R<8>;
	let mut v1003: bool;
	let mut v197: R<8>;
	let mut v1006: R<8>;
	let mut v1008: R<8>;
	let mut v1009: R<8>;
	let mut v1010: R<8>;
	let mut v200: R<16>;
	let mut v204: R<16>;
	let mut v202: bool;
	let mut v205: R<8>;
	let mut v209: R<16>;
	let mut v211: u64;
	let mut v215: R<16>;
	let mut v217: R<16>;
	let mut v221: R<8>;
	let mut v222: R<8>;
	let mut v224: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: bool;
	let mut v230: u64;
	let mut v232: u32;
	let mut v234: R<8>;
	let mut v235: R<8>;
	let mut v236: bool;
	let mut v1013: R<8>;
	let mut v1014: R<16>;
	let mut v1015: R<8>;
	let mut v1016: R<8>;
	let mut v1017: R<8>;
	let mut v1018: R<8>;
	let mut v1019: R<8>;
	let mut v1020: R<8>;
	let mut v1021: R<8>;
	let mut v1022: R<8>;
	let mut v1023: R<8>;
	let mut v1024: R<8>;
	let mut v1025: R<8>;
	let mut v1026: R<8>;
	let mut v433: R<8>;
	let mut v435: R<8>;
	let mut v436: R<8>;
	let mut v438: R<8>;
	let mut v439: R<8>;
	let mut v440: R<8>;
	let mut v441: R<8>;
	let mut v442: bool;
	let mut v240: u64;
	let mut v241: u64;
	let mut v243: u32;
	let mut v246: R<16>;
	let mut v247: R<8>;
	let mut v250: R<8>;
	let mut v251: R<16>;
	let mut v1027: bool;
	let mut v445: R<8>;
	let mut v447: R<8>;
	let mut v448: R<8>;
	let mut v449: R<8>;
	let mut v252: R<8>;
	let mut v1036: R<8>;
	let mut v1037: R<8>;
	let mut v255: R<16>;
	let mut v257: bool;
	let mut v1038: R<16>;
	let mut v1043: R<8>;
	let mut v1044: bool;
	let mut v1046: R<8>;
	let mut v1060: R<8>;
	let mut v1061: R<8>;
	let mut v1062: R<16>;
	let mut v1063: R<8>;
	let mut v1064: R<8>;
	let mut v1065: R<8>;
	let mut v1066: R<8>;
	let mut v1067: R<8>;
	let mut v1068: R<8>;
	let mut v1069: R<8>;
	let mut v1070: R<8>;
	let mut v1071: R<8>;
	let mut v1072: R<8>;
	let mut v1073: R<8>;
	let mut v452: R<8>;
	let mut v453: R<16>;
	let mut v454: R<8>;
	let mut v455: R<8>;
	let mut v456: R<8>;
	let mut v457: R<8>;
	let mut v458: R<8>;
	let mut v459: R<8>;
	let mut v460: R<8>;
	let mut v461: R<8>;
	let mut v462: R<8>;
	let mut v463: R<8>;
	let mut v464: R<8>;
	let mut v465: R<8>;
	let mut v259: u64;
	let mut v261: u32;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: bool;
	let mut v1051: R<8>;
	let mut v1074: bool;
	let mut v466: bool;
	let mut v269: u64;
	let mut v270: u64;
	let mut v272: u32;
	let mut v275: R<16>;
	let mut v276: R<8>;
	let mut v279: R<8>;
	let mut v280: R<16>;
	let mut v1054: u32;
	let mut v1092: R<8>;
	let mut v1093: R<8>;
	let mut v1094: bool;
	let mut v1076: R<16>;
	let mut v1077: R<8>;
	let mut v1078: R<8>;
	let mut v1079: R<8>;
	let mut v1080: R<8>;
	let mut v1081: R<8>;
	let mut v1082: R<8>;
	let mut v1083: R<8>;
	let mut v1084: R<8>;
	let mut v1085: R<8>;
	let mut v1086: R<8>;
	let mut v1087: R<8>;
	let mut v475: R<8>;
	let mut v476: R<8>;
	let mut v281: R<8>;
	let mut v1097: R<8>;
	let mut v1098: u64;
	let mut v1100: R<8>;
	let mut v1101: R<8>;
	let mut v1102: bool;
	let mut v1088: R<8>;
	let mut v1089: bool;
	let mut v477: R<16>;
	let mut v482: R<8>;
	let mut v483: bool;
	let mut v485: R<8>;
	let mut v499: R<8>;
	let mut v500: R<8>;
	let mut v501: R<16>;
	let mut v502: R<8>;
	let mut v503: R<8>;
	let mut v504: R<8>;
	let mut v505: R<8>;
	let mut v506: R<8>;
	let mut v507: R<8>;
	let mut v508: R<8>;
	let mut v509: R<8>;
	let mut v510: R<8>;
	let mut v511: R<8>;
	let mut v512: R<8>;
	let mut v284: R<16>;
	let mut v286: bool;
	let mut v1105: R<16>;
	let mut v1106: R<16>;
	let mut v1111: R<16>;
	let mut v1108: R<16>;
	let mut v1109: R<16>;
	let mut v490: R<8>;
	let mut v513: bool;
	let mut v288: u64;
	let mut v290: u32;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: bool;
	let mut v1513: u32;
	let mut v1518: i32;
	let mut v1034: bool;
	let mut v493: u32;
	let mut v531: R<8>;
	let mut v532: R<8>;
	let mut v533: bool;
	let mut v515: R<16>;
	let mut v516: R<8>;
	let mut v517: R<8>;
	let mut v518: R<8>;
	let mut v519: R<8>;
	let mut v520: R<8>;
	let mut v521: R<8>;
	let mut v522: R<8>;
	let mut v523: R<8>;
	let mut v524: R<8>;
	let mut v525: R<8>;
	let mut v526: R<8>;
	let mut v298: u64;
	let mut v299: u64;
	let mut v301: u32;
	let mut v304: R<16>;
	let mut v305: R<8>;
	let mut v308: R<8>;
	let mut v309: R<16>;
	let mut v1113: R<8>;
	let mut v1114: R<8>;
	let mut v1115: R<8>;
	let mut v1116: R<8>;
	let mut v1117: R<8>;
	let mut v1118: R<8>;
	let mut v1119: R<8>;
	let mut v1120: R<8>;
	let mut v1121: R<8>;
	let mut v1122: R<8>;
	let mut v1123: R<8>;
	let mut v1124: R<8>;
	let mut v1125: R<8>;
	let mut v1131: R<8>;
	let mut v1132: R<8>;
	let mut v1133: R<8>;
	let mut v1134: R<8>;
	let mut v1135: R<8>;
	let mut v1136: R<8>;
	let mut v1137: R<8>;
	let mut v1138: R<8>;
	let mut v1139: R<8>;
	let mut v1140: R<8>;
	let mut v1141: R<8>;
	let mut v1495: R<8>;
	let mut v1496: R<8>;
	let mut v1546: R<8>;
	let mut v536: R<8>;
	let mut v537: u64;
	let mut v539: R<8>;
	let mut v540: R<8>;
	let mut v541: bool;
	let mut v527: R<8>;
	let mut v528: bool;
	let mut v310: R<8>;
	let mut v1126: u32;
	let mut v1127: u32;
	let mut v1128: u32;
	let mut v1142: R<8>;
	let mut v1143: bool;
	let mut v1500: R<8>;
	let mut v1503: R<16>;
	let mut v1504: R<16>;
	let mut v1508: R<8>;
	let mut v1510: R<8>;
	let mut v1511: bool;
	let mut v1549: u32;
	let mut v544: R<16>;
	let mut v545: R<16>;
	let mut v550: R<16>;
	let mut v547: R<16>;
	let mut v548: R<16>;
	let mut v313: R<16>;
	let mut v315: bool;
	let mut v1148: bool;
	let mut v1490: R<8>;
	let mut v1525: R<8>;
	let mut v952: u32;
	let mut v957: i32;
	let mut v473: bool;
	let mut v317: u64;
	let mut v319: u32;
	let mut v321: R<8>;
	let mut v322: R<8>;
	let mut v323: bool;
	let mut v1153: u32;
	let mut v1154: u32;
	let mut v1155: u32;
	let mut v1159: R<8>;
	let mut v1160: R<8>;
	let mut v1161: R<8>;
	let mut v1162: R<8>;
	let mut v1163: R<8>;
	let mut v1164: R<8>;
	let mut v1165: R<8>;
	let mut v1166: R<8>;
	let mut v1167: R<8>;
	let mut v1168: R<8>;
	let mut v1169: R<8>;
	let mut v1528: u32;
	let mut v1529: bool;
	let mut v552: R<8>;
	let mut v553: R<8>;
	let mut v554: R<8>;
	let mut v555: R<8>;
	let mut v556: R<8>;
	let mut v557: R<8>;
	let mut v558: R<8>;
	let mut v559: R<8>;
	let mut v560: R<8>;
	let mut v561: R<8>;
	let mut v562: R<8>;
	let mut v563: R<8>;
	let mut v564: R<8>;
	let mut v570: R<8>;
	let mut v571: R<8>;
	let mut v572: R<8>;
	let mut v573: R<8>;
	let mut v574: R<8>;
	let mut v575: R<8>;
	let mut v576: R<8>;
	let mut v577: R<8>;
	let mut v578: R<8>;
	let mut v579: R<8>;
	let mut v580: R<8>;
	let mut v934: R<8>;
	let mut v935: R<8>;
	let mut v985: R<8>;
	let mut v327: u64;
	let mut v328: u64;
	let mut v330: u32;
	let mut v333: R<16>;
	let mut v334: R<8>;
	let mut v337: R<8>;
	let mut v338: R<16>;
	let mut v1173: R<8>;
	let mut v1176: R<8>;
	let mut v1180: R<8>;
	let mut v1181: R<8>;
	let mut v1182: R<8>;
	let mut v1183: R<8>;
	let mut v1184: R<8>;
	let mut v1185: R<8>;
	let mut v1186: R<8>;
	let mut v1187: R<8>;
	let mut v1188: R<8>;
	let mut v1189: R<8>;
	let mut v1190: R<8>;
	let mut v1191: R<8>;
	let mut v1170: R<8>;
	let mut v1171: bool;
	let mut v1532: u32;
	let mut v1535: R<8>;
	let mut v1538: R<8>;
	let mut v565: u32;
	let mut v566: u32;
	let mut v567: u32;
	let mut v581: R<8>;
	let mut v582: bool;
	let mut v939: R<8>;
	let mut v942: R<16>;
	let mut v943: R<16>;
	let mut v947: R<8>;
	let mut v949: R<8>;
	let mut v950: bool;
	let mut v988: u32;
	let mut v339: R<8>;
	let mut v1192: bool;
	let mut v1195: R<8>;
	let mut v1198: R<8>;
	let mut v1480: R<8>;
	let mut v1540: i32;
	let mut v587: bool;
	let mut v929: R<8>;
	let mut v964: R<8>;
	let mut v342: R<16>;
	let mut v344: bool;
	let mut v1468: R<16>;
	let mut v1471: R<16>;
	let mut v1473: R<8>;
	let mut v1474: R<8>;
	let mut v1202: u32;
	let mut v1203: u32;
	let mut v1204: R<16>;
	let mut v1205: R<8>;
	let mut v1208: R<8>;
	let mut v1209: R<8>;
	let mut v1210: R<8>;
	let mut v1211: R<8>;
	let mut v1216: R<8>;
	let mut v1483: u32;
	let mut v592: u32;
	let mut v593: u32;
	let mut v594: u32;
	let mut v598: R<8>;
	let mut v599: R<8>;
	let mut v600: R<8>;
	let mut v601: R<8>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: R<8>;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v608: R<8>;
	let mut v967: u32;
	let mut v968: bool;
	let mut v346: u64;
	let mut v348: u32;
	let mut v350: R<8>;
	let mut v351: R<8>;
	let mut v352: bool;
	let mut v1220: u64;
	let mut v1222: R<8>;
	let mut v1223: R<8>;
	let mut v1224: bool;
	let mut v612: R<8>;
	let mut v615: R<8>;
	let mut v619: R<8>;
	let mut v620: R<8>;
	let mut v621: R<8>;
	let mut v622: R<8>;
	let mut v623: R<8>;
	let mut v624: R<8>;
	let mut v625: R<8>;
	let mut v626: R<8>;
	let mut v627: R<8>;
	let mut v628: R<8>;
	let mut v629: R<8>;
	let mut v630: R<8>;
	let mut v609: R<8>;
	let mut v610: bool;
	let mut v971: u32;
	let mut v974: R<8>;
	let mut v977: R<8>;
	let mut v356: u64;
	let mut v357: u64;
	let mut v359: u32;
	let mut v362: R<16>;
	let mut v363: R<8>;
	let mut v366: R<8>;
	let mut v367: R<16>;
	let mut v1228: R<8>;
	let mut v1229: R<8>;
	let mut v1234: R<8>;
	let mut v1231: R<8>;
	let mut v1232: R<8>;
	let mut v1238: R<8>;
	let mut v1239: u64;
	let mut v1241: R<8>;
	let mut v1242: R<8>;
	let mut v1243: bool;
	let mut v631: bool;
	let mut v634: R<8>;
	let mut v637: R<8>;
	let mut v919: R<8>;
	let mut v979: i32;
	let mut v368: R<8>;
	let mut v1236: R<8>;
	let mut v1247: R<8>;
	let mut v1248: R<8>;
	let mut v1253: R<8>;
	let mut v1250: R<8>;
	let mut v1251: R<8>;
	let mut v1321: R<8>;
	let mut v1322: u64;
	let mut v1324: R<8>;
	let mut v1325: R<8>;
	let mut v1326: bool;
	let mut v907: R<16>;
	let mut v910: R<16>;
	let mut v912: R<8>;
	let mut v913: R<8>;
	let mut v641: u32;
	let mut v642: u32;
	let mut v643: R<16>;
	let mut v644: R<8>;
	let mut v647: R<8>;
	let mut v648: R<8>;
	let mut v649: R<8>;
	let mut v650: R<8>;
	let mut v655: R<8>;
	let mut v922: u32;
	let mut v371: R<16>;
	let mut v373: bool;
	let mut v1330: R<8>;
	let mut v1331: R<8>;
	let mut v1336: R<8>;
	let mut v1333: R<8>;
	let mut v1334: R<8>;
	let mut v1404: u64;
	let mut v1406: R<8>;
	let mut v1407: R<8>;
	let mut v1408: bool;
	let mut v1410: R<8>;
	let mut v1422: R<8>;
	let mut v1423: R<8>;
	let mut v1424: R<8>;
	let mut v1425: R<8>;
	let mut v659: u64;
	let mut v661: R<8>;
	let mut v662: R<8>;
	let mut v663: bool;
	let mut v375: u64;
	let mut v377: u32;
	let mut v379: R<8>;
	let mut v380: R<8>;
	let mut v381: bool;
	let mut v1255: R<8>;
	let mut v1256: R<8>;
	let mut v1261: R<8>;
	let mut v1258: R<8>;
	let mut v1259: R<8>;
	let mut v1412: R<8>;
	let mut v1413: R<8>;
	let mut v1418: R<8>;
	let mut v1415: R<8>;
	let mut v1416: R<8>;
	let mut v1426: bool;
	let mut v667: R<8>;
	let mut v668: R<8>;
	let mut v673: R<8>;
	let mut v670: R<8>;
	let mut v671: R<8>;
	let mut v677: R<8>;
	let mut v678: u64;
	let mut v680: R<8>;
	let mut v681: R<8>;
	let mut v682: bool;
	let mut v385: u64;
	let mut v386: u64;
	let mut v388: u32;
	let mut v391: R<16>;
	let mut v392: R<8>;
	let mut v395: R<8>;
	let mut v396: R<16>;
	let mut v1263: R<8>;
	let mut v1264: R<8>;
	let mut v1265: R<8>;
	let mut v1266: R<8>;
	let mut v1267: R<8>;
	let mut v1268: R<8>;
	let mut v1338: R<8>;
	let mut v1339: R<8>;
	let mut v1344: R<8>;
	let mut v1341: R<8>;
	let mut v1342: R<8>;
	let mut v1420: R<8>;
	let mut v1432: R<8>;
	let mut v1435: R<8>;
	let mut v1436: R<8>;
	let mut v1437: bool;
	let mut v1428: R<8>;
	let mut v675: R<8>;
	let mut v686: R<8>;
	let mut v687: R<8>;
	let mut v692: R<8>;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v760: R<8>;
	let mut v761: u64;
	let mut v763: R<8>;
	let mut v764: R<8>;
	let mut v765: bool;
	let mut v397: R<8>;
	let mut v1269: bool;
	let mut v1346: R<8>;
	let mut v1347: R<8>;
	let mut v1348: R<8>;
	let mut v1349: R<8>;
	let mut v1350: R<8>;
	let mut v1351: R<8>;
	let mut v1440: R<16>;
	let mut v1443: R<16>;
	let mut v1444: R<8>;
	let mut v1447: R<8>;
	let mut v1448: R<8>;
	let mut v1449: R<8>;
	let mut v1450: R<8>;
	let mut v1451: R<8>;
	let mut v1452: R<8>;
	let mut v1453: R<8>;
	let mut v1456: R<8>;
	let mut v1457: R<8>;
	let mut v1458: R<8>;
	let mut v1459: R<8>;
	let mut v1460: R<8>;
	let mut v1461: bool;
	let mut v1429: R<8>;
	let mut v769: R<8>;
	let mut v770: R<8>;
	let mut v775: R<8>;
	let mut v772: R<8>;
	let mut v773: R<8>;
	let mut v843: u64;
	let mut v845: R<8>;
	let mut v846: R<8>;
	let mut v847: bool;
	let mut v849: R<8>;
	let mut v861: R<8>;
	let mut v862: R<8>;
	let mut v863: R<8>;
	let mut v864: R<8>;
	let mut v400: R<16>;
	let mut v402: bool;
	let mut v1276: R<8>;
	let mut v1277: R<8>;
	let mut v1278: bool;
	let mut v1271: R<8>;
	let mut v1272: R<8>;
	let mut v1352: bool;
	let mut v1465: R<8>;
	let mut v694: R<8>;
	let mut v695: R<8>;
	let mut v700: R<8>;
	let mut v697: R<8>;
	let mut v698: R<8>;
	let mut v851: R<8>;
	let mut v852: R<8>;
	let mut v857: R<8>;
	let mut v854: R<8>;
	let mut v855: R<8>;
	let mut v865: bool;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: R<8>;
	let mut v409: R<8>;
	let mut v410: bool;
	let mut v1281: u64;
	let mut v1283: R<8>;
	let mut v1284: R<8>;
	let mut v1285: bool;
	let mut v1273: R<8>;
	let mut v1359: R<8>;
	let mut v1360: R<8>;
	let mut v1361: bool;
	let mut v1354: R<8>;
	let mut v1355: R<8>;
	let mut v702: R<8>;
	let mut v703: R<8>;
	let mut v704: R<8>;
	let mut v705: R<8>;
	let mut v706: R<8>;
	let mut v707: R<8>;
	let mut v777: R<8>;
	let mut v778: R<8>;
	let mut v783: R<8>;
	let mut v780: R<8>;
	let mut v781: R<8>;
	let mut v859: R<8>;
	let mut v871: R<8>;
	let mut v874: R<8>;
	let mut v875: R<8>;
	let mut v876: bool;
	let mut v867: R<8>;
	let mut v414: u64;
	let mut v415: u64;
	let mut v417: u32;
	let mut v420: R<16>;
	let mut v421: R<8>;
	let mut v424: R<8>;
	let mut v425: R<16>;
	let mut v1288: R<8>;
	let mut v1289: R<8>;
	let mut v1294: R<8>;
	let mut v1291: R<8>;
	let mut v1292: R<8>;
	let mut v1364: u64;
	let mut v1366: R<8>;
	let mut v1367: R<8>;
	let mut v1368: bool;
	let mut v1356: R<8>;
	let mut v708: bool;
	let mut v785: R<8>;
	let mut v786: R<8>;
	let mut v787: R<8>;
	let mut v788: R<8>;
	let mut v789: R<8>;
	let mut v790: R<8>;
	let mut v879: R<16>;
	let mut v882: R<16>;
	let mut v883: R<8>;
	let mut v886: R<8>;
	let mut v887: R<8>;
	let mut v888: R<8>;
	let mut v889: R<8>;
	let mut v890: R<8>;
	let mut v891: R<8>;
	let mut v892: R<8>;
	let mut v895: R<8>;
	let mut v896: R<8>;
	let mut v897: R<8>;
	let mut v898: R<8>;
	let mut v899: R<8>;
	let mut v900: bool;
	let mut v868: R<8>;
	let mut v426: R<8>;
	let mut v1297: R<8>;
	let mut v1298: R<8>;
	let mut v1299: R<8>;
	let mut v1300: R<8>;
	let mut v1301: R<8>;
	let mut v1302: R<8>;
	let mut v1303: bool;
	let mut v1371: R<8>;
	let mut v1372: R<8>;
	let mut v1377: R<8>;
	let mut v1374: R<8>;
	let mut v1375: R<8>;
	let mut v715: R<8>;
	let mut v716: R<8>;
	let mut v717: bool;
	let mut v710: R<8>;
	let mut v711: R<8>;
	let mut v791: bool;
	let mut v904: R<8>;
	let mut v429: R<16>;
	let mut v431: R<16>;
	let mut v1305: u64;
	let mut v1307: R<8>;
	let mut v1308: R<8>;
	let mut v1309: bool;
	let mut v1380: R<8>;
	let mut v1381: R<8>;
	let mut v1382: R<8>;
	let mut v1383: R<8>;
	let mut v1384: R<8>;
	let mut v1385: R<8>;
	let mut v1386: bool;
	let mut v720: u64;
	let mut v722: R<8>;
	let mut v723: R<8>;
	let mut v724: bool;
	let mut v712: R<8>;
	let mut v798: R<8>;
	let mut v799: R<8>;
	let mut v800: bool;
	let mut v793: R<8>;
	let mut v794: R<8>;
	let mut v1312: R<8>;
	let mut v1313: R<8>;
	let mut v1318: R<8>;
	let mut v1315: R<8>;
	let mut v1316: R<8>;
	let mut v1388: u64;
	let mut v1390: R<8>;
	let mut v1391: R<8>;
	let mut v1392: bool;
	let mut v727: R<8>;
	let mut v728: R<8>;
	let mut v733: R<8>;
	let mut v730: R<8>;
	let mut v731: R<8>;
	let mut v803: u64;
	let mut v805: R<8>;
	let mut v806: R<8>;
	let mut v807: bool;
	let mut v795: R<8>;
	let mut v1319: R<8>;
	let mut v1395: R<8>;
	let mut v1396: R<8>;
	let mut v1401: R<8>;
	let mut v1398: R<8>;
	let mut v1399: R<8>;
	let mut v736: R<8>;
	let mut v737: R<8>;
	let mut v738: R<8>;
	let mut v739: R<8>;
	let mut v740: R<8>;
	let mut v741: R<8>;
	let mut v742: bool;
	let mut v810: R<8>;
	let mut v811: R<8>;
	let mut v816: R<8>;
	let mut v813: R<8>;
	let mut v814: R<8>;
	let mut v1402: R<8>;
	let mut v744: u64;
	let mut v746: R<8>;
	let mut v747: R<8>;
	let mut v748: bool;
	let mut v819: R<8>;
	let mut v820: R<8>;
	let mut v821: R<8>;
	let mut v822: R<8>;
	let mut v823: R<8>;
	let mut v824: R<8>;
	let mut v825: bool;
	let mut v751: R<8>;
	let mut v752: R<8>;
	let mut v757: R<8>;
	let mut v754: R<8>;
	let mut v755: R<8>;
	let mut v827: u64;
	let mut v829: R<8>;
	let mut v830: R<8>;
	let mut v831: bool;
	let mut v758: R<8>;
	let mut v834: R<8>;
	let mut v835: R<8>;
	let mut v840: R<8>;
	let mut v837: R<8>;
	let mut v838: R<8>;
	let mut v841: R<8>;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 8]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v28 = R([vdupq_n_u32(0); 8]);
		v32 = 0u64;
		v34 = 0u32;
		v57 = false;
		v59 = (((v13.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v13.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v13.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v23 != 0)) {
			v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v70 = (((v23.wrapping_add((((v24 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v66 >= v70)) {
				return;
			} else {
				v75 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v80 = (((v23.wrapping_add((((v24.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v75 >= v80)) {
					return;
				} else {
					v84 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v89 = (((v23.wrapping_add((((v24.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v84 >= v89)) {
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
	v94 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v95 = (cx.fp as u64 + 11776);
	v96 = (cx.fp as u64 + 42240);
	(((v96 as u64)) as *mut u64).write_unaligned(v14);
	v98 = (cx.fp as u64 + 42248);
	(((v98 as u64)) as *mut u64).write_unaligned(v15);
	v100 = (cx.fp as u64 + 42256);
	(((v100 as u64)) as *mut u64).write_unaligned(v16);
	v102 = (cx.fp as u64 + 42264);
	(((v102 as u64)) as *mut u64).write_unaligned(v17);
	v104 = (cx.fp as u64 + 42272);
	(((v104 as u64)) as *mut u64).write_unaligned(v18);
	v106 = (cx.fp as u64 + 42280);
	(((v106 as u64)) as *mut u64).write_unaligned(v19);
	v108 = (cx.fp as u64 + 42288);
	(((v108 as u64)) as *mut u64).write_unaligned(v20);
	v110 = (cx.fp as u64 + 42296);
	(((v110 as u64)) as *mut u64).write_unaligned(v21);
	v112 = (cx.fp as u64 + 42304);
	(((v112 as u64)) as *mut u64).write_unaligned(v22);
	v114 = (cx.fp as u64 + 44544);
	{ let f = [(v96 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v114 as u64) as *mut u8, 72); }
	v116 = (cx.fp as u64 + 16896);
	{ let f = [(v114 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v116 as u64) as *mut u8, 72); }
	v118 = (cx.fp as u64 + 39936);
	{ let f = [(v116 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v118 as u64) as *mut u8, 72); }
	v120 = (cx.fp as u64 + 42752);
	{ let f = [(v118 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v120 as u64) as *mut u8, 72); }
	v122 = (cx.fp as u64 + 42824);
	v125 = (((v59 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v122 as u64)) as *mut u64).write_unaligned(v10.wrapping_add(((((v125 & ((!63u64)))) as u64))));
	v131 = (cx.fp as u64 + 45568);
	{ let f = [(v120 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v131 as u64) as *mut u8, 80); }
	v133 = (cx.fp as u64 + 14336);
	{ let f = [(v131 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v133 as u64) as *mut u8, 80); }
	{ let f = [(v133 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v95 as u64) as *mut u8, 80); }
	if ((v59 == 0u32)) {
		return;
	} else {
		(v140, v141, v142) = (v9, splat(v59 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v143 = any(&v140);
				if v143 {
					v164 = cgt_r(sub_r(v141, v142), splat(1u32 as u32));
					v165 = and_r(v140, v164);
					v166 = any(&v165);
					if v166 {
						v170 = R(core::array::from_fn(|r| vshlq_u32(add_r(v142, v141).0[r], vdupq_n_s32(-1))));
						v175 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v165, v170), 136);
						v176 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32(-5))));
						v180 = cle_r(add_r(v176, mul_r(splat(2u32 as u32), v170)), v94);
						v181 = and_r(v165, v180);
						v182 = bic_r(v165, v180);
						v183 = bsl_r(v181, v170, v142);
						v184 = bsl_r(v182, v170, v141);
						(v140, v141, v142) = (v165, v184, v183);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v147 = add64(splat64(v10 as u64), mul64(cat_w(v142, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
			v148 = fla(cx.fp as u64 + 24320, 152);
			v149 = fla(cx.fp as u64 + 44544, 152);
			v151 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(124u64)) as *const u8, v142, 136);
			v152 = v95.wrapping_add(64u64);
			v153 = (((v152 as u64)) as *const u64).read_unaligned();
			v155 = (((v153.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v157 = ceq_r(splat(v155 as u32), v151);
			v158 = any(&v157);
			v159 = bic_r(v9, v157);
			v160 = any(&v159);
			if v160 {
				'b24: {
					if v158 {
						v187 = (((v95 as u64)) as *const u64).read_unaligned();
						v188 = (((v152 as u64)) as *const u64).read_unaligned();
						v190 = (((v188.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v192 = v187.wrapping_sub(((v190 as u64)));
						(v195, v196) = (v157, v192);
						break 'b24;
					} else {
						(v195, v196) = (v28, v32);
						break 'b24;
					}
				}
				'b31: {
					v197 = bic_r(v9, v195);
					if ((v155 == 0u32)) {
						v200 = bsl_w(v197, splat64(0u64 as u64), splat64(v196 as u64));
						v204 = v200;
						break 'b31;
					} else {
						v202 = any(&v197);
						if v202 {
							'b43: {
								v230 = (((v152 as u64)) as *const u64).read_unaligned();
								v232 = (((v230.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v234 = ceq_r(splat(v232 as u32), v151);
								v235 = and_r(v197, v234);
								v236 = any(&v235);
								if v236 {
									v240 = (((v95.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
									v241 = (((v152 as u64)) as *const u64).read_unaligned();
									v243 = (((v241.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v246 = bsl_w(v235, splat64(v240.wrapping_sub(((v243 as u64))) as u64), splat64(v196 as u64));
									v247 = orr_r(v195, v235);
									(v250, v251) = (v247, v246);
									break 'b43;
								} else {
									(v250, v251) = (v195, splat64(v196 as u64));
									break 'b43;
								}
							}
							v252 = bic_r(v197, v250);
							if ((v232 == 0u32)) {
								v255 = bsl_w(v252, splat64(0u64 as u64), v251);
								v204 = v255;
								break 'b31;
							} else {
								v257 = any(&v252);
								if v257 {
									'b68: {
										v259 = (((v152 as u64)) as *const u64).read_unaligned();
										v261 = (((v259.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v263 = ceq_r(splat(v261 as u32), v151);
										v264 = and_r(v252, v263);
										v265 = any(&v264);
										if v265 {
											v269 = (((v95.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
											v270 = (((v152 as u64)) as *const u64).read_unaligned();
											v272 = (((v270.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
											v275 = bsl_w(v264, splat64(v269.wrapping_sub(((v272 as u64))) as u64), v251);
											v276 = orr_r(v250, v264);
											(v279, v280) = (v276, v275);
											break 'b68;
										} else {
											(v279, v280) = (v250, v251);
											break 'b68;
										}
									}
									v281 = bic_r(v252, v279);
									if ((v261 == 0u32)) {
										v284 = bsl_w(v281, splat64(0u64 as u64), v280);
										v204 = v284;
										break 'b31;
									} else {
										v286 = any(&v281);
										if v286 {
											'b108: {
												v288 = (((v152 as u64)) as *const u64).read_unaligned();
												v290 = (((v288.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
												v292 = ceq_r(splat(v290 as u32), v151);
												v293 = and_r(v281, v292);
												v294 = any(&v293);
												if v294 {
													v298 = (((v95.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
													v299 = (((v152 as u64)) as *const u64).read_unaligned();
													v301 = (((v299.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v304 = bsl_w(v293, splat64(v298.wrapping_sub(((v301 as u64))) as u64), v280);
													v305 = orr_r(v279, v293);
													(v308, v309) = (v305, v304);
													break 'b108;
												} else {
													(v308, v309) = (v279, v280);
													break 'b108;
												}
											}
											v310 = bic_r(v281, v308);
											if ((v290 == 0u32)) {
												v313 = bsl_w(v310, splat64(0u64 as u64), v309);
												v204 = v313;
												break 'b31;
											} else {
												v315 = any(&v310);
												if v315 {
													'b156: {
														v317 = (((v152 as u64)) as *const u64).read_unaligned();
														v319 = (((v317.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
														v321 = ceq_r(splat(v319 as u32), v151);
														v322 = and_r(v310, v321);
														v323 = any(&v322);
														if v323 {
															v327 = (((v95.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
															v328 = (((v152 as u64)) as *const u64).read_unaligned();
															v330 = (((v328.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
															v333 = bsl_w(v322, splat64(v327.wrapping_sub(((v330 as u64))) as u64), v309);
															v334 = orr_r(v308, v322);
															(v337, v338) = (v334, v333);
															break 'b156;
														} else {
															(v337, v338) = (v308, v309);
															break 'b156;
														}
													}
													v339 = bic_r(v310, v337);
													if ((v319 == 0u32)) {
														v342 = bsl_w(v339, splat64(0u64 as u64), v338);
														v204 = v342;
														break 'b31;
													} else {
														v344 = any(&v339);
														if v344 {
															'b208: {
																v346 = (((v152 as u64)) as *const u64).read_unaligned();
																v348 = (((v346.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																v350 = ceq_r(splat(v348 as u32), v151);
																v351 = and_r(v339, v350);
																v352 = any(&v351);
																if v352 {
																	v356 = (((v95.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																	v357 = (((v152 as u64)) as *const u64).read_unaligned();
																	v359 = (((v357.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																	v362 = bsl_w(v351, splat64(v356.wrapping_sub(((v359 as u64))) as u64), v338);
																	v363 = orr_r(v337, v351);
																	(v366, v367) = (v363, v362);
																	break 'b208;
																} else {
																	(v366, v367) = (v337, v338);
																	break 'b208;
																}
															}
															v368 = bic_r(v339, v366);
															if ((v348 == 0u32)) {
																v371 = bsl_w(v368, splat64(0u64 as u64), v367);
																v204 = v371;
																break 'b31;
															} else {
																v373 = any(&v368);
																if v373 {
																	'b258: {
																		v375 = (((v152 as u64)) as *const u64).read_unaligned();
																		v377 = (((v375.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v379 = ceq_r(splat(v377 as u32), v151);
																		v380 = and_r(v368, v379);
																		v381 = any(&v380);
																		if v381 {
																			v385 = (((v95.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																			v386 = (((v152 as u64)) as *const u64).read_unaligned();
																			v388 = (((v386.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																			v391 = bsl_w(v380, splat64(v385.wrapping_sub(((v388 as u64))) as u64), v367);
																			v392 = orr_r(v366, v380);
																			(v395, v396) = (v392, v391);
																			break 'b258;
																		} else {
																			(v395, v396) = (v366, v367);
																			break 'b258;
																		}
																	}
																	v397 = bic_r(v368, v395);
																	if ((v377 == 0u32)) {
																		v400 = bsl_w(v397, splat64(0u64 as u64), v396);
																		v204 = v400;
																		break 'b31;
																	} else {
																		v402 = any(&v397);
																		if v402 {
																			'b307: {
																				v404 = (((v152 as u64)) as *const u64).read_unaligned();
																				v406 = (((v404.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																				v408 = ceq_r(splat(v406 as u32), v151);
																				v409 = and_r(v397, v408);
																				v410 = any(&v409);
																				if v410 {
																					v414 = (((v95.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																					v415 = (((v152 as u64)) as *const u64).read_unaligned();
																					v417 = (((v415.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																					v420 = bsl_w(v409, splat64(v414.wrapping_sub(((v417 as u64))) as u64), v396);
																					v421 = orr_r(v395, v409);
																					(v424, v425) = (v421, v420);
																					break 'b307;
																				} else {
																					(v424, v425) = (v395, v396);
																					break 'b307;
																				}
																			}
																			v426 = bic_r(v397, v424);
																			if ((v406 == 0u32)) {
																				v429 = bsl_w(v426, splat64(0u64 as u64), v425);
																				v204 = v429;
																				break 'b31;
																			} else {
																				v431 = bsl_w(v426, splat64(0u64 as u64), v425);
																				v204 = v431;
																				break 'b31;
																			}
																		} else {
																			v204 = v396;
																			break 'b31;
																		}
																	}
																} else {
																	v204 = v367;
																	break 'b31;
																}
															}
														} else {
															v204 = v338;
															break 'b31;
														}
													}
												} else {
													v204 = v309;
													break 'b31;
												}
											}
										} else {
											v204 = v280;
											break 'b31;
										}
									}
								} else {
									v204 = v251;
									break 'b31;
								}
							}
						} else {
							v204 = splat64(v196 as u64);
							break 'b31;
						}
					}
				}
				v205 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, v142, 136);
				{ let i = words8(iota(0)); stjf_u64(add64(v204, cat_w(v205, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v209 = fla(cx.fp as u64 + 44552, 152);
				v211 = (((v95.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				{ let i = words8(iota(0)); stjf_u64(splat64(v211 as u64), |j| (((cx.fp as u64 + 44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64 + 44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v142, 136), &v9, 136);
				v215 = fla(cx.fp as u64 + 49664, 152);
				cpyb((cx.fp as u64 + 49664), (cx.fp as u64 + 44544), &v9, 152);
				v217 = fla(cx.fp as u64 + 29184, 152);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 49664), &v9, 152);
				cpyb((cx.fp as u64 + 24320), (cx.fp as u64 + 29184), &v9, 152);
				v221 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, v142, 136);
				v222 = R(core::array::from_fn(|r| vshlq_u32(v221.0[r], vdupq_n_s32(-5))));
				v224 = add_r(v222, mul_r(splat(2u32 as u32), v142));
				v226 = clt_r(v94, v224);
				v227 = bic_r(v9, v226);
				v228 = any(&v227);
				if v228 {
					v433 = sub_r(v94, v224);
					v435 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v227, v142), 136);
					v436 = mul_r(v433, splat(32u32 as u32));
					v438 = cge_r(v436, v435);
					v439 = and_r(v227, v438);
					v440 = orr_r(v226, v439);
					v441 = bic_r(v227, v440);
					v442 = any(&v441);
					if v442 {
						v445 = sub_r(v435, v436);
						v447 = clt_r(splat(32u32 as u32), v445);
						v448 = bic_r(v441, v447);
						v449 = bsl_r(v448, v445, splat(32u32 as u32));
						if v442 {
							if ((0u32 < v61)) {
								(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465) = (v441, splat64(v32 as u64), splat(0u32 as u32), splat(if v57 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32));
								'l59: loop {
									'b75: {
										v466 = any(&v452);
										if v466 {
											(v475, v476) = (v452, splat(0u32 as u32));
											'l74: loop {
												v477 = fla(cx.fp as u64 + 35328, 32);
												sta_u32(add64(v477, mul64(cat_w(v476, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v475, splat(0u32 as u32));
												v482 = bic_r(v475, v440);
												v483 = any(&v482);
												if v483 {
													v490 = bsl_r(v482, add_r(v476, splat(1u32 as u32)), v476);
													if v483 {
														v493 = (words8(v490)[first(&v482)] as u32);
														if ((v493 < 8u32)) {
															(v475, v476) = (v482, v490);
															continue 'l74;
														} else {
															break 'b75;
														}
													} else {
														break 'b75;
													}
												} else {
													break 'b75;
												}
											}
										} else {
											break 'b75;
										}
									}
									v485 = bic_r(v452, v440);
									(v499, v500, v501, v502, v503, v504, v505, v506, v507, v508, v509, v510, v511, v512) = (v485, splat(0u32 as u32), v453, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465);
									'l84: loop {
										'b107: {
											v513 = any(&v499);
											if v513 {
												v531 = clt_r(v500, v449);
												v532 = and_r(v499, v531);
												v533 = any(&v532);
												if v533 {
													'b128: {
														v536 = add_r(v436, v500);
														v537 = (l64(v148)[first(&v532)] as u64);
														v539 = eq64(v148, splat64(v537 as u64));
														v540 = bic_r(v532, v539);
														v541 = any(&v540);
														if v541 {
															v544 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v532, v148, v536);
															v545 = bsl_w(v532, v544, v501);
															v550 = v545;
															break 'b128;
														} else {
															v547 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v532, v537, v536);
															v548 = bsl_w(v532, v547, v501);
															v550 = v548;
															break 'b128;
														}
													}
													'b152: {
														if v533 {
															(v552, v553, v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564) = (v532, splat(0u32 as u32), v502, v503, v504, v505, v506, v507, v508, v509, v510, v511, v512);
															'l151: loop {
																v565 = (words8(v454)[first(&v552)] as u32);
																v566 = (words8(v553)[first(&v552)] as u32);
																v567 = v565.wrapping_add(v566);
																if ((v567 >= v61)) {
																	(v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580) = (v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564);
																	break 'b152;
																} else {
																	'b193: {
																		v587 = any(&v552);
																		if v587 {
																			'b202: {
																				v592 = (((v11.wrapping_add((((v567 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v593 = (v592 & 255u32);
																				v594 = v592.wrapping_shr(8u32 as u32);
																				if ((v593 == 1u32)) {
																					v612 = lda_u16(v550, v552);
																					v615 = bsl_r(v552, ceq_r(v612, splat(v594 as u32)), v554);
																					(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v552, v615, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564);
																					break 'b202;
																				} else {
																					if ((v593 == 2u32)) {
																						v634 = lda_u16(add64(v550, splat64(2u64 as u64)), v552);
																						v637 = bsl_r(v552, ceq_r(v634, splat(v594 as u32)), v554);
																						(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v552, v637, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564);
																						break 'b202;
																					} else {
																						if ((v593 == 3u32)) {
																							v641 = (v594 & 255u32);
																							v642 = v594.wrapping_shr(8u32 as u32);
																							v643 = add64(v550, splat64(4u64 as u64));
																							v644 = lda_u8(v643, v552);
																							v647 = ceq_r(and_r(v644, splat(v641 as u32)), splat(v641 as u32));
																							v648 = v647;
																							v649 = and_r(v552, v648);
																							v650 = lda_u8(v643, v649);
																							v655 = bsl_r(v552, and_r(v647, ceq_r(and_r(v650, splat(v642 as u32)), splat(0u32 as u32))), v554);
																							(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v552, v655, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564);
																							break 'b202;
																						} else {
																							if ((v593 == 18u32)) {
																								'b253: {
																									v659 = (l64(v148)[first(&v552)] as u64);
																									v661 = eq64(v148, splat64(v659 as u64));
																									v662 = bic_r(v552, v661);
																									v663 = any(&v662);
																									if v663 {
																										v667 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v148, v536);
																										v668 = bsl_r(v552, v667, v555);
																										v673 = v668;
																										break 'b253;
																									} else {
																										v670 = b14_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v659, v536);
																										v671 = bsl_r(v552, v670, v555);
																										v673 = v671;
																										break 'b253;
																									}
																								}
																								v675 = bsl_r(v552, cne_r(v673, splat(4294967295u32 as u32)), v554);
																								(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v552, v675, v673, v556, v557, v558, v559, v560, v561, v562, v563, v564);
																								break 'b202;
																							} else {
																								if ((v593 == 22u32)) {
																									'b264: {
																										v677 = bsl_r(v552, splat(if false { u32::MAX } else { 0 }), v554);
																										v678 = (l64(v148)[first(&v552)] as u64);
																										v680 = eq64(v148, splat64(v678 as u64));
																										v681 = bic_r(v552, v680);
																										v682 = any(&v681);
																										if v682 {
																											v686 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v148, v536);
																											v687 = bsl_r(v552, v686, v556);
																											v692 = v687;
																											break 'b264;
																										} else {
																											v689 = b15_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v678, v536);
																											v690 = bsl_r(v552, v689, v556);
																											v692 = v690;
																											break 'b264;
																										}
																									}
																									'b289: {
																										if v682 {
																											v694 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v148, v536, v692);
																											v695 = bsl_r(v552, v694, v557);
																											v700 = v695;
																											break 'b289;
																										} else {
																											v697 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v678, v536, v692);
																											v698 = bsl_r(v552, v697, v557);
																											v700 = v698;
																											break 'b289;
																										}
																									}
																									(v702, v703, v704, v705, v706, v707) = (v552, v700, v558, v677, v28, v559);
																									'l302: loop {
																										'b323: {
																											v708 = any(&v702);
																											if v708 {
																												v715 = cne_r(v703, splat(4294967295u32 as u32));
																												v716 = and_r(v702, v715);
																												v717 = any(&v716);
																												if v717 {
																													'b338: {
																														v720 = (l64(v148)[first(&v716)] as u64);
																														v722 = eq64(v148, splat64(v720 as u64));
																														v723 = bic_r(v716, v722);
																														v724 = any(&v723);
																														if v724 {
																															v727 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v716, v148, v703);
																															v728 = bsl_r(v716, v727, v704);
																															v733 = v728;
																															break 'b338;
																														} else {
																															v730 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v716, v720, v703);
																															v731 = bsl_r(v716, v730, v704);
																															v733 = v731;
																															break 'b338;
																														}
																													}
																													v736 = cne_r(and_r(v733, splat(1u32 as u32)), splat(0u32 as u32));
																													v737 = and_r(v716, v736);
																													v738 = bsl_r(v737, splat(if true { u32::MAX } else { 0 }), v705);
																													v739 = orr_r(v706, v737);
																													v740 = bic_r(v716, v739);
																													v741 = bic_r(v740, v440);
																													v742 = any(&v741);
																													if v742 {
																														'b349: {
																															v744 = (l64(v148)[first(&v741)] as u64);
																															v746 = eq64(v148, splat64(v744 as u64));
																															v747 = bic_r(v741, v746);
																															v748 = any(&v747);
																															if v748 {
																																v751 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v741, v148, v703, v692);
																																v752 = bsl_r(v741, v751, v707);
																																v757 = v752;
																																break 'b349;
																															} else {
																																v754 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v741, v744, v703, v692);
																																v755 = bsl_r(v741, v754, v707);
																																v757 = v755;
																																break 'b349;
																															}
																														}
																														v758 = bsl_r(v741, v757, v703);
																														(v702, v703, v704, v705, v706, v707) = (v741, v758, v733, v738, v739, v757);
																														continue 'l302;
																													} else {
																														(v710, v711) = (v738, v733);
																														break 'b323;
																													}
																												} else {
																													(v710, v711) = (v705, v704);
																													break 'b323;
																												}
																											} else {
																												(v710, v711) = (v705, v704);
																												break 'b323;
																											}
																										}
																										v712 = bic_r(v552, v440);
																										(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v712, v710, v555, v692, v700, v711, v707, v560, v561, v562, v563, v564);
																										break 'b202;
																									}
																								} else {
																									if ((v593 == 21u32)) {
																										'b278: {
																											v760 = bsl_r(v552, splat(if false { u32::MAX } else { 0 }), v554);
																											v761 = (l64(v148)[first(&v552)] as u64);
																											v763 = eq64(v148, splat64(v761 as u64));
																											v764 = bic_r(v552, v763);
																											v765 = any(&v764);
																											if v765 {
																												v769 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v148, v536);
																												v770 = bsl_r(v552, v769, v560);
																												v775 = v770;
																												break 'b278;
																											} else {
																												v772 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v761, v536);
																												v773 = bsl_r(v552, v772, v560);
																												v775 = v773;
																												break 'b278;
																											}
																										}
																										'b303: {
																											if v765 {
																												v777 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v148, v536);
																												v778 = bsl_r(v552, v777, v561);
																												v783 = v778;
																												break 'b303;
																											} else {
																												v780 = b19_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v761, v536);
																												v781 = bsl_r(v552, v780, v561);
																												v783 = v781;
																												break 'b303;
																											}
																										}
																										(v785, v786, v787, v788, v789, v790) = (v552, v783, v562, v760, v28, v563);
																										'l313: loop {
																											'b334: {
																												v791 = any(&v785);
																												if v791 {
																													v798 = cne_r(v786, splat(4294967295u32 as u32));
																													v799 = and_r(v785, v798);
																													v800 = any(&v799);
																													if v800 {
																														'b344: {
																															v803 = (l64(v148)[first(&v799)] as u64);
																															v805 = eq64(v148, splat64(v803 as u64));
																															v806 = bic_r(v799, v805);
																															v807 = any(&v806);
																															if v807 {
																																v810 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v799, v148, v786);
																																v811 = bsl_r(v799, v810, v787);
																																v816 = v811;
																																break 'b344;
																															} else {
																																v813 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v799, v803, v786);
																																v814 = bsl_r(v799, v813, v787);
																																v816 = v814;
																																break 'b344;
																															}
																														}
																														v819 = cne_r(and_r(v816, splat(1u32 as u32)), splat(0u32 as u32));
																														v820 = and_r(v799, v819);
																														v821 = bsl_r(v820, splat(if true { u32::MAX } else { 0 }), v788);
																														v822 = orr_r(v789, v820);
																														v823 = bic_r(v799, v822);
																														v824 = bic_r(v823, v440);
																														v825 = any(&v824);
																														if v825 {
																															'b352: {
																																v827 = (l64(v148)[first(&v824)] as u64);
																																v829 = eq64(v148, splat64(v827 as u64));
																																v830 = bic_r(v824, v829);
																																v831 = any(&v830);
																																if v831 {
																																	v834 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v824, v148, v786, v775);
																																	v835 = bsl_r(v824, v834, v790);
																																	v840 = v835;
																																	break 'b352;
																																} else {
																																	v837 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v824, v827, v786, v775);
																																	v838 = bsl_r(v824, v837, v790);
																																	v840 = v838;
																																	break 'b352;
																																}
																															}
																															v841 = bsl_r(v824, v840, v786);
																															(v785, v786, v787, v788, v789, v790) = (v824, v841, v816, v821, v822, v840);
																															continue 'l313;
																														} else {
																															(v793, v794) = (v821, v816);
																															break 'b334;
																														}
																													} else {
																														(v793, v794) = (v788, v787);
																														break 'b334;
																													}
																												} else {
																													(v793, v794) = (v788, v787);
																													break 'b334;
																												}
																											}
																											v795 = bic_r(v552, v440);
																											(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v795, v793, v555, v556, v557, v558, v559, v775, v783, v794, v790, v564);
																											break 'b202;
																										}
																									} else {
																										if ((v593 == 19u32)) {
																											'b292: {
																												v843 = (l64(v148)[first(&v552)] as u64);
																												v845 = eq64(v148, splat64(v843 as u64));
																												v846 = bic_r(v552, v845);
																												v847 = any(&v846);
																												if v847 {
																													v851 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v148, v536);
																													v852 = bsl_r(v552, v851, v564);
																													v857 = v852;
																													break 'b292;
																												} else {
																													v854 = b20_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v552, v843, v536);
																													v855 = bsl_r(v552, v854, v564);
																													v857 = v855;
																													break 'b292;
																												}
																											}
																											v859 = bsl_r(v552, cgt_r(v857, splat(1u32 as u32)), v554);
																											(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v552, v859, v555, v556, v557, v558, v559, v560, v561, v562, v563, v857);
																											break 'b202;
																										} else {
																											v849 = bsl_r(v552, splat(if false { u32::MAX } else { 0 }), v554);
																											(v861, v862, v863, v864) = (v552, splat(0u32 as u32), v849, v28);
																											'l281: loop {
																												'b306: {
																													v865 = any(&v861);
																													if v865 {
																														v871 = lda_u8(add64(v550, splat64(5u64 as u64)), v861);
																														v874 = clt_r(v862, v871);
																														v875 = and_r(v861, v874);
																														v876 = any(&v875);
																														if v876 {
																															v879 = add64(v550, splat64(8u64 as u64));
																															v882 = add64(v879, mul64(cat_w(v862, R([vdupq_n_u32(0); 8])), splat64(2u64 as u64)));
																															v883 = lda_u16(v882, v875);
																															v886 = ceq_r(v883, splat(v594 as u32));
																															v887 = and_r(v875, v886);
																															v888 = bsl_r(v887, splat(if true { u32::MAX } else { 0 }), v863);
																															v889 = orr_r(v864, v887);
																															v890 = bic_r(v875, v889);
																															v891 = bic_r(v890, v440);
																															v892 = lda_u16(v882, v891);
																															v895 = cgt_r(v892, splat(v594 as u32));
																															v896 = and_r(v891, v895);
																															v897 = orr_r(v889, v896);
																															v898 = bic_r(v875, v897);
																															v899 = bic_r(v898, v440);
																															v900 = any(&v899);
																															if v900 {
																																v904 = bsl_r(v899, add_r(v862, splat(1u32 as u32)), v862);
																																(v861, v862, v863, v864) = (v899, v904, v888, v897);
																																continue 'l281;
																															} else {
																																v867 = v888;
																																break 'b306;
																															}
																														} else {
																															v867 = v863;
																															break 'b306;
																														}
																													} else {
																														v867 = v863;
																														break 'b306;
																													}
																												}
																												v868 = bic_r(v552, v440);
																												(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630) = (v868, v867, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564);
																												break 'b202;
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																			v631 = any(&v619);
																			if v631 {
																				v907 = fla(cx.fp as u64 + 35328, 32);
																				v910 = add64(v907, mul64(cat_w(v553, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
																				v912 = R(core::array::from_fn(|r| vshlq_u32(and_r(v620, splat(1)).0[r], vreinterpretq_s32_u32(vandq_u32(v500.0[r], vdupq_n_u32(31))))));
																				v913 = lda_u32(v910, v619);
																				sta_u32(v910, v619, orr_r(v913, v912));
																				(v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608) = (v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630);
																				break 'b193;
																			} else {
																				(v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608) = (v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630);
																				break 'b193;
																			}
																		} else {
																			(v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608) = (v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564);
																			break 'b193;
																		}
																	}
																	v609 = bic_r(v552, v440);
																	v610 = any(&v609);
																	if v610 {
																		v919 = bsl_r(v609, add_r(v553, splat(1u32 as u32)), v553);
																		if v610 {
																			v922 = (words8(v919)[first(&v609)] as u32);
																			if ((v922 < 8u32)) {
																				(v552, v553, v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564) = (v609, v919, v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608);
																				continue 'l151;
																			} else {
																				(v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580) = (v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608);
																				break 'b152;
																			}
																		} else {
																			(v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580) = (v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608);
																			break 'b152;
																		}
																	} else {
																		(v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580) = (v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608);
																		break 'b152;
																	}
																}
															}
														} else {
															(v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580) = (v502, v503, v504, v505, v506, v507, v508, v509, v510, v511, v512);
															break 'b152;
														}
													}
													v581 = bic_r(v532, v440);
													v582 = any(&v581);
													if v582 {
														v929 = bsl_r(v581, add_r(v500, splat(1u32 as u32)), v500);
														(v499, v500, v501, v502, v503, v504, v505, v506, v507, v508, v509, v510, v511, v512) = (v581, v929, v550, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580);
														continue 'l84;
													} else {
														(v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v550, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580);
														break 'b107;
													}
												} else {
													(v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v501, v502, v503, v504, v505, v506, v507, v508, v509, v510, v511, v512);
													break 'b107;
												}
											} else {
												(v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v501, v502, v503, v504, v505, v506, v507, v508, v509, v510, v511, v512);
												break 'b107;
											}
										}
										'b131: {
											v527 = bic_r(v485, v440);
											v528 = any(&v527);
											if v528 {
												if v528 {
													v952 = (words8(v454)[first(&v527)] as u32);
													v957 = (words8(and_r(bsl_r(v527, splat(if ((v952.wrapping_add(0u32) < v61)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v527)] as i32);
													if ((v957 != 0)) {
														(v934, v935) = (v527, splat(0u32 as u32));
														'l153: loop {
															v939 = add_r(add_r(mul_r(add_r(v454, v935), splat(v63 as u32)), v224), v433);
															v942 = add64(splat64(v12 as u64), mul64(cat_w(v939, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v943 = fla(cx.fp as u64 + 35328, 32);
															v947 = lda_u32(add64(v943, mul64(cat_w(v935, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v934);
															{ let i = words8(v939); stj_u32(v934, v947, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v949 = bic_r(v934, v440);
															v950 = any(&v949);
															if v950 {
																v964 = bsl_r(v949, add_r(v935, splat(1u32 as u32)), v935);
																if v950 {
																	'b207: {
																		v967 = (words8(v964)[first(&v949)] as u32);
																		v968 = (v967 < 8u32);
																		if v968 {
																			v971 = (words8(v454)[first(&v949)] as u32);
																			v974 = bsl_r(v949, splat(if ((v971.wrapping_add(v967) < v61)) { u32::MAX } else { 0 }), splat(if v968 { u32::MAX } else { 0 }));
																			v977 = v974;
																			break 'b207;
																		} else {
																			v977 = splat(if v968 { u32::MAX } else { 0 });
																			break 'b207;
																		}
																	}
																	v979 = (words8(and_r(v977, splat(1)))[first(&v949)] as i32);
																	if ((v979 != 0)) {
																		(v934, v935) = (v949, v964);
																		continue 'l153;
																	} else {
																		break 'b131;
																	}
																} else {
																	break 'b131;
																}
															} else {
																break 'b131;
															}
														}
													} else {
														break 'b131;
													}
												} else {
													break 'b131;
												}
											} else {
												break 'b131;
											}
										}
										v473 = any(&v485);
										if v473 {
											v985 = bsl_r(v485, add_r(v454, splat(8u32 as u32)), v454);
											if v473 {
												v988 = (words8(v985)[first(&v485)] as u32);
												if ((v988 < v61)) {
													(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465) = (v485, v515, v985, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526);
													continue 'l59;
												} else {
													return;
												}
											} else {
												return;
											}
										} else {
											return;
										}
									}
								}
							} else {
								return;
							}
						} else {
							return;
						}
					} else {
						return;
					}
				} else {
					return;
				}
			} else {
				v1556 = (((v95 as u64)) as *const u64).read_unaligned();
				v1557 = (((v152 as u64)) as *const u64).read_unaligned();
				v1559 = (((v1557.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v1561 = v1556.wrapping_sub(((v1559 as u64)));
				v1562 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, v142, 136);
				{ let i = words8(iota(0)); stjf_u64(add64(splat64(v1561 as u64), cat_w(v1562, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v1566 = fla(cx.fp as u64 + 44552, 152);
				v1568 = (((v95.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				{ let i = words8(iota(0)); stjf_u64(splat64(v1568 as u64), |j| (((cx.fp as u64 + 44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64 + 44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v142, 136), &v9, 136);
				v1572 = fla(cx.fp as u64 + 49664, 152);
				cpyb((cx.fp as u64 + 49664), (cx.fp as u64 + 44544), &v9, 152);
				v1574 = fla(cx.fp as u64 + 29184, 152);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 49664), &v9, 152);
				cpyb((cx.fp as u64 + 24320), (cx.fp as u64 + 29184), &v9, 152);
				v1578 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, v142, 136);
				v1579 = R(core::array::from_fn(|r| vshlq_u32(v1578.0[r], vdupq_n_s32(-5))));
				v1581 = add_r(v1579, mul_r(splat(2u32 as u32), v142));
				v1583 = clt_r(v94, v1581);
				v1584 = bic_r(v9, v1583);
				v1585 = any(&v1584);
				if v1585 {
					v994 = sub_r(v94, v1581);
					v996 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v1584, v142), 136);
					v997 = mul_r(v994, splat(32u32 as u32));
					v999 = cge_r(v997, v996);
					v1000 = and_r(v1584, v999);
					v1001 = orr_r(v1583, v1000);
					v1002 = bic_r(v1584, v1001);
					v1003 = any(&v1002);
					if v1003 {
						v1006 = sub_r(v996, v997);
						v1008 = clt_r(splat(32u32 as u32), v1006);
						v1009 = bic_r(v1002, v1008);
						v1010 = bsl_r(v1009, v1006, splat(32u32 as u32));
						if v1003 {
							if ((0u32 < v61)) {
								(v1013, v1014, v1015, v1016, v1017, v1018, v1019, v1020, v1021, v1022, v1023, v1024, v1025, v1026) = (v1002, splat64(v32 as u64), splat(0u32 as u32), splat(if v57 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32));
								'l40: loop {
									'b51: {
										v1027 = any(&v1013);
										if v1027 {
											(v1036, v1037) = (v1013, splat(0u32 as u32));
											'l50: loop {
												v1038 = fla(cx.fp as u64 + 35328, 32);
												sta_u32(add64(v1038, mul64(cat_w(v1037, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v1036, splat(0u32 as u32));
												v1043 = bic_r(v1036, v1001);
												v1044 = any(&v1043);
												if v1044 {
													v1051 = bsl_r(v1043, add_r(v1037, splat(1u32 as u32)), v1037);
													if v1044 {
														v1054 = (words8(v1051)[first(&v1043)] as u32);
														if ((v1054 < 8u32)) {
															(v1036, v1037) = (v1043, v1051);
															continue 'l50;
														} else {
															break 'b51;
														}
													} else {
														break 'b51;
													}
												} else {
													break 'b51;
												}
											}
										} else {
											break 'b51;
										}
									}
									v1046 = bic_r(v1013, v1001);
									(v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071, v1072, v1073) = (v1046, splat(0u32 as u32), v1014, v1016, v1017, v1018, v1019, v1020, v1021, v1022, v1023, v1024, v1025, v1026);
									'l58: loop {
										'b73: {
											v1074 = any(&v1060);
											if v1074 {
												v1092 = clt_r(v1061, v1010);
												v1093 = and_r(v1060, v1092);
												v1094 = any(&v1093);
												if v1094 {
													'b87: {
														v1097 = add_r(v997, v1061);
														v1098 = (l64(v148)[first(&v1093)] as u64);
														v1100 = eq64(v148, splat64(v1098 as u64));
														v1101 = bic_r(v1093, v1100);
														v1102 = any(&v1101);
														if v1102 {
															v1105 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1093, v148, v1097);
															v1106 = bsl_w(v1093, v1105, v1062);
															v1111 = v1106;
															break 'b87;
														} else {
															v1108 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1093, v1098, v1097);
															v1109 = bsl_w(v1093, v1108, v1062);
															v1111 = v1109;
															break 'b87;
														}
													}
													'b110: {
														if v1094 {
															(v1113, v1114, v1115, v1116, v1117, v1118, v1119, v1120, v1121, v1122, v1123, v1124, v1125) = (v1093, splat(0u32 as u32), v1063, v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071, v1072, v1073);
															'l109: loop {
																v1126 = (words8(v1015)[first(&v1113)] as u32);
																v1127 = (words8(v1114)[first(&v1113)] as u32);
																v1128 = v1126.wrapping_add(v1127);
																if ((v1128 >= v61)) {
																	(v1131, v1132, v1133, v1134, v1135, v1136, v1137, v1138, v1139, v1140, v1141) = (v1115, v1116, v1117, v1118, v1119, v1120, v1121, v1122, v1123, v1124, v1125);
																	break 'b110;
																} else {
																	'b148: {
																		v1148 = any(&v1113);
																		if v1148 {
																			'b157: {
																				v1153 = (((v11.wrapping_add((((v1128 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v1154 = (v1153 & 255u32);
																				v1155 = v1153.wrapping_shr(8u32 as u32);
																				if ((v1154 == 1u32)) {
																					v1173 = lda_u16(v1111, v1113);
																					v1176 = bsl_r(v1113, ceq_r(v1173, splat(v1155 as u32)), v1115);
																					(v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191) = (v1113, v1176, v1116, v1117, v1118, v1119, v1120, v1121, v1122, v1123, v1124, v1125);
																					break 'b157;
																				} else {
																					if ((v1154 == 2u32)) {
																						v1195 = lda_u16(add64(v1111, splat64(2u64 as u64)), v1113);
																						v1198 = bsl_r(v1113, ceq_r(v1195, splat(v1155 as u32)), v1115);
																						(v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191) = (v1113, v1198, v1116, v1117, v1118, v1119, v1120, v1121, v1122, v1123, v1124, v1125);
																						break 'b157;
																					} else {
																						if ((v1154 == 3u32)) {
																							v1202 = (v1155 & 255u32);
																							v1203 = v1155.wrapping_shr(8u32 as u32);
																							v1204 = add64(v1111, splat64(4u64 as u64));
																							v1205 = lda_u8(v1204, v1113);
																							v1208 = ceq_r(and_r(v1205, splat(v1202 as u32)), splat(v1202 as u32));
																							v1209 = v1208;
																							v1210 = and_r(v1113, v1209);
																							v1211 = lda_u8(v1204, v1210);
																							v1216 = bsl_r(v1113, and_r(v1208, ceq_r(and_r(v1211, splat(v1203 as u32)), splat(0u32 as u32))), v1115);
																							(v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191) = (v1113, v1216, v1116, v1117, v1118, v1119, v1120, v1121, v1122, v1123, v1124, v1125);
																							break 'b157;
																						} else {
																							if ((v1154 == 18u32)) {
																								'b209: {
																									v1220 = (l64(v148)[first(&v1113)] as u64);
																									v1222 = eq64(v148, splat64(v1220 as u64));
																									v1223 = bic_r(v1113, v1222);
																									v1224 = any(&v1223);
																									if v1224 {
																										v1228 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1113, v148, v1097);
																										v1229 = bsl_r(v1113, v1228, v1116);
																										v1234 = v1229;
																										break 'b209;
																									} else {
																										v1231 = b14_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1113, v1220, v1097);
																										v1232 = bsl_r(v1113, v1231, v1116);
																										v1234 = v1232;
																										break 'b209;
																									}
																								}
																								v1236 = bsl_r(v1113, cne_r(v1234, splat(4294967295u32 as u32)), v1115);
																								(v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191) = (v1113, v1236, v1234, v1117, v1118, v1119, v1120, v1121, v1122, v1123, v1124, v1125);
																								break 'b157;
																							} else {
																								if ((v1154 == 22u32)) {
																									'b224: {
																										v1238 = bsl_r(v1113, splat(if false { u32::MAX } else { 0 }), v1115);
																										v1239 = (l64(v148)[first(&v1113)] as u64);
																										v1241 = eq64(v148, splat64(v1239 as u64));
																										v1242 = bic_r(v1113, v1241);
																										v1243 = any(&v1242);
																										if v1243 {
																											v1247 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1113, v148, v1097);
																											v1248 = bsl_r(v1113, v1247, v1117);
																											v1253 = v1248;
																											break 'b224;
																										} else {
																											v1250 = b15_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1113, v1239, v1097);
																											v1251 = bsl_r(v1113, v1250, v1117);
																											v1253 = v1251;
																											break 'b224;
																										}
																									}
																									'b247: {
																										if v1243 {
																											v1255 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1113, v148, v1097, v1253);
																											v1256 = bsl_r(v1113, v1255, v1118);
																											v1261 = v1256;
																											break 'b247;
																										} else {
																											v1258 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1113, v1239, v1097, v1253);
																											v1259 = bsl_r(v1113, v1258, v1118);
																											v1261 = v1259;
																											break 'b247;
																										}
																									}
																									(v1263, v1264, v1265, v1266, v1267, v1268) = (v1113, v1261, v1119, v1238, v28, v1120);
																									'l259: loop {
																										'b286: {
																											v1269 = any(&v1263);
																											if v1269 {
																												v1276 = cne_r(v1264, splat(4294967295u32 as u32));
																												v1277 = and_r(v1263, v1276);
																												v1278 = any(&v1277);
																												if v1278 {
																													'b308: {
																														v1281 = (l64(v148)[first(&v1277)] as u64);
																														v1283 = eq64(v148, splat64(v1281 as u64));
																														v1284 = bic_r(v1277, v1283);
																														v1285 = any(&v1284);
																														if v1285 {
																															v1288 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1277, v148, v1264);
																															v1289 = bsl_r(v1277, v1288, v1265);
																															v1294 = v1289;
																															break 'b308;
																														} else {
																															v1291 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1277, v1281, v1264);
																															v1292 = bsl_r(v1277, v1291, v1265);
																															v1294 = v1292;
																															break 'b308;
																														}
																													}
																													v1297 = cne_r(and_r(v1294, splat(1u32 as u32)), splat(0u32 as u32));
																													v1298 = and_r(v1277, v1297);
																													v1299 = bsl_r(v1298, splat(if true { u32::MAX } else { 0 }), v1266);
																													v1300 = orr_r(v1267, v1298);
																													v1301 = bic_r(v1277, v1300);
																													v1302 = bic_r(v1301, v1001);
																													v1303 = any(&v1302);
																													if v1303 {
																														'b335: {
																															v1305 = (l64(v148)[first(&v1302)] as u64);
																															v1307 = eq64(v148, splat64(v1305 as u64));
																															v1308 = bic_r(v1302, v1307);
																															v1309 = any(&v1308);
																															if v1309 {
																																v1312 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1302, v148, v1264, v1253);
																																v1313 = bsl_r(v1302, v1312, v1268);
																																v1318 = v1313;
																																break 'b335;
																															} else {
																																v1315 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1302, v1305, v1264, v1253);
																																v1316 = bsl_r(v1302, v1315, v1268);
																																v1318 = v1316;
																																break 'b335;
																															}
																														}
																														v1319 = bsl_r(v1302, v1318, v1264);
																														(v1263, v1264, v1265, v1266, v1267, v1268) = (v1302, v1319, v1294, v1299, v1300, v1318);
																														continue 'l259;
																													} else {
																														(v1271, v1272) = (v1299, v1294);
																														break 'b286;
																													}
																												} else {
																													(v1271, v1272) = (v1266, v1265);
																													break 'b286;
																												}
																											} else {
																												(v1271, v1272) = (v1266, v1265);
																												break 'b286;
																											}
																										}
																										v1273 = bic_r(v1113, v1001);
																										(v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191) = (v1273, v1271, v1116, v1253, v1261, v1272, v1268, v1121, v1122, v1123, v1124, v1125);
																										break 'b157;
																									}
																								} else {
																									if ((v1154 == 21u32)) {
																										'b237: {
																											v1321 = bsl_r(v1113, splat(if false { u32::MAX } else { 0 }), v1115);
																											v1322 = (l64(v148)[first(&v1113)] as u64);
																											v1324 = eq64(v148, splat64(v1322 as u64));
																											v1325 = bic_r(v1113, v1324);
																											v1326 = any(&v1325);
																											if v1326 {
																												v1330 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1113, v148, v1097);
																												v1331 = bsl_r(v1113, v1330, v1121);
																												v1336 = v1331;
																												break 'b237;
																											} else {
																												v1333 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1113, v1322, v1097);
																												v1334 = bsl_r(v1113, v1333, v1121);
																												v1336 = v1334;
																												break 'b237;
																											}
																										}
																										'b260: {
																											if v1326 {
																												v1338 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1113, v148, v1097);
																												v1339 = bsl_r(v1113, v1338, v1122);
																												v1344 = v1339;
																												break 'b260;
																											} else {
																												v1341 = b19_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1113, v1322, v1097);
																												v1342 = bsl_r(v1113, v1341, v1122);
																												v1344 = v1342;
																												break 'b260;
																											}
																										}
																										(v1346, v1347, v1348, v1349, v1350, v1351) = (v1113, v1344, v1123, v1321, v28, v1124);
																										'l273: loop {
																											'b301: {
																												v1352 = any(&v1346);
																												if v1352 {
																													v1359 = cne_r(v1347, splat(4294967295u32 as u32));
																													v1360 = and_r(v1346, v1359);
																													v1361 = any(&v1360);
																													if v1361 {
																														'b320: {
																															v1364 = (l64(v148)[first(&v1360)] as u64);
																															v1366 = eq64(v148, splat64(v1364 as u64));
																															v1367 = bic_r(v1360, v1366);
																															v1368 = any(&v1367);
																															if v1368 {
																																v1371 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1360, v148, v1347);
																																v1372 = bsl_r(v1360, v1371, v1348);
																																v1377 = v1372;
																																break 'b320;
																															} else {
																																v1374 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1360, v1364, v1347);
																																v1375 = bsl_r(v1360, v1374, v1348);
																																v1377 = v1375;
																																break 'b320;
																															}
																														}
																														v1380 = cne_r(and_r(v1377, splat(1u32 as u32)), splat(0u32 as u32));
																														v1381 = and_r(v1360, v1380);
																														v1382 = bsl_r(v1381, splat(if true { u32::MAX } else { 0 }), v1349);
																														v1383 = orr_r(v1350, v1381);
																														v1384 = bic_r(v1360, v1383);
																														v1385 = bic_r(v1384, v1001);
																														v1386 = any(&v1385);
																														if v1386 {
																															'b341: {
																																v1388 = (l64(v148)[first(&v1385)] as u64);
																																v1390 = eq64(v148, splat64(v1388 as u64));
																																v1391 = bic_r(v1385, v1390);
																																v1392 = any(&v1391);
																																if v1392 {
																																	v1395 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1385, v148, v1347, v1336);
																																	v1396 = bsl_r(v1385, v1395, v1351);
																																	v1401 = v1396;
																																	break 'b341;
																																} else {
																																	v1398 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1385, v1388, v1347, v1336);
																																	v1399 = bsl_r(v1385, v1398, v1351);
																																	v1401 = v1399;
																																	break 'b341;
																																}
																															}
																															v1402 = bsl_r(v1385, v1401, v1347);
																															(v1346, v1347, v1348, v1349, v1350, v1351) = (v1385, v1402, v1377, v1382, v1383, v1401);
																															continue 'l273;
																														} else {
																															(v1354, v1355) = (v1382, v1377);
																															break 'b301;
																														}
																													} else {
																														(v1354, v1355) = (v1349, v1348);
																														break 'b301;
																													}
																												} else {
																													(v1354, v1355) = (v1349, v1348);
																													break 'b301;
																												}
																											}
																											v1356 = bic_r(v1113, v1001);
																											(v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191) = (v1356, v1354, v1116, v1117, v1118, v1119, v1120, v1336, v1344, v1355, v1351, v1125);
																											break 'b157;
																										}
																									} else {
																										if ((v1154 == 19u32)) {
																											'b250: {
																												v1404 = (l64(v148)[first(&v1113)] as u64);
																												v1406 = eq64(v148, splat64(v1404 as u64));
																												v1407 = bic_r(v1113, v1406);
																												v1408 = any(&v1407);
																												if v1408 {
																													v1412 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1113, v148, v1097);
																													v1413 = bsl_r(v1113, v1412, v1125);
																													v1418 = v1413;
																													break 'b250;
																												} else {
																													v1415 = b20_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1113, v1404, v1097);
																													v1416 = bsl_r(v1113, v1415, v1125);
																													v1418 = v1416;
																													break 'b250;
																												}
																											}
																											v1420 = bsl_r(v1113, cgt_r(v1418, splat(1u32 as u32)), v1115);
																											(v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191) = (v1113, v1420, v1116, v1117, v1118, v1119, v1120, v1121, v1122, v1123, v1124, v1418);
																											break 'b157;
																										} else {
																											v1410 = bsl_r(v1113, splat(if false { u32::MAX } else { 0 }), v1115);
																											(v1422, v1423, v1424, v1425) = (v1113, splat(0u32 as u32), v1410, v28);
																											'l240: loop {
																												'b263: {
																													v1426 = any(&v1422);
																													if v1426 {
																														v1432 = lda_u8(add64(v1111, splat64(5u64 as u64)), v1422);
																														v1435 = clt_r(v1423, v1432);
																														v1436 = and_r(v1422, v1435);
																														v1437 = any(&v1436);
																														if v1437 {
																															v1440 = add64(v1111, splat64(8u64 as u64));
																															v1443 = add64(v1440, mul64(cat_w(v1423, R([vdupq_n_u32(0); 8])), splat64(2u64 as u64)));
																															v1444 = lda_u16(v1443, v1436);
																															v1447 = ceq_r(v1444, splat(v1155 as u32));
																															v1448 = and_r(v1436, v1447);
																															v1449 = bsl_r(v1448, splat(if true { u32::MAX } else { 0 }), v1424);
																															v1450 = orr_r(v1425, v1448);
																															v1451 = bic_r(v1436, v1450);
																															v1452 = bic_r(v1451, v1001);
																															v1453 = lda_u16(v1443, v1452);
																															v1456 = cgt_r(v1453, splat(v1155 as u32));
																															v1457 = and_r(v1452, v1456);
																															v1458 = orr_r(v1450, v1457);
																															v1459 = bic_r(v1436, v1458);
																															v1460 = bic_r(v1459, v1001);
																															v1461 = any(&v1460);
																															if v1461 {
																																v1465 = bsl_r(v1460, add_r(v1423, splat(1u32 as u32)), v1423);
																																(v1422, v1423, v1424, v1425) = (v1460, v1465, v1449, v1458);
																																continue 'l240;
																															} else {
																																v1428 = v1449;
																																break 'b263;
																															}
																														} else {
																															v1428 = v1424;
																															break 'b263;
																														}
																													} else {
																														v1428 = v1424;
																														break 'b263;
																													}
																												}
																												v1429 = bic_r(v1113, v1001);
																												(v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191) = (v1429, v1428, v1116, v1117, v1118, v1119, v1120, v1121, v1122, v1123, v1124, v1125);
																												break 'b157;
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																			v1192 = any(&v1180);
																			if v1192 {
																				v1468 = fla(cx.fp as u64 + 35328, 32);
																				v1471 = add64(v1468, mul64(cat_w(v1114, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
																				v1473 = R(core::array::from_fn(|r| vshlq_u32(and_r(v1181, splat(1)).0[r], vreinterpretq_s32_u32(vandq_u32(v1061.0[r], vdupq_n_u32(31))))));
																				v1474 = lda_u32(v1471, v1180);
																				sta_u32(v1471, v1180, orr_r(v1474, v1473));
																				(v1159, v1160, v1161, v1162, v1163, v1164, v1165, v1166, v1167, v1168, v1169) = (v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191);
																				break 'b148;
																			} else {
																				(v1159, v1160, v1161, v1162, v1163, v1164, v1165, v1166, v1167, v1168, v1169) = (v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191);
																				break 'b148;
																			}
																		} else {
																			(v1159, v1160, v1161, v1162, v1163, v1164, v1165, v1166, v1167, v1168, v1169) = (v1115, v1116, v1117, v1118, v1119, v1120, v1121, v1122, v1123, v1124, v1125);
																			break 'b148;
																		}
																	}
																	v1170 = bic_r(v1113, v1001);
																	v1171 = any(&v1170);
																	if v1171 {
																		v1480 = bsl_r(v1170, add_r(v1114, splat(1u32 as u32)), v1114);
																		if v1171 {
																			v1483 = (words8(v1480)[first(&v1170)] as u32);
																			if ((v1483 < 8u32)) {
																				(v1113, v1114, v1115, v1116, v1117, v1118, v1119, v1120, v1121, v1122, v1123, v1124, v1125) = (v1170, v1480, v1159, v1160, v1161, v1162, v1163, v1164, v1165, v1166, v1167, v1168, v1169);
																				continue 'l109;
																			} else {
																				(v1131, v1132, v1133, v1134, v1135, v1136, v1137, v1138, v1139, v1140, v1141) = (v1159, v1160, v1161, v1162, v1163, v1164, v1165, v1166, v1167, v1168, v1169);
																				break 'b110;
																			}
																		} else {
																			(v1131, v1132, v1133, v1134, v1135, v1136, v1137, v1138, v1139, v1140, v1141) = (v1159, v1160, v1161, v1162, v1163, v1164, v1165, v1166, v1167, v1168, v1169);
																			break 'b110;
																		}
																	} else {
																		(v1131, v1132, v1133, v1134, v1135, v1136, v1137, v1138, v1139, v1140, v1141) = (v1159, v1160, v1161, v1162, v1163, v1164, v1165, v1166, v1167, v1168, v1169);
																		break 'b110;
																	}
																}
															}
														} else {
															(v1131, v1132, v1133, v1134, v1135, v1136, v1137, v1138, v1139, v1140, v1141) = (v1063, v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071, v1072, v1073);
															break 'b110;
														}
													}
													v1142 = bic_r(v1093, v1001);
													v1143 = any(&v1142);
													if v1143 {
														v1490 = bsl_r(v1142, add_r(v1061, splat(1u32 as u32)), v1061);
														(v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071, v1072, v1073) = (v1142, v1490, v1111, v1131, v1132, v1133, v1134, v1135, v1136, v1137, v1138, v1139, v1140, v1141);
														continue 'l58;
													} else {
														(v1076, v1077, v1078, v1079, v1080, v1081, v1082, v1083, v1084, v1085, v1086, v1087) = (v1111, v1131, v1132, v1133, v1134, v1135, v1136, v1137, v1138, v1139, v1140, v1141);
														break 'b73;
													}
												} else {
													(v1076, v1077, v1078, v1079, v1080, v1081, v1082, v1083, v1084, v1085, v1086, v1087) = (v1062, v1063, v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071, v1072, v1073);
													break 'b73;
												}
											} else {
												(v1076, v1077, v1078, v1079, v1080, v1081, v1082, v1083, v1084, v1085, v1086, v1087) = (v1062, v1063, v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071, v1072, v1073);
												break 'b73;
											}
										}
										'b90: {
											v1088 = bic_r(v1046, v1001);
											v1089 = any(&v1088);
											if v1089 {
												if v1089 {
													v1513 = (words8(v1015)[first(&v1088)] as u32);
													v1518 = (words8(and_r(bsl_r(v1088, splat(if ((v1513.wrapping_add(0u32) < v61)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v1088)] as i32);
													if ((v1518 != 0)) {
														(v1495, v1496) = (v1088, splat(0u32 as u32));
														'l111: loop {
															v1500 = add_r(add_r(mul_r(add_r(v1015, v1496), splat(v63 as u32)), v1581), v994);
															v1503 = add64(splat64(v12 as u64), mul64(cat_w(v1500, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v1504 = fla(cx.fp as u64 + 35328, 32);
															v1508 = lda_u32(add64(v1504, mul64(cat_w(v1496, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v1495);
															{ let i = words8(v1500); stj_u32(v1495, v1508, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v1510 = bic_r(v1495, v1001);
															v1511 = any(&v1510);
															if v1511 {
																v1525 = bsl_r(v1510, add_r(v1496, splat(1u32 as u32)), v1496);
																if v1511 {
																	'b162: {
																		v1528 = (words8(v1525)[first(&v1510)] as u32);
																		v1529 = (v1528 < 8u32);
																		if v1529 {
																			v1532 = (words8(v1015)[first(&v1510)] as u32);
																			v1535 = bsl_r(v1510, splat(if ((v1532.wrapping_add(v1528) < v61)) { u32::MAX } else { 0 }), splat(if v1529 { u32::MAX } else { 0 }));
																			v1538 = v1535;
																			break 'b162;
																		} else {
																			v1538 = splat(if v1529 { u32::MAX } else { 0 });
																			break 'b162;
																		}
																	}
																	v1540 = (words8(and_r(v1538, splat(1)))[first(&v1510)] as i32);
																	if ((v1540 != 0)) {
																		(v1495, v1496) = (v1510, v1525);
																		continue 'l111;
																	} else {
																		break 'b90;
																	}
																} else {
																	break 'b90;
																}
															} else {
																break 'b90;
															}
														}
													} else {
														break 'b90;
													}
												} else {
													break 'b90;
												}
											} else {
												break 'b90;
											}
										}
										v1034 = any(&v1046);
										if v1034 {
											v1546 = bsl_r(v1046, add_r(v1015, splat(8u32 as u32)), v1015);
											if v1034 {
												v1549 = (words8(v1546)[first(&v1046)] as u32);
												if ((v1549 < v61)) {
													(v1013, v1014, v1015, v1016, v1017, v1018, v1019, v1020, v1021, v1022, v1023, v1024, v1025, v1026) = (v1046, v1076, v1546, v1077, v1078, v1079, v1080, v1081, v1082, v1083, v1084, v1085, v1086, v1087);
													continue 'l40;
												} else {
													return;
												}
											} else {
												return;
											}
										} else {
											return;
										}
									}
								}
							} else {
								return;
							}
						} else {
							return;
						}
					} else {
						return;
					}
				} else {
					return;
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
pub unsafe fn label_leaves_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	let need = n.div_ceil(32) as usize * 0 + 75776;
	let frames: *mut u8 = SCRATCH.with(|s| {
		let mut s = s.borrow_mut();
		s.reserve(need);
		s.as_mut_ptr()
	});
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		for lane in 0..32 { core::ptr::copy_nonoverlapping(*argv.add(0), fp.add(0 + lane * 8), 8); } 
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_label_leaves_f(cx);
		} else {
			b0_label_leaves_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}
