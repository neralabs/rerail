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
	let mut v16: R<16>;
	let mut v18: R<16>;
	let mut v19: R<16>;
	let mut v20: R<16>;
	let mut v21: R<16>;
	let mut v22: u64;
	let mut v24: R<8>;
	let mut v25: R<8>;
	let mut v26: u64;
	let mut v27: R<8>;
	let mut v28: bool;
	let mut v30: R<8>;
	let mut v31: u64;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v35: u64;
	let mut v37: R<8>;
	let mut v38: R<8>;
	let mut v39: R<8>;
	let mut v40: bool;
	let mut v90: R<8>;
	let mut v91: R<16>;
	let mut v43: R<16>;
	let mut v47: R<16>;
	let mut v45: R<16>;
	let mut v92: bool;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v53: R<16>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v56: bool;
	let mut v100: u64;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: bool;
	let mut v59: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v64: R<16>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: bool;
	let mut v108: R<8>;
	let mut v110: R<8>;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v113: bool;
	let mut v94: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: bool;
	let mut v70: R<8>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: R<16>;
	let mut v76: R<16>;
	let mut v77: R<8>;
	let mut v78: R<8>;
	let mut v80: R<8>;
	let mut v81: R<8>;
	let mut v82: R<16>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v87: R<16>;
	let mut v116: R<8>;
	let mut v117: u64;
	let mut v119: R<8>;
	let mut v120: R<8>;
	let mut v121: u64;
	let mut v123: R<8>;
	let mut v124: R<8>;
	let mut v125: R<8>;
	let mut v126: bool;
	let mut v129: R<16>;
	let mut v178: u64;
	let mut v180: R<8>;
	let mut v181: R<8>;
	let mut v182: u64;
	let mut v184: R<8>;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v187: bool;
	let mut v190: R<8>;
	let mut v132: R<16>;
	let mut v136: R<16>;
	let mut v134: R<16>;
	let mut v130: R<16>;
	let mut v192: R<16>;
	let mut v196: R<16>;
	let mut v194: R<16>;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v142: R<16>;
	let mut v143: R<8>;
	let mut v144: R<8>;
	let mut v145: bool;
	let mut v198: R<16>;
	let mut v201: R<8>;
	let mut v202: R<8>;
	let mut v203: bool;
	let mut v148: R<8>;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: R<16>;
	let mut v154: R<8>;
	let mut v155: R<8>;
	let mut v156: bool;
	let mut v206: R<8>;
	let mut v208: R<8>;
	let mut v209: R<8>;
	let mut v211: R<8>;
	let mut v214: R<8>;
	let mut v159: R<8>;
	let mut v162: R<8>;
	let mut v163: R<8>;
	let mut v164: R<16>;
	let mut v165: R<16>;
	let mut v166: R<8>;
	let mut v167: R<8>;
	let mut v169: R<8>;
	let mut v170: R<8>;
	let mut v171: R<16>;
	let mut v172: R<8>;
	let mut v173: R<8>;
	let mut v175: R<16>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v222: bool;
	let mut v231: R<8>;
	let mut v227: u64;
	let mut v229: R<8>;
	let mut v233: R<8>;
	let mut v234: R<8>;
	let mut v235: R<8>;
	let mut v237: R<8>;
	let mut v238: R<8>;
	let mut v239: R<8>;
	let mut v241: R<16>;
	let mut v245: R<16>;
	let mut v243: R<16>;
	let mut v247: R<16>;
	let mut v250: R<8>;
	let mut v251: R<8>;
	let mut v252: bool;
	let mut v255: R<8>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v260: R<8>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: R<8>;
	let mut v267: R<8>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v278: R<8>;
	let mut v274: u64;
	let mut v276: R<8>;
	let mut v280: R<8>;
	let mut v281: R<8>;
	let mut v282: R<8>;
	let mut v284: R<8>;
	let mut v285: R<8>;
	let mut v286: R<8>;
	let mut v288: R<8>;
	let mut v289: R<8>;
	let mut v291: R<8>;
	'b5: {
		v6 = k;
		v16 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v6, 152);
		v18 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v19 = add64(v16, splat64(16u64 as u64));
		v20 = fla(cx.fp as u64 + 8, 152);
		v21 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v22 = (((cx.fp as u64 + 8).wrapping_add(first(&v6) as u64 * 152)) as *const u64).read_unaligned();
		v24 = ceq_r(a1, splat(0u32 as u32));
		v25 = and_r(v6, v24);
		v26 = (4294967295u32 as u64);
		v27 = bic_r(v6, v25);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = sub_r(a1, splat(1u32 as u32));
				v31 = (((cx.fp as u64 + 0).wrapping_add(first(&v27) as u64 * 152)) as *const u64).read_unaligned();
				v33 = eq64(v18, splat64(v31 as u64));
				v34 = bic_r(v27, v33);
				v35 = (l64(v19)[first(&v27)] as u64);
				v37 = eq64(v19, splat64(v35 as u64));
				v38 = bic_r(v27, v37);
				v39 = orr_r(v34, v38);
				v40 = any(&v39);
				if v40 {
					v43 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v27, v18, v19, v22, 0u32, v30);
					v47 = v43;
					break 'b6;
				} else {
					v45 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v27, v31, v35, v22, 0u32, v30);
					v47 = v45;
					break 'b6;
				}
			}
			v50 = eq64(and_r(v47, splat64(1u64 as u64)), splat64(0u64 as u64));
			v51 = and_r(v27, v50);
			v53 = bsl_w(v51, cat_w(v30, R([vdupq_n_u32(0); 8])), splat64(v26 as u64));
			v54 = orr_r(v25, v51);
			v55 = bic_r(v27, v54);
			v56 = any(&v55);
			if v56 {
				v59 = lo::<8, 16>(shr64(v47, (2u64 as u32) % 64));
				v62 = cge_r(sub_r(v59, splat(1u32 as u32)), a1);
				v63 = and_r(v55, v62);
				v64 = bsl_w(v63, splat64(v26 as u64), v53);
				v65 = orr_r(v54, v63);
				v66 = bic_r(v55, v65);
				v67 = any(&v66);
				if v67 {
					v70 = sub_r(a1, v59);
					v73 = ne64(and_r(v47, splat64(2u64 as u64)), splat64(0u64 as u64));
					v74 = and_r(v66, v73);
					v75 = cat_w(v70, R([vdupq_n_u32(0); 8]));
					v76 = bsl_w(v74, v75, v64);
					v77 = orr_r(v65, v74);
					v78 = bic_r(v66, v77);
					v80 = ceq_r(v70, splat(0u32 as u32));
					v81 = and_r(v78, v80);
					v82 = bsl_w(v81, splat64(v26 as u64), v76);
					v83 = orr_r(v77, v81);
					v84 = bic_r(v78, v83);
					v87 = bsl_w(v84, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v75), v82);
					(v90, v91) = (v6, v87);
					break 'b5;
				} else {
					(v90, v91) = (v6, v64);
					break 'b5;
				}
			} else {
				(v90, v91) = (v6, v53);
				break 'b5;
			}
		} else {
			(v90, v91) = (v6, splat64(v26 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b13: {
			v92 = any(&v90);
			if v92 {
				v100 = 1u64.wrapping_shl(32u64 as u32);
				v103 = ne64(and_r(v91, splat64(v100 as u64)), splat64(0u64 as u64));
				v104 = and_r(v90, v103);
				v105 = any(&v104);
				if v105 {
					'b22: {
						v108 = lo::<8, 16>(v91);
						v110 = ceq_r(v108, splat(0u32 as u32));
						v111 = and_r(v104, v110);
						v112 = bic_r(v104, v111);
						v113 = any(&v112);
						if v113 {
							'b26: {
								v116 = sub_r(v108, splat(1u32 as u32));
								v117 = (((cx.fp as u64 + 0).wrapping_add(first(&v112) as u64 * 152)) as *const u64).read_unaligned();
								v119 = eq64(v18, splat64(v117 as u64));
								v120 = bic_r(v112, v119);
								v121 = (l64(v19)[first(&v112)] as u64);
								v123 = eq64(v19, splat64(v121 as u64));
								v124 = bic_r(v112, v123);
								v125 = orr_r(v120, v124);
								v126 = any(&v125);
								if v126 {
									v132 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v112, v18, v19, v22, 0u32, v116);
									v136 = v132;
									break 'b26;
								} else {
									v134 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v112, v117, v121, v22, 0u32, v116);
									v136 = v134;
									break 'b26;
								}
							}
							v139 = eq64(and_r(v136, splat64(1u64 as u64)), splat64(0u64 as u64));
							v140 = and_r(v112, v139);
							v142 = bsl_w(v140, cat_w(v116, R([vdupq_n_u32(0); 8])), splat64(v26 as u64));
							v143 = orr_r(v111, v140);
							v144 = bic_r(v112, v143);
							v145 = any(&v144);
							if v145 {
								v148 = lo::<8, 16>(shr64(v136, (2u64 as u32) % 64));
								v151 = cge_r(sub_r(v148, splat(1u32 as u32)), v108);
								v152 = and_r(v144, v151);
								v153 = bsl_w(v152, splat64(v26 as u64), v142);
								v154 = orr_r(v143, v152);
								v155 = bic_r(v144, v154);
								v156 = any(&v155);
								if v156 {
									v159 = sub_r(v108, v148);
									v162 = ne64(and_r(v136, splat64(2u64 as u64)), splat64(0u64 as u64));
									v163 = and_r(v155, v162);
									v164 = cat_w(v159, R([vdupq_n_u32(0); 8]));
									v165 = bsl_w(v163, v164, v153);
									v166 = orr_r(v154, v163);
									v167 = bic_r(v155, v166);
									v169 = ceq_r(v159, splat(0u32 as u32));
									v170 = and_r(v167, v169);
									v171 = bsl_w(v170, splat64(v26 as u64), v165);
									v172 = orr_r(v166, v170);
									v173 = bic_r(v167, v172);
									v175 = bsl_w(v173, orr_r(splat64(v100 as u64), v164), v171);
									v129 = v175;
									break 'b22;
								} else {
									v129 = v153;
									break 'b22;
								}
							} else {
								v129 = v142;
								break 'b22;
							}
						} else {
							v129 = splat64(v26 as u64);
							break 'b22;
						}
					}
					v130 = bsl_w(v104, v129, v91);
					(v90, v91) = (v104, v130);
					continue 'l5;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b25: {
			v94 = lo::<8, 16>(v91);
			v96 = ceq_r(v94, splat(4294967295u32 as u32));
			v97 = bic_r(v6, v96);
			v98 = any(&v97);
			if v98 {
				'b27: {
					v178 = (((cx.fp as u64 + 0).wrapping_add(first(&v97) as u64 * 152)) as *const u64).read_unaligned();
					v180 = eq64(v18, splat64(v178 as u64));
					v181 = bic_r(v97, v180);
					v182 = (l64(v19)[first(&v97)] as u64);
					v184 = eq64(v19, splat64(v182 as u64));
					v185 = bic_r(v97, v184);
					v186 = orr_r(v181, v185);
					v187 = any(&v186);
					if v187 {
						v192 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v97, v18, v19, v22, 0u32, v94);
						v196 = v192;
						break 'b27;
					} else {
						v194 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v97, v178, v182, v22, 0u32, v94);
						v196 = v194;
						break 'b27;
					}
				}
				'b34: {
					v198 = v196;
					v201 = ne64(and_r(v198, splat64(1u64 as u64)), splat64(0u64 as u64));
					v202 = bic_r(v97, v201);
					v203 = any(&v202);
					if v203 {
						v206 = lo::<8, 16>(shr64(v198, (1u64 as u32) % 64));
						v208 = clt_r(v206, splat(1u32 as u32));
						v209 = bic_r(v202, v208);
						v211 = bsl_r(v202, bsl_r(v209, v206, splat(1u32 as u32)), splat(1u32 as u32));
						v214 = v211;
						break 'b34;
					} else {
						v214 = splat(1u32 as u32);
						break 'b34;
					}
				}
				'b37: {
					v215 = add_r(v94, v214);
					v216 = add_r(v94, splat(1u32 as u32));
					v218 = clt_r(v215, v216);
					v219 = bic_r(v97, v218);
					v220 = bsl_r(v219, v215, v216);
					v222 = false;
					if v222 {
						v231 = splat(16u32 as u32);
						break 'b37;
					} else {
						v227 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v229 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v227 as u64))) as *const u8, iota(0), 152);
						v231 = v229;
						break 'b37;
					}
				}
				'b40: {
					v233 = clt_r(v220, v231);
					v234 = bic_r(v97, v233);
					v235 = bsl_r(v234, v231, v220);
					v237 = clt_r(v235, v216);
					v238 = bic_r(v97, v237);
					v239 = bsl_r(v238, v235, v216);
					if v187 {
						v241 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v97, v18, v19, v22, 0u32, a1);
						v245 = v241;
						break 'b40;
					} else {
						v243 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v97, v178, v182, v22, 0u32, a1);
						v245 = v243;
						break 'b40;
					}
				}
				'b43: {
					v247 = v245;
					v250 = ne64(and_r(v247, splat64(1u64 as u64)), splat64(0u64 as u64));
					v251 = bic_r(v97, v250);
					v252 = any(&v251);
					if v252 {
						v255 = lo::<8, 16>(shr64(v247, (1u64 as u32) % 64));
						v257 = clt_r(v255, splat(1u32 as u32));
						v258 = bic_r(v251, v257);
						v260 = bsl_r(v251, bsl_r(v258, v255, splat(1u32 as u32)), splat(1u32 as u32));
						v263 = v260;
						break 'b43;
					} else {
						v263 = splat(1u32 as u32);
						break 'b43;
					}
				}
				'b46: {
					v264 = add_r(a1, v263);
					v265 = add_r(a1, splat(1u32 as u32));
					v267 = clt_r(v264, v265);
					v268 = bic_r(v97, v267);
					v269 = bsl_r(v268, v264, v265);
					if v222 {
						v278 = splat(16u32 as u32);
						break 'b46;
					} else {
						v274 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v276 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v274 as u64))) as *const u8, iota(0), 152);
						v278 = v276;
						break 'b46;
					}
				}
				v280 = clt_r(v269, v278);
				v281 = bic_r(v97, v280);
				v282 = bsl_r(v281, v278, v269);
				v284 = clt_r(v282, v265);
				v285 = bic_r(v97, v284);
				v286 = bsl_r(v285, v282, v265);
				v288 = clt_r(v286, v239);
				v289 = bic_r(v97, v288);
				v291 = bsl_r(v97, bsl_r(v289, splat(4294967295u32 as u32), v286), splat(4294967295u32 as u32));
				v190 = v291;
				break 'b25;
			} else {
				v190 = splat(4294967295u32 as u32);
				break 'b25;
			}
		}
		return v190;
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
	let mut v24: u64;
	let mut v32: R<16>;
	let mut v34: R<16>;
	let mut v35: R<16>;
	let mut v36: R<8>;
	let mut v39: u64;
	let mut v41: R<8>;
	let mut v42: R<8>;
	let mut v45: u64;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<16>;
	let mut v57: R<8>;
	let mut v60: R<8>;
	let mut v63: u64;
	let mut v65: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: bool;
	let mut v73: bool;
	let mut v76: R<8>;
	let mut v85: R<8>;
	let mut v81: u64;
	let mut v83: R<8>;
	let mut v94: R<8>;
	let mut v90: u64;
	let mut v92: R<8>;
	let mut v95: R<8>;
	let mut v96: R<16>;
	let mut v98: R<16>;
	let mut v102: R<8>;
	let mut v103: R<16>;
	let mut v106: R<16>;
	let mut v108: u64;
	let mut v110: R<8>;
	let mut v113: R<16>;
	let mut v117: R<8>;
	let mut v118: R<16>;
	let mut v121: R<16>;
	let mut v123: R<8>;
	let mut v132: R<8>;
	let mut v128: u64;
	let mut v130: R<8>;
	let mut v135: R<8>;
	let mut v137: R<8>;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v141: R<8>;
	let mut v143: R<8>;
	let mut v144: R<8>;
	let mut v145: bool;
	let mut v149: R<8>;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: R<16>;
	let mut v156: R<16>;
	let mut v159: R<8>;
	let mut v172: R<16>;
	let mut v161: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: R<16>;
	let mut v168: R<16>;
	let mut v179: R<8>;
	let mut v180: R<16>;
	let mut v175: R<8>;
	let mut v185: R<16>;
	let mut v198: R<8>;
	let mut v199: R<16>;
	let mut v187: R<8>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: u64;
	let mut v194: R<16>;
	let mut v202: R<8>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: bool;
	let mut v210: R<8>;
	let mut v211: R<8>;
	let mut v212: bool;
	let mut v207: R<8>;
	let mut v215: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v224: R<16>;
	let mut v225: u64;
	let mut v226: R<16>;
	let mut v227: R<16>;
	let mut v230: R<16>;
	let mut v232: R<16>;
	let mut v234: R<16>;
	let mut v238: R<16>;
	let mut v239: R<8>;
	let mut v241: R<8>;
	let mut v242: R<8>;
	let mut v250: R<16>;
	let mut v251: R<16>;
	let mut v254: R<8>;
	let mut v258: R<8>;
	let mut v268: R<8>;
	let mut v264: u64;
	let mut v266: R<8>;
	let mut v270: R<8>;
	let mut v273: R<8>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v279: R<16>;
	let mut v283: R<16>;
	let mut v313: R<8>;
	let mut v314: R<16>;
	let mut v286: R<8>;
	let mut v288: R<8>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v297: R<16>;
	let mut v299: R<8>;
	let mut v300: R<8>;
	let mut v301: u64;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v324: R<8>;
	let mut v320: u64;
	let mut v322: R<8>;
	let mut v328: R<8>;
	'b5: {
		v11 = k;
		v24 = 0u64;
		v32 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v11, 152);
		v34 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v35 = add64(v32, splat64(16u64 as u64));
		v36 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v39 = ((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v41 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v39 as u64))) as *const u8, iota(0), 152);
		v42 = mul_r(v36, v41);
		v45 = ((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v47 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v45 as u64))) as *const u8, iota(0), 152);
		v48 = add_r(v42, v47);
		v49 = and_r(a1, splat(1023u32 as u32));
		v50 = cat_w(v48, R([vdupq_n_u32(0); 8]));
		v57 = lda_u8(add64(v34, add64(v50, cat_w(v49, R([vdupq_n_u32(0); 8])))), v11);
		v60 = lo::<8, 16>(and_r(cat_w(v57, R([vdupq_n_u32(0); 8])), splat64(255u64 as u64)));
		v63 = ((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v65 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v63 as u64))) as *const u8, iota(0), 152);
		v67 = clt_r(v60, v65);
		v68 = and_r(v11, v67);
		v69 = bic_r(v11, v68);
		v70 = any(&v69);
		if v70 {
			'b6: {
				v73 = false;
				if v73 {
					v85 = splat(16u32 as u32);
					break 'b6;
				} else {
					v81 = ((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
					v83 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v81 as u64))) as *const u8, iota(0), 152);
					v85 = v83;
					break 'b6;
				}
			}
			'b9: {
				if v73 {
					v94 = splat(16u32 as u32);
					break 'b9;
				} else {
					v90 = ((60u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
					v92 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v90 as u64))) as *const u8, iota(0), 152);
					v94 = v92;
					break 'b9;
				}
			}
			'b12: {
				v95 = mul_r(v36, splat(4u32 as u32));
				v96 = cat_w(v94, R([vdupq_n_u32(0); 8]));
				v98 = add64(v96, cat_w(v95, R([vdupq_n_u32(0); 8])));
				if v70 {
					v102 = lda_u32(add64(v34, v98), v69);
					v103 = cat_w(v102, R([vdupq_n_u32(0); 8]));
					v106 = v103;
					break 'b12;
				} else {
					v106 = splat64(v24 as u64);
					break 'b12;
				}
			}
			'b15: {
				v108 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v110 = lo::<8, 16>(and_r(v106, splat64(v108 as u64)));
				v113 = add64(v96, cat_w(add_r(v95, splat(4u32 as u32)), R([vdupq_n_u32(0); 8])));
				if v70 {
					v117 = lda_u32(add64(v34, v113), v69);
					v118 = cat_w(v117, R([vdupq_n_u32(0); 8]));
					v121 = v118;
					break 'b15;
				} else {
					v121 = splat64(v24 as u64);
					break 'b15;
				}
			}
			'b18: {
				v123 = lo::<8, 16>(and_r(v121, splat64(v108 as u64)));
				if v73 {
					v132 = splat(16u32 as u32);
					break 'b18;
				} else {
					v128 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
					v130 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v128 as u64))) as *const u8, iota(0), 152);
					v132 = v130;
					break 'b18;
				}
			}
			'b23: {
				v135 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v132, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v95);
				v137 = clt_r(splat(4u32 as u32), v135);
				v138 = bic_r(v69, v137);
				v139 = bsl_r(v138, v135, splat(4u32 as u32));
				v141 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v143 = ceq_r(v141, splat(0u32 as u32));
				v144 = bic_r(v69, v143);
				v145 = any(&v144);
				if v145 {
					'b26: {
						v149 = add_r(v110, mul_r(splat(2u32 as u32), sub_r(v141, splat(1u32 as u32))));
						v151 = clt_r(v149, v123);
						v152 = bic_r(v144, v151);
						v153 = bsl_r(v152, v123, v149);
						v154 = cat_w(v85, R([vdupq_n_u32(0); 8]));
						v156 = add64(v154, cat_w(v153, R([vdupq_n_u32(0); 8])));
						if v145 {
							if v145 {
								v179 = lda_u16(add64(v34, v156), v144);
								v180 = cat_w(v179, R([vdupq_n_u32(0); 8]));
								v172 = v180;
								break 'b26;
							} else {
								v172 = splat64(v24 as u64);
								break 'b26;
							}
						} else {
							v172 = splat64(v24 as u64);
							break 'b26;
						}
					}
					v175 = bsl_r(v144, (lo::<8, 16>(and_r(v172, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v159 = v175;
					break 'b23;
				} else {
					v159 = splat(0u32 as u32);
					break 'b23;
				}
			}
			'b31: {
				v161 = add_r(v110, mul_r(splat(2u32 as u32), v141));
				v163 = clt_r(v161, v123);
				v164 = bic_r(v69, v163);
				v165 = bsl_r(v164, v123, v161);
				v166 = cat_w(v85, R([vdupq_n_u32(0); 8]));
				v168 = add64(v166, cat_w(v165, R([vdupq_n_u32(0); 8])));
				if v70 {
					if v70 {
						v198 = lda_u16(add64(v34, v168), v69);
						v199 = cat_w(v198, R([vdupq_n_u32(0); 8]));
						v185 = v199;
						break 'b31;
					} else {
						v185 = splat64(v24 as u64);
						break 'b31;
					}
				} else {
					v185 = splat64(v24 as u64);
					break 'b31;
				}
			}
			v187 = lo::<8, 16>(and_r(v185, splat64(65535u64 as u64)));
			v189 = add_r(v110, mul_r(splat(2u32 as u32), v139));
			v190 = and_r(a1, splat(255u32 as u32));
			v191 = (9259542123273814144u64 as u64);
			v194 = mul64(cat_w(v190, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v202, v203, v204) = (v69, v159, v159);
			'l32: loop {
				'b37: {
					v205 = any(&v202);
					if v205 {
						v210 = clt_r(v203, v187);
						v211 = and_r(v202, v210);
						v212 = any(&v211);
						if v212 {
							v215 = add_r(v189, v203);
							v217 = clt_r(v215, v123);
							v218 = bic_r(v211, v217);
							v224 = lda_u64(add64(v34, add64(v166, cat_w(bsl_r(v218, v123, v215), R([vdupq_n_u32(0); 8])))), v211);
							v225 = (v191 as u64);
							v226 = orr_r(v224, splat64(v225 as u64));
							v227 = v194;
							v230 = sub64(v226, and_r(v227, splat64(((!v225)) as u64)));
							v232 = and_r(mvn_r(v224), v227);
							v234 = mvn_r(eor_r(v224, v227));
							v238 = and_r(splat64(v225 as u64), orr_r(v232, and_r(v234, mvn_r(v230))));
							v239 = sub_r(v187, v203);
							v241 = cge_r(v239, splat(8u32 as u32));
							v242 = bic_r(v211, v241);
							v250 = bsl_w(v242, and_r(v238, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v239), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v238);
							v251 = { let w0 = l64(v250); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v254 = bsl_r(v211, add_r(v204, (lo::<8, 16>(v251))), v204);
							if v212 {
								v258 = bsl_r(v211, add_r(v203, splat(8u32 as u32)), v203);
								(v202, v203, v204) = (v211, v258, v254);
								continue 'l32;
							} else {
								v207 = v254;
								break 'b37;
							}
						} else {
							v207 = v204;
							break 'b37;
						}
					} else {
						v207 = v204;
						break 'b37;
					}
				}
				'b42: {
					if v73 {
						v268 = splat(16u32 as u32);
						break 'b42;
					} else {
						v264 = ((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v266 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v264 as u64))) as *const u8, iota(0), 152);
						v268 = v266;
						break 'b42;
					}
				}
				'b47: {
					v270 = and_r(R(core::array::from_fn(|r| vshlq_u32(v268.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v273 = add_r(v110, mul_r(splat(2u32 as u32), sub_r(v139, splat(1u32 as u32))));
					v275 = clt_r(v273, v123);
					v276 = bic_r(v69, v275);
					v279 = add64(v166, cat_w(bsl_r(v276, v123, v273), R([vdupq_n_u32(0); 8])));
					if v70 {
						if v70 {
							v313 = lda_u16(add64(v34, v279), v69);
							v314 = cat_w(v313, R([vdupq_n_u32(0); 8]));
							v283 = v314;
							break 'b47;
						} else {
							v283 = splat64(v24 as u64);
							break 'b47;
						}
					} else {
						v283 = splat64(v24 as u64);
						break 'b47;
					}
				}
				'b50: {
					v286 = add_r(v189, (lo::<8, 16>(and_r(v283, splat64(65535u64 as u64)))));
					v288 = add_r(v286, mul_r(v207, v270));
					v290 = clt_r(v288, v123);
					v291 = bic_r(v69, v290);
					v297 = lda_u64(add64(v34, add64(v166, cat_w(bsl_r(v291, v123, v288), R([vdupq_n_u32(0); 8])))), v69);
					v299 = cge_r(v270, splat(8u32 as u32));
					v300 = bic_r(v69, v299);
					v301 = (!0u64);
					v308 = lo::<8, 16>(and_r(v297, bsl_w(v300, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v270, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v301 as u64))));
					v309 = sub_r(v60, v65);
					if v73 {
						v324 = splat(16u32 as u32);
						break 'b50;
					} else {
						v320 = ((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v322 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v320 as u64))) as *const u8, iota(0), 152);
						v324 = v322;
						break 'b50;
					}
				}
				v328 = bsl_r(v69, add_r(add_r(v65, mul_r(v309, v324)), v308), v60);
				v76 = v328;
				break 'b5;
			}
		} else {
			v76 = v60;
			break 'b5;
		}
	}
	return v76;
}

