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

/// What a function of the kernel reads of its launch: its group's, its chunk's first thread, its lanes' frame, the
/// group's threadgroup memory, the kernel's arguments.
#[derive(Clone, Copy)]
struct Cx<'a> {
	l: &'a Launch,
	lid0: u32,
	fp: *mut u8,
	tg: *mut u8,
	argv: *const *const u8,
}

/// `tape_code`, called.
#[inline(never)]
unsafe fn b1_tape_code(cx: Cx, k: R<8>, fa0: u64, a1: R<8>) -> R<16> {
	let mut v0: R<8>;
	let mut v1: R<16>;
	let mut v2: u64;
	let mut v3: R<16>;
	let mut v5: R<8>;
	let mut v6: R<16>;
	let mut v7: R<16>;
	let mut v8: R<8>;
	let mut v9: R<8>;
	let mut v10: R<16>;
	let mut v11: R<16>;
	let mut v12: u64;
	let mut v13: R<8>;
	let mut v14: R<8>;
	let mut v15: R<8>;
	let mut v16: bool;
	let mut v18: R<8>;
	let mut v22: R<8>;
	let mut v20: R<8>;
	let mut v23: R<16>;
	let mut v24: R<16>;
	let mut v25: R<16>;
	'b3: {
		v0 = k;
		v1 = r64(core::array::from_fn(|j| fa0.wrapping_add(j as u64 * 152)));
		v2 = 24u64;
		v3 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (fa0).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v0); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v5 = a1;
		v6 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v7 = r64(core::array::from_fn(|j| cx.fp as u64 + 100 + j as u64 * 152));
		v8 = ld_u32(((cx.fp as u64 + 100)) as *const u8, iota(0), 152);
		v9 = v8;
		v10 = sx64(v9);
		v11 = add64(v6, v10);
		v12 = (l64(v3)[first(&v0)] as u64);
		v13 = eq64(v3, splat64(v12 as u64));
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = b9_tape_number(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, (cx.fp as u64 + 0), v5);
			v22 = v18;
			break 'b3;
		} else {
			v20 = b21_tape_number(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v12, v5);
			v22 = v20;
			break 'b3;
		}
	}
	v23 = cat_w(v22, R([vdupq_n_u32(0); 8]));
	v24 = mul64(v23, splat64(v2 as u64));
	v25 = add64(v11, v24);
	return v25;
}

/// `tape_next`, called.
#[inline(never)]
unsafe fn b2_tape_next(cx: Cx, k: R<8>, fa0: u64, a1: R<8>) -> R<8> {
	let mut v0: bool;
	let mut v1: bool;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: R<8>;
	let mut v7: R<16>;
	let mut v8: u64;
	let mut v9: u32;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<16>;
	let mut v18: R<8>;
	let mut v19: R<16>;
	let mut v20: R<16>;
	let mut v21: R<16>;
	let mut v22: R<16>;
	let mut v23: u64;
	let mut v24: R<8>;
	let mut v25: R<8>;
	let mut v26: R<8>;
	let mut v27: u64;
	let mut v28: R<8>;
	let mut v29: bool;
	let mut v31: R<8>;
	let mut v32: u64;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: u64;
	let mut v37: R<8>;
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
	let mut v49: R<16>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: R<16>;
	let mut v54: R<16>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: bool;
	let mut v104: u64;
	let mut v105: R<16>;
	let mut v106: R<8>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v109: bool;
	let mut v59: R<16>;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<16>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: bool;
	let mut v112: R<8>;
	let mut v113: R<8>;
	let mut v114: R<8>;
	let mut v115: R<8>;
	let mut v116: R<16>;
	let mut v117: R<8>;
	let mut v118: bool;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: R<8>;
	let mut v102: bool;
	let mut v71: R<8>;
	let mut v72: R<16>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: R<16>;
	let mut v77: R<16>;
	let mut v78: R<8>;
	let mut v79: R<8>;
	let mut v80: R<8>;
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: R<16>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: u64;
	let mut v87: R<16>;
	let mut v88: R<16>;
	let mut v121: R<8>;
	let mut v122: u64;
	let mut v123: R<8>;
	let mut v124: R<8>;
	let mut v125: R<8>;
	let mut v126: u64;
	let mut v127: R<8>;
	let mut v128: R<8>;
	let mut v129: R<8>;
	let mut v130: R<8>;
	let mut v131: bool;
	let mut v134: R<16>;
	let mut v135: R<16>;
	let mut v136: R<16>;
	let mut v188: u64;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: u64;
	let mut v193: R<8>;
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
	let mut v147: R<16>;
	let mut v148: R<8>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v151: R<16>;
	let mut v152: R<16>;
	let mut v153: R<8>;
	let mut v154: R<8>;
	let mut v155: bool;
	let mut v207: R<16>;
	let mut v208: R<16>;
	let mut v209: R<16>;
	let mut v210: R<8>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v213: bool;
	let mut v157: R<16>;
	let mut v158: R<8>;
	let mut v159: R<8>;
	let mut v160: R<8>;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v163: R<16>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: bool;
	let mut v215: R<16>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v221: R<8>;
	let mut v224: R<8>;
	let mut v169: R<8>;
	let mut v170: R<16>;
	let mut v171: R<8>;
	let mut v172: R<8>;
	let mut v173: R<8>;
	let mut v174: R<16>;
	let mut v175: R<16>;
	let mut v176: R<8>;
	let mut v177: R<8>;
	let mut v178: R<8>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: R<16>;
	let mut v182: R<8>;
	let mut v183: R<8>;
	let mut v184: R<16>;
	let mut v185: R<16>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v232: bool;
	let mut v241: R<8>;
	let mut v235: u32;
	let mut v236: u64;
	let mut v237: u64;
	let mut v238: R<16>;
	let mut v239: R<8>;
	let mut v242: R<8>;
	let mut v243: R<8>;
	let mut v244: R<8>;
	let mut v245: R<8>;
	let mut v246: R<8>;
	let mut v247: R<8>;
	let mut v248: R<8>;
	let mut v249: R<8>;
	let mut v251: R<16>;
	let mut v255: R<16>;
	let mut v253: R<16>;
	let mut v256: R<16>;
	let mut v257: R<16>;
	let mut v258: R<16>;
	let mut v259: R<8>;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v262: bool;
	let mut v264: R<16>;
	let mut v265: R<8>;
	let mut v266: R<8>;
	let mut v267: R<8>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v273: R<8>;
	let mut v274: R<8>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v288: R<8>;
	let mut v282: u32;
	let mut v283: u64;
	let mut v284: u64;
	let mut v285: R<16>;
	let mut v286: R<8>;
	let mut v289: R<8>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v296: R<8>;
	let mut v297: R<8>;
	let mut v298: R<8>;
	let mut v299: R<8>;
	let mut v300: R<8>;
	let mut v301: R<8>;
	'b5: {
		v0 = false;
		v1 = true;
		v2 = 32u64;
		v3 = 2u64;
		v4 = 0u64;
		v5 = 1u64;
		v6 = k;
		v7 = r64(core::array::from_fn(|j| fa0.wrapping_add(j as u64 * 152)));
		v8 = 16u64;
		v9 = 0u32;
		v10 = 4294967295u32;
		v11 = 0u64;
		v12 = 1u32;
		v13 = 16u32;
		v14 = 4u32;
		v15 = 4u64;
		v16 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (fa0).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v6); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v18 = a1;
		v19 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v20 = add64(v16, splat64(v8 as u64));
		v21 = r64(core::array::from_fn(|j| cx.fp as u64 + 8 + j as u64 * 152));
		v22 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v23 = (((cx.fp as u64 + 8).wrapping_add(first(&v6) as u64 * 152)) as *const u64).read_unaligned();
		v24 = ceq_r(v18, splat(v9 as u32));
		v25 = v24;
		v26 = and_r(v6, v25);
		v27 = (v10 as u64);
		v28 = bic_r(v6, v26);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = sub_r(v18, splat(v12 as u32));
				v32 = (((cx.fp as u64 + 0).wrapping_add(first(&v28) as u64 * 152)) as *const u64).read_unaligned();
				v33 = eq64(v19, splat64(v32 as u64));
				v34 = v33;
				v35 = bic_r(v28, v34);
				v36 = (l64(v20)[first(&v28)] as u64);
				v37 = eq64(v20, splat64(v36 as u64));
				v38 = v37;
				v39 = bic_r(v28, v38);
				v40 = orr_r(v35, v39);
				v41 = any(&v40);
				if v41 {
					v44 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v28, v19, (cx.fp as u64 + 0).wrapping_add(16u64), v23, v9, v31);
					v48 = v44;
					break 'b6;
				} else {
					v46 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v28, v32, v36, v23, v9, v31);
					v48 = v46;
					break 'b6;
				}
			}
			v49 = and_r(v48, splat64(v5 as u64));
			v50 = eq64(v49, splat64(v4 as u64));
			v51 = v50;
			v52 = and_r(v28, v51);
			v53 = cat_w(v31, R([vdupq_n_u32(0); 8]));
			v54 = bsl_w(v52, v53, splat64(v27 as u64));
			v55 = orr_r(v26, v52);
			v56 = bic_r(v28, v55);
			v57 = any(&v56);
			if v57 {
				v59 = shr64(v48, (v3 as u32) % 64);
				v60 = lo::<8, 16>(v59);
				v61 = sub_r(v60, splat(v12 as u32));
				v62 = cge_r(v61, v18);
				v63 = v62;
				v64 = and_r(v56, v63);
				v65 = bsl_w(v64, splat64(v27 as u64), v54);
				v66 = orr_r(v55, v64);
				v67 = bic_r(v56, v66);
				v68 = any(&v67);
				if v68 {
					v71 = sub_r(v18, v60);
					v72 = and_r(v48, splat64(v3 as u64));
					v73 = ne64(v72, splat64(v4 as u64));
					v74 = v73;
					v75 = and_r(v67, v74);
					v76 = cat_w(v71, R([vdupq_n_u32(0); 8]));
					v77 = bsl_w(v75, v76, v65);
					v78 = orr_r(v66, v75);
					v79 = bic_r(v67, v78);
					v80 = ceq_r(v71, splat(v9 as u32));
					v81 = v80;
					v82 = and_r(v79, v81);
					v83 = bsl_w(v82, splat64(v27 as u64), v77);
					v84 = orr_r(v78, v82);
					v85 = bic_r(v79, v84);
					v86 = v5.wrapping_shl(v2 as u32);
					v87 = orr_r(splat64(v86 as u64), v76);
					v88 = bsl_w(v85, v87, v83);
					(v91, v92, v93, v94, v95) = (v6, v88, splat64(v11 as u64), splat64(v11 as u64), splat64(v11 as u64));
					break 'b5;
				} else {
					(v91, v92, v93, v94, v95) = (v6, v65, splat64(v11 as u64), splat64(v11 as u64), splat64(v11 as u64));
					break 'b5;
				}
			} else {
				(v91, v92, v93, v94, v95) = (v6, v54, splat64(v11 as u64), splat64(v11 as u64), splat64(v11 as u64));
				break 'b5;
			}
		} else {
			(v91, v92, v93, v94, v95) = (v6, splat64(v27 as u64), splat64(v11 as u64), splat64(v11 as u64), splat64(v11 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b13: {
			v96 = any(&v91);
			if v96 {
				v104 = v5.wrapping_shl(v2 as u32);
				v105 = and_r(v92, splat64(v104 as u64));
				v106 = ne64(v105, splat64(v4 as u64));
				v107 = v106;
				v108 = and_r(v91, v107);
				v109 = any(&v108);
				if v109 {
					'b22: {
						v112 = lo::<8, 16>(v92);
						v113 = ceq_r(v112, splat(v9 as u32));
						v114 = v113;
						v115 = and_r(v108, v114);
						v116 = bsl_w(v115, splat64(v27 as u64), v93);
						v117 = bic_r(v108, v115);
						v118 = any(&v117);
						if v118 {
							'b26: {
								v121 = sub_r(v112, splat(v12 as u32));
								v122 = (((cx.fp as u64 + 0).wrapping_add(first(&v117) as u64 * 152)) as *const u64).read_unaligned();
								v123 = eq64(v19, splat64(v122 as u64));
								v124 = v123;
								v125 = bic_r(v117, v124);
								v126 = (l64(v20)[first(&v117)] as u64);
								v127 = eq64(v20, splat64(v126 as u64));
								v128 = v127;
								v129 = bic_r(v117, v128);
								v130 = orr_r(v125, v129);
								v131 = any(&v130);
								if v131 {
									v139 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v117, v19, (cx.fp as u64 + 0).wrapping_add(16u64), v23, v9, v121);
									v140 = bsl_w(v117, v139, v94);
									v145 = v140;
									break 'b26;
								} else {
									v142 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v117, v122, v126, v23, v9, v121);
									v143 = bsl_w(v117, v142, v94);
									v145 = v143;
									break 'b26;
								}
							}
							v146 = bsl_w(v117, v145, v95);
							v147 = and_r(v146, splat64(v5 as u64));
							v148 = eq64(v147, splat64(v4 as u64));
							v149 = v148;
							v150 = and_r(v117, v149);
							v151 = cat_w(v121, R([vdupq_n_u32(0); 8]));
							v152 = bsl_w(v150, v151, v116);
							v153 = orr_r(v115, v150);
							v154 = bic_r(v117, v153);
							v155 = any(&v154);
							if v155 {
								v157 = shr64(v146, (v3 as u32) % 64);
								v158 = lo::<8, 16>(v157);
								v159 = sub_r(v158, splat(v12 as u32));
								v160 = cge_r(v159, v112);
								v161 = v160;
								v162 = and_r(v154, v161);
								v163 = bsl_w(v162, splat64(v27 as u64), v152);
								v164 = orr_r(v153, v162);
								v165 = bic_r(v154, v164);
								v166 = any(&v165);
								if v166 {
									v169 = sub_r(v112, v158);
									v170 = and_r(v146, splat64(v3 as u64));
									v171 = ne64(v170, splat64(v4 as u64));
									v172 = v171;
									v173 = and_r(v165, v172);
									v174 = cat_w(v169, R([vdupq_n_u32(0); 8]));
									v175 = bsl_w(v173, v174, v163);
									v176 = orr_r(v164, v173);
									v177 = bic_r(v165, v176);
									v178 = ceq_r(v169, splat(v9 as u32));
									v179 = v178;
									v180 = and_r(v177, v179);
									v181 = bsl_w(v180, splat64(v27 as u64), v175);
									v182 = orr_r(v176, v180);
									v183 = bic_r(v177, v182);
									v184 = orr_r(splat64(v104 as u64), v174);
									v185 = bsl_w(v183, v184, v181);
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
			v99 = ceq_r(v98, splat(v10 as u32));
			v100 = v99;
			v101 = bic_r(v6, v100);
			v102 = any(&v101);
			if v102 {
				'b27: {
					v188 = (((cx.fp as u64 + 0).wrapping_add(first(&v101) as u64 * 152)) as *const u64).read_unaligned();
					v189 = eq64(v19, splat64(v188 as u64));
					v190 = v189;
					v191 = bic_r(v101, v190);
					v192 = (l64(v20)[first(&v101)] as u64);
					v193 = eq64(v20, splat64(v192 as u64));
					v194 = v193;
					v195 = bic_r(v101, v194);
					v196 = orr_r(v191, v195);
					v197 = any(&v196);
					if v197 {
						v202 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v101, v19, (cx.fp as u64 + 0).wrapping_add(16u64), v23, v9, v98);
						v206 = v202;
						break 'b27;
					} else {
						v204 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v101, v188, v192, v23, v9, v98);
						v206 = v204;
						break 'b27;
					}
				}
				'b34: {
					v207 = v206;
					v208 = v207;
					v209 = and_r(v208, splat64(v5 as u64));
					v210 = ne64(v209, splat64(v4 as u64));
					v211 = v210;
					v212 = bic_r(v101, v211);
					v213 = any(&v212);
					if v213 {
						v215 = shr64(v208, (v5 as u32) % 64);
						v216 = lo::<8, 16>(v215);
						v217 = clt_r(v216, splat(v12 as u32));
						v218 = v217;
						v219 = bic_r(v212, v218);
						v220 = bsl_r(v219, v216, splat(v12 as u32));
						v221 = bsl_r(v212, v220, splat(v12 as u32));
						v224 = v221;
						break 'b34;
					} else {
						v224 = splat(v12 as u32);
						break 'b34;
					}
				}
				'b37: {
					v225 = add_r(v98, v224);
					v226 = add_r(v98, splat(v12 as u32));
					v227 = clt_r(v225, v226);
					v228 = v227;
					v229 = bic_r(v101, v228);
					v230 = bsl_r(v229, v225, v226);
					v231 = bsl_r(v101, splat(if v0 { u32::MAX } else { 0 }), splat(if v1 { u32::MAX } else { 0 }));
					v232 = v0;
					if v232 {
						v241 = splat(v13 as u32);
						break 'b37;
					} else {
						v235 = v14.checked_div(v14).unwrap_or(0);
						v236 = (v235 as u64);
						v237 = v236.wrapping_mul(v15);
						v238 = add64(v20, splat64(v237 as u64));
						v239 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v237 as u64))) as *const u8, iota(0), 152);
						v241 = v239;
						break 'b37;
					}
				}
				'b40: {
					v242 = clt_r(v230, v241);
					v243 = v242;
					v244 = bic_r(v101, v243);
					v245 = bsl_r(v244, v241, v230);
					v246 = clt_r(v245, v226);
					v247 = v246;
					v248 = bic_r(v101, v247);
					v249 = bsl_r(v248, v245, v226);
					if v197 {
						v251 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v101, v19, (cx.fp as u64 + 0).wrapping_add(16u64), v23, v9, v18);
						v255 = v251;
						break 'b40;
					} else {
						v253 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v101, v188, v192, v23, v9, v18);
						v255 = v253;
						break 'b40;
					}
				}
				'b43: {
					v256 = v255;
					v257 = v256;
					v258 = and_r(v257, splat64(v5 as u64));
					v259 = ne64(v258, splat64(v4 as u64));
					v260 = v259;
					v261 = bic_r(v101, v260);
					v262 = any(&v261);
					if v262 {
						v264 = shr64(v257, (v5 as u32) % 64);
						v265 = lo::<8, 16>(v264);
						v266 = clt_r(v265, splat(v12 as u32));
						v267 = v266;
						v268 = bic_r(v261, v267);
						v269 = bsl_r(v268, v265, splat(v12 as u32));
						v270 = bsl_r(v261, v269, splat(v12 as u32));
						v273 = v270;
						break 'b43;
					} else {
						v273 = splat(v12 as u32);
						break 'b43;
					}
				}
				'b46: {
					v274 = add_r(v18, v273);
					v275 = add_r(v18, splat(v12 as u32));
					v276 = clt_r(v274, v275);
					v277 = v276;
					v278 = bic_r(v101, v277);
					v279 = bsl_r(v278, v274, v275);
					if v232 {
						v288 = splat(v13 as u32);
						break 'b46;
					} else {
						v282 = v14.checked_div(v14).unwrap_or(0);
						v283 = (v282 as u64);
						v284 = v283.wrapping_mul(v15);
						v285 = add64(v20, splat64(v284 as u64));
						v286 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v284 as u64))) as *const u8, iota(0), 152);
						v288 = v286;
						break 'b46;
					}
				}
				v289 = clt_r(v279, v288);
				v290 = v289;
				v291 = bic_r(v101, v290);
				v292 = bsl_r(v291, v288, v279);
				v293 = clt_r(v292, v275);
				v294 = v293;
				v295 = bic_r(v101, v294);
				v296 = bsl_r(v295, v292, v275);
				v297 = clt_r(v296, v249);
				v298 = v297;
				v299 = bic_r(v101, v298);
				v300 = bsl_r(v299, splat(v10 as u32), v296);
				v301 = bsl_r(v101, v300, splat(v10 as u32));
				v200 = v301;
				break 'b25;
			} else {
				v200 = splat(v10 as u32);
				break 'b25;
			}
		}
		return v200;
	}
}

/// `tape_siblings_end`, called.
#[inline(never)]
unsafe fn b3_tape_siblings_end(cx: Cx, k: R<8>, fa0: u64, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v1: R<16>;
	let mut v2: u32;
	let mut v3: u32;
	let mut v4: R<16>;
	let mut v6: R<8>;
	let mut v7: u64;
	let mut v8: R<8>;
	let mut v9: R<8>;
	let mut v10: R<8>;
	let mut v11: bool;
	let mut v13: R<8>;
	let mut v17: R<8>;
	let mut v15: R<8>;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v24: R<8>;
	let mut v25: R<8>;
	let mut v26: R<8>;
	let mut v27: bool;
	let mut v30: R<8>;
	let mut v32: R<8>;
	let mut v36: R<8>;
	let mut v34: R<8>;
	let mut v37: R<8>;
	'b3: {
		v0 = k;
		v1 = r64(core::array::from_fn(|j| fa0.wrapping_add(j as u64 * 152)));
		v2 = 4294967295u32;
		v3 = 0u32;
		v4 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (fa0).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v0); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v6 = a1;
		v7 = (l64(v4)[first(&v0)] as u64);
		v8 = eq64(v4, splat64(v7 as u64));
		v9 = v8;
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = b10_tape_parent(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, (cx.fp as u64 + 0), v6);
			v17 = v13;
			break 'b3;
		} else {
			v15 = b22_tape_parent(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, v7, v6);
			v17 = v15;
			break 'b3;
		}
	}
	'b8: {
		v18 = ceq_r(v17, splat(v2 as u32));
		v19 = v18;
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			'b9: {
				v23 = (l64(v4)[first(&v20)] as u64);
				v24 = eq64(v4, splat64(v23 as u64));
				v25 = v24;
				v26 = bic_r(v20, v25);
				v27 = any(&v26);
				if v27 {
					v32 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v20, (cx.fp as u64 + 0), v17);
					v36 = v32;
					break 'b9;
				} else {
					v34 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v20, v23, v17);
					v36 = v34;
					break 'b9;
				}
			}
			v37 = bsl_r(v20, v36, splat(v3 as u32));
			v30 = v37;
			break 'b8;
		} else {
			v30 = splat(v3 as u32);
			break 'b8;
		}
	}
	return v30;
}

/// `tape_next_in`, called.
#[inline(never)]
unsafe fn b4_tape_next_in(cx: Cx, k: R<8>, fa0: u64, a1: R<8>, a2: R<8>) -> R<8> {
	let mut v0: u64;
	let mut v1: u64;
	let mut v2: R<8>;
	let mut v3: R<16>;
	let mut v4: u64;
	let mut v5: u32;
	let mut v6: u32;
	let mut v7: u32;
	let mut v8: u64;
	let mut v9: u32;
	let mut v10: R<16>;
	let mut v12: R<8>;
	let mut v13: R<8>;
	let mut v14: R<16>;
	let mut v15: R<16>;
	let mut v16: R<16>;
	let mut v17: R<16>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<8>;
	let mut v21: R<8>;
	let mut v22: R<8>;
	let mut v23: u64;
	let mut v24: R<8>;
	let mut v25: R<8>;
	let mut v26: R<8>;
	let mut v27: R<8>;
	let mut v28: bool;
	let mut v30: R<16>;
	let mut v34: R<16>;
	let mut v32: R<16>;
	let mut v35: R<16>;
	let mut v36: R<8>;
	let mut v37: R<8>;
	let mut v38: R<8>;
	let mut v39: bool;
	let mut v41: R<16>;
	let mut v42: R<8>;
	let mut v43: R<8>;
	let mut v44: R<8>;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: R<16>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: R<8>;
	let mut v72: R<8>;
	let mut v73: R<8>;
	'b3: {
		v0 = 0u64;
		v1 = 1u64;
		v2 = k;
		v3 = r64(core::array::from_fn(|j| fa0.wrapping_add(j as u64 * 152)));
		v4 = 16u64;
		v5 = 0u32;
		v6 = 1u32;
		v7 = 4u32;
		v8 = 4u64;
		v9 = 4294967295u32;
		v10 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (fa0).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v2); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v12 = a1;
		v13 = a2;
		v14 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v15 = add64(v10, splat64(v4 as u64));
		v16 = r64(core::array::from_fn(|j| cx.fp as u64 + 8 + j as u64 * 152));
		v17 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v18 = (((cx.fp as u64 + 8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v19 = (((cx.fp as u64 + 0).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v20 = eq64(v14, splat64(v19 as u64));
		v21 = v20;
		v22 = bic_r(v2, v21);
		v23 = (l64(v15)[first(&v2)] as u64);
		v24 = eq64(v15, splat64(v23 as u64));
		v25 = v24;
		v26 = bic_r(v2, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v30 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v2, v14, (cx.fp as u64 + 0).wrapping_add(16u64), v18, v5, v12);
			v34 = v30;
			break 'b3;
		} else {
			v32 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v2, v19, v23, v18, v5, v12);
			v34 = v32;
			break 'b3;
		}
	}
	'b6: {
		v35 = and_r(v34, splat64(v1 as u64));
		v36 = ne64(v35, splat64(v0 as u64));
		v37 = v36;
		v38 = bic_r(v2, v37);
		v39 = any(&v38);
		if v39 {
			v41 = shr64(v34, (v1 as u32) % 64);
			v42 = lo::<8, 16>(v41);
			v43 = clt_r(v42, splat(v6 as u32));
			v44 = v43;
			v45 = bic_r(v38, v44);
			v46 = bsl_r(v45, v42, splat(v6 as u32));
			v47 = bsl_r(v38, v46, splat(v6 as u32));
			v50 = v47;
			break 'b6;
		} else {
			v50 = splat(v6 as u32);
			break 'b6;
		}
	}
	v51 = add_r(v12, v50);
	v52 = add_r(v12, splat(v6 as u32));
	v53 = clt_r(v51, v52);
	v54 = v53;
	v55 = bic_r(v2, v54);
	v56 = bsl_r(v55, v51, v52);
	v57 = v7.checked_div(v7).unwrap_or(0);
	v58 = (v57 as u64);
	v59 = v58.wrapping_mul(v8);
	v60 = add64(v15, splat64(v59 as u64));
	v61 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v59 as u64))) as *const u8, iota(0), 152);
	v62 = clt_r(v56, v61);
	v63 = v62;
	v64 = bic_r(v2, v63);
	v65 = bsl_r(v64, v61, v56);
	v66 = clt_r(v65, v52);
	v67 = v66;
	v68 = bic_r(v2, v67);
	v69 = bsl_r(v68, v65, v52);
	v70 = clt_r(v69, v13);
	v71 = v70;
	v72 = bic_r(v2, v71);
	v73 = bsl_r(v72, splat(v9 as u32), v69);
	return v73;
}

/// `tape_flags`, called.
#[inline(never)]
unsafe fn b5_tape_flags(cx: Cx, k: R<8>, fa0: u64, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v1: R<16>;
	let mut v2: u64;
	let mut v3: R<16>;
	let mut v5: R<8>;
	let mut v6: u64;
	let mut v7: R<8>;
	let mut v8: R<8>;
	let mut v9: R<8>;
	let mut v10: bool;
	let mut v12: R<16>;
	let mut v16: R<16>;
	let mut v14: R<16>;
	let mut v17: R<16>;
	let mut v18: R<8>;
	let mut v19: R<8>;
	'b3: {
		v0 = k;
		v1 = r64(core::array::from_fn(|j| fa0.wrapping_add(j as u64 * 152)));
		v2 = 4u64;
		v3 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (fa0).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v0); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v5 = a1;
		v6 = (l64(v3)[first(&v0)] as u64);
		v7 = eq64(v3, splat64(v6 as u64));
		v8 = v7;
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v12 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, (cx.fp as u64 + 0), v5);
			v16 = v12;
			break 'b3;
		} else {
			v14 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v6, v5);
			v16 = v14;
			break 'b3;
		}
	}
	v17 = add64(v16, splat64(v2 as u64));
	v18 = lda_u8(v17, v0);
	v19 = v18;
	return v19;
}

/// `tape_end_of`, called.
#[inline(never)]
unsafe fn b6_tape_end_of(cx: Cx, k: R<8>, fa0: u64, a1: R<8>) -> R<8> {
	let mut v0: u64;
	let mut v1: u64;
	let mut v2: R<8>;
	let mut v3: R<16>;
	let mut v4: u64;
	let mut v5: u32;
	let mut v6: u32;
	let mut v7: u32;
	let mut v8: u64;
	let mut v9: R<16>;
	let mut v11: R<8>;
	let mut v12: R<16>;
	let mut v13: R<16>;
	let mut v14: R<16>;
	let mut v15: R<16>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v21: u64;
	let mut v22: R<8>;
	let mut v23: R<8>;
	let mut v24: R<8>;
	let mut v25: R<8>;
	let mut v26: bool;
	let mut v28: R<16>;
	let mut v32: R<16>;
	let mut v30: R<16>;
	let mut v33: R<16>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: R<8>;
	let mut v37: bool;
	let mut v39: R<16>;
	let mut v40: R<8>;
	let mut v41: R<8>;
	let mut v42: R<8>;
	let mut v43: R<8>;
	let mut v44: R<8>;
	let mut v45: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: R<16>;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	'b3: {
		v0 = 0u64;
		v1 = 1u64;
		v2 = k;
		v3 = r64(core::array::from_fn(|j| fa0.wrapping_add(j as u64 * 152)));
		v4 = 16u64;
		v5 = 0u32;
		v6 = 1u32;
		v7 = 4u32;
		v8 = 4u64;
		v9 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (fa0).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v2); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v11 = a1;
		v12 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v13 = add64(v9, splat64(v4 as u64));
		v14 = r64(core::array::from_fn(|j| cx.fp as u64 + 8 + j as u64 * 152));
		v15 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v16 = (((cx.fp as u64 + 8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v17 = (((cx.fp as u64 + 0).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v18 = eq64(v12, splat64(v17 as u64));
		v19 = v18;
		v20 = bic_r(v2, v19);
		v21 = (l64(v13)[first(&v2)] as u64);
		v22 = eq64(v13, splat64(v21 as u64));
		v23 = v22;
		v24 = bic_r(v2, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v28 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v12, (cx.fp as u64 + 0).wrapping_add(16u64), v16, v5, v11);
			v32 = v28;
			break 'b3;
		} else {
			v30 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v17, v21, v16, v5, v11);
			v32 = v30;
			break 'b3;
		}
	}
	'b6: {
		v33 = and_r(v32, splat64(v1 as u64));
		v34 = ne64(v33, splat64(v0 as u64));
		v35 = v34;
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			v39 = shr64(v32, (v1 as u32) % 64);
			v40 = lo::<8, 16>(v39);
			v41 = clt_r(v40, splat(v6 as u32));
			v42 = v41;
			v43 = bic_r(v36, v42);
			v44 = bsl_r(v43, v40, splat(v6 as u32));
			v45 = bsl_r(v36, v44, splat(v6 as u32));
			v48 = v45;
			break 'b6;
		} else {
			v48 = splat(v6 as u32);
			break 'b6;
		}
	}
	v49 = add_r(v11, v48);
	v50 = add_r(v11, splat(v6 as u32));
	v51 = clt_r(v49, v50);
	v52 = v51;
	v53 = bic_r(v2, v52);
	v54 = bsl_r(v53, v49, v50);
	v55 = v7.checked_div(v7).unwrap_or(0);
	v56 = (v55 as u64);
	v57 = v56.wrapping_mul(v8);
	v58 = add64(v13, splat64(v57 as u64));
	v59 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v57 as u64))) as *const u8, iota(0), 152);
	v60 = clt_r(v54, v59);
	v61 = v60;
	v62 = bic_r(v2, v61);
	v63 = bsl_r(v62, v59, v54);
	v64 = clt_r(v63, v50);
	v65 = v64;
	v66 = bic_r(v2, v65);
	v67 = bsl_r(v66, v63, v50);
	return v67;
}

/// `tape_first_child`, called.
#[inline(never)]
unsafe fn b7_tape_first_child(cx: Cx, k: R<8>, fa0: u64, a1: R<8>) -> R<8> {
	let mut v0: u64;
	let mut v1: u64;
	let mut v2: R<8>;
	let mut v3: R<16>;
	let mut v4: u64;
	let mut v5: u32;
	let mut v6: u32;
	let mut v7: u32;
	let mut v8: R<16>;
	let mut v10: R<8>;
	let mut v11: R<16>;
	let mut v12: R<16>;
	let mut v13: R<16>;
	let mut v14: R<16>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: R<8>;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: u64;
	let mut v21: R<8>;
	let mut v22: R<8>;
	let mut v23: R<8>;
	let mut v24: R<8>;
	let mut v25: bool;
	let mut v27: R<16>;
	let mut v31: R<16>;
	let mut v29: R<16>;
	let mut v32: R<16>;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: bool;
	let mut v38: R<16>;
	let mut v39: R<8>;
	let mut v40: R<8>;
	let mut v41: R<8>;
	let mut v42: R<8>;
	let mut v43: R<8>;
	let mut v44: R<8>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	'b3: {
		v0 = 0u64;
		v1 = 1u64;
		v2 = k;
		v3 = r64(core::array::from_fn(|j| fa0.wrapping_add(j as u64 * 152)));
		v4 = 16u64;
		v5 = 0u32;
		v6 = 1u32;
		v7 = 4294967295u32;
		v8 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (fa0).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v2); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v10 = a1;
		v11 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v12 = add64(v8, splat64(v4 as u64));
		v13 = r64(core::array::from_fn(|j| cx.fp as u64 + 8 + j as u64 * 152));
		v14 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v15 = (((cx.fp as u64 + 8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v16 = (((cx.fp as u64 + 0).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v17 = eq64(v11, splat64(v16 as u64));
		v18 = v17;
		v19 = bic_r(v2, v18);
		v20 = (l64(v12)[first(&v2)] as u64);
		v21 = eq64(v12, splat64(v20 as u64));
		v22 = v21;
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v11, (cx.fp as u64 + 0).wrapping_add(16u64), v15, v5, v10);
			v31 = v27;
			break 'b3;
		} else {
			v29 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v16, v20, v15, v5, v10);
			v31 = v29;
			break 'b3;
		}
	}
	'b6: {
		v32 = and_r(v31, splat64(v1 as u64));
		v33 = ne64(v32, splat64(v0 as u64));
		v34 = v33;
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			v38 = shr64(v31, (v1 as u32) % 64);
			v39 = lo::<8, 16>(v38);
			v40 = clt_r(v39, splat(v6 as u32));
			v41 = v40;
			v42 = bic_r(v35, v41);
			v43 = bsl_r(v42, v39, splat(v6 as u32));
			v44 = bsl_r(v35, v43, splat(v6 as u32));
			v47 = v44;
			break 'b6;
		} else {
			v47 = splat(v6 as u32);
			break 'b6;
		}
	}
	v48 = cgt_r(v47, splat(v6 as u32));
	v49 = v48;
	v50 = bic_r(v2, v49);
	v51 = add_r(v10, splat(v6 as u32));
	v52 = bsl_r(v50, splat(v7 as u32), v51);
	return v52;
}

/// `tape_size`, called.
#[inline(never)]
unsafe fn b8_tape_size(cx: Cx, k: R<8>, fa0: u64, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v1: R<16>;
	let mut v2: u64;
	let mut v3: R<16>;
	let mut v5: R<8>;
	let mut v6: R<16>;
	let mut v7: R<16>;
	let mut v8: R<16>;
	let mut v9: R<16>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: R<8>;
	let mut v13: R<8>;
	let mut v14: R<8>;
	let mut v15: u64;
	let mut v16: R<8>;
	let mut v17: R<8>;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: bool;
	let mut v22: R<8>;
	let mut v26: R<8>;
	let mut v24: R<8>;
	'b3: {
		v0 = k;
		v1 = r64(core::array::from_fn(|j| fa0.wrapping_add(j as u64 * 152)));
		v2 = 16u64;
		v3 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (fa0).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v0); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v5 = a1;
		v6 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v7 = add64(v3, splat64(v2 as u64));
		v8 = r64(core::array::from_fn(|j| cx.fp as u64 + 8 + j as u64 * 152));
		v9 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v10 = (((cx.fp as u64 + 8).wrapping_add(first(&v0) as u64 * 152)) as *const u64).read_unaligned();
		v11 = (((cx.fp as u64 + 0).wrapping_add(first(&v0) as u64 * 152)) as *const u64).read_unaligned();
		v12 = eq64(v6, splat64(v11 as u64));
		v13 = v12;
		v14 = bic_r(v0, v13);
		v15 = (l64(v7)[first(&v0)] as u64);
		v16 = eq64(v7, splat64(v15 as u64));
		v17 = v16;
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = b11_clif_tape_size(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v6, (cx.fp as u64 + 0).wrapping_add(16u64), v10, v5);
			v26 = v22;
			break 'b3;
		} else {
			v24 = b23_clif_tape_size(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v11, v15, v10, v5);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `tape_number`, called.
#[inline(never)]
unsafe fn b9_tape_number(cx: Cx, k: R<8>, fa0: u64, a1: R<8>) -> R<8> {
	let mut v0: u64;
	let mut v1: u32;
	let mut v2: u32;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v8: bool;
	let mut v9: bool;
	let mut v10: u32;
	let mut v11: R<8>;
	let mut v12: R<16>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v32: R<16>;
	let mut v34: R<8>;
	let mut v35: R<16>;
	let mut v36: R<16>;
	let mut v37: R<8>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<16>;
	let mut v42: R<8>;
	let mut v43: R<8>;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: R<16>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: R<16>;
	let mut v52: R<16>;
	let mut v53: R<16>;
	let mut v54: R<16>;
	let mut v55: R<16>;
	let mut v56: R<16>;
	let mut v57: R<16>;
	let mut v58: R<8>;
	let mut v59: R<16>;
	let mut v60: R<16>;
	let mut v61: R<8>;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: R<16>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: bool;
	let mut v73: R<8>;
	let mut v74: bool;
	let mut v77: R<8>;
	let mut v86: R<8>;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: R<16>;
	let mut v84: R<8>;
	let mut v95: R<8>;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: R<16>;
	let mut v93: R<8>;
	let mut v96: R<8>;
	let mut v97: R<16>;
	let mut v98: R<16>;
	let mut v99: R<16>;
	let mut v110: R<16>;
	let mut v111: R<16>;
	let mut v112: R<8>;
	let mut v113: R<16>;
	let mut v101: R<16>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: R<16>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<16>;
	let mut v108: R<16>;
	let mut v120: R<16>;
	let mut v121: R<16>;
	let mut v122: R<8>;
	let mut v123: R<16>;
	let mut v116: R<16>;
	let mut v117: R<16>;
	let mut v118: R<8>;
	let mut v133: R<8>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: R<16>;
	let mut v131: R<8>;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v136: R<8>;
	let mut v137: R<8>;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v143: R<8>;
	let mut v144: R<8>;
	let mut v145: R<8>;
	let mut v146: bool;
	let mut v148: R<8>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: R<8>;
	let mut v155: R<16>;
	let mut v156: R<16>;
	let mut v157: R<16>;
	let mut v160: R<8>;
	let mut v171: R<16>;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: R<16>;
	let mut v168: R<16>;
	let mut v169: R<16>;
	let mut v178: R<16>;
	let mut v179: R<16>;
	let mut v180: R<8>;
	let mut v181: R<16>;
	let mut v172: R<16>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v184: R<16>;
	let mut v197: R<16>;
	let mut v198: R<16>;
	let mut v199: R<8>;
	let mut v200: R<16>;
	let mut v185: R<16>;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: u64;
	let mut v191: R<16>;
	let mut v192: R<16>;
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
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: bool;
	let mut v215: R<8>;
	let mut v223: R<8>;
	let mut v224: R<8>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<16>;
	let mut v232: R<16>;
	let mut v233: R<16>;
	let mut v234: R<16>;
	let mut v235: R<16>;
	let mut v236: R<16>;
	let mut v237: R<16>;
	let mut v238: R<16>;
	let mut v239: u64;
	let mut v240: R<16>;
	let mut v241: R<16>;
	let mut v242: u64;
	let mut v243: R<16>;
	let mut v244: R<16>;
	let mut v245: R<16>;
	let mut v246: R<16>;
	let mut v247: R<16>;
	let mut v248: R<16>;
	let mut v249: R<16>;
	let mut v250: R<16>;
	let mut v251: R<16>;
	let mut v252: R<16>;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<16>;
	let mut v259: R<8>;
	let mut v260: R<16>;
	let mut v261: R<16>;
	let mut v262: R<16>;
	let mut v263: R<16>;
	let mut v264: R<16>;
	let mut v265: R<16>;
	let mut v266: R<16>;
	let mut v267: R<16>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v274: R<8>;
	let mut v275: R<8>;
	let mut v285: R<8>;
	let mut v279: u32;
	let mut v280: u64;
	let mut v281: u64;
	let mut v282: R<16>;
	let mut v283: R<8>;
	let mut v286: R<8>;
	let mut v287: R<8>;
	let mut v288: R<8>;
	let mut v289: R<8>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v295: R<16>;
	let mut v296: R<16>;
	let mut v298: R<16>;
	let mut v328: R<16>;
	let mut v329: R<16>;
	let mut v330: R<8>;
	let mut v331: R<16>;
	let mut v299: R<16>;
	let mut v300: R<8>;
	let mut v301: R<8>;
	let mut v302: R<8>;
	let mut v303: R<8>;
	let mut v304: R<8>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v307: R<8>;
	let mut v308: R<16>;
	let mut v309: R<16>;
	let mut v310: R<16>;
	let mut v311: R<16>;
	let mut v312: R<16>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v316: u64;
	let mut v317: R<8>;
	let mut v318: R<16>;
	let mut v319: R<16>;
	let mut v320: R<16>;
	let mut v321: R<16>;
	let mut v322: R<16>;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v341: R<8>;
	let mut v335: u32;
	let mut v336: u64;
	let mut v337: u64;
	let mut v338: R<16>;
	let mut v339: R<8>;
	let mut v342: R<8>;
	let mut v343: R<8>;
	let mut v344: R<8>;
	let mut v345: R<8>;
	'b5: {
		v0 = 65535u64;
		v1 = 3u32;
		v2 = 255u32;
		v3 = 32u64;
		v4 = 255u64;
		v5 = 1u64;
		v6 = 0u64;
		v7 = 1023u32;
		v8 = false;
		v9 = true;
		v10 = 10u32;
		v11 = k;
		v12 = r64(core::array::from_fn(|j| fa0.wrapping_add(j as u64 * 152)));
		v13 = 16u64;
		v14 = 0u32;
		v15 = 40u32;
		v16 = 16u32;
		v17 = 0u32;
		v18 = 4u32;
		v19 = 4u64;
		v20 = 20u32;
		v21 = 1u32;
		v22 = 8u32;
		v23 = 0u64;
		v24 = 2u32;
		v25 = 76u32;
		v26 = 44u32;
		v27 = 60u32;
		v28 = 9259542123273814144u64;
		v29 = 72340172838076673u64;
		v30 = 15u32;
		v31 = 80u32;
		v32 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (fa0).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v11); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v34 = a1;
		v35 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v36 = add64(v32, splat64(v13 as u64));
		v37 = R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-(((v10 as u32) % 32) as i32)))));
		v38 = v15.checked_div(v18).unwrap_or(0);
		v39 = (v38 as u64);
		v40 = v39.wrapping_mul(v19);
		v41 = add64(v36, splat64(v40 as u64));
		v42 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v40 as u64))) as *const u8, iota(0), 152);
		v43 = mul_r(v37, v42);
		v44 = v20.checked_div(v18).unwrap_or(0);
		v45 = (v44 as u64);
		v46 = v45.wrapping_mul(v19);
		v47 = add64(v36, splat64(v46 as u64));
		v48 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v46 as u64))) as *const u8, iota(0), 152);
		v49 = add_r(v43, v48);
		v50 = and_r(v34, splat(v7 as u32));
		v51 = cat_w(v49, R([vdupq_n_u32(0); 8]));
		v52 = cat_w(v50, R([vdupq_n_u32(0); 8]));
		v53 = add64(v51, v52);
		v54 = v53;
		v55 = v54;
		v56 = v55;
		v57 = add64(v35, v56);
		v58 = lda_u8(v57, v11);
		v59 = cat_w(v58, R([vdupq_n_u32(0); 8]));
		v60 = and_r(v59, splat64(v4 as u64));
		v61 = lo::<8, 16>(v60);
		v62 = v25.checked_div(v18).unwrap_or(0);
		v63 = (v62 as u64);
		v64 = v63.wrapping_mul(v19);
		v65 = add64(v36, splat64(v64 as u64));
		v66 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v64 as u64))) as *const u8, iota(0), 152);
		v67 = clt_r(v61, v66);
		v68 = v67;
		v69 = and_r(v11, v68);
		v70 = bic_r(v11, v69);
		v71 = any(&v70);
		if v71 {
			'b6: {
				v73 = bsl_r(v70, splat(if v8 { u32::MAX } else { 0 }), splat(if v9 { u32::MAX } else { 0 }));
				v74 = v8;
				if v74 {
					v86 = splat(v16 as u32);
					break 'b6;
				} else {
					v80 = v26.checked_div(v18).unwrap_or(0);
					v81 = (v80 as u64);
					v82 = v81.wrapping_mul(v19);
					v83 = add64(v36, splat64(v82 as u64));
					v84 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v82 as u64))) as *const u8, iota(0), 152);
					v86 = v84;
					break 'b6;
				}
			}
			'b9: {
				if v74 {
					v95 = splat(v16 as u32);
					break 'b9;
				} else {
					v89 = v27.checked_div(v18).unwrap_or(0);
					v90 = (v89 as u64);
					v91 = v90.wrapping_mul(v19);
					v92 = add64(v36, splat64(v91 as u64));
					v93 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v91 as u64))) as *const u8, iota(0), 152);
					v95 = v93;
					break 'b9;
				}
			}
			'b12: {
				v96 = mul_r(v37, splat(v18 as u32));
				v97 = cat_w(v95, R([vdupq_n_u32(0); 8]));
				v98 = cat_w(v96, R([vdupq_n_u32(0); 8]));
				v99 = add64(v97, v98);
				if v71 {
					v110 = v99;
					v111 = add64(v35, v110);
					v112 = lda_u32(v111, v70);
					v113 = cat_w(v112, R([vdupq_n_u32(0); 8]));
					v101 = v113;
					break 'b12;
				} else {
					v101 = splat64(v23 as u64);
					break 'b12;
				}
			}
			'b15: {
				v102 = v5.wrapping_shl(v3 as u32);
				v103 = v102.wrapping_sub(v5);
				v104 = and_r(v101, splat64(v103 as u64));
				v105 = lo::<8, 16>(v104);
				v106 = add_r(v96, splat(v18 as u32));
				v107 = cat_w(v106, R([vdupq_n_u32(0); 8]));
				v108 = add64(v97, v107);
				if v71 {
					v120 = v108;
					v121 = add64(v35, v120);
					v122 = lda_u32(v121, v70);
					v123 = cat_w(v122, R([vdupq_n_u32(0); 8]));
					v116 = v123;
					break 'b15;
				} else {
					v116 = splat64(v23 as u64);
					break 'b15;
				}
			}
			'b18: {
				v117 = and_r(v116, splat64(v103 as u64));
				v118 = lo::<8, 16>(v117);
				if v74 {
					v133 = splat(v16 as u32);
					break 'b18;
				} else {
					v127 = v18.checked_div(v18).unwrap_or(0);
					v128 = (v127 as u64);
					v129 = v128.wrapping_mul(v19);
					v130 = add64(v36, splat64(v129 as u64));
					v131 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v129 as u64))) as *const u8, iota(0), 152);
					v133 = v131;
					break 'b18;
				}
			}
			'b23: {
				v134 = add_r(v133, splat(v2 as u32));
				v135 = R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((v22 as u32) % 32) as i32)))));
				v136 = sub_r(v135, v96);
				v137 = clt_r(splat(v18 as u32), v136);
				v138 = v137;
				v139 = bic_r(v70, v138);
				v140 = bsl_r(v139, v136, splat(v18 as u32));
				v141 = R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-(((v22 as u32) % 32) as i32)))));
				v142 = and_r(v141, splat(v1 as u32));
				v143 = ceq_r(v142, splat(v14 as u32));
				v144 = v143;
				v145 = bic_r(v70, v144);
				v146 = any(&v145);
				if v146 {
					'b26: {
						v148 = sub_r(v142, splat(v21 as u32));
						v149 = mul_r(splat(v24 as u32), v148);
						v150 = add_r(v105, v149);
						v151 = clt_r(v150, v118);
						v152 = v151;
						v153 = bic_r(v145, v152);
						v154 = bsl_r(v153, v118, v150);
						v155 = cat_w(v86, R([vdupq_n_u32(0); 8]));
						v156 = cat_w(v154, R([vdupq_n_u32(0); 8]));
						v157 = add64(v155, v156);
						if v146 {
							if v146 {
								v178 = v157;
								v179 = add64(v35, v178);
								v180 = lda_u16(v179, v145);
								v181 = cat_w(v180, R([vdupq_n_u32(0); 8]));
								v171 = v181;
								break 'b26;
							} else {
								v171 = splat64(v23 as u64);
								break 'b26;
							}
						} else {
							v171 = splat64(v23 as u64);
							break 'b26;
						}
					}
					v172 = and_r(v171, splat64(v0 as u64));
					v173 = lo::<8, 16>(v172);
					v174 = bsl_r(v145, v173, splat(v14 as u32));
					v160 = v174;
					break 'b23;
				} else {
					v160 = splat(v14 as u32);
					break 'b23;
				}
			}
			'b31: {
				v161 = mul_r(splat(v24 as u32), v142);
				v162 = add_r(v105, v161);
				v163 = clt_r(v162, v118);
				v164 = v163;
				v165 = bic_r(v70, v164);
				v166 = bsl_r(v165, v118, v162);
				v167 = cat_w(v86, R([vdupq_n_u32(0); 8]));
				v168 = cat_w(v166, R([vdupq_n_u32(0); 8]));
				v169 = add64(v167, v168);
				if v71 {
					if v71 {
						v197 = v169;
						v198 = add64(v35, v197);
						v199 = lda_u16(v198, v70);
						v200 = cat_w(v199, R([vdupq_n_u32(0); 8]));
						v184 = v200;
						break 'b31;
					} else {
						v184 = splat64(v23 as u64);
						break 'b31;
					}
				} else {
					v184 = splat64(v23 as u64);
					break 'b31;
				}
			}
			v185 = and_r(v184, splat64(v0 as u64));
			v186 = lo::<8, 16>(v185);
			v187 = mul_r(splat(v24 as u32), v140);
			v188 = add_r(v105, v187);
			v189 = and_r(v34, splat(v2 as u32));
			v190 = (v28 as u64);
			v191 = cat_w(v189, R([vdupq_n_u32(0); 8]));
			v192 = mul64(v191, splat64(v29 as u64));
			v193 = v192;
			(v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (v70, v160, splat(v17 as u32), splat(v17 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v17 as u32), v160);
			'l32: loop {
				'b37: {
					v213 = any(&v203);
					if v213 {
						v217 = clt_r(v204, v186);
						v218 = v217;
						v219 = and_r(v203, v218);
						v220 = any(&v219);
						if v220 {
							v223 = add_r(v188, v204);
							v224 = clt_r(v223, v118);
							v225 = v224;
							v226 = and_r(v219, v225);
							v227 = bic_r(v219, v225);
							v228 = bsl_r(v226, v223, v205);
							v229 = bsl_r(v227, v118, v228);
							v230 = bsl_r(v219, v229, v206);
							v231 = cat_w(v230, R([vdupq_n_u32(0); 8]));
							v232 = add64(v167, v231);
							v233 = v232;
							v234 = add64(v35, v233);
							v235 = lda_u64(v234, v219);
							v236 = bsl_w(v219, v235, v207);
							v237 = bsl_w(v219, v236, v208);
							v238 = bsl_w(v219, v237, v209);
							v239 = (v190 as u64);
							v240 = orr_r(v238, splat64(v239 as u64));
							v241 = v193;
							v242 = (!v239);
							v243 = and_r(v241, splat64(v242 as u64));
							v244 = sub64(v240, v243);
							v245 = mvn_r(v238);
							v246 = and_r(v245, v241);
							v247 = eor_r(v238, v241);
							v248 = mvn_r(v247);
							v249 = mvn_r(v244);
							v250 = and_r(v248, v249);
							v251 = orr_r(v246, v250);
							v252 = and_r(splat64(v239 as u64), v251);
							v253 = sub_r(v186, v204);
							v254 = cge_r(v253, splat(v22 as u32));
							v255 = v254;
							v256 = and_r(v219, v255);
							v257 = bic_r(v219, v255);
							v258 = bsl_w(v256, v252, v210);
							v259 = mul_r(splat(v22 as u32), v253);
							v260 = cat_w(v259, R([vdupq_n_u32(0); 8]));
							v261 = shlv64(splat64(v5 as u64), and_r(lo::<8, 16>(v260), splat(63)));
							v262 = sub64(v261, splat64(v5 as u64));
							v263 = and_r(v252, v262);
							v264 = bsl_w(v257, v263, v258);
							v265 = v264;
							v266 = v265;
							v267 = { let w0 = l64(v266); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v268 = lo::<8, 16>(v267);
							v269 = bsl_r(v219, v268, v211);
							v270 = add_r(v212, v269);
							v271 = bsl_r(v219, v270, v212);
							if v220 {
								v274 = add_r(v204, splat(v22 as u32));
								v275 = bsl_r(v219, v274, v204);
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
						v285 = splat(v16 as u32);
						break 'b42;
					} else {
						v279 = v16.checked_div(v18).unwrap_or(0);
						v280 = (v279 as u64);
						v281 = v280.wrapping_mul(v19);
						v282 = add64(v36, splat64(v281 as u64));
						v283 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v281 as u64))) as *const u8, iota(0), 152);
						v285 = v283;
						break 'b42;
					}
				}
				'b47: {
					v286 = R(core::array::from_fn(|r| vshlq_u32(v285.0[r], vdupq_n_s32(-(((v16 as u32) % 32) as i32)))));
					v287 = and_r(v286, splat(v30 as u32));
					v288 = sub_r(v140, splat(v21 as u32));
					v289 = mul_r(splat(v24 as u32), v288);
					v290 = add_r(v105, v289);
					v291 = clt_r(v290, v118);
					v292 = v291;
					v293 = bic_r(v70, v292);
					v294 = bsl_r(v293, v118, v290);
					v295 = cat_w(v294, R([vdupq_n_u32(0); 8]));
					v296 = add64(v167, v295);
					if v71 {
						if v71 {
							v328 = v296;
							v329 = add64(v35, v328);
							v330 = lda_u16(v329, v70);
							v331 = cat_w(v330, R([vdupq_n_u32(0); 8]));
							v298 = v331;
							break 'b47;
						} else {
							v298 = splat64(v23 as u64);
							break 'b47;
						}
					} else {
						v298 = splat64(v23 as u64);
						break 'b47;
					}
				}
				'b50: {
					v299 = and_r(v298, splat64(v0 as u64));
					v300 = lo::<8, 16>(v299);
					v301 = add_r(v188, v300);
					v302 = mul_r(v215, v287);
					v303 = add_r(v301, v302);
					v304 = clt_r(v303, v118);
					v305 = v304;
					v306 = bic_r(v70, v305);
					v307 = bsl_r(v306, v118, v303);
					v308 = cat_w(v307, R([vdupq_n_u32(0); 8]));
					v309 = add64(v167, v308);
					v310 = v309;
					v311 = add64(v35, v310);
					v312 = lda_u64(v311, v70);
					v313 = cge_r(v287, splat(v22 as u32));
					v314 = v313;
					v315 = bic_r(v70, v314);
					v316 = (!v6);
					v317 = mul_r(v287, splat(v22 as u32));
					v318 = cat_w(v317, R([vdupq_n_u32(0); 8]));
					v319 = shlv64(splat64(v5 as u64), and_r(lo::<8, 16>(v318), splat(63)));
					v320 = sub64(v319, splat64(v5 as u64));
					v321 = bsl_w(v315, v320, splat64(v316 as u64));
					v322 = and_r(v312, v321);
					v323 = lo::<8, 16>(v322);
					v324 = sub_r(v61, v66);
					if v74 {
						v341 = splat(v16 as u32);
						break 'b50;
					} else {
						v335 = v31.checked_div(v18).unwrap_or(0);
						v336 = (v335 as u64);
						v337 = v336.wrapping_mul(v19);
						v338 = add64(v36, splat64(v337 as u64));
						v339 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v337 as u64))) as *const u8, iota(0), 152);
						v341 = v339;
						break 'b50;
					}
				}
				v342 = mul_r(v324, v341);
				v343 = add_r(v66, v342);
				v344 = add_r(v343, v323);
				v345 = bsl_r(v70, v344, v61);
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
unsafe fn b10_tape_parent(cx: Cx, k: R<8>, fa0: u64, a1: R<8>) -> R<8> {
	let mut v0: u64;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: R<8>;
	let mut v5: R<16>;
	let mut v6: u64;
	let mut v7: u32;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: R<16>;
	let mut v13: R<8>;
	let mut v14: R<16>;
	let mut v15: R<16>;
	let mut v16: R<16>;
	let mut v17: R<16>;
	let mut v18: u64;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v21: R<8>;
	let mut v22: u64;
	let mut v23: R<8>;
	let mut v24: bool;
	let mut v26: R<8>;
	let mut v27: u64;
	let mut v28: R<8>;
	let mut v29: R<8>;
	let mut v30: R<8>;
	let mut v31: u64;
	let mut v32: R<8>;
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
	let mut v44: R<16>;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v48: R<16>;
	let mut v49: R<16>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: bool;
	let mut v95: u64;
	let mut v96: R<16>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: bool;
	let mut v54: R<16>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: R<8>;
	let mut v58: R<8>;
	let mut v59: R<8>;
	let mut v60: R<16>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: bool;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<16>;
	let mut v108: R<8>;
	let mut v109: bool;
	let mut v93: R<8>;
	let mut v66: R<8>;
	let mut v67: R<16>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: R<16>;
	let mut v72: R<16>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: R<16>;
	let mut v79: R<8>;
	let mut v80: R<8>;
	let mut v81: u64;
	let mut v82: R<16>;
	let mut v83: R<16>;
	let mut v112: R<8>;
	let mut v113: u64;
	let mut v114: R<8>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v117: u64;
	let mut v118: R<8>;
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
	let mut v138: R<16>;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: R<16>;
	let mut v143: R<16>;
	let mut v144: R<8>;
	let mut v145: R<8>;
	let mut v146: bool;
	let mut v148: R<16>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: R<16>;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: bool;
	let mut v160: R<8>;
	let mut v161: R<16>;
	let mut v162: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: R<16>;
	let mut v166: R<16>;
	let mut v167: R<8>;
	let mut v168: R<8>;
	let mut v169: R<8>;
	let mut v170: R<8>;
	let mut v171: R<8>;
	let mut v172: R<16>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v175: R<16>;
	let mut v176: R<16>;
	'b5: {
		v0 = 32u64;
		v1 = 2u64;
		v2 = 0u64;
		v3 = 1u64;
		v4 = k;
		v5 = r64(core::array::from_fn(|j| fa0.wrapping_add(j as u64 * 152)));
		v6 = 16u64;
		v7 = 0u32;
		v8 = 4294967295u32;
		v9 = 0u64;
		v10 = 1u32;
		v11 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (fa0).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v4); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v13 = a1;
		v14 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v15 = add64(v11, splat64(v6 as u64));
		v16 = r64(core::array::from_fn(|j| cx.fp as u64 + 8 + j as u64 * 152));
		v17 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v18 = (((cx.fp as u64 + 8).wrapping_add(first(&v4) as u64 * 152)) as *const u64).read_unaligned();
		v19 = ceq_r(v13, splat(v7 as u32));
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = (v8 as u64);
		v23 = bic_r(v4, v21);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = sub_r(v13, splat(v10 as u32));
				v27 = (((cx.fp as u64 + 0).wrapping_add(first(&v23) as u64 * 152)) as *const u64).read_unaligned();
				v28 = eq64(v14, splat64(v27 as u64));
				v29 = v28;
				v30 = bic_r(v23, v29);
				v31 = (l64(v15)[first(&v23)] as u64);
				v32 = eq64(v15, splat64(v31 as u64));
				v33 = v32;
				v34 = bic_r(v23, v33);
				v35 = orr_r(v30, v34);
				v36 = any(&v35);
				if v36 {
					v39 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, v14, (cx.fp as u64 + 0).wrapping_add(16u64), v18, v7, v26);
					v43 = v39;
					break 'b6;
				} else {
					v41 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, v27, v31, v18, v7, v26);
					v43 = v41;
					break 'b6;
				}
			}
			v44 = and_r(v43, splat64(v3 as u64));
			v45 = eq64(v44, splat64(v2 as u64));
			v46 = v45;
			v47 = and_r(v23, v46);
			v48 = cat_w(v26, R([vdupq_n_u32(0); 8]));
			v49 = bsl_w(v47, v48, splat64(v22 as u64));
			v50 = orr_r(v21, v47);
			v51 = bic_r(v23, v50);
			v52 = any(&v51);
			if v52 {
				v54 = shr64(v43, (v1 as u32) % 64);
				v55 = lo::<8, 16>(v54);
				v56 = sub_r(v55, splat(v10 as u32));
				v57 = cge_r(v56, v13);
				v58 = v57;
				v59 = and_r(v51, v58);
				v60 = bsl_w(v59, splat64(v22 as u64), v49);
				v61 = orr_r(v50, v59);
				v62 = bic_r(v51, v61);
				v63 = any(&v62);
				if v63 {
					v66 = sub_r(v13, v55);
					v67 = and_r(v43, splat64(v1 as u64));
					v68 = ne64(v67, splat64(v2 as u64));
					v69 = v68;
					v70 = and_r(v62, v69);
					v71 = cat_w(v66, R([vdupq_n_u32(0); 8]));
					v72 = bsl_w(v70, v71, v60);
					v73 = orr_r(v61, v70);
					v74 = bic_r(v62, v73);
					v75 = ceq_r(v66, splat(v7 as u32));
					v76 = v75;
					v77 = and_r(v74, v76);
					v78 = bsl_w(v77, splat64(v22 as u64), v72);
					v79 = orr_r(v73, v77);
					v80 = bic_r(v74, v79);
					v81 = v3.wrapping_shl(v0 as u32);
					v82 = orr_r(splat64(v81 as u64), v71);
					v83 = bsl_w(v80, v82, v78);
					(v86, v87, v88, v89, v90) = (v4, v83, splat64(v9 as u64), splat64(v9 as u64), splat64(v9 as u64));
					break 'b5;
				} else {
					(v86, v87, v88, v89, v90) = (v4, v60, splat64(v9 as u64), splat64(v9 as u64), splat64(v9 as u64));
					break 'b5;
				}
			} else {
				(v86, v87, v88, v89, v90) = (v4, v49, splat64(v9 as u64), splat64(v9 as u64), splat64(v9 as u64));
				break 'b5;
			}
		} else {
			(v86, v87, v88, v89, v90) = (v4, splat64(v22 as u64), splat64(v9 as u64), splat64(v9 as u64), splat64(v9 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b13: {
			v91 = any(&v86);
			if v91 {
				v95 = v3.wrapping_shl(v0 as u32);
				v96 = and_r(v87, splat64(v95 as u64));
				v97 = ne64(v96, splat64(v2 as u64));
				v98 = v97;
				v99 = and_r(v86, v98);
				v100 = any(&v99);
				if v100 {
					'b20: {
						v103 = lo::<8, 16>(v87);
						v104 = ceq_r(v103, splat(v7 as u32));
						v105 = v104;
						v106 = and_r(v99, v105);
						v107 = bsl_w(v106, splat64(v22 as u64), v88);
						v108 = bic_r(v99, v106);
						v109 = any(&v108);
						if v109 {
							'b21: {
								v112 = sub_r(v103, splat(v10 as u32));
								v113 = (((cx.fp as u64 + 0).wrapping_add(first(&v108) as u64 * 152)) as *const u64).read_unaligned();
								v114 = eq64(v14, splat64(v113 as u64));
								v115 = v114;
								v116 = bic_r(v108, v115);
								v117 = (l64(v15)[first(&v108)] as u64);
								v118 = eq64(v15, splat64(v117 as u64));
								v119 = v118;
								v120 = bic_r(v108, v119);
								v121 = orr_r(v116, v120);
								v122 = any(&v121);
								if v122 {
									v130 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v108, v14, (cx.fp as u64 + 0).wrapping_add(16u64), v18, v7, v112);
									v131 = bsl_w(v108, v130, v89);
									v136 = v131;
									break 'b21;
								} else {
									v133 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v108, v113, v117, v18, v7, v112);
									v134 = bsl_w(v108, v133, v89);
									v136 = v134;
									break 'b21;
								}
							}
							v137 = bsl_w(v108, v136, v90);
							v138 = and_r(v137, splat64(v3 as u64));
							v139 = eq64(v138, splat64(v2 as u64));
							v140 = v139;
							v141 = and_r(v108, v140);
							v142 = cat_w(v112, R([vdupq_n_u32(0); 8]));
							v143 = bsl_w(v141, v142, v107);
							v144 = orr_r(v106, v141);
							v145 = bic_r(v108, v144);
							v146 = any(&v145);
							if v146 {
								v148 = shr64(v137, (v1 as u32) % 64);
								v149 = lo::<8, 16>(v148);
								v150 = sub_r(v149, splat(v10 as u32));
								v151 = cge_r(v150, v103);
								v152 = v151;
								v153 = and_r(v145, v152);
								v154 = bsl_w(v153, splat64(v22 as u64), v143);
								v155 = orr_r(v144, v153);
								v156 = bic_r(v145, v155);
								v157 = any(&v156);
								if v157 {
									v160 = sub_r(v103, v149);
									v161 = and_r(v137, splat64(v1 as u64));
									v162 = ne64(v161, splat64(v2 as u64));
									v163 = v162;
									v164 = and_r(v156, v163);
									v165 = cat_w(v160, R([vdupq_n_u32(0); 8]));
									v166 = bsl_w(v164, v165, v154);
									v167 = orr_r(v155, v164);
									v168 = bic_r(v156, v167);
									v169 = ceq_r(v160, splat(v7 as u32));
									v170 = v169;
									v171 = and_r(v168, v170);
									v172 = bsl_w(v171, splat64(v22 as u64), v166);
									v173 = orr_r(v167, v171);
									v174 = bic_r(v168, v173);
									v175 = orr_r(splat64(v95 as u64), v165);
									v176 = bsl_w(v174, v175, v172);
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
		v93 = lo::<8, 16>(v87);
		return v93;
	}
}

/// `clif_tape_size`, called.
#[inline(never)]
unsafe fn b11_clif_tape_size(cx: Cx, k: R<8>, a0: R<16>, fa1: u64, a2: u64, a3: R<8>) -> R<8> {
	let mut v0: u64;
	let mut v1: u64;
	let mut v2: R<8>;
	let mut v3: R<16>;
	let mut v4: R<16>;
	let mut v5: u64;
	let mut v6: R<8>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: R<8>;
	let mut v11: R<8>;
	let mut v12: R<8>;
	let mut v13: u64;
	let mut v14: R<8>;
	let mut v15: R<8>;
	let mut v16: R<8>;
	let mut v17: R<8>;
	let mut v18: bool;
	let mut v20: R<16>;
	let mut v24: R<16>;
	let mut v22: R<16>;
	let mut v25: R<16>;
	let mut v26: R<8>;
	let mut v27: R<8>;
	let mut v28: R<8>;
	let mut v29: bool;
	let mut v31: R<16>;
	let mut v32: R<8>;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: R<8>;
	let mut v37: R<8>;
	let mut v40: R<8>;
	'b3: {
		v0 = 0u64;
		v1 = 1u64;
		v2 = k;
		v3 = a0;
		v4 = r64(core::array::from_fn(|j| fa1.wrapping_add(j as u64 * 152)));
		v5 = a2;
		v6 = a3;
		v7 = 0u32;
		v8 = 1u32;
		v9 = (l64(v3)[first(&v2)] as u64);
		v10 = eq64(v3, splat64(v9 as u64));
		v11 = v10;
		v12 = bic_r(v2, v11);
		v13 = (l64(v4)[first(&v2)] as u64);
		v14 = eq64(v4, splat64(v13 as u64));
		v15 = v14;
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v20 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v3, (fa1), v5, v7, v6);
			v24 = v20;
			break 'b3;
		} else {
			v22 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v9, v13, v5, v7, v6);
			v24 = v22;
			break 'b3;
		}
	}
	'b6: {
		v25 = and_r(v24, splat64(v1 as u64));
		v26 = ne64(v25, splat64(v0 as u64));
		v27 = v26;
		v28 = bic_r(v2, v27);
		v29 = any(&v28);
		if v29 {
			v31 = shr64(v24, (v1 as u32) % 64);
			v32 = lo::<8, 16>(v31);
			v33 = clt_r(v32, splat(v8 as u32));
			v34 = v33;
			v35 = bic_r(v28, v34);
			v36 = bsl_r(v35, v32, splat(v8 as u32));
			v37 = bsl_r(v28, v36, splat(v8 as u32));
			v40 = v37;
			break 'b6;
		} else {
			v40 = splat(v8 as u32);
			break 'b6;
		}
	}
	return v40;
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe fn b12_clif_f16_get(cx: Cx, k: R<8>, a0: R<16>, fa1: u64, a2: u64, a3: u32, a4: R<8>) -> R<16> {
	let mut v0: u64;
	let mut v1: u32;
	let mut v2: u32;
	let mut v3: u64;
	let mut v4: u32;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v8: bool;
	let mut v9: bool;
	let mut v10: R<8>;
	let mut v11: R<16>;
	let mut v12: R<16>;
	let mut v13: u32;
	let mut v14: R<8>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: R<16>;
	let mut v38: R<8>;
	let mut v39: u32;
	let mut v40: R<8>;
	let mut v41: R<8>;
	let mut v42: u32;
	let mut v43: R<8>;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: R<16>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: R<16>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v56: bool;
	let mut v74: R<8>;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: R<16>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: bool;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: u64;
	let mut v79: R<8>;
	let mut v80: R<16>;
	let mut v81: R<16>;
	let mut v82: R<16>;
	let mut v83: R<16>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: R<16>;
	let mut v87: R<16>;
	let mut v88: R<16>;
	let mut v89: R<16>;
	let mut v90: R<16>;
	let mut v91: R<16>;
	let mut v92: R<16>;
	let mut v93: R<16>;
	let mut v94: R<16>;
	let mut v95: R<16>;
	let mut v96: R<16>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v110: R<8>;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: R<16>;
	let mut v108: R<8>;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v118: R<8>;
	let mut v119: bool;
	let mut v122: R<16>;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v132: R<8>;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: R<16>;
	let mut v130: R<8>;
	let mut v123: R<16>;
	let mut v133: u32;
	let mut v134: bool;
	let mut v135: R<8>;
	let mut v136: bool;
	let mut v145: R<8>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<16>;
	let mut v143: R<8>;
	let mut v146: R<8>;
	let mut v147: R<16>;
	let mut v148: R<16>;
	let mut v149: R<16>;
	let mut v160: R<16>;
	let mut v161: R<16>;
	let mut v162: R<8>;
	let mut v163: R<16>;
	let mut v151: R<16>;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: R<16>;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: R<16>;
	let mut v158: R<16>;
	let mut v172: R<16>;
	let mut v173: R<16>;
	let mut v174: R<8>;
	let mut v175: R<16>;
	let mut v166: R<16>;
	let mut v167: R<16>;
	let mut v168: R<8>;
	let mut v169: R<8>;
	let mut v170: bool;
	let mut v185: R<8>;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: R<16>;
	let mut v183: R<8>;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v194: R<8>;
	let mut v195: R<8>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v198: bool;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v202: R<8>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: R<16>;
	let mut v208: R<16>;
	let mut v209: R<16>;
	let mut v212: R<8>;
	let mut v223: R<16>;
	let mut v213: R<8>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<16>;
	let mut v220: R<16>;
	let mut v221: R<16>;
	let mut v230: R<16>;
	let mut v231: R<16>;
	let mut v232: R<8>;
	let mut v233: R<16>;
	let mut v224: R<16>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v236: R<16>;
	let mut v249: R<16>;
	let mut v250: R<16>;
	let mut v251: R<8>;
	let mut v252: R<16>;
	let mut v237: R<16>;
	let mut v238: R<8>;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v241: R<8>;
	let mut v242: u64;
	let mut v243: R<16>;
	let mut v244: R<16>;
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
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v272: bool;
	let mut v267: R<8>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v280: R<8>;
	let mut v281: R<8>;
	let mut v282: R<8>;
	let mut v283: R<16>;
	let mut v284: R<16>;
	let mut v285: R<16>;
	let mut v286: R<16>;
	let mut v287: R<16>;
	let mut v288: R<16>;
	let mut v289: R<16>;
	let mut v290: R<16>;
	let mut v291: u64;
	let mut v292: R<16>;
	let mut v293: R<16>;
	let mut v294: u64;
	let mut v295: R<16>;
	let mut v296: R<16>;
	let mut v297: R<16>;
	let mut v298: R<16>;
	let mut v299: R<16>;
	let mut v300: R<16>;
	let mut v301: R<16>;
	let mut v302: R<16>;
	let mut v303: R<16>;
	let mut v304: R<16>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<16>;
	let mut v311: R<8>;
	let mut v312: R<16>;
	let mut v313: R<16>;
	let mut v314: R<16>;
	let mut v315: R<16>;
	let mut v316: R<16>;
	let mut v317: R<16>;
	let mut v318: R<16>;
	let mut v319: R<16>;
	let mut v320: R<8>;
	let mut v321: R<8>;
	let mut v322: R<8>;
	let mut v323: R<8>;
	let mut v326: R<8>;
	let mut v327: R<8>;
	let mut v337: R<8>;
	let mut v331: u32;
	let mut v332: u64;
	let mut v333: u64;
	let mut v334: R<16>;
	let mut v335: R<8>;
	let mut v338: u32;
	let mut v339: u32;
	let mut v340: R<8>;
	let mut v341: R<8>;
	let mut v342: R<8>;
	let mut v343: R<8>;
	let mut v344: R<8>;
	let mut v345: R<8>;
	let mut v346: R<8>;
	let mut v347: R<8>;
	let mut v348: R<8>;
	let mut v349: R<16>;
	let mut v350: R<16>;
	let mut v352: R<16>;
	let mut v379: R<16>;
	let mut v380: R<16>;
	let mut v381: R<8>;
	let mut v382: R<16>;
	let mut v353: R<16>;
	let mut v354: R<8>;
	let mut v355: R<8>;
	let mut v356: R<8>;
	let mut v357: R<8>;
	let mut v358: R<8>;
	let mut v359: R<8>;
	let mut v360: R<8>;
	let mut v361: R<8>;
	let mut v362: R<16>;
	let mut v363: R<16>;
	let mut v364: R<16>;
	let mut v365: R<16>;
	let mut v366: R<16>;
	let mut v367: R<8>;
	let mut v368: R<8>;
	let mut v369: R<8>;
	let mut v370: R<8>;
	let mut v371: R<16>;
	let mut v372: R<16>;
	let mut v373: R<16>;
	let mut v374: R<16>;
	let mut v375: R<16>;
	'b3: {
		v0 = 65535u64;
		v1 = 3u32;
		v2 = 255u32;
		v3 = 32u64;
		v4 = 1023u32;
		v5 = 1u64;
		v6 = 0u64;
		v7 = 10u32;
		v8 = false;
		v9 = true;
		v10 = k;
		v11 = a0;
		v12 = r64(core::array::from_fn(|j| fa1.wrapping_add(j as u64 * 152)));
		v13 = a3;
		v14 = a4;
		v15 = 16u32;
		v16 = 0u32;
		v17 = 12u32;
		v18 = 0u32;
		v19 = 4u32;
		v20 = 4u64;
		v21 = 15u32;
		v22 = 1u32;
		v23 = 40u32;
		v24 = 20u32;
		v25 = 1024u32;
		v26 = 8u32;
		v27 = 0u64;
		v28 = 2u32;
		v29 = 44u32;
		v30 = 60u32;
		v31 = 9259542123273814144u64;
		v32 = 72340172838076673u64;
		v33 = 31u32;
		v34 = v15.checked_div(v19).unwrap_or(0);
		v35 = (v34 as u64);
		v36 = v35.wrapping_mul(v20);
		v37 = add64(v12, splat64(v36 as u64));
		v38 = ld_u32(((fa1).wrapping_add((v36 as u64))) as *const u8, iota(0), 152);
		v39 = v19.wrapping_mul(v13);
		v40 = R(core::array::from_fn(|r| vshlq_u32(v38.0[r], vdupq_n_s32(-(((v39 as u32) % 32) as i32)))));
		v41 = and_r(v40, splat(v21 as u32));
		v42 = v22.wrapping_add(v13);
		v43 = R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((v7 as u32) % 32) as i32)))));
		v44 = v23.checked_div(v19).unwrap_or(0);
		v45 = (v44 as u64);
		v46 = v45.wrapping_mul(v20);
		v47 = add64(v12, splat64(v46 as u64));
		v48 = ld_u32(((fa1).wrapping_add((v46 as u64))) as *const u8, iota(0), 152);
		v49 = mul_r(v43, v48);
		v50 = v24.checked_div(v19).unwrap_or(0);
		v51 = (v50 as u64);
		v52 = v51.wrapping_mul(v20);
		v53 = add64(v12, splat64(v52 as u64));
		v54 = ld_u32(((fa1).wrapping_add((v52 as u64))) as *const u8, iota(0), 152);
		v55 = add_r(v49, v54);
		v56 = (v42 == v16);
		if v56 {
			v74 = v55;
			break 'b3;
		} else {
			'b8: {
				v59 = v19.checked_div(v19).unwrap_or(0);
				v60 = (v59 as u64);
				v61 = v60.wrapping_mul(v20);
				v62 = add64(v12, splat64(v61 as u64));
				v63 = ld_u32(((fa1).wrapping_add((v61 as u64))) as *const u8, iota(0), 152);
				v64 = R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32((((v7 as u32) % 32) as i32)))));
				v65 = sub_r(v63, v64);
				v66 = clt_r(v65, splat(v25 as u32));
				v67 = v66;
				v68 = bic_r(v10, v67);
				v69 = bsl_r(v68, splat(v25 as u32), v65);
				v70 = v19.wrapping_mul(v42);
				v71 = v24.wrapping_add(v70);
				v72 = (v71 == v17);
				if v72 {
					v110 = splat(v15 as u32);
					break 'b8;
				} else {
					v104 = v71.checked_div(v19).unwrap_or(0);
					v105 = (v104 as u64);
					v106 = v105.wrapping_mul(v20);
					v107 = add64(v12, splat64(v106 as u64));
					v108 = ld_u32(((fa1).wrapping_add((v106 as u64))) as *const u8, iota(0), 152);
					v110 = v108;
					break 'b8;
				}
			}
			v111 = mul_r(v69, v110);
			v112 = add_r(v55, v111);
			v74 = v112;
			break 'b3;
		}
	}
	'b11: {
		v75 = cge_r(v41, splat(v26 as u32));
		v76 = v75;
		v77 = bic_r(v10, v76);
		v78 = (!v6);
		v79 = mul_r(v41, splat(v26 as u32));
		v80 = cat_w(v79, R([vdupq_n_u32(0); 8]));
		v81 = shlv64(splat64(v5 as u64), and_r(lo::<8, 16>(v80), splat(63)));
		v82 = sub64(v81, splat64(v5 as u64));
		v83 = bsl_w(v77, v82, splat64(v78 as u64));
		v84 = and_r(v14, splat(v4 as u32));
		v85 = mul_r(v84, v41);
		v86 = cat_w(v74, R([vdupq_n_u32(0); 8]));
		v87 = cat_w(v85, R([vdupq_n_u32(0); 8]));
		v88 = add64(v86, v87);
		v89 = v88;
		v90 = v89;
		v91 = v90;
		v92 = add64(v11, v91);
		v93 = lda_u64(v92, v10);
		v94 = v93;
		v95 = v94;
		v96 = and_r(v95, v83);
		v97 = eq64(v96, v83);
		v98 = v97;
		v99 = and_r(v10, v98);
		v100 = bic_r(v10, v98);
		v101 = any(&v99);
		if v101 {
			'b12: {
				v114 = v13.wrapping_add(v22);
				v115 = v19.wrapping_mul(v114);
				v116 = v29.wrapping_add(v115);
				v117 = (v116 == v17);
				v118 = bsl_r(v99, splat(if v117 { u32::MAX } else { 0 }), splat(if v9 { u32::MAX } else { 0 }));
				v119 = v117;
				if v119 {
					v132 = splat(v15 as u32);
					break 'b12;
				} else {
					v126 = v116.checked_div(v19).unwrap_or(0);
					v127 = (v126 as u64);
					v128 = v127.wrapping_mul(v20);
					v129 = add64(v12, splat64(v128 as u64));
					v130 = ld_u32(((fa1).wrapping_add((v128 as u64))) as *const u8, iota(0), 152);
					v132 = v130;
					break 'b12;
				}
			}
			'b15: {
				v133 = v30.wrapping_add(v115);
				v134 = (v133 == v17);
				v135 = bsl_r(v99, splat(if v134 { u32::MAX } else { 0 }), splat(if v9 { u32::MAX } else { 0 }));
				v136 = v134;
				if v136 {
					v145 = splat(v15 as u32);
					break 'b15;
				} else {
					v139 = v133.checked_div(v19).unwrap_or(0);
					v140 = (v139 as u64);
					v141 = v140.wrapping_mul(v20);
					v142 = add64(v12, splat64(v141 as u64));
					v143 = ld_u32(((fa1).wrapping_add((v141 as u64))) as *const u8, iota(0), 152);
					v145 = v143;
					break 'b15;
				}
			}
			'b18: {
				v146 = mul_r(v43, splat(v19 as u32));
				v147 = cat_w(v145, R([vdupq_n_u32(0); 8]));
				v148 = cat_w(v146, R([vdupq_n_u32(0); 8]));
				v149 = add64(v147, v148);
				if v101 {
					v160 = v149;
					v161 = add64(v11, v160);
					v162 = lda_u32(v161, v99);
					v163 = cat_w(v162, R([vdupq_n_u32(0); 8]));
					v151 = v163;
					break 'b18;
				} else {
					v151 = splat64(v27 as u64);
					break 'b18;
				}
			}
			'b21: {
				v152 = v5.wrapping_shl(v3 as u32);
				v153 = v152.wrapping_sub(v5);
				v154 = and_r(v151, splat64(v153 as u64));
				v155 = lo::<8, 16>(v154);
				v156 = add_r(v146, splat(v19 as u32));
				v157 = cat_w(v156, R([vdupq_n_u32(0); 8]));
				v158 = add64(v147, v157);
				if v101 {
					v172 = v158;
					v173 = add64(v11, v172);
					v174 = lda_u32(v173, v99);
					v175 = cat_w(v174, R([vdupq_n_u32(0); 8]));
					v166 = v175;
					break 'b21;
				} else {
					v166 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v167 = and_r(v166, splat64(v153 as u64));
				v168 = lo::<8, 16>(v167);
				v169 = bsl_r(v99, splat(if v8 { u32::MAX } else { 0 }), splat(if v9 { u32::MAX } else { 0 }));
				v170 = v8;
				if v170 {
					v185 = splat(v15 as u32);
					break 'b24;
				} else {
					v179 = v19.checked_div(v19).unwrap_or(0);
					v180 = (v179 as u64);
					v181 = v180.wrapping_mul(v20);
					v182 = add64(v12, splat64(v181 as u64));
					v183 = ld_u32(((fa1).wrapping_add((v181 as u64))) as *const u8, iota(0), 152);
					v185 = v183;
					break 'b24;
				}
			}
			'b29: {
				v186 = add_r(v185, splat(v2 as u32));
				v187 = R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((v26 as u32) % 32) as i32)))));
				v188 = sub_r(v187, v146);
				v189 = clt_r(splat(v19 as u32), v188);
				v190 = v189;
				v191 = bic_r(v99, v190);
				v192 = bsl_r(v191, v188, splat(v19 as u32));
				v193 = R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((v26 as u32) % 32) as i32)))));
				v194 = and_r(v193, splat(v1 as u32));
				v195 = ceq_r(v194, splat(v16 as u32));
				v196 = v195;
				v197 = bic_r(v99, v196);
				v198 = any(&v197);
				if v198 {
					'b32: {
						v200 = sub_r(v194, splat(v22 as u32));
						v201 = mul_r(splat(v28 as u32), v200);
						v202 = add_r(v155, v201);
						v203 = clt_r(v202, v168);
						v204 = v203;
						v205 = bic_r(v197, v204);
						v206 = bsl_r(v205, v168, v202);
						v207 = cat_w(v132, R([vdupq_n_u32(0); 8]));
						v208 = cat_w(v206, R([vdupq_n_u32(0); 8]));
						v209 = add64(v207, v208);
						if v198 {
							if v198 {
								v230 = v209;
								v231 = add64(v11, v230);
								v232 = lda_u16(v231, v197);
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
					v224 = and_r(v223, splat64(v0 as u64));
					v225 = lo::<8, 16>(v224);
					v226 = bsl_r(v197, v225, splat(v16 as u32));
					v212 = v226;
					break 'b29;
				} else {
					v212 = splat(v16 as u32);
					break 'b29;
				}
			}
			'b37: {
				v213 = mul_r(splat(v28 as u32), v194);
				v214 = add_r(v155, v213);
				v215 = clt_r(v214, v168);
				v216 = v215;
				v217 = bic_r(v99, v216);
				v218 = bsl_r(v217, v168, v214);
				v219 = cat_w(v132, R([vdupq_n_u32(0); 8]));
				v220 = cat_w(v218, R([vdupq_n_u32(0); 8]));
				v221 = add64(v219, v220);
				if v101 {
					if v101 {
						v249 = v221;
						v250 = add64(v11, v249);
						v251 = lda_u16(v250, v99);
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
			v237 = and_r(v236, splat64(v0 as u64));
			v238 = lo::<8, 16>(v237);
			v239 = mul_r(splat(v28 as u32), v192);
			v240 = add_r(v155, v239);
			v241 = and_r(v14, splat(v2 as u32));
			v242 = (v31 as u64);
			v243 = cat_w(v241, R([vdupq_n_u32(0); 8]));
			v244 = mul64(v243, splat64(v32 as u64));
			v245 = v244;
			(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v99, v212, splat(v18 as u32), splat(v18 as u32), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat(v18 as u32), v212);
			'l38: loop {
				'b43: {
					v265 = any(&v255);
					if v265 {
						v269 = clt_r(v256, v238);
						v270 = v269;
						v271 = and_r(v255, v270);
						v272 = any(&v271);
						if v272 {
							v275 = add_r(v240, v256);
							v276 = clt_r(v275, v168);
							v277 = v276;
							v278 = and_r(v271, v277);
							v279 = bic_r(v271, v277);
							v280 = bsl_r(v278, v275, v257);
							v281 = bsl_r(v279, v168, v280);
							v282 = bsl_r(v271, v281, v258);
							v283 = cat_w(v282, R([vdupq_n_u32(0); 8]));
							v284 = add64(v219, v283);
							v285 = v284;
							v286 = add64(v11, v285);
							v287 = lda_u64(v286, v271);
							v288 = bsl_w(v271, v287, v259);
							v289 = bsl_w(v271, v288, v260);
							v290 = bsl_w(v271, v289, v261);
							v291 = (v242 as u64);
							v292 = orr_r(v290, splat64(v291 as u64));
							v293 = v245;
							v294 = (!v291);
							v295 = and_r(v293, splat64(v294 as u64));
							v296 = sub64(v292, v295);
							v297 = mvn_r(v290);
							v298 = and_r(v297, v293);
							v299 = eor_r(v290, v293);
							v300 = mvn_r(v299);
							v301 = mvn_r(v296);
							v302 = and_r(v300, v301);
							v303 = orr_r(v298, v302);
							v304 = and_r(splat64(v291 as u64), v303);
							v305 = sub_r(v238, v256);
							v306 = cge_r(v305, splat(v26 as u32));
							v307 = v306;
							v308 = and_r(v271, v307);
							v309 = bic_r(v271, v307);
							v310 = bsl_w(v308, v304, v262);
							v311 = mul_r(splat(v26 as u32), v305);
							v312 = cat_w(v311, R([vdupq_n_u32(0); 8]));
							v313 = shlv64(splat64(v5 as u64), and_r(lo::<8, 16>(v312), splat(63)));
							v314 = sub64(v313, splat64(v5 as u64));
							v315 = and_r(v304, v314);
							v316 = bsl_w(v309, v315, v310);
							v317 = v316;
							v318 = v317;
							v319 = { let w0 = l64(v318); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v320 = lo::<8, 16>(v319);
							v321 = bsl_r(v271, v320, v263);
							v322 = add_r(v264, v321);
							v323 = bsl_r(v271, v322, v264);
							if v272 {
								v326 = add_r(v256, splat(v26 as u32));
								v327 = bsl_r(v271, v326, v256);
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
						v337 = splat(v15 as u32);
						break 'b48;
					} else {
						v331 = v15.checked_div(v19).unwrap_or(0);
						v332 = (v331 as u64);
						v333 = v332.wrapping_mul(v20);
						v334 = add64(v12, splat64(v333 as u64));
						v335 = ld_u32(((fa1).wrapping_add((v333 as u64))) as *const u8, iota(0), 152);
						v337 = v335;
						break 'b48;
					}
				}
				'b53: {
					v338 = v115.wrapping_add(v15);
					v339 = (v338 & v33);
					v340 = R(core::array::from_fn(|r| vshlq_u32(v337.0[r], vdupq_n_s32(-(((v339 as u32) % 32) as i32)))));
					v341 = and_r(v340, splat(v21 as u32));
					v342 = sub_r(v192, splat(v22 as u32));
					v343 = mul_r(splat(v28 as u32), v342);
					v344 = add_r(v155, v343);
					v345 = clt_r(v344, v168);
					v346 = v345;
					v347 = bic_r(v99, v346);
					v348 = bsl_r(v347, v168, v344);
					v349 = cat_w(v348, R([vdupq_n_u32(0); 8]));
					v350 = add64(v219, v349);
					if v101 {
						if v101 {
							v379 = v350;
							v380 = add64(v11, v379);
							v381 = lda_u16(v380, v99);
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
				v353 = and_r(v352, splat64(v0 as u64));
				v354 = lo::<8, 16>(v353);
				v355 = add_r(v240, v354);
				v356 = mul_r(v267, v341);
				v357 = add_r(v355, v356);
				v358 = clt_r(v357, v168);
				v359 = v358;
				v360 = bic_r(v99, v359);
				v361 = bsl_r(v360, v168, v357);
				v362 = cat_w(v361, R([vdupq_n_u32(0); 8]));
				v363 = add64(v219, v362);
				v364 = v363;
				v365 = add64(v11, v364);
				v366 = lda_u64(v365, v99);
				v367 = cge_r(v341, splat(v26 as u32));
				v368 = v367;
				v369 = bic_r(v99, v368);
				v370 = mul_r(v341, splat(v26 as u32));
				v371 = cat_w(v370, R([vdupq_n_u32(0); 8]));
				v372 = shlv64(splat64(v5 as u64), and_r(lo::<8, 16>(v371), splat(63)));
				v373 = sub64(v372, splat64(v5 as u64));
				v374 = bsl_w(v369, v373, splat64(v78 as u64));
				v375 = and_r(v366, v374);
				v122 = v375;
				break 'b11;
			}
		} else {
			v122 = splat64(v27 as u64);
			break 'b11;
		}
	}
	v123 = bsl_w(v100, v96, v122);
	return v123;
}

/// `tape_code`, called.
#[inline(never)]
unsafe fn b13_tape_code(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<16> {
	let mut v0: R<8>;
	let mut v1: u64;
	let mut v2: R<8>;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v8: i32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<8>;
	let mut v12: R<16>;
	let mut v13: R<16>;
	let mut v14: R<16>;
	v0 = k;
	v1 = a0;
	v2 = a1;
	v3 = 100u64;
	v4 = 24u64;
	v5 = (((v1 as u64)) as *const u64).read_unaligned();
	v6 = v1.wrapping_add(v3);
	v7 = (((v6 as u64)) as *const u32).read_unaligned();
	v8 = (v7 as i32);
	v9 = (v8 as u64);
	v10 = v5.wrapping_add(v9);
	v11 = b21_tape_number(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v1, v2);
	v12 = cat_w(v11, R([vdupq_n_u32(0); 8]));
	v13 = mul64(v12, splat64(v4 as u64));
	v14 = add64(splat64(v10 as u64), v13);
	return v14;
}

/// `tape_next`, called.
#[inline(never)]
unsafe fn b14_tape_next(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v0: bool;
	let mut v1: bool;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: R<8>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u32;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<16>;
	let mut v18: R<8>;
	let mut v19: R<16>;
	let mut v20: R<16>;
	let mut v21: R<16>;
	let mut v22: R<16>;
	let mut v23: u64;
	let mut v24: R<8>;
	let mut v25: R<8>;
	let mut v26: R<8>;
	let mut v27: u64;
	let mut v28: R<8>;
	let mut v29: bool;
	let mut v31: R<8>;
	let mut v32: u64;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: u64;
	let mut v37: R<8>;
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
	let mut v49: R<16>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: R<16>;
	let mut v54: R<16>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: bool;
	let mut v104: u64;
	let mut v105: R<16>;
	let mut v106: R<8>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v109: bool;
	let mut v59: R<16>;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<16>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: bool;
	let mut v112: R<8>;
	let mut v113: R<8>;
	let mut v114: R<8>;
	let mut v115: R<8>;
	let mut v116: R<16>;
	let mut v117: R<8>;
	let mut v118: bool;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: R<8>;
	let mut v102: bool;
	let mut v71: R<8>;
	let mut v72: R<16>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: R<16>;
	let mut v77: R<16>;
	let mut v78: R<8>;
	let mut v79: R<8>;
	let mut v80: R<8>;
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: R<16>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: u64;
	let mut v87: R<16>;
	let mut v88: R<16>;
	let mut v121: R<8>;
	let mut v122: u64;
	let mut v123: R<8>;
	let mut v124: R<8>;
	let mut v125: R<8>;
	let mut v126: u64;
	let mut v127: R<8>;
	let mut v128: R<8>;
	let mut v129: R<8>;
	let mut v130: R<8>;
	let mut v131: bool;
	let mut v134: R<16>;
	let mut v135: R<16>;
	let mut v136: R<16>;
	let mut v188: u64;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: u64;
	let mut v193: R<8>;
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
	let mut v147: R<16>;
	let mut v148: R<8>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v151: R<16>;
	let mut v152: R<16>;
	let mut v153: R<8>;
	let mut v154: R<8>;
	let mut v155: bool;
	let mut v207: R<16>;
	let mut v208: R<16>;
	let mut v209: R<16>;
	let mut v210: R<8>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v213: bool;
	let mut v157: R<16>;
	let mut v158: R<8>;
	let mut v159: R<8>;
	let mut v160: R<8>;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v163: R<16>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: bool;
	let mut v215: R<16>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v221: R<8>;
	let mut v224: R<8>;
	let mut v169: R<8>;
	let mut v170: R<16>;
	let mut v171: R<8>;
	let mut v172: R<8>;
	let mut v173: R<8>;
	let mut v174: R<16>;
	let mut v175: R<16>;
	let mut v176: R<8>;
	let mut v177: R<8>;
	let mut v178: R<8>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: R<16>;
	let mut v182: R<8>;
	let mut v183: R<8>;
	let mut v184: R<16>;
	let mut v185: R<16>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v232: bool;
	let mut v241: R<8>;
	let mut v235: u32;
	let mut v236: u64;
	let mut v237: u64;
	let mut v238: R<16>;
	let mut v239: R<8>;
	let mut v242: R<8>;
	let mut v243: R<8>;
	let mut v244: R<8>;
	let mut v245: R<8>;
	let mut v246: R<8>;
	let mut v247: R<8>;
	let mut v248: R<8>;
	let mut v249: R<8>;
	let mut v251: R<16>;
	let mut v255: R<16>;
	let mut v253: R<16>;
	let mut v256: R<16>;
	let mut v257: R<16>;
	let mut v258: R<16>;
	let mut v259: R<8>;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v262: bool;
	let mut v264: R<16>;
	let mut v265: R<8>;
	let mut v266: R<8>;
	let mut v267: R<8>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v273: R<8>;
	let mut v274: R<8>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v288: R<8>;
	let mut v282: u32;
	let mut v283: u64;
	let mut v284: u64;
	let mut v285: R<16>;
	let mut v286: R<8>;
	let mut v289: R<8>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v296: R<8>;
	let mut v297: R<8>;
	let mut v298: R<8>;
	let mut v299: R<8>;
	let mut v300: R<8>;
	let mut v301: R<8>;
	'b5: {
		v0 = false;
		v1 = true;
		v2 = 32u64;
		v3 = 2u64;
		v4 = 0u64;
		v5 = 1u64;
		v6 = k;
		v7 = a0;
		v8 = 16u64;
		v9 = 0u32;
		v10 = 4294967295u32;
		v11 = 0u64;
		v12 = 1u32;
		v13 = 16u32;
		v14 = 4u32;
		v15 = 4u64;
		v16 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = [(v7 as u64); 32]; let b = bits(&v6); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v18 = a1;
		v19 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v20 = add64(v16, splat64(v8 as u64));
		v21 = r64(core::array::from_fn(|j| cx.fp as u64 + 8 + j as u64 * 152));
		v22 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v23 = (((cx.fp as u64 + 8).wrapping_add(first(&v6) as u64 * 152)) as *const u64).read_unaligned();
		v24 = ceq_r(v18, splat(v9 as u32));
		v25 = v24;
		v26 = and_r(v6, v25);
		v27 = (v10 as u64);
		v28 = bic_r(v6, v26);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = sub_r(v18, splat(v12 as u32));
				v32 = (((cx.fp as u64 + 0).wrapping_add(first(&v28) as u64 * 152)) as *const u64).read_unaligned();
				v33 = eq64(v19, splat64(v32 as u64));
				v34 = v33;
				v35 = bic_r(v28, v34);
				v36 = (l64(v20)[first(&v28)] as u64);
				v37 = eq64(v20, splat64(v36 as u64));
				v38 = v37;
				v39 = bic_r(v28, v38);
				v40 = orr_r(v35, v39);
				v41 = any(&v40);
				if v41 {
					v44 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v28, v19, (cx.fp as u64 + 0).wrapping_add(16u64), v23, v9, v31);
					v48 = v44;
					break 'b6;
				} else {
					v46 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v28, v32, v36, v23, v9, v31);
					v48 = v46;
					break 'b6;
				}
			}
			v49 = and_r(v48, splat64(v5 as u64));
			v50 = eq64(v49, splat64(v4 as u64));
			v51 = v50;
			v52 = and_r(v28, v51);
			v53 = cat_w(v31, R([vdupq_n_u32(0); 8]));
			v54 = bsl_w(v52, v53, splat64(v27 as u64));
			v55 = orr_r(v26, v52);
			v56 = bic_r(v28, v55);
			v57 = any(&v56);
			if v57 {
				v59 = shr64(v48, (v3 as u32) % 64);
				v60 = lo::<8, 16>(v59);
				v61 = sub_r(v60, splat(v12 as u32));
				v62 = cge_r(v61, v18);
				v63 = v62;
				v64 = and_r(v56, v63);
				v65 = bsl_w(v64, splat64(v27 as u64), v54);
				v66 = orr_r(v55, v64);
				v67 = bic_r(v56, v66);
				v68 = any(&v67);
				if v68 {
					v71 = sub_r(v18, v60);
					v72 = and_r(v48, splat64(v3 as u64));
					v73 = ne64(v72, splat64(v4 as u64));
					v74 = v73;
					v75 = and_r(v67, v74);
					v76 = cat_w(v71, R([vdupq_n_u32(0); 8]));
					v77 = bsl_w(v75, v76, v65);
					v78 = orr_r(v66, v75);
					v79 = bic_r(v67, v78);
					v80 = ceq_r(v71, splat(v9 as u32));
					v81 = v80;
					v82 = and_r(v79, v81);
					v83 = bsl_w(v82, splat64(v27 as u64), v77);
					v84 = orr_r(v78, v82);
					v85 = bic_r(v79, v84);
					v86 = v5.wrapping_shl(v2 as u32);
					v87 = orr_r(splat64(v86 as u64), v76);
					v88 = bsl_w(v85, v87, v83);
					(v91, v92, v93, v94, v95) = (v6, v88, splat64(v11 as u64), splat64(v11 as u64), splat64(v11 as u64));
					break 'b5;
				} else {
					(v91, v92, v93, v94, v95) = (v6, v65, splat64(v11 as u64), splat64(v11 as u64), splat64(v11 as u64));
					break 'b5;
				}
			} else {
				(v91, v92, v93, v94, v95) = (v6, v54, splat64(v11 as u64), splat64(v11 as u64), splat64(v11 as u64));
				break 'b5;
			}
		} else {
			(v91, v92, v93, v94, v95) = (v6, splat64(v27 as u64), splat64(v11 as u64), splat64(v11 as u64), splat64(v11 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b13: {
			v96 = any(&v91);
			if v96 {
				v104 = v5.wrapping_shl(v2 as u32);
				v105 = and_r(v92, splat64(v104 as u64));
				v106 = ne64(v105, splat64(v4 as u64));
				v107 = v106;
				v108 = and_r(v91, v107);
				v109 = any(&v108);
				if v109 {
					'b22: {
						v112 = lo::<8, 16>(v92);
						v113 = ceq_r(v112, splat(v9 as u32));
						v114 = v113;
						v115 = and_r(v108, v114);
						v116 = bsl_w(v115, splat64(v27 as u64), v93);
						v117 = bic_r(v108, v115);
						v118 = any(&v117);
						if v118 {
							'b26: {
								v121 = sub_r(v112, splat(v12 as u32));
								v122 = (((cx.fp as u64 + 0).wrapping_add(first(&v117) as u64 * 152)) as *const u64).read_unaligned();
								v123 = eq64(v19, splat64(v122 as u64));
								v124 = v123;
								v125 = bic_r(v117, v124);
								v126 = (l64(v20)[first(&v117)] as u64);
								v127 = eq64(v20, splat64(v126 as u64));
								v128 = v127;
								v129 = bic_r(v117, v128);
								v130 = orr_r(v125, v129);
								v131 = any(&v130);
								if v131 {
									v139 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v117, v19, (cx.fp as u64 + 0).wrapping_add(16u64), v23, v9, v121);
									v140 = bsl_w(v117, v139, v94);
									v145 = v140;
									break 'b26;
								} else {
									v142 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v117, v122, v126, v23, v9, v121);
									v143 = bsl_w(v117, v142, v94);
									v145 = v143;
									break 'b26;
								}
							}
							v146 = bsl_w(v117, v145, v95);
							v147 = and_r(v146, splat64(v5 as u64));
							v148 = eq64(v147, splat64(v4 as u64));
							v149 = v148;
							v150 = and_r(v117, v149);
							v151 = cat_w(v121, R([vdupq_n_u32(0); 8]));
							v152 = bsl_w(v150, v151, v116);
							v153 = orr_r(v115, v150);
							v154 = bic_r(v117, v153);
							v155 = any(&v154);
							if v155 {
								v157 = shr64(v146, (v3 as u32) % 64);
								v158 = lo::<8, 16>(v157);
								v159 = sub_r(v158, splat(v12 as u32));
								v160 = cge_r(v159, v112);
								v161 = v160;
								v162 = and_r(v154, v161);
								v163 = bsl_w(v162, splat64(v27 as u64), v152);
								v164 = orr_r(v153, v162);
								v165 = bic_r(v154, v164);
								v166 = any(&v165);
								if v166 {
									v169 = sub_r(v112, v158);
									v170 = and_r(v146, splat64(v3 as u64));
									v171 = ne64(v170, splat64(v4 as u64));
									v172 = v171;
									v173 = and_r(v165, v172);
									v174 = cat_w(v169, R([vdupq_n_u32(0); 8]));
									v175 = bsl_w(v173, v174, v163);
									v176 = orr_r(v164, v173);
									v177 = bic_r(v165, v176);
									v178 = ceq_r(v169, splat(v9 as u32));
									v179 = v178;
									v180 = and_r(v177, v179);
									v181 = bsl_w(v180, splat64(v27 as u64), v175);
									v182 = orr_r(v176, v180);
									v183 = bic_r(v177, v182);
									v184 = orr_r(splat64(v104 as u64), v174);
									v185 = bsl_w(v183, v184, v181);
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
			v99 = ceq_r(v98, splat(v10 as u32));
			v100 = v99;
			v101 = bic_r(v6, v100);
			v102 = any(&v101);
			if v102 {
				'b27: {
					v188 = (((cx.fp as u64 + 0).wrapping_add(first(&v101) as u64 * 152)) as *const u64).read_unaligned();
					v189 = eq64(v19, splat64(v188 as u64));
					v190 = v189;
					v191 = bic_r(v101, v190);
					v192 = (l64(v20)[first(&v101)] as u64);
					v193 = eq64(v20, splat64(v192 as u64));
					v194 = v193;
					v195 = bic_r(v101, v194);
					v196 = orr_r(v191, v195);
					v197 = any(&v196);
					if v197 {
						v202 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v101, v19, (cx.fp as u64 + 0).wrapping_add(16u64), v23, v9, v98);
						v206 = v202;
						break 'b27;
					} else {
						v204 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v101, v188, v192, v23, v9, v98);
						v206 = v204;
						break 'b27;
					}
				}
				'b34: {
					v207 = v206;
					v208 = v207;
					v209 = and_r(v208, splat64(v5 as u64));
					v210 = ne64(v209, splat64(v4 as u64));
					v211 = v210;
					v212 = bic_r(v101, v211);
					v213 = any(&v212);
					if v213 {
						v215 = shr64(v208, (v5 as u32) % 64);
						v216 = lo::<8, 16>(v215);
						v217 = clt_r(v216, splat(v12 as u32));
						v218 = v217;
						v219 = bic_r(v212, v218);
						v220 = bsl_r(v219, v216, splat(v12 as u32));
						v221 = bsl_r(v212, v220, splat(v12 as u32));
						v224 = v221;
						break 'b34;
					} else {
						v224 = splat(v12 as u32);
						break 'b34;
					}
				}
				'b37: {
					v225 = add_r(v98, v224);
					v226 = add_r(v98, splat(v12 as u32));
					v227 = clt_r(v225, v226);
					v228 = v227;
					v229 = bic_r(v101, v228);
					v230 = bsl_r(v229, v225, v226);
					v231 = bsl_r(v101, splat(if v0 { u32::MAX } else { 0 }), splat(if v1 { u32::MAX } else { 0 }));
					v232 = v0;
					if v232 {
						v241 = splat(v13 as u32);
						break 'b37;
					} else {
						v235 = v14.checked_div(v14).unwrap_or(0);
						v236 = (v235 as u64);
						v237 = v236.wrapping_mul(v15);
						v238 = add64(v20, splat64(v237 as u64));
						v239 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v237 as u64))) as *const u8, iota(0), 152);
						v241 = v239;
						break 'b37;
					}
				}
				'b40: {
					v242 = clt_r(v230, v241);
					v243 = v242;
					v244 = bic_r(v101, v243);
					v245 = bsl_r(v244, v241, v230);
					v246 = clt_r(v245, v226);
					v247 = v246;
					v248 = bic_r(v101, v247);
					v249 = bsl_r(v248, v245, v226);
					if v197 {
						v251 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v101, v19, (cx.fp as u64 + 0).wrapping_add(16u64), v23, v9, v18);
						v255 = v251;
						break 'b40;
					} else {
						v253 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v101, v188, v192, v23, v9, v18);
						v255 = v253;
						break 'b40;
					}
				}
				'b43: {
					v256 = v255;
					v257 = v256;
					v258 = and_r(v257, splat64(v5 as u64));
					v259 = ne64(v258, splat64(v4 as u64));
					v260 = v259;
					v261 = bic_r(v101, v260);
					v262 = any(&v261);
					if v262 {
						v264 = shr64(v257, (v5 as u32) % 64);
						v265 = lo::<8, 16>(v264);
						v266 = clt_r(v265, splat(v12 as u32));
						v267 = v266;
						v268 = bic_r(v261, v267);
						v269 = bsl_r(v268, v265, splat(v12 as u32));
						v270 = bsl_r(v261, v269, splat(v12 as u32));
						v273 = v270;
						break 'b43;
					} else {
						v273 = splat(v12 as u32);
						break 'b43;
					}
				}
				'b46: {
					v274 = add_r(v18, v273);
					v275 = add_r(v18, splat(v12 as u32));
					v276 = clt_r(v274, v275);
					v277 = v276;
					v278 = bic_r(v101, v277);
					v279 = bsl_r(v278, v274, v275);
					if v232 {
						v288 = splat(v13 as u32);
						break 'b46;
					} else {
						v282 = v14.checked_div(v14).unwrap_or(0);
						v283 = (v282 as u64);
						v284 = v283.wrapping_mul(v15);
						v285 = add64(v20, splat64(v284 as u64));
						v286 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v284 as u64))) as *const u8, iota(0), 152);
						v288 = v286;
						break 'b46;
					}
				}
				v289 = clt_r(v279, v288);
				v290 = v289;
				v291 = bic_r(v101, v290);
				v292 = bsl_r(v291, v288, v279);
				v293 = clt_r(v292, v275);
				v294 = v293;
				v295 = bic_r(v101, v294);
				v296 = bsl_r(v295, v292, v275);
				v297 = clt_r(v296, v249);
				v298 = v297;
				v299 = bic_r(v101, v298);
				v300 = bsl_r(v299, splat(v10 as u32), v296);
				v301 = bsl_r(v101, v300, splat(v10 as u32));
				v200 = v301;
				break 'b25;
			} else {
				v200 = splat(v10 as u32);
				break 'b25;
			}
		}
		return v200;
	}
}

/// `tape_siblings_end`, called.
#[inline(never)]
unsafe fn b15_tape_siblings_end(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v1: u64;
	let mut v2: R<8>;
	let mut v3: u32;
	let mut v4: u32;
	let mut v5: R<8>;
	let mut v6: R<8>;
	let mut v7: R<8>;
	let mut v8: R<8>;
	let mut v9: bool;
	let mut v11: R<8>;
	let mut v12: R<8>;
	let mut v15: R<8>;
	'b3: {
		v0 = k;
		v1 = a0;
		v2 = a1;
		v3 = 4294967295u32;
		v4 = 0u32;
		v5 = b22_tape_parent(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, v1, v2);
		v6 = ceq_r(v5, splat(v3 as u32));
		v7 = v6;
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v8, v1, v5);
			v12 = bsl_r(v8, v11, splat(v4 as u32));
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(v4 as u32);
			break 'b3;
		}
	}
	return v15;
}

/// `tape_next_in`, called.
#[inline(never)]
unsafe fn b16_tape_next_in(cx: Cx, k: R<8>, a0: u64, a1: R<8>, a2: R<8>) -> R<8> {
	let mut v0: u64;
	let mut v1: u64;
	let mut v2: R<8>;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u32;
	let mut v6: u32;
	let mut v7: u32;
	let mut v8: u64;
	let mut v9: u32;
	let mut v10: R<16>;
	let mut v12: R<8>;
	let mut v13: R<8>;
	let mut v14: R<16>;
	let mut v15: R<16>;
	let mut v16: R<16>;
	let mut v17: R<16>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<8>;
	let mut v21: R<8>;
	let mut v22: R<8>;
	let mut v23: u64;
	let mut v24: R<8>;
	let mut v25: R<8>;
	let mut v26: R<8>;
	let mut v27: R<8>;
	let mut v28: bool;
	let mut v30: R<16>;
	let mut v34: R<16>;
	let mut v32: R<16>;
	let mut v35: R<16>;
	let mut v36: R<8>;
	let mut v37: R<8>;
	let mut v38: R<8>;
	let mut v39: bool;
	let mut v41: R<16>;
	let mut v42: R<8>;
	let mut v43: R<8>;
	let mut v44: R<8>;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: R<16>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: R<8>;
	let mut v72: R<8>;
	let mut v73: R<8>;
	'b3: {
		v0 = 0u64;
		v1 = 1u64;
		v2 = k;
		v3 = a0;
		v4 = 16u64;
		v5 = 0u32;
		v6 = 1u32;
		v7 = 4u32;
		v8 = 4u64;
		v9 = 4294967295u32;
		v10 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = [(v3 as u64); 32]; let b = bits(&v2); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v12 = a1;
		v13 = a2;
		v14 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v15 = add64(v10, splat64(v4 as u64));
		v16 = r64(core::array::from_fn(|j| cx.fp as u64 + 8 + j as u64 * 152));
		v17 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v18 = (((cx.fp as u64 + 8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v19 = (((cx.fp as u64 + 0).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v20 = eq64(v14, splat64(v19 as u64));
		v21 = v20;
		v22 = bic_r(v2, v21);
		v23 = (l64(v15)[first(&v2)] as u64);
		v24 = eq64(v15, splat64(v23 as u64));
		v25 = v24;
		v26 = bic_r(v2, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v30 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v2, v14, (cx.fp as u64 + 0).wrapping_add(16u64), v18, v5, v12);
			v34 = v30;
			break 'b3;
		} else {
			v32 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v2, v19, v23, v18, v5, v12);
			v34 = v32;
			break 'b3;
		}
	}
	'b6: {
		v35 = and_r(v34, splat64(v1 as u64));
		v36 = ne64(v35, splat64(v0 as u64));
		v37 = v36;
		v38 = bic_r(v2, v37);
		v39 = any(&v38);
		if v39 {
			v41 = shr64(v34, (v1 as u32) % 64);
			v42 = lo::<8, 16>(v41);
			v43 = clt_r(v42, splat(v6 as u32));
			v44 = v43;
			v45 = bic_r(v38, v44);
			v46 = bsl_r(v45, v42, splat(v6 as u32));
			v47 = bsl_r(v38, v46, splat(v6 as u32));
			v50 = v47;
			break 'b6;
		} else {
			v50 = splat(v6 as u32);
			break 'b6;
		}
	}
	v51 = add_r(v12, v50);
	v52 = add_r(v12, splat(v6 as u32));
	v53 = clt_r(v51, v52);
	v54 = v53;
	v55 = bic_r(v2, v54);
	v56 = bsl_r(v55, v51, v52);
	v57 = v7.checked_div(v7).unwrap_or(0);
	v58 = (v57 as u64);
	v59 = v58.wrapping_mul(v8);
	v60 = add64(v15, splat64(v59 as u64));
	v61 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v59 as u64))) as *const u8, iota(0), 152);
	v62 = clt_r(v56, v61);
	v63 = v62;
	v64 = bic_r(v2, v63);
	v65 = bsl_r(v64, v61, v56);
	v66 = clt_r(v65, v52);
	v67 = v66;
	v68 = bic_r(v2, v67);
	v69 = bsl_r(v68, v65, v52);
	v70 = clt_r(v69, v13);
	v71 = v70;
	v72 = bic_r(v2, v71);
	v73 = bsl_r(v72, splat(v9 as u32), v69);
	return v73;
}

/// `tape_flags`, called.
#[inline(never)]
unsafe fn b17_tape_flags(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v1: u64;
	let mut v2: R<8>;
	let mut v3: u64;
	let mut v4: R<16>;
	let mut v5: R<16>;
	let mut v6: R<8>;
	let mut v7: R<8>;
	v0 = k;
	v1 = a0;
	v2 = a1;
	v3 = 4u64;
	v4 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v1, v2);
	v5 = add64(v4, splat64(v3 as u64));
	v6 = lda_u8(v5, v0);
	v7 = v6;
	return v7;
}

/// `tape_end_of`, called.
#[inline(never)]
unsafe fn b18_tape_end_of(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v0: u64;
	let mut v1: u64;
	let mut v2: R<8>;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u32;
	let mut v6: u32;
	let mut v7: u32;
	let mut v8: u64;
	let mut v9: R<16>;
	let mut v11: R<8>;
	let mut v12: R<16>;
	let mut v13: R<16>;
	let mut v14: R<16>;
	let mut v15: R<16>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v21: u64;
	let mut v22: R<8>;
	let mut v23: R<8>;
	let mut v24: R<8>;
	let mut v25: R<8>;
	let mut v26: bool;
	let mut v28: R<16>;
	let mut v32: R<16>;
	let mut v30: R<16>;
	let mut v33: R<16>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: R<8>;
	let mut v37: bool;
	let mut v39: R<16>;
	let mut v40: R<8>;
	let mut v41: R<8>;
	let mut v42: R<8>;
	let mut v43: R<8>;
	let mut v44: R<8>;
	let mut v45: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: R<16>;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	'b3: {
		v0 = 0u64;
		v1 = 1u64;
		v2 = k;
		v3 = a0;
		v4 = 16u64;
		v5 = 0u32;
		v6 = 1u32;
		v7 = 4u32;
		v8 = 4u64;
		v9 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = [(v3 as u64); 32]; let b = bits(&v2); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v11 = a1;
		v12 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v13 = add64(v9, splat64(v4 as u64));
		v14 = r64(core::array::from_fn(|j| cx.fp as u64 + 8 + j as u64 * 152));
		v15 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v16 = (((cx.fp as u64 + 8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v17 = (((cx.fp as u64 + 0).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v18 = eq64(v12, splat64(v17 as u64));
		v19 = v18;
		v20 = bic_r(v2, v19);
		v21 = (l64(v13)[first(&v2)] as u64);
		v22 = eq64(v13, splat64(v21 as u64));
		v23 = v22;
		v24 = bic_r(v2, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v28 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v12, (cx.fp as u64 + 0).wrapping_add(16u64), v16, v5, v11);
			v32 = v28;
			break 'b3;
		} else {
			v30 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v17, v21, v16, v5, v11);
			v32 = v30;
			break 'b3;
		}
	}
	'b6: {
		v33 = and_r(v32, splat64(v1 as u64));
		v34 = ne64(v33, splat64(v0 as u64));
		v35 = v34;
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			v39 = shr64(v32, (v1 as u32) % 64);
			v40 = lo::<8, 16>(v39);
			v41 = clt_r(v40, splat(v6 as u32));
			v42 = v41;
			v43 = bic_r(v36, v42);
			v44 = bsl_r(v43, v40, splat(v6 as u32));
			v45 = bsl_r(v36, v44, splat(v6 as u32));
			v48 = v45;
			break 'b6;
		} else {
			v48 = splat(v6 as u32);
			break 'b6;
		}
	}
	v49 = add_r(v11, v48);
	v50 = add_r(v11, splat(v6 as u32));
	v51 = clt_r(v49, v50);
	v52 = v51;
	v53 = bic_r(v2, v52);
	v54 = bsl_r(v53, v49, v50);
	v55 = v7.checked_div(v7).unwrap_or(0);
	v56 = (v55 as u64);
	v57 = v56.wrapping_mul(v8);
	v58 = add64(v13, splat64(v57 as u64));
	v59 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v57 as u64))) as *const u8, iota(0), 152);
	v60 = clt_r(v54, v59);
	v61 = v60;
	v62 = bic_r(v2, v61);
	v63 = bsl_r(v62, v59, v54);
	v64 = clt_r(v63, v50);
	v65 = v64;
	v66 = bic_r(v2, v65);
	v67 = bsl_r(v66, v63, v50);
	return v67;
}

/// `tape_first_child`, called.
#[inline(never)]
unsafe fn b19_tape_first_child(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v0: u64;
	let mut v1: u64;
	let mut v2: R<8>;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u32;
	let mut v6: u32;
	let mut v7: u32;
	let mut v8: R<16>;
	let mut v10: R<8>;
	let mut v11: R<16>;
	let mut v12: R<16>;
	let mut v13: R<16>;
	let mut v14: R<16>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: R<8>;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: u64;
	let mut v21: R<8>;
	let mut v22: R<8>;
	let mut v23: R<8>;
	let mut v24: R<8>;
	let mut v25: bool;
	let mut v27: R<16>;
	let mut v31: R<16>;
	let mut v29: R<16>;
	let mut v32: R<16>;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: bool;
	let mut v38: R<16>;
	let mut v39: R<8>;
	let mut v40: R<8>;
	let mut v41: R<8>;
	let mut v42: R<8>;
	let mut v43: R<8>;
	let mut v44: R<8>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	'b3: {
		v0 = 0u64;
		v1 = 1u64;
		v2 = k;
		v3 = a0;
		v4 = 16u64;
		v5 = 0u32;
		v6 = 1u32;
		v7 = 4294967295u32;
		v8 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = [(v3 as u64); 32]; let b = bits(&v2); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v10 = a1;
		v11 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v12 = add64(v8, splat64(v4 as u64));
		v13 = r64(core::array::from_fn(|j| cx.fp as u64 + 8 + j as u64 * 152));
		v14 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v15 = (((cx.fp as u64 + 8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v16 = (((cx.fp as u64 + 0).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v17 = eq64(v11, splat64(v16 as u64));
		v18 = v17;
		v19 = bic_r(v2, v18);
		v20 = (l64(v12)[first(&v2)] as u64);
		v21 = eq64(v12, splat64(v20 as u64));
		v22 = v21;
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v11, (cx.fp as u64 + 0).wrapping_add(16u64), v15, v5, v10);
			v31 = v27;
			break 'b3;
		} else {
			v29 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v16, v20, v15, v5, v10);
			v31 = v29;
			break 'b3;
		}
	}
	'b6: {
		v32 = and_r(v31, splat64(v1 as u64));
		v33 = ne64(v32, splat64(v0 as u64));
		v34 = v33;
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			v38 = shr64(v31, (v1 as u32) % 64);
			v39 = lo::<8, 16>(v38);
			v40 = clt_r(v39, splat(v6 as u32));
			v41 = v40;
			v42 = bic_r(v35, v41);
			v43 = bsl_r(v42, v39, splat(v6 as u32));
			v44 = bsl_r(v35, v43, splat(v6 as u32));
			v47 = v44;
			break 'b6;
		} else {
			v47 = splat(v6 as u32);
			break 'b6;
		}
	}
	v48 = cgt_r(v47, splat(v6 as u32));
	v49 = v48;
	v50 = bic_r(v2, v49);
	v51 = add_r(v10, splat(v6 as u32));
	v52 = bsl_r(v50, splat(v7 as u32), v51);
	return v52;
}

/// `tape_size`, called.
#[inline(never)]
unsafe fn b20_tape_size(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: R<16>;
	let mut v5: R<8>;
	let mut v6: R<16>;
	let mut v7: R<16>;
	let mut v8: R<16>;
	let mut v9: R<16>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: R<8>;
	let mut v13: R<8>;
	let mut v14: R<8>;
	let mut v15: u64;
	let mut v16: R<8>;
	let mut v17: R<8>;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: bool;
	let mut v22: R<8>;
	let mut v26: R<8>;
	let mut v24: R<8>;
	'b3: {
		v0 = k;
		v1 = a0;
		v2 = 16u64;
		v3 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = [(v1 as u64); 32]; let b = bits(&v0); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v5 = a1;
		v6 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v7 = add64(v3, splat64(v2 as u64));
		v8 = r64(core::array::from_fn(|j| cx.fp as u64 + 8 + j as u64 * 152));
		v9 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v10 = (((cx.fp as u64 + 8).wrapping_add(first(&v0) as u64 * 152)) as *const u64).read_unaligned();
		v11 = (((cx.fp as u64 + 0).wrapping_add(first(&v0) as u64 * 152)) as *const u64).read_unaligned();
		v12 = eq64(v6, splat64(v11 as u64));
		v13 = v12;
		v14 = bic_r(v0, v13);
		v15 = (l64(v7)[first(&v0)] as u64);
		v16 = eq64(v7, splat64(v15 as u64));
		v17 = v16;
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = b11_clif_tape_size(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v6, (cx.fp as u64 + 0).wrapping_add(16u64), v10, v5);
			v26 = v22;
			break 'b3;
		} else {
			v24 = b23_clif_tape_size(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v11, v15, v10, v5);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `tape_number`, called.
#[inline(never)]
unsafe fn b21_tape_number(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v0: u64;
	let mut v1: u32;
	let mut v2: u32;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v8: bool;
	let mut v9: bool;
	let mut v10: u32;
	let mut v11: R<8>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v32: R<16>;
	let mut v34: R<8>;
	let mut v35: R<16>;
	let mut v36: R<16>;
	let mut v37: R<8>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<16>;
	let mut v42: R<8>;
	let mut v43: R<8>;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: R<16>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: R<16>;
	let mut v52: R<16>;
	let mut v53: R<16>;
	let mut v54: R<16>;
	let mut v55: R<16>;
	let mut v56: R<16>;
	let mut v57: R<16>;
	let mut v58: R<8>;
	let mut v59: R<16>;
	let mut v60: R<16>;
	let mut v61: R<8>;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: R<16>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: bool;
	let mut v73: R<8>;
	let mut v74: bool;
	let mut v77: R<8>;
	let mut v86: R<8>;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: R<16>;
	let mut v84: R<8>;
	let mut v95: R<8>;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: R<16>;
	let mut v93: R<8>;
	let mut v96: R<8>;
	let mut v97: R<16>;
	let mut v98: R<16>;
	let mut v99: R<16>;
	let mut v110: R<16>;
	let mut v111: R<16>;
	let mut v112: R<8>;
	let mut v113: R<16>;
	let mut v101: R<16>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: R<16>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<16>;
	let mut v108: R<16>;
	let mut v120: R<16>;
	let mut v121: R<16>;
	let mut v122: R<8>;
	let mut v123: R<16>;
	let mut v116: R<16>;
	let mut v117: R<16>;
	let mut v118: R<8>;
	let mut v133: R<8>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: R<16>;
	let mut v131: R<8>;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v136: R<8>;
	let mut v137: R<8>;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v143: R<8>;
	let mut v144: R<8>;
	let mut v145: R<8>;
	let mut v146: bool;
	let mut v148: R<8>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: R<8>;
	let mut v155: R<16>;
	let mut v156: R<16>;
	let mut v157: R<16>;
	let mut v160: R<8>;
	let mut v171: R<16>;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: R<16>;
	let mut v168: R<16>;
	let mut v169: R<16>;
	let mut v178: R<16>;
	let mut v179: R<16>;
	let mut v180: R<8>;
	let mut v181: R<16>;
	let mut v172: R<16>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v184: R<16>;
	let mut v197: R<16>;
	let mut v198: R<16>;
	let mut v199: R<8>;
	let mut v200: R<16>;
	let mut v185: R<16>;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: u64;
	let mut v191: R<16>;
	let mut v192: R<16>;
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
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: bool;
	let mut v215: R<8>;
	let mut v223: R<8>;
	let mut v224: R<8>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<16>;
	let mut v232: R<16>;
	let mut v233: R<16>;
	let mut v234: R<16>;
	let mut v235: R<16>;
	let mut v236: R<16>;
	let mut v237: R<16>;
	let mut v238: R<16>;
	let mut v239: u64;
	let mut v240: R<16>;
	let mut v241: R<16>;
	let mut v242: u64;
	let mut v243: R<16>;
	let mut v244: R<16>;
	let mut v245: R<16>;
	let mut v246: R<16>;
	let mut v247: R<16>;
	let mut v248: R<16>;
	let mut v249: R<16>;
	let mut v250: R<16>;
	let mut v251: R<16>;
	let mut v252: R<16>;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<16>;
	let mut v259: R<8>;
	let mut v260: R<16>;
	let mut v261: R<16>;
	let mut v262: R<16>;
	let mut v263: R<16>;
	let mut v264: R<16>;
	let mut v265: R<16>;
	let mut v266: R<16>;
	let mut v267: R<16>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v274: R<8>;
	let mut v275: R<8>;
	let mut v285: R<8>;
	let mut v279: u32;
	let mut v280: u64;
	let mut v281: u64;
	let mut v282: R<16>;
	let mut v283: R<8>;
	let mut v286: R<8>;
	let mut v287: R<8>;
	let mut v288: R<8>;
	let mut v289: R<8>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v295: R<16>;
	let mut v296: R<16>;
	let mut v298: R<16>;
	let mut v328: R<16>;
	let mut v329: R<16>;
	let mut v330: R<8>;
	let mut v331: R<16>;
	let mut v299: R<16>;
	let mut v300: R<8>;
	let mut v301: R<8>;
	let mut v302: R<8>;
	let mut v303: R<8>;
	let mut v304: R<8>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v307: R<8>;
	let mut v308: R<16>;
	let mut v309: R<16>;
	let mut v310: R<16>;
	let mut v311: R<16>;
	let mut v312: R<16>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v316: u64;
	let mut v317: R<8>;
	let mut v318: R<16>;
	let mut v319: R<16>;
	let mut v320: R<16>;
	let mut v321: R<16>;
	let mut v322: R<16>;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v341: R<8>;
	let mut v335: u32;
	let mut v336: u64;
	let mut v337: u64;
	let mut v338: R<16>;
	let mut v339: R<8>;
	let mut v342: R<8>;
	let mut v343: R<8>;
	let mut v344: R<8>;
	let mut v345: R<8>;
	'b5: {
		v0 = 65535u64;
		v1 = 3u32;
		v2 = 255u32;
		v3 = 32u64;
		v4 = 255u64;
		v5 = 1u64;
		v6 = 0u64;
		v7 = 1023u32;
		v8 = false;
		v9 = true;
		v10 = 10u32;
		v11 = k;
		v12 = a0;
		v13 = 16u64;
		v14 = 0u32;
		v15 = 40u32;
		v16 = 16u32;
		v17 = 0u32;
		v18 = 4u32;
		v19 = 4u64;
		v20 = 20u32;
		v21 = 1u32;
		v22 = 8u32;
		v23 = 0u64;
		v24 = 2u32;
		v25 = 76u32;
		v26 = 44u32;
		v27 = 60u32;
		v28 = 9259542123273814144u64;
		v29 = 72340172838076673u64;
		v30 = 15u32;
		v31 = 80u32;
		v32 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = [(v12 as u64); 32]; let b = bits(&v11); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v34 = a1;
		v35 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v36 = add64(v32, splat64(v13 as u64));
		v37 = R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-(((v10 as u32) % 32) as i32)))));
		v38 = v15.checked_div(v18).unwrap_or(0);
		v39 = (v38 as u64);
		v40 = v39.wrapping_mul(v19);
		v41 = add64(v36, splat64(v40 as u64));
		v42 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v40 as u64))) as *const u8, iota(0), 152);
		v43 = mul_r(v37, v42);
		v44 = v20.checked_div(v18).unwrap_or(0);
		v45 = (v44 as u64);
		v46 = v45.wrapping_mul(v19);
		v47 = add64(v36, splat64(v46 as u64));
		v48 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v46 as u64))) as *const u8, iota(0), 152);
		v49 = add_r(v43, v48);
		v50 = and_r(v34, splat(v7 as u32));
		v51 = cat_w(v49, R([vdupq_n_u32(0); 8]));
		v52 = cat_w(v50, R([vdupq_n_u32(0); 8]));
		v53 = add64(v51, v52);
		v54 = v53;
		v55 = v54;
		v56 = v55;
		v57 = add64(v35, v56);
		v58 = lda_u8(v57, v11);
		v59 = cat_w(v58, R([vdupq_n_u32(0); 8]));
		v60 = and_r(v59, splat64(v4 as u64));
		v61 = lo::<8, 16>(v60);
		v62 = v25.checked_div(v18).unwrap_or(0);
		v63 = (v62 as u64);
		v64 = v63.wrapping_mul(v19);
		v65 = add64(v36, splat64(v64 as u64));
		v66 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v64 as u64))) as *const u8, iota(0), 152);
		v67 = clt_r(v61, v66);
		v68 = v67;
		v69 = and_r(v11, v68);
		v70 = bic_r(v11, v69);
		v71 = any(&v70);
		if v71 {
			'b6: {
				v73 = bsl_r(v70, splat(if v8 { u32::MAX } else { 0 }), splat(if v9 { u32::MAX } else { 0 }));
				v74 = v8;
				if v74 {
					v86 = splat(v16 as u32);
					break 'b6;
				} else {
					v80 = v26.checked_div(v18).unwrap_or(0);
					v81 = (v80 as u64);
					v82 = v81.wrapping_mul(v19);
					v83 = add64(v36, splat64(v82 as u64));
					v84 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v82 as u64))) as *const u8, iota(0), 152);
					v86 = v84;
					break 'b6;
				}
			}
			'b9: {
				if v74 {
					v95 = splat(v16 as u32);
					break 'b9;
				} else {
					v89 = v27.checked_div(v18).unwrap_or(0);
					v90 = (v89 as u64);
					v91 = v90.wrapping_mul(v19);
					v92 = add64(v36, splat64(v91 as u64));
					v93 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v91 as u64))) as *const u8, iota(0), 152);
					v95 = v93;
					break 'b9;
				}
			}
			'b12: {
				v96 = mul_r(v37, splat(v18 as u32));
				v97 = cat_w(v95, R([vdupq_n_u32(0); 8]));
				v98 = cat_w(v96, R([vdupq_n_u32(0); 8]));
				v99 = add64(v97, v98);
				if v71 {
					v110 = v99;
					v111 = add64(v35, v110);
					v112 = lda_u32(v111, v70);
					v113 = cat_w(v112, R([vdupq_n_u32(0); 8]));
					v101 = v113;
					break 'b12;
				} else {
					v101 = splat64(v23 as u64);
					break 'b12;
				}
			}
			'b15: {
				v102 = v5.wrapping_shl(v3 as u32);
				v103 = v102.wrapping_sub(v5);
				v104 = and_r(v101, splat64(v103 as u64));
				v105 = lo::<8, 16>(v104);
				v106 = add_r(v96, splat(v18 as u32));
				v107 = cat_w(v106, R([vdupq_n_u32(0); 8]));
				v108 = add64(v97, v107);
				if v71 {
					v120 = v108;
					v121 = add64(v35, v120);
					v122 = lda_u32(v121, v70);
					v123 = cat_w(v122, R([vdupq_n_u32(0); 8]));
					v116 = v123;
					break 'b15;
				} else {
					v116 = splat64(v23 as u64);
					break 'b15;
				}
			}
			'b18: {
				v117 = and_r(v116, splat64(v103 as u64));
				v118 = lo::<8, 16>(v117);
				if v74 {
					v133 = splat(v16 as u32);
					break 'b18;
				} else {
					v127 = v18.checked_div(v18).unwrap_or(0);
					v128 = (v127 as u64);
					v129 = v128.wrapping_mul(v19);
					v130 = add64(v36, splat64(v129 as u64));
					v131 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v129 as u64))) as *const u8, iota(0), 152);
					v133 = v131;
					break 'b18;
				}
			}
			'b23: {
				v134 = add_r(v133, splat(v2 as u32));
				v135 = R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((v22 as u32) % 32) as i32)))));
				v136 = sub_r(v135, v96);
				v137 = clt_r(splat(v18 as u32), v136);
				v138 = v137;
				v139 = bic_r(v70, v138);
				v140 = bsl_r(v139, v136, splat(v18 as u32));
				v141 = R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-(((v22 as u32) % 32) as i32)))));
				v142 = and_r(v141, splat(v1 as u32));
				v143 = ceq_r(v142, splat(v14 as u32));
				v144 = v143;
				v145 = bic_r(v70, v144);
				v146 = any(&v145);
				if v146 {
					'b26: {
						v148 = sub_r(v142, splat(v21 as u32));
						v149 = mul_r(splat(v24 as u32), v148);
						v150 = add_r(v105, v149);
						v151 = clt_r(v150, v118);
						v152 = v151;
						v153 = bic_r(v145, v152);
						v154 = bsl_r(v153, v118, v150);
						v155 = cat_w(v86, R([vdupq_n_u32(0); 8]));
						v156 = cat_w(v154, R([vdupq_n_u32(0); 8]));
						v157 = add64(v155, v156);
						if v146 {
							if v146 {
								v178 = v157;
								v179 = add64(v35, v178);
								v180 = lda_u16(v179, v145);
								v181 = cat_w(v180, R([vdupq_n_u32(0); 8]));
								v171 = v181;
								break 'b26;
							} else {
								v171 = splat64(v23 as u64);
								break 'b26;
							}
						} else {
							v171 = splat64(v23 as u64);
							break 'b26;
						}
					}
					v172 = and_r(v171, splat64(v0 as u64));
					v173 = lo::<8, 16>(v172);
					v174 = bsl_r(v145, v173, splat(v14 as u32));
					v160 = v174;
					break 'b23;
				} else {
					v160 = splat(v14 as u32);
					break 'b23;
				}
			}
			'b31: {
				v161 = mul_r(splat(v24 as u32), v142);
				v162 = add_r(v105, v161);
				v163 = clt_r(v162, v118);
				v164 = v163;
				v165 = bic_r(v70, v164);
				v166 = bsl_r(v165, v118, v162);
				v167 = cat_w(v86, R([vdupq_n_u32(0); 8]));
				v168 = cat_w(v166, R([vdupq_n_u32(0); 8]));
				v169 = add64(v167, v168);
				if v71 {
					if v71 {
						v197 = v169;
						v198 = add64(v35, v197);
						v199 = lda_u16(v198, v70);
						v200 = cat_w(v199, R([vdupq_n_u32(0); 8]));
						v184 = v200;
						break 'b31;
					} else {
						v184 = splat64(v23 as u64);
						break 'b31;
					}
				} else {
					v184 = splat64(v23 as u64);
					break 'b31;
				}
			}
			v185 = and_r(v184, splat64(v0 as u64));
			v186 = lo::<8, 16>(v185);
			v187 = mul_r(splat(v24 as u32), v140);
			v188 = add_r(v105, v187);
			v189 = and_r(v34, splat(v2 as u32));
			v190 = (v28 as u64);
			v191 = cat_w(v189, R([vdupq_n_u32(0); 8]));
			v192 = mul64(v191, splat64(v29 as u64));
			v193 = v192;
			(v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (v70, v160, splat(v17 as u32), splat(v17 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v17 as u32), v160);
			'l32: loop {
				'b37: {
					v213 = any(&v203);
					if v213 {
						v217 = clt_r(v204, v186);
						v218 = v217;
						v219 = and_r(v203, v218);
						v220 = any(&v219);
						if v220 {
							v223 = add_r(v188, v204);
							v224 = clt_r(v223, v118);
							v225 = v224;
							v226 = and_r(v219, v225);
							v227 = bic_r(v219, v225);
							v228 = bsl_r(v226, v223, v205);
							v229 = bsl_r(v227, v118, v228);
							v230 = bsl_r(v219, v229, v206);
							v231 = cat_w(v230, R([vdupq_n_u32(0); 8]));
							v232 = add64(v167, v231);
							v233 = v232;
							v234 = add64(v35, v233);
							v235 = lda_u64(v234, v219);
							v236 = bsl_w(v219, v235, v207);
							v237 = bsl_w(v219, v236, v208);
							v238 = bsl_w(v219, v237, v209);
							v239 = (v190 as u64);
							v240 = orr_r(v238, splat64(v239 as u64));
							v241 = v193;
							v242 = (!v239);
							v243 = and_r(v241, splat64(v242 as u64));
							v244 = sub64(v240, v243);
							v245 = mvn_r(v238);
							v246 = and_r(v245, v241);
							v247 = eor_r(v238, v241);
							v248 = mvn_r(v247);
							v249 = mvn_r(v244);
							v250 = and_r(v248, v249);
							v251 = orr_r(v246, v250);
							v252 = and_r(splat64(v239 as u64), v251);
							v253 = sub_r(v186, v204);
							v254 = cge_r(v253, splat(v22 as u32));
							v255 = v254;
							v256 = and_r(v219, v255);
							v257 = bic_r(v219, v255);
							v258 = bsl_w(v256, v252, v210);
							v259 = mul_r(splat(v22 as u32), v253);
							v260 = cat_w(v259, R([vdupq_n_u32(0); 8]));
							v261 = shlv64(splat64(v5 as u64), and_r(lo::<8, 16>(v260), splat(63)));
							v262 = sub64(v261, splat64(v5 as u64));
							v263 = and_r(v252, v262);
							v264 = bsl_w(v257, v263, v258);
							v265 = v264;
							v266 = v265;
							v267 = { let w0 = l64(v266); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v268 = lo::<8, 16>(v267);
							v269 = bsl_r(v219, v268, v211);
							v270 = add_r(v212, v269);
							v271 = bsl_r(v219, v270, v212);
							if v220 {
								v274 = add_r(v204, splat(v22 as u32));
								v275 = bsl_r(v219, v274, v204);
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
						v285 = splat(v16 as u32);
						break 'b42;
					} else {
						v279 = v16.checked_div(v18).unwrap_or(0);
						v280 = (v279 as u64);
						v281 = v280.wrapping_mul(v19);
						v282 = add64(v36, splat64(v281 as u64));
						v283 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v281 as u64))) as *const u8, iota(0), 152);
						v285 = v283;
						break 'b42;
					}
				}
				'b47: {
					v286 = R(core::array::from_fn(|r| vshlq_u32(v285.0[r], vdupq_n_s32(-(((v16 as u32) % 32) as i32)))));
					v287 = and_r(v286, splat(v30 as u32));
					v288 = sub_r(v140, splat(v21 as u32));
					v289 = mul_r(splat(v24 as u32), v288);
					v290 = add_r(v105, v289);
					v291 = clt_r(v290, v118);
					v292 = v291;
					v293 = bic_r(v70, v292);
					v294 = bsl_r(v293, v118, v290);
					v295 = cat_w(v294, R([vdupq_n_u32(0); 8]));
					v296 = add64(v167, v295);
					if v71 {
						if v71 {
							v328 = v296;
							v329 = add64(v35, v328);
							v330 = lda_u16(v329, v70);
							v331 = cat_w(v330, R([vdupq_n_u32(0); 8]));
							v298 = v331;
							break 'b47;
						} else {
							v298 = splat64(v23 as u64);
							break 'b47;
						}
					} else {
						v298 = splat64(v23 as u64);
						break 'b47;
					}
				}
				'b50: {
					v299 = and_r(v298, splat64(v0 as u64));
					v300 = lo::<8, 16>(v299);
					v301 = add_r(v188, v300);
					v302 = mul_r(v215, v287);
					v303 = add_r(v301, v302);
					v304 = clt_r(v303, v118);
					v305 = v304;
					v306 = bic_r(v70, v305);
					v307 = bsl_r(v306, v118, v303);
					v308 = cat_w(v307, R([vdupq_n_u32(0); 8]));
					v309 = add64(v167, v308);
					v310 = v309;
					v311 = add64(v35, v310);
					v312 = lda_u64(v311, v70);
					v313 = cge_r(v287, splat(v22 as u32));
					v314 = v313;
					v315 = bic_r(v70, v314);
					v316 = (!v6);
					v317 = mul_r(v287, splat(v22 as u32));
					v318 = cat_w(v317, R([vdupq_n_u32(0); 8]));
					v319 = shlv64(splat64(v5 as u64), and_r(lo::<8, 16>(v318), splat(63)));
					v320 = sub64(v319, splat64(v5 as u64));
					v321 = bsl_w(v315, v320, splat64(v316 as u64));
					v322 = and_r(v312, v321);
					v323 = lo::<8, 16>(v322);
					v324 = sub_r(v61, v66);
					if v74 {
						v341 = splat(v16 as u32);
						break 'b50;
					} else {
						v335 = v31.checked_div(v18).unwrap_or(0);
						v336 = (v335 as u64);
						v337 = v336.wrapping_mul(v19);
						v338 = add64(v36, splat64(v337 as u64));
						v339 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v337 as u64))) as *const u8, iota(0), 152);
						v341 = v339;
						break 'b50;
					}
				}
				v342 = mul_r(v324, v341);
				v343 = add_r(v66, v342);
				v344 = add_r(v343, v323);
				v345 = bsl_r(v70, v344, v61);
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
	let mut v0: u64;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: R<16>;
	let mut v13: R<8>;
	let mut v14: R<16>;
	let mut v15: R<16>;
	let mut v16: R<16>;
	let mut v17: R<16>;
	let mut v18: u64;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v21: R<8>;
	let mut v22: u64;
	let mut v23: R<8>;
	let mut v24: bool;
	let mut v26: R<8>;
	let mut v27: u64;
	let mut v28: R<8>;
	let mut v29: R<8>;
	let mut v30: R<8>;
	let mut v31: u64;
	let mut v32: R<8>;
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
	let mut v44: R<16>;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v48: R<16>;
	let mut v49: R<16>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: bool;
	let mut v95: u64;
	let mut v96: R<16>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: bool;
	let mut v54: R<16>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: R<8>;
	let mut v58: R<8>;
	let mut v59: R<8>;
	let mut v60: R<16>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: bool;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<16>;
	let mut v108: R<8>;
	let mut v109: bool;
	let mut v93: R<8>;
	let mut v66: R<8>;
	let mut v67: R<16>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: R<16>;
	let mut v72: R<16>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: R<16>;
	let mut v79: R<8>;
	let mut v80: R<8>;
	let mut v81: u64;
	let mut v82: R<16>;
	let mut v83: R<16>;
	let mut v112: R<8>;
	let mut v113: u64;
	let mut v114: R<8>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v117: u64;
	let mut v118: R<8>;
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
	let mut v138: R<16>;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: R<16>;
	let mut v143: R<16>;
	let mut v144: R<8>;
	let mut v145: R<8>;
	let mut v146: bool;
	let mut v148: R<16>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: R<16>;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: bool;
	let mut v160: R<8>;
	let mut v161: R<16>;
	let mut v162: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: R<16>;
	let mut v166: R<16>;
	let mut v167: R<8>;
	let mut v168: R<8>;
	let mut v169: R<8>;
	let mut v170: R<8>;
	let mut v171: R<8>;
	let mut v172: R<16>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v175: R<16>;
	let mut v176: R<16>;
	'b5: {
		v0 = 32u64;
		v1 = 2u64;
		v2 = 0u64;
		v3 = 1u64;
		v4 = k;
		v5 = a0;
		v6 = 16u64;
		v7 = 0u32;
		v8 = 4294967295u32;
		v9 = 0u64;
		v10 = 1u32;
		v11 = r64(core::array::from_fn(|j| cx.fp as u64 + 0 + j as u64 * 152));
		{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 0).wrapping_add(i[j] as u64 * 152)) }; let f = [(v5 as u64); 32]; let b = bits(&v4); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
		v13 = a1;
		v14 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v15 = add64(v11, splat64(v6 as u64));
		v16 = r64(core::array::from_fn(|j| cx.fp as u64 + 8 + j as u64 * 152));
		v17 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v18 = (((cx.fp as u64 + 8).wrapping_add(first(&v4) as u64 * 152)) as *const u64).read_unaligned();
		v19 = ceq_r(v13, splat(v7 as u32));
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = (v8 as u64);
		v23 = bic_r(v4, v21);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = sub_r(v13, splat(v10 as u32));
				v27 = (((cx.fp as u64 + 0).wrapping_add(first(&v23) as u64 * 152)) as *const u64).read_unaligned();
				v28 = eq64(v14, splat64(v27 as u64));
				v29 = v28;
				v30 = bic_r(v23, v29);
				v31 = (l64(v15)[first(&v23)] as u64);
				v32 = eq64(v15, splat64(v31 as u64));
				v33 = v32;
				v34 = bic_r(v23, v33);
				v35 = orr_r(v30, v34);
				v36 = any(&v35);
				if v36 {
					v39 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, v14, (cx.fp as u64 + 0).wrapping_add(16u64), v18, v7, v26);
					v43 = v39;
					break 'b6;
				} else {
					v41 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, v27, v31, v18, v7, v26);
					v43 = v41;
					break 'b6;
				}
			}
			v44 = and_r(v43, splat64(v3 as u64));
			v45 = eq64(v44, splat64(v2 as u64));
			v46 = v45;
			v47 = and_r(v23, v46);
			v48 = cat_w(v26, R([vdupq_n_u32(0); 8]));
			v49 = bsl_w(v47, v48, splat64(v22 as u64));
			v50 = orr_r(v21, v47);
			v51 = bic_r(v23, v50);
			v52 = any(&v51);
			if v52 {
				v54 = shr64(v43, (v1 as u32) % 64);
				v55 = lo::<8, 16>(v54);
				v56 = sub_r(v55, splat(v10 as u32));
				v57 = cge_r(v56, v13);
				v58 = v57;
				v59 = and_r(v51, v58);
				v60 = bsl_w(v59, splat64(v22 as u64), v49);
				v61 = orr_r(v50, v59);
				v62 = bic_r(v51, v61);
				v63 = any(&v62);
				if v63 {
					v66 = sub_r(v13, v55);
					v67 = and_r(v43, splat64(v1 as u64));
					v68 = ne64(v67, splat64(v2 as u64));
					v69 = v68;
					v70 = and_r(v62, v69);
					v71 = cat_w(v66, R([vdupq_n_u32(0); 8]));
					v72 = bsl_w(v70, v71, v60);
					v73 = orr_r(v61, v70);
					v74 = bic_r(v62, v73);
					v75 = ceq_r(v66, splat(v7 as u32));
					v76 = v75;
					v77 = and_r(v74, v76);
					v78 = bsl_w(v77, splat64(v22 as u64), v72);
					v79 = orr_r(v73, v77);
					v80 = bic_r(v74, v79);
					v81 = v3.wrapping_shl(v0 as u32);
					v82 = orr_r(splat64(v81 as u64), v71);
					v83 = bsl_w(v80, v82, v78);
					(v86, v87, v88, v89, v90) = (v4, v83, splat64(v9 as u64), splat64(v9 as u64), splat64(v9 as u64));
					break 'b5;
				} else {
					(v86, v87, v88, v89, v90) = (v4, v60, splat64(v9 as u64), splat64(v9 as u64), splat64(v9 as u64));
					break 'b5;
				}
			} else {
				(v86, v87, v88, v89, v90) = (v4, v49, splat64(v9 as u64), splat64(v9 as u64), splat64(v9 as u64));
				break 'b5;
			}
		} else {
			(v86, v87, v88, v89, v90) = (v4, splat64(v22 as u64), splat64(v9 as u64), splat64(v9 as u64), splat64(v9 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b13: {
			v91 = any(&v86);
			if v91 {
				v95 = v3.wrapping_shl(v0 as u32);
				v96 = and_r(v87, splat64(v95 as u64));
				v97 = ne64(v96, splat64(v2 as u64));
				v98 = v97;
				v99 = and_r(v86, v98);
				v100 = any(&v99);
				if v100 {
					'b20: {
						v103 = lo::<8, 16>(v87);
						v104 = ceq_r(v103, splat(v7 as u32));
						v105 = v104;
						v106 = and_r(v99, v105);
						v107 = bsl_w(v106, splat64(v22 as u64), v88);
						v108 = bic_r(v99, v106);
						v109 = any(&v108);
						if v109 {
							'b21: {
								v112 = sub_r(v103, splat(v10 as u32));
								v113 = (((cx.fp as u64 + 0).wrapping_add(first(&v108) as u64 * 152)) as *const u64).read_unaligned();
								v114 = eq64(v14, splat64(v113 as u64));
								v115 = v114;
								v116 = bic_r(v108, v115);
								v117 = (l64(v15)[first(&v108)] as u64);
								v118 = eq64(v15, splat64(v117 as u64));
								v119 = v118;
								v120 = bic_r(v108, v119);
								v121 = orr_r(v116, v120);
								v122 = any(&v121);
								if v122 {
									v130 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v108, v14, (cx.fp as u64 + 0).wrapping_add(16u64), v18, v7, v112);
									v131 = bsl_w(v108, v130, v89);
									v136 = v131;
									break 'b21;
								} else {
									v133 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v108, v113, v117, v18, v7, v112);
									v134 = bsl_w(v108, v133, v89);
									v136 = v134;
									break 'b21;
								}
							}
							v137 = bsl_w(v108, v136, v90);
							v138 = and_r(v137, splat64(v3 as u64));
							v139 = eq64(v138, splat64(v2 as u64));
							v140 = v139;
							v141 = and_r(v108, v140);
							v142 = cat_w(v112, R([vdupq_n_u32(0); 8]));
							v143 = bsl_w(v141, v142, v107);
							v144 = orr_r(v106, v141);
							v145 = bic_r(v108, v144);
							v146 = any(&v145);
							if v146 {
								v148 = shr64(v137, (v1 as u32) % 64);
								v149 = lo::<8, 16>(v148);
								v150 = sub_r(v149, splat(v10 as u32));
								v151 = cge_r(v150, v103);
								v152 = v151;
								v153 = and_r(v145, v152);
								v154 = bsl_w(v153, splat64(v22 as u64), v143);
								v155 = orr_r(v144, v153);
								v156 = bic_r(v145, v155);
								v157 = any(&v156);
								if v157 {
									v160 = sub_r(v103, v149);
									v161 = and_r(v137, splat64(v1 as u64));
									v162 = ne64(v161, splat64(v2 as u64));
									v163 = v162;
									v164 = and_r(v156, v163);
									v165 = cat_w(v160, R([vdupq_n_u32(0); 8]));
									v166 = bsl_w(v164, v165, v154);
									v167 = orr_r(v155, v164);
									v168 = bic_r(v156, v167);
									v169 = ceq_r(v160, splat(v7 as u32));
									v170 = v169;
									v171 = and_r(v168, v170);
									v172 = bsl_w(v171, splat64(v22 as u64), v166);
									v173 = orr_r(v167, v171);
									v174 = bic_r(v168, v173);
									v175 = orr_r(splat64(v95 as u64), v165);
									v176 = bsl_w(v174, v175, v172);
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
		v93 = lo::<8, 16>(v87);
		return v93;
	}
}

/// `clif_tape_size`, called.
#[inline(never)]
unsafe fn b23_clif_tape_size(cx: Cx, k: R<8>, a0: u64, a1: u64, a2: u64, a3: R<8>) -> R<8> {
	let mut v0: u64;
	let mut v1: u64;
	let mut v2: R<8>;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: R<8>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v9: R<16>;
	let mut v10: R<16>;
	let mut v11: R<8>;
	let mut v12: R<8>;
	let mut v13: R<8>;
	let mut v14: bool;
	let mut v16: R<16>;
	let mut v17: R<8>;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v21: R<8>;
	let mut v22: R<8>;
	let mut v25: R<8>;
	'b3: {
		v0 = 0u64;
		v1 = 1u64;
		v2 = k;
		v3 = a0;
		v4 = a1;
		v5 = a2;
		v6 = a3;
		v7 = 0u32;
		v8 = 1u32;
		v9 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v3, v4, v5, v7, v6);
		v10 = and_r(v9, splat64(v1 as u64));
		v11 = ne64(v10, splat64(v0 as u64));
		v12 = v11;
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v16 = shr64(v9, (v1 as u32) % 64);
			v17 = lo::<8, 16>(v16);
			v18 = clt_r(v17, splat(v8 as u32));
			v19 = v18;
			v20 = bic_r(v13, v19);
			v21 = bsl_r(v20, v17, splat(v8 as u32));
			v22 = bsl_r(v13, v21, splat(v8 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(v8 as u32);
			break 'b3;
		}
	}
	return v25;
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe fn b24_clif_f16_get(cx: Cx, k: R<8>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<8>) -> R<16> {
	let mut v0: u64;
	let mut v1: u32;
	let mut v2: u32;
	let mut v3: u64;
	let mut v4: u32;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v8: bool;
	let mut v9: bool;
	let mut v10: R<8>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: R<8>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: R<8>;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: R<8>;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: R<8>;
	let mut v56: bool;
	let mut v74: R<8>;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: bool;
	let mut v75: bool;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: u64;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: R<16>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: R<16>;
	let mut v87: R<16>;
	let mut v88: R<16>;
	let mut v89: R<16>;
	let mut v90: R<16>;
	let mut v91: R<16>;
	let mut v92: R<16>;
	let mut v93: R<16>;
	let mut v94: R<16>;
	let mut v95: R<16>;
	let mut v96: R<16>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v110: u32;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v118: R<8>;
	let mut v119: bool;
	let mut v122: R<16>;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v132: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v123: R<16>;
	let mut v133: u32;
	let mut v134: bool;
	let mut v135: R<8>;
	let mut v136: bool;
	let mut v145: u32;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: u32;
	let mut v146: R<8>;
	let mut v147: u64;
	let mut v148: R<16>;
	let mut v149: R<16>;
	let mut v160: R<16>;
	let mut v161: R<16>;
	let mut v162: R<8>;
	let mut v163: R<16>;
	let mut v151: R<16>;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: R<16>;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: R<16>;
	let mut v158: R<16>;
	let mut v172: R<16>;
	let mut v173: R<16>;
	let mut v174: R<8>;
	let mut v175: R<16>;
	let mut v166: R<16>;
	let mut v167: R<16>;
	let mut v168: R<8>;
	let mut v169: R<8>;
	let mut v170: bool;
	let mut v185: u32;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v183: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v194: R<8>;
	let mut v195: R<8>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v198: bool;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v202: R<8>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: u64;
	let mut v208: R<16>;
	let mut v209: R<16>;
	let mut v212: R<8>;
	let mut v223: R<16>;
	let mut v213: R<8>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: u64;
	let mut v220: R<16>;
	let mut v221: R<16>;
	let mut v230: R<16>;
	let mut v231: R<16>;
	let mut v232: R<8>;
	let mut v233: R<16>;
	let mut v224: R<16>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v236: R<16>;
	let mut v249: R<16>;
	let mut v250: R<16>;
	let mut v251: R<8>;
	let mut v252: R<16>;
	let mut v237: R<16>;
	let mut v238: R<8>;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v241: R<8>;
	let mut v242: u64;
	let mut v243: R<16>;
	let mut v244: R<16>;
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
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v272: bool;
	let mut v267: R<8>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v280: R<8>;
	let mut v281: R<8>;
	let mut v282: R<8>;
	let mut v283: R<16>;
	let mut v284: R<16>;
	let mut v285: R<16>;
	let mut v286: R<16>;
	let mut v287: R<16>;
	let mut v288: R<16>;
	let mut v289: R<16>;
	let mut v290: R<16>;
	let mut v291: u64;
	let mut v292: R<16>;
	let mut v293: R<16>;
	let mut v294: u64;
	let mut v295: R<16>;
	let mut v296: R<16>;
	let mut v297: R<16>;
	let mut v298: R<16>;
	let mut v299: R<16>;
	let mut v300: R<16>;
	let mut v301: R<16>;
	let mut v302: R<16>;
	let mut v303: R<16>;
	let mut v304: R<16>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<16>;
	let mut v311: R<8>;
	let mut v312: R<16>;
	let mut v313: R<16>;
	let mut v314: R<16>;
	let mut v315: R<16>;
	let mut v316: R<16>;
	let mut v317: R<16>;
	let mut v318: R<16>;
	let mut v319: R<16>;
	let mut v320: R<8>;
	let mut v321: R<8>;
	let mut v322: R<8>;
	let mut v323: R<8>;
	let mut v326: R<8>;
	let mut v327: R<8>;
	let mut v337: u32;
	let mut v331: u32;
	let mut v332: u64;
	let mut v333: u64;
	let mut v334: u64;
	let mut v335: u32;
	let mut v338: u32;
	let mut v339: u32;
	let mut v340: u32;
	let mut v341: u32;
	let mut v342: R<8>;
	let mut v343: R<8>;
	let mut v344: R<8>;
	let mut v345: R<8>;
	let mut v346: R<8>;
	let mut v347: R<8>;
	let mut v348: R<8>;
	let mut v349: R<16>;
	let mut v350: R<16>;
	let mut v352: R<16>;
	let mut v379: R<16>;
	let mut v380: R<16>;
	let mut v381: R<8>;
	let mut v382: R<16>;
	let mut v353: R<16>;
	let mut v354: R<8>;
	let mut v355: R<8>;
	let mut v356: R<8>;
	let mut v357: R<8>;
	let mut v358: R<8>;
	let mut v359: R<8>;
	let mut v360: R<8>;
	let mut v361: R<8>;
	let mut v362: R<16>;
	let mut v363: R<16>;
	let mut v364: R<16>;
	let mut v365: R<16>;
	let mut v366: R<16>;
	let mut v367: bool;
	let mut v368: R<8>;
	let mut v369: R<8>;
	let mut v370: u32;
	let mut v371: u64;
	let mut v372: u64;
	let mut v373: u64;
	let mut v374: R<16>;
	let mut v375: R<16>;
	'b3: {
		v0 = 65535u64;
		v1 = 3u32;
		v2 = 255u32;
		v3 = 32u64;
		v4 = 1023u32;
		v5 = 1u64;
		v6 = 0u64;
		v7 = 10u32;
		v8 = false;
		v9 = true;
		v10 = k;
		v11 = a0;
		v12 = a1;
		v13 = a3;
		v14 = a4;
		v15 = 16u32;
		v16 = 0u32;
		v17 = 12u32;
		v18 = 0u32;
		v19 = 4u32;
		v20 = 4u64;
		v21 = 15u32;
		v22 = 1u32;
		v23 = 40u32;
		v24 = 20u32;
		v25 = 1024u32;
		v26 = 8u32;
		v27 = 0u64;
		v28 = 2u32;
		v29 = 44u32;
		v30 = 60u32;
		v31 = 9259542123273814144u64;
		v32 = 72340172838076673u64;
		v33 = 31u32;
		v34 = v15.checked_div(v19).unwrap_or(0);
		v35 = (v34 as u64);
		v36 = v35.wrapping_mul(v20);
		v37 = v12.wrapping_add(v36);
		v38 = (((v37 as u64)) as *const u32).read_unaligned();
		v39 = v19.wrapping_mul(v13);
		v40 = v38.wrapping_shr(v39 as u32);
		v41 = (v40 & v21);
		v42 = v22.wrapping_add(v13);
		v43 = R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((v7 as u32) % 32) as i32)))));
		v44 = v23.checked_div(v19).unwrap_or(0);
		v45 = (v44 as u64);
		v46 = v45.wrapping_mul(v20);
		v47 = v12.wrapping_add(v46);
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		v49 = mul_r(v43, splat(v48 as u32));
		v50 = v24.checked_div(v19).unwrap_or(0);
		v51 = (v50 as u64);
		v52 = v51.wrapping_mul(v20);
		v53 = v12.wrapping_add(v52);
		v54 = (((v53 as u64)) as *const u32).read_unaligned();
		v55 = add_r(v49, splat(v54 as u32));
		v56 = (v42 == v16);
		if v56 {
			v74 = v55;
			break 'b3;
		} else {
			'b8: {
				v59 = v19.checked_div(v19).unwrap_or(0);
				v60 = (v59 as u64);
				v61 = v60.wrapping_mul(v20);
				v62 = v12.wrapping_add(v61);
				v63 = (((v62 as u64)) as *const u32).read_unaligned();
				v64 = R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32((((v7 as u32) % 32) as i32)))));
				v65 = sub_r(splat(v63 as u32), v64);
				v66 = clt_r(v65, splat(v25 as u32));
				v67 = v66;
				v68 = bic_r(v10, v67);
				v69 = bsl_r(v68, splat(v25 as u32), v65);
				v70 = v19.wrapping_mul(v42);
				v71 = v24.wrapping_add(v70);
				v72 = (v71 == v17);
				if v72 {
					v110 = v15;
					break 'b8;
				} else {
					v104 = v71.checked_div(v19).unwrap_or(0);
					v105 = (v104 as u64);
					v106 = v105.wrapping_mul(v20);
					v107 = v12.wrapping_add(v106);
					v108 = (((v107 as u64)) as *const u32).read_unaligned();
					v110 = v108;
					break 'b8;
				}
			}
			v111 = mul_r(v69, splat(v110 as u32));
			v112 = add_r(v55, v111);
			v74 = v112;
			break 'b3;
		}
	}
	'b11: {
		v75 = (v41 >= v26);
		v76 = splat(if v75 { u32::MAX } else { 0 });
		v77 = bic_r(v10, v76);
		v78 = (!v6);
		v79 = v41.wrapping_mul(v26);
		v80 = (v79 as u64);
		v81 = v5.wrapping_shl(v80 as u32);
		v82 = v81.wrapping_sub(v5);
		v83 = bsl_w(v77, splat64(v82 as u64), splat64(v78 as u64));
		v84 = and_r(v14, splat(v4 as u32));
		v85 = mul_r(v84, splat(v41 as u32));
		v86 = cat_w(v74, R([vdupq_n_u32(0); 8]));
		v87 = cat_w(v85, R([vdupq_n_u32(0); 8]));
		v88 = add64(v86, v87);
		v89 = v88;
		v90 = v89;
		v91 = v90;
		v92 = add64(splat64(v11 as u64), v91);
		v93 = lda_u64(v92, v10);
		v94 = v93;
		v95 = v94;
		v96 = and_r(v95, v83);
		v97 = eq64(v96, v83);
		v98 = v97;
		v99 = and_r(v10, v98);
		v100 = bic_r(v10, v98);
		v101 = any(&v99);
		if v101 {
			'b12: {
				v114 = v13.wrapping_add(v22);
				v115 = v19.wrapping_mul(v114);
				v116 = v29.wrapping_add(v115);
				v117 = (v116 == v17);
				v118 = bsl_r(v99, splat(if v117 { u32::MAX } else { 0 }), splat(if v9 { u32::MAX } else { 0 }));
				v119 = v117;
				if v119 {
					v132 = v15;
					break 'b12;
				} else {
					v126 = v116.checked_div(v19).unwrap_or(0);
					v127 = (v126 as u64);
					v128 = v127.wrapping_mul(v20);
					v129 = v12.wrapping_add(v128);
					v130 = (((v129 as u64)) as *const u32).read_unaligned();
					v132 = v130;
					break 'b12;
				}
			}
			'b15: {
				v133 = v30.wrapping_add(v115);
				v134 = (v133 == v17);
				v135 = bsl_r(v99, splat(if v134 { u32::MAX } else { 0 }), splat(if v9 { u32::MAX } else { 0 }));
				v136 = v134;
				if v136 {
					v145 = v15;
					break 'b15;
				} else {
					v139 = v133.checked_div(v19).unwrap_or(0);
					v140 = (v139 as u64);
					v141 = v140.wrapping_mul(v20);
					v142 = v12.wrapping_add(v141);
					v143 = (((v142 as u64)) as *const u32).read_unaligned();
					v145 = v143;
					break 'b15;
				}
			}
			'b18: {
				v146 = mul_r(v43, splat(v19 as u32));
				v147 = (v145 as u64);
				v148 = cat_w(v146, R([vdupq_n_u32(0); 8]));
				v149 = add64(splat64(v147 as u64), v148);
				if v101 {
					v160 = v149;
					v161 = add64(splat64(v11 as u64), v160);
					v162 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v99, v146), 1);
					v163 = cat_w(v162, R([vdupq_n_u32(0); 8]));
					v151 = v163;
					break 'b18;
				} else {
					v151 = splat64(v27 as u64);
					break 'b18;
				}
			}
			'b21: {
				v152 = v5.wrapping_shl(v3 as u32);
				v153 = v152.wrapping_sub(v5);
				v154 = and_r(v151, splat64(v153 as u64));
				v155 = lo::<8, 16>(v154);
				v156 = add_r(v146, splat(v19 as u32));
				v157 = cat_w(v156, R([vdupq_n_u32(0); 8]));
				v158 = add64(splat64(v147 as u64), v157);
				if v101 {
					v172 = v158;
					v173 = add64(splat64(v11 as u64), v172);
					v174 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v99, v156), 1);
					v175 = cat_w(v174, R([vdupq_n_u32(0); 8]));
					v166 = v175;
					break 'b21;
				} else {
					v166 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v167 = and_r(v166, splat64(v153 as u64));
				v168 = lo::<8, 16>(v167);
				v169 = bsl_r(v99, splat(if v8 { u32::MAX } else { 0 }), splat(if v9 { u32::MAX } else { 0 }));
				v170 = v8;
				if v170 {
					v185 = v15;
					break 'b24;
				} else {
					v179 = v19.checked_div(v19).unwrap_or(0);
					v180 = (v179 as u64);
					v181 = v180.wrapping_mul(v20);
					v182 = v12.wrapping_add(v181);
					v183 = (((v182 as u64)) as *const u32).read_unaligned();
					v185 = v183;
					break 'b24;
				}
			}
			'b29: {
				v186 = v185.wrapping_add(v2);
				v187 = v186.wrapping_shr(v26 as u32);
				v188 = sub_r(splat(v187 as u32), v146);
				v189 = clt_r(splat(v19 as u32), v188);
				v190 = v189;
				v191 = bic_r(v99, v190);
				v192 = bsl_r(v191, v188, splat(v19 as u32));
				v193 = R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((v26 as u32) % 32) as i32)))));
				v194 = and_r(v193, splat(v1 as u32));
				v195 = ceq_r(v194, splat(v16 as u32));
				v196 = v195;
				v197 = bic_r(v99, v196);
				v198 = any(&v197);
				if v198 {
					'b32: {
						v200 = sub_r(v194, splat(v22 as u32));
						v201 = mul_r(splat(v28 as u32), v200);
						v202 = add_r(v155, v201);
						v203 = clt_r(v202, v168);
						v204 = v203;
						v205 = bic_r(v197, v204);
						v206 = bsl_r(v205, v168, v202);
						v207 = (v132 as u64);
						v208 = cat_w(v206, R([vdupq_n_u32(0); 8]));
						v209 = add64(splat64(v207 as u64), v208);
						if v198 {
							if v198 {
								v230 = v209;
								v231 = add64(splat64(v11 as u64), v230);
								v232 = ld_u16((0u64.wrapping_add((v207 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v197, v206), 1);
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
					v224 = and_r(v223, splat64(v0 as u64));
					v225 = lo::<8, 16>(v224);
					v226 = bsl_r(v197, v225, splat(v16 as u32));
					v212 = v226;
					break 'b29;
				} else {
					v212 = splat(v16 as u32);
					break 'b29;
				}
			}
			'b37: {
				v213 = mul_r(splat(v28 as u32), v194);
				v214 = add_r(v155, v213);
				v215 = clt_r(v214, v168);
				v216 = v215;
				v217 = bic_r(v99, v216);
				v218 = bsl_r(v217, v168, v214);
				v219 = (v132 as u64);
				v220 = cat_w(v218, R([vdupq_n_u32(0); 8]));
				v221 = add64(splat64(v219 as u64), v220);
				if v101 {
					if v101 {
						v249 = v221;
						v250 = add64(splat64(v11 as u64), v249);
						v251 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v99, v218), 1);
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
			v237 = and_r(v236, splat64(v0 as u64));
			v238 = lo::<8, 16>(v237);
			v239 = mul_r(splat(v28 as u32), v192);
			v240 = add_r(v155, v239);
			v241 = and_r(v14, splat(v2 as u32));
			v242 = (v31 as u64);
			v243 = cat_w(v241, R([vdupq_n_u32(0); 8]));
			v244 = mul64(v243, splat64(v32 as u64));
			v245 = v244;
			(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v99, v212, splat(v18 as u32), splat(v18 as u32), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat(v18 as u32), v212);
			'l38: loop {
				'b43: {
					v265 = any(&v255);
					if v265 {
						v269 = clt_r(v256, v238);
						v270 = v269;
						v271 = and_r(v255, v270);
						v272 = any(&v271);
						if v272 {
							v275 = add_r(v240, v256);
							v276 = clt_r(v275, v168);
							v277 = v276;
							v278 = and_r(v271, v277);
							v279 = bic_r(v271, v277);
							v280 = bsl_r(v278, v275, v257);
							v281 = bsl_r(v279, v168, v280);
							v282 = bsl_r(v271, v281, v258);
							v283 = cat_w(v282, R([vdupq_n_u32(0); 8]));
							v284 = add64(splat64(v219 as u64), v283);
							v285 = v284;
							v286 = add64(splat64(v11 as u64), v285);
							v287 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v271, v282), 1);
							v288 = bsl_w(v271, v287, v259);
							v289 = bsl_w(v271, v288, v260);
							v290 = bsl_w(v271, v289, v261);
							v291 = (v242 as u64);
							v292 = orr_r(v290, splat64(v291 as u64));
							v293 = v245;
							v294 = (!v291);
							v295 = and_r(v293, splat64(v294 as u64));
							v296 = sub64(v292, v295);
							v297 = mvn_r(v290);
							v298 = and_r(v297, v293);
							v299 = eor_r(v290, v293);
							v300 = mvn_r(v299);
							v301 = mvn_r(v296);
							v302 = and_r(v300, v301);
							v303 = orr_r(v298, v302);
							v304 = and_r(splat64(v291 as u64), v303);
							v305 = sub_r(v238, v256);
							v306 = cge_r(v305, splat(v26 as u32));
							v307 = v306;
							v308 = and_r(v271, v307);
							v309 = bic_r(v271, v307);
							v310 = bsl_w(v308, v304, v262);
							v311 = mul_r(splat(v26 as u32), v305);
							v312 = cat_w(v311, R([vdupq_n_u32(0); 8]));
							v313 = shlv64(splat64(v5 as u64), and_r(lo::<8, 16>(v312), splat(63)));
							v314 = sub64(v313, splat64(v5 as u64));
							v315 = and_r(v304, v314);
							v316 = bsl_w(v309, v315, v310);
							v317 = v316;
							v318 = v317;
							v319 = { let w0 = l64(v318); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v320 = lo::<8, 16>(v319);
							v321 = bsl_r(v271, v320, v263);
							v322 = add_r(v264, v321);
							v323 = bsl_r(v271, v322, v264);
							if v272 {
								v326 = add_r(v256, splat(v26 as u32));
								v327 = bsl_r(v271, v326, v256);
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
						v337 = v15;
						break 'b48;
					} else {
						v331 = v15.checked_div(v19).unwrap_or(0);
						v332 = (v331 as u64);
						v333 = v332.wrapping_mul(v20);
						v334 = v12.wrapping_add(v333);
						v335 = (((v334 as u64)) as *const u32).read_unaligned();
						v337 = v335;
						break 'b48;
					}
				}
				'b53: {
					v338 = v115.wrapping_add(v15);
					v339 = (v338 & v33);
					v340 = v337.wrapping_shr(v339 as u32);
					v341 = (v340 & v21);
					v342 = sub_r(v192, splat(v22 as u32));
					v343 = mul_r(splat(v28 as u32), v342);
					v344 = add_r(v155, v343);
					v345 = clt_r(v344, v168);
					v346 = v345;
					v347 = bic_r(v99, v346);
					v348 = bsl_r(v347, v168, v344);
					v349 = cat_w(v348, R([vdupq_n_u32(0); 8]));
					v350 = add64(splat64(v219 as u64), v349);
					if v101 {
						if v101 {
							v379 = v350;
							v380 = add64(splat64(v11 as u64), v379);
							v381 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v99, v348), 1);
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
				v353 = and_r(v352, splat64(v0 as u64));
				v354 = lo::<8, 16>(v353);
				v355 = add_r(v240, v354);
				v356 = mul_r(v267, splat(v341 as u32));
				v357 = add_r(v355, v356);
				v358 = clt_r(v357, v168);
				v359 = v358;
				v360 = bic_r(v99, v359);
				v361 = bsl_r(v360, v168, v357);
				v362 = cat_w(v361, R([vdupq_n_u32(0); 8]));
				v363 = add64(splat64(v219 as u64), v362);
				v364 = v363;
				v365 = add64(splat64(v11 as u64), v364);
				v366 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v99, v361), 1);
				v367 = (v341 >= v26);
				v368 = splat(if v367 { u32::MAX } else { 0 });
				v369 = bic_r(v99, v368);
				v370 = v341.wrapping_mul(v26);
				v371 = (v370 as u64);
				v372 = v5.wrapping_shl(v371 as u32);
				v373 = v372.wrapping_sub(v5);
				v374 = bsl_w(v369, splat64(v373 as u64), splat64(v78 as u64));
				v375 = and_r(v366, v374);
				v122 = v375;
				break 'b11;
			}
		} else {
			v122 = splat64(v27 as u64);
			break 'b11;
		}
	}
	v123 = bsl_w(v100, v96, v122);
	return v123;
}

/// `label_leaves`'s chunk of some lanes.
unsafe fn b0_label_leaves_p(cx: Cx, k: R<8>) {
	let mut v0: bool;
	let mut v1: bool;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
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
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: R<8>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: bool;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v64: bool;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u32;
	let mut v71: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v94: R<8>;
	let mut v95: R<16>;
	let mut v96: R<16>;
	let mut v98: R<16>;
	let mut v100: R<16>;
	let mut v102: R<16>;
	let mut v104: R<16>;
	let mut v106: R<16>;
	let mut v108: R<16>;
	let mut v110: R<16>;
	let mut v112: R<16>;
	let mut v114: R<16>;
	let mut v116: R<16>;
	let mut v118: R<16>;
	let mut v120: R<16>;
	let mut v122: R<16>;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: R<16>;
	let mut v133: R<16>;
	let mut v136: bool;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v143: bool;
	let mut v162: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: bool;
	let mut v169: R<8>;
	let mut v170: R<8>;
	let mut v171: R<16>;
	let mut v172: R<16>;
	let mut v173: R<16>;
	let mut v174: R<16>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v177: R<8>;
	let mut v178: R<8>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: R<8>;
	let mut v182: R<8>;
	let mut v183: R<8>;
	let mut v184: R<8>;
	let mut v145: R<16>;
	let mut v146: R<16>;
	let mut v147: R<16>;
	let mut v148: R<16>;
	let mut v149: R<16>;
	let mut v150: R<16>;
	let mut v151: R<8>;
	let mut v152: R<16>;
	let mut v153: R<16>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: R<8>;
	let mut v158: R<8>;
	let mut v159: R<8>;
	let mut v160: bool;
	let mut v187: R<16>;
	let mut v188: u64;
	let mut v189: R<16>;
	let mut v190: u64;
	let mut v191: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: R<8>;
	let mut v198: u64;
	let mut v199: R<8>;
	let mut v200: bool;
	let mut v202: R<16>;
	let mut v206: R<16>;
	let mut v204: bool;
	let mut v207: R<8>;
	let mut v208: R<16>;
	let mut v209: R<16>;
	let mut v211: R<16>;
	let mut v212: R<16>;
	let mut v213: R<16>;
	let mut v214: u64;
	let mut v216: R<16>;
	let mut v218: R<16>;
	let mut v220: R<16>;
	let mut v223: R<16>;
	let mut v224: R<8>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v232: bool;
	let mut v234: R<16>;
	let mut v235: u64;
	let mut v236: u64;
	let mut v237: u32;
	let mut v238: R<8>;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v241: bool;
	let mut v458: R<8>;
	let mut v459: R<16>;
	let mut v460: R<8>;
	let mut v461: R<8>;
	let mut v462: R<8>;
	let mut v463: R<8>;
	let mut v464: R<8>;
	let mut v465: R<8>;
	let mut v466: R<8>;
	let mut v467: bool;
	let mut v244: R<16>;
	let mut v245: R<16>;
	let mut v246: u64;
	let mut v247: R<16>;
	let mut v248: u64;
	let mut v249: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v252: u64;
	let mut v253: R<16>;
	let mut v254: R<8>;
	let mut v257: R<8>;
	let mut v258: R<16>;
	let mut v470: R<8>;
	let mut v471: R<8>;
	let mut v472: R<8>;
	let mut v473: R<8>;
	let mut v474: R<8>;
	let mut v259: R<8>;
	let mut v260: bool;
	let mut v491: bool;
	let mut v262: R<16>;
	let mut v264: bool;
	let mut v477: R<16>;
	let mut v478: u32;
	let mut v479: R<8>;
	let mut v480: R<8>;
	let mut v481: R<8>;
	let mut v482: R<8>;
	let mut v483: R<8>;
	let mut v484: R<8>;
	let mut v485: R<8>;
	let mut v486: R<8>;
	let mut v487: R<8>;
	let mut v488: R<8>;
	let mut v489: R<8>;
	let mut v266: R<16>;
	let mut v267: u64;
	let mut v268: u64;
	let mut v269: u32;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: bool;
	let mut v276: R<16>;
	let mut v277: R<16>;
	let mut v278: u64;
	let mut v279: R<16>;
	let mut v280: u64;
	let mut v281: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v284: u64;
	let mut v285: R<16>;
	let mut v286: R<8>;
	let mut v289: R<8>;
	let mut v290: R<16>;
	let mut v496: u32;
	let mut v513: R<8>;
	let mut v514: R<8>;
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
	let mut v291: R<8>;
	let mut v292: bool;
	let mut v497: R<16>;
	let mut v498: u64;
	let mut v499: u64;
	let mut v500: R<16>;
	let mut v527: bool;
	let mut v294: R<16>;
	let mut v296: bool;
	let mut v505: u32;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v544: R<8>;
	let mut v545: bool;
	let mut v529: R<16>;
	let mut v530: R<8>;
	let mut v531: R<8>;
	let mut v532: R<8>;
	let mut v533: R<8>;
	let mut v534: R<8>;
	let mut v535: R<8>;
	let mut v536: R<8>;
	let mut v537: R<8>;
	let mut v538: R<8>;
	let mut v539: R<8>;
	let mut v540: R<8>;
	let mut v298: R<16>;
	let mut v299: u64;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: R<8>;
	let mut v303: R<8>;
	let mut v304: R<8>;
	let mut v305: bool;
	let mut v508: bool;
	let mut v548: R<8>;
	let mut v549: u64;
	let mut v550: R<8>;
	let mut v551: R<8>;
	let mut v552: R<8>;
	let mut v553: bool;
	let mut v308: R<16>;
	let mut v309: R<16>;
	let mut v310: u64;
	let mut v311: R<16>;
	let mut v312: u64;
	let mut v313: u64;
	let mut v314: u32;
	let mut v315: u64;
	let mut v316: u64;
	let mut v317: R<16>;
	let mut v318: R<8>;
	let mut v321: R<8>;
	let mut v322: R<16>;
	let mut v556: R<16>;
	let mut v557: R<16>;
	let mut v562: R<16>;
	let mut v559: R<16>;
	let mut v560: R<16>;
	let mut v323: R<8>;
	let mut v324: bool;
	let mut v965: u32;
	let mut v966: bool;
	let mut v967: R<8>;
	let mut v968: R<8>;
	let mut v969: i32;
	let mut v970: bool;
	let mut v326: R<16>;
	let mut v328: bool;
	let mut v564: R<8>;
	let mut v565: R<8>;
	let mut v566: R<8>;
	let mut v567: R<8>;
	let mut v568: R<8>;
	let mut v569: R<8>;
	let mut v570: R<8>;
	let mut v571: R<8>;
	let mut v572: R<8>;
	let mut v573: R<8>;
	let mut v574: R<8>;
	let mut v575: R<8>;
	let mut v576: R<8>;
	let mut v577: R<8>;
	let mut v582: R<8>;
	let mut v583: R<8>;
	let mut v584: R<8>;
	let mut v585: R<8>;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v588: R<8>;
	let mut v589: R<8>;
	let mut v590: R<8>;
	let mut v591: R<8>;
	let mut v592: R<8>;
	let mut v950: u32;
	let mut v993: u32;
	let mut v330: R<16>;
	let mut v331: u64;
	let mut v332: u64;
	let mut v333: u32;
	let mut v334: R<8>;
	let mut v335: R<8>;
	let mut v336: R<8>;
	let mut v337: bool;
	let mut v578: u32;
	let mut v579: u32;
	let mut v580: bool;
	let mut v593: R<8>;
	let mut v594: bool;
	let mut v951: u32;
	let mut v952: u32;
	let mut v953: R<8>;
	let mut v954: R<8>;
	let mut v955: R<16>;
	let mut v956: R<16>;
	let mut v957: R<16>;
	let mut v958: R<16>;
	let mut v959: u64;
	let mut v960: u64;
	let mut v961: R<16>;
	let mut v962: R<8>;
	let mut v996: bool;
	let mut v340: R<16>;
	let mut v341: R<16>;
	let mut v342: u64;
	let mut v343: R<16>;
	let mut v344: u64;
	let mut v345: u64;
	let mut v346: u32;
	let mut v347: u64;
	let mut v348: u64;
	let mut v349: R<16>;
	let mut v350: R<8>;
	let mut v353: R<8>;
	let mut v354: R<16>;
	let mut v598: R<8>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: R<8>;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v608: R<8>;
	let mut v609: R<8>;
	let mut v610: R<8>;
	let mut v611: R<8>;
	let mut v612: R<8>;
	let mut v613: R<8>;
	let mut v600: bool;
	let mut v943: R<8>;
	let mut v944: R<8>;
	let mut v975: u32;
	let mut v355: R<8>;
	let mut v356: bool;
	let mut v614: R<8>;
	let mut v615: R<8>;
	let mut v616: bool;
	let mut v618: u64;
	let mut v619: u64;
	let mut v620: u64;
	let mut v621: u32;
	let mut v622: u32;
	let mut v623: u32;
	let mut v624: bool;
	let mut v978: bool;
	let mut v358: R<16>;
	let mut v360: bool;
	let mut v933: R<8>;
	let mut v934: R<8>;
	let mut v627: R<8>;
	let mut v628: R<8>;
	let mut v629: R<8>;
	let mut v630: R<8>;
	let mut v634: R<8>;
	let mut v635: R<8>;
	let mut v636: R<8>;
	let mut v637: R<8>;
	let mut v638: R<8>;
	let mut v639: R<8>;
	let mut v640: R<8>;
	let mut v641: R<8>;
	let mut v642: R<8>;
	let mut v643: R<8>;
	let mut v644: R<8>;
	let mut v645: R<8>;
	let mut v632: bool;
	let mut v981: u32;
	let mut v982: bool;
	let mut v983: R<8>;
	let mut v986: R<8>;
	let mut v362: R<16>;
	let mut v363: u64;
	let mut v364: u64;
	let mut v365: u32;
	let mut v366: R<8>;
	let mut v367: R<8>;
	let mut v368: R<8>;
	let mut v369: bool;
	let mut v937: u32;
	let mut v938: bool;
	let mut v646: bool;
	let mut v648: R<16>;
	let mut v649: R<8>;
	let mut v650: R<8>;
	let mut v651: R<8>;
	let mut v652: R<8>;
	let mut v654: bool;
	let mut v987: R<8>;
	let mut v988: i32;
	let mut v989: bool;
	let mut v372: R<16>;
	let mut v373: R<16>;
	let mut v374: u64;
	let mut v375: R<16>;
	let mut v376: u64;
	let mut v377: u64;
	let mut v378: u32;
	let mut v379: u64;
	let mut v380: u64;
	let mut v381: R<16>;
	let mut v382: R<8>;
	let mut v385: R<8>;
	let mut v386: R<16>;
	let mut v922: R<16>;
	let mut v923: R<16>;
	let mut v924: R<16>;
	let mut v925: R<16>;
	let mut v926: R<8>;
	let mut v927: R<8>;
	let mut v928: R<8>;
	let mut v929: R<8>;
	let mut v656: u32;
	let mut v657: u32;
	let mut v658: R<16>;
	let mut v659: R<8>;
	let mut v660: R<8>;
	let mut v661: R<8>;
	let mut v662: R<8>;
	let mut v663: R<8>;
	let mut v664: R<8>;
	let mut v665: R<8>;
	let mut v666: R<8>;
	let mut v667: R<8>;
	let mut v668: R<8>;
	let mut v669: R<8>;
	let mut v670: R<8>;
	let mut v672: bool;
	let mut v387: R<8>;
	let mut v388: bool;
	let mut v674: u64;
	let mut v675: R<8>;
	let mut v676: R<8>;
	let mut v677: R<8>;
	let mut v678: bool;
	let mut v680: bool;
	let mut v390: R<16>;
	let mut v392: bool;
	let mut v682: R<8>;
	let mut v683: R<8>;
	let mut v688: R<8>;
	let mut v685: R<8>;
	let mut v686: R<8>;
	let mut v692: R<8>;
	let mut v693: u64;
	let mut v694: R<8>;
	let mut v695: R<8>;
	let mut v696: R<8>;
	let mut v697: bool;
	let mut v699: bool;
	let mut v394: R<16>;
	let mut v395: u64;
	let mut v396: u64;
	let mut v397: u32;
	let mut v398: R<8>;
	let mut v399: R<8>;
	let mut v400: R<8>;
	let mut v401: bool;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v701: R<8>;
	let mut v702: R<8>;
	let mut v707: R<8>;
	let mut v704: R<8>;
	let mut v705: R<8>;
	let mut v775: R<8>;
	let mut v776: u64;
	let mut v777: R<8>;
	let mut v778: R<8>;
	let mut v779: R<8>;
	let mut v780: bool;
	let mut v782: bool;
	let mut v404: R<16>;
	let mut v405: R<16>;
	let mut v406: u64;
	let mut v407: R<16>;
	let mut v408: u64;
	let mut v409: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v412: u64;
	let mut v413: R<16>;
	let mut v414: R<8>;
	let mut v417: R<8>;
	let mut v418: R<16>;
	let mut v784: R<8>;
	let mut v785: R<8>;
	let mut v790: R<8>;
	let mut v787: R<8>;
	let mut v788: R<8>;
	let mut v858: u64;
	let mut v859: R<8>;
	let mut v860: R<8>;
	let mut v861: R<8>;
	let mut v862: bool;
	let mut v864: R<8>;
	let mut v876: R<8>;
	let mut v877: R<8>;
	let mut v878: R<8>;
	let mut v879: R<8>;
	let mut v419: R<8>;
	let mut v420: bool;
	let mut v709: R<8>;
	let mut v710: R<8>;
	let mut v715: R<8>;
	let mut v712: R<8>;
	let mut v713: R<8>;
	let mut v866: R<8>;
	let mut v867: R<8>;
	let mut v872: R<8>;
	let mut v869: R<8>;
	let mut v870: R<8>;
	let mut v880: bool;
	let mut v422: R<16>;
	let mut v424: bool;
	let mut v717: R<8>;
	let mut v718: R<8>;
	let mut v719: R<8>;
	let mut v720: R<8>;
	let mut v721: R<8>;
	let mut v722: R<8>;
	let mut v792: R<8>;
	let mut v793: R<8>;
	let mut v798: R<8>;
	let mut v795: R<8>;
	let mut v796: R<8>;
	let mut v873: R<8>;
	let mut v874: R<8>;
	let mut v885: R<16>;
	let mut v886: R<8>;
	let mut v887: R<8>;
	let mut v888: R<8>;
	let mut v889: R<8>;
	let mut v890: R<8>;
	let mut v891: bool;
	let mut v882: R<8>;
	let mut v426: R<16>;
	let mut v427: u64;
	let mut v428: u64;
	let mut v429: u32;
	let mut v430: R<8>;
	let mut v431: R<8>;
	let mut v432: R<8>;
	let mut v433: bool;
	let mut v723: bool;
	let mut v800: R<8>;
	let mut v801: R<8>;
	let mut v802: R<8>;
	let mut v803: R<8>;
	let mut v804: R<8>;
	let mut v805: R<8>;
	let mut v894: R<16>;
	let mut v895: R<16>;
	let mut v896: R<16>;
	let mut v897: R<16>;
	let mut v898: R<8>;
	let mut v899: R<8>;
	let mut v900: R<8>;
	let mut v901: R<8>;
	let mut v902: R<8>;
	let mut v903: R<8>;
	let mut v904: R<8>;
	let mut v905: R<8>;
	let mut v906: R<8>;
	let mut v907: R<8>;
	let mut v908: R<8>;
	let mut v909: R<8>;
	let mut v910: R<8>;
	let mut v911: R<8>;
	let mut v912: R<8>;
	let mut v913: R<8>;
	let mut v914: R<8>;
	let mut v915: bool;
	let mut v883: R<8>;
	let mut v436: R<16>;
	let mut v437: R<16>;
	let mut v438: u64;
	let mut v439: R<16>;
	let mut v440: u64;
	let mut v441: u64;
	let mut v442: u32;
	let mut v443: u64;
	let mut v444: u64;
	let mut v445: R<16>;
	let mut v446: R<8>;
	let mut v449: R<8>;
	let mut v450: R<16>;
	let mut v729: R<8>;
	let mut v730: R<8>;
	let mut v731: R<8>;
	let mut v732: bool;
	let mut v725: R<8>;
	let mut v726: R<8>;
	let mut v806: bool;
	let mut v918: R<8>;
	let mut v919: R<8>;
	let mut v451: R<8>;
	let mut v452: bool;
	let mut v735: u64;
	let mut v736: R<8>;
	let mut v737: R<8>;
	let mut v738: R<8>;
	let mut v739: bool;
	let mut v727: R<8>;
	let mut v812: R<8>;
	let mut v813: R<8>;
	let mut v814: R<8>;
	let mut v815: bool;
	let mut v808: R<8>;
	let mut v809: R<8>;
	let mut v454: R<16>;
	let mut v456: R<16>;
	let mut v742: R<8>;
	let mut v743: R<8>;
	let mut v748: R<8>;
	let mut v745: R<8>;
	let mut v746: R<8>;
	let mut v818: u64;
	let mut v819: R<8>;
	let mut v820: R<8>;
	let mut v821: R<8>;
	let mut v822: bool;
	let mut v810: R<8>;
	let mut v749: R<8>;
	let mut v750: R<8>;
	let mut v751: R<8>;
	let mut v752: R<8>;
	let mut v753: R<8>;
	let mut v754: R<8>;
	let mut v755: R<8>;
	let mut v756: R<8>;
	let mut v757: bool;
	let mut v825: R<8>;
	let mut v826: R<8>;
	let mut v831: R<8>;
	let mut v828: R<8>;
	let mut v829: R<8>;
	let mut v759: u64;
	let mut v760: R<8>;
	let mut v761: R<8>;
	let mut v762: R<8>;
	let mut v763: bool;
	let mut v832: R<8>;
	let mut v833: R<8>;
	let mut v834: R<8>;
	let mut v835: R<8>;
	let mut v836: R<8>;
	let mut v837: R<8>;
	let mut v838: R<8>;
	let mut v839: R<8>;
	let mut v840: bool;
	let mut v766: R<8>;
	let mut v767: R<8>;
	let mut v772: R<8>;
	let mut v769: R<8>;
	let mut v770: R<8>;
	let mut v842: u64;
	let mut v843: R<8>;
	let mut v844: R<8>;
	let mut v845: R<8>;
	let mut v846: bool;
	let mut v773: R<8>;
	let mut v849: R<8>;
	let mut v850: R<8>;
	let mut v855: R<8>;
	let mut v852: R<8>;
	let mut v853: R<8>;
	let mut v856: R<8>;
	'b5: {
		v0 = false;
		v1 = true;
		v2 = 60u64;
		v3 = 52u64;
		v4 = 44u64;
		v5 = 36u64;
		v6 = 28u64;
		v7 = 12u64;
		v8 = 0u64;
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
		v25 = 4u64;
		v26 = 1u32;
		v27 = 2u32;
		v28 = R([vdupq_n_u32(0); 8]);
		v29 = 40u64;
		v30 = 136u64;
		v31 = 63u64;
		v32 = 0u64;
		v33 = 0u32;
		v34 = 0u32;
		v35 = 136u64;
		v36 = 8u64;
		v37 = 32u32;
		v38 = 124u64;
		v39 = 64u64;
		v40 = 16u64;
		v41 = 3u32;
		v42 = 24u64;
		v43 = 32u64;
		v44 = 48u64;
		v45 = 56u64;
		v46 = 72u64;
		v47 = 20u64;
		v48 = 8u32;
		v49 = 255u32;
		v50 = 2u64;
		v51 = 18u32;
		v52 = 4294967295u32;
		v53 = 22u32;
		v54 = 21u32;
		v55 = 19u32;
		v56 = 5u64;
		v57 = false;
		v58 = v13.wrapping_add(v29);
		v59 = (((v58 as u64)) as *const u32).read_unaligned();
		v60 = v13.wrapping_add(v47);
		v61 = (((v60 as u64)) as *const u32).read_unaligned();
		v62 = v13.wrapping_add(v43);
		v63 = (((v62 as u64)) as *const u32).read_unaligned();
		v64 = (v23 != 0);
		if v64 {
			v66 = (if (v33 as usize) < 3 { cx.l.group[(v33 as usize)] } else { 0 }) as u32;
			v67 = (v24 as u64);
			v68 = v67.wrapping_mul(v25);
			v69 = v23.wrapping_add(v68);
			v70 = (((v69 as u64)) as *const u32).read_unaligned();
			v71 = (v66 >= v70);
			if v71 {
				return;
			} else {
				v75 = (if (v26 as usize) < 3 { cx.l.group[(v26 as usize)] } else { 0 }) as u32;
				v76 = v24.wrapping_add(v26);
				v77 = (v76 as u64);
				v78 = v77.wrapping_mul(v25);
				v79 = v23.wrapping_add(v78);
				v80 = (((v79 as u64)) as *const u32).read_unaligned();
				v81 = (v75 >= v80);
				if v81 {
					return;
				} else {
					v84 = (if (v27 as usize) < 3 { cx.l.group[(v27 as usize)] } else { 0 }) as u32;
					v85 = v24.wrapping_add(v27);
					v86 = (v85 as u64);
					v87 = v86.wrapping_mul(v25);
					v88 = v23.wrapping_add(v87);
					v89 = (((v88 as u64)) as *const u32).read_unaligned();
					v90 = (v84 >= v89);
					if v90 {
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
	v95 = r64(core::array::from_fn(|j| cx.fp as u64 + 11776 + j as u64 * 80));
	v96 = r64(core::array::from_fn(|j| cx.fp as u64 + 42240 + j as u64 * 72));
	{ let i = words8(iota(0)); stj_u64(v9, splat64(v14 as u64), |j| (((cx.fp as u64 + 42240)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v98 = r64(core::array::from_fn(|j| cx.fp as u64 + 42248 + j as u64 * 72));
	{ let i = words8(iota(0)); stj_u64(v9, splat64(v15 as u64), |j| (((cx.fp as u64 + 42248)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v100 = r64(core::array::from_fn(|j| cx.fp as u64 + 42256 + j as u64 * 72));
	{ let i = words8(iota(0)); stj_u64(v9, splat64(v16 as u64), |j| (((cx.fp as u64 + 42256)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v102 = r64(core::array::from_fn(|j| cx.fp as u64 + 42264 + j as u64 * 72));
	{ let i = words8(iota(0)); stj_u64(v9, splat64(v17 as u64), |j| (((cx.fp as u64 + 42264)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v104 = r64(core::array::from_fn(|j| cx.fp as u64 + 42272 + j as u64 * 72));
	{ let i = words8(iota(0)); stj_u64(v9, splat64(v18 as u64), |j| (((cx.fp as u64 + 42272)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v106 = r64(core::array::from_fn(|j| cx.fp as u64 + 42280 + j as u64 * 72));
	{ let i = words8(iota(0)); stj_u64(v9, splat64(v19 as u64), |j| (((cx.fp as u64 + 42280)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v108 = r64(core::array::from_fn(|j| cx.fp as u64 + 42288 + j as u64 * 72));
	{ let i = words8(iota(0)); stj_u64(v9, splat64(v20 as u64), |j| (((cx.fp as u64 + 42288)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v110 = r64(core::array::from_fn(|j| cx.fp as u64 + 42296 + j as u64 * 72));
	{ let i = words8(iota(0)); stj_u64(v9, splat64(v21 as u64), |j| (((cx.fp as u64 + 42296)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v112 = r64(core::array::from_fn(|j| cx.fp as u64 + 42304 + j as u64 * 72));
	{ let i = words8(iota(0)); stj_u64(v9, splat64(v22 as u64), |j| (((cx.fp as u64 + 42304)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v114 = r64(core::array::from_fn(|j| cx.fp as u64 + 44544 + j as u64 * 72));
	{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 44544).wrapping_add(i[j] as u64 * 72)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 42240).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v116 = r64(core::array::from_fn(|j| cx.fp as u64 + 16896 + j as u64 * 72));
	{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 16896).wrapping_add(i[j] as u64 * 72)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 44544).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v118 = r64(core::array::from_fn(|j| cx.fp as u64 + 39936 + j as u64 * 72));
	{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 39936).wrapping_add(i[j] as u64 * 72)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 16896).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v120 = r64(core::array::from_fn(|j| cx.fp as u64 + 42752 + j as u64 * 80));
	{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 42752).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 39936).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v122 = r64(core::array::from_fn(|j| cx.fp as u64 + 42824 + j as u64 * 80));
	v123 = (v59 as u64);
	v124 = v123.wrapping_mul(v30);
	v125 = v124.wrapping_add(v31);
	v126 = (!v31);
	v127 = (v125 & v126);
	v128 = (v127 as u64);
	v129 = v10.wrapping_add(v128);
	{ let i = words8(iota(0)); stj_u64(v9, splat64(v129 as u64), |j| (((cx.fp as u64 + 42824)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v131 = r64(core::array::from_fn(|j| cx.fp as u64 + 45568 + j as u64 * 80));
	{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 45568).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 42752).wrapping_add(i[j] as u64 * 80)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 80); } } }
	v133 = r64(core::array::from_fn(|j| cx.fp as u64 + 14336 + j as u64 * 80));
	{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 14336).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 45568).wrapping_add(i[j] as u64 * 80)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 80); } } }
	{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 11776).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 14336).wrapping_add(i[j] as u64 * 80)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 80); } } }
	v136 = (v59 == v33);
	if v136 {
		return;
	} else {
		(v140, v141, v142) = (v9, splat(v59 as u32), splat(v33 as u32));
		'l12: loop {
			'b17: {
				v143 = any(&v140);
				if v143 {
					v162 = sub_r(v141, v142);
					v163 = cgt_r(v162, splat(v26 as u32));
					v164 = v163;
					v165 = and_r(v140, v164);
					v166 = any(&v165);
					if v166 {
						v169 = add_r(v142, v141);
						v170 = R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-1))));
						v171 = cat_w(v170, R([vdupq_n_u32(0); 8]));
						v172 = mul64(v171, splat64(v35 as u64));
						v173 = add64(splat64(v10 as u64), v172);
						v174 = add64(v173, splat64(v36 as u64));
						v175 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v165, v170), 136);
						v176 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32(-5))));
						v177 = mul_r(splat(v27 as u32), v170);
						v178 = add_r(v176, v177);
						v179 = cle_r(v178, v94);
						v180 = v179;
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
			'b20: {
				v145 = cat_w(v142, R([vdupq_n_u32(0); 8]));
				v146 = mul64(v145, splat64(v35 as u64));
				v147 = add64(splat64(v10 as u64), v146);
				v148 = r64(core::array::from_fn(|j| cx.fp as u64 + 24320 + j as u64 * 152));
				v149 = r64(core::array::from_fn(|j| cx.fp as u64 + 44544 + j as u64 * 152));
				v150 = add64(v147, splat64(v38 as u64));
				v151 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v9, v142), 136);
				v152 = add64(v95, splat64(v39 as u64));
				v153 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
				v154 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
				v155 = v154.wrapping_add(v8);
				v156 = (((v155 as u64)) as *const u32).read_unaligned();
				v157 = ceq_r(splat(v156 as u32), v151);
				v158 = v157;
				v159 = and_r(v9, v158);
				v160 = any(&v159);
				if v160 {
					v187 = ld_u64(((cx.fp as u64 + 11776)) as *const u8, iota(0), 80);
					v188 = (((cx.fp as u64 + 11776).wrapping_add(first(&v159) as u64 * 80)) as *const u64).read_unaligned();
					v189 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
					v190 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v159) as u64 * 80)) as *const u64).read_unaligned();
					v191 = v190.wrapping_add(v25);
					v192 = (((v191 as u64)) as *const u32).read_unaligned();
					v193 = (v192 as u64);
					v194 = v188.wrapping_sub(v193);
					(v197, v198) = (v159, v194);
					break 'b20;
				} else {
					(v197, v198) = (v28, v32);
					break 'b20;
				}
			}
			'b23: {
				v199 = bic_r(v9, v197);
				v200 = (v156 == v33);
				if v200 {
					v202 = bsl_w(v199, splat64(v8 as u64), splat64(v198 as u64));
					v206 = v202;
					break 'b23;
				} else {
					v204 = any(&v199);
					if v204 {
						'b32: {
							v234 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
							v235 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v199) as u64 * 80)) as *const u64).read_unaligned();
							v236 = v235.wrapping_add(v36);
							v237 = (((v236 as u64)) as *const u32).read_unaligned();
							v238 = ceq_r(splat(v237 as u32), v151);
							v239 = v238;
							v240 = and_r(v199, v239);
							v241 = any(&v240);
							if v241 {
								v244 = add64(v95, splat64(v36 as u64));
								v245 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(8u64)) as *const u8, iota(0), 80);
								v246 = (((cx.fp as u64 + 11776).wrapping_add(8u64).wrapping_add(first(&v240) as u64 * 80)) as *const u64).read_unaligned();
								v247 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
								v248 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v240) as u64 * 80)) as *const u64).read_unaligned();
								v249 = v248.wrapping_add(v7);
								v250 = (((v249 as u64)) as *const u32).read_unaligned();
								v251 = (v250 as u64);
								v252 = v246.wrapping_sub(v251);
								v253 = bsl_w(v240, splat64(v252 as u64), splat64(v198 as u64));
								v254 = orr_r(v197, v240);
								(v257, v258) = (v254, v253);
								break 'b32;
							} else {
								(v257, v258) = (v197, splat64(v198 as u64));
								break 'b32;
							}
						}
						v259 = bic_r(v199, v257);
						v260 = (v237 == v33);
						if v260 {
							v262 = bsl_w(v259, splat64(v8 as u64), v258);
							v206 = v262;
							break 'b23;
						} else {
							v264 = any(&v259);
							if v264 {
								'b46: {
									v266 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
									v267 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v259) as u64 * 80)) as *const u64).read_unaligned();
									v268 = v267.wrapping_add(v40);
									v269 = (((v268 as u64)) as *const u32).read_unaligned();
									v270 = ceq_r(splat(v269 as u32), v151);
									v271 = v270;
									v272 = and_r(v259, v271);
									v273 = any(&v272);
									if v273 {
										v276 = add64(v95, splat64(v40 as u64));
										v277 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(16u64)) as *const u8, iota(0), 80);
										v278 = (((cx.fp as u64 + 11776).wrapping_add(16u64).wrapping_add(first(&v272) as u64 * 80)) as *const u64).read_unaligned();
										v279 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
										v280 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v272) as u64 * 80)) as *const u64).read_unaligned();
										v281 = v280.wrapping_add(v47);
										v282 = (((v281 as u64)) as *const u32).read_unaligned();
										v283 = (v282 as u64);
										v284 = v278.wrapping_sub(v283);
										v285 = bsl_w(v272, splat64(v284 as u64), v258);
										v286 = orr_r(v257, v272);
										(v289, v290) = (v286, v285);
										break 'b46;
									} else {
										(v289, v290) = (v257, v258);
										break 'b46;
									}
								}
								v291 = bic_r(v259, v289);
								v292 = (v269 == v33);
								if v292 {
									v294 = bsl_w(v291, splat64(v8 as u64), v290);
									v206 = v294;
									break 'b23;
								} else {
									v296 = any(&v291);
									if v296 {
										'b70: {
											v298 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
											v299 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v291) as u64 * 80)) as *const u64).read_unaligned();
											v300 = v299.wrapping_add(v42);
											v301 = (((v300 as u64)) as *const u32).read_unaligned();
											v302 = ceq_r(splat(v301 as u32), v151);
											v303 = v302;
											v304 = and_r(v291, v303);
											v305 = any(&v304);
											if v305 {
												v308 = add64(v95, splat64(v42 as u64));
												v309 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(24u64)) as *const u8, iota(0), 80);
												v310 = (((cx.fp as u64 + 11776).wrapping_add(24u64).wrapping_add(first(&v304) as u64 * 80)) as *const u64).read_unaligned();
												v311 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
												v312 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v304) as u64 * 80)) as *const u64).read_unaligned();
												v313 = v312.wrapping_add(v6);
												v314 = (((v313 as u64)) as *const u32).read_unaligned();
												v315 = (v314 as u64);
												v316 = v310.wrapping_sub(v315);
												v317 = bsl_w(v304, splat64(v316 as u64), v290);
												v318 = orr_r(v289, v304);
												(v321, v322) = (v318, v317);
												break 'b70;
											} else {
												(v321, v322) = (v289, v290);
												break 'b70;
											}
										}
										v323 = bic_r(v291, v321);
										v324 = (v301 == v33);
										if v324 {
											v326 = bsl_w(v323, splat64(v8 as u64), v322);
											v206 = v326;
											break 'b23;
										} else {
											v328 = any(&v323);
											if v328 {
												'b100: {
													v330 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
													v331 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v323) as u64 * 80)) as *const u64).read_unaligned();
													v332 = v331.wrapping_add(v43);
													v333 = (((v332 as u64)) as *const u32).read_unaligned();
													v334 = ceq_r(splat(v333 as u32), v151);
													v335 = v334;
													v336 = and_r(v323, v335);
													v337 = any(&v336);
													if v337 {
														v340 = add64(v95, splat64(v43 as u64));
														v341 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(32u64)) as *const u8, iota(0), 80);
														v342 = (((cx.fp as u64 + 11776).wrapping_add(32u64).wrapping_add(first(&v336) as u64 * 80)) as *const u64).read_unaligned();
														v343 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
														v344 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v336) as u64 * 80)) as *const u64).read_unaligned();
														v345 = v344.wrapping_add(v5);
														v346 = (((v345 as u64)) as *const u32).read_unaligned();
														v347 = (v346 as u64);
														v348 = v342.wrapping_sub(v347);
														v349 = bsl_w(v336, splat64(v348 as u64), v322);
														v350 = orr_r(v321, v336);
														(v353, v354) = (v350, v349);
														break 'b100;
													} else {
														(v353, v354) = (v321, v322);
														break 'b100;
													}
												}
												v355 = bic_r(v323, v353);
												v356 = (v333 == v33);
												if v356 {
													v358 = bsl_w(v355, splat64(v8 as u64), v354);
													v206 = v358;
													break 'b23;
												} else {
													v360 = any(&v355);
													if v360 {
														'b132: {
															v362 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
															v363 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v355) as u64 * 80)) as *const u64).read_unaligned();
															v364 = v363.wrapping_add(v29);
															v365 = (((v364 as u64)) as *const u32).read_unaligned();
															v366 = ceq_r(splat(v365 as u32), v151);
															v367 = v366;
															v368 = and_r(v355, v367);
															v369 = any(&v368);
															if v369 {
																v372 = add64(v95, splat64(v29 as u64));
																v373 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(40u64)) as *const u8, iota(0), 80);
																v374 = (((cx.fp as u64 + 11776).wrapping_add(40u64).wrapping_add(first(&v368) as u64 * 80)) as *const u64).read_unaligned();
																v375 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																v376 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v368) as u64 * 80)) as *const u64).read_unaligned();
																v377 = v376.wrapping_add(v4);
																v378 = (((v377 as u64)) as *const u32).read_unaligned();
																v379 = (v378 as u64);
																v380 = v374.wrapping_sub(v379);
																v381 = bsl_w(v368, splat64(v380 as u64), v354);
																v382 = orr_r(v353, v368);
																(v385, v386) = (v382, v381);
																break 'b132;
															} else {
																(v385, v386) = (v353, v354);
																break 'b132;
															}
														}
														v387 = bic_r(v355, v385);
														v388 = (v365 == v33);
														if v388 {
															v390 = bsl_w(v387, splat64(v8 as u64), v386);
															v206 = v390;
															break 'b23;
														} else {
															v392 = any(&v387);
															if v392 {
																'b155: {
																	v394 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																	v395 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v387) as u64 * 80)) as *const u64).read_unaligned();
																	v396 = v395.wrapping_add(v44);
																	v397 = (((v396 as u64)) as *const u32).read_unaligned();
																	v398 = ceq_r(splat(v397 as u32), v151);
																	v399 = v398;
																	v400 = and_r(v387, v399);
																	v401 = any(&v400);
																	if v401 {
																		v404 = add64(v95, splat64(v44 as u64));
																		v405 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(48u64)) as *const u8, iota(0), 80);
																		v406 = (((cx.fp as u64 + 11776).wrapping_add(48u64).wrapping_add(first(&v400) as u64 * 80)) as *const u64).read_unaligned();
																		v407 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																		v408 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v400) as u64 * 80)) as *const u64).read_unaligned();
																		v409 = v408.wrapping_add(v3);
																		v410 = (((v409 as u64)) as *const u32).read_unaligned();
																		v411 = (v410 as u64);
																		v412 = v406.wrapping_sub(v411);
																		v413 = bsl_w(v400, splat64(v412 as u64), v386);
																		v414 = orr_r(v385, v400);
																		(v417, v418) = (v414, v413);
																		break 'b155;
																	} else {
																		(v417, v418) = (v385, v386);
																		break 'b155;
																	}
																}
																v419 = bic_r(v387, v417);
																v420 = (v397 == v33);
																if v420 {
																	v422 = bsl_w(v419, splat64(v8 as u64), v418);
																	v206 = v422;
																	break 'b23;
																} else {
																	v424 = any(&v419);
																	if v424 {
																		'b184: {
																			v426 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																			v427 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v419) as u64 * 80)) as *const u64).read_unaligned();
																			v428 = v427.wrapping_add(v45);
																			v429 = (((v428 as u64)) as *const u32).read_unaligned();
																			v430 = ceq_r(splat(v429 as u32), v151);
																			v431 = v430;
																			v432 = and_r(v419, v431);
																			v433 = any(&v432);
																			if v433 {
																				v436 = add64(v95, splat64(v45 as u64));
																				v437 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(56u64)) as *const u8, iota(0), 80);
																				v438 = (((cx.fp as u64 + 11776).wrapping_add(56u64).wrapping_add(first(&v432) as u64 * 80)) as *const u64).read_unaligned();
																				v439 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																				v440 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v432) as u64 * 80)) as *const u64).read_unaligned();
																				v441 = v440.wrapping_add(v2);
																				v442 = (((v441 as u64)) as *const u32).read_unaligned();
																				v443 = (v442 as u64);
																				v444 = v438.wrapping_sub(v443);
																				v445 = bsl_w(v432, splat64(v444 as u64), v418);
																				v446 = orr_r(v417, v432);
																				(v449, v450) = (v446, v445);
																				break 'b184;
																			} else {
																				(v449, v450) = (v417, v418);
																				break 'b184;
																			}
																		}
																		v451 = bic_r(v419, v449);
																		v452 = (v429 == v33);
																		if v452 {
																			v454 = bsl_w(v451, splat64(v8 as u64), v450);
																			v206 = v454;
																			break 'b23;
																		} else {
																			v456 = bsl_w(v451, splat64(v8 as u64), v450);
																			v206 = v456;
																			break 'b23;
																		}
																	} else {
																		v206 = v418;
																		break 'b23;
																	}
																}
															} else {
																v206 = v386;
																break 'b23;
															}
														}
													} else {
														v206 = v354;
														break 'b23;
													}
												}
											} else {
												v206 = v322;
												break 'b23;
											}
										}
									} else {
										v206 = v290;
										break 'b23;
									}
								}
							} else {
								v206 = v258;
								break 'b23;
							}
						}
					} else {
						v206 = splat64(v198 as u64);
						break 'b23;
					}
				}
			}
			v207 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v9, v142), 136);
			v208 = cat_w(v207, R([vdupq_n_u32(0); 8]));
			v209 = add64(v206, v208);
			{ let i = words8(iota(0)); stj_u64(v9, v209, |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			v211 = r64(core::array::from_fn(|j| cx.fp as u64 + 44552 + j as u64 * 152));
			v212 = add64(v95, splat64(v46 as u64));
			v213 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(72u64)) as *const u8, iota(0), 80);
			v214 = (((cx.fp as u64 + 11776).wrapping_add(72u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
			{ let i = words8(iota(0)); stj_u64(v9, splat64(v214 as u64), |j| (((cx.fp as u64 + 44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			v216 = add64(v149, splat64(v40 as u64));
			{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 44544).wrapping_add(16u64).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(v142); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v10 as u64)).wrapping_add(i[j] as u64 * 136)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 136); } } }
			v218 = r64(core::array::from_fn(|j| cx.fp as u64 + 49664 + j as u64 * 152));
			{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 49664).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 44544).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
			v220 = r64(core::array::from_fn(|j| cx.fp as u64 + 29184 + j as u64 * 152));
			{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 29184).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 49664).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
			{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 24320).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 29184).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
			v223 = add64(v147, splat64(v36 as u64));
			v224 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v9, v142), 136);
			v225 = R(core::array::from_fn(|r| vshlq_u32(v224.0[r], vdupq_n_s32(-5))));
			v226 = mul_r(splat(v27 as u32), v142);
			v227 = add_r(v225, v226);
			v228 = clt_r(v94, v227);
			v229 = v228;
			v230 = and_r(v9, v229);
			v231 = bic_r(v9, v230);
			v232 = any(&v231);
			if v232 {
				v458 = sub_r(v94, v227);
				v459 = add64(v147, splat64(v25 as u64));
				v460 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v231, v142), 136);
				v461 = mul_r(v458, splat(v37 as u32));
				v462 = cge_r(v461, v460);
				v463 = v462;
				v464 = and_r(v231, v463);
				v465 = orr_r(v230, v464);
				v466 = bic_r(v231, v465);
				v467 = any(&v466);
				if v467 {
					v470 = sub_r(v460, v461);
					v471 = clt_r(splat(v37 as u32), v470);
					v472 = v471;
					v473 = bic_r(v466, v472);
					v474 = bsl_r(v473, v470, splat(v37 as u32));
					if v467 {
						v491 = (v33 < v61);
						if v491 {
							(v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489) = (splat64(v32 as u64), v33, splat(if v57 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32));
							'l41: loop {
								'b48: {
									if v467 {
										v496 = v33;
										'l47: loop {
											v497 = r64(core::array::from_fn(|j| cx.fp as u64 + 35328 + j as u64 * 32));
											v498 = (v496 as u64);
											v499 = v498.wrapping_mul(v25);
											v500 = add64(v497, splat64(v499 as u64));
											{ let i = words8(iota(0)); stj_u32(v466, splat(v33 as u32), |j| (((cx.fp as u64 + 35328).wrapping_add((v499 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v467 {
												v505 = v496.wrapping_add(v26);
												if v467 {
													v508 = (v505 < v48);
													if v508 {
														v496 = v505;
														continue 'l47;
													} else {
														(v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v466, splat(v33 as u32), v477, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489);
														break 'b48;
													}
												} else {
													(v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v466, splat(v33 as u32), v477, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489);
													break 'b48;
												}
											} else {
												(v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v466, splat(v33 as u32), v477, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489);
												break 'b48;
											}
										}
									} else {
										(v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v466, splat(v33 as u32), v477, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489);
										break 'b48;
									}
								}
								'l48: loop {
									'b61: {
										v527 = any(&v513);
										if v527 {
											v542 = clt_r(v514, v474);
											v543 = v542;
											v544 = and_r(v513, v543);
											v545 = any(&v544);
											if v545 {
												'b71: {
													v548 = add_r(v461, v514);
													v549 = (l64(v148)[first(&v544)] as u64);
													v550 = eq64(v148, splat64(v549 as u64));
													v551 = v550;
													v552 = bic_r(v544, v551);
													v553 = any(&v552);
													if v553 {
														v556 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v544, (cx.fp as u64 + 24320), v548);
														v557 = bsl_w(v544, v556, v515);
														v562 = v557;
														break 'b71;
													} else {
														v559 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v544, v549, v548);
														v560 = bsl_w(v544, v559, v515);
														v562 = v560;
														break 'b71;
													}
												}
												'b86: {
													if v545 {
														(v564, v565, v566, v567, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577) = (v544, splat(v33 as u32), v28, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526);
														'l85: loop {
															'b101: {
																v578 = (words8(v565)[first(&v564)] as u32);
																v579 = v478.wrapping_add(v578);
																v580 = (v579 >= v61);
																if v580 {
																	v598 = orr_r(v566, v564);
																	(v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613) = (v598, v567, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577);
																	break 'b101;
																} else {
																	v600 = any(&v564);
																	if v600 {
																		'b118: {
																			v618 = (v579 as u64);
																			v619 = v618.wrapping_mul(v25);
																			v620 = v11.wrapping_add(v619);
																			v621 = (((v620 as u64)) as *const u32).read_unaligned();
																			v622 = (v621 & v49);
																			v623 = v621.wrapping_shr(v48 as u32);
																			v624 = (v622 == v26);
																			if v624 {
																				v627 = lda_u16(v562, v564);
																				v628 = v627;
																				v629 = ceq_r(v628, splat(v623 as u32));
																				v630 = bsl_r(v564, v629, v567);
																				(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v564, v630, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577);
																				break 'b118;
																			} else {
																				v632 = (v622 == v27);
																				if v632 {
																					v648 = add64(v562, splat64(v50 as u64));
																					v649 = lda_u16(v648, v564);
																					v650 = v649;
																					v651 = ceq_r(v650, splat(v623 as u32));
																					v652 = bsl_r(v564, v651, v567);
																					(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v564, v652, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577);
																					break 'b118;
																				} else {
																					v654 = (v622 == v41);
																					if v654 {
																						v656 = (v623 & v49);
																						v657 = v623.wrapping_shr(v48 as u32);
																						v658 = add64(v562, splat64(v25 as u64));
																						v659 = lda_u8(v658, v564);
																						v660 = v659;
																						v661 = and_r(v660, splat(v656 as u32));
																						v662 = ceq_r(v661, splat(v656 as u32));
																						v663 = v662;
																						v664 = and_r(v564, v663);
																						v665 = lda_u8(v658, v664);
																						v666 = v665;
																						v667 = and_r(v666, splat(v657 as u32));
																						v668 = ceq_r(v667, splat(v33 as u32));
																						v669 = and_r(v662, v668);
																						v670 = bsl_r(v564, v669, v567);
																						(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v564, v670, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577);
																						break 'b118;
																					} else {
																						v672 = (v622 == v51);
																						if v672 {
																							'b143: {
																								v674 = (l64(v148)[first(&v564)] as u64);
																								v675 = eq64(v148, splat64(v674 as u64));
																								v676 = v675;
																								v677 = bic_r(v564, v676);
																								v678 = any(&v677);
																								if v678 {
																									v682 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, (cx.fp as u64 + 24320), v548);
																									v683 = bsl_r(v564, v682, v568);
																									v688 = v683;
																									break 'b143;
																								} else {
																									v685 = b14_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, v674, v548);
																									v686 = bsl_r(v564, v685, v568);
																									v688 = v686;
																									break 'b143;
																								}
																							}
																							v689 = cne_r(v688, splat(v52 as u32));
																							v690 = bsl_r(v564, v689, v567);
																							(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v564, v690, v688, v569, v570, v571, v572, v573, v574, v575, v576, v577);
																							break 'b118;
																						} else {
																							v680 = (v622 == v53);
																							if v680 {
																								'b150: {
																									v692 = bsl_r(v564, splat(if v0 { u32::MAX } else { 0 }), v567);
																									v693 = (l64(v148)[first(&v564)] as u64);
																									v694 = eq64(v148, splat64(v693 as u64));
																									v695 = v694;
																									v696 = bic_r(v564, v695);
																									v697 = any(&v696);
																									if v697 {
																										v701 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, (cx.fp as u64 + 24320), v548);
																										v702 = bsl_r(v564, v701, v569);
																										v707 = v702;
																										break 'b150;
																									} else {
																										v704 = b15_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, v693, v548);
																										v705 = bsl_r(v564, v704, v569);
																										v707 = v705;
																										break 'b150;
																									}
																								}
																								'b164: {
																									if v697 {
																										v709 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, (cx.fp as u64 + 24320), v548, v707);
																										v710 = bsl_r(v564, v709, v570);
																										v715 = v710;
																										break 'b164;
																									} else {
																										v712 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, v693, v548, v707);
																										v713 = bsl_r(v564, v712, v570);
																										v715 = v713;
																										break 'b164;
																									}
																								}
																								(v717, v718, v719, v720, v721, v722) = (v564, v715, v571, v692, v28, v572);
																								'l172: loop {
																									'b187: {
																										v723 = any(&v717);
																										if v723 {
																											v729 = cne_r(v718, splat(v52 as u32));
																											v730 = v729;
																											v731 = and_r(v717, v730);
																											v732 = any(&v731);
																											if v732 {
																												'b197: {
																													v735 = (l64(v148)[first(&v731)] as u64);
																													v736 = eq64(v148, splat64(v735 as u64));
																													v737 = v736;
																													v738 = bic_r(v731, v737);
																													v739 = any(&v738);
																													if v739 {
																														v742 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v731, (cx.fp as u64 + 24320), v718);
																														v743 = bsl_r(v731, v742, v719);
																														v748 = v743;
																														break 'b197;
																													} else {
																														v745 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v731, v735, v718);
																														v746 = bsl_r(v731, v745, v719);
																														v748 = v746;
																														break 'b197;
																													}
																												}
																												v749 = and_r(v748, splat(v26 as u32));
																												v750 = cne_r(v749, splat(v33 as u32));
																												v751 = v750;
																												v752 = and_r(v731, v751);
																												v753 = bsl_r(v752, splat(if v1 { u32::MAX } else { 0 }), v720);
																												v754 = orr_r(v721, v752);
																												v755 = bic_r(v731, v754);
																												v756 = bic_r(v755, v465);
																												v757 = any(&v756);
																												if v757 {
																													'b207: {
																														v759 = (l64(v148)[first(&v756)] as u64);
																														v760 = eq64(v148, splat64(v759 as u64));
																														v761 = v760;
																														v762 = bic_r(v756, v761);
																														v763 = any(&v762);
																														if v763 {
																															v766 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v756, (cx.fp as u64 + 24320), v718, v707);
																															v767 = bsl_r(v756, v766, v722);
																															v772 = v767;
																															break 'b207;
																														} else {
																															v769 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v756, v759, v718, v707);
																															v770 = bsl_r(v756, v769, v722);
																															v772 = v770;
																															break 'b207;
																														}
																													}
																													v773 = bsl_r(v756, v772, v718);
																													(v717, v718, v719, v720, v721, v722) = (v756, v773, v748, v753, v754, v772);
																													continue 'l172;
																												} else {
																													(v725, v726) = (v753, v748);
																													break 'b187;
																												}
																											} else {
																												(v725, v726) = (v720, v719);
																												break 'b187;
																											}
																										} else {
																											(v725, v726) = (v720, v719);
																											break 'b187;
																										}
																									}
																									v727 = bic_r(v564, v465);
																									(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v727, v725, v568, v707, v715, v726, v722, v573, v574, v575, v576, v577);
																									break 'b118;
																								}
																							} else {
																								v699 = (v622 == v54);
																								if v699 {
																									'b158: {
																										v775 = bsl_r(v564, splat(if v0 { u32::MAX } else { 0 }), v567);
																										v776 = (l64(v148)[first(&v564)] as u64);
																										v777 = eq64(v148, splat64(v776 as u64));
																										v778 = v777;
																										v779 = bic_r(v564, v778);
																										v780 = any(&v779);
																										if v780 {
																											v784 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, (cx.fp as u64 + 24320), v548);
																											v785 = bsl_r(v564, v784, v573);
																											v790 = v785;
																											break 'b158;
																										} else {
																											v787 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, v776, v548);
																											v788 = bsl_r(v564, v787, v573);
																											v790 = v788;
																											break 'b158;
																										}
																									}
																									'b173: {
																										if v780 {
																											v792 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, (cx.fp as u64 + 24320), v548);
																											v793 = bsl_r(v564, v792, v574);
																											v798 = v793;
																											break 'b173;
																										} else {
																											v795 = b19_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, v776, v548);
																											v796 = bsl_r(v564, v795, v574);
																											v798 = v796;
																											break 'b173;
																										}
																									}
																									(v800, v801, v802, v803, v804, v805) = (v564, v798, v575, v775, v28, v576);
																									'l181: loop {
																										'b196: {
																											v806 = any(&v800);
																											if v806 {
																												v812 = cne_r(v801, splat(v52 as u32));
																												v813 = v812;
																												v814 = and_r(v800, v813);
																												v815 = any(&v814);
																												if v815 {
																													'b202: {
																														v818 = (l64(v148)[first(&v814)] as u64);
																														v819 = eq64(v148, splat64(v818 as u64));
																														v820 = v819;
																														v821 = bic_r(v814, v820);
																														v822 = any(&v821);
																														if v822 {
																															v825 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v814, (cx.fp as u64 + 24320), v801);
																															v826 = bsl_r(v814, v825, v802);
																															v831 = v826;
																															break 'b202;
																														} else {
																															v828 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v814, v818, v801);
																															v829 = bsl_r(v814, v828, v802);
																															v831 = v829;
																															break 'b202;
																														}
																													}
																													v832 = and_r(v831, splat(v26 as u32));
																													v833 = cne_r(v832, splat(v33 as u32));
																													v834 = v833;
																													v835 = and_r(v814, v834);
																													v836 = bsl_r(v835, splat(if v1 { u32::MAX } else { 0 }), v803);
																													v837 = orr_r(v804, v835);
																													v838 = bic_r(v814, v837);
																													v839 = bic_r(v838, v465);
																													v840 = any(&v839);
																													if v840 {
																														'b210: {
																															v842 = (l64(v148)[first(&v839)] as u64);
																															v843 = eq64(v148, splat64(v842 as u64));
																															v844 = v843;
																															v845 = bic_r(v839, v844);
																															v846 = any(&v845);
																															if v846 {
																																v849 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v839, (cx.fp as u64 + 24320), v801, v790);
																																v850 = bsl_r(v839, v849, v805);
																																v855 = v850;
																																break 'b210;
																															} else {
																																v852 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v839, v842, v801, v790);
																																v853 = bsl_r(v839, v852, v805);
																																v855 = v853;
																																break 'b210;
																															}
																														}
																														v856 = bsl_r(v839, v855, v801);
																														(v800, v801, v802, v803, v804, v805) = (v839, v856, v831, v836, v837, v855);
																														continue 'l181;
																													} else {
																														(v808, v809) = (v836, v831);
																														break 'b196;
																													}
																												} else {
																													(v808, v809) = (v803, v802);
																													break 'b196;
																												}
																											} else {
																												(v808, v809) = (v803, v802);
																												break 'b196;
																											}
																										}
																										v810 = bic_r(v564, v465);
																										(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v810, v808, v568, v569, v570, v571, v572, v790, v798, v809, v805, v577);
																										break 'b118;
																									}
																								} else {
																									v782 = (v622 == v55);
																									if v782 {
																										'b167: {
																											v858 = (l64(v148)[first(&v564)] as u64);
																											v859 = eq64(v148, splat64(v858 as u64));
																											v860 = v859;
																											v861 = bic_r(v564, v860);
																											v862 = any(&v861);
																											if v862 {
																												v866 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, (cx.fp as u64 + 24320), v548);
																												v867 = bsl_r(v564, v866, v577);
																												v872 = v867;
																												break 'b167;
																											} else {
																												v869 = b20_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, v858, v548);
																												v870 = bsl_r(v564, v869, v577);
																												v872 = v870;
																												break 'b167;
																											}
																										}
																										v873 = cgt_r(v872, splat(v26 as u32));
																										v874 = bsl_r(v564, v873, v567);
																										(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v564, v874, v568, v569, v570, v571, v572, v573, v574, v575, v576, v872);
																										break 'b118;
																									} else {
																										v864 = bsl_r(v564, splat(if v0 { u32::MAX } else { 0 }), v567);
																										(v876, v877, v878, v879) = (v564, splat(v33 as u32), v864, v28);
																										'l161: loop {
																											'b176: {
																												v880 = any(&v876);
																												if v880 {
																													v885 = add64(v562, splat64(v56 as u64));
																													v886 = lda_u8(v885, v876);
																													v887 = v886;
																													v888 = clt_r(v877, v887);
																													v889 = v888;
																													v890 = and_r(v876, v889);
																													v891 = any(&v890);
																													if v891 {
																														v894 = add64(v562, splat64(v36 as u64));
																														v895 = cat_w(v877, R([vdupq_n_u32(0); 8]));
																														v896 = mul64(v895, splat64(v50 as u64));
																														v897 = add64(v894, v896);
																														v898 = lda_u16(v897, v890);
																														v899 = v898;
																														v900 = ceq_r(v899, splat(v623 as u32));
																														v901 = v900;
																														v902 = and_r(v890, v901);
																														v903 = bsl_r(v902, splat(if v1 { u32::MAX } else { 0 }), v878);
																														v904 = orr_r(v879, v902);
																														v905 = bic_r(v890, v904);
																														v906 = bic_r(v905, v465);
																														v907 = lda_u16(v897, v906);
																														v908 = v907;
																														v909 = cgt_r(v908, splat(v623 as u32));
																														v910 = v909;
																														v911 = and_r(v906, v910);
																														v912 = orr_r(v904, v911);
																														v913 = bic_r(v890, v912);
																														v914 = bic_r(v913, v465);
																														v915 = any(&v914);
																														if v915 {
																															v918 = add_r(v877, splat(v26 as u32));
																															v919 = bsl_r(v914, v918, v877);
																															(v876, v877, v878, v879) = (v914, v919, v903, v912);
																															continue 'l161;
																														} else {
																															v882 = v903;
																															break 'b176;
																														}
																													} else {
																														v882 = v878;
																														break 'b176;
																													}
																												} else {
																													v882 = v878;
																													break 'b176;
																												}
																											}
																											v883 = bic_r(v564, v465);
																											(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v883, v882, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577);
																											break 'b118;
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																		v646 = any(&v634);
																		if v646 {
																			v922 = r64(core::array::from_fn(|j| cx.fp as u64 + 35328 + j as u64 * 32));
																			v923 = cat_w(v565, R([vdupq_n_u32(0); 8]));
																			v924 = mul64(v923, splat64(v25 as u64));
																			v925 = add64(v922, v924);
																			v926 = and_r(v635, splat(1));
																			v927 = R(core::array::from_fn(|r| vshlq_u32(v926.0[r], vreinterpretq_s32_u32(vandq_u32(v514.0[r], vdupq_n_u32(31))))));
																			v928 = lda_u32(v925, v634);
																			v929 = orr_r(v928, v927);
																			sta_u32(v925, v634, v929);
																			(v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613) = (v566, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645);
																			break 'b101;
																		} else {
																			(v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613) = (v566, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645);
																			break 'b101;
																		}
																	} else {
																		(v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613) = (v566, v567, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577);
																		break 'b101;
																	}
																}
															}
															v614 = bic_r(v564, v602);
															v615 = bic_r(v614, v465);
															v616 = any(&v615);
															if v616 {
																v933 = add_r(v565, splat(v26 as u32));
																v934 = bsl_r(v615, v933, v565);
																if v616 {
																	v937 = (words8(v934)[first(&v615)] as u32);
																	v938 = (v937 < v48);
																	if v938 {
																		(v564, v565, v566, v567, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577) = (v615, v934, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613);
																		continue 'l85;
																	} else {
																		(v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613);
																		break 'b86;
																	}
																} else {
																	(v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613);
																	break 'b86;
																}
															} else {
																(v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613);
																break 'b86;
															}
														}
													} else {
														(v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592) = (v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526);
														break 'b86;
													}
												}
												v593 = bic_r(v544, v465);
												v594 = any(&v593);
												if v594 {
													v943 = add_r(v514, splat(v26 as u32));
													v944 = bsl_r(v593, v943, v514);
													(v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v593, v944, v562, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592);
													continue 'l48;
												} else {
													(v529, v530, v531, v532, v533, v534, v535, v536, v537, v538, v539, v540) = (v562, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592);
													break 'b61;
												}
											} else {
												(v529, v530, v531, v532, v533, v534, v535, v536, v537, v538, v539, v540) = (v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526);
												break 'b61;
											}
										} else {
											(v529, v530, v531, v532, v533, v534, v535, v536, v537, v538, v539, v540) = (v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526);
											break 'b61;
										}
									}
									'b74: {
										if v467 {
											if v467 {
												v965 = v478.wrapping_add(v33);
												v966 = (v965 < v61);
												v967 = bsl_r(v466, splat(if v966 { u32::MAX } else { 0 }), splat(if v1 { u32::MAX } else { 0 }));
												v968 = and_r(v967, splat(1));
												v969 = (words8(v968)[first(&v466)] as i32);
												v970 = (v969 != 0);
												if v970 {
													v950 = v33;
													'l87: loop {
														v951 = v478.wrapping_add(v950);
														v952 = v951.wrapping_mul(v63);
														v953 = add_r(splat(v952 as u32), v227);
														v954 = add_r(v953, v458);
														v955 = cat_w(v954, R([vdupq_n_u32(0); 8]));
														v956 = mul64(v955, splat64(v25 as u64));
														v957 = add64(splat64(v12 as u64), v956);
														v958 = r64(core::array::from_fn(|j| cx.fp as u64 + 35328 + j as u64 * 32));
														v959 = (v950 as u64);
														v960 = v959.wrapping_mul(v25);
														v961 = add64(v958, splat64(v960 as u64));
														v962 = ld_u32(((cx.fp as u64 + 35328).wrapping_add((v960 as u64))) as *const u8, iota(0), 32);
														{ let i = words8(v954); stj_u32(v466, v962, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v467 {
															v975 = v950.wrapping_add(v26);
															if v467 {
																'b121: {
																	v978 = (v975 < v48);
																	if v978 {
																		v981 = v478.wrapping_add(v975);
																		v982 = (v981 < v61);
																		v983 = bsl_r(v466, splat(if v982 { u32::MAX } else { 0 }), splat(if v978 { u32::MAX } else { 0 }));
																		v986 = v983;
																		break 'b121;
																	} else {
																		v986 = splat(if v978 { u32::MAX } else { 0 });
																		break 'b121;
																	}
																}
																v987 = and_r(v986, splat(1));
																v988 = (words8(v987)[first(&v466)] as i32);
																v989 = (v988 != 0);
																if v989 {
																	v950 = v975;
																	continue 'l87;
																} else {
																	break 'b74;
																}
															} else {
																break 'b74;
															}
														} else {
															break 'b74;
														}
													}
												} else {
													break 'b74;
												}
											} else {
												break 'b74;
											}
										} else {
											break 'b74;
										}
									}
									if v467 {
										v993 = v478.wrapping_add(v48);
										if v467 {
											v996 = (v993 < v61);
											if v996 {
												(v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489) = (v529, v993, v530, v531, v532, v533, v534, v535, v536, v537, v538, v539, v540);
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
	let mut v0: bool;
	let mut v1: bool;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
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
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: R<8>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: bool;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v64: bool;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u32;
	let mut v71: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v94: R<8>;
	let mut v95: R<16>;
	let mut v96: R<16>;
	let mut v98: R<16>;
	let mut v100: R<16>;
	let mut v102: R<16>;
	let mut v104: R<16>;
	let mut v106: R<16>;
	let mut v108: R<16>;
	let mut v110: R<16>;
	let mut v112: R<16>;
	let mut v114: R<16>;
	let mut v116: R<16>;
	let mut v118: R<16>;
	let mut v120: R<16>;
	let mut v122: R<16>;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: R<16>;
	let mut v133: R<16>;
	let mut v136: bool;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v143: bool;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: bool;
	let mut v170: R<8>;
	let mut v171: R<8>;
	let mut v172: R<16>;
	let mut v173: R<16>;
	let mut v174: R<16>;
	let mut v175: R<16>;
	let mut v176: R<8>;
	let mut v177: R<8>;
	let mut v178: R<8>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: R<8>;
	let mut v182: R<8>;
	let mut v183: R<8>;
	let mut v184: R<8>;
	let mut v185: R<8>;
	let mut v145: R<16>;
	let mut v146: R<16>;
	let mut v147: R<16>;
	let mut v148: R<16>;
	let mut v149: R<16>;
	let mut v150: R<16>;
	let mut v151: R<8>;
	let mut v152: R<16>;
	let mut v153: R<16>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: R<8>;
	let mut v158: R<8>;
	let mut v159: bool;
	let mut v160: R<8>;
	let mut v161: bool;
	let mut v1545: R<16>;
	let mut v1546: u64;
	let mut v1547: R<16>;
	let mut v1548: u64;
	let mut v1549: u64;
	let mut v1550: u32;
	let mut v1551: u64;
	let mut v1552: u64;
	let mut v1553: R<8>;
	let mut v1554: R<16>;
	let mut v1555: R<16>;
	let mut v1557: R<16>;
	let mut v1558: R<16>;
	let mut v1559: R<16>;
	let mut v1560: u64;
	let mut v1562: R<16>;
	let mut v1564: R<16>;
	let mut v1566: R<16>;
	let mut v1569: R<16>;
	let mut v1570: R<8>;
	let mut v1571: R<8>;
	let mut v1572: R<8>;
	let mut v1573: R<8>;
	let mut v1574: R<8>;
	let mut v1575: R<8>;
	let mut v1576: R<8>;
	let mut v1577: bool;
	let mut v188: R<16>;
	let mut v189: u64;
	let mut v190: R<16>;
	let mut v191: u64;
	let mut v192: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v195: u64;
	let mut v198: R<8>;
	let mut v199: u64;
	let mut v1001: R<8>;
	let mut v1002: R<16>;
	let mut v1003: R<8>;
	let mut v1004: R<8>;
	let mut v1005: R<8>;
	let mut v1006: R<8>;
	let mut v1007: R<8>;
	let mut v1008: R<8>;
	let mut v1009: R<8>;
	let mut v1010: bool;
	let mut v200: R<8>;
	let mut v201: bool;
	let mut v1013: R<8>;
	let mut v1014: R<8>;
	let mut v1015: R<8>;
	let mut v1016: R<8>;
	let mut v1017: R<8>;
	let mut v203: R<16>;
	let mut v207: R<16>;
	let mut v205: bool;
	let mut v1034: bool;
	let mut v208: R<8>;
	let mut v209: R<16>;
	let mut v210: R<16>;
	let mut v212: R<16>;
	let mut v213: R<16>;
	let mut v214: R<16>;
	let mut v215: u64;
	let mut v217: R<16>;
	let mut v219: R<16>;
	let mut v221: R<16>;
	let mut v224: R<16>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v232: bool;
	let mut v234: R<16>;
	let mut v235: u64;
	let mut v236: u64;
	let mut v237: u32;
	let mut v238: R<8>;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v241: bool;
	let mut v1020: R<16>;
	let mut v1021: u32;
	let mut v1022: R<8>;
	let mut v1023: R<8>;
	let mut v1024: R<8>;
	let mut v1025: R<8>;
	let mut v1026: R<8>;
	let mut v1027: R<8>;
	let mut v1028: R<8>;
	let mut v1029: R<8>;
	let mut v1030: R<8>;
	let mut v1031: R<8>;
	let mut v1032: R<8>;
	let mut v458: R<8>;
	let mut v459: R<16>;
	let mut v460: R<8>;
	let mut v461: R<8>;
	let mut v462: R<8>;
	let mut v463: R<8>;
	let mut v464: R<8>;
	let mut v465: R<8>;
	let mut v466: R<8>;
	let mut v467: bool;
	let mut v244: R<16>;
	let mut v245: R<16>;
	let mut v246: u64;
	let mut v247: R<16>;
	let mut v248: u64;
	let mut v249: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v252: u64;
	let mut v253: R<16>;
	let mut v254: R<8>;
	let mut v257: R<8>;
	let mut v258: R<16>;
	let mut v470: R<8>;
	let mut v471: R<8>;
	let mut v472: R<8>;
	let mut v473: R<8>;
	let mut v474: R<8>;
	let mut v259: R<8>;
	let mut v260: bool;
	let mut v1039: u32;
	let mut v1056: R<8>;
	let mut v1057: R<8>;
	let mut v1058: R<16>;
	let mut v1059: R<8>;
	let mut v1060: R<8>;
	let mut v1061: R<8>;
	let mut v1062: R<8>;
	let mut v1063: R<8>;
	let mut v1064: R<8>;
	let mut v1065: R<8>;
	let mut v1066: R<8>;
	let mut v1067: R<8>;
	let mut v1068: R<8>;
	let mut v1069: R<8>;
	let mut v491: bool;
	let mut v262: R<16>;
	let mut v264: bool;
	let mut v1040: R<16>;
	let mut v1041: u64;
	let mut v1042: u64;
	let mut v1043: R<16>;
	let mut v1070: bool;
	let mut v477: R<16>;
	let mut v478: u32;
	let mut v479: R<8>;
	let mut v480: R<8>;
	let mut v481: R<8>;
	let mut v482: R<8>;
	let mut v483: R<8>;
	let mut v484: R<8>;
	let mut v485: R<8>;
	let mut v486: R<8>;
	let mut v487: R<8>;
	let mut v488: R<8>;
	let mut v489: R<8>;
	let mut v266: R<16>;
	let mut v267: u64;
	let mut v268: u64;
	let mut v269: u32;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: bool;
	let mut v1048: u32;
	let mut v1085: R<8>;
	let mut v1086: R<8>;
	let mut v1087: R<8>;
	let mut v1088: bool;
	let mut v1072: R<16>;
	let mut v1073: R<8>;
	let mut v1074: R<8>;
	let mut v1075: R<8>;
	let mut v1076: R<8>;
	let mut v1077: R<8>;
	let mut v1078: R<8>;
	let mut v1079: R<8>;
	let mut v1080: R<8>;
	let mut v1081: R<8>;
	let mut v1082: R<8>;
	let mut v1083: R<8>;
	let mut v276: R<16>;
	let mut v277: R<16>;
	let mut v278: u64;
	let mut v279: R<16>;
	let mut v280: u64;
	let mut v281: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v284: u64;
	let mut v285: R<16>;
	let mut v286: R<8>;
	let mut v289: R<8>;
	let mut v290: R<16>;
	let mut v1051: bool;
	let mut v1091: R<8>;
	let mut v1092: u64;
	let mut v1093: R<8>;
	let mut v1094: R<8>;
	let mut v1095: R<8>;
	let mut v1096: bool;
	let mut v496: u32;
	let mut v513: R<8>;
	let mut v514: R<8>;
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
	let mut v291: R<8>;
	let mut v292: bool;
	let mut v1099: R<16>;
	let mut v1100: R<16>;
	let mut v1105: R<16>;
	let mut v1102: R<16>;
	let mut v1103: R<16>;
	let mut v497: R<16>;
	let mut v498: u64;
	let mut v499: u64;
	let mut v500: R<16>;
	let mut v527: bool;
	let mut v294: R<16>;
	let mut v296: bool;
	let mut v1508: u32;
	let mut v1509: bool;
	let mut v1510: R<8>;
	let mut v1511: R<8>;
	let mut v1512: i32;
	let mut v1513: bool;
	let mut v505: u32;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v544: R<8>;
	let mut v545: bool;
	let mut v529: R<16>;
	let mut v530: R<8>;
	let mut v531: R<8>;
	let mut v532: R<8>;
	let mut v533: R<8>;
	let mut v534: R<8>;
	let mut v535: R<8>;
	let mut v536: R<8>;
	let mut v537: R<8>;
	let mut v538: R<8>;
	let mut v539: R<8>;
	let mut v540: R<8>;
	let mut v298: R<16>;
	let mut v299: u64;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: R<8>;
	let mut v303: R<8>;
	let mut v304: R<8>;
	let mut v305: bool;
	let mut v1107: R<8>;
	let mut v1108: R<8>;
	let mut v1109: R<8>;
	let mut v1110: R<8>;
	let mut v1111: R<8>;
	let mut v1112: R<8>;
	let mut v1113: R<8>;
	let mut v1114: R<8>;
	let mut v1115: R<8>;
	let mut v1116: R<8>;
	let mut v1117: R<8>;
	let mut v1118: R<8>;
	let mut v1119: R<8>;
	let mut v1120: R<8>;
	let mut v1125: R<8>;
	let mut v1126: R<8>;
	let mut v1127: R<8>;
	let mut v1128: R<8>;
	let mut v1129: R<8>;
	let mut v1130: R<8>;
	let mut v1131: R<8>;
	let mut v1132: R<8>;
	let mut v1133: R<8>;
	let mut v1134: R<8>;
	let mut v1135: R<8>;
	let mut v1493: u32;
	let mut v1536: u32;
	let mut v508: bool;
	let mut v548: R<8>;
	let mut v549: u64;
	let mut v550: R<8>;
	let mut v551: R<8>;
	let mut v552: R<8>;
	let mut v553: bool;
	let mut v308: R<16>;
	let mut v309: R<16>;
	let mut v310: u64;
	let mut v311: R<16>;
	let mut v312: u64;
	let mut v313: u64;
	let mut v314: u32;
	let mut v315: u64;
	let mut v316: u64;
	let mut v317: R<16>;
	let mut v318: R<8>;
	let mut v321: R<8>;
	let mut v322: R<16>;
	let mut v1121: u32;
	let mut v1122: u32;
	let mut v1123: bool;
	let mut v1136: R<8>;
	let mut v1137: bool;
	let mut v1494: u32;
	let mut v1495: u32;
	let mut v1496: R<8>;
	let mut v1497: R<8>;
	let mut v1498: R<16>;
	let mut v1499: R<16>;
	let mut v1500: R<16>;
	let mut v1501: R<16>;
	let mut v1502: u64;
	let mut v1503: u64;
	let mut v1504: R<16>;
	let mut v1505: R<8>;
	let mut v1539: bool;
	let mut v556: R<16>;
	let mut v557: R<16>;
	let mut v562: R<16>;
	let mut v559: R<16>;
	let mut v560: R<16>;
	let mut v323: R<8>;
	let mut v324: bool;
	let mut v1141: R<8>;
	let mut v1145: R<8>;
	let mut v1146: R<8>;
	let mut v1147: R<8>;
	let mut v1148: R<8>;
	let mut v1149: R<8>;
	let mut v1150: R<8>;
	let mut v1151: R<8>;
	let mut v1152: R<8>;
	let mut v1153: R<8>;
	let mut v1154: R<8>;
	let mut v1155: R<8>;
	let mut v1156: R<8>;
	let mut v1143: bool;
	let mut v1486: R<8>;
	let mut v1487: R<8>;
	let mut v1518: u32;
	let mut v965: u32;
	let mut v966: bool;
	let mut v967: R<8>;
	let mut v968: R<8>;
	let mut v969: i32;
	let mut v970: bool;
	let mut v326: R<16>;
	let mut v328: bool;
	let mut v1157: R<8>;
	let mut v1158: R<8>;
	let mut v1159: bool;
	let mut v1161: u64;
	let mut v1162: u64;
	let mut v1163: u64;
	let mut v1164: u32;
	let mut v1165: u32;
	let mut v1166: u32;
	let mut v1167: bool;
	let mut v1521: bool;
	let mut v564: R<8>;
	let mut v565: R<8>;
	let mut v566: R<8>;
	let mut v567: R<8>;
	let mut v568: R<8>;
	let mut v569: R<8>;
	let mut v570: R<8>;
	let mut v571: R<8>;
	let mut v572: R<8>;
	let mut v573: R<8>;
	let mut v574: R<8>;
	let mut v575: R<8>;
	let mut v576: R<8>;
	let mut v577: R<8>;
	let mut v582: R<8>;
	let mut v583: R<8>;
	let mut v584: R<8>;
	let mut v585: R<8>;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v588: R<8>;
	let mut v589: R<8>;
	let mut v590: R<8>;
	let mut v591: R<8>;
	let mut v592: R<8>;
	let mut v950: u32;
	let mut v993: u32;
	let mut v330: R<16>;
	let mut v331: u64;
	let mut v332: u64;
	let mut v333: u32;
	let mut v334: R<8>;
	let mut v335: R<8>;
	let mut v336: R<8>;
	let mut v337: bool;
	let mut v1476: R<8>;
	let mut v1477: R<8>;
	let mut v1170: R<8>;
	let mut v1171: R<8>;
	let mut v1172: R<8>;
	let mut v1173: R<8>;
	let mut v1177: R<8>;
	let mut v1178: R<8>;
	let mut v1179: R<8>;
	let mut v1180: R<8>;
	let mut v1181: R<8>;
	let mut v1182: R<8>;
	let mut v1183: R<8>;
	let mut v1184: R<8>;
	let mut v1185: R<8>;
	let mut v1186: R<8>;
	let mut v1187: R<8>;
	let mut v1188: R<8>;
	let mut v1175: bool;
	let mut v1524: u32;
	let mut v1525: bool;
	let mut v1526: R<8>;
	let mut v1529: R<8>;
	let mut v578: u32;
	let mut v579: u32;
	let mut v580: bool;
	let mut v593: R<8>;
	let mut v594: bool;
	let mut v951: u32;
	let mut v952: u32;
	let mut v953: R<8>;
	let mut v954: R<8>;
	let mut v955: R<16>;
	let mut v956: R<16>;
	let mut v957: R<16>;
	let mut v958: R<16>;
	let mut v959: u64;
	let mut v960: u64;
	let mut v961: R<16>;
	let mut v962: R<8>;
	let mut v996: bool;
	let mut v340: R<16>;
	let mut v341: R<16>;
	let mut v342: u64;
	let mut v343: R<16>;
	let mut v344: u64;
	let mut v345: u64;
	let mut v346: u32;
	let mut v347: u64;
	let mut v348: u64;
	let mut v349: R<16>;
	let mut v350: R<8>;
	let mut v353: R<8>;
	let mut v354: R<16>;
	let mut v1480: u32;
	let mut v1481: bool;
	let mut v1189: bool;
	let mut v1191: R<16>;
	let mut v1192: R<8>;
	let mut v1193: R<8>;
	let mut v1194: R<8>;
	let mut v1195: R<8>;
	let mut v1197: bool;
	let mut v1530: R<8>;
	let mut v1531: i32;
	let mut v1532: bool;
	let mut v598: R<8>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: R<8>;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v608: R<8>;
	let mut v609: R<8>;
	let mut v610: R<8>;
	let mut v611: R<8>;
	let mut v612: R<8>;
	let mut v613: R<8>;
	let mut v600: bool;
	let mut v943: R<8>;
	let mut v944: R<8>;
	let mut v975: u32;
	let mut v355: R<8>;
	let mut v356: bool;
	let mut v1465: R<16>;
	let mut v1466: R<16>;
	let mut v1467: R<16>;
	let mut v1468: R<16>;
	let mut v1469: R<8>;
	let mut v1470: R<8>;
	let mut v1471: R<8>;
	let mut v1472: R<8>;
	let mut v1199: u32;
	let mut v1200: u32;
	let mut v1201: R<16>;
	let mut v1202: R<8>;
	let mut v1203: R<8>;
	let mut v1204: R<8>;
	let mut v1205: R<8>;
	let mut v1206: R<8>;
	let mut v1207: R<8>;
	let mut v1208: R<8>;
	let mut v1209: R<8>;
	let mut v1210: R<8>;
	let mut v1211: R<8>;
	let mut v1212: R<8>;
	let mut v1213: R<8>;
	let mut v1215: bool;
	let mut v614: R<8>;
	let mut v615: R<8>;
	let mut v616: bool;
	let mut v618: u64;
	let mut v619: u64;
	let mut v620: u64;
	let mut v621: u32;
	let mut v622: u32;
	let mut v623: u32;
	let mut v624: bool;
	let mut v978: bool;
	let mut v358: R<16>;
	let mut v360: bool;
	let mut v1217: u64;
	let mut v1218: R<8>;
	let mut v1219: R<8>;
	let mut v1220: R<8>;
	let mut v1221: bool;
	let mut v1223: bool;
	let mut v933: R<8>;
	let mut v934: R<8>;
	let mut v627: R<8>;
	let mut v628: R<8>;
	let mut v629: R<8>;
	let mut v630: R<8>;
	let mut v634: R<8>;
	let mut v635: R<8>;
	let mut v636: R<8>;
	let mut v637: R<8>;
	let mut v638: R<8>;
	let mut v639: R<8>;
	let mut v640: R<8>;
	let mut v641: R<8>;
	let mut v642: R<8>;
	let mut v643: R<8>;
	let mut v644: R<8>;
	let mut v645: R<8>;
	let mut v632: bool;
	let mut v981: u32;
	let mut v982: bool;
	let mut v983: R<8>;
	let mut v986: R<8>;
	let mut v362: R<16>;
	let mut v363: u64;
	let mut v364: u64;
	let mut v365: u32;
	let mut v366: R<8>;
	let mut v367: R<8>;
	let mut v368: R<8>;
	let mut v369: bool;
	let mut v1225: R<8>;
	let mut v1226: R<8>;
	let mut v1231: R<8>;
	let mut v1228: R<8>;
	let mut v1229: R<8>;
	let mut v1235: R<8>;
	let mut v1236: u64;
	let mut v1237: R<8>;
	let mut v1238: R<8>;
	let mut v1239: R<8>;
	let mut v1240: bool;
	let mut v1242: bool;
	let mut v937: u32;
	let mut v938: bool;
	let mut v646: bool;
	let mut v648: R<16>;
	let mut v649: R<8>;
	let mut v650: R<8>;
	let mut v651: R<8>;
	let mut v652: R<8>;
	let mut v654: bool;
	let mut v987: R<8>;
	let mut v988: i32;
	let mut v989: bool;
	let mut v372: R<16>;
	let mut v373: R<16>;
	let mut v374: u64;
	let mut v375: R<16>;
	let mut v376: u64;
	let mut v377: u64;
	let mut v378: u32;
	let mut v379: u64;
	let mut v380: u64;
	let mut v381: R<16>;
	let mut v382: R<8>;
	let mut v385: R<8>;
	let mut v386: R<16>;
	let mut v1232: R<8>;
	let mut v1233: R<8>;
	let mut v1244: R<8>;
	let mut v1245: R<8>;
	let mut v1250: R<8>;
	let mut v1247: R<8>;
	let mut v1248: R<8>;
	let mut v1318: R<8>;
	let mut v1319: u64;
	let mut v1320: R<8>;
	let mut v1321: R<8>;
	let mut v1322: R<8>;
	let mut v1323: bool;
	let mut v1325: bool;
	let mut v922: R<16>;
	let mut v923: R<16>;
	let mut v924: R<16>;
	let mut v925: R<16>;
	let mut v926: R<8>;
	let mut v927: R<8>;
	let mut v928: R<8>;
	let mut v929: R<8>;
	let mut v656: u32;
	let mut v657: u32;
	let mut v658: R<16>;
	let mut v659: R<8>;
	let mut v660: R<8>;
	let mut v661: R<8>;
	let mut v662: R<8>;
	let mut v663: R<8>;
	let mut v664: R<8>;
	let mut v665: R<8>;
	let mut v666: R<8>;
	let mut v667: R<8>;
	let mut v668: R<8>;
	let mut v669: R<8>;
	let mut v670: R<8>;
	let mut v672: bool;
	let mut v387: R<8>;
	let mut v388: bool;
	let mut v1327: R<8>;
	let mut v1328: R<8>;
	let mut v1333: R<8>;
	let mut v1330: R<8>;
	let mut v1331: R<8>;
	let mut v1401: u64;
	let mut v1402: R<8>;
	let mut v1403: R<8>;
	let mut v1404: R<8>;
	let mut v1405: bool;
	let mut v1407: R<8>;
	let mut v1419: R<8>;
	let mut v1420: R<8>;
	let mut v1421: R<8>;
	let mut v1422: R<8>;
	let mut v674: u64;
	let mut v675: R<8>;
	let mut v676: R<8>;
	let mut v677: R<8>;
	let mut v678: bool;
	let mut v680: bool;
	let mut v390: R<16>;
	let mut v392: bool;
	let mut v1252: R<8>;
	let mut v1253: R<8>;
	let mut v1258: R<8>;
	let mut v1255: R<8>;
	let mut v1256: R<8>;
	let mut v1409: R<8>;
	let mut v1410: R<8>;
	let mut v1415: R<8>;
	let mut v1412: R<8>;
	let mut v1413: R<8>;
	let mut v1423: bool;
	let mut v682: R<8>;
	let mut v683: R<8>;
	let mut v688: R<8>;
	let mut v685: R<8>;
	let mut v686: R<8>;
	let mut v692: R<8>;
	let mut v693: u64;
	let mut v694: R<8>;
	let mut v695: R<8>;
	let mut v696: R<8>;
	let mut v697: bool;
	let mut v699: bool;
	let mut v394: R<16>;
	let mut v395: u64;
	let mut v396: u64;
	let mut v397: u32;
	let mut v398: R<8>;
	let mut v399: R<8>;
	let mut v400: R<8>;
	let mut v401: bool;
	let mut v1260: R<8>;
	let mut v1261: R<8>;
	let mut v1262: R<8>;
	let mut v1263: R<8>;
	let mut v1264: R<8>;
	let mut v1265: R<8>;
	let mut v1335: R<8>;
	let mut v1336: R<8>;
	let mut v1341: R<8>;
	let mut v1338: R<8>;
	let mut v1339: R<8>;
	let mut v1416: R<8>;
	let mut v1417: R<8>;
	let mut v1428: R<16>;
	let mut v1429: R<8>;
	let mut v1430: R<8>;
	let mut v1431: R<8>;
	let mut v1432: R<8>;
	let mut v1433: R<8>;
	let mut v1434: bool;
	let mut v1425: R<8>;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v701: R<8>;
	let mut v702: R<8>;
	let mut v707: R<8>;
	let mut v704: R<8>;
	let mut v705: R<8>;
	let mut v775: R<8>;
	let mut v776: u64;
	let mut v777: R<8>;
	let mut v778: R<8>;
	let mut v779: R<8>;
	let mut v780: bool;
	let mut v782: bool;
	let mut v404: R<16>;
	let mut v405: R<16>;
	let mut v406: u64;
	let mut v407: R<16>;
	let mut v408: u64;
	let mut v409: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v412: u64;
	let mut v413: R<16>;
	let mut v414: R<8>;
	let mut v417: R<8>;
	let mut v418: R<16>;
	let mut v1266: bool;
	let mut v1343: R<8>;
	let mut v1344: R<8>;
	let mut v1345: R<8>;
	let mut v1346: R<8>;
	let mut v1347: R<8>;
	let mut v1348: R<8>;
	let mut v1437: R<16>;
	let mut v1438: R<16>;
	let mut v1439: R<16>;
	let mut v1440: R<16>;
	let mut v1441: R<8>;
	let mut v1442: R<8>;
	let mut v1443: R<8>;
	let mut v1444: R<8>;
	let mut v1445: R<8>;
	let mut v1446: R<8>;
	let mut v1447: R<8>;
	let mut v1448: R<8>;
	let mut v1449: R<8>;
	let mut v1450: R<8>;
	let mut v1451: R<8>;
	let mut v1452: R<8>;
	let mut v1453: R<8>;
	let mut v1454: R<8>;
	let mut v1455: R<8>;
	let mut v1456: R<8>;
	let mut v1457: R<8>;
	let mut v1458: bool;
	let mut v1426: R<8>;
	let mut v784: R<8>;
	let mut v785: R<8>;
	let mut v790: R<8>;
	let mut v787: R<8>;
	let mut v788: R<8>;
	let mut v858: u64;
	let mut v859: R<8>;
	let mut v860: R<8>;
	let mut v861: R<8>;
	let mut v862: bool;
	let mut v864: R<8>;
	let mut v876: R<8>;
	let mut v877: R<8>;
	let mut v878: R<8>;
	let mut v879: R<8>;
	let mut v419: R<8>;
	let mut v420: bool;
	let mut v1272: R<8>;
	let mut v1273: R<8>;
	let mut v1274: R<8>;
	let mut v1275: bool;
	let mut v1268: R<8>;
	let mut v1269: R<8>;
	let mut v1349: bool;
	let mut v1461: R<8>;
	let mut v1462: R<8>;
	let mut v709: R<8>;
	let mut v710: R<8>;
	let mut v715: R<8>;
	let mut v712: R<8>;
	let mut v713: R<8>;
	let mut v866: R<8>;
	let mut v867: R<8>;
	let mut v872: R<8>;
	let mut v869: R<8>;
	let mut v870: R<8>;
	let mut v880: bool;
	let mut v422: R<16>;
	let mut v424: bool;
	let mut v1278: u64;
	let mut v1279: R<8>;
	let mut v1280: R<8>;
	let mut v1281: R<8>;
	let mut v1282: bool;
	let mut v1270: R<8>;
	let mut v1355: R<8>;
	let mut v1356: R<8>;
	let mut v1357: R<8>;
	let mut v1358: bool;
	let mut v1351: R<8>;
	let mut v1352: R<8>;
	let mut v717: R<8>;
	let mut v718: R<8>;
	let mut v719: R<8>;
	let mut v720: R<8>;
	let mut v721: R<8>;
	let mut v722: R<8>;
	let mut v792: R<8>;
	let mut v793: R<8>;
	let mut v798: R<8>;
	let mut v795: R<8>;
	let mut v796: R<8>;
	let mut v873: R<8>;
	let mut v874: R<8>;
	let mut v885: R<16>;
	let mut v886: R<8>;
	let mut v887: R<8>;
	let mut v888: R<8>;
	let mut v889: R<8>;
	let mut v890: R<8>;
	let mut v891: bool;
	let mut v882: R<8>;
	let mut v426: R<16>;
	let mut v427: u64;
	let mut v428: u64;
	let mut v429: u32;
	let mut v430: R<8>;
	let mut v431: R<8>;
	let mut v432: R<8>;
	let mut v433: bool;
	let mut v1285: R<8>;
	let mut v1286: R<8>;
	let mut v1291: R<8>;
	let mut v1288: R<8>;
	let mut v1289: R<8>;
	let mut v1361: u64;
	let mut v1362: R<8>;
	let mut v1363: R<8>;
	let mut v1364: R<8>;
	let mut v1365: bool;
	let mut v1353: R<8>;
	let mut v723: bool;
	let mut v800: R<8>;
	let mut v801: R<8>;
	let mut v802: R<8>;
	let mut v803: R<8>;
	let mut v804: R<8>;
	let mut v805: R<8>;
	let mut v894: R<16>;
	let mut v895: R<16>;
	let mut v896: R<16>;
	let mut v897: R<16>;
	let mut v898: R<8>;
	let mut v899: R<8>;
	let mut v900: R<8>;
	let mut v901: R<8>;
	let mut v902: R<8>;
	let mut v903: R<8>;
	let mut v904: R<8>;
	let mut v905: R<8>;
	let mut v906: R<8>;
	let mut v907: R<8>;
	let mut v908: R<8>;
	let mut v909: R<8>;
	let mut v910: R<8>;
	let mut v911: R<8>;
	let mut v912: R<8>;
	let mut v913: R<8>;
	let mut v914: R<8>;
	let mut v915: bool;
	let mut v883: R<8>;
	let mut v436: R<16>;
	let mut v437: R<16>;
	let mut v438: u64;
	let mut v439: R<16>;
	let mut v440: u64;
	let mut v441: u64;
	let mut v442: u32;
	let mut v443: u64;
	let mut v444: u64;
	let mut v445: R<16>;
	let mut v446: R<8>;
	let mut v449: R<8>;
	let mut v450: R<16>;
	let mut v1292: R<8>;
	let mut v1293: R<8>;
	let mut v1294: R<8>;
	let mut v1295: R<8>;
	let mut v1296: R<8>;
	let mut v1297: R<8>;
	let mut v1298: R<8>;
	let mut v1299: R<8>;
	let mut v1300: bool;
	let mut v1368: R<8>;
	let mut v1369: R<8>;
	let mut v1374: R<8>;
	let mut v1371: R<8>;
	let mut v1372: R<8>;
	let mut v729: R<8>;
	let mut v730: R<8>;
	let mut v731: R<8>;
	let mut v732: bool;
	let mut v725: R<8>;
	let mut v726: R<8>;
	let mut v806: bool;
	let mut v918: R<8>;
	let mut v919: R<8>;
	let mut v451: R<8>;
	let mut v452: bool;
	let mut v1302: u64;
	let mut v1303: R<8>;
	let mut v1304: R<8>;
	let mut v1305: R<8>;
	let mut v1306: bool;
	let mut v1375: R<8>;
	let mut v1376: R<8>;
	let mut v1377: R<8>;
	let mut v1378: R<8>;
	let mut v1379: R<8>;
	let mut v1380: R<8>;
	let mut v1381: R<8>;
	let mut v1382: R<8>;
	let mut v1383: bool;
	let mut v735: u64;
	let mut v736: R<8>;
	let mut v737: R<8>;
	let mut v738: R<8>;
	let mut v739: bool;
	let mut v727: R<8>;
	let mut v812: R<8>;
	let mut v813: R<8>;
	let mut v814: R<8>;
	let mut v815: bool;
	let mut v808: R<8>;
	let mut v809: R<8>;
	let mut v454: R<16>;
	let mut v456: R<16>;
	let mut v1309: R<8>;
	let mut v1310: R<8>;
	let mut v1315: R<8>;
	let mut v1312: R<8>;
	let mut v1313: R<8>;
	let mut v1385: u64;
	let mut v1386: R<8>;
	let mut v1387: R<8>;
	let mut v1388: R<8>;
	let mut v1389: bool;
	let mut v742: R<8>;
	let mut v743: R<8>;
	let mut v748: R<8>;
	let mut v745: R<8>;
	let mut v746: R<8>;
	let mut v818: u64;
	let mut v819: R<8>;
	let mut v820: R<8>;
	let mut v821: R<8>;
	let mut v822: bool;
	let mut v810: R<8>;
	let mut v1316: R<8>;
	let mut v1392: R<8>;
	let mut v1393: R<8>;
	let mut v1398: R<8>;
	let mut v1395: R<8>;
	let mut v1396: R<8>;
	let mut v749: R<8>;
	let mut v750: R<8>;
	let mut v751: R<8>;
	let mut v752: R<8>;
	let mut v753: R<8>;
	let mut v754: R<8>;
	let mut v755: R<8>;
	let mut v756: R<8>;
	let mut v757: bool;
	let mut v825: R<8>;
	let mut v826: R<8>;
	let mut v831: R<8>;
	let mut v828: R<8>;
	let mut v829: R<8>;
	let mut v1399: R<8>;
	let mut v759: u64;
	let mut v760: R<8>;
	let mut v761: R<8>;
	let mut v762: R<8>;
	let mut v763: bool;
	let mut v832: R<8>;
	let mut v833: R<8>;
	let mut v834: R<8>;
	let mut v835: R<8>;
	let mut v836: R<8>;
	let mut v837: R<8>;
	let mut v838: R<8>;
	let mut v839: R<8>;
	let mut v840: bool;
	let mut v766: R<8>;
	let mut v767: R<8>;
	let mut v772: R<8>;
	let mut v769: R<8>;
	let mut v770: R<8>;
	let mut v842: u64;
	let mut v843: R<8>;
	let mut v844: R<8>;
	let mut v845: R<8>;
	let mut v846: bool;
	let mut v773: R<8>;
	let mut v849: R<8>;
	let mut v850: R<8>;
	let mut v855: R<8>;
	let mut v852: R<8>;
	let mut v853: R<8>;
	let mut v856: R<8>;
	'b5: {
		v0 = false;
		v1 = true;
		v2 = 60u64;
		v3 = 52u64;
		v4 = 44u64;
		v5 = 36u64;
		v6 = 28u64;
		v7 = 12u64;
		v8 = 0u64;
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
		v25 = 4u64;
		v26 = 1u32;
		v27 = 2u32;
		v28 = R([vdupq_n_u32(0); 8]);
		v29 = 40u64;
		v30 = 136u64;
		v31 = 63u64;
		v32 = 0u64;
		v33 = 0u32;
		v34 = 0u32;
		v35 = 136u64;
		v36 = 8u64;
		v37 = 32u32;
		v38 = 124u64;
		v39 = 64u64;
		v40 = 16u64;
		v41 = 3u32;
		v42 = 24u64;
		v43 = 32u64;
		v44 = 48u64;
		v45 = 56u64;
		v46 = 72u64;
		v47 = 20u64;
		v48 = 8u32;
		v49 = 255u32;
		v50 = 2u64;
		v51 = 18u32;
		v52 = 4294967295u32;
		v53 = 22u32;
		v54 = 21u32;
		v55 = 19u32;
		v56 = 5u64;
		v57 = false;
		v58 = v13.wrapping_add(v29);
		v59 = (((v58 as u64)) as *const u32).read_unaligned();
		v60 = v13.wrapping_add(v47);
		v61 = (((v60 as u64)) as *const u32).read_unaligned();
		v62 = v13.wrapping_add(v43);
		v63 = (((v62 as u64)) as *const u32).read_unaligned();
		v64 = (v23 != 0);
		if v64 {
			v66 = (if (v33 as usize) < 3 { cx.l.group[(v33 as usize)] } else { 0 }) as u32;
			v67 = (v24 as u64);
			v68 = v67.wrapping_mul(v25);
			v69 = v23.wrapping_add(v68);
			v70 = (((v69 as u64)) as *const u32).read_unaligned();
			v71 = (v66 >= v70);
			if v71 {
				return;
			} else {
				v75 = (if (v26 as usize) < 3 { cx.l.group[(v26 as usize)] } else { 0 }) as u32;
				v76 = v24.wrapping_add(v26);
				v77 = (v76 as u64);
				v78 = v77.wrapping_mul(v25);
				v79 = v23.wrapping_add(v78);
				v80 = (((v79 as u64)) as *const u32).read_unaligned();
				v81 = (v75 >= v80);
				if v81 {
					return;
				} else {
					v84 = (if (v27 as usize) < 3 { cx.l.group[(v27 as usize)] } else { 0 }) as u32;
					v85 = v24.wrapping_add(v27);
					v86 = (v85 as u64);
					v87 = v86.wrapping_mul(v25);
					v88 = v23.wrapping_add(v87);
					v89 = (((v88 as u64)) as *const u32).read_unaligned();
					v90 = (v84 >= v89);
					if v90 {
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
	v95 = r64(core::array::from_fn(|j| cx.fp as u64 + 11776 + j as u64 * 80));
	v96 = r64(core::array::from_fn(|j| cx.fp as u64 + 42240 + j as u64 * 72));
	{ let i = words8(iota(0)); stjf_u64(splat64(v14 as u64), |j| (((cx.fp as u64 + 42240)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v98 = r64(core::array::from_fn(|j| cx.fp as u64 + 42248 + j as u64 * 72));
	{ let i = words8(iota(0)); stjf_u64(splat64(v15 as u64), |j| (((cx.fp as u64 + 42248)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v100 = r64(core::array::from_fn(|j| cx.fp as u64 + 42256 + j as u64 * 72));
	{ let i = words8(iota(0)); stjf_u64(splat64(v16 as u64), |j| (((cx.fp as u64 + 42256)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v102 = r64(core::array::from_fn(|j| cx.fp as u64 + 42264 + j as u64 * 72));
	{ let i = words8(iota(0)); stjf_u64(splat64(v17 as u64), |j| (((cx.fp as u64 + 42264)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v104 = r64(core::array::from_fn(|j| cx.fp as u64 + 42272 + j as u64 * 72));
	{ let i = words8(iota(0)); stjf_u64(splat64(v18 as u64), |j| (((cx.fp as u64 + 42272)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v106 = r64(core::array::from_fn(|j| cx.fp as u64 + 42280 + j as u64 * 72));
	{ let i = words8(iota(0)); stjf_u64(splat64(v19 as u64), |j| (((cx.fp as u64 + 42280)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v108 = r64(core::array::from_fn(|j| cx.fp as u64 + 42288 + j as u64 * 72));
	{ let i = words8(iota(0)); stjf_u64(splat64(v20 as u64), |j| (((cx.fp as u64 + 42288)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v110 = r64(core::array::from_fn(|j| cx.fp as u64 + 42296 + j as u64 * 72));
	{ let i = words8(iota(0)); stjf_u64(splat64(v21 as u64), |j| (((cx.fp as u64 + 42296)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v112 = r64(core::array::from_fn(|j| cx.fp as u64 + 42304 + j as u64 * 72));
	{ let i = words8(iota(0)); stjf_u64(splat64(v22 as u64), |j| (((cx.fp as u64 + 42304)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v114 = r64(core::array::from_fn(|j| cx.fp as u64 + 44544 + j as u64 * 72));
	{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 44544).wrapping_add(i[j] as u64 * 72)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 42240).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v116 = r64(core::array::from_fn(|j| cx.fp as u64 + 16896 + j as u64 * 72));
	{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 16896).wrapping_add(i[j] as u64 * 72)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 44544).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v118 = r64(core::array::from_fn(|j| cx.fp as u64 + 39936 + j as u64 * 72));
	{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 39936).wrapping_add(i[j] as u64 * 72)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 16896).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v120 = r64(core::array::from_fn(|j| cx.fp as u64 + 42752 + j as u64 * 80));
	{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 42752).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 39936).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v122 = r64(core::array::from_fn(|j| cx.fp as u64 + 42824 + j as u64 * 80));
	v123 = (v59 as u64);
	v124 = v123.wrapping_mul(v30);
	v125 = v124.wrapping_add(v31);
	v126 = (!v31);
	v127 = (v125 & v126);
	v128 = (v127 as u64);
	v129 = v10.wrapping_add(v128);
	{ let i = words8(iota(0)); stjf_u64(splat64(v129 as u64), |j| (((cx.fp as u64 + 42824)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v131 = r64(core::array::from_fn(|j| cx.fp as u64 + 45568 + j as u64 * 80));
	{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 45568).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 42752).wrapping_add(i[j] as u64 * 80)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 80); } } }
	v133 = r64(core::array::from_fn(|j| cx.fp as u64 + 14336 + j as u64 * 80));
	{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 14336).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 45568).wrapping_add(i[j] as u64 * 80)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 80); } } }
	{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 11776).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 14336).wrapping_add(i[j] as u64 * 80)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 80); } } }
	v136 = (v59 == v33);
	if v136 {
		return;
	} else {
		(v140, v141, v142) = (v9, splat(v59 as u32), splat(v33 as u32));
		'l12: loop {
			'b17: {
				v143 = any(&v140);
				if v143 {
					v163 = sub_r(v141, v142);
					v164 = cgt_r(v163, splat(v26 as u32));
					v165 = v164;
					v166 = and_r(v140, v165);
					v167 = any(&v166);
					if v167 {
						v170 = add_r(v142, v141);
						v171 = R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32(-1))));
						v172 = cat_w(v171, R([vdupq_n_u32(0); 8]));
						v173 = mul64(v172, splat64(v35 as u64));
						v174 = add64(splat64(v10 as u64), v173);
						v175 = add64(v174, splat64(v36 as u64));
						v176 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v166, v171), 136);
						v177 = R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32(-5))));
						v178 = mul_r(splat(v27 as u32), v171);
						v179 = add_r(v177, v178);
						v180 = cle_r(v179, v94);
						v181 = v180;
						v182 = and_r(v166, v181);
						v183 = bic_r(v166, v181);
						v184 = bsl_r(v182, v171, v142);
						v185 = bsl_r(v183, v171, v141);
						(v140, v141, v142) = (v166, v185, v184);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v145 = cat_w(v142, R([vdupq_n_u32(0); 8]));
			v146 = mul64(v145, splat64(v35 as u64));
			v147 = add64(splat64(v10 as u64), v146);
			v148 = r64(core::array::from_fn(|j| cx.fp as u64 + 24320 + j as u64 * 152));
			v149 = r64(core::array::from_fn(|j| cx.fp as u64 + 44544 + j as u64 * 152));
			v150 = add64(v147, splat64(v38 as u64));
			v151 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(124u64)) as *const u8, v142, 136);
			v152 = add64(v95, splat64(v39 as u64));
			v153 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
			v154 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
			v155 = v154.wrapping_add(v8);
			v156 = (((v155 as u64)) as *const u32).read_unaligned();
			v157 = ceq_r(splat(v156 as u32), v151);
			v158 = v157;
			v159 = any(&v158);
			v160 = bic_r(v9, v158);
			v161 = any(&v160);
			if v161 {
				'b24: {
					if v159 {
						v188 = ld_u64(((cx.fp as u64 + 11776)) as *const u8, iota(0), 80);
						v189 = (((cx.fp as u64 + 11776).wrapping_add(first(&v158) as u64 * 80)) as *const u64).read_unaligned();
						v190 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
						v191 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v158) as u64 * 80)) as *const u64).read_unaligned();
						v192 = v191.wrapping_add(v25);
						v193 = (((v192 as u64)) as *const u32).read_unaligned();
						v194 = (v193 as u64);
						v195 = v189.wrapping_sub(v194);
						(v198, v199) = (v158, v195);
						break 'b24;
					} else {
						(v198, v199) = (v28, v32);
						break 'b24;
					}
				}
				'b31: {
					v200 = bic_r(v9, v198);
					v201 = (v156 == v33);
					if v201 {
						v203 = bsl_w(v200, splat64(v8 as u64), splat64(v199 as u64));
						v207 = v203;
						break 'b31;
					} else {
						v205 = any(&v200);
						if v205 {
							'b43: {
								v234 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
								v235 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v200) as u64 * 80)) as *const u64).read_unaligned();
								v236 = v235.wrapping_add(v36);
								v237 = (((v236 as u64)) as *const u32).read_unaligned();
								v238 = ceq_r(splat(v237 as u32), v151);
								v239 = v238;
								v240 = and_r(v200, v239);
								v241 = any(&v240);
								if v241 {
									v244 = add64(v95, splat64(v36 as u64));
									v245 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(8u64)) as *const u8, iota(0), 80);
									v246 = (((cx.fp as u64 + 11776).wrapping_add(8u64).wrapping_add(first(&v240) as u64 * 80)) as *const u64).read_unaligned();
									v247 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
									v248 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v240) as u64 * 80)) as *const u64).read_unaligned();
									v249 = v248.wrapping_add(v7);
									v250 = (((v249 as u64)) as *const u32).read_unaligned();
									v251 = (v250 as u64);
									v252 = v246.wrapping_sub(v251);
									v253 = bsl_w(v240, splat64(v252 as u64), splat64(v199 as u64));
									v254 = orr_r(v198, v240);
									(v257, v258) = (v254, v253);
									break 'b43;
								} else {
									(v257, v258) = (v198, splat64(v199 as u64));
									break 'b43;
								}
							}
							v259 = bic_r(v200, v257);
							v260 = (v237 == v33);
							if v260 {
								v262 = bsl_w(v259, splat64(v8 as u64), v258);
								v207 = v262;
								break 'b31;
							} else {
								v264 = any(&v259);
								if v264 {
									'b70: {
										v266 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
										v267 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v259) as u64 * 80)) as *const u64).read_unaligned();
										v268 = v267.wrapping_add(v40);
										v269 = (((v268 as u64)) as *const u32).read_unaligned();
										v270 = ceq_r(splat(v269 as u32), v151);
										v271 = v270;
										v272 = and_r(v259, v271);
										v273 = any(&v272);
										if v273 {
											v276 = add64(v95, splat64(v40 as u64));
											v277 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(16u64)) as *const u8, iota(0), 80);
											v278 = (((cx.fp as u64 + 11776).wrapping_add(16u64).wrapping_add(first(&v272) as u64 * 80)) as *const u64).read_unaligned();
											v279 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
											v280 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v272) as u64 * 80)) as *const u64).read_unaligned();
											v281 = v280.wrapping_add(v47);
											v282 = (((v281 as u64)) as *const u32).read_unaligned();
											v283 = (v282 as u64);
											v284 = v278.wrapping_sub(v283);
											v285 = bsl_w(v272, splat64(v284 as u64), v258);
											v286 = orr_r(v257, v272);
											(v289, v290) = (v286, v285);
											break 'b70;
										} else {
											(v289, v290) = (v257, v258);
											break 'b70;
										}
									}
									v291 = bic_r(v259, v289);
									v292 = (v269 == v33);
									if v292 {
										v294 = bsl_w(v291, splat64(v8 as u64), v290);
										v207 = v294;
										break 'b31;
									} else {
										v296 = any(&v291);
										if v296 {
											'b115: {
												v298 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
												v299 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v291) as u64 * 80)) as *const u64).read_unaligned();
												v300 = v299.wrapping_add(v42);
												v301 = (((v300 as u64)) as *const u32).read_unaligned();
												v302 = ceq_r(splat(v301 as u32), v151);
												v303 = v302;
												v304 = and_r(v291, v303);
												v305 = any(&v304);
												if v305 {
													v308 = add64(v95, splat64(v42 as u64));
													v309 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(24u64)) as *const u8, iota(0), 80);
													v310 = (((cx.fp as u64 + 11776).wrapping_add(24u64).wrapping_add(first(&v304) as u64 * 80)) as *const u64).read_unaligned();
													v311 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
													v312 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v304) as u64 * 80)) as *const u64).read_unaligned();
													v313 = v312.wrapping_add(v6);
													v314 = (((v313 as u64)) as *const u32).read_unaligned();
													v315 = (v314 as u64);
													v316 = v310.wrapping_sub(v315);
													v317 = bsl_w(v304, splat64(v316 as u64), v290);
													v318 = orr_r(v289, v304);
													(v321, v322) = (v318, v317);
													break 'b115;
												} else {
													(v321, v322) = (v289, v290);
													break 'b115;
												}
											}
											v323 = bic_r(v291, v321);
											v324 = (v301 == v33);
											if v324 {
												v326 = bsl_w(v323, splat64(v8 as u64), v322);
												v207 = v326;
												break 'b31;
											} else {
												v328 = any(&v323);
												if v328 {
													'b170: {
														v330 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
														v331 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v323) as u64 * 80)) as *const u64).read_unaligned();
														v332 = v331.wrapping_add(v43);
														v333 = (((v332 as u64)) as *const u32).read_unaligned();
														v334 = ceq_r(splat(v333 as u32), v151);
														v335 = v334;
														v336 = and_r(v323, v335);
														v337 = any(&v336);
														if v337 {
															v340 = add64(v95, splat64(v43 as u64));
															v341 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(32u64)) as *const u8, iota(0), 80);
															v342 = (((cx.fp as u64 + 11776).wrapping_add(32u64).wrapping_add(first(&v336) as u64 * 80)) as *const u64).read_unaligned();
															v343 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
															v344 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v336) as u64 * 80)) as *const u64).read_unaligned();
															v345 = v344.wrapping_add(v5);
															v346 = (((v345 as u64)) as *const u32).read_unaligned();
															v347 = (v346 as u64);
															v348 = v342.wrapping_sub(v347);
															v349 = bsl_w(v336, splat64(v348 as u64), v322);
															v350 = orr_r(v321, v336);
															(v353, v354) = (v350, v349);
															break 'b170;
														} else {
															(v353, v354) = (v321, v322);
															break 'b170;
														}
													}
													v355 = bic_r(v323, v353);
													v356 = (v333 == v33);
													if v356 {
														v358 = bsl_w(v355, splat64(v8 as u64), v354);
														v207 = v358;
														break 'b31;
													} else {
														v360 = any(&v355);
														if v360 {
															'b221: {
																v362 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																v363 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v355) as u64 * 80)) as *const u64).read_unaligned();
																v364 = v363.wrapping_add(v29);
																v365 = (((v364 as u64)) as *const u32).read_unaligned();
																v366 = ceq_r(splat(v365 as u32), v151);
																v367 = v366;
																v368 = and_r(v355, v367);
																v369 = any(&v368);
																if v369 {
																	v372 = add64(v95, splat64(v29 as u64));
																	v373 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(40u64)) as *const u8, iota(0), 80);
																	v374 = (((cx.fp as u64 + 11776).wrapping_add(40u64).wrapping_add(first(&v368) as u64 * 80)) as *const u64).read_unaligned();
																	v375 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																	v376 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v368) as u64 * 80)) as *const u64).read_unaligned();
																	v377 = v376.wrapping_add(v4);
																	v378 = (((v377 as u64)) as *const u32).read_unaligned();
																	v379 = (v378 as u64);
																	v380 = v374.wrapping_sub(v379);
																	v381 = bsl_w(v368, splat64(v380 as u64), v354);
																	v382 = orr_r(v353, v368);
																	(v385, v386) = (v382, v381);
																	break 'b221;
																} else {
																	(v385, v386) = (v353, v354);
																	break 'b221;
																}
															}
															v387 = bic_r(v355, v385);
															v388 = (v365 == v33);
															if v388 {
																v390 = bsl_w(v387, splat64(v8 as u64), v386);
																v207 = v390;
																break 'b31;
															} else {
																v392 = any(&v387);
																if v392 {
																	'b266: {
																		v394 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																		v395 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v387) as u64 * 80)) as *const u64).read_unaligned();
																		v396 = v395.wrapping_add(v44);
																		v397 = (((v396 as u64)) as *const u32).read_unaligned();
																		v398 = ceq_r(splat(v397 as u32), v151);
																		v399 = v398;
																		v400 = and_r(v387, v399);
																		v401 = any(&v400);
																		if v401 {
																			v404 = add64(v95, splat64(v44 as u64));
																			v405 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(48u64)) as *const u8, iota(0), 80);
																			v406 = (((cx.fp as u64 + 11776).wrapping_add(48u64).wrapping_add(first(&v400) as u64 * 80)) as *const u64).read_unaligned();
																			v407 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																			v408 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v400) as u64 * 80)) as *const u64).read_unaligned();
																			v409 = v408.wrapping_add(v3);
																			v410 = (((v409 as u64)) as *const u32).read_unaligned();
																			v411 = (v410 as u64);
																			v412 = v406.wrapping_sub(v411);
																			v413 = bsl_w(v400, splat64(v412 as u64), v386);
																			v414 = orr_r(v385, v400);
																			(v417, v418) = (v414, v413);
																			break 'b266;
																		} else {
																			(v417, v418) = (v385, v386);
																			break 'b266;
																		}
																	}
																	v419 = bic_r(v387, v417);
																	v420 = (v397 == v33);
																	if v420 {
																		v422 = bsl_w(v419, splat64(v8 as u64), v418);
																		v207 = v422;
																		break 'b31;
																	} else {
																		v424 = any(&v419);
																		if v424 {
																			'b313: {
																				v426 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																				v427 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v419) as u64 * 80)) as *const u64).read_unaligned();
																				v428 = v427.wrapping_add(v45);
																				v429 = (((v428 as u64)) as *const u32).read_unaligned();
																				v430 = ceq_r(splat(v429 as u32), v151);
																				v431 = v430;
																				v432 = and_r(v419, v431);
																				v433 = any(&v432);
																				if v433 {
																					v436 = add64(v95, splat64(v45 as u64));
																					v437 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(56u64)) as *const u8, iota(0), 80);
																					v438 = (((cx.fp as u64 + 11776).wrapping_add(56u64).wrapping_add(first(&v432) as u64 * 80)) as *const u64).read_unaligned();
																					v439 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																					v440 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v432) as u64 * 80)) as *const u64).read_unaligned();
																					v441 = v440.wrapping_add(v2);
																					v442 = (((v441 as u64)) as *const u32).read_unaligned();
																					v443 = (v442 as u64);
																					v444 = v438.wrapping_sub(v443);
																					v445 = bsl_w(v432, splat64(v444 as u64), v418);
																					v446 = orr_r(v417, v432);
																					(v449, v450) = (v446, v445);
																					break 'b313;
																				} else {
																					(v449, v450) = (v417, v418);
																					break 'b313;
																				}
																			}
																			v451 = bic_r(v419, v449);
																			v452 = (v429 == v33);
																			if v452 {
																				v454 = bsl_w(v451, splat64(v8 as u64), v450);
																				v207 = v454;
																				break 'b31;
																			} else {
																				v456 = bsl_w(v451, splat64(v8 as u64), v450);
																				v207 = v456;
																				break 'b31;
																			}
																		} else {
																			v207 = v418;
																			break 'b31;
																		}
																	}
																} else {
																	v207 = v386;
																	break 'b31;
																}
															}
														} else {
															v207 = v354;
															break 'b31;
														}
													}
												} else {
													v207 = v322;
													break 'b31;
												}
											}
										} else {
											v207 = v290;
											break 'b31;
										}
									}
								} else {
									v207 = v258;
									break 'b31;
								}
							}
						} else {
							v207 = splat64(v199 as u64);
							break 'b31;
						}
					}
				}
				v208 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, v142, 136);
				v209 = cat_w(v208, R([vdupq_n_u32(0); 8]));
				v210 = add64(v207, v209);
				{ let i = words8(iota(0)); stjf_u64(v210, |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v212 = r64(core::array::from_fn(|j| cx.fp as u64 + 44552 + j as u64 * 152));
				v213 = add64(v95, splat64(v46 as u64));
				v214 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(72u64)) as *const u8, iota(0), 80);
				v215 = (((cx.fp as u64 + 11776).wrapping_add(72u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
				{ let i = words8(iota(0)); stjf_u64(splat64(v215 as u64), |j| (((cx.fp as u64 + 44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v217 = add64(v149, splat64(v40 as u64));
				{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 44544).wrapping_add(16u64).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(v142); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v10 as u64)).wrapping_add(i[j] as u64 * 136)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 136); } } }
				v219 = r64(core::array::from_fn(|j| cx.fp as u64 + 49664 + j as u64 * 152));
				{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 49664).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 44544).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
				v221 = r64(core::array::from_fn(|j| cx.fp as u64 + 29184 + j as u64 * 152));
				{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 29184).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 49664).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
				{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 24320).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 29184).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
				v224 = add64(v147, splat64(v36 as u64));
				v225 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, v142, 136);
				v226 = R(core::array::from_fn(|r| vshlq_u32(v225.0[r], vdupq_n_s32(-5))));
				v227 = mul_r(splat(v27 as u32), v142);
				v228 = add_r(v226, v227);
				v229 = clt_r(v94, v228);
				v230 = v229;
				v231 = bic_r(v9, v230);
				v232 = any(&v231);
				if v232 {
					v458 = sub_r(v94, v228);
					v459 = add64(v147, splat64(v25 as u64));
					v460 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v231, v142), 136);
					v461 = mul_r(v458, splat(v37 as u32));
					v462 = cge_r(v461, v460);
					v463 = v462;
					v464 = and_r(v231, v463);
					v465 = orr_r(v230, v464);
					v466 = bic_r(v231, v465);
					v467 = any(&v466);
					if v467 {
						v470 = sub_r(v460, v461);
						v471 = clt_r(splat(v37 as u32), v470);
						v472 = v471;
						v473 = bic_r(v466, v472);
						v474 = bsl_r(v473, v470, splat(v37 as u32));
						if v467 {
							v491 = (v33 < v61);
							if v491 {
								(v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489) = (splat64(v32 as u64), v33, splat(if v57 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32));
								'l60: loop {
									'b78: {
										if v467 {
											v496 = v33;
											'l77: loop {
												v497 = r64(core::array::from_fn(|j| cx.fp as u64 + 35328 + j as u64 * 32));
												v498 = (v496 as u64);
												v499 = v498.wrapping_mul(v25);
												v500 = add64(v497, splat64(v499 as u64));
												{ let i = words8(iota(0)); stj_u32(v466, splat(v33 as u32), |j| (((cx.fp as u64 + 35328).wrapping_add((v499 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												if v467 {
													v505 = v496.wrapping_add(v26);
													if v467 {
														v508 = (v505 < v48);
														if v508 {
															v496 = v505;
															continue 'l77;
														} else {
															(v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v466, splat(v33 as u32), v477, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489);
															break 'b78;
														}
													} else {
														(v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v466, splat(v33 as u32), v477, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489);
														break 'b78;
													}
												} else {
													(v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v466, splat(v33 as u32), v477, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489);
													break 'b78;
												}
											}
										} else {
											(v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v466, splat(v33 as u32), v477, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489);
											break 'b78;
										}
									}
									'l78: loop {
										'b101: {
											v527 = any(&v513);
											if v527 {
												v542 = clt_r(v514, v474);
												v543 = v542;
												v544 = and_r(v513, v543);
												v545 = any(&v544);
												if v545 {
													'b124: {
														v548 = add_r(v461, v514);
														v549 = (l64(v148)[first(&v544)] as u64);
														v550 = eq64(v148, splat64(v549 as u64));
														v551 = v550;
														v552 = bic_r(v544, v551);
														v553 = any(&v552);
														if v553 {
															v556 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v544, (cx.fp as u64 + 24320), v548);
															v557 = bsl_w(v544, v556, v515);
															v562 = v557;
															break 'b124;
														} else {
															v559 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v544, v549, v548);
															v560 = bsl_w(v544, v559, v515);
															v562 = v560;
															break 'b124;
														}
													}
													'b150: {
														if v545 {
															(v564, v565, v566, v567, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577) = (v544, splat(v33 as u32), v28, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526);
															'l149: loop {
																'b179: {
																	v578 = (words8(v565)[first(&v564)] as u32);
																	v579 = v478.wrapping_add(v578);
																	v580 = (v579 >= v61);
																	if v580 {
																		v598 = orr_r(v566, v564);
																		(v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613) = (v598, v567, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577);
																		break 'b179;
																	} else {
																		v600 = any(&v564);
																		if v600 {
																			'b202: {
																				v618 = (v579 as u64);
																				v619 = v618.wrapping_mul(v25);
																				v620 = v11.wrapping_add(v619);
																				v621 = (((v620 as u64)) as *const u32).read_unaligned();
																				v622 = (v621 & v49);
																				v623 = v621.wrapping_shr(v48 as u32);
																				v624 = (v622 == v26);
																				if v624 {
																					v627 = lda_u16(v562, v564);
																					v628 = v627;
																					v629 = ceq_r(v628, splat(v623 as u32));
																					v630 = bsl_r(v564, v629, v567);
																					(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v564, v630, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577);
																					break 'b202;
																				} else {
																					v632 = (v622 == v27);
																					if v632 {
																						v648 = add64(v562, splat64(v50 as u64));
																						v649 = lda_u16(v648, v564);
																						v650 = v649;
																						v651 = ceq_r(v650, splat(v623 as u32));
																						v652 = bsl_r(v564, v651, v567);
																						(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v564, v652, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577);
																						break 'b202;
																					} else {
																						v654 = (v622 == v41);
																						if v654 {
																							v656 = (v623 & v49);
																							v657 = v623.wrapping_shr(v48 as u32);
																							v658 = add64(v562, splat64(v25 as u64));
																							v659 = lda_u8(v658, v564);
																							v660 = v659;
																							v661 = and_r(v660, splat(v656 as u32));
																							v662 = ceq_r(v661, splat(v656 as u32));
																							v663 = v662;
																							v664 = and_r(v564, v663);
																							v665 = lda_u8(v658, v664);
																							v666 = v665;
																							v667 = and_r(v666, splat(v657 as u32));
																							v668 = ceq_r(v667, splat(v33 as u32));
																							v669 = and_r(v662, v668);
																							v670 = bsl_r(v564, v669, v567);
																							(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v564, v670, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577);
																							break 'b202;
																						} else {
																							v672 = (v622 == v51);
																							if v672 {
																								'b249: {
																									v674 = (l64(v148)[first(&v564)] as u64);
																									v675 = eq64(v148, splat64(v674 as u64));
																									v676 = v675;
																									v677 = bic_r(v564, v676);
																									v678 = any(&v677);
																									if v678 {
																										v682 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, (cx.fp as u64 + 24320), v548);
																										v683 = bsl_r(v564, v682, v568);
																										v688 = v683;
																										break 'b249;
																									} else {
																										v685 = b14_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, v674, v548);
																										v686 = bsl_r(v564, v685, v568);
																										v688 = v686;
																										break 'b249;
																									}
																								}
																								v689 = cne_r(v688, splat(v52 as u32));
																								v690 = bsl_r(v564, v689, v567);
																								(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v564, v690, v688, v569, v570, v571, v572, v573, v574, v575, v576, v577);
																								break 'b202;
																							} else {
																								v680 = (v622 == v53);
																								if v680 {
																									'b261: {
																										v692 = bsl_r(v564, splat(if v0 { u32::MAX } else { 0 }), v567);
																										v693 = (l64(v148)[first(&v564)] as u64);
																										v694 = eq64(v148, splat64(v693 as u64));
																										v695 = v694;
																										v696 = bic_r(v564, v695);
																										v697 = any(&v696);
																										if v697 {
																											v701 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, (cx.fp as u64 + 24320), v548);
																											v702 = bsl_r(v564, v701, v569);
																											v707 = v702;
																											break 'b261;
																										} else {
																											v704 = b15_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, v693, v548);
																											v705 = bsl_r(v564, v704, v569);
																											v707 = v705;
																											break 'b261;
																										}
																									}
																									'b285: {
																										if v697 {
																											v709 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, (cx.fp as u64 + 24320), v548, v707);
																											v710 = bsl_r(v564, v709, v570);
																											v715 = v710;
																											break 'b285;
																										} else {
																											v712 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, v693, v548, v707);
																											v713 = bsl_r(v564, v712, v570);
																											v715 = v713;
																											break 'b285;
																										}
																									}
																									(v717, v718, v719, v720, v721, v722) = (v564, v715, v571, v692, v28, v572);
																									'l298: loop {
																										'b319: {
																											v723 = any(&v717);
																											if v723 {
																												v729 = cne_r(v718, splat(v52 as u32));
																												v730 = v729;
																												v731 = and_r(v717, v730);
																												v732 = any(&v731);
																												if v732 {
																													'b336: {
																														v735 = (l64(v148)[first(&v731)] as u64);
																														v736 = eq64(v148, splat64(v735 as u64));
																														v737 = v736;
																														v738 = bic_r(v731, v737);
																														v739 = any(&v738);
																														if v739 {
																															v742 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v731, (cx.fp as u64 + 24320), v718);
																															v743 = bsl_r(v731, v742, v719);
																															v748 = v743;
																															break 'b336;
																														} else {
																															v745 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v731, v735, v718);
																															v746 = bsl_r(v731, v745, v719);
																															v748 = v746;
																															break 'b336;
																														}
																													}
																													v749 = and_r(v748, splat(v26 as u32));
																													v750 = cne_r(v749, splat(v33 as u32));
																													v751 = v750;
																													v752 = and_r(v731, v751);
																													v753 = bsl_r(v752, splat(if v1 { u32::MAX } else { 0 }), v720);
																													v754 = orr_r(v721, v752);
																													v755 = bic_r(v731, v754);
																													v756 = bic_r(v755, v465);
																													v757 = any(&v756);
																													if v757 {
																														'b347: {
																															v759 = (l64(v148)[first(&v756)] as u64);
																															v760 = eq64(v148, splat64(v759 as u64));
																															v761 = v760;
																															v762 = bic_r(v756, v761);
																															v763 = any(&v762);
																															if v763 {
																																v766 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v756, (cx.fp as u64 + 24320), v718, v707);
																																v767 = bsl_r(v756, v766, v722);
																																v772 = v767;
																																break 'b347;
																															} else {
																																v769 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v756, v759, v718, v707);
																																v770 = bsl_r(v756, v769, v722);
																																v772 = v770;
																																break 'b347;
																															}
																														}
																														v773 = bsl_r(v756, v772, v718);
																														(v717, v718, v719, v720, v721, v722) = (v756, v773, v748, v753, v754, v772);
																														continue 'l298;
																													} else {
																														(v725, v726) = (v753, v748);
																														break 'b319;
																													}
																												} else {
																													(v725, v726) = (v720, v719);
																													break 'b319;
																												}
																											} else {
																												(v725, v726) = (v720, v719);
																												break 'b319;
																											}
																										}
																										v727 = bic_r(v564, v465);
																										(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v727, v725, v568, v707, v715, v726, v722, v573, v574, v575, v576, v577);
																										break 'b202;
																									}
																								} else {
																									v699 = (v622 == v54);
																									if v699 {
																										'b274: {
																											v775 = bsl_r(v564, splat(if v0 { u32::MAX } else { 0 }), v567);
																											v776 = (l64(v148)[first(&v564)] as u64);
																											v777 = eq64(v148, splat64(v776 as u64));
																											v778 = v777;
																											v779 = bic_r(v564, v778);
																											v780 = any(&v779);
																											if v780 {
																												v784 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, (cx.fp as u64 + 24320), v548);
																												v785 = bsl_r(v564, v784, v573);
																												v790 = v785;
																												break 'b274;
																											} else {
																												v787 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, v776, v548);
																												v788 = bsl_r(v564, v787, v573);
																												v790 = v788;
																												break 'b274;
																											}
																										}
																										'b299: {
																											if v780 {
																												v792 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, (cx.fp as u64 + 24320), v548);
																												v793 = bsl_r(v564, v792, v574);
																												v798 = v793;
																												break 'b299;
																											} else {
																												v795 = b19_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, v776, v548);
																												v796 = bsl_r(v564, v795, v574);
																												v798 = v796;
																												break 'b299;
																											}
																										}
																										(v800, v801, v802, v803, v804, v805) = (v564, v798, v575, v775, v28, v576);
																										'l310: loop {
																											'b332: {
																												v806 = any(&v800);
																												if v806 {
																													v812 = cne_r(v801, splat(v52 as u32));
																													v813 = v812;
																													v814 = and_r(v800, v813);
																													v815 = any(&v814);
																													if v815 {
																														'b342: {
																															v818 = (l64(v148)[first(&v814)] as u64);
																															v819 = eq64(v148, splat64(v818 as u64));
																															v820 = v819;
																															v821 = bic_r(v814, v820);
																															v822 = any(&v821);
																															if v822 {
																																v825 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v814, (cx.fp as u64 + 24320), v801);
																																v826 = bsl_r(v814, v825, v802);
																																v831 = v826;
																																break 'b342;
																															} else {
																																v828 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v814, v818, v801);
																																v829 = bsl_r(v814, v828, v802);
																																v831 = v829;
																																break 'b342;
																															}
																														}
																														v832 = and_r(v831, splat(v26 as u32));
																														v833 = cne_r(v832, splat(v33 as u32));
																														v834 = v833;
																														v835 = and_r(v814, v834);
																														v836 = bsl_r(v835, splat(if v1 { u32::MAX } else { 0 }), v803);
																														v837 = orr_r(v804, v835);
																														v838 = bic_r(v814, v837);
																														v839 = bic_r(v838, v465);
																														v840 = any(&v839);
																														if v840 {
																															'b350: {
																																v842 = (l64(v148)[first(&v839)] as u64);
																																v843 = eq64(v148, splat64(v842 as u64));
																																v844 = v843;
																																v845 = bic_r(v839, v844);
																																v846 = any(&v845);
																																if v846 {
																																	v849 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v839, (cx.fp as u64 + 24320), v801, v790);
																																	v850 = bsl_r(v839, v849, v805);
																																	v855 = v850;
																																	break 'b350;
																																} else {
																																	v852 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v839, v842, v801, v790);
																																	v853 = bsl_r(v839, v852, v805);
																																	v855 = v853;
																																	break 'b350;
																																}
																															}
																															v856 = bsl_r(v839, v855, v801);
																															(v800, v801, v802, v803, v804, v805) = (v839, v856, v831, v836, v837, v855);
																															continue 'l310;
																														} else {
																															(v808, v809) = (v836, v831);
																															break 'b332;
																														}
																													} else {
																														(v808, v809) = (v803, v802);
																														break 'b332;
																													}
																												} else {
																													(v808, v809) = (v803, v802);
																													break 'b332;
																												}
																											}
																											v810 = bic_r(v564, v465);
																											(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v810, v808, v568, v569, v570, v571, v572, v790, v798, v809, v805, v577);
																											break 'b202;
																										}
																									} else {
																										v782 = (v622 == v55);
																										if v782 {
																											'b288: {
																												v858 = (l64(v148)[first(&v564)] as u64);
																												v859 = eq64(v148, splat64(v858 as u64));
																												v860 = v859;
																												v861 = bic_r(v564, v860);
																												v862 = any(&v861);
																												if v862 {
																													v866 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, (cx.fp as u64 + 24320), v548);
																													v867 = bsl_r(v564, v866, v577);
																													v872 = v867;
																													break 'b288;
																												} else {
																													v869 = b20_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v564, v858, v548);
																													v870 = bsl_r(v564, v869, v577);
																													v872 = v870;
																													break 'b288;
																												}
																											}
																											v873 = cgt_r(v872, splat(v26 as u32));
																											v874 = bsl_r(v564, v873, v567);
																											(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v564, v874, v568, v569, v570, v571, v572, v573, v574, v575, v576, v872);
																											break 'b202;
																										} else {
																											v864 = bsl_r(v564, splat(if v0 { u32::MAX } else { 0 }), v567);
																											(v876, v877, v878, v879) = (v564, splat(v33 as u32), v864, v28);
																											'l277: loop {
																												'b302: {
																													v880 = any(&v876);
																													if v880 {
																														v885 = add64(v562, splat64(v56 as u64));
																														v886 = lda_u8(v885, v876);
																														v887 = v886;
																														v888 = clt_r(v877, v887);
																														v889 = v888;
																														v890 = and_r(v876, v889);
																														v891 = any(&v890);
																														if v891 {
																															v894 = add64(v562, splat64(v36 as u64));
																															v895 = cat_w(v877, R([vdupq_n_u32(0); 8]));
																															v896 = mul64(v895, splat64(v50 as u64));
																															v897 = add64(v894, v896);
																															v898 = lda_u16(v897, v890);
																															v899 = v898;
																															v900 = ceq_r(v899, splat(v623 as u32));
																															v901 = v900;
																															v902 = and_r(v890, v901);
																															v903 = bsl_r(v902, splat(if v1 { u32::MAX } else { 0 }), v878);
																															v904 = orr_r(v879, v902);
																															v905 = bic_r(v890, v904);
																															v906 = bic_r(v905, v465);
																															v907 = lda_u16(v897, v906);
																															v908 = v907;
																															v909 = cgt_r(v908, splat(v623 as u32));
																															v910 = v909;
																															v911 = and_r(v906, v910);
																															v912 = orr_r(v904, v911);
																															v913 = bic_r(v890, v912);
																															v914 = bic_r(v913, v465);
																															v915 = any(&v914);
																															if v915 {
																																v918 = add_r(v877, splat(v26 as u32));
																																v919 = bsl_r(v914, v918, v877);
																																(v876, v877, v878, v879) = (v914, v919, v903, v912);
																																continue 'l277;
																															} else {
																																v882 = v903;
																																break 'b302;
																															}
																														} else {
																															v882 = v878;
																															break 'b302;
																														}
																													} else {
																														v882 = v878;
																														break 'b302;
																													}
																												}
																												v883 = bic_r(v564, v465);
																												(v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645) = (v883, v882, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577);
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
																			v646 = any(&v634);
																			if v646 {
																				v922 = r64(core::array::from_fn(|j| cx.fp as u64 + 35328 + j as u64 * 32));
																				v923 = cat_w(v565, R([vdupq_n_u32(0); 8]));
																				v924 = mul64(v923, splat64(v25 as u64));
																				v925 = add64(v922, v924);
																				v926 = and_r(v635, splat(1));
																				v927 = R(core::array::from_fn(|r| vshlq_u32(v926.0[r], vreinterpretq_s32_u32(vandq_u32(v514.0[r], vdupq_n_u32(31))))));
																				v928 = lda_u32(v925, v634);
																				v929 = orr_r(v928, v927);
																				sta_u32(v925, v634, v929);
																				(v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613) = (v566, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645);
																				break 'b179;
																			} else {
																				(v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613) = (v566, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645);
																				break 'b179;
																			}
																		} else {
																			(v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613) = (v566, v567, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577);
																			break 'b179;
																		}
																	}
																}
																v614 = bic_r(v564, v602);
																v615 = bic_r(v614, v465);
																v616 = any(&v615);
																if v616 {
																	v933 = add_r(v565, splat(v26 as u32));
																	v934 = bsl_r(v615, v933, v565);
																	if v616 {
																		v937 = (words8(v934)[first(&v615)] as u32);
																		v938 = (v937 < v48);
																		if v938 {
																			(v564, v565, v566, v567, v568, v569, v570, v571, v572, v573, v574, v575, v576, v577) = (v615, v934, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613);
																			continue 'l149;
																		} else {
																			(v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613);
																			break 'b150;
																		}
																	} else {
																		(v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613);
																		break 'b150;
																	}
																} else {
																	(v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613);
																	break 'b150;
																}
															}
														} else {
															(v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592) = (v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526);
															break 'b150;
														}
													}
													v593 = bic_r(v544, v465);
													v594 = any(&v593);
													if v594 {
														v943 = add_r(v514, splat(v26 as u32));
														v944 = bsl_r(v593, v943, v514);
														(v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526) = (v593, v944, v562, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592);
														continue 'l78;
													} else {
														(v529, v530, v531, v532, v533, v534, v535, v536, v537, v538, v539, v540) = (v562, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592);
														break 'b101;
													}
												} else {
													(v529, v530, v531, v532, v533, v534, v535, v536, v537, v538, v539, v540) = (v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526);
													break 'b101;
												}
											} else {
												(v529, v530, v531, v532, v533, v534, v535, v536, v537, v538, v539, v540) = (v515, v516, v517, v518, v519, v520, v521, v522, v523, v524, v525, v526);
												break 'b101;
											}
										}
										'b127: {
											if v467 {
												if v467 {
													v965 = v478.wrapping_add(v33);
													v966 = (v965 < v61);
													v967 = bsl_r(v466, splat(if v966 { u32::MAX } else { 0 }), splat(if v1 { u32::MAX } else { 0 }));
													v968 = and_r(v967, splat(1));
													v969 = (words8(v968)[first(&v466)] as i32);
													v970 = (v969 != 0);
													if v970 {
														v950 = v33;
														'l151: loop {
															v951 = v478.wrapping_add(v950);
															v952 = v951.wrapping_mul(v63);
															v953 = add_r(splat(v952 as u32), v228);
															v954 = add_r(v953, v458);
															v955 = cat_w(v954, R([vdupq_n_u32(0); 8]));
															v956 = mul64(v955, splat64(v25 as u64));
															v957 = add64(splat64(v12 as u64), v956);
															v958 = r64(core::array::from_fn(|j| cx.fp as u64 + 35328 + j as u64 * 32));
															v959 = (v950 as u64);
															v960 = v959.wrapping_mul(v25);
															v961 = add64(v958, splat64(v960 as u64));
															v962 = ld_u32(((cx.fp as u64 + 35328).wrapping_add((v960 as u64))) as *const u8, iota(0), 32);
															{ let i = words8(v954); stj_u32(v466, v962, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v467 {
																v975 = v950.wrapping_add(v26);
																if v467 {
																	'b205: {
																		v978 = (v975 < v48);
																		if v978 {
																			v981 = v478.wrapping_add(v975);
																			v982 = (v981 < v61);
																			v983 = bsl_r(v466, splat(if v982 { u32::MAX } else { 0 }), splat(if v978 { u32::MAX } else { 0 }));
																			v986 = v983;
																			break 'b205;
																		} else {
																			v986 = splat(if v978 { u32::MAX } else { 0 });
																			break 'b205;
																		}
																	}
																	v987 = and_r(v986, splat(1));
																	v988 = (words8(v987)[first(&v466)] as i32);
																	v989 = (v988 != 0);
																	if v989 {
																		v950 = v975;
																		continue 'l151;
																	} else {
																		break 'b127;
																	}
																} else {
																	break 'b127;
																}
															} else {
																break 'b127;
															}
														}
													} else {
														break 'b127;
													}
												} else {
													break 'b127;
												}
											} else {
												break 'b127;
											}
										}
										if v467 {
											v993 = v478.wrapping_add(v48);
											if v467 {
												v996 = (v993 < v61);
												if v996 {
													(v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489) = (v529, v993, v530, v531, v532, v533, v534, v535, v536, v537, v538, v539, v540);
													continue 'l60;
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
				v1545 = ld_u64(((cx.fp as u64 + 11776)) as *const u8, iota(0), 80);
				v1546 = (((cx.fp as u64 + 11776).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
				v1547 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
				v1548 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
				v1549 = v1548.wrapping_add(v25);
				v1550 = (((v1549 as u64)) as *const u32).read_unaligned();
				v1551 = (v1550 as u64);
				v1552 = v1546.wrapping_sub(v1551);
				v1553 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, v142, 136);
				v1554 = cat_w(v1553, R([vdupq_n_u32(0); 8]));
				v1555 = add64(splat64(v1552 as u64), v1554);
				{ let i = words8(iota(0)); stjf_u64(v1555, |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v1557 = r64(core::array::from_fn(|j| cx.fp as u64 + 44552 + j as u64 * 152));
				v1558 = add64(v95, splat64(v46 as u64));
				v1559 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(72u64)) as *const u8, iota(0), 80);
				v1560 = (((cx.fp as u64 + 11776).wrapping_add(72u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
				{ let i = words8(iota(0)); stjf_u64(splat64(v1560 as u64), |j| (((cx.fp as u64 + 44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v1562 = add64(v149, splat64(v40 as u64));
				{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 44544).wrapping_add(16u64).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(v142); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v10 as u64)).wrapping_add(i[j] as u64 * 136)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 136); } } }
				v1564 = r64(core::array::from_fn(|j| cx.fp as u64 + 49664 + j as u64 * 152));
				{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 49664).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 44544).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
				v1566 = r64(core::array::from_fn(|j| cx.fp as u64 + 29184 + j as u64 * 152));
				{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 29184).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 49664).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
				{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 24320).wrapping_add(i[j] as u64 * 152)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 29184).wrapping_add(i[j] as u64 * 152)) }; let b = bits(&v9); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 152); } } }
				v1569 = add64(v147, splat64(v36 as u64));
				v1570 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, v142, 136);
				v1571 = R(core::array::from_fn(|r| vshlq_u32(v1570.0[r], vdupq_n_s32(-5))));
				v1572 = mul_r(splat(v27 as u32), v142);
				v1573 = add_r(v1571, v1572);
				v1574 = clt_r(v94, v1573);
				v1575 = v1574;
				v1576 = bic_r(v9, v1575);
				v1577 = any(&v1576);
				if v1577 {
					v1001 = sub_r(v94, v1573);
					v1002 = add64(v147, splat64(v25 as u64));
					v1003 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v1576, v142), 136);
					v1004 = mul_r(v1001, splat(v37 as u32));
					v1005 = cge_r(v1004, v1003);
					v1006 = v1005;
					v1007 = and_r(v1576, v1006);
					v1008 = orr_r(v1575, v1007);
					v1009 = bic_r(v1576, v1008);
					v1010 = any(&v1009);
					if v1010 {
						v1013 = sub_r(v1003, v1004);
						v1014 = clt_r(splat(v37 as u32), v1013);
						v1015 = v1014;
						v1016 = bic_r(v1009, v1015);
						v1017 = bsl_r(v1016, v1013, splat(v37 as u32));
						if v1010 {
							v1034 = (v33 < v61);
							if v1034 {
								(v1020, v1021, v1022, v1023, v1024, v1025, v1026, v1027, v1028, v1029, v1030, v1031, v1032) = (splat64(v32 as u64), v33, splat(if v57 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32));
								'l40: loop {
									'b51: {
										if v1010 {
											v1039 = v33;
											'l50: loop {
												v1040 = r64(core::array::from_fn(|j| cx.fp as u64 + 35328 + j as u64 * 32));
												v1041 = (v1039 as u64);
												v1042 = v1041.wrapping_mul(v25);
												v1043 = add64(v1040, splat64(v1042 as u64));
												{ let i = words8(iota(0)); stj_u32(v1009, splat(v33 as u32), |j| (((cx.fp as u64 + 35328).wrapping_add((v1042 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												if v1010 {
													v1048 = v1039.wrapping_add(v26);
													if v1010 {
														v1051 = (v1048 < v48);
														if v1051 {
															v1039 = v1048;
															continue 'l50;
														} else {
															(v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1067, v1068, v1069) = (v1009, splat(v33 as u32), v1020, v1022, v1023, v1024, v1025, v1026, v1027, v1028, v1029, v1030, v1031, v1032);
															break 'b51;
														}
													} else {
														(v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1067, v1068, v1069) = (v1009, splat(v33 as u32), v1020, v1022, v1023, v1024, v1025, v1026, v1027, v1028, v1029, v1030, v1031, v1032);
														break 'b51;
													}
												} else {
													(v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1067, v1068, v1069) = (v1009, splat(v33 as u32), v1020, v1022, v1023, v1024, v1025, v1026, v1027, v1028, v1029, v1030, v1031, v1032);
													break 'b51;
												}
											}
										} else {
											(v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1067, v1068, v1069) = (v1009, splat(v33 as u32), v1020, v1022, v1023, v1024, v1025, v1026, v1027, v1028, v1029, v1030, v1031, v1032);
											break 'b51;
										}
									}
									'l51: loop {
										'b67: {
											v1070 = any(&v1056);
											if v1070 {
												v1085 = clt_r(v1057, v1017);
												v1086 = v1085;
												v1087 = and_r(v1056, v1086);
												v1088 = any(&v1087);
												if v1088 {
													'b81: {
														v1091 = add_r(v1004, v1057);
														v1092 = (l64(v148)[first(&v1087)] as u64);
														v1093 = eq64(v148, splat64(v1092 as u64));
														v1094 = v1093;
														v1095 = bic_r(v1087, v1094);
														v1096 = any(&v1095);
														if v1096 {
															v1099 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1087, (cx.fp as u64 + 24320), v1091);
															v1100 = bsl_w(v1087, v1099, v1058);
															v1105 = v1100;
															break 'b81;
														} else {
															v1102 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1087, v1092, v1091);
															v1103 = bsl_w(v1087, v1102, v1058);
															v1105 = v1103;
															break 'b81;
														}
													}
													'b105: {
														if v1088 {
															(v1107, v1108, v1109, v1110, v1111, v1112, v1113, v1114, v1115, v1116, v1117, v1118, v1119, v1120) = (v1087, splat(v33 as u32), v28, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1067, v1068, v1069);
															'l104: loop {
																'b130: {
																	v1121 = (words8(v1108)[first(&v1107)] as u32);
																	v1122 = v1021.wrapping_add(v1121);
																	v1123 = (v1122 >= v61);
																	if v1123 {
																		v1141 = orr_r(v1109, v1107);
																		(v1145, v1146, v1147, v1148, v1149, v1150, v1151, v1152, v1153, v1154, v1155, v1156) = (v1141, v1110, v1111, v1112, v1113, v1114, v1115, v1116, v1117, v1118, v1119, v1120);
																		break 'b130;
																	} else {
																		v1143 = any(&v1107);
																		if v1143 {
																			'b158: {
																				v1161 = (v1122 as u64);
																				v1162 = v1161.wrapping_mul(v25);
																				v1163 = v11.wrapping_add(v1162);
																				v1164 = (((v1163 as u64)) as *const u32).read_unaligned();
																				v1165 = (v1164 & v49);
																				v1166 = v1164.wrapping_shr(v48 as u32);
																				v1167 = (v1165 == v26);
																				if v1167 {
																					v1170 = lda_u16(v1105, v1107);
																					v1171 = v1170;
																					v1172 = ceq_r(v1171, splat(v1166 as u32));
																					v1173 = bsl_r(v1107, v1172, v1110);
																					(v1177, v1178, v1179, v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188) = (v1107, v1173, v1111, v1112, v1113, v1114, v1115, v1116, v1117, v1118, v1119, v1120);
																					break 'b158;
																				} else {
																					v1175 = (v1165 == v27);
																					if v1175 {
																						v1191 = add64(v1105, splat64(v50 as u64));
																						v1192 = lda_u16(v1191, v1107);
																						v1193 = v1192;
																						v1194 = ceq_r(v1193, splat(v1166 as u32));
																						v1195 = bsl_r(v1107, v1194, v1110);
																						(v1177, v1178, v1179, v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188) = (v1107, v1195, v1111, v1112, v1113, v1114, v1115, v1116, v1117, v1118, v1119, v1120);
																						break 'b158;
																					} else {
																						v1197 = (v1165 == v41);
																						if v1197 {
																							v1199 = (v1166 & v49);
																							v1200 = v1166.wrapping_shr(v48 as u32);
																							v1201 = add64(v1105, splat64(v25 as u64));
																							v1202 = lda_u8(v1201, v1107);
																							v1203 = v1202;
																							v1204 = and_r(v1203, splat(v1199 as u32));
																							v1205 = ceq_r(v1204, splat(v1199 as u32));
																							v1206 = v1205;
																							v1207 = and_r(v1107, v1206);
																							v1208 = lda_u8(v1201, v1207);
																							v1209 = v1208;
																							v1210 = and_r(v1209, splat(v1200 as u32));
																							v1211 = ceq_r(v1210, splat(v33 as u32));
																							v1212 = and_r(v1205, v1211);
																							v1213 = bsl_r(v1107, v1212, v1110);
																							(v1177, v1178, v1179, v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188) = (v1107, v1213, v1111, v1112, v1113, v1114, v1115, v1116, v1117, v1118, v1119, v1120);
																							break 'b158;
																						} else {
																							v1215 = (v1165 == v51);
																							if v1215 {
																								'b208: {
																									v1217 = (l64(v148)[first(&v1107)] as u64);
																									v1218 = eq64(v148, splat64(v1217 as u64));
																									v1219 = v1218;
																									v1220 = bic_r(v1107, v1219);
																									v1221 = any(&v1220);
																									if v1221 {
																										v1225 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1107, (cx.fp as u64 + 24320), v1091);
																										v1226 = bsl_r(v1107, v1225, v1111);
																										v1231 = v1226;
																										break 'b208;
																									} else {
																										v1228 = b14_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1107, v1217, v1091);
																										v1229 = bsl_r(v1107, v1228, v1111);
																										v1231 = v1229;
																										break 'b208;
																									}
																								}
																								v1232 = cne_r(v1231, splat(v52 as u32));
																								v1233 = bsl_r(v1107, v1232, v1110);
																								(v1177, v1178, v1179, v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188) = (v1107, v1233, v1231, v1112, v1113, v1114, v1115, v1116, v1117, v1118, v1119, v1120);
																								break 'b158;
																							} else {
																								v1223 = (v1165 == v53);
																								if v1223 {
																									'b222: {
																										v1235 = bsl_r(v1107, splat(if v0 { u32::MAX } else { 0 }), v1110);
																										v1236 = (l64(v148)[first(&v1107)] as u64);
																										v1237 = eq64(v148, splat64(v1236 as u64));
																										v1238 = v1237;
																										v1239 = bic_r(v1107, v1238);
																										v1240 = any(&v1239);
																										if v1240 {
																											v1244 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1107, (cx.fp as u64 + 24320), v1091);
																											v1245 = bsl_r(v1107, v1244, v1112);
																											v1250 = v1245;
																											break 'b222;
																										} else {
																											v1247 = b15_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1107, v1236, v1091);
																											v1248 = bsl_r(v1107, v1247, v1112);
																											v1250 = v1248;
																											break 'b222;
																										}
																									}
																									'b243: {
																										if v1240 {
																											v1252 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1107, (cx.fp as u64 + 24320), v1091, v1250);
																											v1253 = bsl_r(v1107, v1252, v1113);
																											v1258 = v1253;
																											break 'b243;
																										} else {
																											v1255 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1107, v1236, v1091, v1250);
																											v1256 = bsl_r(v1107, v1255, v1113);
																											v1258 = v1256;
																											break 'b243;
																										}
																									}
																									(v1260, v1261, v1262, v1263, v1264, v1265) = (v1107, v1258, v1114, v1235, v28, v1115);
																									'l256: loop {
																										'b282: {
																											v1266 = any(&v1260);
																											if v1266 {
																												v1272 = cne_r(v1261, splat(v52 as u32));
																												v1273 = v1272;
																												v1274 = and_r(v1260, v1273);
																												v1275 = any(&v1274);
																												if v1275 {
																													'b305: {
																														v1278 = (l64(v148)[first(&v1274)] as u64);
																														v1279 = eq64(v148, splat64(v1278 as u64));
																														v1280 = v1279;
																														v1281 = bic_r(v1274, v1280);
																														v1282 = any(&v1281);
																														if v1282 {
																															v1285 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1274, (cx.fp as u64 + 24320), v1261);
																															v1286 = bsl_r(v1274, v1285, v1262);
																															v1291 = v1286;
																															break 'b305;
																														} else {
																															v1288 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1274, v1278, v1261);
																															v1289 = bsl_r(v1274, v1288, v1262);
																															v1291 = v1289;
																															break 'b305;
																														}
																													}
																													v1292 = and_r(v1291, splat(v26 as u32));
																													v1293 = cne_r(v1292, splat(v33 as u32));
																													v1294 = v1293;
																													v1295 = and_r(v1274, v1294);
																													v1296 = bsl_r(v1295, splat(if v1 { u32::MAX } else { 0 }), v1263);
																													v1297 = orr_r(v1264, v1295);
																													v1298 = bic_r(v1274, v1297);
																													v1299 = bic_r(v1298, v1008);
																													v1300 = any(&v1299);
																													if v1300 {
																														'b333: {
																															v1302 = (l64(v148)[first(&v1299)] as u64);
																															v1303 = eq64(v148, splat64(v1302 as u64));
																															v1304 = v1303;
																															v1305 = bic_r(v1299, v1304);
																															v1306 = any(&v1305);
																															if v1306 {
																																v1309 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1299, (cx.fp as u64 + 24320), v1261, v1250);
																																v1310 = bsl_r(v1299, v1309, v1265);
																																v1315 = v1310;
																																break 'b333;
																															} else {
																																v1312 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1299, v1302, v1261, v1250);
																																v1313 = bsl_r(v1299, v1312, v1265);
																																v1315 = v1313;
																																break 'b333;
																															}
																														}
																														v1316 = bsl_r(v1299, v1315, v1261);
																														(v1260, v1261, v1262, v1263, v1264, v1265) = (v1299, v1316, v1291, v1296, v1297, v1315);
																														continue 'l256;
																													} else {
																														(v1268, v1269) = (v1296, v1291);
																														break 'b282;
																													}
																												} else {
																													(v1268, v1269) = (v1263, v1262);
																													break 'b282;
																												}
																											} else {
																												(v1268, v1269) = (v1263, v1262);
																												break 'b282;
																											}
																										}
																										v1270 = bic_r(v1107, v1008);
																										(v1177, v1178, v1179, v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188) = (v1270, v1268, v1111, v1250, v1258, v1269, v1265, v1116, v1117, v1118, v1119, v1120);
																										break 'b158;
																									}
																								} else {
																									v1242 = (v1165 == v54);
																									if v1242 {
																										'b233: {
																											v1318 = bsl_r(v1107, splat(if v0 { u32::MAX } else { 0 }), v1110);
																											v1319 = (l64(v148)[first(&v1107)] as u64);
																											v1320 = eq64(v148, splat64(v1319 as u64));
																											v1321 = v1320;
																											v1322 = bic_r(v1107, v1321);
																											v1323 = any(&v1322);
																											if v1323 {
																												v1327 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1107, (cx.fp as u64 + 24320), v1091);
																												v1328 = bsl_r(v1107, v1327, v1116);
																												v1333 = v1328;
																												break 'b233;
																											} else {
																												v1330 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1107, v1319, v1091);
																												v1331 = bsl_r(v1107, v1330, v1116);
																												v1333 = v1331;
																												break 'b233;
																											}
																										}
																										'b257: {
																											if v1323 {
																												v1335 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1107, (cx.fp as u64 + 24320), v1091);
																												v1336 = bsl_r(v1107, v1335, v1117);
																												v1341 = v1336;
																												break 'b257;
																											} else {
																												v1338 = b19_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1107, v1319, v1091);
																												v1339 = bsl_r(v1107, v1338, v1117);
																												v1341 = v1339;
																												break 'b257;
																											}
																										}
																										(v1343, v1344, v1345, v1346, v1347, v1348) = (v1107, v1341, v1118, v1318, v28, v1119);
																										'l269: loop {
																											'b297: {
																												v1349 = any(&v1343);
																												if v1349 {
																													v1355 = cne_r(v1344, splat(v52 as u32));
																													v1356 = v1355;
																													v1357 = and_r(v1343, v1356);
																													v1358 = any(&v1357);
																													if v1358 {
																														'b316: {
																															v1361 = (l64(v148)[first(&v1357)] as u64);
																															v1362 = eq64(v148, splat64(v1361 as u64));
																															v1363 = v1362;
																															v1364 = bic_r(v1357, v1363);
																															v1365 = any(&v1364);
																															if v1365 {
																																v1368 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1357, (cx.fp as u64 + 24320), v1344);
																																v1369 = bsl_r(v1357, v1368, v1345);
																																v1374 = v1369;
																																break 'b316;
																															} else {
																																v1371 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1357, v1361, v1344);
																																v1372 = bsl_r(v1357, v1371, v1345);
																																v1374 = v1372;
																																break 'b316;
																															}
																														}
																														v1375 = and_r(v1374, splat(v26 as u32));
																														v1376 = cne_r(v1375, splat(v33 as u32));
																														v1377 = v1376;
																														v1378 = and_r(v1357, v1377);
																														v1379 = bsl_r(v1378, splat(if v1 { u32::MAX } else { 0 }), v1346);
																														v1380 = orr_r(v1347, v1378);
																														v1381 = bic_r(v1357, v1380);
																														v1382 = bic_r(v1381, v1008);
																														v1383 = any(&v1382);
																														if v1383 {
																															'b339: {
																																v1385 = (l64(v148)[first(&v1382)] as u64);
																																v1386 = eq64(v148, splat64(v1385 as u64));
																																v1387 = v1386;
																																v1388 = bic_r(v1382, v1387);
																																v1389 = any(&v1388);
																																if v1389 {
																																	v1392 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1382, (cx.fp as u64 + 24320), v1344, v1333);
																																	v1393 = bsl_r(v1382, v1392, v1348);
																																	v1398 = v1393;
																																	break 'b339;
																																} else {
																																	v1395 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1382, v1385, v1344, v1333);
																																	v1396 = bsl_r(v1382, v1395, v1348);
																																	v1398 = v1396;
																																	break 'b339;
																																}
																															}
																															v1399 = bsl_r(v1382, v1398, v1344);
																															(v1343, v1344, v1345, v1346, v1347, v1348) = (v1382, v1399, v1374, v1379, v1380, v1398);
																															continue 'l269;
																														} else {
																															(v1351, v1352) = (v1379, v1374);
																															break 'b297;
																														}
																													} else {
																														(v1351, v1352) = (v1346, v1345);
																														break 'b297;
																													}
																												} else {
																													(v1351, v1352) = (v1346, v1345);
																													break 'b297;
																												}
																											}
																											v1353 = bic_r(v1107, v1008);
																											(v1177, v1178, v1179, v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188) = (v1353, v1351, v1111, v1112, v1113, v1114, v1115, v1333, v1341, v1352, v1348, v1120);
																											break 'b158;
																										}
																									} else {
																										v1325 = (v1165 == v55);
																										if v1325 {
																											'b246: {
																												v1401 = (l64(v148)[first(&v1107)] as u64);
																												v1402 = eq64(v148, splat64(v1401 as u64));
																												v1403 = v1402;
																												v1404 = bic_r(v1107, v1403);
																												v1405 = any(&v1404);
																												if v1405 {
																													v1409 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1107, (cx.fp as u64 + 24320), v1091);
																													v1410 = bsl_r(v1107, v1409, v1120);
																													v1415 = v1410;
																													break 'b246;
																												} else {
																													v1412 = b20_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1107, v1401, v1091);
																													v1413 = bsl_r(v1107, v1412, v1120);
																													v1415 = v1413;
																													break 'b246;
																												}
																											}
																											v1416 = cgt_r(v1415, splat(v26 as u32));
																											v1417 = bsl_r(v1107, v1416, v1110);
																											(v1177, v1178, v1179, v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188) = (v1107, v1417, v1111, v1112, v1113, v1114, v1115, v1116, v1117, v1118, v1119, v1415);
																											break 'b158;
																										} else {
																											v1407 = bsl_r(v1107, splat(if v0 { u32::MAX } else { 0 }), v1110);
																											(v1419, v1420, v1421, v1422) = (v1107, splat(v33 as u32), v1407, v28);
																											'l236: loop {
																												'b260: {
																													v1423 = any(&v1419);
																													if v1423 {
																														v1428 = add64(v1105, splat64(v56 as u64));
																														v1429 = lda_u8(v1428, v1419);
																														v1430 = v1429;
																														v1431 = clt_r(v1420, v1430);
																														v1432 = v1431;
																														v1433 = and_r(v1419, v1432);
																														v1434 = any(&v1433);
																														if v1434 {
																															v1437 = add64(v1105, splat64(v36 as u64));
																															v1438 = cat_w(v1420, R([vdupq_n_u32(0); 8]));
																															v1439 = mul64(v1438, splat64(v50 as u64));
																															v1440 = add64(v1437, v1439);
																															v1441 = lda_u16(v1440, v1433);
																															v1442 = v1441;
																															v1443 = ceq_r(v1442, splat(v1166 as u32));
																															v1444 = v1443;
																															v1445 = and_r(v1433, v1444);
																															v1446 = bsl_r(v1445, splat(if v1 { u32::MAX } else { 0 }), v1421);
																															v1447 = orr_r(v1422, v1445);
																															v1448 = bic_r(v1433, v1447);
																															v1449 = bic_r(v1448, v1008);
																															v1450 = lda_u16(v1440, v1449);
																															v1451 = v1450;
																															v1452 = cgt_r(v1451, splat(v1166 as u32));
																															v1453 = v1452;
																															v1454 = and_r(v1449, v1453);
																															v1455 = orr_r(v1447, v1454);
																															v1456 = bic_r(v1433, v1455);
																															v1457 = bic_r(v1456, v1008);
																															v1458 = any(&v1457);
																															if v1458 {
																																v1461 = add_r(v1420, splat(v26 as u32));
																																v1462 = bsl_r(v1457, v1461, v1420);
																																(v1419, v1420, v1421, v1422) = (v1457, v1462, v1446, v1455);
																																continue 'l236;
																															} else {
																																v1425 = v1446;
																																break 'b260;
																															}
																														} else {
																															v1425 = v1421;
																															break 'b260;
																														}
																													} else {
																														v1425 = v1421;
																														break 'b260;
																													}
																												}
																												v1426 = bic_r(v1107, v1008);
																												(v1177, v1178, v1179, v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188) = (v1426, v1425, v1111, v1112, v1113, v1114, v1115, v1116, v1117, v1118, v1119, v1120);
																												break 'b158;
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																			v1189 = any(&v1177);
																			if v1189 {
																				v1465 = r64(core::array::from_fn(|j| cx.fp as u64 + 35328 + j as u64 * 32));
																				v1466 = cat_w(v1108, R([vdupq_n_u32(0); 8]));
																				v1467 = mul64(v1466, splat64(v25 as u64));
																				v1468 = add64(v1465, v1467);
																				v1469 = and_r(v1178, splat(1));
																				v1470 = R(core::array::from_fn(|r| vshlq_u32(v1469.0[r], vreinterpretq_s32_u32(vandq_u32(v1057.0[r], vdupq_n_u32(31))))));
																				v1471 = lda_u32(v1468, v1177);
																				v1472 = orr_r(v1471, v1470);
																				sta_u32(v1468, v1177, v1472);
																				(v1145, v1146, v1147, v1148, v1149, v1150, v1151, v1152, v1153, v1154, v1155, v1156) = (v1109, v1178, v1179, v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188);
																				break 'b130;
																			} else {
																				(v1145, v1146, v1147, v1148, v1149, v1150, v1151, v1152, v1153, v1154, v1155, v1156) = (v1109, v1178, v1179, v1180, v1181, v1182, v1183, v1184, v1185, v1186, v1187, v1188);
																				break 'b130;
																			}
																		} else {
																			(v1145, v1146, v1147, v1148, v1149, v1150, v1151, v1152, v1153, v1154, v1155, v1156) = (v1109, v1110, v1111, v1112, v1113, v1114, v1115, v1116, v1117, v1118, v1119, v1120);
																			break 'b130;
																		}
																	}
																}
																v1157 = bic_r(v1107, v1145);
																v1158 = bic_r(v1157, v1008);
																v1159 = any(&v1158);
																if v1159 {
																	v1476 = add_r(v1108, splat(v26 as u32));
																	v1477 = bsl_r(v1158, v1476, v1108);
																	if v1159 {
																		v1480 = (words8(v1477)[first(&v1158)] as u32);
																		v1481 = (v1480 < v48);
																		if v1481 {
																			(v1107, v1108, v1109, v1110, v1111, v1112, v1113, v1114, v1115, v1116, v1117, v1118, v1119, v1120) = (v1158, v1477, v1145, v1146, v1147, v1148, v1149, v1150, v1151, v1152, v1153, v1154, v1155, v1156);
																			continue 'l104;
																		} else {
																			(v1125, v1126, v1127, v1128, v1129, v1130, v1131, v1132, v1133, v1134, v1135) = (v1146, v1147, v1148, v1149, v1150, v1151, v1152, v1153, v1154, v1155, v1156);
																			break 'b105;
																		}
																	} else {
																		(v1125, v1126, v1127, v1128, v1129, v1130, v1131, v1132, v1133, v1134, v1135) = (v1146, v1147, v1148, v1149, v1150, v1151, v1152, v1153, v1154, v1155, v1156);
																		break 'b105;
																	}
																} else {
																	(v1125, v1126, v1127, v1128, v1129, v1130, v1131, v1132, v1133, v1134, v1135) = (v1146, v1147, v1148, v1149, v1150, v1151, v1152, v1153, v1154, v1155, v1156);
																	break 'b105;
																}
															}
														} else {
															(v1125, v1126, v1127, v1128, v1129, v1130, v1131, v1132, v1133, v1134, v1135) = (v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1067, v1068, v1069);
															break 'b105;
														}
													}
													v1136 = bic_r(v1087, v1008);
													v1137 = any(&v1136);
													if v1137 {
														v1486 = add_r(v1057, splat(v26 as u32));
														v1487 = bsl_r(v1136, v1486, v1057);
														(v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1067, v1068, v1069) = (v1136, v1487, v1105, v1125, v1126, v1127, v1128, v1129, v1130, v1131, v1132, v1133, v1134, v1135);
														continue 'l51;
													} else {
														(v1072, v1073, v1074, v1075, v1076, v1077, v1078, v1079, v1080, v1081, v1082, v1083) = (v1105, v1125, v1126, v1127, v1128, v1129, v1130, v1131, v1132, v1133, v1134, v1135);
														break 'b67;
													}
												} else {
													(v1072, v1073, v1074, v1075, v1076, v1077, v1078, v1079, v1080, v1081, v1082, v1083) = (v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1067, v1068, v1069);
													break 'b67;
												}
											} else {
												(v1072, v1073, v1074, v1075, v1076, v1077, v1078, v1079, v1080, v1081, v1082, v1083) = (v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1067, v1068, v1069);
												break 'b67;
											}
										}
										'b84: {
											if v1010 {
												if v1010 {
													v1508 = v1021.wrapping_add(v33);
													v1509 = (v1508 < v61);
													v1510 = bsl_r(v1009, splat(if v1509 { u32::MAX } else { 0 }), splat(if v1 { u32::MAX } else { 0 }));
													v1511 = and_r(v1510, splat(1));
													v1512 = (words8(v1511)[first(&v1009)] as i32);
													v1513 = (v1512 != 0);
													if v1513 {
														v1493 = v33;
														'l106: loop {
															v1494 = v1021.wrapping_add(v1493);
															v1495 = v1494.wrapping_mul(v63);
															v1496 = add_r(splat(v1495 as u32), v1573);
															v1497 = add_r(v1496, v1001);
															v1498 = cat_w(v1497, R([vdupq_n_u32(0); 8]));
															v1499 = mul64(v1498, splat64(v25 as u64));
															v1500 = add64(splat64(v12 as u64), v1499);
															v1501 = r64(core::array::from_fn(|j| cx.fp as u64 + 35328 + j as u64 * 32));
															v1502 = (v1493 as u64);
															v1503 = v1502.wrapping_mul(v25);
															v1504 = add64(v1501, splat64(v1503 as u64));
															v1505 = ld_u32(((cx.fp as u64 + 35328).wrapping_add((v1503 as u64))) as *const u8, iota(0), 32);
															{ let i = words8(v1497); stj_u32(v1009, v1505, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v1010 {
																v1518 = v1493.wrapping_add(v26);
																if v1010 {
																	'b161: {
																		v1521 = (v1518 < v48);
																		if v1521 {
																			v1524 = v1021.wrapping_add(v1518);
																			v1525 = (v1524 < v61);
																			v1526 = bsl_r(v1009, splat(if v1525 { u32::MAX } else { 0 }), splat(if v1521 { u32::MAX } else { 0 }));
																			v1529 = v1526;
																			break 'b161;
																		} else {
																			v1529 = splat(if v1521 { u32::MAX } else { 0 });
																			break 'b161;
																		}
																	}
																	v1530 = and_r(v1529, splat(1));
																	v1531 = (words8(v1530)[first(&v1009)] as i32);
																	v1532 = (v1531 != 0);
																	if v1532 {
																		v1493 = v1518;
																		continue 'l106;
																	} else {
																		break 'b84;
																	}
																} else {
																	break 'b84;
																}
															} else {
																break 'b84;
															}
														}
													} else {
														break 'b84;
													}
												} else {
													break 'b84;
												}
											} else {
												break 'b84;
											}
										}
										if v1010 {
											v1536 = v1021.wrapping_add(v48);
											if v1010 {
												v1539 = (v1536 < v61);
												if v1539 {
													(v1020, v1021, v1022, v1023, v1024, v1025, v1026, v1027, v1028, v1029, v1030, v1031, v1032) = (v1072, v1536, v1073, v1074, v1075, v1076, v1077, v1078, v1079, v1080, v1081, v1082, v1083);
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