/// `tape_parent`, called.
#[inline(never)]
unsafe fn b10_tape_parent(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
	let mut v4: R<8>;
	let mut v11: R<16>;
	let mut v13: R<16>;
	let mut v14: R<16>;
	let mut v15: R<16>;
	let mut v16: R<16>;
	let mut v17: u64;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v21: u64;
	let mut v22: R<8>;
	let mut v23: bool;
	let mut v25: R<8>;
	let mut v26: u64;
	let mut v28: R<8>;
	let mut v29: R<8>;
	let mut v30: u64;
	let mut v32: R<8>;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v35: bool;
	let mut v85: R<8>;
	let mut v86: R<16>;
	let mut v38: R<16>;
	let mut v42: R<16>;
	let mut v40: R<16>;
	let mut v87: bool;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v48: R<16>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: bool;
	let mut v91: u64;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: bool;
	let mut v54: R<8>;
	let mut v57: R<8>;
	let mut v58: R<8>;
	let mut v59: R<16>;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v62: bool;
	let mut v99: R<8>;
	let mut v101: R<8>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v104: bool;
	let mut v65: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<16>;
	let mut v71: R<16>;
	let mut v72: R<8>;
	let mut v73: R<8>;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: R<16>;
	let mut v78: R<8>;
	let mut v79: R<8>;
	let mut v82: R<16>;
	let mut v107: R<8>;
	let mut v108: u64;
	let mut v110: R<8>;
	let mut v111: R<8>;
	let mut v112: u64;
	let mut v114: R<8>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v117: bool;
	let mut v120: R<16>;
	let mut v123: R<16>;
	let mut v127: R<16>;
	let mut v125: R<16>;
	let mut v121: R<16>;
	let mut v130: R<8>;
	let mut v131: R<8>;
	let mut v133: R<16>;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v136: bool;
	let mut v139: R<8>;
	let mut v142: R<8>;
	let mut v143: R<8>;
	let mut v144: R<16>;
	let mut v145: R<8>;
	let mut v146: R<8>;
	let mut v147: bool;
	let mut v150: R<8>;
	let mut v153: R<8>;
	let mut v154: R<8>;
	let mut v155: R<16>;
	let mut v156: R<16>;
	let mut v157: R<8>;
	let mut v158: R<8>;
	let mut v160: R<8>;
	let mut v161: R<8>;
	let mut v162: R<16>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v166: R<16>;
	'b5: {
		v4 = k;
		v11 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v4, 152);
		v13 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v14 = add64(v11, splat64(16u64 as u64));
		v15 = fla(cx.fp as u64 + 8, 152);
		v16 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v17 = (((cx.fp as u64 + 8).wrapping_add(first(&v4) as u64 * 152)) as *const u64).read_unaligned();
		v19 = ceq_r(a1, splat(0u32 as u32));
		v20 = and_r(v4, v19);
		v21 = (4294967295u32 as u64);
		v22 = bic_r(v4, v20);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = sub_r(a1, splat(1u32 as u32));
				v26 = (((cx.fp as u64 + 0).wrapping_add(first(&v22) as u64 * 152)) as *const u64).read_unaligned();
				v28 = eq64(v13, splat64(v26 as u64));
				v29 = bic_r(v22, v28);
				v30 = (l64(v14)[first(&v22)] as u64);
				v32 = eq64(v14, splat64(v30 as u64));
				v33 = bic_r(v22, v32);
				v34 = orr_r(v29, v33);
				v35 = any(&v34);
				if v35 {
					v38 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v22, v13, v14, v17, 0u32, v25);
					v42 = v38;
					break 'b6;
				} else {
					v40 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v22, v26, v30, v17, 0u32, v25);
					v42 = v40;
					break 'b6;
				}
			}
			v45 = eq64(and_r(v42, splat64(1u64 as u64)), splat64(0u64 as u64));
			v46 = and_r(v22, v45);
			v48 = bsl_w(v46, cat_w(v25, R([vdupq_n_u32(0); 8])), splat64(v21 as u64));
			v49 = orr_r(v20, v46);
			v50 = bic_r(v22, v49);
			v51 = any(&v50);
			if v51 {
				v54 = lo::<8, 16>(shr64(v42, (2u64 as u32) % 64));
				v57 = cge_r(sub_r(v54, splat(1u32 as u32)), a1);
				v58 = and_r(v50, v57);
				v59 = bsl_w(v58, splat64(v21 as u64), v48);
				v60 = orr_r(v49, v58);
				v61 = bic_r(v50, v60);
				v62 = any(&v61);
				if v62 {
					v65 = sub_r(a1, v54);
					v68 = ne64(and_r(v42, splat64(2u64 as u64)), splat64(0u64 as u64));
					v69 = and_r(v61, v68);
					v70 = cat_w(v65, R([vdupq_n_u32(0); 8]));
					v71 = bsl_w(v69, v70, v59);
					v72 = orr_r(v60, v69);
					v73 = bic_r(v61, v72);
					v75 = ceq_r(v65, splat(0u32 as u32));
					v76 = and_r(v73, v75);
					v77 = bsl_w(v76, splat64(v21 as u64), v71);
					v78 = orr_r(v72, v76);
					v79 = bic_r(v73, v78);
					v82 = bsl_w(v79, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v70), v77);
					(v85, v86) = (v4, v82);
					break 'b5;
				} else {
					(v85, v86) = (v4, v59);
					break 'b5;
				}
			} else {
				(v85, v86) = (v4, v48);
				break 'b5;
			}
		} else {
			(v85, v86) = (v4, splat64(v21 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b13: {
			v87 = any(&v85);
			if v87 {
				v91 = 1u64.wrapping_shl(32u64 as u32);
				v94 = ne64(and_r(v86, splat64(v91 as u64)), splat64(0u64 as u64));
				v95 = and_r(v85, v94);
				v96 = any(&v95);
				if v96 {
					'b20: {
						v99 = lo::<8, 16>(v86);
						v101 = ceq_r(v99, splat(0u32 as u32));
						v102 = and_r(v95, v101);
						v103 = bic_r(v95, v102);
						v104 = any(&v103);
						if v104 {
							'b21: {
								v107 = sub_r(v99, splat(1u32 as u32));
								v108 = (((cx.fp as u64 + 0).wrapping_add(first(&v103) as u64 * 152)) as *const u64).read_unaligned();
								v110 = eq64(v13, splat64(v108 as u64));
								v111 = bic_r(v103, v110);
								v112 = (l64(v14)[first(&v103)] as u64);
								v114 = eq64(v14, splat64(v112 as u64));
								v115 = bic_r(v103, v114);
								v116 = orr_r(v111, v115);
								v117 = any(&v116);
								if v117 {
									v123 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v103, v13, v14, v17, 0u32, v107);
									v127 = v123;
									break 'b21;
								} else {
									v125 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v103, v108, v112, v17, 0u32, v107);
									v127 = v125;
									break 'b21;
								}
							}
							v130 = eq64(and_r(v127, splat64(1u64 as u64)), splat64(0u64 as u64));
							v131 = and_r(v103, v130);
							v133 = bsl_w(v131, cat_w(v107, R([vdupq_n_u32(0); 8])), splat64(v21 as u64));
							v134 = orr_r(v102, v131);
							v135 = bic_r(v103, v134);
							v136 = any(&v135);
							if v136 {
								v139 = lo::<8, 16>(shr64(v127, (2u64 as u32) % 64));
								v142 = cge_r(sub_r(v139, splat(1u32 as u32)), v99);
								v143 = and_r(v135, v142);
								v144 = bsl_w(v143, splat64(v21 as u64), v133);
								v145 = orr_r(v134, v143);
								v146 = bic_r(v135, v145);
								v147 = any(&v146);
								if v147 {
									v150 = sub_r(v99, v139);
									v153 = ne64(and_r(v127, splat64(2u64 as u64)), splat64(0u64 as u64));
									v154 = and_r(v146, v153);
									v155 = cat_w(v150, R([vdupq_n_u32(0); 8]));
									v156 = bsl_w(v154, v155, v144);
									v157 = orr_r(v145, v154);
									v158 = bic_r(v146, v157);
									v160 = ceq_r(v150, splat(0u32 as u32));
									v161 = and_r(v158, v160);
									v162 = bsl_w(v161, splat64(v21 as u64), v156);
									v163 = orr_r(v157, v161);
									v164 = bic_r(v158, v163);
									v166 = bsl_w(v164, orr_r(splat64(v91 as u64), v155), v162);
									v120 = v166;
									break 'b20;
								} else {
									v120 = v144;
									break 'b20;
								}
							} else {
								v120 = v133;
								break 'b20;
							}
						} else {
							v120 = splat64(v21 as u64);
							break 'b20;
						}
					}
					v121 = bsl_w(v95, v120, v86);
					(v85, v86) = (v95, v121);
					continue 'l5;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		return (lo::<8, 16>(v86));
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
	let mut v26: u64;
	let mut v37: R<8>;
	let mut v38: u32;
	let mut v40: R<8>;
	let mut v41: u32;
	let mut v42: R<8>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v73: R<8>;
	let mut v62: R<8>;
	let mut v64: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v70: u32;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: u64;
	let mut v82: R<16>;
	let mut v84: R<8>;
	let mut v85: R<16>;
	let mut v92: R<16>;
	let mut v95: R<16>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: bool;
	let mut v109: R<8>;
	let mut v107: R<8>;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v118: bool;
	let mut v121: R<16>;
	let mut v111: R<8>;
	let mut v131: R<8>;
	let mut v129: R<8>;
	let mut v132: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v144: R<8>;
	let mut v142: R<8>;
	let mut v145: R<8>;
	let mut v146: R<16>;
	let mut v148: R<16>;
	let mut v152: R<8>;
	let mut v153: R<16>;
	let mut v156: R<16>;
	let mut v158: u64;
	let mut v160: R<8>;
	let mut v163: R<16>;
	let mut v167: R<8>;
	let mut v168: R<16>;
	let mut v171: R<16>;
	let mut v173: R<8>;
	let mut v175: bool;
	let mut v184: R<8>;
	let mut v182: R<8>;
	let mut v187: R<8>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v193: R<8>;
	let mut v195: R<8>;
	let mut v196: R<8>;
	let mut v197: bool;
	let mut v201: R<8>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<16>;
	let mut v208: R<16>;
	let mut v211: R<8>;
	let mut v224: R<16>;
	let mut v213: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<16>;
	let mut v220: R<16>;
	let mut v231: R<8>;
	let mut v232: R<16>;
	let mut v227: R<8>;
	let mut v237: R<16>;
	let mut v250: R<8>;
	let mut v251: R<16>;
	let mut v239: R<8>;
	let mut v241: R<8>;
	let mut v242: R<8>;
	let mut v243: u64;
	let mut v246: R<16>;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: bool;
	let mut v262: R<8>;
	let mut v263: R<8>;
	let mut v264: bool;
	let mut v259: R<8>;
	let mut v267: R<8>;
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v276: R<16>;
	let mut v277: u64;
	let mut v278: R<16>;
	let mut v279: R<16>;
	let mut v282: R<16>;
	let mut v284: R<16>;
	let mut v286: R<16>;
	let mut v290: R<16>;
	let mut v291: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v302: R<16>;
	let mut v303: R<16>;
	let mut v306: R<8>;
	let mut v310: R<8>;
	let mut v320: R<8>;
	let mut v318: R<8>;
	let mut v322: u32;
	let mut v324: R<8>;
	let mut v327: R<8>;
	let mut v329: R<8>;
	let mut v330: R<8>;
	let mut v333: R<16>;
	let mut v337: R<16>;
	let mut v364: R<8>;
	let mut v365: R<16>;
	let mut v340: R<8>;
	let mut v342: R<8>;
	let mut v344: R<8>;
	let mut v345: R<8>;
	let mut v351: R<16>;
	let mut v353: R<8>;
	let mut v354: R<8>;
	let mut v360: R<16>;
	'b3: {
		v10 = k;
		v26 = 0u64;
		v37 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v38 = 4u32.wrapping_mul(a3);
		v40 = and_r(R(core::array::from_fn(|r| vshlq_u32(v37.0[r], vdupq_n_s32(-(((v38 as u32) % 32) as i32))))), splat(15u32 as u32));
		v41 = 1u32.wrapping_add(a3);
		v42 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v47 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v48 = mul_r(v42, v47);
		v53 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v54 = add_r(v48, v53);
		if ((v41 == 0u32)) {
			v73 = v54;
			break 'b3;
		} else {
			'b8: {
				v62 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
				v64 = sub_r(v62, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v66 = clt_r(v64, splat(1024u32 as u32));
				v67 = bic_r(v10, v66);
				v68 = bsl_r(v67, splat(1024u32 as u32), v64);
				v70 = 20u32.wrapping_add(4u32.wrapping_mul(v41));
				if ((v70 == 12u32)) {
					v109 = splat(16u32 as u32);
					break 'b8;
				} else {
					v107 = lda_u32(add64(a1, splat64((((v70.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
					v109 = v107;
					break 'b8;
				}
			}
			v111 = add_r(v54, mul_r(v68, v109));
			v73 = v111;
			break 'b3;
		}
	}
	'b11: {
		v75 = cge_r(v40, splat(8u32 as u32));
		v76 = bic_r(v10, v75);
		v77 = (!0u64);
		v82 = bsl_w(v76, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v40, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v77 as u64));
		v84 = mul_r(and_r(a4, splat(1023u32 as u32)), v40);
		v85 = cat_w(v73, R([vdupq_n_u32(0); 8]));
		v92 = lda_u64(add64(a0, add64(v85, cat_w(v84, R([vdupq_n_u32(0); 8])))), v10);
		v95 = and_r(v92, v82);
		v97 = eq64(v95, v82);
		v98 = and_r(v10, v97);
		v99 = bic_r(v10, v97);
		v100 = any(&v98);
		if v100 {
			'b12: {
				v114 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v115 = 44u32.wrapping_add(v114);
				v116 = (v115 == 12u32);
				v118 = v116;
				if v118 {
					v131 = splat(16u32 as u32);
					break 'b12;
				} else {
					v129 = lda_u32(add64(a1, splat64((((v115.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
					v131 = v129;
					break 'b12;
				}
			}
			'b15: {
				v132 = 60u32.wrapping_add(v114);
				v133 = (v132 == 12u32);
				v135 = v133;
				if v135 {
					v144 = splat(16u32 as u32);
					break 'b15;
				} else {
					v142 = lda_u32(add64(a1, splat64((((v132.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
					v144 = v142;
					break 'b15;
				}
			}
			'b18: {
				v145 = mul_r(v42, splat(4u32 as u32));
				v146 = cat_w(v144, R([vdupq_n_u32(0); 8]));
				v148 = add64(v146, cat_w(v145, R([vdupq_n_u32(0); 8])));
				if v100 {
					v152 = lda_u32(add64(a0, v148), v98);
					v153 = cat_w(v152, R([vdupq_n_u32(0); 8]));
					v156 = v153;
					break 'b18;
				} else {
					v156 = splat64(v26 as u64);
					break 'b18;
				}
			}
			'b21: {
				v158 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v160 = lo::<8, 16>(and_r(v156, splat64(v158 as u64)));
				v163 = add64(v146, cat_w(add_r(v145, splat(4u32 as u32)), R([vdupq_n_u32(0); 8])));
				if v100 {
					v167 = lda_u32(add64(a0, v163), v98);
					v168 = cat_w(v167, R([vdupq_n_u32(0); 8]));
					v171 = v168;
					break 'b21;
				} else {
					v171 = splat64(v26 as u64);
					break 'b21;
				}
			}
			'b24: {
				v173 = lo::<8, 16>(and_r(v171, splat64(v158 as u64)));
				v175 = false;
				if v175 {
					v184 = splat(16u32 as u32);
					break 'b24;
				} else {
					v182 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
					v184 = v182;
					break 'b24;
				}
			}
			'b29: {
				v187 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v184, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v145);
				v189 = clt_r(splat(4u32 as u32), v187);
				v190 = bic_r(v98, v189);
				v191 = bsl_r(v190, v187, splat(4u32 as u32));
				v193 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v195 = ceq_r(v193, splat(0u32 as u32));
				v196 = bic_r(v98, v195);
				v197 = any(&v196);
				if v197 {
					'b32: {
						v201 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v193, splat(1u32 as u32))));
						v203 = clt_r(v201, v173);
						v204 = bic_r(v196, v203);
						v205 = bsl_r(v204, v173, v201);
						v206 = cat_w(v131, R([vdupq_n_u32(0); 8]));
						v208 = add64(v206, cat_w(v205, R([vdupq_n_u32(0); 8])));
						if v197 {
							if v197 {
								v231 = lda_u16(add64(a0, v208), v196);
								v232 = cat_w(v231, R([vdupq_n_u32(0); 8]));
								v224 = v232;
								break 'b32;
							} else {
								v224 = splat64(v26 as u64);
								break 'b32;
							}
						} else {
							v224 = splat64(v26 as u64);
							break 'b32;
						}
					}
					v227 = bsl_r(v196, (lo::<8, 16>(and_r(v224, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v211 = v227;
					break 'b29;
				} else {
					v211 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v213 = add_r(v160, mul_r(splat(2u32 as u32), v193));
				v215 = clt_r(v213, v173);
				v216 = bic_r(v98, v215);
				v217 = bsl_r(v216, v173, v213);
				v218 = cat_w(v131, R([vdupq_n_u32(0); 8]));
				v220 = add64(v218, cat_w(v217, R([vdupq_n_u32(0); 8])));
				if v100 {
					if v100 {
						v250 = lda_u16(add64(a0, v220), v98);
						v251 = cat_w(v250, R([vdupq_n_u32(0); 8]));
						v237 = v251;
						break 'b37;
					} else {
						v237 = splat64(v26 as u64);
						break 'b37;
					}
				} else {
					v237 = splat64(v26 as u64);
					break 'b37;
				}
			}
			v239 = lo::<8, 16>(and_r(v237, splat64(65535u64 as u64)));
			v241 = add_r(v160, mul_r(splat(2u32 as u32), v191));
			v242 = and_r(a4, splat(255u32 as u32));
			v243 = (9259542123273814144u64 as u64);
			v246 = mul64(cat_w(v242, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v254, v255, v256) = (v98, v211, v211);
			'l38: loop {
				'b43: {
					v257 = any(&v254);
					if v257 {
						v262 = clt_r(v255, v239);
						v263 = and_r(v254, v262);
						v264 = any(&v263);
						if v264 {
							v267 = add_r(v241, v255);
							v269 = clt_r(v267, v173);
							v270 = bic_r(v263, v269);
							v276 = lda_u64(add64(a0, add64(v218, cat_w(bsl_r(v270, v173, v267), R([vdupq_n_u32(0); 8])))), v263);
							v277 = (v243 as u64);
							v278 = orr_r(v276, splat64(v277 as u64));
							v279 = v246;
							v282 = sub64(v278, and_r(v279, splat64(((!v277)) as u64)));
							v284 = and_r(mvn_r(v276), v279);
							v286 = mvn_r(eor_r(v276, v279));
							v290 = and_r(splat64(v277 as u64), orr_r(v284, and_r(v286, mvn_r(v282))));
							v291 = sub_r(v239, v255);
							v293 = cge_r(v291, splat(8u32 as u32));
							v294 = bic_r(v263, v293);
							v302 = bsl_w(v294, and_r(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v291), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v290);
							v303 = { let w0 = l64(v302); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v306 = bsl_r(v263, add_r(v256, (lo::<8, 16>(v303))), v256);
							if v264 {
								v310 = bsl_r(v263, add_r(v255, splat(8u32 as u32)), v255);
								(v254, v255, v256) = (v263, v310, v306);
								continue 'l38;
							} else {
								v259 = v306;
								break 'b43;
							}
						} else {
							v259 = v256;
							break 'b43;
						}
					} else {
						v259 = v256;
						break 'b43;
					}
				}
				'b48: {
					if v175 {
						v320 = splat(16u32 as u32);
						break 'b48;
					} else {
						v318 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
						v320 = v318;
						break 'b48;
					}
				}
				'b53: {
					v322 = (v114.wrapping_add(16u32) & 31u32);
					v324 = and_r(R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32(-(((v322 as u32) % 32) as i32))))), splat(15u32 as u32));
					v327 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v191, splat(1u32 as u32))));
					v329 = clt_r(v327, v173);
					v330 = bic_r(v98, v329);
					v333 = add64(v218, cat_w(bsl_r(v330, v173, v327), R([vdupq_n_u32(0); 8])));
					if v100 {
						if v100 {
							v364 = lda_u16(add64(a0, v333), v98);
							v365 = cat_w(v364, R([vdupq_n_u32(0); 8]));
							v337 = v365;
							break 'b53;
						} else {
							v337 = splat64(v26 as u64);
							break 'b53;
						}
					} else {
						v337 = splat64(v26 as u64);
						break 'b53;
					}
				}
				v340 = add_r(v241, (lo::<8, 16>(and_r(v337, splat64(65535u64 as u64)))));
				v342 = add_r(v340, mul_r(v259, v324));
				v344 = clt_r(v342, v173);
				v345 = bic_r(v98, v344);
				v351 = lda_u64(add64(a0, add64(v218, cat_w(bsl_r(v345, v173, v342), R([vdupq_n_u32(0); 8])))), v98);
				v353 = cge_r(v324, splat(8u32 as u32));
				v354 = bic_r(v98, v353);
				v360 = and_r(v351, bsl_w(v354, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v324, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v77 as u64)));
				v121 = v360;
				break 'b11;
			}
		} else {
			v121 = splat64(v26 as u64);
			break 'b11;
		}
	}
	return bsl_w(v99, v95, v121);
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
	let mut v16: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: R<8>;
	let mut v24: R<8>;
	let mut v25: u64;
	let mut v26: R<8>;
	let mut v27: bool;
	let mut v29: R<8>;
	let mut v30: R<16>;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v36: R<16>;
	let mut v37: R<8>;
	let mut v38: R<8>;
	let mut v39: bool;
	let mut v74: R<8>;
	let mut v75: R<16>;
	let mut v43: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v48: R<16>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: bool;
	let mut v76: bool;
	let mut v54: R<8>;
	let mut v57: R<8>;
	let mut v58: R<8>;
	let mut v59: R<16>;
	let mut v60: R<16>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<16>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v71: R<16>;
	let mut v84: u64;
	let mut v87: R<8>;
	let mut v88: R<8>;
	let mut v89: bool;
	let mut v92: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: bool;
	let mut v78: R<8>;
	let mut v80: R<8>;
	let mut v81: R<8>;
	let mut v82: bool;
	let mut v100: R<8>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<8>;
	let mut v108: bool;
	let mut v111: R<16>;
	let mut v160: R<16>;
	let mut v162: R<16>;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: bool;
	let mut v170: R<8>;
	let mut v114: R<16>;
	let mut v118: R<16>;
	let mut v116: R<16>;
	let mut v112: R<16>;
	let mut v173: R<8>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v178: R<8>;
	let mut v181: R<8>;
	let mut v121: R<8>;
	let mut v122: R<8>;
	let mut v124: R<16>;
	let mut v125: R<8>;
	let mut v126: R<8>;
	let mut v127: bool;
	let mut v182: R<8>;
	let mut v183: R<8>;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v189: bool;
	let mut v130: R<8>;
	let mut v133: R<8>;
	let mut v134: R<8>;
	let mut v135: R<16>;
	let mut v136: R<8>;
	let mut v137: R<8>;
	let mut v138: bool;
	let mut v198: u32;
	let mut v196: u32;
	let mut v141: R<8>;
	let mut v144: R<8>;
	let mut v145: R<8>;
	let mut v146: R<16>;
	let mut v147: R<16>;
	let mut v148: R<8>;
	let mut v149: R<8>;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: R<16>;
	let mut v154: R<8>;
	let mut v155: R<8>;
	let mut v157: R<16>;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v202: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: R<16>;
	let mut v209: R<16>;
	let mut v212: R<8>;
	let mut v213: R<8>;
	let mut v214: bool;
	let mut v217: R<8>;
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v222: R<8>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v240: u32;
	let mut v238: u32;
	let mut v242: R<8>;
	let mut v243: R<8>;
	let mut v244: R<8>;
	let mut v246: R<8>;
	let mut v247: R<8>;
	let mut v248: R<8>;
	let mut v250: R<8>;
	let mut v251: R<8>;
	let mut v253: R<8>;
	'b5: {
		v6 = k;
		v16 = (cx.fp as u64 + 0);
		{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v6)] as *const u8, (v16 as u64) as *mut u8, 152); }
		v18 = (((v16 as u64)) as *const u64).read_unaligned();
		v19 = v16.wrapping_add(16u64);
		v20 = (cx.fp as u64 + 8);
		v21 = (((v20 as u64)) as *const u64).read_unaligned();
		v23 = ceq_r(a1, splat(0u32 as u32));
		v24 = and_r(v6, v23);
		v25 = (4294967295u32 as u64);
		v26 = bic_r(v6, v24);
		v27 = any(&v26);
		if v27 {
			v29 = sub_r(a1, splat(1u32 as u32));
			v30 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v26, v18, v19, v21, 0u32, v29);
			v33 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v34 = and_r(v26, v33);
			v36 = bsl_w(v34, cat_w(v29, R([vdupq_n_u32(0); 8])), splat64(v25 as u64));
			v37 = orr_r(v24, v34);
			v38 = bic_r(v26, v37);
			v39 = any(&v38);
			if v39 {
				v43 = lo::<8, 16>(shr64(v30, (2u64 as u32) % 64));
				v46 = cge_r(sub_r(v43, splat(1u32 as u32)), a1);
				v47 = and_r(v38, v46);
				v48 = bsl_w(v47, splat64(v25 as u64), v36);
				v49 = orr_r(v37, v47);
				v50 = bic_r(v38, v49);
				v51 = any(&v50);
				if v51 {
					v54 = sub_r(a1, v43);
					v57 = ne64(and_r(v30, splat64(2u64 as u64)), splat64(0u64 as u64));
					v58 = and_r(v50, v57);
					v59 = cat_w(v54, R([vdupq_n_u32(0); 8]));
					v60 = bsl_w(v58, v59, v48);
					v61 = orr_r(v49, v58);
					v62 = bic_r(v50, v61);
					v64 = ceq_r(v54, splat(0u32 as u32));
					v65 = and_r(v62, v64);
					v66 = bsl_w(v65, splat64(v25 as u64), v60);
					v67 = orr_r(v61, v65);
					v68 = bic_r(v62, v67);
					v71 = bsl_w(v68, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v59), v66);
					(v74, v75) = (v6, v71);
					break 'b5;
				} else {
					(v74, v75) = (v6, v48);
					break 'b5;
				}
			} else {
				(v74, v75) = (v6, v36);
				break 'b5;
			}
		} else {
			(v74, v75) = (v6, splat64(v25 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v76 = any(&v74);
			if v76 {
				v84 = 1u64.wrapping_shl(32u64 as u32);
				v87 = ne64(and_r(v75, splat64(v84 as u64)), splat64(0u64 as u64));
				v88 = and_r(v74, v87);
				v89 = any(&v88);
				if v89 {
					'b19: {
						v92 = lo::<8, 16>(v75);
						v94 = ceq_r(v92, splat(0u32 as u32));
						v95 = and_r(v88, v94);
						v96 = bic_r(v88, v95);
						v97 = any(&v96);
						if v97 {
							'b23: {
								v100 = sub_r(v92, splat(1u32 as u32));
								v102 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
								v103 = bic_r(v96, v102);
								v105 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
								v106 = bic_r(v96, v105);
								v107 = orr_r(v103, v106);
								v108 = any(&v107);
								if v108 {
									v114 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v96, v18, v19, v21, 0u32, v100);
									v118 = v114;
									break 'b23;
								} else {
									v116 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v96, v18, v19, v21, 0u32, v100);
									v118 = v116;
									break 'b23;
								}
							}
							v121 = eq64(and_r(v118, splat64(1u64 as u64)), splat64(0u64 as u64));
							v122 = and_r(v96, v121);
							v124 = bsl_w(v122, cat_w(v100, R([vdupq_n_u32(0); 8])), splat64(v25 as u64));
							v125 = orr_r(v95, v122);
							v126 = bic_r(v96, v125);
							v127 = any(&v126);
							if v127 {
								v130 = lo::<8, 16>(shr64(v118, (2u64 as u32) % 64));
								v133 = cge_r(sub_r(v130, splat(1u32 as u32)), v92);
								v134 = and_r(v126, v133);
								v135 = bsl_w(v134, splat64(v25 as u64), v124);
								v136 = orr_r(v125, v134);
								v137 = bic_r(v126, v136);
								v138 = any(&v137);
								if v138 {
									v141 = sub_r(v92, v130);
									v144 = ne64(and_r(v118, splat64(2u64 as u64)), splat64(0u64 as u64));
									v145 = and_r(v137, v144);
									v146 = cat_w(v141, R([vdupq_n_u32(0); 8]));
									v147 = bsl_w(v145, v146, v135);
									v148 = orr_r(v136, v145);
									v149 = bic_r(v137, v148);
									v151 = ceq_r(v141, splat(0u32 as u32));
									v152 = and_r(v149, v151);
									v153 = bsl_w(v152, splat64(v25 as u64), v147);
									v154 = orr_r(v148, v152);
									v155 = bic_r(v149, v154);
									v157 = bsl_w(v155, orr_r(splat64(v84 as u64), v146), v153);
									v111 = v157;
									break 'b19;
								} else {
									v111 = v135;
									break 'b19;
								}
							} else {
								v111 = v124;
								break 'b19;
							}
						} else {
							v111 = splat64(v25 as u64);
							break 'b19;
						}
					}
					v112 = bsl_w(v88, v111, v75);
					(v74, v75) = (v88, v112);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		'b22: {
			v78 = lo::<8, 16>(v75);
			v80 = ceq_r(v78, splat(4294967295u32 as u32));
			v81 = bic_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b24: {
					v160 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v81, v18, v19, v21, 0u32, v78);
					v162 = v160;
					v165 = ne64(and_r(v162, splat64(1u64 as u64)), splat64(0u64 as u64));
					v166 = bic_r(v81, v165);
					v167 = any(&v166);
					if v167 {
						v173 = lo::<8, 16>(shr64(v162, (1u64 as u32) % 64));
						v175 = clt_r(v173, splat(1u32 as u32));
						v176 = bic_r(v166, v175);
						v178 = bsl_r(v166, bsl_r(v176, v173, splat(1u32 as u32)), splat(1u32 as u32));
						v181 = v178;
						break 'b24;
					} else {
						v181 = splat(1u32 as u32);
						break 'b24;
					}
				}
				'b31: {
					v182 = add_r(v78, v181);
					v183 = add_r(v78, splat(1u32 as u32));
					v185 = clt_r(v182, v183);
					v186 = bic_r(v81, v185);
					v187 = bsl_r(v186, v182, v183);
					v189 = false;
					if v189 {
						v198 = 16u32;
						break 'b31;
					} else {
						v196 = (((v19.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v198 = v196;
						break 'b31;
					}
				}
				'b34: {
					v200 = clt_r(v187, splat(v198 as u32));
					v201 = bic_r(v81, v200);
					v202 = bsl_r(v201, splat(v198 as u32), v187);
					v204 = clt_r(v202, v183);
					v205 = bic_r(v81, v204);
					v206 = bsl_r(v205, v202, v183);
					v207 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v81, v18, v19, v21, 0u32, a1);
					v209 = v207;
					v212 = ne64(and_r(v209, splat64(1u64 as u64)), splat64(0u64 as u64));
					v213 = bic_r(v81, v212);
					v214 = any(&v213);
					if v214 {
						v217 = lo::<8, 16>(shr64(v209, (1u64 as u32) % 64));
						v219 = clt_r(v217, splat(1u32 as u32));
						v220 = bic_r(v213, v219);
						v222 = bsl_r(v213, bsl_r(v220, v217, splat(1u32 as u32)), splat(1u32 as u32));
						v225 = v222;
						break 'b34;
					} else {
						v225 = splat(1u32 as u32);
						break 'b34;
					}
				}
				'b37: {
					v226 = add_r(a1, v225);
					v227 = add_r(a1, splat(1u32 as u32));
					v229 = clt_r(v226, v227);
					v230 = bic_r(v81, v229);
					v231 = bsl_r(v230, v226, v227);
					if v189 {
						v240 = 16u32;
						break 'b37;
					} else {
						v238 = (((v19.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v240 = v238;
						break 'b37;
					}
				}
				v242 = clt_r(v231, splat(v240 as u32));
				v243 = bic_r(v81, v242);
				v244 = bsl_r(v243, splat(v240 as u32), v231);
				v246 = clt_r(v244, v227);
				v247 = bic_r(v81, v246);
				v248 = bsl_r(v247, v244, v227);
				v250 = clt_r(v248, v206);
				v251 = bic_r(v81, v250);
				v253 = bsl_r(v81, bsl_r(v251, splat(4294967295u32 as u32), v248), splat(4294967295u32 as u32));
				v170 = v253;
				break 'b22;
			} else {
				v170 = splat(4294967295u32 as u32);
				break 'b22;
			}
		}
		return v170;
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
	let mut v24: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: R<8>;
	let mut v41: u32;
	let mut v42: R<8>;
	let mut v47: u32;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<16>;
	let mut v57: R<8>;
	let mut v60: R<8>;
	let mut v65: u32;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: bool;
	let mut v73: bool;
	let mut v76: R<8>;
	let mut v85: u32;
	let mut v83: u32;
	let mut v94: u32;
	let mut v92: u32;
	let mut v95: R<8>;
	let mut v96: u64;
	let mut v98: R<16>;
	let mut v102: R<8>;
	let mut v103: R<16>;
	let mut v106: R<16>;
	let mut v108: u64;
	let mut v110: R<8>;
	let mut v111: R<8>;
	let mut v113: R<16>;
	let mut v117: R<8>;
	let mut v118: R<16>;
	let mut v121: R<16>;
	let mut v123: R<8>;
	let mut v132: u32;
	let mut v130: u32;
	let mut v135: R<8>;
	let mut v137: R<8>;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v141: R<8>;
	let mut v143: R<8>;
	let mut v144: R<8>;
	let mut v145: bool;
	let mut v149: R<8>;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: u64;
	let mut v156: R<16>;
	let mut v159: R<8>;
	let mut v172: R<16>;
	let mut v161: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: u64;
	let mut v168: R<16>;
	let mut v179: R<8>;
	let mut v180: R<16>;
	let mut v175: R<8>;
	let mut v185: R<16>;
	let mut v198: R<8>;
	let mut v199: R<16>;
	let mut v187: R<8>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: u64;
	let mut v194: R<16>;
	let mut v202: R<8>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: bool;
	let mut v210: R<8>;
	let mut v211: R<8>;
	let mut v212: bool;
	let mut v207: R<8>;
	let mut v215: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v224: R<16>;
	let mut v225: u64;
	let mut v226: R<16>;
	let mut v227: R<16>;
	let mut v230: R<16>;
	let mut v232: R<16>;
	let mut v234: R<16>;
	let mut v238: R<16>;
	let mut v239: R<8>;
	let mut v241: R<8>;
	let mut v242: R<8>;
	let mut v250: R<16>;
	let mut v251: R<16>;
	let mut v254: R<8>;
	let mut v258: R<8>;
	let mut v268: u32;
	let mut v266: u32;
	let mut v270: u32;
	let mut v273: R<8>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v279: R<16>;
	let mut v283: R<16>;
	let mut v313: R<8>;
	let mut v314: R<16>;
	let mut v286: R<8>;
	let mut v288: R<8>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v297: R<16>;
	let mut v299: R<8>;
	let mut v300: R<8>;
	let mut v301: u64;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v324: u32;
	let mut v322: u32;
	let mut v328: R<8>;
	'b5: {
		v11 = k;
		v24 = 0u64;
		v32 = (cx.fp as u64 + 0);
		{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v11)] as *const u8, (v32 as u64) as *mut u8, 152); }
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v35 = v32.wrapping_add(16u64);
		v36 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v41 = (((v35.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v42 = mul_r(v36, splat(v41 as u32));
		v47 = (((v35.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v48 = add_r(v42, splat(v47 as u32));
		v49 = and_r(a1, splat(1023u32 as u32));
		v50 = cat_w(v48, R([vdupq_n_u32(0); 8]));
		v57 = lda_u8(add64(splat64(v34 as u64), add64(v50, cat_w(v49, R([vdupq_n_u32(0); 8])))), v11);
		v60 = lo::<8, 16>(and_r(cat_w(v57, R([vdupq_n_u32(0); 8])), splat64(255u64 as u64)));
		v65 = (((v35.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v67 = clt_r(v60, splat(v65 as u32));
		v68 = and_r(v11, v67);
		v69 = bic_r(v11, v68);
		v70 = any(&v69);
		if v70 {
			'b6: {
				v73 = false;
				if v73 {
					v85 = 16u32;
					break 'b6;
				} else {
					v83 = (((v35.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v85 = v83;
					break 'b6;
				}
			}
			'b9: {
				if v73 {
					v94 = 16u32;
					break 'b9;
				} else {
					v92 = (((v35.wrapping_add((((60u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = v92;
					break 'b9;
				}
			}
			'b12: {
				v95 = mul_r(v36, splat(4u32 as u32));
				v96 = (v94 as u64);
				v98 = add64(splat64(v96 as u64), cat_w(v95, R([vdupq_n_u32(0); 8])));
				if v70 {
					v102 = ld_u32((0u64.wrapping_add((v96 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v69, v95), 1);
					v103 = cat_w(v102, R([vdupq_n_u32(0); 8]));
					v106 = v103;
					break 'b12;
				} else {
					v106 = splat64(v24 as u64);
					break 'b12;
				}
			}
			'b15: {
				v108 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v110 = lo::<8, 16>(and_r(v106, splat64(v108 as u64)));
				v111 = add_r(v95, splat(4u32 as u32));
				v113 = add64(splat64(v96 as u64), cat_w(v111, R([vdupq_n_u32(0); 8])));
				if v70 {
					v117 = ld_u32((0u64.wrapping_add((v96 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v69, v111), 1);
					v118 = cat_w(v117, R([vdupq_n_u32(0); 8]));
					v121 = v118;
					break 'b15;
				} else {
					v121 = splat64(v24 as u64);
					break 'b15;
				}
			}
			'b18: {
				v123 = lo::<8, 16>(and_r(v121, splat64(v108 as u64)));
				if v73 {
					v132 = 16u32;
					break 'b18;
				} else {
					v130 = (((v35.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v132 = v130;
					break 'b18;
				}
			}
			'b23: {
				v135 = sub_r(splat(v132.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v95);
				v137 = clt_r(splat(4u32 as u32), v135);
				v138 = bic_r(v69, v137);
				v139 = bsl_r(v138, v135, splat(4u32 as u32));
				v141 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v143 = ceq_r(v141, splat(0u32 as u32));
				v144 = bic_r(v69, v143);
				v145 = any(&v144);
				if v145 {
					'b26: {
						v149 = add_r(v110, mul_r(splat(2u32 as u32), sub_r(v141, splat(1u32 as u32))));
						v151 = clt_r(v149, v123);
						v152 = bic_r(v144, v151);
						v153 = bsl_r(v152, v123, v149);
						v154 = (v85 as u64);
						v156 = add64(splat64(v154 as u64), cat_w(v153, R([vdupq_n_u32(0); 8])));
						if v145 {
							if v145 {
								v179 = ld_u16((0u64.wrapping_add((v154 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v144, v153), 1);
								v180 = cat_w(v179, R([vdupq_n_u32(0); 8]));
								v172 = v180;
								break 'b26;
							} else {
								v172 = splat64(v24 as u64);
								break 'b26;
							}
						} else {
							v172 = splat64(v24 as u64);
							break 'b26;
						}
					}
					v175 = bsl_r(v144, (lo::<8, 16>(and_r(v172, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v159 = v175;
					break 'b23;
				} else {
					v159 = splat(0u32 as u32);
					break 'b23;
				}
			}
			'b31: {
				v161 = add_r(v110, mul_r(splat(2u32 as u32), v141));
				v163 = clt_r(v161, v123);
				v164 = bic_r(v69, v163);
				v165 = bsl_r(v164, v123, v161);
				v166 = (v85 as u64);
				v168 = add64(splat64(v166 as u64), cat_w(v165, R([vdupq_n_u32(0); 8])));
				if v70 {
					if v70 {
						v198 = ld_u16((0u64.wrapping_add((v166 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v69, v165), 1);
						v199 = cat_w(v198, R([vdupq_n_u32(0); 8]));
						v185 = v199;
						break 'b31;
					} else {
						v185 = splat64(v24 as u64);
						break 'b31;
					}
				} else {
					v185 = splat64(v24 as u64);
					break 'b31;
				}
			}
			v187 = lo::<8, 16>(and_r(v185, splat64(65535u64 as u64)));
			v189 = add_r(v110, mul_r(splat(2u32 as u32), v139));
			v190 = and_r(a1, splat(255u32 as u32));
			v191 = (9259542123273814144u64 as u64);
			v194 = mul64(cat_w(v190, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v202, v203, v204) = (v69, v159, v159);
			'l32: loop {
				'b37: {
					v205 = any(&v202);
					if v205 {
						v210 = clt_r(v203, v187);
						v211 = and_r(v202, v210);
						v212 = any(&v211);
						if v212 {
							v215 = add_r(v189, v203);
							v217 = clt_r(v215, v123);
							v218 = bic_r(v211, v217);
							v219 = bsl_r(v218, v123, v215);
							v224 = ld_u64((0u64.wrapping_add((v166 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v211, v219), 1);
							v225 = (v191 as u64);
							v226 = orr_r(v224, splat64(v225 as u64));
							v227 = v194;
							v230 = sub64(v226, and_r(v227, splat64(((!v225)) as u64)));
							v232 = and_r(mvn_r(v224), v227);
							v234 = mvn_r(eor_r(v224, v227));
							v238 = and_r(splat64(v225 as u64), orr_r(v232, and_r(v234, mvn_r(v230))));
							v239 = sub_r(v187, v203);
							v241 = cge_r(v239, splat(8u32 as u32));
							v242 = bic_r(v211, v241);
							v250 = bsl_w(v242, and_r(v238, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v239), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v238);
							v251 = { let w0 = l64(v250); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v254 = bsl_r(v211, add_r(v204, (lo::<8, 16>(v251))), v204);
							if v212 {
								v258 = bsl_r(v211, add_r(v203, splat(8u32 as u32)), v203);
								(v202, v203, v204) = (v211, v258, v254);
								continue 'l32;
							} else {
								v207 = v254;
								break 'b37;
							}
						} else {
							v207 = v204;
							break 'b37;
						}
					} else {
						v207 = v204;
						break 'b37;
					}
				}
				'b42: {
					if v73 {
						v268 = 16u32;
						break 'b42;
					} else {
						v266 = (((v35.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v268 = v266;
						break 'b42;
					}
				}
				'b47: {
					v270 = (v268.wrapping_shr(16u32 as u32) & 15u32);
					v273 = add_r(v110, mul_r(splat(2u32 as u32), sub_r(v139, splat(1u32 as u32))));
					v275 = clt_r(v273, v123);
					v276 = bic_r(v69, v275);
					v277 = bsl_r(v276, v123, v273);
					v279 = add64(splat64(v166 as u64), cat_w(v277, R([vdupq_n_u32(0); 8])));
					if v70 {
						if v70 {
							v313 = ld_u16((0u64.wrapping_add((v166 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v69, v277), 1);
							v314 = cat_w(v313, R([vdupq_n_u32(0); 8]));
							v283 = v314;
							break 'b47;
						} else {
							v283 = splat64(v24 as u64);
							break 'b47;
						}
					} else {
						v283 = splat64(v24 as u64);
						break 'b47;
					}
				}
				'b50: {
					v286 = add_r(v189, (lo::<8, 16>(and_r(v283, splat64(65535u64 as u64)))));
					v288 = add_r(v286, mul_r(v207, splat(v270 as u32)));
					v290 = clt_r(v288, v123);
					v291 = bic_r(v69, v290);
					v292 = bsl_r(v291, v123, v288);
					v297 = ld_u64((0u64.wrapping_add((v166 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v69, v292), 1);
					v299 = splat(if ((v270 >= 8u32)) { u32::MAX } else { 0 });
					v300 = bic_r(v69, v299);
					v301 = (!0u64);
					v308 = lo::<8, 16>(and_r(v297, bsl_w(v300, splat64(1u64.wrapping_shl(((v270.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v301 as u64))));
					v309 = sub_r(v60, splat(v65 as u32));
					if v73 {
						v324 = 16u32;
						break 'b50;
					} else {
						v322 = (((v35.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v324 = v322;
						break 'b50;
					}
				}
				v328 = bsl_r(v69, add_r(add_r(splat(v65 as u32), mul_r(v309, splat(v324 as u32))), v308), v60);
				v76 = v328;
				break 'b5;
			}
		} else {
			v76 = v60;
			break 'b5;
		}
	}
	return v76;
}

/// `tape_parent`, called.
#[inline(never)]
unsafe fn b22_tape_parent(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v4: R<8>;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: u64;
	let mut v21: R<8>;
	let mut v22: bool;
	let mut v24: R<8>;
	let mut v25: R<16>;
	let mut v28: R<8>;
	let mut v29: R<8>;
	let mut v31: R<16>;
	let mut v32: R<8>;
	let mut v33: R<8>;
	let mut v34: bool;
	let mut v69: R<8>;
	let mut v70: R<16>;
	let mut v38: R<8>;
	let mut v41: R<8>;
	let mut v42: R<8>;
	let mut v43: R<16>;
	let mut v44: R<8>;
	let mut v45: R<8>;
	let mut v46: bool;
	let mut v71: bool;
	let mut v49: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v54: R<16>;
	let mut v55: R<16>;
	let mut v56: R<8>;
	let mut v57: R<8>;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v61: R<16>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v66: R<16>;
	let mut v75: u64;
	let mut v78: R<8>;
	let mut v79: R<8>;
	let mut v80: bool;
	let mut v83: R<8>;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v88: bool;
	let mut v91: R<8>;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: bool;
	let mut v102: R<16>;
	let mut v105: R<16>;
	let mut v109: R<16>;
	let mut v107: R<16>;
	let mut v103: R<16>;
	let mut v112: R<8>;
	let mut v113: R<8>;
	let mut v115: R<16>;
	let mut v116: R<8>;
	let mut v117: R<8>;
	let mut v118: bool;
	let mut v121: R<8>;
	let mut v124: R<8>;
	let mut v125: R<8>;
	let mut v126: R<16>;
	let mut v127: R<8>;
	let mut v128: R<8>;
	let mut v129: bool;
	let mut v132: R<8>;
	let mut v135: R<8>;
	let mut v136: R<8>;
	let mut v137: R<16>;
	let mut v138: R<16>;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v142: R<8>;
	let mut v143: R<8>;
	let mut v144: R<16>;
	let mut v145: R<8>;
	let mut v146: R<8>;
	let mut v148: R<16>;
	'b5: {
		v4 = k;
		v11 = (cx.fp as u64 + 0);
		{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v4)] as *const u8, (v11 as u64) as *mut u8, 152); }
		v13 = (((v11 as u64)) as *const u64).read_unaligned();
		v14 = v11.wrapping_add(16u64);
		v15 = (cx.fp as u64 + 8);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		v18 = ceq_r(a1, splat(0u32 as u32));
		v19 = and_r(v4, v18);
		v20 = (4294967295u32 as u64);
		v21 = bic_r(v4, v19);
		v22 = any(&v21);
		if v22 {
			v24 = sub_r(a1, splat(1u32 as u32));
			v25 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v21, v13, v14, v16, 0u32, v24);
			v28 = eq64(and_r(v25, splat64(1u64 as u64)), splat64(0u64 as u64));
			v29 = and_r(v21, v28);
			v31 = bsl_w(v29, cat_w(v24, R([vdupq_n_u32(0); 8])), splat64(v20 as u64));
			v32 = orr_r(v19, v29);
			v33 = bic_r(v21, v32);
			v34 = any(&v33);
			if v34 {
				v38 = lo::<8, 16>(shr64(v25, (2u64 as u32) % 64));
				v41 = cge_r(sub_r(v38, splat(1u32 as u32)), a1);
				v42 = and_r(v33, v41);
				v43 = bsl_w(v42, splat64(v20 as u64), v31);
				v44 = orr_r(v32, v42);
				v45 = bic_r(v33, v44);
				v46 = any(&v45);
				if v46 {
					v49 = sub_r(a1, v38);
					v52 = ne64(and_r(v25, splat64(2u64 as u64)), splat64(0u64 as u64));
					v53 = and_r(v45, v52);
					v54 = cat_w(v49, R([vdupq_n_u32(0); 8]));
					v55 = bsl_w(v53, v54, v43);
					v56 = orr_r(v44, v53);
					v57 = bic_r(v45, v56);
					v59 = ceq_r(v49, splat(0u32 as u32));
					v60 = and_r(v57, v59);
					v61 = bsl_w(v60, splat64(v20 as u64), v55);
					v62 = orr_r(v56, v60);
					v63 = bic_r(v57, v62);
					v66 = bsl_w(v63, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v54), v61);
					(v69, v70) = (v4, v66);
					break 'b5;
				} else {
					(v69, v70) = (v4, v43);
					break 'b5;
				}
			} else {
				(v69, v70) = (v4, v31);
				break 'b5;
			}
		} else {
			(v69, v70) = (v4, splat64(v20 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v71 = any(&v69);
			if v71 {
				v75 = 1u64.wrapping_shl(32u64 as u32);
				v78 = ne64(and_r(v70, splat64(v75 as u64)), splat64(0u64 as u64));
				v79 = and_r(v69, v78);
				v80 = any(&v79);
				if v80 {
					'b17: {
						v83 = lo::<8, 16>(v70);
						v85 = ceq_r(v83, splat(0u32 as u32));
						v86 = and_r(v79, v85);
						v87 = bic_r(v79, v86);
						v88 = any(&v87);
						if v88 {
							'b18: {
								v91 = sub_r(v83, splat(1u32 as u32));
								v93 = splat(if ((v13 == v13)) { u32::MAX } else { 0 });
								v94 = bic_r(v87, v93);
								v96 = splat(if ((v14 == v14)) { u32::MAX } else { 0 });
								v97 = bic_r(v87, v96);
								v98 = orr_r(v94, v97);
								v99 = any(&v98);
								if v99 {
									v105 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v87, v13, v14, v16, 0u32, v91);
									v109 = v105;
									break 'b18;
								} else {
									v107 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v87, v13, v14, v16, 0u32, v91);
									v109 = v107;
									break 'b18;
								}
							}
							v112 = eq64(and_r(v109, splat64(1u64 as u64)), splat64(0u64 as u64));
							v113 = and_r(v87, v112);
							v115 = bsl_w(v113, cat_w(v91, R([vdupq_n_u32(0); 8])), splat64(v20 as u64));
							v116 = orr_r(v86, v113);
							v117 = bic_r(v87, v116);
							v118 = any(&v117);
							if v118 {
								v121 = lo::<8, 16>(shr64(v109, (2u64 as u32) % 64));
								v124 = cge_r(sub_r(v121, splat(1u32 as u32)), v83);
								v125 = and_r(v117, v124);
								v126 = bsl_w(v125, splat64(v20 as u64), v115);
								v127 = orr_r(v116, v125);
								v128 = bic_r(v117, v127);
								v129 = any(&v128);
								if v129 {
									v132 = sub_r(v83, v121);
									v135 = ne64(and_r(v109, splat64(2u64 as u64)), splat64(0u64 as u64));
									v136 = and_r(v128, v135);
									v137 = cat_w(v132, R([vdupq_n_u32(0); 8]));
									v138 = bsl_w(v136, v137, v126);
									v139 = orr_r(v127, v136);
									v140 = bic_r(v128, v139);
									v142 = ceq_r(v132, splat(0u32 as u32));
									v143 = and_r(v140, v142);
									v144 = bsl_w(v143, splat64(v20 as u64), v138);
									v145 = orr_r(v139, v143);
									v146 = bic_r(v140, v145);
									v148 = bsl_w(v146, orr_r(splat64(v75 as u64), v137), v144);
									v102 = v148;
									break 'b17;
								} else {
									v102 = v126;
									break 'b17;
								}
							} else {
								v102 = v115;
								break 'b17;
							}
						} else {
							v102 = splat64(v20 as u64);
							break 'b17;
						}
					}
					v103 = bsl_w(v79, v102, v70);
					(v69, v70) = (v79, v103);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		return (lo::<8, 16>(v70));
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
	let mut v26: u64;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: R<8>;
	let mut v47: u32;
	let mut v48: R<8>;
	let mut v53: u32;
	let mut v54: R<8>;
	let mut v73: R<8>;
	let mut v62: u32;
	let mut v64: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v70: u32;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: u64;
	let mut v82: u64;
	let mut v84: R<8>;
	let mut v85: R<16>;
	let mut v92: R<16>;
	let mut v95: R<16>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: bool;
	let mut v109: u32;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v118: bool;
	let mut v121: R<16>;
	let mut v111: R<8>;
	let mut v131: u32;
	let mut v129: u32;
	let mut v132: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v144: u32;
	let mut v142: u32;
	let mut v145: R<8>;
	let mut v146: u64;
	let mut v148: R<16>;
	let mut v152: R<8>;
	let mut v153: R<16>;
	let mut v156: R<16>;
	let mut v158: u64;
	let mut v160: R<8>;
	let mut v161: R<8>;
	let mut v163: R<16>;
	let mut v167: R<8>;
	let mut v168: R<16>;
	let mut v171: R<16>;
	let mut v173: R<8>;
	let mut v175: bool;
	let mut v184: u32;
	let mut v182: u32;
	let mut v187: R<8>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v193: R<8>;
	let mut v195: R<8>;
	let mut v196: R<8>;
	let mut v197: bool;
	let mut v201: R<8>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: u64;
	let mut v208: R<16>;
	let mut v211: R<8>;
	let mut v224: R<16>;
	let mut v213: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: u64;
	let mut v220: R<16>;
	let mut v231: R<8>;
	let mut v232: R<16>;
	let mut v227: R<8>;
	let mut v237: R<16>;
	let mut v250: R<8>;
	let mut v251: R<16>;
	let mut v239: R<8>;
	let mut v241: R<8>;
	let mut v242: R<8>;
	let mut v243: u64;
	let mut v246: R<16>;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: bool;
	let mut v262: R<8>;
	let mut v263: R<8>;
	let mut v264: bool;
	let mut v259: R<8>;
	let mut v267: R<8>;
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v276: R<16>;
	let mut v277: u64;
	let mut v278: R<16>;
	let mut v279: R<16>;
	let mut v282: R<16>;
	let mut v284: R<16>;
	let mut v286: R<16>;
	let mut v290: R<16>;
	let mut v291: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v302: R<16>;
	let mut v303: R<16>;
	let mut v306: R<8>;
	let mut v310: R<8>;
	let mut v320: u32;
	let mut v318: u32;
	let mut v324: u32;
	let mut v327: R<8>;
	let mut v329: R<8>;
	let mut v330: R<8>;
	let mut v331: R<8>;
	let mut v333: R<16>;
	let mut v337: R<16>;
	let mut v364: R<8>;
	let mut v365: R<16>;
	let mut v340: R<8>;
	let mut v342: R<8>;
	let mut v344: R<8>;
	let mut v345: R<8>;
	let mut v346: R<8>;
	let mut v351: R<16>;
	let mut v353: R<8>;
	let mut v354: R<8>;
	let mut v360: R<16>;
	'b3: {
		v10 = k;
		v26 = 0u64;
		v37 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v37.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v41 = 1u32.wrapping_add(a3);
		v42 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v47 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v48 = mul_r(v42, splat(v47 as u32));
		v53 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v54 = add_r(v48, splat(v53 as u32));
		if ((v41 == 0u32)) {
			v73 = v54;
			break 'b3;
		} else {
			'b8: {
				v62 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v64 = sub_r(splat(v62 as u32), R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v66 = clt_r(v64, splat(1024u32 as u32));
				v67 = bic_r(v10, v66);
				v68 = bsl_r(v67, splat(1024u32 as u32), v64);
				v70 = 20u32.wrapping_add(4u32.wrapping_mul(v41));
				if ((v70 == 12u32)) {
					v109 = 16u32;
					break 'b8;
				} else {
					v107 = (((a1.wrapping_add((((v70.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = v107;
					break 'b8;
				}
			}
			v111 = add_r(v54, mul_r(v68, splat(v109 as u32)));
			v73 = v111;
			break 'b3;
		}
	}
	'b11: {
		v75 = splat(if ((v40 >= 8u32)) { u32::MAX } else { 0 });
		v76 = bic_r(v10, v75);
		v77 = (!0u64);
		v82 = if any(&v76) { 1u64.wrapping_shl(((v40.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) } else { v77 };
		v84 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v40 as u32));
		v85 = cat_w(v73, R([vdupq_n_u32(0); 8]));
		v92 = lda_u64(add64(splat64(a0 as u64), add64(v85, cat_w(v84, R([vdupq_n_u32(0); 8])))), v10);
		v95 = and_r(v92, splat64(v82 as u64));
		v97 = eq64(v95, splat64(v82 as u64));
		v98 = and_r(v10, v97);
		v99 = bic_r(v10, v97);
		v100 = any(&v98);
		if v100 {
			'b12: {
				v114 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v115 = 44u32.wrapping_add(v114);
				v116 = (v115 == 12u32);
				v118 = v116;
				if v118 {
					v131 = 16u32;
					break 'b12;
				} else {
					v129 = (((a1.wrapping_add((((v115.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v131 = v129;
					break 'b12;
				}
			}
			'b15: {
				v132 = 60u32.wrapping_add(v114);
				v133 = (v132 == 12u32);
				v135 = v133;
				if v135 {
					v144 = 16u32;
					break 'b15;
				} else {
					v142 = (((a1.wrapping_add((((v132.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v144 = v142;
					break 'b15;
				}
			}
			'b18: {
				v145 = mul_r(v42, splat(4u32 as u32));
				v146 = (v144 as u64);
				v148 = add64(splat64(v146 as u64), cat_w(v145, R([vdupq_n_u32(0); 8])));
				if v100 {
					v152 = ld_u32((0u64.wrapping_add((v146 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v145), 1);
					v153 = cat_w(v152, R([vdupq_n_u32(0); 8]));
					v156 = v153;
					break 'b18;
				} else {
					v156 = splat64(v26 as u64);
					break 'b18;
				}
			}
			'b21: {
				v158 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v160 = lo::<8, 16>(and_r(v156, splat64(v158 as u64)));
				v161 = add_r(v145, splat(4u32 as u32));
				v163 = add64(splat64(v146 as u64), cat_w(v161, R([vdupq_n_u32(0); 8])));
				if v100 {
					v167 = ld_u32((0u64.wrapping_add((v146 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v161), 1);
					v168 = cat_w(v167, R([vdupq_n_u32(0); 8]));
					v171 = v168;
					break 'b21;
				} else {
					v171 = splat64(v26 as u64);
					break 'b21;
				}
			}
			'b24: {
				v173 = lo::<8, 16>(and_r(v171, splat64(v158 as u64)));
				v175 = false;
				if v175 {
					v184 = 16u32;
					break 'b24;
				} else {
					v182 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v184 = v182;
					break 'b24;
				}
			}
			'b29: {
				v187 = sub_r(splat(v184.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v145);
				v189 = clt_r(splat(4u32 as u32), v187);
				v190 = bic_r(v98, v189);
				v191 = bsl_r(v190, v187, splat(4u32 as u32));
				v193 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v195 = ceq_r(v193, splat(0u32 as u32));
				v196 = bic_r(v98, v195);
				v197 = any(&v196);
				if v197 {
					'b32: {
						v201 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v193, splat(1u32 as u32))));
						v203 = clt_r(v201, v173);
						v204 = bic_r(v196, v203);
						v205 = bsl_r(v204, v173, v201);
						v206 = (v131 as u64);
						v208 = add64(splat64(v206 as u64), cat_w(v205, R([vdupq_n_u32(0); 8])));
						if v197 {
							if v197 {
								v231 = ld_u16((0u64.wrapping_add((v206 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v196, v205), 1);
								v232 = cat_w(v231, R([vdupq_n_u32(0); 8]));
								v224 = v232;
								break 'b32;
							} else {
								v224 = splat64(v26 as u64);
								break 'b32;
							}
						} else {
							v224 = splat64(v26 as u64);
							break 'b32;
						}
					}
					v227 = bsl_r(v196, (lo::<8, 16>(and_r(v224, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v211 = v227;
					break 'b29;
				} else {
					v211 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v213 = add_r(v160, mul_r(splat(2u32 as u32), v193));
				v215 = clt_r(v213, v173);
				v216 = bic_r(v98, v215);
				v217 = bsl_r(v216, v173, v213);
				v218 = (v131 as u64);
				v220 = add64(splat64(v218 as u64), cat_w(v217, R([vdupq_n_u32(0); 8])));
				if v100 {
					if v100 {
						v250 = ld_u16((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v217), 1);
						v251 = cat_w(v250, R([vdupq_n_u32(0); 8]));
						v237 = v251;
						break 'b37;
					} else {
						v237 = splat64(v26 as u64);
						break 'b37;
					}
				} else {
					v237 = splat64(v26 as u64);
					break 'b37;
				}
			}
			v239 = lo::<8, 16>(and_r(v237, splat64(65535u64 as u64)));
			v241 = add_r(v160, mul_r(splat(2u32 as u32), v191));
			v242 = and_r(a4, splat(255u32 as u32));
			v243 = (9259542123273814144u64 as u64);
			v246 = mul64(cat_w(v242, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v254, v255, v256) = (v98, v211, v211);
			'l38: loop {
				'b43: {
					v257 = any(&v254);
					if v257 {
						v262 = clt_r(v255, v239);
						v263 = and_r(v254, v262);
						v264 = any(&v263);
						if v264 {
							v267 = add_r(v241, v255);
							v269 = clt_r(v267, v173);
							v270 = bic_r(v263, v269);
							v271 = bsl_r(v270, v173, v267);
							v276 = ld_u64((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v263, v271), 1);
							v277 = (v243 as u64);
							v278 = orr_r(v276, splat64(v277 as u64));
							v279 = v246;
							v282 = sub64(v278, and_r(v279, splat64(((!v277)) as u64)));
							v284 = and_r(mvn_r(v276), v279);
							v286 = mvn_r(eor_r(v276, v279));
							v290 = and_r(splat64(v277 as u64), orr_r(v284, and_r(v286, mvn_r(v282))));
							v291 = sub_r(v239, v255);
							v293 = cge_r(v291, splat(8u32 as u32));
							v294 = bic_r(v263, v293);
							v302 = bsl_w(v294, and_r(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v291), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v290);
							v303 = { let w0 = l64(v302); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v306 = bsl_r(v263, add_r(v256, (lo::<8, 16>(v303))), v256);
							if v264 {
								v310 = bsl_r(v263, add_r(v255, splat(8u32 as u32)), v255);
								(v254, v255, v256) = (v263, v310, v306);
								continue 'l38;
							} else {
								v259 = v306;
								break 'b43;
							}
						} else {
							v259 = v256;
							break 'b43;
						}
					} else {
						v259 = v256;
						break 'b43;
					}
				}
				'b48: {
					if v175 {
						v320 = 16u32;
						break 'b48;
					} else {
						v318 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v320 = v318;
						break 'b48;
					}
				}
				'b53: {
					v324 = (v320.wrapping_shr(((v114.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v327 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v191, splat(1u32 as u32))));
					v329 = clt_r(v327, v173);
					v330 = bic_r(v98, v329);
					v331 = bsl_r(v330, v173, v327);
					v333 = add64(splat64(v218 as u64), cat_w(v331, R([vdupq_n_u32(0); 8])));
					if v100 {
						if v100 {
							v364 = ld_u16((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v331), 1);
							v365 = cat_w(v364, R([vdupq_n_u32(0); 8]));
							v337 = v365;
							break 'b53;
						} else {
							v337 = splat64(v26 as u64);
							break 'b53;
						}
					} else {
						v337 = splat64(v26 as u64);
						break 'b53;
					}
				}
				v340 = add_r(v241, (lo::<8, 16>(and_r(v337, splat64(65535u64 as u64)))));
				v342 = add_r(v340, mul_r(v259, splat(v324 as u32)));
				v344 = clt_r(v342, v173);
				v345 = bic_r(v98, v344);
				v346 = bsl_r(v345, v173, v342);
				v351 = ld_u64((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v346), 1);
				v353 = splat(if ((v324 >= 8u32)) { u32::MAX } else { 0 });
				v354 = bic_r(v98, v353);
				v360 = and_r(v351, bsl_w(v354, splat64(1u64.wrapping_shl(((v324.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v77 as u64)));
				v121 = v360;
				break 'b11;
			}
		} else {
			v121 = splat64(v26 as u64);
			break 'b11;
		}
	}
	return bsl_w(v99, v95, v121);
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
	let mut v38: u64;
	let mut v56: bool;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v93: R<8>;
	let mut v94: R<16>;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: R<16>;
	let mut v121: R<16>;
	let mut v124: u64;
	let mut v130: R<16>;
	let mut v132: R<16>;
	let mut v83: u32;
	let mut v88: u32;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: bool;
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
	let mut v146: R<16>;
	let mut v147: R<16>;
	let mut v148: R<16>;
	let mut v150: R<8>;
	let mut v151: R<16>;
	let mut v152: R<16>;
	let mut v153: u64;
	let mut v155: u32;
	let mut v157: R<8>;
	let mut v158: R<8>;
	let mut v159: bool;
	let mut v186: R<16>;
	let mut v187: u64;
	let mut v188: R<16>;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: u64;
	let mut v196: R<8>;
	let mut v197: u64;
	let mut v198: R<8>;
	let mut v201: R<16>;
	let mut v205: R<16>;
	let mut v203: bool;
	let mut v206: R<8>;
	let mut v210: R<16>;
	let mut v212: R<16>;
	let mut v213: u64;
	let mut v217: R<16>;
	let mut v219: R<16>;
	let mut v223: R<8>;
	let mut v224: R<8>;
	let mut v226: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: bool;
	let mut v233: R<16>;
	let mut v234: u64;
	let mut v236: u32;
	let mut v238: R<8>;
	let mut v239: R<8>;
	let mut v240: bool;
	let mut v457: R<8>;
	let mut v459: R<8>;
	let mut v460: R<8>;
	let mut v462: R<8>;
	let mut v463: R<8>;
	let mut v464: R<8>;
	let mut v465: R<8>;
	let mut v466: bool;
	let mut v244: R<16>;
	let mut v245: u64;
	let mut v246: R<16>;
	let mut v247: u64;
	let mut v249: u32;
	let mut v252: R<16>;
	let mut v253: R<8>;
	let mut v256: R<8>;
	let mut v257: R<16>;
	let mut v469: R<8>;
	let mut v471: R<8>;
	let mut v472: R<8>;
	let mut v473: R<8>;
	let mut v258: R<8>;
	let mut v261: R<16>;
	let mut v263: bool;
	let mut v476: R<8>;
	let mut v477: R<8>;
	let mut v478: R<8>;
	let mut v265: R<16>;
	let mut v266: u64;
	let mut v268: u32;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v272: bool;
	let mut v479: bool;
	let mut v276: R<16>;
	let mut v277: u64;
	let mut v278: R<16>;
	let mut v279: u64;
	let mut v281: u32;
	let mut v284: R<16>;
	let mut v285: R<8>;
	let mut v288: R<8>;
	let mut v289: R<16>;
	let mut v488: R<8>;
	let mut v489: R<8>;
	let mut v290: R<8>;
	let mut v490: R<16>;
	let mut v495: R<8>;
	let mut v496: bool;
	let mut v498: R<8>;
	let mut v512: R<8>;
	let mut v513: R<8>;
	let mut v514: R<8>;
	let mut v293: R<16>;
	let mut v295: bool;
	let mut v503: R<8>;
	let mut v515: bool;
	let mut v297: R<16>;
	let mut v298: u64;
	let mut v300: u32;
	let mut v302: R<8>;
	let mut v303: R<8>;
	let mut v304: bool;
	let mut v506: u32;
	let mut v522: R<8>;
	let mut v523: R<8>;
	let mut v524: bool;
	let mut v517: R<8>;
	let mut v308: R<16>;
	let mut v309: u64;
	let mut v310: R<16>;
	let mut v311: u64;
	let mut v313: u32;
	let mut v316: R<16>;
	let mut v317: R<8>;
	let mut v320: R<8>;
	let mut v321: R<16>;
	let mut v527: R<8>;
	let mut v528: u64;
	let mut v530: R<8>;
	let mut v531: R<8>;
	let mut v532: bool;
	let mut v518: R<8>;
	let mut v519: bool;
	let mut v322: R<8>;
	let mut v535: R<16>;
	let mut v539: R<16>;
	let mut v537: R<16>;
	let mut v325: R<16>;
	let mut v327: bool;
	let mut v868: u32;
	let mut v873: i32;
	let mut v486: bool;
	let mut v329: R<16>;
	let mut v330: u64;
	let mut v332: u32;
	let mut v334: R<8>;
	let mut v335: R<8>;
	let mut v336: bool;
	let mut v541: R<8>;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v549: R<8>;
	let mut v853: u32;
	let mut v898: R<8>;
	let mut v340: R<16>;
	let mut v341: u64;
	let mut v342: R<16>;
	let mut v343: u64;
	let mut v345: u32;
	let mut v348: R<16>;
	let mut v349: R<8>;
	let mut v352: R<8>;
	let mut v353: R<16>;
	let mut v544: u32;
	let mut v545: u32;
	let mut v546: u32;
	let mut v550: R<8>;
	let mut v551: bool;
	let mut v857: R<8>;
	let mut v860: R<16>;
	let mut v861: R<16>;
	let mut v863: u64;
	let mut v865: R<8>;
	let mut v901: u32;
	let mut v354: R<8>;
	let mut v556: bool;
	let mut v848: R<8>;
	let mut v879: u32;
	let mut v357: R<16>;
	let mut v359: bool;
	let mut v561: u32;
	let mut v562: u32;
	let mut v563: u32;
	let mut v567: R<8>;
	let mut v882: bool;
	let mut v361: R<16>;
	let mut v362: u64;
	let mut v364: u32;
	let mut v366: R<8>;
	let mut v367: R<8>;
	let mut v368: bool;
	let mut v571: R<8>;
	let mut v574: R<8>;
	let mut v578: R<8>;
	let mut v579: R<8>;
	let mut v568: R<8>;
	let mut v569: bool;
	let mut v887: R<8>;
	let mut v890: R<8>;
	let mut v372: R<16>;
	let mut v373: u64;
	let mut v374: R<16>;
	let mut v375: u64;
	let mut v377: u32;
	let mut v380: R<16>;
	let mut v381: R<8>;
	let mut v384: R<8>;
	let mut v385: R<16>;
	let mut v580: bool;
	let mut v583: R<8>;
	let mut v586: R<8>;
	let mut v838: R<8>;
	let mut v892: i32;
	let mut v386: R<8>;
	let mut v826: R<16>;
	let mut v829: R<16>;
	let mut v831: R<8>;
	let mut v832: R<8>;
	let mut v590: u32;
	let mut v591: u32;
	let mut v592: R<16>;
	let mut v593: R<8>;
	let mut v596: R<8>;
	let mut v597: R<8>;
	let mut v598: R<8>;
	let mut v599: R<8>;
	let mut v604: R<8>;
	let mut v841: u32;
	let mut v389: R<16>;
	let mut v391: bool;
	let mut v608: u64;
	let mut v610: R<8>;
	let mut v611: R<8>;
	let mut v612: bool;
	let mut v393: R<16>;
	let mut v394: u64;
	let mut v396: u32;
	let mut v398: R<8>;
	let mut v399: R<8>;
	let mut v400: bool;
	let mut v616: R<8>;
	let mut v620: R<8>;
	let mut v618: R<8>;
	let mut v624: R<8>;
	let mut v625: u64;
	let mut v627: R<8>;
	let mut v628: R<8>;
	let mut v629: bool;
	let mut v404: R<16>;
	let mut v405: u64;
	let mut v406: R<16>;
	let mut v407: u64;
	let mut v409: u32;
	let mut v412: R<16>;
	let mut v413: R<8>;
	let mut v416: R<8>;
	let mut v417: R<16>;
	let mut v622: R<8>;
	let mut v633: R<8>;
	let mut v637: R<8>;
	let mut v635: R<8>;
	let mut v694: R<8>;
	let mut v695: u64;
	let mut v697: R<8>;
	let mut v698: R<8>;
	let mut v699: bool;
	let mut v418: R<8>;
	let mut v703: R<8>;
	let mut v707: R<8>;
	let mut v705: R<8>;
	let mut v764: u64;
	let mut v766: R<8>;
	let mut v767: R<8>;
	let mut v768: bool;
	let mut v770: R<8>;
	let mut v780: R<8>;
	let mut v781: R<8>;
	let mut v782: R<8>;
	let mut v783: R<8>;
	let mut v421: R<16>;
	let mut v423: bool;
	let mut v639: R<8>;
	let mut v643: R<8>;
	let mut v644: R<8>;
	let mut v645: R<8>;
	let mut v646: R<8>;
	let mut v641: R<8>;
	let mut v772: R<8>;
	let mut v776: R<8>;
	let mut v774: R<8>;
	let mut v784: bool;
	let mut v425: R<16>;
	let mut v426: u64;
	let mut v428: u32;
	let mut v430: R<8>;
	let mut v431: R<8>;
	let mut v432: bool;
	let mut v647: bool;
	let mut v709: R<8>;
	let mut v713: R<8>;
	let mut v714: R<8>;
	let mut v715: R<8>;
	let mut v716: R<8>;
	let mut v711: R<8>;
	let mut v778: R<8>;
	let mut v790: R<8>;
	let mut v793: R<8>;
	let mut v794: R<8>;
	let mut v795: bool;
	let mut v786: R<8>;
	let mut v436: R<16>;
	let mut v437: u64;
	let mut v438: R<16>;
	let mut v439: u64;
	let mut v441: u32;
	let mut v444: R<16>;
	let mut v445: R<8>;
	let mut v448: R<8>;
	let mut v449: R<16>;
	let mut v653: R<8>;
	let mut v654: R<8>;
	let mut v655: bool;
	let mut v649: R<8>;
	let mut v717: bool;
	let mut v798: R<16>;
	let mut v801: R<16>;
	let mut v802: R<8>;
	let mut v805: R<8>;
	let mut v806: R<8>;
	let mut v807: R<8>;
	let mut v808: R<8>;
	let mut v809: R<8>;
	let mut v810: R<8>;
	let mut v811: R<8>;
	let mut v814: R<8>;
	let mut v815: R<8>;
	let mut v816: R<8>;
	let mut v817: R<8>;
	let mut v818: R<8>;
	let mut v819: bool;
	let mut v787: R<8>;
	let mut v450: R<8>;
	let mut v658: u64;
	let mut v660: R<8>;
	let mut v661: R<8>;
	let mut v662: bool;
	let mut v650: R<8>;
	let mut v723: R<8>;
	let mut v724: R<8>;
	let mut v725: bool;
	let mut v719: R<8>;
	let mut v823: R<8>;
	let mut v453: R<16>;
	let mut v455: R<16>;
	let mut v665: R<8>;
	let mut v669: R<8>;
	let mut v667: R<8>;
	let mut v728: u64;
	let mut v730: R<8>;
	let mut v731: R<8>;
	let mut v732: bool;
	let mut v720: R<8>;
	let mut v672: R<8>;
	let mut v673: R<8>;
	let mut v674: R<8>;
	let mut v675: R<8>;
	let mut v676: R<8>;
	let mut v677: R<8>;
	let mut v678: bool;
	let mut v735: R<8>;
	let mut v739: R<8>;
	let mut v737: R<8>;
	let mut v680: u64;
	let mut v682: R<8>;
	let mut v683: R<8>;
	let mut v684: bool;
	let mut v742: R<8>;
	let mut v743: R<8>;
	let mut v744: R<8>;
	let mut v745: R<8>;
	let mut v746: R<8>;
	let mut v747: R<8>;
	let mut v748: bool;
	let mut v687: R<8>;
	let mut v691: R<8>;
	let mut v689: R<8>;
	let mut v750: u64;
	let mut v752: R<8>;
	let mut v753: R<8>;
	let mut v754: bool;
	let mut v692: R<8>;
	let mut v757: R<8>;
	let mut v761: R<8>;
	let mut v759: R<8>;
	let mut v762: R<8>;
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
		v38 = 0u64;
		v56 = false;
		v58 = (((v13.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v13.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v13.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v23 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v23.wrapping_add((((v24 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v23.wrapping_add((((v24.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v23.wrapping_add((((v24.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v83 >= v88)) {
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
	v93 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v94 = fla(cx.fp as u64 + 11776, 80);
	v95 = (cx.fp as u64 + 42240);
	(((v95 as u64)) as *mut u64).write_unaligned(v14);
	v97 = (cx.fp as u64 + 42248);
	(((v97 as u64)) as *mut u64).write_unaligned(v15);
	v99 = (cx.fp as u64 + 42256);
	(((v99 as u64)) as *mut u64).write_unaligned(v16);
	v101 = (cx.fp as u64 + 42264);
	(((v101 as u64)) as *mut u64).write_unaligned(v17);
	v103 = (cx.fp as u64 + 42272);
	(((v103 as u64)) as *mut u64).write_unaligned(v18);
	v105 = (cx.fp as u64 + 42280);
	(((v105 as u64)) as *mut u64).write_unaligned(v19);
	v107 = (cx.fp as u64 + 42288);
	(((v107 as u64)) as *mut u64).write_unaligned(v20);
	v109 = (cx.fp as u64 + 42296);
	(((v109 as u64)) as *mut u64).write_unaligned(v21);
	v111 = (cx.fp as u64 + 42304);
	(((v111 as u64)) as *mut u64).write_unaligned(v22);
	v113 = (cx.fp as u64 + 44544);
	{ let f = [(v95 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v113 as u64) as *mut u8, 72); }
	v115 = (cx.fp as u64 + 16896);
	{ let f = [(v113 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v115 as u64) as *mut u8, 72); }
	v117 = (cx.fp as u64 + 39936);
	{ let f = [(v115 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v117 as u64) as *mut u8, 72); }
	v119 = fla(cx.fp as u64 + 42752, 80);
	cpy(at((cx.fp as u64 + 42752), iota(0), 80), [(v117 as u64); 32], &v9, 72);
	v121 = fla(cx.fp as u64 + 42824, 80);
	v124 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	{ let i = words8(iota(0)); stj_u64(v9, splat64(v10.wrapping_add(((((v124 & ((!63u64)))) as u64))) as u64), |j| (((cx.fp as u64 + 42824)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v130 = fla(cx.fp as u64 + 45568, 80);
	cpy(at((cx.fp as u64 + 45568), iota(0), 80), at((cx.fp as u64 + 42752), iota(0), 80), &v9, 80);
	v132 = fla(cx.fp as u64 + 14336, 80);
	cpy(at((cx.fp as u64 + 14336), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v9, 80);
	cpy(at((cx.fp as u64 + 11776), iota(0), 80), at((cx.fp as u64 + 14336), iota(0), 80), &v9, 80);
	if ((v58 == 0u32)) {
		return;
	} else {
		(v139, v140, v141) = (v9, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v142 = any(&v139);
				if v142 {
					v163 = cgt_r(sub_r(v140, v141), splat(1u32 as u32));
					v164 = and_r(v139, v163);
					v165 = any(&v164);
					if v165 {
						v169 = R(core::array::from_fn(|r| vshlq_u32(add_r(v141, v140).0[r], vdupq_n_s32(-1))));
						v174 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v164, v169), 136);
						v175 = R(core::array::from_fn(|r| vshlq_u32(v174.0[r], vdupq_n_s32(-5))));
						v179 = cle_r(add_r(v175, mul_r(splat(2u32 as u32), v169)), v93);
						v180 = and_r(v164, v179);
						v181 = bic_r(v164, v179);
						v182 = bsl_r(v180, v169, v141);
						v183 = bsl_r(v181, v169, v140);
						(v139, v140, v141) = (v164, v183, v182);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v146 = add64(splat64(v10 as u64), mul64(cat_w(v141, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
				v147 = fla(cx.fp as u64 + 24320, 152);
				v148 = fla(cx.fp as u64 + 44544, 152);
				v150 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v9, v141), 136);
				v151 = add64(v94, splat64(64u64 as u64));
				v152 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
				v153 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
				v155 = (((v153.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v157 = ceq_r(splat(v155 as u32), v150);
				v158 = and_r(v9, v157);
				v159 = any(&v158);
				if v159 {
					v186 = ld_u64(((cx.fp as u64 + 11776)) as *const u8, iota(0), 80);
					v187 = (((cx.fp as u64 + 11776).wrapping_add(first(&v158) as u64 * 80)) as *const u64).read_unaligned();
					v188 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
					v189 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v158) as u64 * 80)) as *const u64).read_unaligned();
					v191 = (((v189.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v193 = v187.wrapping_sub(((v191 as u64)));
					(v196, v197) = (v158, v193);
					break 'b20;
				} else {
					(v196, v197) = (v28, v38);
					break 'b20;
				}
			}
			'b23: {
				v198 = bic_r(v9, v196);
				if ((v155 == 0u32)) {
					v201 = bsl_w(v198, splat64(0u64 as u64), splat64(v197 as u64));
					v205 = v201;
					break 'b23;
				} else {
					v203 = any(&v198);
					if v203 {
						'b32: {
							v233 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
							v234 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v198) as u64 * 80)) as *const u64).read_unaligned();
							v236 = (((v234.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v238 = ceq_r(splat(v236 as u32), v150);
							v239 = and_r(v198, v238);
							v240 = any(&v239);
							if v240 {
								v244 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(8u64)) as *const u8, iota(0), 80);
								v245 = (((cx.fp as u64 + 11776).wrapping_add(8u64).wrapping_add(first(&v239) as u64 * 80)) as *const u64).read_unaligned();
								v246 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
								v247 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v239) as u64 * 80)) as *const u64).read_unaligned();
								v249 = (((v247.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v252 = bsl_w(v239, splat64(v245.wrapping_sub(((v249 as u64))) as u64), splat64(v197 as u64));
								v253 = orr_r(v196, v239);
								(v256, v257) = (v253, v252);
								break 'b32;
							} else {
								(v256, v257) = (v196, splat64(v197 as u64));
								break 'b32;
							}
						}
						v258 = bic_r(v198, v256);
						if ((v236 == 0u32)) {
							v261 = bsl_w(v258, splat64(0u64 as u64), v257);
							v205 = v261;
							break 'b23;
						} else {
							v263 = any(&v258);
							if v263 {
								'b46: {
									v265 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
									v266 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v258) as u64 * 80)) as *const u64).read_unaligned();
									v268 = (((v266.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v270 = ceq_r(splat(v268 as u32), v150);
									v271 = and_r(v258, v270);
									v272 = any(&v271);
									if v272 {
										v276 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(16u64)) as *const u8, iota(0), 80);
										v277 = (((cx.fp as u64 + 11776).wrapping_add(16u64).wrapping_add(first(&v271) as u64 * 80)) as *const u64).read_unaligned();
										v278 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
										v279 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v271) as u64 * 80)) as *const u64).read_unaligned();
										v281 = (((v279.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v284 = bsl_w(v271, splat64(v277.wrapping_sub(((v281 as u64))) as u64), v257);
										v285 = orr_r(v256, v271);
										(v288, v289) = (v285, v284);
										break 'b46;
									} else {
										(v288, v289) = (v256, v257);
										break 'b46;
									}
								}
								v290 = bic_r(v258, v288);
								if ((v268 == 0u32)) {
									v293 = bsl_w(v290, splat64(0u64 as u64), v289);
									v205 = v293;
									break 'b23;
								} else {
									v295 = any(&v290);
									if v295 {
										'b67: {
											v297 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
											v298 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v290) as u64 * 80)) as *const u64).read_unaligned();
											v300 = (((v298.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v302 = ceq_r(splat(v300 as u32), v150);
											v303 = and_r(v290, v302);
											v304 = any(&v303);
											if v304 {
												v308 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(24u64)) as *const u8, iota(0), 80);
												v309 = (((cx.fp as u64 + 11776).wrapping_add(24u64).wrapping_add(first(&v303) as u64 * 80)) as *const u64).read_unaligned();
												v310 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
												v311 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v303) as u64 * 80)) as *const u64).read_unaligned();
												v313 = (((v311.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v316 = bsl_w(v303, splat64(v309.wrapping_sub(((v313 as u64))) as u64), v289);
												v317 = orr_r(v288, v303);
												(v320, v321) = (v317, v316);
												break 'b67;
											} else {
												(v320, v321) = (v288, v289);
												break 'b67;
											}
										}
										v322 = bic_r(v290, v320);
										if ((v300 == 0u32)) {
											v325 = bsl_w(v322, splat64(0u64 as u64), v321);
											v205 = v325;
											break 'b23;
										} else {
											v327 = any(&v322);
											if v327 {
												'b93: {
													v329 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
													v330 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v322) as u64 * 80)) as *const u64).read_unaligned();
													v332 = (((v330.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v334 = ceq_r(splat(v332 as u32), v150);
													v335 = and_r(v322, v334);
													v336 = any(&v335);
													if v336 {
														v340 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(32u64)) as *const u8, iota(0), 80);
														v341 = (((cx.fp as u64 + 11776).wrapping_add(32u64).wrapping_add(first(&v335) as u64 * 80)) as *const u64).read_unaligned();
														v342 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
														v343 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v335) as u64 * 80)) as *const u64).read_unaligned();
														v345 = (((v343.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v348 = bsl_w(v335, splat64(v341.wrapping_sub(((v345 as u64))) as u64), v321);
														v349 = orr_r(v320, v335);
														(v352, v353) = (v349, v348);
														break 'b93;
													} else {
														(v352, v353) = (v320, v321);
														break 'b93;
													}
												}
												v354 = bic_r(v322, v352);
												if ((v332 == 0u32)) {
													v357 = bsl_w(v354, splat64(0u64 as u64), v353);
													v205 = v357;
													break 'b23;
												} else {
													v359 = any(&v354);
													if v359 {
														'b123: {
															v361 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
															v362 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v354) as u64 * 80)) as *const u64).read_unaligned();
															v364 = (((v362.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v366 = ceq_r(splat(v364 as u32), v150);
															v367 = and_r(v354, v366);
															v368 = any(&v367);
															if v368 {
																v372 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(40u64)) as *const u8, iota(0), 80);
																v373 = (((cx.fp as u64 + 11776).wrapping_add(40u64).wrapping_add(first(&v367) as u64 * 80)) as *const u64).read_unaligned();
																v374 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																v375 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v367) as u64 * 80)) as *const u64).read_unaligned();
																v377 = (((v375.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v380 = bsl_w(v367, splat64(v373.wrapping_sub(((v377 as u64))) as u64), v353);
																v381 = orr_r(v352, v367);
																(v384, v385) = (v381, v380);
																break 'b123;
															} else {
																(v384, v385) = (v352, v353);
																break 'b123;
															}
														}
														v386 = bic_r(v354, v384);
														if ((v364 == 0u32)) {
															v389 = bsl_w(v386, splat64(0u64 as u64), v385);
															v205 = v389;
															break 'b23;
														} else {
															v391 = any(&v386);
															if v391 {
																'b151: {
																	v393 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																	v394 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v386) as u64 * 80)) as *const u64).read_unaligned();
																	v396 = (((v394.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v398 = ceq_r(splat(v396 as u32), v150);
																	v399 = and_r(v386, v398);
																	v400 = any(&v399);
																	if v400 {
																		v404 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(48u64)) as *const u8, iota(0), 80);
																		v405 = (((cx.fp as u64 + 11776).wrapping_add(48u64).wrapping_add(first(&v399) as u64 * 80)) as *const u64).read_unaligned();
																		v406 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																		v407 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v399) as u64 * 80)) as *const u64).read_unaligned();
																		v409 = (((v407.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v412 = bsl_w(v399, splat64(v405.wrapping_sub(((v409 as u64))) as u64), v385);
																		v413 = orr_r(v384, v399);
																		(v416, v417) = (v413, v412);
																		break 'b151;
																	} else {
																		(v416, v417) = (v384, v385);
																		break 'b151;
																	}
																}
																v418 = bic_r(v386, v416);
																if ((v396 == 0u32)) {
																	v421 = bsl_w(v418, splat64(0u64 as u64), v417);
																	v205 = v421;
																	break 'b23;
																} else {
																	v423 = any(&v418);
																	if v423 {
																		'b181: {
																			v425 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																			v426 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v418) as u64 * 80)) as *const u64).read_unaligned();
																			v428 = (((v426.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v430 = ceq_r(splat(v428 as u32), v150);
																			v431 = and_r(v418, v430);
																			v432 = any(&v431);
																			if v432 {
																				v436 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(56u64)) as *const u8, iota(0), 80);
																				v437 = (((cx.fp as u64 + 11776).wrapping_add(56u64).wrapping_add(first(&v431) as u64 * 80)) as *const u64).read_unaligned();
																				v438 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																				v439 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v431) as u64 * 80)) as *const u64).read_unaligned();
																				v441 = (((v439.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v444 = bsl_w(v431, splat64(v437.wrapping_sub(((v441 as u64))) as u64), v417);
																				v445 = orr_r(v416, v431);
																				(v448, v449) = (v445, v444);
																				break 'b181;
																			} else {
																				(v448, v449) = (v416, v417);
																				break 'b181;
																			}
																		}
																		v450 = bic_r(v418, v448);
																		if ((v428 == 0u32)) {
																			v453 = bsl_w(v450, splat64(0u64 as u64), v449);
																			v205 = v453;
																			break 'b23;
																		} else {
																			v455 = bsl_w(v450, splat64(0u64 as u64), v449);
																			v205 = v455;
																			break 'b23;
																		}
																	} else {
																		v205 = v417;
																		break 'b23;
																	}
																}
															} else {
																v205 = v385;
																break 'b23;
															}
														}
													} else {
														v205 = v353;
														break 'b23;
													}
												}
											} else {
												v205 = v321;
												break 'b23;
											}
										}
									} else {
										v205 = v289;
										break 'b23;
									}
								}
							} else {
								v205 = v257;
								break 'b23;
							}
						}
					} else {
						v205 = splat64(v197 as u64);
						break 'b23;
					}
				}
			}
			v206 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v9, v141), 136);
			{ let i = words8(iota(0)); stj_u64(v9, add64(v205, cat_w(v206, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			v210 = fla(cx.fp as u64 + 44552, 152);
			v212 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(72u64)) as *const u8, iota(0), 80);
			v213 = (((cx.fp as u64 + 11776).wrapping_add(72u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
			{ let i = words8(iota(0)); stj_u64(v9, splat64(v213 as u64), |j| (((cx.fp as u64 + 44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			cpy(at((cx.fp as u64 + 44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v141, 136), &v9, 136);
			v217 = fla(cx.fp as u64 + 49664, 152);
			cpy(at((cx.fp as u64 + 49664), iota(0), 152), at((cx.fp as u64 + 44544), iota(0), 152), &v9, 152);
			v219 = fla(cx.fp as u64 + 29184, 152);
			cpy(at((cx.fp as u64 + 29184), iota(0), 152), at((cx.fp as u64 + 49664), iota(0), 152), &v9, 152);
			cpy(at((cx.fp as u64 + 24320), iota(0), 152), at((cx.fp as u64 + 29184), iota(0), 152), &v9, 152);
			v223 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v9, v141), 136);
			v224 = R(core::array::from_fn(|r| vshlq_u32(v223.0[r], vdupq_n_s32(-5))));
			v226 = add_r(v224, mul_r(splat(2u32 as u32), v141));
			v228 = clt_r(v93, v226);
			v229 = and_r(v9, v228);
			v230 = bic_r(v9, v229);
			v231 = any(&v230);
			if v231 {
				v457 = sub_r(v93, v226);
				v459 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v230, v141), 136);
				v460 = mul_r(v457, splat(32u32 as u32));
				v462 = cge_r(v460, v459);
				v463 = and_r(v230, v462);
				v464 = orr_r(v229, v463);
				v465 = bic_r(v230, v464);
				v466 = any(&v465);
				if v466 {
					v469 = sub_r(v459, v460);
					v471 = clt_r(splat(32u32 as u32), v469);
					v472 = bic_r(v465, v471);
					v473 = bsl_r(v472, v469, splat(32u32 as u32));
					if v466 {
						if ((0u32 < v60)) {
							(v476, v477, v478) = (v465, splat(0u32 as u32), splat(if v56 { u32::MAX } else { 0 }));
							'l41: loop {
								'b48: {
									v479 = any(&v476);
									if v479 {
										(v488, v489) = (v476, splat(0u32 as u32));
										'l47: loop {
											v490 = fla(cx.fp as u64 + 35328, 32);
											sta_u32(add64(v490, mul64(cat_w(v489, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v488, splat(0u32 as u32));
											v495 = bic_r(v488, v464);
											v496 = any(&v495);
											if v496 {
												v503 = bsl_r(v495, add_r(v489, splat(1u32 as u32)), v489);
												if v496 {
													v506 = (words8(v503)[first(&v495)] as u32);
													if ((v506 < 8u32)) {
														(v488, v489) = (v495, v503);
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
								v498 = bic_r(v476, v464);
								(v512, v513, v514) = (v498, splat(0u32 as u32), v478);
								'l53: loop {
									'b66: {
										v515 = any(&v512);
										if v515 {
											v522 = clt_r(v513, v473);
											v523 = and_r(v512, v522);
											v524 = any(&v523);
											if v524 {
												'b74: {
													v527 = add_r(v460, v513);
													v528 = (l64(v147)[first(&v523)] as u64);
													v530 = eq64(v147, splat64(v528 as u64));
													v531 = bic_r(v523, v530);
													v532 = any(&v531);
													if v532 {
														v535 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v523, v147, v527);
														v539 = v535;
														break 'b74;
													} else {
														v537 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v523, v528, v527);
														v539 = v537;
														break 'b74;
													}
												}
												'b89: {
													if v524 {
														(v541, v542, v543) = (v523, splat(0u32 as u32), v514);
														'l88: loop {
															v544 = (words8(v477)[first(&v541)] as u32);
															v545 = (words8(v542)[first(&v541)] as u32);
															v546 = v544.wrapping_add(v545);
															if ((v546 >= v60)) {
																v549 = v543;
																break 'b89;
															} else {
																'b112: {
																	v556 = any(&v541);
																	if v556 {
																		'b117: {
																			v561 = (((v11.wrapping_add((((v546 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																			v562 = (v561 & 255u32);
																			v563 = v561.wrapping_shr(8u32 as u32);
																			if ((v562 == 1u32)) {
																				v571 = lda_u16(v539, v541);
																				v574 = bsl_r(v541, ceq_r(v571, splat(v563 as u32)), v543);
																				(v578, v579) = (v541, v574);
																				break 'b117;
																			} else {
																				if ((v562 == 2u32)) {
																					v583 = lda_u16(add64(v539, splat64(2u64 as u64)), v541);
																					v586 = bsl_r(v541, ceq_r(v583, splat(v563 as u32)), v543);
																					(v578, v579) = (v541, v586);
																					break 'b117;
																				} else {
																					if ((v562 == 3u32)) {
																						v590 = (v563 & 255u32);
																						v591 = v563.wrapping_shr(8u32 as u32);
																						v592 = add64(v539, splat64(4u64 as u64));
																						v593 = lda_u8(v592, v541);
																						v596 = ceq_r(and_r(v593, splat(v590 as u32)), splat(v590 as u32));
																						v597 = v596;
																						v598 = and_r(v541, v597);
																						v599 = lda_u8(v592, v598);
																						v604 = bsl_r(v541, and_r(v596, ceq_r(and_r(v599, splat(v591 as u32)), splat(0u32 as u32))), v543);
																						(v578, v579) = (v541, v604);
																						break 'b117;
																					} else {
																						if ((v562 == 18u32)) {
																							'b146: {
																								v608 = (l64(v147)[first(&v541)] as u64);
																								v610 = eq64(v147, splat64(v608 as u64));
																								v611 = bic_r(v541, v610);
																								v612 = any(&v611);
																								if v612 {
																									v616 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v147, v527);
																									v620 = v616;
																									break 'b146;
																								} else {
																									v618 = b14_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v608, v527);
																									v620 = v618;
																									break 'b146;
																								}
																							}
																							v622 = bsl_r(v541, cne_r(v620, splat(4294967295u32 as u32)), v543);
																							(v578, v579) = (v541, v622);
																							break 'b117;
																						} else {
																							if ((v562 == 22u32)) {
																								'b152: {
																									v624 = bsl_r(v541, splat(if false { u32::MAX } else { 0 }), v543);
																									v625 = (l64(v147)[first(&v541)] as u64);
																									v627 = eq64(v147, splat64(v625 as u64));
																									v628 = bic_r(v541, v627);
																									v629 = any(&v628);
																									if v629 {
																										v633 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v147, v527);
																										v637 = v633;
																										break 'b152;
																									} else {
																										v635 = b15_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v625, v527);
																										v637 = v635;
																										break 'b152;
																									}
																								}
																								'b167: {
																									if v629 {
																										v639 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v147, v527, v637);
																										(v643, v644, v645, v646) = (v541, v639, v624, v28);
																										break 'b167;
																									} else {
																										v641 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v625, v527, v637);
																										(v643, v644, v645, v646) = (v541, v641, v624, v28);
																										break 'b167;
																									}
																								}
																								'l167: loop {
																									'b184: {
																										v647 = any(&v643);
																										if v647 {
																											v653 = cne_r(v644, splat(4294967295u32 as u32));
																											v654 = and_r(v643, v653);
																											v655 = any(&v654);
																											if v655 {
																												'b196: {
																													v658 = (l64(v147)[first(&v654)] as u64);
																													v660 = eq64(v147, splat64(v658 as u64));
																													v661 = bic_r(v654, v660);
																													v662 = any(&v661);
																													if v662 {
																														v665 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v654, v147, v644);
																														v669 = v665;
																														break 'b196;
																													} else {
																														v667 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v654, v658, v644);
																														v669 = v667;
																														break 'b196;
																													}
																												}
																												v672 = cne_r(and_r(v669, splat(1u32 as u32)), splat(0u32 as u32));
																												v673 = and_r(v654, v672);
																												v674 = bsl_r(v673, splat(if true { u32::MAX } else { 0 }), v645);
																												v675 = orr_r(v646, v673);
																												v676 = bic_r(v654, v675);
																												v677 = bic_r(v676, v464);
																												v678 = any(&v677);
																												if v678 {
																													'b206: {
																														v680 = (l64(v147)[first(&v677)] as u64);
																														v682 = eq64(v147, splat64(v680 as u64));
																														v683 = bic_r(v677, v682);
																														v684 = any(&v683);
																														if v684 {
																															v687 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v677, v147, v644, v637);
																															v691 = v687;
																															break 'b206;
																														} else {
																															v689 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v677, v680, v644, v637);
																															v691 = v689;
																															break 'b206;
																														}
																													}
																													v692 = bsl_r(v677, v691, v644);
																													(v643, v644, v645, v646) = (v677, v692, v674, v675);
																													continue 'l167;
																												} else {
																													v649 = v674;
																													break 'b184;
																												}
																											} else {
																												v649 = v645;
																												break 'b184;
																											}
																										} else {
																											v649 = v645;
																											break 'b184;
																										}
																									}
																									v650 = bic_r(v541, v464);
																									(v578, v579) = (v650, v649);
																									break 'b117;
																								}
																							} else {
																								if ((v562 == 21u32)) {
																									'b161: {
																										v694 = bsl_r(v541, splat(if false { u32::MAX } else { 0 }), v543);
																										v695 = (l64(v147)[first(&v541)] as u64);
																										v697 = eq64(v147, splat64(v695 as u64));
																										v698 = bic_r(v541, v697);
																										v699 = any(&v698);
																										if v699 {
																											v703 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v147, v527);
																											v707 = v703;
																											break 'b161;
																										} else {
																											v705 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v695, v527);
																											v707 = v705;
																											break 'b161;
																										}
																									}
																									'b177: {
																										if v699 {
																											v709 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v147, v527);
																											(v713, v714, v715, v716) = (v541, v709, v694, v28);
																											break 'b177;
																										} else {
																											v711 = b19_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v695, v527);
																											(v713, v714, v715, v716) = (v541, v711, v694, v28);
																											break 'b177;
																										}
																									}
																									'l177: loop {
																										'b195: {
																											v717 = any(&v713);
																											if v717 {
																												v723 = cne_r(v714, splat(4294967295u32 as u32));
																												v724 = and_r(v713, v723);
																												v725 = any(&v724);
																												if v725 {
																													'b201: {
																														v728 = (l64(v147)[first(&v724)] as u64);
																														v730 = eq64(v147, splat64(v728 as u64));
																														v731 = bic_r(v724, v730);
																														v732 = any(&v731);
																														if v732 {
																															v735 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v724, v147, v714);
																															v739 = v735;
																															break 'b201;
																														} else {
																															v737 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v724, v728, v714);
																															v739 = v737;
																															break 'b201;
																														}
																													}
																													v742 = cne_r(and_r(v739, splat(1u32 as u32)), splat(0u32 as u32));
																													v743 = and_r(v724, v742);
																													v744 = bsl_r(v743, splat(if true { u32::MAX } else { 0 }), v715);
																													v745 = orr_r(v716, v743);
																													v746 = bic_r(v724, v745);
																													v747 = bic_r(v746, v464);
																													v748 = any(&v747);
																													if v748 {
																														'b209: {
																															v750 = (l64(v147)[first(&v747)] as u64);
																															v752 = eq64(v147, splat64(v750 as u64));
																															v753 = bic_r(v747, v752);
																															v754 = any(&v753);
																															if v754 {
																																v757 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v747, v147, v714, v707);
																																v761 = v757;
																																break 'b209;
																															} else {
																																v759 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v747, v750, v714, v707);
																																v761 = v759;
																																break 'b209;
																															}
																														}
																														v762 = bsl_r(v747, v761, v714);
																														(v713, v714, v715, v716) = (v747, v762, v744, v745);
																														continue 'l177;
																													} else {
																														v719 = v744;
																														break 'b195;
																													}
																												} else {
																													v719 = v715;
																													break 'b195;
																												}
																											} else {
																												v719 = v715;
																												break 'b195;
																											}
																										}
																										v720 = bic_r(v541, v464);
																										(v578, v579) = (v720, v719);
																										break 'b117;
																									}
																								} else {
																									if ((v562 == 19u32)) {
																										'b170: {
																											v764 = (l64(v147)[first(&v541)] as u64);
																											v766 = eq64(v147, splat64(v764 as u64));
																											v767 = bic_r(v541, v766);
																											v768 = any(&v767);
																											if v768 {
																												v772 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v147, v527);
																												v776 = v772;
																												break 'b170;
																											} else {
																												v774 = b20_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v764, v527);
																												v776 = v774;
																												break 'b170;
																											}
																										}
																										v778 = bsl_r(v541, cgt_r(v776, splat(1u32 as u32)), v543);
																										(v578, v579) = (v541, v778);
																										break 'b117;
																									} else {
																										v770 = bsl_r(v541, splat(if false { u32::MAX } else { 0 }), v543);
																										(v780, v781, v782, v783) = (v541, splat(0u32 as u32), v770, v28);
																										'l164: loop {
																											'b180: {
																												v784 = any(&v780);
																												if v784 {
																													v790 = lda_u8(add64(v539, splat64(5u64 as u64)), v780);
																													v793 = clt_r(v781, v790);
																													v794 = and_r(v780, v793);
																													v795 = any(&v794);
																													if v795 {
																														v798 = add64(v539, splat64(8u64 as u64));
																														v801 = add64(v798, mul64(cat_w(v781, R([vdupq_n_u32(0); 8])), splat64(2u64 as u64)));
																														v802 = lda_u16(v801, v794);
																														v805 = ceq_r(v802, splat(v563 as u32));
																														v806 = and_r(v794, v805);
																														v807 = bsl_r(v806, splat(if true { u32::MAX } else { 0 }), v782);
																														v808 = orr_r(v783, v806);
																														v809 = bic_r(v794, v808);
																														v810 = bic_r(v809, v464);
																														v811 = lda_u16(v801, v810);
																														v814 = cgt_r(v811, splat(v563 as u32));
																														v815 = and_r(v810, v814);
																														v816 = orr_r(v808, v815);
																														v817 = bic_r(v794, v816);
																														v818 = bic_r(v817, v464);
																														v819 = any(&v818);
																														if v819 {
																															v823 = bsl_r(v818, add_r(v781, splat(1u32 as u32)), v781);
																															(v780, v781, v782, v783) = (v818, v823, v807, v816);
																															continue 'l164;
																														} else {
																															v786 = v807;
																															break 'b180;
																														}
																													} else {
																														v786 = v782;
																														break 'b180;
																													}
																												} else {
																													v786 = v782;
																													break 'b180;
																												}
																											}
																											v787 = bic_r(v541, v464);
																											(v578, v579) = (v787, v786);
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
																		v580 = any(&v578);
																		if v580 {
																			v826 = fla(cx.fp as u64 + 35328, 32);
																			v829 = add64(v826, mul64(cat_w(v542, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
																			v831 = R(core::array::from_fn(|r| vshlq_u32(and_r(v579, splat(1)).0[r], vreinterpretq_s32_u32(vandq_u32(v513.0[r], vdupq_n_u32(31))))));
																			v832 = lda_u32(v829, v578);
																			sta_u32(v829, v578, orr_r(v832, v831));
																			v567 = v579;
																			break 'b112;
																		} else {
																			v567 = v579;
																			break 'b112;
																		}
																	} else {
																		v567 = v543;
																		break 'b112;
																	}
																}
																v568 = bic_r(v541, v464);
																v569 = any(&v568);
																if v569 {
																	v838 = bsl_r(v568, add_r(v542, splat(1u32 as u32)), v542);
																	if v569 {
																		v841 = (words8(v838)[first(&v568)] as u32);
																		if ((v841 < 8u32)) {
																			(v541, v542, v543) = (v568, v838, v567);
																			continue 'l88;
																		} else {
																			v549 = v567;
																			break 'b89;
																		}
																	} else {
																		v549 = v567;
																		break 'b89;
																	}
																} else {
																	v549 = v567;
																	break 'b89;
																}
															}
														}
													} else {
														v549 = v514;
														break 'b89;
													}
												}
												v550 = bic_r(v523, v464);
												v551 = any(&v550);
												if v551 {
													v848 = bsl_r(v550, add_r(v513, splat(1u32 as u32)), v513);
													(v512, v513, v514) = (v550, v848, v549);
													continue 'l53;
												} else {
													v517 = v549;
													break 'b66;
												}
											} else {
												v517 = v514;
												break 'b66;
											}
										} else {
											v517 = v514;
											break 'b66;
										}
									}
									'b77: {
										v518 = bic_r(v498, v464);
										v519 = any(&v518);
										if v519 {
											if v519 {
												v868 = (words8(v477)[first(&v518)] as u32);
												v873 = (words8(and_r(bsl_r(v518, splat(if ((v868.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v518)] as i32);
												if ((v873 != 0)) {
													v853 = 0u32;
													'l90: loop {
														v857 = add_r(add_r(mul_r(add_r(v477, splat(v853 as u32)), splat(v62 as u32)), v226), v457);
														v860 = add64(splat64(v12 as u64), mul64(cat_w(v857, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
														v861 = fla(cx.fp as u64 + 35328, 32);
														v863 = ((v853 as u64)).wrapping_mul(4u64);
														v865 = ld_u32(((cx.fp as u64 + 35328).wrapping_add((v863 as u64))) as *const u8, iota(0), 32);
														{ let i = words8(v857); stj_u32(v518, v865, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v519 {
															v879 = v853.wrapping_add(1u32);
															if v519 {
																'b122: {
																	v882 = (v879 < 8u32);
																	if v882 {
																		v887 = bsl_r(v518, splat(if ((v868.wrapping_add(v879) < v60)) { u32::MAX } else { 0 }), splat(if v882 { u32::MAX } else { 0 }));
																		v890 = v887;
																		break 'b122;
																	} else {
																		v890 = splat(if v882 { u32::MAX } else { 0 });
																		break 'b122;
																	}
																}
																v892 = (words8(and_r(v890, splat(1)))[first(&v518)] as i32);
																if ((v892 != 0)) {
																	v853 = v879;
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
									v486 = any(&v498);
									if v486 {
										v898 = bsl_r(v498, add_r(v477, splat(8u32 as u32)), v477);
										if v486 {
											v901 = (words8(v898)[first(&v498)] as u32);
											if ((v901 < v60)) {
												(v476, v477, v478) = (v498, v898, v517);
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
	let mut v38: u64;
	let mut v56: bool;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v93: R<8>;
	let mut v94: R<16>;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: R<16>;
	let mut v121: R<16>;
	let mut v124: u64;
	let mut v130: R<16>;
	let mut v132: R<16>;
	let mut v83: u32;
	let mut v88: u32;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: bool;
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
	let mut v146: R<16>;
	let mut v147: R<16>;
	let mut v148: R<16>;
	let mut v150: R<8>;
	let mut v151: R<16>;
	let mut v152: R<16>;
	let mut v153: u64;
	let mut v155: u32;
	let mut v157: R<8>;
	let mut v158: bool;
	let mut v159: R<8>;
	let mut v160: bool;
	let mut v1358: R<16>;
	let mut v1359: u64;
	let mut v1360: R<16>;
	let mut v1361: u64;
	let mut v1363: u32;
	let mut v1365: u64;
	let mut v1366: R<8>;
	let mut v1370: R<16>;
	let mut v1372: R<16>;
	let mut v1373: u64;
	let mut v1377: R<16>;
	let mut v1379: R<16>;
	let mut v1383: R<8>;
	let mut v1384: R<8>;
	let mut v1386: R<8>;
	let mut v1388: R<8>;
	let mut v1389: R<8>;
	let mut v1390: bool;
	let mut v187: R<16>;
	let mut v188: u64;
	let mut v189: R<16>;
	let mut v190: u64;
	let mut v192: u32;
	let mut v194: u64;
	let mut v197: R<8>;
	let mut v198: u64;
	let mut v907: R<8>;
	let mut v909: R<8>;
	let mut v910: R<8>;
	let mut v912: R<8>;
	let mut v913: R<8>;
	let mut v914: R<8>;
	let mut v915: R<8>;
	let mut v916: bool;
	let mut v199: R<8>;
	let mut v919: R<8>;
	let mut v921: R<8>;
	let mut v922: R<8>;
	let mut v923: R<8>;
	let mut v202: R<16>;
	let mut v206: R<16>;
	let mut v204: bool;
	let mut v207: R<8>;
	let mut v211: R<16>;
	let mut v213: R<16>;
	let mut v214: u64;
	let mut v218: R<16>;
	let mut v220: R<16>;
	let mut v224: R<8>;
	let mut v225: R<8>;
	let mut v227: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: bool;
	let mut v233: R<16>;
	let mut v234: u64;
	let mut v236: u32;
	let mut v238: R<8>;
	let mut v239: R<8>;
	let mut v240: bool;
	let mut v926: R<8>;
	let mut v927: R<8>;
	let mut v928: R<8>;
	let mut v457: R<8>;
	let mut v459: R<8>;
	let mut v460: R<8>;
	let mut v462: R<8>;
	let mut v463: R<8>;
	let mut v464: R<8>;
	let mut v465: R<8>;
	let mut v466: bool;
	let mut v244: R<16>;
	let mut v245: u64;
	let mut v246: R<16>;
	let mut v247: u64;
	let mut v249: u32;
	let mut v252: R<16>;
	let mut v253: R<8>;
	let mut v256: R<8>;
	let mut v257: R<16>;
	let mut v929: bool;
	let mut v469: R<8>;
	let mut v471: R<8>;
	let mut v472: R<8>;
	let mut v473: R<8>;
	let mut v258: R<8>;
	let mut v938: R<8>;
	let mut v939: R<8>;
	let mut v261: R<16>;
	let mut v263: bool;
	let mut v940: R<16>;
	let mut v945: R<8>;
	let mut v946: bool;
	let mut v948: R<8>;
	let mut v962: R<8>;
	let mut v963: R<8>;
	let mut v964: R<8>;
	let mut v476: R<8>;
	let mut v477: R<8>;
	let mut v478: R<8>;
	let mut v265: R<16>;
	let mut v266: u64;
	let mut v268: u32;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v272: bool;
	let mut v953: R<8>;
	let mut v965: bool;
	let mut v479: bool;
	let mut v276: R<16>;
	let mut v277: u64;
	let mut v278: R<16>;
	let mut v279: u64;
	let mut v281: u32;
	let mut v284: R<16>;
	let mut v285: R<8>;
	let mut v288: R<8>;
	let mut v289: R<16>;
	let mut v956: u32;
	let mut v972: R<8>;
	let mut v973: R<8>;
	let mut v974: bool;
	let mut v967: R<8>;
	let mut v488: R<8>;
	let mut v489: R<8>;
	let mut v290: R<8>;
	let mut v977: R<8>;
	let mut v978: u64;
	let mut v980: R<8>;
	let mut v981: R<8>;
	let mut v982: bool;
	let mut v968: R<8>;
	let mut v969: bool;
	let mut v490: R<16>;
	let mut v495: R<8>;
	let mut v496: bool;
	let mut v498: R<8>;
	let mut v512: R<8>;
	let mut v513: R<8>;
	let mut v514: R<8>;
	let mut v293: R<16>;
	let mut v295: bool;
	let mut v985: R<16>;
	let mut v989: R<16>;
	let mut v987: R<16>;
	let mut v503: R<8>;
	let mut v515: bool;
	let mut v297: R<16>;
	let mut v298: u64;
	let mut v300: u32;
	let mut v302: R<8>;
	let mut v303: R<8>;
	let mut v304: bool;
	let mut v1318: u32;
	let mut v1323: i32;
	let mut v936: bool;
	let mut v506: u32;
	let mut v522: R<8>;
	let mut v523: R<8>;
	let mut v524: bool;
	let mut v517: R<8>;
	let mut v308: R<16>;
	let mut v309: u64;
	let mut v310: R<16>;
	let mut v311: u64;
	let mut v313: u32;
	let mut v316: R<16>;
	let mut v317: R<8>;
	let mut v320: R<8>;
	let mut v321: R<16>;
	let mut v991: R<8>;
	let mut v992: R<8>;
	let mut v993: R<8>;
	let mut v999: R<8>;
	let mut v1303: u32;
	let mut v1348: R<8>;
	let mut v527: R<8>;
	let mut v528: u64;
	let mut v530: R<8>;
	let mut v531: R<8>;
	let mut v532: bool;
	let mut v518: R<8>;
	let mut v519: bool;
	let mut v322: R<8>;
	let mut v994: u32;
	let mut v995: u32;
	let mut v996: u32;
	let mut v1000: R<8>;
	let mut v1001: bool;
	let mut v1307: R<8>;
	let mut v1310: R<16>;
	let mut v1311: R<16>;
	let mut v1313: u64;
	let mut v1315: R<8>;
	let mut v1351: u32;
	let mut v535: R<16>;
	let mut v539: R<16>;
	let mut v537: R<16>;
	let mut v325: R<16>;
	let mut v327: bool;
	let mut v1006: bool;
	let mut v1298: R<8>;
	let mut v1329: u32;
	let mut v868: u32;
	let mut v873: i32;
	let mut v486: bool;
	let mut v329: R<16>;
	let mut v330: u64;
	let mut v332: u32;
	let mut v334: R<8>;
	let mut v335: R<8>;
	let mut v336: bool;
	let mut v1011: u32;
	let mut v1012: u32;
	let mut v1013: u32;
	let mut v1017: R<8>;
	let mut v1332: bool;
	let mut v541: R<8>;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v549: R<8>;
	let mut v853: u32;
	let mut v898: R<8>;
	let mut v340: R<16>;
	let mut v341: u64;
	let mut v342: R<16>;
	let mut v343: u64;
	let mut v345: u32;
	let mut v348: R<16>;
	let mut v349: R<8>;
	let mut v352: R<8>;
	let mut v353: R<16>;
	let mut v1021: R<8>;
	let mut v1024: R<8>;
	let mut v1028: R<8>;
	let mut v1029: R<8>;
	let mut v1018: R<8>;
	let mut v1019: bool;
	let mut v1337: R<8>;
	let mut v1340: R<8>;
	let mut v544: u32;
	let mut v545: u32;
	let mut v546: u32;
	let mut v550: R<8>;
	let mut v551: bool;
	let mut v857: R<8>;
	let mut v860: R<16>;
	let mut v861: R<16>;
	let mut v863: u64;
	let mut v865: R<8>;
	let mut v901: u32;
	let mut v354: R<8>;
	let mut v1030: bool;
	let mut v1033: R<8>;
	let mut v1036: R<8>;
	let mut v1288: R<8>;
	let mut v1342: i32;
	let mut v556: bool;
	let mut v848: R<8>;
	let mut v879: u32;
	let mut v357: R<16>;
	let mut v359: bool;
	let mut v1276: R<16>;
	let mut v1279: R<16>;
	let mut v1281: R<8>;
	let mut v1282: R<8>;
	let mut v1040: u32;
	let mut v1041: u32;
	let mut v1042: R<16>;
	let mut v1043: R<8>;
	let mut v1046: R<8>;
	let mut v1047: R<8>;
	let mut v1048: R<8>;
	let mut v1049: R<8>;
	let mut v1054: R<8>;
	let mut v1291: u32;
	let mut v561: u32;
	let mut v562: u32;
	let mut v563: u32;
	let mut v567: R<8>;
	let mut v882: bool;
	let mut v361: R<16>;
	let mut v362: u64;
	let mut v364: u32;
	let mut v366: R<8>;
	let mut v367: R<8>;
	let mut v368: bool;
	let mut v1058: u64;
	let mut v1060: R<8>;
	let mut v1061: R<8>;
	let mut v1062: bool;
	let mut v571: R<8>;
	let mut v574: R<8>;
	let mut v578: R<8>;
	let mut v579: R<8>;
	let mut v568: R<8>;
	let mut v569: bool;
	let mut v887: R<8>;
	let mut v890: R<8>;
	let mut v372: R<16>;
	let mut v373: u64;
	let mut v374: R<16>;
	let mut v375: u64;
	let mut v377: u32;
	let mut v380: R<16>;
	let mut v381: R<8>;
	let mut v384: R<8>;
	let mut v385: R<16>;
	let mut v1066: R<8>;
	let mut v1070: R<8>;
	let mut v1068: R<8>;
	let mut v1074: R<8>;
	let mut v1075: u64;
	let mut v1077: R<8>;
	let mut v1078: R<8>;
	let mut v1079: bool;
	let mut v580: bool;
	let mut v583: R<8>;
	let mut v586: R<8>;
	let mut v838: R<8>;
	let mut v892: i32;
	let mut v386: R<8>;
	let mut v1072: R<8>;
	let mut v1083: R<8>;
	let mut v1087: R<8>;
	let mut v1085: R<8>;
	let mut v1144: R<8>;
	let mut v1145: u64;
	let mut v1147: R<8>;
	let mut v1148: R<8>;
	let mut v1149: bool;
	let mut v826: R<16>;
	let mut v829: R<16>;
	let mut v831: R<8>;
	let mut v832: R<8>;
	let mut v590: u32;
	let mut v591: u32;
	let mut v592: R<16>;
	let mut v593: R<8>;
	let mut v596: R<8>;
	let mut v597: R<8>;
	let mut v598: R<8>;
	let mut v599: R<8>;
	let mut v604: R<8>;
	let mut v841: u32;
	let mut v389: R<16>;
	let mut v391: bool;
	let mut v1153: R<8>;
	let mut v1157: R<8>;
	let mut v1155: R<8>;
	let mut v1214: u64;
	let mut v1216: R<8>;
	let mut v1217: R<8>;
	let mut v1218: bool;
	let mut v1220: R<8>;
	let mut v1230: R<8>;
	let mut v1231: R<8>;
	let mut v1232: R<8>;
	let mut v1233: R<8>;
	let mut v608: u64;
	let mut v610: R<8>;
	let mut v611: R<8>;
	let mut v612: bool;
	let mut v393: R<16>;
	let mut v394: u64;
	let mut v396: u32;
	let mut v398: R<8>;
	let mut v399: R<8>;
	let mut v400: bool;
	let mut v1089: R<8>;
	let mut v1093: R<8>;
	let mut v1094: R<8>;
	let mut v1095: R<8>;
	let mut v1096: R<8>;
	let mut v1091: R<8>;
	let mut v1222: R<8>;
	let mut v1226: R<8>;
	let mut v1224: R<8>;
	let mut v1234: bool;
	let mut v616: R<8>;
	let mut v620: R<8>;
	let mut v618: R<8>;
	let mut v624: R<8>;
	let mut v625: u64;
	let mut v627: R<8>;
	let mut v628: R<8>;
	let mut v629: bool;
	let mut v404: R<16>;
	let mut v405: u64;
	let mut v406: R<16>;
	let mut v407: u64;
	let mut v409: u32;
	let mut v412: R<16>;
	let mut v413: R<8>;
	let mut v416: R<8>;
	let mut v417: R<16>;
	let mut v1097: bool;
	let mut v1159: R<8>;
	let mut v1163: R<8>;
	let mut v1164: R<8>;
	let mut v1165: R<8>;
	let mut v1166: R<8>;
	let mut v1161: R<8>;
	let mut v1228: R<8>;
	let mut v1240: R<8>;
	let mut v1243: R<8>;
	let mut v1244: R<8>;
	let mut v1245: bool;
	let mut v1236: R<8>;
	let mut v622: R<8>;
	let mut v633: R<8>;
	let mut v637: R<8>;
	let mut v635: R<8>;
	let mut v694: R<8>;
	let mut v695: u64;
	let mut v697: R<8>;
	let mut v698: R<8>;
	let mut v699: bool;
	let mut v418: R<8>;
	let mut v1103: R<8>;
	let mut v1104: R<8>;
	let mut v1105: bool;
	let mut v1099: R<8>;
	let mut v1167: bool;
	let mut v1248: R<16>;
	let mut v1251: R<16>;
	let mut v1252: R<8>;
	let mut v1255: R<8>;
	let mut v1256: R<8>;
	let mut v1257: R<8>;
	let mut v1258: R<8>;
	let mut v1259: R<8>;
	let mut v1260: R<8>;
	let mut v1261: R<8>;
	let mut v1264: R<8>;
	let mut v1265: R<8>;
	let mut v1266: R<8>;
	let mut v1267: R<8>;
	let mut v1268: R<8>;
	let mut v1269: bool;
	let mut v1237: R<8>;
	let mut v703: R<8>;
	let mut v707: R<8>;
	let mut v705: R<8>;
	let mut v764: u64;
	let mut v766: R<8>;
	let mut v767: R<8>;
	let mut v768: bool;
	let mut v770: R<8>;
	let mut v780: R<8>;
	let mut v781: R<8>;
	let mut v782: R<8>;
	let mut v783: R<8>;
	let mut v421: R<16>;
	let mut v423: bool;
	let mut v1108: u64;
	let mut v1110: R<8>;
	let mut v1111: R<8>;
	let mut v1112: bool;
	let mut v1100: R<8>;
	let mut v1173: R<8>;
	let mut v1174: R<8>;
	let mut v1175: bool;
	let mut v1169: R<8>;
	let mut v1273: R<8>;
	let mut v639: R<8>;
	let mut v643: R<8>;
	let mut v644: R<8>;
	let mut v645: R<8>;
	let mut v646: R<8>;
	let mut v641: R<8>;
	let mut v772: R<8>;
	let mut v776: R<8>;
	let mut v774: R<8>;
	let mut v784: bool;
	let mut v425: R<16>;
	let mut v426: u64;
	let mut v428: u32;
	let mut v430: R<8>;
	let mut v431: R<8>;
	let mut v432: bool;
	let mut v1115: R<8>;
	let mut v1119: R<8>;
	let mut v1117: R<8>;
	let mut v1178: u64;
	let mut v1180: R<8>;
	let mut v1181: R<8>;
	let mut v1182: bool;
	let mut v1170: R<8>;
	let mut v647: bool;
	let mut v709: R<8>;
	let mut v713: R<8>;
	let mut v714: R<8>;
	let mut v715: R<8>;
	let mut v716: R<8>;
	let mut v711: R<8>;
	let mut v778: R<8>;
	let mut v790: R<8>;
	let mut v793: R<8>;
	let mut v794: R<8>;
	let mut v795: bool;
	let mut v786: R<8>;
	let mut v436: R<16>;
	let mut v437: u64;
	let mut v438: R<16>;
	let mut v439: u64;
	let mut v441: u32;
	let mut v444: R<16>;
	let mut v445: R<8>;
	let mut v448: R<8>;
	let mut v449: R<16>;
	let mut v1122: R<8>;
	let mut v1123: R<8>;
	let mut v1124: R<8>;
	let mut v1125: R<8>;
	let mut v1126: R<8>;
	let mut v1127: R<8>;
	let mut v1128: bool;
	let mut v1185: R<8>;
	let mut v1189: R<8>;
	let mut v1187: R<8>;
	let mut v653: R<8>;
	let mut v654: R<8>;
	let mut v655: bool;
	let mut v649: R<8>;
	let mut v717: bool;
	let mut v798: R<16>;
	let mut v801: R<16>;
	let mut v802: R<8>;
	let mut v805: R<8>;
	let mut v806: R<8>;
	let mut v807: R<8>;
	let mut v808: R<8>;
	let mut v809: R<8>;
	let mut v810: R<8>;
	let mut v811: R<8>;
	let mut v814: R<8>;
	let mut v815: R<8>;
	let mut v816: R<8>;
	let mut v817: R<8>;
	let mut v818: R<8>;
	let mut v819: bool;
	let mut v787: R<8>;
	let mut v450: R<8>;
	let mut v1130: u64;
	let mut v1132: R<8>;
	let mut v1133: R<8>;
	let mut v1134: bool;
	let mut v1192: R<8>;
	let mut v1193: R<8>;
	let mut v1194: R<8>;
	let mut v1195: R<8>;
	let mut v1196: R<8>;
	let mut v1197: R<8>;
	let mut v1198: bool;
	let mut v658: u64;
	let mut v660: R<8>;
	let mut v661: R<8>;
	let mut v662: bool;
	let mut v650: R<8>;
	let mut v723: R<8>;
	let mut v724: R<8>;
	let mut v725: bool;
	let mut v719: R<8>;
	let mut v823: R<8>;
	let mut v453: R<16>;
	let mut v455: R<16>;
	let mut v1137: R<8>;
	let mut v1141: R<8>;
	let mut v1139: R<8>;
	let mut v1200: u64;
	let mut v1202: R<8>;
	let mut v1203: R<8>;
	let mut v1204: bool;
	let mut v665: R<8>;
	let mut v669: R<8>;
	let mut v667: R<8>;
	let mut v728: u64;
	let mut v730: R<8>;
	let mut v731: R<8>;
	let mut v732: bool;
	let mut v720: R<8>;
	let mut v1142: R<8>;
	let mut v1207: R<8>;
	let mut v1211: R<8>;
	let mut v1209: R<8>;
	let mut v672: R<8>;
	let mut v673: R<8>;
	let mut v674: R<8>;
	let mut v675: R<8>;
	let mut v676: R<8>;
	let mut v677: R<8>;
	let mut v678: bool;
	let mut v735: R<8>;
	let mut v739: R<8>;
	let mut v737: R<8>;
	let mut v1212: R<8>;
	let mut v680: u64;
	let mut v682: R<8>;
	let mut v683: R<8>;
	let mut v684: bool;
	let mut v742: R<8>;
	let mut v743: R<8>;
	let mut v744: R<8>;
	let mut v745: R<8>;
	let mut v746: R<8>;
	let mut v747: R<8>;
	let mut v748: bool;
	let mut v687: R<8>;
	let mut v691: R<8>;
	let mut v689: R<8>;
	let mut v750: u64;
	let mut v752: R<8>;
	let mut v753: R<8>;
	let mut v754: bool;
	let mut v692: R<8>;
	let mut v757: R<8>;
	let mut v761: R<8>;
	let mut v759: R<8>;
	let mut v762: R<8>;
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
		v38 = 0u64;
		v56 = false;
		v58 = (((v13.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v13.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v13.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v23 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v23.wrapping_add((((v24 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v23.wrapping_add((((v24.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v23.wrapping_add((((v24.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v83 >= v88)) {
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
	v93 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v94 = fla(cx.fp as u64 + 11776, 80);
	v95 = (cx.fp as u64 + 42240);
	(((v95 as u64)) as *mut u64).write_unaligned(v14);
	v97 = (cx.fp as u64 + 42248);
	(((v97 as u64)) as *mut u64).write_unaligned(v15);
	v99 = (cx.fp as u64 + 42256);
	(((v99 as u64)) as *mut u64).write_unaligned(v16);
	v101 = (cx.fp as u64 + 42264);
	(((v101 as u64)) as *mut u64).write_unaligned(v17);
	v103 = (cx.fp as u64 + 42272);
	(((v103 as u64)) as *mut u64).write_unaligned(v18);
	v105 = (cx.fp as u64 + 42280);
	(((v105 as u64)) as *mut u64).write_unaligned(v19);
	v107 = (cx.fp as u64 + 42288);
	(((v107 as u64)) as *mut u64).write_unaligned(v20);
	v109 = (cx.fp as u64 + 42296);
	(((v109 as u64)) as *mut u64).write_unaligned(v21);
	v111 = (cx.fp as u64 + 42304);
	(((v111 as u64)) as *mut u64).write_unaligned(v22);
	v113 = (cx.fp as u64 + 44544);
	{ let f = [(v95 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v113 as u64) as *mut u8, 72); }
	v115 = (cx.fp as u64 + 16896);
	{ let f = [(v113 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v115 as u64) as *mut u8, 72); }
	v117 = (cx.fp as u64 + 39936);
	{ let f = [(v115 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v117 as u64) as *mut u8, 72); }
	v119 = fla(cx.fp as u64 + 42752, 80);
	cpy(at((cx.fp as u64 + 42752), iota(0), 80), [(v117 as u64); 32], &v9, 72);
	v121 = fla(cx.fp as u64 + 42824, 80);
	v124 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	{ let i = words8(iota(0)); stjf_u64(splat64(v10.wrapping_add(((((v124 & ((!63u64)))) as u64))) as u64), |j| (((cx.fp as u64 + 42824)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v130 = fla(cx.fp as u64 + 45568, 80);
	cpy(at((cx.fp as u64 + 45568), iota(0), 80), at((cx.fp as u64 + 42752), iota(0), 80), &v9, 80);
	v132 = fla(cx.fp as u64 + 14336, 80);
	cpy(at((cx.fp as u64 + 14336), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v9, 80);
	cpy(at((cx.fp as u64 + 11776), iota(0), 80), at((cx.fp as u64 + 14336), iota(0), 80), &v9, 80);
	if ((v58 == 0u32)) {
		return;
	} else {
		(v139, v140, v141) = (v9, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v142 = any(&v139);
				if v142 {
					v164 = cgt_r(sub_r(v140, v141), splat(1u32 as u32));
					v165 = and_r(v139, v164);
					v166 = any(&v165);
					if v166 {
						v170 = R(core::array::from_fn(|r| vshlq_u32(add_r(v141, v140).0[r], vdupq_n_s32(-1))));
						v175 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v165, v170), 136);
						v176 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32(-5))));
						v180 = cle_r(add_r(v176, mul_r(splat(2u32 as u32), v170)), v93);
						v181 = and_r(v165, v180);
						v182 = bic_r(v165, v180);
						v183 = bsl_r(v181, v170, v141);
						v184 = bsl_r(v182, v170, v140);
						(v139, v140, v141) = (v165, v184, v183);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v146 = add64(splat64(v10 as u64), mul64(cat_w(v141, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
			v147 = fla(cx.fp as u64 + 24320, 152);
			v148 = fla(cx.fp as u64 + 44544, 152);
			v150 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(124u64)) as *const u8, v141, 136);
			v151 = add64(v94, splat64(64u64 as u64));
			v152 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
			v153 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
			v155 = (((v153.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v157 = ceq_r(splat(v155 as u32), v150);
			v158 = any(&v157);
			v159 = bic_r(v9, v157);
			v160 = any(&v159);
			if v160 {
				'b24: {
					if v158 {
						v187 = ld_u64(((cx.fp as u64 + 11776)) as *const u8, iota(0), 80);
						v188 = (((cx.fp as u64 + 11776).wrapping_add(first(&v157) as u64 * 80)) as *const u64).read_unaligned();
						v189 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
						v190 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v157) as u64 * 80)) as *const u64).read_unaligned();
						v192 = (((v190.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v194 = v188.wrapping_sub(((v192 as u64)));
						(v197, v198) = (v157, v194);
						break 'b24;
					} else {
						(v197, v198) = (v28, v38);
						break 'b24;
					}
				}
				'b31: {
					v199 = bic_r(v9, v197);
					if ((v155 == 0u32)) {
						v202 = bsl_w(v199, splat64(0u64 as u64), splat64(v198 as u64));
						v206 = v202;
						break 'b31;
					} else {
						v204 = any(&v199);
						if v204 {
							'b43: {
								v233 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
								v234 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v199) as u64 * 80)) as *const u64).read_unaligned();
								v236 = (((v234.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v238 = ceq_r(splat(v236 as u32), v150);
								v239 = and_r(v199, v238);
								v240 = any(&v239);
								if v240 {
									v244 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(8u64)) as *const u8, iota(0), 80);
									v245 = (((cx.fp as u64 + 11776).wrapping_add(8u64).wrapping_add(first(&v239) as u64 * 80)) as *const u64).read_unaligned();
									v246 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
									v247 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v239) as u64 * 80)) as *const u64).read_unaligned();
									v249 = (((v247.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v252 = bsl_w(v239, splat64(v245.wrapping_sub(((v249 as u64))) as u64), splat64(v198 as u64));
									v253 = orr_r(v197, v239);
									(v256, v257) = (v253, v252);
									break 'b43;
								} else {
									(v256, v257) = (v197, splat64(v198 as u64));
									break 'b43;
								}
							}
							v258 = bic_r(v199, v256);
							if ((v236 == 0u32)) {
								v261 = bsl_w(v258, splat64(0u64 as u64), v257);
								v206 = v261;
								break 'b31;
							} else {
								v263 = any(&v258);
								if v263 {
									'b68: {
										v265 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
										v266 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v258) as u64 * 80)) as *const u64).read_unaligned();
										v268 = (((v266.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v270 = ceq_r(splat(v268 as u32), v150);
										v271 = and_r(v258, v270);
										v272 = any(&v271);
										if v272 {
											v276 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(16u64)) as *const u8, iota(0), 80);
											v277 = (((cx.fp as u64 + 11776).wrapping_add(16u64).wrapping_add(first(&v271) as u64 * 80)) as *const u64).read_unaligned();
											v278 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
											v279 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v271) as u64 * 80)) as *const u64).read_unaligned();
											v281 = (((v279.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
											v284 = bsl_w(v271, splat64(v277.wrapping_sub(((v281 as u64))) as u64), v257);
											v285 = orr_r(v256, v271);
											(v288, v289) = (v285, v284);
											break 'b68;
										} else {
											(v288, v289) = (v256, v257);
											break 'b68;
										}
									}
									v290 = bic_r(v258, v288);
									if ((v268 == 0u32)) {
										v293 = bsl_w(v290, splat64(0u64 as u64), v289);
										v206 = v293;
										break 'b31;
									} else {
										v295 = any(&v290);
										if v295 {
											'b108: {
												v297 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
												v298 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v290) as u64 * 80)) as *const u64).read_unaligned();
												v300 = (((v298.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
												v302 = ceq_r(splat(v300 as u32), v150);
												v303 = and_r(v290, v302);
												v304 = any(&v303);
												if v304 {
													v308 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(24u64)) as *const u8, iota(0), 80);
													v309 = (((cx.fp as u64 + 11776).wrapping_add(24u64).wrapping_add(first(&v303) as u64 * 80)) as *const u64).read_unaligned();
													v310 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
													v311 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v303) as u64 * 80)) as *const u64).read_unaligned();
													v313 = (((v311.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v316 = bsl_w(v303, splat64(v309.wrapping_sub(((v313 as u64))) as u64), v289);
													v317 = orr_r(v288, v303);
													(v320, v321) = (v317, v316);
													break 'b108;
												} else {
													(v320, v321) = (v288, v289);
													break 'b108;
												}
											}
											v322 = bic_r(v290, v320);
											if ((v300 == 0u32)) {
												v325 = bsl_w(v322, splat64(0u64 as u64), v321);
												v206 = v325;
												break 'b31;
											} else {
												v327 = any(&v322);
												if v327 {
													'b156: {
														v329 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
														v330 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v322) as u64 * 80)) as *const u64).read_unaligned();
														v332 = (((v330.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
														v334 = ceq_r(splat(v332 as u32), v150);
														v335 = and_r(v322, v334);
														v336 = any(&v335);
														if v336 {
															v340 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(32u64)) as *const u8, iota(0), 80);
															v341 = (((cx.fp as u64 + 11776).wrapping_add(32u64).wrapping_add(first(&v335) as u64 * 80)) as *const u64).read_unaligned();
															v342 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
															v343 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v335) as u64 * 80)) as *const u64).read_unaligned();
															v345 = (((v343.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
															v348 = bsl_w(v335, splat64(v341.wrapping_sub(((v345 as u64))) as u64), v321);
															v349 = orr_r(v320, v335);
															(v352, v353) = (v349, v348);
															break 'b156;
														} else {
															(v352, v353) = (v320, v321);
															break 'b156;
														}
													}
													v354 = bic_r(v322, v352);
													if ((v332 == 0u32)) {
														v357 = bsl_w(v354, splat64(0u64 as u64), v353);
														v206 = v357;
														break 'b31;
													} else {
														v359 = any(&v354);
														if v359 {
															'b208: {
																v361 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																v362 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v354) as u64 * 80)) as *const u64).read_unaligned();
																v364 = (((v362.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																v366 = ceq_r(splat(v364 as u32), v150);
																v367 = and_r(v354, v366);
																v368 = any(&v367);
																if v368 {
																	v372 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(40u64)) as *const u8, iota(0), 80);
																	v373 = (((cx.fp as u64 + 11776).wrapping_add(40u64).wrapping_add(first(&v367) as u64 * 80)) as *const u64).read_unaligned();
																	v374 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																	v375 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v367) as u64 * 80)) as *const u64).read_unaligned();
																	v377 = (((v375.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																	v380 = bsl_w(v367, splat64(v373.wrapping_sub(((v377 as u64))) as u64), v353);
																	v381 = orr_r(v352, v367);
																	(v384, v385) = (v381, v380);
																	break 'b208;
																} else {
																	(v384, v385) = (v352, v353);
																	break 'b208;
																}
															}
															v386 = bic_r(v354, v384);
															if ((v364 == 0u32)) {
																v389 = bsl_w(v386, splat64(0u64 as u64), v385);
																v206 = v389;
																break 'b31;
															} else {
																v391 = any(&v386);
																if v391 {
																	'b258: {
																		v393 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																		v394 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v386) as u64 * 80)) as *const u64).read_unaligned();
																		v396 = (((v394.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v398 = ceq_r(splat(v396 as u32), v150);
																		v399 = and_r(v386, v398);
																		v400 = any(&v399);
																		if v400 {
																			v404 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(48u64)) as *const u8, iota(0), 80);
																			v405 = (((cx.fp as u64 + 11776).wrapping_add(48u64).wrapping_add(first(&v399) as u64 * 80)) as *const u64).read_unaligned();
																			v406 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																			v407 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v399) as u64 * 80)) as *const u64).read_unaligned();
																			v409 = (((v407.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																			v412 = bsl_w(v399, splat64(v405.wrapping_sub(((v409 as u64))) as u64), v385);
																			v413 = orr_r(v384, v399);
																			(v416, v417) = (v413, v412);
																			break 'b258;
																		} else {
																			(v416, v417) = (v384, v385);
																			break 'b258;
																		}
																	}
																	v418 = bic_r(v386, v416);
																	if ((v396 == 0u32)) {
																		v421 = bsl_w(v418, splat64(0u64 as u64), v417);
																		v206 = v421;
																		break 'b31;
																	} else {
																		v423 = any(&v418);
																		if v423 {
																			'b309: {
																				v425 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																				v426 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v418) as u64 * 80)) as *const u64).read_unaligned();
																				v428 = (((v426.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																				v430 = ceq_r(splat(v428 as u32), v150);
																				v431 = and_r(v418, v430);
																				v432 = any(&v431);
																				if v432 {
																					v436 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(56u64)) as *const u8, iota(0), 80);
																					v437 = (((cx.fp as u64 + 11776).wrapping_add(56u64).wrapping_add(first(&v431) as u64 * 80)) as *const u64).read_unaligned();
																					v438 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																					v439 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v431) as u64 * 80)) as *const u64).read_unaligned();
																					v441 = (((v439.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																					v444 = bsl_w(v431, splat64(v437.wrapping_sub(((v441 as u64))) as u64), v417);
																					v445 = orr_r(v416, v431);
																					(v448, v449) = (v445, v444);
																					break 'b309;
																				} else {
																					(v448, v449) = (v416, v417);
																					break 'b309;
																				}
																			}
																			v450 = bic_r(v418, v448);
																			if ((v428 == 0u32)) {
																				v453 = bsl_w(v450, splat64(0u64 as u64), v449);
																				v206 = v453;
																				break 'b31;
																			} else {
																				v455 = bsl_w(v450, splat64(0u64 as u64), v449);
																				v206 = v455;
																				break 'b31;
																			}
																		} else {
																			v206 = v417;
																			break 'b31;
																		}
																	}
																} else {
																	v206 = v385;
																	break 'b31;
																}
															}
														} else {
															v206 = v353;
															break 'b31;
														}
													}
												} else {
													v206 = v321;
													break 'b31;
												}
											}
										} else {
											v206 = v289;
											break 'b31;
										}
									}
								} else {
									v206 = v257;
									break 'b31;
								}
							}
						} else {
							v206 = splat64(v198 as u64);
							break 'b31;
						}
					}
				}
				v207 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, v141, 136);
				{ let i = words8(iota(0)); stjf_u64(add64(v206, cat_w(v207, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v211 = fla(cx.fp as u64 + 44552, 152);
				v213 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(72u64)) as *const u8, iota(0), 80);
				v214 = (((cx.fp as u64 + 11776).wrapping_add(72u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
				{ let i = words8(iota(0)); stjf_u64(splat64(v214 as u64), |j| (((cx.fp as u64 + 44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64 + 44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v141, 136), &v9, 136);
				v218 = fla(cx.fp as u64 + 49664, 152);
				cpy(at((cx.fp as u64 + 49664), iota(0), 152), at((cx.fp as u64 + 44544), iota(0), 152), &v9, 152);
				v220 = fla(cx.fp as u64 + 29184, 152);
				cpy(at((cx.fp as u64 + 29184), iota(0), 152), at((cx.fp as u64 + 49664), iota(0), 152), &v9, 152);
				cpy(at((cx.fp as u64 + 24320), iota(0), 152), at((cx.fp as u64 + 29184), iota(0), 152), &v9, 152);
				v224 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, v141, 136);
				v225 = R(core::array::from_fn(|r| vshlq_u32(v224.0[r], vdupq_n_s32(-5))));
				v227 = add_r(v225, mul_r(splat(2u32 as u32), v141));
				v229 = clt_r(v93, v227);
				v230 = bic_r(v9, v229);
				v231 = any(&v230);
				if v231 {
					v457 = sub_r(v93, v227);
					v459 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v230, v141), 136);
					v460 = mul_r(v457, splat(32u32 as u32));
					v462 = cge_r(v460, v459);
					v463 = and_r(v230, v462);
					v464 = orr_r(v229, v463);
					v465 = bic_r(v230, v464);
					v466 = any(&v465);
					if v466 {
						v469 = sub_r(v459, v460);
						v471 = clt_r(splat(32u32 as u32), v469);
						v472 = bic_r(v465, v471);
						v473 = bsl_r(v472, v469, splat(32u32 as u32));
						if v466 {
							if ((0u32 < v60)) {
								(v476, v477, v478) = (v465, splat(0u32 as u32), splat(if v56 { u32::MAX } else { 0 }));
								'l59: loop {
									'b75: {
										v479 = any(&v476);
										if v479 {
											(v488, v489) = (v476, splat(0u32 as u32));
											'l74: loop {
												v490 = fla(cx.fp as u64 + 35328, 32);
												sta_u32(add64(v490, mul64(cat_w(v489, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v488, splat(0u32 as u32));
												v495 = bic_r(v488, v464);
												v496 = any(&v495);
												if v496 {
													v503 = bsl_r(v495, add_r(v489, splat(1u32 as u32)), v489);
													if v496 {
														v506 = (words8(v503)[first(&v495)] as u32);
														if ((v506 < 8u32)) {
															(v488, v489) = (v495, v503);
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
									v498 = bic_r(v476, v464);
									(v512, v513, v514) = (v498, splat(0u32 as u32), v478);
									'l84: loop {
										'b107: {
											v515 = any(&v512);
											if v515 {
												v522 = clt_r(v513, v473);
												v523 = and_r(v512, v522);
												v524 = any(&v523);
												if v524 {
													'b128: {
														v527 = add_r(v460, v513);
														v528 = (l64(v147)[first(&v523)] as u64);
														v530 = eq64(v147, splat64(v528 as u64));
														v531 = bic_r(v523, v530);
														v532 = any(&v531);
														if v532 {
															v535 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v523, v147, v527);
															v539 = v535;
															break 'b128;
														} else {
															v537 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v523, v528, v527);
															v539 = v537;
															break 'b128;
														}
													}
													'b152: {
														if v524 {
															(v541, v542, v543) = (v523, splat(0u32 as u32), v514);
															'l151: loop {
																v544 = (words8(v477)[first(&v541)] as u32);
																v545 = (words8(v542)[first(&v541)] as u32);
																v546 = v544.wrapping_add(v545);
																if ((v546 >= v60)) {
																	v549 = v543;
																	break 'b152;
																} else {
																	'b193: {
																		v556 = any(&v541);
																		if v556 {
																			'b202: {
																				v561 = (((v11.wrapping_add((((v546 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v562 = (v561 & 255u32);
																				v563 = v561.wrapping_shr(8u32 as u32);
																				if ((v562 == 1u32)) {
																					v571 = lda_u16(v539, v541);
																					v574 = bsl_r(v541, ceq_r(v571, splat(v563 as u32)), v543);
																					(v578, v579) = (v541, v574);
																					break 'b202;
																				} else {
																					if ((v562 == 2u32)) {
																						v583 = lda_u16(add64(v539, splat64(2u64 as u64)), v541);
																						v586 = bsl_r(v541, ceq_r(v583, splat(v563 as u32)), v543);
																						(v578, v579) = (v541, v586);
																						break 'b202;
																					} else {
																						if ((v562 == 3u32)) {
																							v590 = (v563 & 255u32);
																							v591 = v563.wrapping_shr(8u32 as u32);
																							v592 = add64(v539, splat64(4u64 as u64));
																							v593 = lda_u8(v592, v541);
																							v596 = ceq_r(and_r(v593, splat(v590 as u32)), splat(v590 as u32));
																							v597 = v596;
																							v598 = and_r(v541, v597);
																							v599 = lda_u8(v592, v598);
																							v604 = bsl_r(v541, and_r(v596, ceq_r(and_r(v599, splat(v591 as u32)), splat(0u32 as u32))), v543);
																							(v578, v579) = (v541, v604);
																							break 'b202;
																						} else {
																							if ((v562 == 18u32)) {
																								'b253: {
																									v608 = (l64(v147)[first(&v541)] as u64);
																									v610 = eq64(v147, splat64(v608 as u64));
																									v611 = bic_r(v541, v610);
																									v612 = any(&v611);
																									if v612 {
																										v616 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v147, v527);
																										v620 = v616;
																										break 'b253;
																									} else {
																										v618 = b14_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v608, v527);
																										v620 = v618;
																										break 'b253;
																									}
																								}
																								v622 = bsl_r(v541, cne_r(v620, splat(4294967295u32 as u32)), v543);
																								(v578, v579) = (v541, v622);
																								break 'b202;
																							} else {
																								if ((v562 == 22u32)) {
																									'b265: {
																										v624 = bsl_r(v541, splat(if false { u32::MAX } else { 0 }), v543);
																										v625 = (l64(v147)[first(&v541)] as u64);
																										v627 = eq64(v147, splat64(v625 as u64));
																										v628 = bic_r(v541, v627);
																										v629 = any(&v628);
																										if v629 {
																											v633 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v147, v527);
																											v637 = v633;
																											break 'b265;
																										} else {
																											v635 = b15_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v625, v527);
																											v637 = v635;
																											break 'b265;
																										}
																									}
																									'b292: {
																										if v629 {
																											v639 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v147, v527, v637);
																											(v643, v644, v645, v646) = (v541, v639, v624, v28);
																											break 'b292;
																										} else {
																											v641 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v625, v527, v637);
																											(v643, v644, v645, v646) = (v541, v641, v624, v28);
																											break 'b292;
																										}
																									}
																									'l292: loop {
																										'b315: {
																											v647 = any(&v643);
																											if v647 {
																												v653 = cne_r(v644, splat(4294967295u32 as u32));
																												v654 = and_r(v643, v653);
																												v655 = any(&v654);
																												if v655 {
																													'b334: {
																														v658 = (l64(v147)[first(&v654)] as u64);
																														v660 = eq64(v147, splat64(v658 as u64));
																														v661 = bic_r(v654, v660);
																														v662 = any(&v661);
																														if v662 {
																															v665 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v654, v147, v644);
																															v669 = v665;
																															break 'b334;
																														} else {
																															v667 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v654, v658, v644);
																															v669 = v667;
																															break 'b334;
																														}
																													}
																													v672 = cne_r(and_r(v669, splat(1u32 as u32)), splat(0u32 as u32));
																													v673 = and_r(v654, v672);
																													v674 = bsl_r(v673, splat(if true { u32::MAX } else { 0 }), v645);
																													v675 = orr_r(v646, v673);
																													v676 = bic_r(v654, v675);
																													v677 = bic_r(v676, v464);
																													v678 = any(&v677);
																													if v678 {
																														'b345: {
																															v680 = (l64(v147)[first(&v677)] as u64);
																															v682 = eq64(v147, splat64(v680 as u64));
																															v683 = bic_r(v677, v682);
																															v684 = any(&v683);
																															if v684 {
																																v687 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v677, v147, v644, v637);
																																v691 = v687;
																																break 'b345;
																															} else {
																																v689 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v677, v680, v644, v637);
																																v691 = v689;
																																break 'b345;
																															}
																														}
																														v692 = bsl_r(v677, v691, v644);
																														(v643, v644, v645, v646) = (v677, v692, v674, v675);
																														continue 'l292;
																													} else {
																														v649 = v674;
																														break 'b315;
																													}
																												} else {
																													v649 = v645;
																													break 'b315;
																												}
																											} else {
																												v649 = v645;
																												break 'b315;
																											}
																										}
																										v650 = bic_r(v541, v464);
																										(v578, v579) = (v650, v649);
																										break 'b202;
																									}
																								} else {
																									if ((v562 == 21u32)) {
																										'b281: {
																											v694 = bsl_r(v541, splat(if false { u32::MAX } else { 0 }), v543);
																											v695 = (l64(v147)[first(&v541)] as u64);
																											v697 = eq64(v147, splat64(v695 as u64));
																											v698 = bic_r(v541, v697);
																											v699 = any(&v698);
																											if v699 {
																												v703 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v147, v527);
																												v707 = v703;
																												break 'b281;
																											} else {
																												v705 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v695, v527);
																												v707 = v705;
																												break 'b281;
																											}
																										}
																										'b305: {
																											if v699 {
																												v709 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v147, v527);
																												(v713, v714, v715, v716) = (v541, v709, v694, v28);
																												break 'b305;
																											} else {
																												v711 = b19_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v695, v527);
																												(v713, v714, v715, v716) = (v541, v711, v694, v28);
																												break 'b305;
																											}
																										}
																										'l305: loop {
																											'b330: {
																												v717 = any(&v713);
																												if v717 {
																													v723 = cne_r(v714, splat(4294967295u32 as u32));
																													v724 = and_r(v713, v723);
																													v725 = any(&v724);
																													if v725 {
																														'b340: {
																															v728 = (l64(v147)[first(&v724)] as u64);
																															v730 = eq64(v147, splat64(v728 as u64));
																															v731 = bic_r(v724, v730);
																															v732 = any(&v731);
																															if v732 {
																																v735 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v724, v147, v714);
																																v739 = v735;
																																break 'b340;
																															} else {
																																v737 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v724, v728, v714);
																																v739 = v737;
																																break 'b340;
																															}
																														}
																														v742 = cne_r(and_r(v739, splat(1u32 as u32)), splat(0u32 as u32));
																														v743 = and_r(v724, v742);
																														v744 = bsl_r(v743, splat(if true { u32::MAX } else { 0 }), v715);
																														v745 = orr_r(v716, v743);
																														v746 = bic_r(v724, v745);
																														v747 = bic_r(v746, v464);
																														v748 = any(&v747);
																														if v748 {
																															'b348: {
																																v750 = (l64(v147)[first(&v747)] as u64);
																																v752 = eq64(v147, splat64(v750 as u64));
																																v753 = bic_r(v747, v752);
																																v754 = any(&v753);
																																if v754 {
																																	v757 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v747, v147, v714, v707);
																																	v761 = v757;
																																	break 'b348;
																																} else {
																																	v759 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v747, v750, v714, v707);
																																	v761 = v759;
																																	break 'b348;
																																}
																															}
																															v762 = bsl_r(v747, v761, v714);
																															(v713, v714, v715, v716) = (v747, v762, v744, v745);
																															continue 'l305;
																														} else {
																															v719 = v744;
																															break 'b330;
																														}
																													} else {
																														v719 = v715;
																														break 'b330;
																													}
																												} else {
																													v719 = v715;
																													break 'b330;
																												}
																											}
																											v720 = bic_r(v541, v464);
																											(v578, v579) = (v720, v719);
																											break 'b202;
																										}
																									} else {
																										if ((v562 == 19u32)) {
																											'b295: {
																												v764 = (l64(v147)[first(&v541)] as u64);
																												v766 = eq64(v147, splat64(v764 as u64));
																												v767 = bic_r(v541, v766);
																												v768 = any(&v767);
																												if v768 {
																													v772 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v147, v527);
																													v776 = v772;
																													break 'b295;
																												} else {
																													v774 = b20_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v541, v764, v527);
																													v776 = v774;
																													break 'b295;
																												}
																											}
																											v778 = bsl_r(v541, cgt_r(v776, splat(1u32 as u32)), v543);
																											(v578, v579) = (v541, v778);
																											break 'b202;
																										} else {
																											v770 = bsl_r(v541, splat(if false { u32::MAX } else { 0 }), v543);
																											(v780, v781, v782, v783) = (v541, splat(0u32 as u32), v770, v28);
																											'l284: loop {
																												'b308: {
																													v784 = any(&v780);
																													if v784 {
																														v790 = lda_u8(add64(v539, splat64(5u64 as u64)), v780);
																														v793 = clt_r(v781, v790);
																														v794 = and_r(v780, v793);
																														v795 = any(&v794);
																														if v795 {
																															v798 = add64(v539, splat64(8u64 as u64));
																															v801 = add64(v798, mul64(cat_w(v781, R([vdupq_n_u32(0); 8])), splat64(2u64 as u64)));
																															v802 = lda_u16(v801, v794);
																															v805 = ceq_r(v802, splat(v563 as u32));
																															v806 = and_r(v794, v805);
																															v807 = bsl_r(v806, splat(if true { u32::MAX } else { 0 }), v782);
																															v808 = orr_r(v783, v806);
																															v809 = bic_r(v794, v808);
																															v810 = bic_r(v809, v464);
																															v811 = lda_u16(v801, v810);
																															v814 = cgt_r(v811, splat(v563 as u32));
																															v815 = and_r(v810, v814);
																															v816 = orr_r(v808, v815);
																															v817 = bic_r(v794, v816);
																															v818 = bic_r(v817, v464);
																															v819 = any(&v818);
																															if v819 {
																																v823 = bsl_r(v818, add_r(v781, splat(1u32 as u32)), v781);
																																(v780, v781, v782, v783) = (v818, v823, v807, v816);
																																continue 'l284;
																															} else {
																																v786 = v807;
																																break 'b308;
																															}
																														} else {
																															v786 = v782;
																															break 'b308;
																														}
																													} else {
																														v786 = v782;
																														break 'b308;
																													}
																												}
																												v787 = bic_r(v541, v464);
																												(v578, v579) = (v787, v786);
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
																			v580 = any(&v578);
																			if v580 {
																				v826 = fla(cx.fp as u64 + 35328, 32);
																				v829 = add64(v826, mul64(cat_w(v542, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
																				v831 = R(core::array::from_fn(|r| vshlq_u32(and_r(v579, splat(1)).0[r], vreinterpretq_s32_u32(vandq_u32(v513.0[r], vdupq_n_u32(31))))));
																				v832 = lda_u32(v829, v578);
																				sta_u32(v829, v578, orr_r(v832, v831));
																				v567 = v579;
																				break 'b193;
																			} else {
																				v567 = v579;
																				break 'b193;
																			}
																		} else {
																			v567 = v543;
																			break 'b193;
																		}
																	}
																	v568 = bic_r(v541, v464);
																	v569 = any(&v568);
																	if v569 {
																		v838 = bsl_r(v568, add_r(v542, splat(1u32 as u32)), v542);
																		if v569 {
																			v841 = (words8(v838)[first(&v568)] as u32);
																			if ((v841 < 8u32)) {
																				(v541, v542, v543) = (v568, v838, v567);
																				continue 'l151;
																			} else {
																				v549 = v567;
																				break 'b152;
																			}
																		} else {
																			v549 = v567;
																			break 'b152;
																		}
																	} else {
																		v549 = v567;
																		break 'b152;
																	}
																}
															}
														} else {
															v549 = v514;
															break 'b152;
														}
													}
													v550 = bic_r(v523, v464);
													v551 = any(&v550);
													if v551 {
														v848 = bsl_r(v550, add_r(v513, splat(1u32 as u32)), v513);
														(v512, v513, v514) = (v550, v848, v549);
														continue 'l84;
													} else {
														v517 = v549;
														break 'b107;
													}
												} else {
													v517 = v514;
													break 'b107;
												}
											} else {
												v517 = v514;
												break 'b107;
											}
										}
										'b131: {
											v518 = bic_r(v498, v464);
											v519 = any(&v518);
											if v519 {
												if v519 {
													v868 = (words8(v477)[first(&v518)] as u32);
													v873 = (words8(and_r(bsl_r(v518, splat(if ((v868.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v518)] as i32);
													if ((v873 != 0)) {
														v853 = 0u32;
														'l153: loop {
															v857 = add_r(add_r(mul_r(add_r(v477, splat(v853 as u32)), splat(v62 as u32)), v227), v457);
															v860 = add64(splat64(v12 as u64), mul64(cat_w(v857, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v861 = fla(cx.fp as u64 + 35328, 32);
															v863 = ((v853 as u64)).wrapping_mul(4u64);
															v865 = ld_u32(((cx.fp as u64 + 35328).wrapping_add((v863 as u64))) as *const u8, iota(0), 32);
															{ let i = words8(v857); stj_u32(v518, v865, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v519 {
																v879 = v853.wrapping_add(1u32);
																if v519 {
																	'b207: {
																		v882 = (v879 < 8u32);
																		if v882 {
																			v887 = bsl_r(v518, splat(if ((v868.wrapping_add(v879) < v60)) { u32::MAX } else { 0 }), splat(if v882 { u32::MAX } else { 0 }));
																			v890 = v887;
																			break 'b207;
																		} else {
																			v890 = splat(if v882 { u32::MAX } else { 0 });
																			break 'b207;
																		}
																	}
																	v892 = (words8(and_r(v890, splat(1)))[first(&v518)] as i32);
																	if ((v892 != 0)) {
																		v853 = v879;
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
										v486 = any(&v498);
										if v486 {
											v898 = bsl_r(v498, add_r(v477, splat(8u32 as u32)), v477);
											if v486 {
												v901 = (words8(v898)[first(&v498)] as u32);
												if ((v901 < v60)) {
													(v476, v477, v478) = (v498, v898, v517);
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
				v1358 = ld_u64(((cx.fp as u64 + 11776)) as *const u8, iota(0), 80);
				v1359 = (((cx.fp as u64 + 11776).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
				v1360 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
				v1361 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
				v1363 = (((v1361.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v1365 = v1359.wrapping_sub(((v1363 as u64)));
				v1366 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, v141, 136);
				{ let i = words8(iota(0)); stjf_u64(add64(splat64(v1365 as u64), cat_w(v1366, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v1370 = fla(cx.fp as u64 + 44552, 152);
				v1372 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(72u64)) as *const u8, iota(0), 80);
				v1373 = (((cx.fp as u64 + 11776).wrapping_add(72u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
				{ let i = words8(iota(0)); stjf_u64(splat64(v1373 as u64), |j| (((cx.fp as u64 + 44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64 + 44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v141, 136), &v9, 136);
				v1377 = fla(cx.fp as u64 + 49664, 152);
				cpy(at((cx.fp as u64 + 49664), iota(0), 152), at((cx.fp as u64 + 44544), iota(0), 152), &v9, 152);
				v1379 = fla(cx.fp as u64 + 29184, 152);
				cpy(at((cx.fp as u64 + 29184), iota(0), 152), at((cx.fp as u64 + 49664), iota(0), 152), &v9, 152);
				cpy(at((cx.fp as u64 + 24320), iota(0), 152), at((cx.fp as u64 + 29184), iota(0), 152), &v9, 152);
				v1383 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, v141, 136);
				v1384 = R(core::array::from_fn(|r| vshlq_u32(v1383.0[r], vdupq_n_s32(-5))));
				v1386 = add_r(v1384, mul_r(splat(2u32 as u32), v141));
				v1388 = clt_r(v93, v1386);
				v1389 = bic_r(v9, v1388);
				v1390 = any(&v1389);
				if v1390 {
					v907 = sub_r(v93, v1386);
					v909 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v1389, v141), 136);
					v910 = mul_r(v907, splat(32u32 as u32));
					v912 = cge_r(v910, v909);
					v913 = and_r(v1389, v912);
					v914 = orr_r(v1388, v913);
					v915 = bic_r(v1389, v914);
					v916 = any(&v915);
					if v916 {
						v919 = sub_r(v909, v910);
						v921 = clt_r(splat(32u32 as u32), v919);
						v922 = bic_r(v915, v921);
						v923 = bsl_r(v922, v919, splat(32u32 as u32));
						if v916 {
							if ((0u32 < v60)) {
								(v926, v927, v928) = (v915, splat(0u32 as u32), splat(if v56 { u32::MAX } else { 0 }));
								'l40: loop {
									'b51: {
										v929 = any(&v926);
										if v929 {
											(v938, v939) = (v926, splat(0u32 as u32));
											'l50: loop {
												v940 = fla(cx.fp as u64 + 35328, 32);
												sta_u32(add64(v940, mul64(cat_w(v939, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v938, splat(0u32 as u32));
												v945 = bic_r(v938, v914);
												v946 = any(&v945);
												if v946 {
													v953 = bsl_r(v945, add_r(v939, splat(1u32 as u32)), v939);
													if v946 {
														v956 = (words8(v953)[first(&v945)] as u32);
														if ((v956 < 8u32)) {
															(v938, v939) = (v945, v953);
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
									v948 = bic_r(v926, v914);
									(v962, v963, v964) = (v948, splat(0u32 as u32), v928);
									'l58: loop {
										'b73: {
											v965 = any(&v962);
											if v965 {
												v972 = clt_r(v963, v923);
												v973 = and_r(v962, v972);
												v974 = any(&v973);
												if v974 {
													'b87: {
														v977 = add_r(v910, v963);
														v978 = (l64(v147)[first(&v973)] as u64);
														v980 = eq64(v147, splat64(v978 as u64));
														v981 = bic_r(v973, v980);
														v982 = any(&v981);
														if v982 {
															v985 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v973, v147, v977);
															v989 = v985;
															break 'b87;
														} else {
															v987 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v973, v978, v977);
															v989 = v987;
															break 'b87;
														}
													}
													'b110: {
														if v974 {
															(v991, v992, v993) = (v973, splat(0u32 as u32), v964);
															'l109: loop {
																v994 = (words8(v927)[first(&v991)] as u32);
																v995 = (words8(v992)[first(&v991)] as u32);
																v996 = v994.wrapping_add(v995);
																if ((v996 >= v60)) {
																	v999 = v993;
																	break 'b110;
																} else {
																	'b148: {
																		v1006 = any(&v991);
																		if v1006 {
																			'b157: {
																				v1011 = (((v11.wrapping_add((((v996 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v1012 = (v1011 & 255u32);
																				v1013 = v1011.wrapping_shr(8u32 as u32);
																				if ((v1012 == 1u32)) {
																					v1021 = lda_u16(v989, v991);
																					v1024 = bsl_r(v991, ceq_r(v1021, splat(v1013 as u32)), v993);
																					(v1028, v1029) = (v991, v1024);
																					break 'b157;
																				} else {
																					if ((v1012 == 2u32)) {
																						v1033 = lda_u16(add64(v989, splat64(2u64 as u64)), v991);
																						v1036 = bsl_r(v991, ceq_r(v1033, splat(v1013 as u32)), v993);
																						(v1028, v1029) = (v991, v1036);
																						break 'b157;
																					} else {
																						if ((v1012 == 3u32)) {
																							v1040 = (v1013 & 255u32);
																							v1041 = v1013.wrapping_shr(8u32 as u32);
																							v1042 = add64(v989, splat64(4u64 as u64));
																							v1043 = lda_u8(v1042, v991);
																							v1046 = ceq_r(and_r(v1043, splat(v1040 as u32)), splat(v1040 as u32));
																							v1047 = v1046;
																							v1048 = and_r(v991, v1047);
																							v1049 = lda_u8(v1042, v1048);
																							v1054 = bsl_r(v991, and_r(v1046, ceq_r(and_r(v1049, splat(v1041 as u32)), splat(0u32 as u32))), v993);
																							(v1028, v1029) = (v991, v1054);
																							break 'b157;
																						} else {
																							if ((v1012 == 18u32)) {
																								'b209: {
																									v1058 = (l64(v147)[first(&v991)] as u64);
																									v1060 = eq64(v147, splat64(v1058 as u64));
																									v1061 = bic_r(v991, v1060);
																									v1062 = any(&v1061);
																									if v1062 {
																										v1066 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v991, v147, v977);
																										v1070 = v1066;
																										break 'b209;
																									} else {
																										v1068 = b14_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v991, v1058, v977);
																										v1070 = v1068;
																										break 'b209;
																									}
																								}
																								v1072 = bsl_r(v991, cne_r(v1070, splat(4294967295u32 as u32)), v993);
																								(v1028, v1029) = (v991, v1072);
																								break 'b157;
																							} else {
																								if ((v1012 == 22u32)) {
																									'b224: {
																										v1074 = bsl_r(v991, splat(if false { u32::MAX } else { 0 }), v993);
																										v1075 = (l64(v147)[first(&v991)] as u64);
																										v1077 = eq64(v147, splat64(v1075 as u64));
																										v1078 = bic_r(v991, v1077);
																										v1079 = any(&v1078);
																										if v1079 {
																											v1083 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v991, v147, v977);
																											v1087 = v1083;
																											break 'b224;
																										} else {
																											v1085 = b15_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v991, v1075, v977);
																											v1087 = v1085;
																											break 'b224;
																										}
																									}
																									'b247: {
																										if v1079 {
																											v1089 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v991, v147, v977, v1087);
																											(v1093, v1094, v1095, v1096) = (v991, v1089, v1074, v28);
																											break 'b247;
																										} else {
																											v1091 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v991, v1075, v977, v1087);
																											(v1093, v1094, v1095, v1096) = (v991, v1091, v1074, v28);
																											break 'b247;
																										}
																									}
																									'l247: loop {
																										'b274: {
																											v1097 = any(&v1093);
																											if v1097 {
																												v1103 = cne_r(v1094, splat(4294967295u32 as u32));
																												v1104 = and_r(v1093, v1103);
																												v1105 = any(&v1104);
																												if v1105 {
																													'b300: {
																														v1108 = (l64(v147)[first(&v1104)] as u64);
																														v1110 = eq64(v147, splat64(v1108 as u64));
																														v1111 = bic_r(v1104, v1110);
																														v1112 = any(&v1111);
																														if v1112 {
																															v1115 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1104, v147, v1094);
																															v1119 = v1115;
																															break 'b300;
																														} else {
																															v1117 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1104, v1108, v1094);
																															v1119 = v1117;
																															break 'b300;
																														}
																													}
																													v1122 = cne_r(and_r(v1119, splat(1u32 as u32)), splat(0u32 as u32));
																													v1123 = and_r(v1104, v1122);
																													v1124 = bsl_r(v1123, splat(if true { u32::MAX } else { 0 }), v1095);
																													v1125 = orr_r(v1096, v1123);
																													v1126 = bic_r(v1104, v1125);
																													v1127 = bic_r(v1126, v914);
																													v1128 = any(&v1127);
																													if v1128 {
																														'b331: {
																															v1130 = (l64(v147)[first(&v1127)] as u64);
																															v1132 = eq64(v147, splat64(v1130 as u64));
																															v1133 = bic_r(v1127, v1132);
																															v1134 = any(&v1133);
																															if v1134 {
																																v1137 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1127, v147, v1094, v1087);
																																v1141 = v1137;
																																break 'b331;
																															} else {
																																v1139 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1127, v1130, v1094, v1087);
																																v1141 = v1139;
																																break 'b331;
																															}
																														}
																														v1142 = bsl_r(v1127, v1141, v1094);
																														(v1093, v1094, v1095, v1096) = (v1127, v1142, v1124, v1125);
																														continue 'l247;
																													} else {
																														v1099 = v1124;
																														break 'b274;
																													}
																												} else {
																													v1099 = v1095;
																													break 'b274;
																												}
																											} else {
																												v1099 = v1095;
																												break 'b274;
																											}
																										}
																										v1100 = bic_r(v991, v914);
																										(v1028, v1029) = (v1100, v1099);
																										break 'b157;
																									}
																								} else {
																									if ((v1012 == 21u32)) {
																										'b237: {
																											v1144 = bsl_r(v991, splat(if false { u32::MAX } else { 0 }), v993);
																											v1145 = (l64(v147)[first(&v991)] as u64);
																											v1147 = eq64(v147, splat64(v1145 as u64));
																											v1148 = bic_r(v991, v1147);
																											v1149 = any(&v1148);
																											if v1149 {
																												v1153 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v991, v147, v977);
																												v1157 = v1153;
																												break 'b237;
																											} else {
																												v1155 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v991, v1145, v977);
																												v1157 = v1155;
																												break 'b237;
																											}
																										}
																										'b261: {
																											if v1149 {
																												v1159 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v991, v147, v977);
																												(v1163, v1164, v1165, v1166) = (v991, v1159, v1144, v28);
																												break 'b261;
																											} else {
																												v1161 = b19_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v991, v1145, v977);
																												(v1163, v1164, v1165, v1166) = (v991, v1161, v1144, v28);
																												break 'b261;
																											}
																										}
																										'l261: loop {
																											'b291: {
																												v1167 = any(&v1163);
																												if v1167 {
																													v1173 = cne_r(v1164, splat(4294967295u32 as u32));
																													v1174 = and_r(v1163, v1173);
																													v1175 = any(&v1174);
																													if v1175 {
																														'b312: {
																															v1178 = (l64(v147)[first(&v1174)] as u64);
																															v1180 = eq64(v147, splat64(v1178 as u64));
																															v1181 = bic_r(v1174, v1180);
																															v1182 = any(&v1181);
																															if v1182 {
																																v1185 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1174, v147, v1164);
																																v1189 = v1185;
																																break 'b312;
																															} else {
																																v1187 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1174, v1178, v1164);
																																v1189 = v1187;
																																break 'b312;
																															}
																														}
																														v1192 = cne_r(and_r(v1189, splat(1u32 as u32)), splat(0u32 as u32));
																														v1193 = and_r(v1174, v1192);
																														v1194 = bsl_r(v1193, splat(if true { u32::MAX } else { 0 }), v1165);
																														v1195 = orr_r(v1166, v1193);
																														v1196 = bic_r(v1174, v1195);
																														v1197 = bic_r(v1196, v914);
																														v1198 = any(&v1197);
																														if v1198 {
																															'b337: {
																																v1200 = (l64(v147)[first(&v1197)] as u64);
																																v1202 = eq64(v147, splat64(v1200 as u64));
																																v1203 = bic_r(v1197, v1202);
																																v1204 = any(&v1203);
																																if v1204 {
																																	v1207 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1197, v147, v1164, v1157);
																																	v1211 = v1207;
																																	break 'b337;
																																} else {
																																	v1209 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1197, v1200, v1164, v1157);
																																	v1211 = v1209;
																																	break 'b337;
																																}
																															}
																															v1212 = bsl_r(v1197, v1211, v1164);
																															(v1163, v1164, v1165, v1166) = (v1197, v1212, v1194, v1195);
																															continue 'l261;
																														} else {
																															v1169 = v1194;
																															break 'b291;
																														}
																													} else {
																														v1169 = v1165;
																														break 'b291;
																													}
																												} else {
																													v1169 = v1165;
																													break 'b291;
																												}
																											}
																											v1170 = bic_r(v991, v914);
																											(v1028, v1029) = (v1170, v1169);
																											break 'b157;
																										}
																									} else {
																										if ((v1012 == 19u32)) {
																											'b250: {
																												v1214 = (l64(v147)[first(&v991)] as u64);
																												v1216 = eq64(v147, splat64(v1214 as u64));
																												v1217 = bic_r(v991, v1216);
																												v1218 = any(&v1217);
																												if v1218 {
																													v1222 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v991, v147, v977);
																													v1226 = v1222;
																													break 'b250;
																												} else {
																													v1224 = b20_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v991, v1214, v977);
																													v1226 = v1224;
																													break 'b250;
																												}
																											}
																											v1228 = bsl_r(v991, cgt_r(v1226, splat(1u32 as u32)), v993);
																											(v1028, v1029) = (v991, v1228);
																											break 'b157;
																										} else {
																											v1220 = bsl_r(v991, splat(if false { u32::MAX } else { 0 }), v993);
																											(v1230, v1231, v1232, v1233) = (v991, splat(0u32 as u32), v1220, v28);
																											'l240: loop {
																												'b264: {
																													v1234 = any(&v1230);
																													if v1234 {
																														v1240 = lda_u8(add64(v989, splat64(5u64 as u64)), v1230);
																														v1243 = clt_r(v1231, v1240);
																														v1244 = and_r(v1230, v1243);
																														v1245 = any(&v1244);
																														if v1245 {
																															v1248 = add64(v989, splat64(8u64 as u64));
																															v1251 = add64(v1248, mul64(cat_w(v1231, R([vdupq_n_u32(0); 8])), splat64(2u64 as u64)));
																															v1252 = lda_u16(v1251, v1244);
																															v1255 = ceq_r(v1252, splat(v1013 as u32));
																															v1256 = and_r(v1244, v1255);
																															v1257 = bsl_r(v1256, splat(if true { u32::MAX } else { 0 }), v1232);
																															v1258 = orr_r(v1233, v1256);
																															v1259 = bic_r(v1244, v1258);
																															v1260 = bic_r(v1259, v914);
																															v1261 = lda_u16(v1251, v1260);
																															v1264 = cgt_r(v1261, splat(v1013 as u32));
																															v1265 = and_r(v1260, v1264);
																															v1266 = orr_r(v1258, v1265);
																															v1267 = bic_r(v1244, v1266);
																															v1268 = bic_r(v1267, v914);
																															v1269 = any(&v1268);
																															if v1269 {
																																v1273 = bsl_r(v1268, add_r(v1231, splat(1u32 as u32)), v1231);
																																(v1230, v1231, v1232, v1233) = (v1268, v1273, v1257, v1266);
																																continue 'l240;
																															} else {
																																v1236 = v1257;
																																break 'b264;
																															}
																														} else {
																															v1236 = v1232;
																															break 'b264;
																														}
																													} else {
																														v1236 = v1232;
																														break 'b264;
																													}
																												}
																												v1237 = bic_r(v991, v914);
																												(v1028, v1029) = (v1237, v1236);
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
																			v1030 = any(&v1028);
																			if v1030 {
																				v1276 = fla(cx.fp as u64 + 35328, 32);
																				v1279 = add64(v1276, mul64(cat_w(v992, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
																				v1281 = R(core::array::from_fn(|r| vshlq_u32(and_r(v1029, splat(1)).0[r], vreinterpretq_s32_u32(vandq_u32(v963.0[r], vdupq_n_u32(31))))));
																				v1282 = lda_u32(v1279, v1028);
																				sta_u32(v1279, v1028, orr_r(v1282, v1281));
																				v1017 = v1029;
																				break 'b148;
																			} else {
																				v1017 = v1029;
																				break 'b148;
																			}
																		} else {
																			v1017 = v993;
																			break 'b148;
																		}
																	}
																	v1018 = bic_r(v991, v914);
																	v1019 = any(&v1018);
																	if v1019 {
																		v1288 = bsl_r(v1018, add_r(v992, splat(1u32 as u32)), v992);
																		if v1019 {
																			v1291 = (words8(v1288)[first(&v1018)] as u32);
																			if ((v1291 < 8u32)) {
																				(v991, v992, v993) = (v1018, v1288, v1017);
																				continue 'l109;
																			} else {
																				v999 = v1017;
																				break 'b110;
																			}
																		} else {
																			v999 = v1017;
																			break 'b110;
																		}
																	} else {
																		v999 = v1017;
																		break 'b110;
																	}
																}
															}
														} else {
															v999 = v964;
															break 'b110;
														}
													}
													v1000 = bic_r(v973, v914);
													v1001 = any(&v1000);
													if v1001 {
														v1298 = bsl_r(v1000, add_r(v963, splat(1u32 as u32)), v963);
														(v962, v963, v964) = (v1000, v1298, v999);
														continue 'l58;
													} else {
														v967 = v999;
														break 'b73;
													}
												} else {
													v967 = v964;
													break 'b73;
												}
											} else {
												v967 = v964;
												break 'b73;
											}
										}
										'b90: {
											v968 = bic_r(v948, v914);
											v969 = any(&v968);
											if v969 {
												if v969 {
													v1318 = (words8(v927)[first(&v968)] as u32);
													v1323 = (words8(and_r(bsl_r(v968, splat(if ((v1318.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v968)] as i32);
													if ((v1323 != 0)) {
														v1303 = 0u32;
														'l111: loop {
															v1307 = add_r(add_r(mul_r(add_r(v927, splat(v1303 as u32)), splat(v62 as u32)), v1386), v907);
															v1310 = add64(splat64(v12 as u64), mul64(cat_w(v1307, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v1311 = fla(cx.fp as u64 + 35328, 32);
															v1313 = ((v1303 as u64)).wrapping_mul(4u64);
															v1315 = ld_u32(((cx.fp as u64 + 35328).wrapping_add((v1313 as u64))) as *const u8, iota(0), 32);
															{ let i = words8(v1307); stj_u32(v968, v1315, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v969 {
																v1329 = v1303.wrapping_add(1u32);
																if v969 {
																	'b162: {
																		v1332 = (v1329 < 8u32);
																		if v1332 {
																			v1337 = bsl_r(v968, splat(if ((v1318.wrapping_add(v1329) < v60)) { u32::MAX } else { 0 }), splat(if v1332 { u32::MAX } else { 0 }));
																			v1340 = v1337;
																			break 'b162;
																		} else {
																			v1340 = splat(if v1332 { u32::MAX } else { 0 });
																			break 'b162;
																		}
																	}
																	v1342 = (words8(and_r(v1340, splat(1)))[first(&v968)] as i32);
																	if ((v1342 != 0)) {
																		v1303 = v1329;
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
										v936 = any(&v948);
										if v936 {
											v1348 = bsl_r(v948, add_r(v927, splat(8u32 as u32)), v927);
											if v936 {
												v1351 = (words8(v1348)[first(&v948)] as u32);
												if ((v1351 < v60)) {
													(v926, v927, v928) = (v948, v1348, v967);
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
