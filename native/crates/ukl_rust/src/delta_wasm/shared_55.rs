//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `po_line`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia6cb7a65f818b296(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>, a6: u64) {
	let mut v8: R<2>;
	let mut v25: R<2>;
	let mut v36: u32;
	let mut v45: u32;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: u64;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v113: R<4>;
	let mut v117: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v366: u64;
	let mut v147: R<4>;
	let mut v357: u64;
	let mut v149: R<4>;
	let mut v360: u64;
	let mut v151: R<4>;
	let mut v363: u64;
	let mut v153: R<4>;
	let mut v368: u64;
	let mut v155: R<4>;
	let mut v359: u64;
	let mut v157: R<4>;
	let mut v362: u64;
	let mut v159: R<4>;
	let mut v365: u64;
	let mut v161: R<4>;
	let mut v358: u64;
	let mut v163: R<4>;
	let mut v361: u64;
	let mut v165: R<4>;
	let mut v364: u64;
	let mut v167: R<4>;
	let mut v367: u64;
	let mut v179: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v186: R<2>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v192: R<2>;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v203: R<4>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v303: R<2>;
	let mut v304: u32;
	let mut v305: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v306: bool;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v322: R<2>;
	let mut v325: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v308: R<2>;
	let mut v224: u32;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v309: R<2>;
	let mut v311: R<4>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v225: bool;
	let mut v345: u32;
	let mut v348: R<2>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v229: R<2>;
	let mut v230: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v353: R<2>;
	let mut v254: R<4>;
	let mut v256: R<4>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v286: R<2>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v45 = (((a1.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v47 = add_r(splat(v45 as u32), mul_r(splat(4u32 as u32), a5));
		v50 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v47), 1);
		v52 = add_r(splat(336u32 as u32), mul_r(splat(4480u32 as u32), a5));
		v53 = add_r(v50, splat(16u32 as u32));
		v56 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v53), 1);
		v57 = add_r(v50, splat(20u32 as u32));
		v60 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v57), 1);
		v61 = add_r(v50, splat(36u32 as u32));
		v64 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v61), 1);
		v65 = add_r(v50, splat(40u32 as u32));
		v68 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v65), 1);
		v69 = add_r(v52, splat(416u32 as u32));
		v71 = add64(splat64(a2 as u64), cat_w(v69, R([vdupq_n_u32(0); 2])));
		v72 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v8, v69), 1);
		{ let i = words2(v69); stj_u32(v8, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v74 = ceq_r(v60, splat(0u32 as u32));
		v76 = orr_r(v74, ceq_r(v60, splat(5u32 as u32)));
		v78 = orr_r(v76, ceq_r(v60, splat(6u32 as u32)));
		v79 = v78;
		v80 = bic_r(v8, v79);
		v83 = add_r(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v64)), splat(12u32 as u32));
		v86 = ldg_u32_o(base_on(&v80, 0u64.wrapping_add((a1 as u64))), ix_on(v80, v83), 1);
		v89 = orr_r(v78, cne_r(v86, splat(0u32 as u32)));
		v90 = and_r(v8, v89);
		v91 = any(&v90);
		if v91 {
			v93 = add_r(v52, splat(16u32 as u32));
			stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v93, 1, v90, splat(0u32 as u32));
			v99 = v90;
			break 'b3;
		} else {
			v99 = v25;
			break 'b3;
		}
	}
	v100 = bic_r(v8, v99);
	v101 = any(&v100);
	if v101 {
		'b8: {
			v103 = fla((fp as u64).wrapping_add(10240), 128);
			v104 = fla((fp as u64).wrapping_add(14336), 128);
			v105 = (l64(a0)[first(&v100) & 7] as u64);
			v107 = eq64(a0, splat64(v105 as u64));
			v108 = bic_r(v100, v107);
			v109 = any(&v108);
			if v109 {
				i8ed038a33bd8cd0a(cx, fp.wrapping_add(24576), v100, a0, splat64(a1 as u64), splat64(a3 as u64), splat64(a2 as u64), a5, v50);
				v113 = fla((fp as u64).wrapping_add(36864), 128);
				cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(36864), &v100, 128);
				break 'b8;
			} else {
				i7e1eb8838bcb0760(cx, fp.wrapping_add(24576), v100, v105, a1, a3, a2, a5, v50);
				v117 = fla((fp as u64).wrapping_add(36864), 128);
				cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(36864), &v100, 128);
				break 'b8;
			}
		}
		cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(14336), &v100, 128);
		v122 = ld_u32(((fp as u64).wrapping_add(14336).wrapping_add(64u64)) as *const u8, iota(0), 128);
		v124 = ceq_r(v122, splat(0u32 as u32));
		v125 = and_r(v100, v124);
		v126 = orr_r(v99, v125);
		v127 = bic_r(v100, v126);
		v128 = any(&v127);
		if v128 {
			'b13: {
				v131 = ceq_r(v56, splat(4294967295u32 as u32));
				v132 = bic_r(v127, v131);
				v135 = bsl_w(v132, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v56, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64));
				v136 = add_r(v52, splat(420u32 as u32));
				v139 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v127, v136), 1);
				v140 = cat_w(v139, R([vdupq_n_u32(0); 2]));
				v142 = eq64(v140, splat64(0u64 as u64));
				v143 = and_r(v127, v142);
				v144 = bsl_w(v143, splat64(1u64 as u64), v140);
				v145 = fla((fp as u64).wrapping_add(18944), 4);
				v366 = (fp as u64).wrapping_add(18944);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v147 = fla((fp as u64).wrapping_add(19200), 4);
				v357 = (fp as u64).wrapping_add(19200);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v149 = fla((fp as u64).wrapping_add(19456), 4);
				v360 = (fp as u64).wrapping_add(19456);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v151 = fla((fp as u64).wrapping_add(19712), 4);
				v363 = (fp as u64).wrapping_add(19712);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v153 = fla((fp as u64).wrapping_add(20224), 4);
				v368 = (fp as u64).wrapping_add(20224);
				{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v155 = fla((fp as u64).wrapping_add(20480), 4);
				v359 = (fp as u64).wrapping_add(20480);
				{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v157 = fla((fp as u64).wrapping_add(20736), 4);
				v362 = (fp as u64).wrapping_add(20736);
				{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v159 = fla((fp as u64).wrapping_add(20992), 4);
				v365 = (fp as u64).wrapping_add(20992);
				{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v161 = fla((fp as u64).wrapping_add(21248), 4);
				v358 = (fp as u64).wrapping_add(21248);
				{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v163 = fla((fp as u64).wrapping_add(21504), 4);
				v361 = (fp as u64).wrapping_add(21504);
				{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v165 = fla((fp as u64).wrapping_add(21760), 4);
				v364 = (fp as u64).wrapping_add(21760);
				{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v167 = fla((fp as u64).wrapping_add(22016), 4);
				v367 = (fp as u64).wrapping_add(22016);
				{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				if ((a6 != 0u64)) {
					id0dc66dc3d823dec(cx, fp.wrapping_add(24576), v127, a2, v52, a6, a5);
					v179 = splat(4u32 as u32);
					break 'b13;
				} else {
					'b17: {
						v174 = ia02fa6a0f59c59c9(cx, fp.wrapping_add(24576), v127, a0, v103, v135, splat(0u32 as u32), v357, v358, splat64(a2 as u64), false, v359);
						v175 = v174;
						v176 = and_r(v127, v175);
						v177 = any(&v176);
						if v177 {
							v207 = ia02fa6a0f59c59c9(cx, fp.wrapping_add(24576), v176, a0, v103, v135, splat(1u32 as u32), v360, v361, splat64(a2 as u64), false, v362);
							v208 = bsl_r(v176, v207, v174);
							v211 = v208;
							break 'b17;
						} else {
							v211 = v174;
							break 'b17;
						}
					}
					'b25: {
						v212 = ceq_r(v174, R([vdupq_n_u32(0); 2]));
						v215 = orr_r(v212, ceq_r(v211, R([vdupq_n_u32(0); 2])));
						v216 = and_r(v127, v215);
						v217 = bic_r(v127, v215);
						v218 = any(&v216);
						if v218 {
							if6e5196433bfb446(cx, fp.wrapping_add(24576), v216, splat64(a2 as u64), v52);
							{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v216, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v216, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							v224 = 3u32;
							break 'b25;
						} else {
							v224 = v36;
							break 'b25;
						}
					}
					v225 = any(&v217);
					if v225 {
						'b35: {
							v227 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(4 * r))));
							v228 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
							v229 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(4 * r))));
							v230 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
							v231 = clt_r(v227, v229);
							v232 = ceq_r(v227, v229);
							v236 = orr_r(v231, and_r(v232, lt64(v228, v230)));
							v237 = bic_r(v217, v236);
							v238 = bsl_r(v237, splat(0u32 as u32), splat(1u32 as u32));
							v239 = and_r(v217, v236);
							v240 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
							v241 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
							v242 = bsl_w(v237, v241, v240);
							v243 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(4 * r))));
							v244 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(4 * r))));
							v245 = bsl_r(v237, v244, v243);
							v247 = bsl_r(v217, bsl_r(v237, splat(1u32 as u32), splat(2u32 as u32)), splat(v224 as u32));
							v248 = ceq_r(v72, splat(2u32 as u32));
							v249 = v248;
							v250 = bic_r(v217, v249);
							v251 = any(&v250);
							if v251 {
								v254 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
								v256 = ia535c5f3056ad31d(cx, fp.wrapping_add(24576), v250, shr64(v254, (16u64 as u32) % 64), v144);
								v258 = bsl_r(v250, ge64(v256, splat64(250u64 as u64)), v248);
								v261 = v258;
								break 'b35;
							} else {
								v261 = v248;
								break 'b35;
							}
						}
						'b38: {
							v262 = v261;
							v263 = and_r(v217, v262);
							v264 = any(&v263);
							if v264 {
								v268 = ia32024fd0f93d37b(cx, fp.wrapping_add(24576), v263, a0, v103, v135, splat64(a4 as u64), add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), splat64(a2 as u64));
								v269 = bsl_r(v263, v268, v261);
								v272 = v269;
								break 'b38;
							} else {
								v272 = v261;
								break 'b38;
							}
						}
						'b41: {
							v273 = v272;
							v274 = and_r(v217, v273);
							v275 = any(&v274);
							if v275 {
								v277 = ia02fa6a0f59c59c9(cx, fp.wrapping_add(24576), v274, a0, v103, v135, splat(2u32 as u32), v363, v364, splat64(a2 as u64), false, v365);
								v278 = bsl_r(v274, v277, v272);
								v281 = v278;
								break 'b41;
							} else {
								v281 = v272;
								break 'b41;
							}
						}
						'b44: {
							v282 = v281;
							v283 = and_r(v217, v282);
							v284 = any(&v283);
							if v284 {
								v286 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r))));
								v287 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
								v288 = clt_r(v286, v245);
								v289 = ceq_r(v286, v245);
								v293 = bsl_r(v283, orr_r(v288, and_r(v289, lt64(v287, v242))), v281);
								v296 = v293;
								break 'b44;
							} else {
								v296 = v281;
								break 'b44;
							}
						}
						v297 = v296;
						v298 = and_r(v217, v297);
						v299 = bsl_r(v298, splat(2u32 as u32), v238);
						v300 = bsl_r(v298, splat(5u32 as u32), v247);
						v301 = ia02fa6a0f59c59c9(cx, fp.wrapping_add(24576), v217, a0, v103, v135, v299, v366, v367, splat64(a2 as u64), true, v368);
						v179 = v300;
						break 'b13;
					} else {
						v179 = splat(v224 as u32);
						break 'b13;
					}
				}
			}
			v180 = add_r(v52, splat(0u32 as u32));
			v182 = add64(splat64(a2 as u64), cat_w(v180, R([vdupq_n_u32(0); 2])));
			v183 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
			stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v180, 1, v127, shr64(v183, (16u64 as u32) % 64));
			v186 = add_r(v52, splat(8u32 as u32));
			v188 = add64(splat64(a2 as u64), cat_w(v186, R([vdupq_n_u32(0); 2])));
			v189 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
			stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v186, 1, v127, shr64(v189, (16u64 as u32) % 64));
			v192 = add_r(v52, splat(16u32 as u32));
			v194 = add64(splat64(a2 as u64), cat_w(v192, R([vdupq_n_u32(0); 2])));
			{ let i = words2(v192); stj_u32(v127, v179, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v196 = add_r(v52, splat(20u32 as u32));
			v198 = add64(splat64(a2 as u64), cat_w(v196, R([vdupq_n_u32(0); 2])));
			v199 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r))));
			stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v196, 1, v127, v199);
			v201 = add_r(v50, splat(44u32 as u32));
			v203 = add64(splat64(a1 as u64), cat_w(v201, R([vdupq_n_u32(0); 2])));
			v204 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v127, v201), 1);
			v205 = add_r(v50, splat(48u32 as u32));
			(v303, v304, v305) = (v127, 0u32, v205);
			'l16: loop {
				'b24: {
					v306 = any(&v303);
					if v306 {
						v322 = add_r(v50, splat(24u32 as u32));
						v325 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v303, v322), 1);
						v327 = clt_r(splat(v304 as u32), v325);
						v328 = and_r(v303, v327);
						v329 = any(&v328);
						if v329 {
							v332 = add_r(v305, splat(8u32 as u32));
							v335 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v328, v332), 1);
							v340 = bsl_r(v328, add_r(v305, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v335)))), v305);
							v341 = bic_r(v328, v126);
							v342 = any(&v341);
							if v342 {
								v345 = v304.wrapping_add(1u32);
								(v303, v304, v305) = (v341, v345, v340);
								continue 'l16;
							} else {
								v308 = v340;
								break 'b24;
							}
						} else {
							v308 = v305;
							break 'b24;
						}
					} else {
						v308 = v305;
						break 'b24;
					}
				}
				'b32: {
					v309 = add_r(v308, splat(12u32 as u32));
					v311 = add64(splat64(a1 as u64), cat_w(v309, R([vdupq_n_u32(0); 2])));
					v312 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v127, v309), 1);
					v313 = and_r(v312, splat(16777216u32 as u32));
					v314 = add_r(v52, splat(24u32 as u32));
					v315 = add_r(v52, splat(1704u32 as u32));
					v316 = i3c6ac46e8ce93c48(cx, fp.wrapping_add(24576), v127, a0, splat64(a1 as u64), v64, v68, v50, splat64(a2 as u64), v314, v315, true);
					v318 = cne_r(v316, splat(0u32 as u32));
					v319 = and_r(v127, v318);
					v320 = any(&v319);
					if v320 {
						v348 = i3c6ac46e8ce93c48(cx, fp.wrapping_add(24576), v319, a0, splat64(a1 as u64), v64, v68, v50, splat64(a2 as u64), v314, v315, false);
						{ let i = words2(v192); stj_u32(v319, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b32;
					} else {
						break 'b32;
					}
				}
				{ let i = words2(v201); stj_u32(v127, v204, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v353 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v127, v309), 1);
				{ let i = words2(v309); stj_u32(v127, orr_r(v353, v313), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			}
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `docs_of_docs_of_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia6cd10006e138d97(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v14: R<2>;
	let mut v59: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v77: u32;
	let mut v81: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: u64;
	let mut v108: u32;
	let mut v109: bool;
	let mut v123: R<2>;
	let mut v120: u32;
	let mut v121: bool;
	let mut v114: u32;
	let mut v115: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: u32;
	let mut v136: R<2>;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v140: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v137: R<2>;
	let mut v158: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v184: u64;
	let mut v185: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v407: u64;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v411: u64;
	let mut v412: u32;
	let mut v413: i64;
	let mut v417: i64;
	let mut v415: i64;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: R<4>;
	let mut v436: u64;
	let mut v203: u64;
	let mut v207: R<2>;
	let mut v419: u64;
	let mut v421: R<2>;
	let mut v424: u64;
	let mut v427: u64;
	let mut v225: u32;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v214: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: u32;
	let mut v226: R<4>;
	let mut v228: u64;
	let mut v434: u64;
	let mut v229: R<4>;
	let mut v231: R<4>;
	let mut v234: R<4>;
	let mut v435: u64;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: R<4>;
	let mut v439: u64;
	let mut v302: u32;
	let mut v244: u32;
	let mut v252: u32;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v254: u64;
	let mut v438: u64;
	let mut v255: R<4>;
	let mut v257: R<4>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: R<4>;
	let mut v442: u64;
	let mut v306: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v270: u32;
	let mut v278: u32;
	let mut v313: u32;
	let mut v314: u32;
	let mut v280: u64;
	let mut v441: u64;
	let mut v281: R<4>;
	let mut v283: R<4>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v323: R<4>;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: R<4>;
	let mut v331: R<2>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v335: R<2>;
	let mut v340: R<2>;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v344: R<2>;
	let mut v349: R<2>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v358: R<2>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v367: R<2>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v376: R<2>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v385: R<2>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v292: u32;
	let mut v394: R<4>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v399: u32;
	v14 = k;
	v59 = 0u32;
	v67 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v69 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3 as u64)) as *const u32).read_unaligned();
	v71 = (fp as u64).wrapping_add(8704);
	v72 = (fp as u64).wrapping_add(14336);
	i37f034e2b89f9f23(cx, fp.wrapping_add(27648), v14);
	v74 = (fp as u64).wrapping_add(44544);
	core::ptr::copy((v74 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
	core::ptr::copy((v72 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v77 = ic2c17aa8155b9af3(cx, fp.wrapping_add(27648), v14, a29);
	if ((v77 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v81 = ib9bd12cf59c960a7(cx, fp.wrapping_add(27648), v14, v77);
			v85 = a1.wrapping_add((((v77.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v88 = a2.wrapping_add(((v77.wrapping_mul(v69) as u64)));
			v94 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v95 = a4.wrapping_add(v94);
			v96 = a5.wrapping_add(v94);
			v97 = a29.wrapping_sub(v81);
			v99 = ceq_r(a30, splat(0u32 as u32));
			v100 = and_r(v14, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v103 = a27.wrapping_add(0u64);
					v108 = (((v95.wrapping_add((((0u32.wrapping_add(v70) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = (v97 >= v108);
					if v109 {
						v123 = splat(if v109 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v120 = (((v96.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v121 = (v120 != 0u32);
							if v121 {
								v136 = splat(if v121 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v132 = (((v96.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v134 = bsl_r(v100, splat(if ((v132 != 0u32)) { u32::MAX } else { 0 }), splat(if v121 { u32::MAX } else { 0 }));
								v136 = v134;
								break 'b13;
							}
						}
						v137 = bsl_r(v100, v136, splat(if v109 { u32::MAX } else { 0 }));
						v123 = v137;
						break 'b8;
					}
				}
				v124 = v123;
				v125 = bic_r(v100, v124);
				v127 = (words2(bsl_r(v125, splat(0u32 as u32), splat(1u32 as u32)))[first(&v100) & 7] as u32);
				(((v103 as u64)) as *mut u32).write_unaligned(v127);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v114 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v115 = (v114 != 0u32);
		if v115 {
			return ;
		} else {
			'b16: {
				v140 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v88 as u64) as *const u8, (v140 as u64) as *mut u8, 24);
				v143 = (((v85.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v144 = if4efe24dd03617c6(cx, fp.wrapping_add(27648), v14, v71, v143);
				v146 = (((v85.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = if4efe24dd03617c6(cx, fp.wrapping_add(27648), v14, v71, v146);
				v148 = (((v140 as u64)) as *const u64).read_unaligned();
				v149 = (v148 as u32);
				v151 = (((v144.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v153 = (((v144.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v151 < v153)) {
					v158 = v151;
					break 'b16;
				} else {
					v158 = v153;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v158)) {
					(v161, v162, v163, v164) = (0u32, 4294967295u32, 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v165 = add_r(splat(v161 as u32), a30);
							v166 = clt_r(v165, splat(v158 as u32));
							v167 = v166;
							v168 = and_r(v14, v167);
							v169 = any(&v168);
							if v169 {
								v184 = (((v144.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v185 = mul_r(splat(4u32 as u32), v165);
								v190 = ld_u32((0u64.wrapping_add((v184 as u64)).wrapping_add((v144 as u64))) as *const u8, ix_on(v168, v185), 1);
								v192 = bsl_r(v168, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v190.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v166);
								v195 = v192;
								break 'b25;
							} else {
								v195 = v166;
								break 'b25;
							}
						}
						'b33: {
							v196 = v195;
							v197 = and_r(v14, v196);
							v198 = any(&v197);
							if v198 {
								'b35: {
									v200 = (fp as u64).wrapping_add(21004);
									v201 = (((v200 as u64)) as *const u32).read_unaligned();
									v202 = fla((fp as u64).wrapping_add(24064), 4);
									v436 = (fp as u64).wrapping_add(24064);
									v203 = (fp as u64).wrapping_add(27648);
									core::ptr::copy((v71 as u64) as *const u8, (v203 as u64) as *mut u8, 176);
									if v198 {
										v225 = 0u32;
										'l34: loop {
											v226 = fla((fp as u64).wrapping_add(34560), 4);
											v228 = ((v225 as u64)).wrapping_mul(8u64);
											v434 = v228.wrapping_shl(5u64 as u32);
											v229 = add64(v226, splat64(v434 as u64));
											v231 = iedd7398fd8dc28ae(cx, fp.wrapping_add(36352), v197, v144, v165, v201.wrapping_add(v225));
											{ let v: R<4> = v231; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v434 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v197, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v434 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v434 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v197, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v434 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											if v198 {
												v244 = v225.wrapping_add(1u32);
												if v198 {
													if ((v244 < 4u32)) {
														v225 = v244;
														continue 'l34;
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
									} else {
										break 'b35;
									}
								}
								'b46: {
									v234 = fla((fp as u64).wrapping_add(34560), 4);
									v435 = (fp as u64).wrapping_add(34560);
									v235 = i8a1a0f00a9e347f5(cx, fp.wrapping_add(36352), v197, splat64(v203 as u64), splat(v149 as u32), v435, v436);
									v236 = bsl_r(v197, v235, splat(if false { u32::MAX } else { 0 }));
									v237 = (fp as u64).wrapping_add(21008);
									v238 = (((v237 as u64)) as *const u32).read_unaligned();
									v239 = fla((fp as u64).wrapping_add(24576), 4);
									v439 = (fp as u64).wrapping_add(24576);
									core::ptr::copy((v71 as u64) as *const u8, (v203 as u64) as *mut u8, 176);
									if v198 {
										v252 = 0u32;
										'l45: loop {
											v254 = ((v252 as u64)).wrapping_mul(8u64);
											v438 = v254.wrapping_shl(5u64 as u32);
											v255 = add64(v234, splat64(v438 as u64));
											v257 = iedd7398fd8dc28ae(cx, fp.wrapping_add(36352), v197, v144, v165, v238.wrapping_add(v252));
											{ let v: R<4> = v257; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v438 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v197, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v438 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v438 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v197, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v438 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											if v198 {
												v270 = v252.wrapping_add(1u32);
												if v198 {
													if ((v270 < 4u32)) {
														v252 = v270;
														continue 'l45;
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											} else {
												break 'b46;
											}
										}
									} else {
										break 'b46;
									}
								}
								'b59: {
									v260 = i8a1a0f00a9e347f5(cx, fp.wrapping_add(36352), v197, splat64(v203 as u64), splat(v149 as u32), v435, v439);
									v262 = bsl_r(v197, and_r(v260, v236), splat(if false { u32::MAX } else { 0 }));
									v263 = (fp as u64).wrapping_add(21012);
									v264 = (((v263 as u64)) as *const u32).read_unaligned();
									v265 = fla((fp as u64).wrapping_add(25088), 4);
									v442 = (fp as u64).wrapping_add(25088);
									core::ptr::copy((v71 as u64) as *const u8, (v203 as u64) as *mut u8, 176);
									if v198 {
										v278 = 0u32;
										'l58: loop {
											v280 = ((v278 as u64)).wrapping_mul(8u64);
											v441 = v280.wrapping_shl(5u64 as u32);
											v281 = add64(v234, splat64(v441 as u64));
											v283 = iedd7398fd8dc28ae(cx, fp.wrapping_add(36352), v197, v144, v165, v264.wrapping_add(v278));
											{ let v: R<4> = v283; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v441 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v197, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v441 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v441 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v197, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v441 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											if v198 {
												v292 = v278.wrapping_add(1u32);
												if v198 {
													if ((v292 < 4u32)) {
														v278 = v292;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v286 = i8a1a0f00a9e347f5(cx, fp.wrapping_add(36352), v197, splat64(v203 as u64), splat(v149 as u32), v435, v442);
								v288 = bsl_r(v197, and_r(v286, v262), splat(if false { u32::MAX } else { 0 }));
								v207 = v288;
								break 'b33;
							} else {
								v207 = splat(if false { u32::MAX } else { 0 });
								break 'b33;
							}
						}
						'b42: {
							v208 = fla((fp as u64).wrapping_add(26112), 8);
							v209 = v207;
							v210 = bic_r(v14, v209);
							v211 = bsl_r(v210, splat(0u32 as u32), splat(1u32 as u32));
							v212 = fla((fp as u64).wrapping_add(26368), 8);
							ib9044d1bbeaeff39(cx, fp.wrapping_add(27648), v14, v211, a30, a31, a27);
							v214 = fla((fp as u64).wrapping_add(30720), 8);
							cpyb((fp as u64).wrapping_add(26368), (fp as u64).wrapping_add(30720), &v14, 8);
							cpyb((fp as u64).wrapping_add(26112), (fp as u64).wrapping_add(26368), &v14, 8);
							v219 = and_r(v195, ceq_r(v207, R([vdupq_n_u32(0); 2])));
							v220 = bic_r(v14, v219);
							v222 = i1cdab0de58b05550(cx, fp.wrapping_add(27648), v14, bsl_r(v220, splat(4294967295u32 as u32), v165), a30, a31, a27);
							if ((v222 < v162)) {
								v302 = v222;
								break 'b42;
							} else {
								v302 = v162;
								break 'b42;
							}
						}
						'b55: {
							v303 = and_r(v14, v209);
							v304 = any(&v303);
							if v304 {
								v306 = fla((fp as u64).wrapping_add(25344), 4);
								v307 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25344)).wrapping_add(0) as *const u32).add(4 * r))));
								v308 = R(core::array::from_fn(|r| vshlq_u32(v307.0[r], vdupq_n_s32(-3))));
								v311 = v308;
								break 'b55;
							} else {
								v311 = splat(v59 as u32);
								break 'b55;
							}
						}
						'b66: {
							v313 = i5c9a47e6c6b75ac0(cx, fp.wrapping_add(27648), v14, bsl_r(v210, splat(0u32 as u32), v311), a30, a31, a27);
							v314 = v163.wrapping_add(v313);
							if v304 {
								v316 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v318 = mul_r(splat(8u32 as u32), add_r(v164, v316));
								v321 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(0u32 as u32))));
								v323 = add64(splat64(v147 as u64), cat_w(v321, R([vdupq_n_u32(0); 2])));
								v324 = (fp as u64).wrapping_add(21000);
								v325 = (((v324 as u64)) as *const u32).read_unaligned();
								v326 = iedd7398fd8dc28ae(cx, fp.wrapping_add(27648), v303, v144, v165, v325);
								{ let i = words2(v321); stj_u64(v303, v326, |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v331 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(1u32 as u32))));
								v333 = add64(splat64(v147 as u64), cat_w(v331, R([vdupq_n_u32(0); 2])));
								v334 = fla((fp as u64).wrapping_add(24064), 4);
								v335 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24064)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v331); stj_u64(v303, cat_w(v335, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v340 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(2u32 as u32))));
								v342 = add64(splat64(v147 as u64), cat_w(v340, R([vdupq_n_u32(0); 2])));
								v343 = fla((fp as u64).wrapping_add(24576), 4);
								v344 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v340); stj_u64(v303, cat_w(v344, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v349 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(3u32 as u32))));
								v351 = add64(splat64(v147 as u64), cat_w(v349, R([vdupq_n_u32(0); 2])));
								v352 = fla((fp as u64).wrapping_add(25088), 4);
								v353 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25088)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v349); stj_u64(v303, cat_w(v353, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v358 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(4u32 as u32))));
								v360 = add64(splat64(v147 as u64), cat_w(v358, R([vdupq_n_u32(0); 2])));
								v361 = fla((fp as u64).wrapping_add(24192), 4);
								v362 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24192)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v358); stj_u64(v303, cat_w(v362, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v367 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(5u32 as u32))));
								v369 = add64(splat64(v147 as u64), cat_w(v367, R([vdupq_n_u32(0); 2])));
								v370 = fla((fp as u64).wrapping_add(24320), 4);
								v371 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v367); stj_u64(v303, cat_w(v371, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v376 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(6u32 as u32))));
								v378 = add64(splat64(v147 as u64), cat_w(v376, R([vdupq_n_u32(0); 2])));
								v379 = fla((fp as u64).wrapping_add(24704), 4);
								v380 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24704)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v376); stj_u64(v303, cat_w(v380, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v385 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(7u32 as u32))));
								v387 = add64(splat64(v147 as u64), cat_w(v385, R([vdupq_n_u32(0); 2])));
								v388 = fla((fp as u64).wrapping_add(24832), 4);
								v389 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24832)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v385); stj_u64(v303, cat_w(v389, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v394 = fla((fp as u64).wrapping_add(26116), 8);
						v395 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v396 = add_r(v164, v395);
						v397 = any(&v14);
						if v397 {
							v399 = v161.wrapping_add(a31);
							if v397 {
								if ((v399 < v158)) {
									(v161, v162, v163, v164) = (v399, v302, v314, v396);
									continue 'l19;
								} else {
									(v171, v172, v173) = (v302, v396, v314);
									break 'b20;
								}
							} else {
								(v171, v172, v173) = (v302, v396, v314);
								break 'b20;
							}
						} else {
							(v171, v172, v173) = (v302, v396, v314);
							break 'b20;
						}
					}
				} else {
					(v171, v172, v173) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v176 = cne_r(a30, splat(0u32 as u32));
			v177 = and_r(v14, v176);
			v178 = bic_r(v14, v177);
			v179 = any(&v178);
			if v179 {
				'b30: {
					v407 = v147.wrapping_add(336u64);
					if ((v171 != 4294967295u32)) {
						v411 = (fp as u64).wrapping_add(21000);
						v412 = (((v411 as u64)) as *const u32).read_unaligned();
						v413 = ib01055a7eb5277cd(cx, fp.wrapping_add(27648), v178, v144, v171, v412);
						v417 = v413;
						break 'b30;
					} else {
						v415 = (9223372036854775808u64 as i64);
						v417 = v415;
						break 'b30;
					}
				}
				(((v407 as u64)) as *mut i64).write_unaligned(v417);
				v419 = v147.wrapping_add(320u64);
				v421 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v172));
				(((v419 as u64)) as *mut u64).write_unaligned((l64(cat_w(v421, R([vdupq_n_u32(0); 2])))[last(&v178)] as u64));
				v424 = v147.wrapping_add(328u64);
				(((v424 as u64)) as *mut u64).write_unaligned((l64(cat_w(v172, R([vdupq_n_u32(0); 2])))[last(&v178)] as u64));
				v427 = v147.wrapping_add(344u64);
				(((v427 as u64)) as *mut u64).write_unaligned(((v173 as u64)));
				(((v96.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v178)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia7388196fdf7f68b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `probe_of_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia75f8246fb6c1760(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32) {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v21: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v47: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a4)) {
			(v12, v13) = (0u32, 0u64);
			'l3: loop {
				v14 = (v12 as u64);
				v18 = (v13 | v14.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32));
				v19 = any(&v1);
				if v19 {
					v47 = v12.wrapping_add(1u32);
					if v19 {
						if ((v47 < a4)) {
							(v12, v13) = (v47, v18);
							continue 'l3;
						} else {
							v21 = v18;
							break 'b4;
						}
					} else {
						v21 = v18;
						break 'b4;
					}
				} else {
					v21 = v18;
					break 'b4;
				}
			}
		} else {
			v21 = 0u64;
			break 'b4;
		}
	}
	v22 = fla((fp as u64).wrapping_add(38144), 376);
	v23 = (fp as u64).wrapping_add(50176);
	i88870a30583ce648(cx, fp.wrapping_add(74752), v1, a0, a1);
	v25 = (fp as u64).wrapping_add(92672);
	core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 376);
	cpy(at((fp as u64).wrapping_add(38144), iota(0), 376), [(v23 as u64); 8], &v1, 376);
	v28 = fla((fp as u64).wrapping_add(38448), 376);
	stj_u32(v1, splat(a4 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 376)) as *mut u8);
	v30 = fla((fp as u64).wrapping_add(38320), 376);
	stj_u64(v1, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(38320)).wrapping_add(j as u64 * 376)) as *mut u8);
	v32 = fla((fp as u64).wrapping_add(38440), 376);
	stj_u32(v1, a3, |j| (((fp as u64).wrapping_add(38440)).wrapping_add(j as u64 * 376)) as *mut u8);
	v34 = fla((fp as u64).wrapping_add(38424), 376);
	stj_u64(v1, splat64(v21 as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 376)) as *mut u8);
	v36 = fla((fp as u64).wrapping_add(38432), 376);
	stj_u64(v1, splat64(v21 as u64), |j| (((fp as u64).wrapping_add(38432)).wrapping_add(j as u64 * 376)) as *mut u8);
	v38 = fla((fp as u64).wrapping_add(62464), 376);
	cpyb((fp as u64).wrapping_add(62464), (fp as u64).wrapping_add(38144), &v1, 376);
	v40 = fla((fp as u64).wrapping_add(6912), 376);
	cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(62464), &v1, 376);
	v42 = fla((fp as u64).wrapping_add(18944), 376);
	cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(6912), &v1, 376);
	return ;
}

/// `ch_chain_reads`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia7a8377a685a5654(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> bool {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v15: bool;
	let mut v16: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: bool;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v30: u32;
	let mut v35: R<2>;
	let mut v43: u32;
	let mut v48: R<2>;
	let mut v60: R<2>;
	let mut v61: u32;
	let mut v62: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: u32;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		v16 = a1.wrapping_add(48u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v20)) {
			(v23, v24, v25, v26) = (v16, v11, 0u32, v15);
			'l3: loop {
				'b10: {
					'b9: {
						v30 = (((a0.wrapping_add(((v23.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v30 == a2)) {
							v43 = (((a0.wrapping_add(((v23.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v43 & 255u32)) == 255u32)) {
								v48 = orr_r(v24, v3);
								(v60, v61, v62) = (v48, v23, true);
								break 'b10;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v54 = (((a0.wrapping_add(((v23.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v58 = v23.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v54))));
					(v60, v61, v62) = (v24, v58, v26);
					break 'b10;
				}
				v63 = bic_r(v3, v60);
				v64 = any(&v63);
				if v64 {
					v66 = v25.wrapping_add(1u32);
					if v64 {
						if ((v66 < v20)) {
							(v23, v24, v25, v26) = (v61, v60, v66, v62);
							continue 'l3;
						} else {
							(v33, v34) = (v60, v62);
							break 'b4;
						}
					} else {
						(v33, v34) = (v60, v62);
						break 'b4;
					}
				} else {
					(v33, v34) = (v60, v62);
					break 'b4;
				}
			}
		} else {
			(v33, v34) = (v11, v15);
			break 'b4;
		}
	}
	v35 = bic_r(v3, v33);
	return (if any(&v35) { false } else { v34 });
}

/// `merge_passes_more`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia7bf8e345fabde0e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v42: bool;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v40: bool;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14336);
		i6be6210647bbee44(cx, fp.wrapping_add(26112), v3, a0, a1, a2, false);
		v14 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v3, a0, v19);
		v21 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(26112), v3, v20, v17);
		v23 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v26 = (((v21.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v3, a0, v27);
		v29 = v26.wrapping_add(12u64);
		v30 = (((v29 as u64)) as *const u32).read_unaligned();
		if ((v30 >= v17)) {
			v42 = false;
			break 'b3;
		} else {
			v34 = 16u32.wrapping_mul(v30);
			(((v29 as u64)) as *mut u32).write_unaligned(v34);
			v36 = v26.wrapping_add(16u64);
			v37 = (((v36 as u64)) as *const u32).read_unaligned();
			(((v36 as u64)) as *mut u32).write_unaligned(((v37 ^ 1u32)));
			v40 = (v34 < v17);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `house_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia7bfcd2e774fd0b0(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v36: R<2>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: bool;
	let mut v124: bool;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: R<2>;
	let mut v134: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v142: u32;
	let mut v143: u64;
	let mut v147: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v284: u32;
	let mut v285: u64;
	let mut v287: u64;
	v36 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v36);
	v90 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v94 = (((v88.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v95 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v36, a27);
	if ((v95 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v99 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v36, v95);
			v103 = a1.wrapping_add((((v95.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v106 = a2.wrapping_add(((v95.wrapping_mul(v85) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = a4.wrapping_add(v112);
			v114 = a5.wrapping_add(v112);
			v116 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v117 = (v116 != 0u32);
			if v117 {
				v124 = v117;
				break 'b5;
			} else {
				v121 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v122 = (v121 != 0u32);
				v124 = v122;
				break 'b5;
			}
		}
		if v124 {
			return ;
		} else {
			v129 = add_r(splat(a27.wrapping_sub(v99).wrapping_mul(8u32) as u32), a28);
			v134 = (((v113.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v136 = cge_r(v129, splat(v134 as u32));
			v137 = and_r(v36, v136);
			v138 = bic_r(v36, v137);
			v139 = any(&v138);
			if v139 {
				v142 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v143 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v142);
				i4af0c832c5fe290d(cx, fp.wrapping_add(20480), v138, v143, v106.wrapping_add(16u64), 16u32);
				v147 = (((v106.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
				if ((((v147.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v153 = v103.wrapping_add(8u64);
					v154 = (((v153 as u64)) as *const u32).read_unaligned();
					v155 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v154);
					(((v155.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
					v158 = (((v153 as u64)) as *const u32).read_unaligned();
					v159 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v158);
					(((v159.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
					v162 = (((v153 as u64)) as *const u32).read_unaligned();
					v163 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v162);
					(((v163.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v166 = (((v153 as u64)) as *const u32).read_unaligned();
					v167 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v166);
					(((v167.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v170 = (((v153 as u64)) as *const u32).read_unaligned();
					v171 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v170);
					(((v171.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v174 = (((v153 as u64)) as *const u32).read_unaligned();
					v175 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v174);
					(((v175.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v178 = (((v153 as u64)) as *const u32).read_unaligned();
					v179 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v178);
					(((v179.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v182 = (((v153 as u64)) as *const u32).read_unaligned();
					v183 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v182);
					(((v183.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v186 = (((v153 as u64)) as *const u32).read_unaligned();
					v187 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v186);
					(((v187.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
					v190 = (((v153 as u64)) as *const u32).read_unaligned();
					v191 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v190);
					(((v191.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
					v194 = (((v153 as u64)) as *const u32).read_unaligned();
					v195 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v194);
					(((v195.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v198 = (((v153 as u64)) as *const u32).read_unaligned();
					v199 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v198);
					(((v199.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v202 = (((v153 as u64)) as *const u32).read_unaligned();
					v203 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v202);
					(((v203.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v206 = (((v153 as u64)) as *const u32).read_unaligned();
					v207 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v206);
					(((v207.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
					v210 = (((v153 as u64)) as *const u32).read_unaligned();
					v211 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v210);
					(((v211.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v214 = (((v153 as u64)) as *const u32).read_unaligned();
					v215 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v214);
					(((v215.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v218 = (((v153 as u64)) as *const u32).read_unaligned();
					v219 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v218);
					(((v219.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v222 = (((v153 as u64)) as *const u32).read_unaligned();
					v223 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v222);
					(((v223.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v226 = (((v153 as u64)) as *const u32).read_unaligned();
					v227 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v226);
					(((v227.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v230 = (((v153 as u64)) as *const u32).read_unaligned();
					v231 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v230);
					(((v231.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v234 = (((v153 as u64)) as *const u32).read_unaligned();
					v235 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v234);
					(((v235.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v238 = (((v153 as u64)) as *const u32).read_unaligned();
					v239 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v238);
					(((v239.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v242 = (((v153 as u64)) as *const u32).read_unaligned();
					v243 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v242);
					(((v243.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v246 = (((v153 as u64)) as *const u32).read_unaligned();
					v247 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v246);
					(((v247.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v250 = (((v153 as u64)) as *const u32).read_unaligned();
					v251 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v250);
					(((v251.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v254 = (((v153 as u64)) as *const u32).read_unaligned();
					v255 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v254);
					(((v255.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v258 = (((v153 as u64)) as *const u32).read_unaligned();
					v259 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v258);
					(((v259.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v262 = (((v153 as u64)) as *const u32).read_unaligned();
					v263 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v262);
					(((v263.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v266 = (((v153 as u64)) as *const u32).read_unaligned();
					v267 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v266);
					(((v267.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v270 = (((v153 as u64)) as *const u32).read_unaligned();
					v271 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v270);
					(((v271.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v274 = (((v153 as u64)) as *const u32).read_unaligned();
					v275 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v274);
					(((v275.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v278 = (((v153 as u64)) as *const u32).read_unaligned();
					v279 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v278);
					(((v279.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v282 = (((v153 as u64)) as *const u32).read_unaligned();
					v283 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v87, v282);
					v284 = (((v153 as u64)) as *const u32).read_unaligned();
					v285 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v138, v94, v284);
					v287 = (((v285.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20480), v138, v283, v287);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia7cd0f33a5fc0408(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64) -> R<4> {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v2 = k;
	v7 = shr64(a0, (32u64 as u32) % 64);
	v8 = and_r(a0, splat64(4294967295u64 as u64));
	v9 = a1.wrapping_shr(32u64 as u32);
	v10 = (a1 & 4294967295u64);
	v11 = ne64(v7, splat64(0u64 as u64));
	v14 = and_r(v11, splat(if ((v9 != 0u64)) { u32::MAX } else { 0 }));
	v15 = and_r(v2, v14);
	v16 = bic_r(v2, v15);
	v17 = mul64(v7, splat64(v10 as u64));
	v19 = add64(v17, mul64(v8, splat64(v9 as u64)));
	v21 = lt64(splat64(4294967295u64 as u64), v19);
	v22 = and_r(v16, v21);
	v23 = orr_r(v15, v22);
	v24 = bic_r(v16, v23);
	v25 = mul64(v8, splat64(v10 as u64));
	v27 = add64(v25, shl64(v19, (32u64 as u32) % 64));
	v29 = lt64(v27, v25);
	v30 = bic_r(v24, v29);
	return bsl_w(v24, bsl_w(v30, v27, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `pcol_whole`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia80ca91605562d6a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: i64;
	let mut v23: i64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: i64;
	let mut v21: i64;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = i178f3d10b8974fa4(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = (v10 as u64);
			v16 = v14.wrapping_shl(((v8 as u64)) as u32);
			v18 = i178f3d10b8974fa4(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(72u64), a1);
			v21 = (((v16 | ((v18 as u64)))) as i64);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wv_xval`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia81d889aef8b2ec5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v10 = add64(a0, splat64(176u64 as u64));
		v11 = lda_u64(v10, v1);
		v14 = lda_u32_o(add64(v11, cat_w(a1, R([vdupq_n_u32(0); 2]))), v1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = lda_u64(v10, v17);
			v25 = lda_u32_o(add64(v21, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v17);
			v26 = i47ce0bca3b434161(cx, fp.wrapping_add(10240), v17, a0, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v7 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v18);
		if v30 {
			v32 = lda_u64(v10, v18);
			v36 = lda_u32_o(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
			v37 = cat_w(v36, R([vdupq_n_u32(0); 2]));
			v41 = lda_u32_o(add64(v32, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
			v46 = bsl_w(v18, orr_r(v37, shl64(cat_w(v41, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v29);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v29;
			break 'b6;
		}
	}
	return v49;
}

/// `po_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia826385cc5313f01(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v11 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v13 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1 as u64)) as *const u64).read_unaligned();
		if ((a2 < 64u32)) {
			v17 = v13.wrapping_add(1704u32);
			v22 = (((v11.wrapping_add(((v17.wrapping_add(4u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = splat(v22 as u32);
			break 'b3;
		} else {
			v25 = ibd4b2407f9136e66(cx, fp.wrapping_add(11776), v0, a0, v14, a1.wrapping_add(72u64), a2);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `enc_stats`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia82ab92d1af07ddf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v0: R<2>;
	let mut v28: i64;
	let mut v32: i64;
	let mut v36: u64;
	let mut v40: i64;
	let mut v44: u64;
	let mut v48: i64;
	let mut v52: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: i64;
	let mut v68: i64;
	let mut v72: i64;
	let mut v73: u64;
	v0 = k;
	v28 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const i64).read_unaligned();
	v32 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
	v36 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
	v40 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
	v44 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
	v52 = (((a0.wrapping_add(((a1.wrapping_add(48u32) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = (((a0.wrapping_add(((a1.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	v60 = (((a0.wrapping_add(((a1.wrapping_add(60u32) as u64))) as u64)) as *const u32).read_unaligned();
	v64 = (((a0.wrapping_add(((a1.wrapping_add(64u32) as u64))) as u64)) as *const i64).read_unaligned();
	v68 = (((a0.wrapping_add(((a1.wrapping_add(72u32) as u64))) as u64)) as *const i64).read_unaligned();
	v72 = (((a0.wrapping_add(((a1.wrapping_add(80u32) as u64))) as u64)) as *const i64).read_unaligned();
	v73 = (fp as u64).wrapping_add(3584);
	(((v73.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v28);
	(((v73.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v32);
	(((v73.wrapping_add(16u64) as u64)) as *mut i64).write_unaligned(v64);
	(((v73.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(v68);
	(((v73.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned(v72);
	(((v73.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v36);
	(((v73.wrapping_add(48u64) as u64)) as *mut i64).write_unaligned(v40);
	(((v73.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v44);
	(((v73.wrapping_add(64u64) as u64)) as *mut i64).write_unaligned(v48);
	(((v73.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v52);
	(((v73.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v56);
	(((v73.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v60);
	return ;
}

/// `probe_bound`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia82dbb37448ca055(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> R<2> {
	let mut v11: R<2>;
	let mut v32: u32;
	let mut v39: u64;
	let mut v40: bool;
	let mut v42: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: u64;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: u64;
	let mut v113: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v123: u64;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: bool;
	let mut v145: R<2>;
	let mut v147: R<4>;
	let mut v154: R<4>;
	let mut v155: i64;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v174: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v176: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v238: u32;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v186: R<2>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v177: R<2>;
	let mut v247: u32;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v252: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v212: R<2>;
	let mut v259: bool;
	let mut v267: u32;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v281: u64;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v261: u32;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v297: R<2>;
	let mut v310: bool;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v358: R<4>;
	let mut v360: R<4>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v371: u32;
	let mut v372: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v333: bool;
	let mut v373: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v375: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v385: R<4>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: u32;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v399: u32;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: u32;
	let mut v459: R<2>;
	let mut v461: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: bool;
	let mut v410: u32;
	let mut v411: bool;
	let mut v403: R<2>;
	let mut v470: u64;
	let mut v474: R<4>;
	let mut v476: R<4>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v483: R<2>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v493: R<4>;
	let mut v494: i64;
	let mut v495: R<4>;
	let mut v496: u64;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<4>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v518: R<2>;
	let mut v519: u32;
	let mut v520: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v443: u32;
	let mut v444: u32;
	let mut v446: R<2>;
	let mut v449: R<2>;
	let mut v504: R<4>;
	let mut v508: R<4>;
	let mut v521: bool;
	let mut v422: R<4>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v429: u64;
	let mut v436: R<2>;
	let mut v512: R<4>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v516: R<2>;
	let mut v531: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v523: R<2>;
	let mut v439: u32;
	let mut v451: u32;
	let mut v539: R<4>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v546: R<2>;
	let mut v547: u32;
	let mut v549: R<2>;
	let mut v552: R<2>;
	let mut v553: u32;
	let mut v554: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v529: R<2>;
	let mut v555: bool;
	let mut v564: u32;
	let mut v565: bool;
	let mut v557: R<2>;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: bool;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v598: R<2>;
	let mut v576: R<4>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v583: u64;
	let mut v590: R<2>;
	let mut v611: u32;
	let mut v606: R<4>;
	let mut v593: u32;
	let mut v600: R<4>;
	let mut v601: u32;
	let mut v607: R<4>;
	let mut v609: R<2>;
	let mut v626: u32;
	let mut v602: i64;
	let mut v604: R<4>;
	let mut v617: u32;
	let mut v620: u32;
	v11 = k;
	v32 = 0u32;
	v39 = 0u64;
	v40 = false;
	v42 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v11, splat(v42 as u32), splat64(v39 as u64), splat64(v39 as u64), splat64(v39 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v40 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		v56 = any(&v44);
		if v56 {
			v59 = cne_r(v45, splat(4294967295u32 as u32));
			v60 = and_r(v44, v59);
			v61 = any(&v60);
			if v61 {
				v64 = fla((fp as u64).wrapping_add(768), 80);
				v65 = fla((fp as u64).wrapping_add(3328), 80);
				i7f2369e7e182d623(cx, fp.wrapping_add(9216), v60, a0, v45);
				v67 = fla((fp as u64).wrapping_add(17920), 80);
				cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(17920), &v60, 80);
				cpyb((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(3328), &v60, 80);
				v71 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v73 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(24u64)) as *const u8, iota(0), 80);
				v75 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(32u64)) as *const u8, iota(0), 80);
				v77 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(40u64)) as *const u8, iota(0), 80);
				v79 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v81 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v83 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v85 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(56u64)) as *const u8, iota(0), 80);
				v87 = cne_r(ld_u8(((fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
				v88 = bsl_w(v60, v71, v46);
				v89 = bsl_w(v60, v73, v47);
				v90 = bsl_w(v60, v75, v48);
				v91 = bsl_r(v60, v77, v49);
				v92 = bsl_r(v60, v79, v50);
				v93 = bsl_r(v60, v81, v51);
				v94 = bsl_r(v60, v83, v52);
				v95 = bsl_r(v60, v85, v53);
				v96 = bsl_r(v60, v87, v54);
				v97 = sub_r(v93, v92);
				v98 = a0.wrapping_add(184u64);
				{ let f = at((fp as u64).wrapping_add(768), iota(0), 80); core::ptr::copy(f[first(&v60) & 7] as *const u8, (v98 as u64) as *mut u8, 80); }
				v101 = ceq_r(v97, splat(0u32 as u32));
				v102 = and_r(v60, v101);
				v103 = bic_r(v60, v102);
				v104 = any(&v103);
				if v104 {
					'b12: {
						v107 = v96;
						v108 = and_r(v103, v107);
						v109 = any(&v108);
						if v109 {
							'b13: {
								v112 = a0.wrapping_add(304u64);
								v113 = (((v112 as u64)) as *const u32).read_unaligned();
								if ((v113 != 0u32)) {
									v123 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v131 = lda_u64(add64(v88, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v123.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v108);
									v134 = v131;
									break 'b13;
								} else {
									v134 = splat64(0u64 as u64);
									break 'b13;
								}
							}
							v136 = eq64(v134, splat64(0u64 as u64));
							v137 = and_r(v108, v136);
							v139 = bsl_r(v137, add_r(v55, v97), v55);
							v140 = orr_r(v102, v137);
							v141 = bic_r(v108, v140);
							v142 = any(&v141);
							if v142 {
								v145 = lda_u32(add64(v88, splat64(632u64 as u64)), v141);
								v147 = v134;
								v154 = mul64(shr64(add64(add64(v147, mul64(splat64(4u64 as u64), add64(cat_w(v145, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v155 = i68d48602704be2a7(cx, fp.wrapping_add(9216), v141, a0, 0u32);
								v168 = lda_u32(add64(v88, add64(v134, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v155 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v145)), R([vdupq_n_u32(0); 2])))), v141);
								(v171, v172, v173) = (v141, v168, v139);
								'l20: loop {
									'b28: {
										v174 = any(&v171);
										if v174 {
											v180 = cne_r(v172, splat(0u32 as u32));
											v181 = and_r(v171, v180);
											v182 = any(&v181);
											if v182 {
												'b35: {
													v186 = sub_r(add_r(v92, v172), splat(1u32 as u32));
													v187 = (((v112 as u64)) as *const u32).read_unaligned();
													v188 = id20b50c58133c5f7(cx, fp.wrapping_add(9216), v181, splat64(a0 as u64), v64, v186, splat(v187 as u32));
													v189 = ceq_r(v188, splat((0i64 as i32) as u32));
													v190 = v189;
													v191 = and_r(v181, v190);
													v192 = any(&v191);
													if v192 {
														v195 = iaa544871869a0157(cx, fp.wrapping_add(9216), v191, splat64(a0 as u64), v64, v186);
														v197 = bsl_r(v191, ceq_r(v195, R([vdupq_n_u32(0); 2])), v189);
														v200 = v197;
														break 'b35;
													} else {
														v200 = v189;
														break 'b35;
													}
												}
												v201 = v200;
												v202 = and_r(v181, v201);
												v204 = bsl_r(v202, add_r(v173, splat(1u32 as u32)), v173);
												if v182 {
													v212 = lda_u32(add64(v88, add64(v154, cat_w(mul_r(splat(4u32 as u32), sub_r(v172, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v181);
													(v171, v172, v173) = (v181, v212, v204);
													continue 'l20;
												} else {
													v176 = v204;
													break 'b28;
												}
											} else {
												v176 = v173;
												break 'b28;
											}
										} else {
											v176 = v173;
											break 'b28;
										}
									}
									v177 = orr_r(v140, v141);
									(v117, v118) = (v177, v176);
									break 'b12;
								}
							} else {
								(v117, v118) = (v140, v139);
								break 'b12;
							}
						} else {
							(v117, v118) = (v102, v55);
							break 'b12;
						}
					}
					v119 = bic_r(v103, v117);
					v120 = any(&v119);
					if v120 {
						'b21: {
							v215 = a0.wrapping_add(304u64);
							v216 = (((v215 as u64)) as *const u32).read_unaligned();
							v217 = (v216 != 0u32);
							if v217 {
								v220 = i6f1c697d4e3e6434(cx, fp.wrapping_add(9216), v119, a0, v45);
								v222 = bsl_r(v119, ceq_r(v220, R([vdupq_n_u32(0); 2])), splat(if v217 { u32::MAX } else { 0 }));
								v225 = v222;
								break 'b21;
							} else {
								v225 = splat(if v217 { u32::MAX } else { 0 });
								break 'b21;
							}
						}
						v226 = v225;
						v227 = and_r(v119, v226);
						v228 = orr_r(v117, v227);
						v229 = bic_r(v119, v228);
						v230 = any(&v229);
						if v230 {
							v232 = i4c0ed0559496fac9(cx, fp.wrapping_add(9216), v229, splat64(a0 as u64), v64);
							v233 = v232;
							v234 = and_r(v229, v233);
							v235 = a0.wrapping_add(332u64);
							v236 = (((base_on(&v234, (v235 as u64)) as u64)) as *const u32).read_unaligned();
							v237 = a0.wrapping_add(328u64);
							v238 = (((base_on(&v234, (v237 as u64)) as u64)) as *const u32).read_unaligned();
							v241 = bsl_r(v234, add_r(v118, splat(v236.wrapping_sub(v238) as u32)), v118);
							v242 = orr_r(v228, v234);
							v243 = bic_r(v229, v242);
							v244 = any(&v243);
							if v244 {
								v247 = (((v215 as u64)) as *const u32).read_unaligned();
								if ((v247 == 0u32)) {
									v252 = bsl_r(v243, add_r(v241, v97), v241);
									(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v252);
									continue 'l1;
								} else {
									if v244 {
										(v257, v258) = (v243, splat(0u32 as u32));
										'l40: loop {
											'b45: {
												v259 = any(&v257);
												if v259 {
													'b46: {
														v267 = (((v215 as u64)) as *const u32).read_unaligned();
														v268 = clt_r(v258, splat(v267 as u32));
														v270 = and_r(v268, clt_r(v258, v95));
														v271 = v270;
														v272 = and_r(v257, v271);
														v273 = any(&v272);
														if v273 {
															v278 = lda_u8(add64(v89, cat_w(v258, R([vdupq_n_u32(0); 2]))), v272);
															v279 = v278;
															v281 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v288 = bsl_r(v272, ceq_r(v279, and_r((lo::<2, 4>(shrv64(splat64(v281 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v258), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v270);
															v291 = v288;
															break 'b46;
														} else {
															v291 = v270;
															break 'b46;
														}
													}
													v292 = v291;
													v293 = and_r(v257, v292);
													v294 = any(&v293);
													if v294 {
														v297 = bsl_r(v293, add_r(v258, splat(1u32 as u32)), v258);
														(v257, v258) = (v293, v297);
														continue 'l40;
													} else {
														break 'b45;
													}
												} else {
													break 'b45;
												}
											}
											'b52: {
												v261 = (((v215 as u64)) as *const u32).read_unaligned();
												v263 = ceq_r(v258, splat(v261 as u32));
												v264 = and_r(v243, v263);
												v265 = any(&v264);
												if v265 {
													(v307, v308, v309) = (v264, v92, v93);
													'l51: loop {
														'b59: {
															v310 = any(&v307);
															if v310 {
																v313 = clt_r(v308, v309);
																v314 = and_r(v307, v313);
																v315 = any(&v314);
																if v315 {
																	v319 = R(core::array::from_fn(|r| vshlq_u32(add_r(v308, v309).0[r], vdupq_n_s32(-1))));
																	v320 = id20b50c58133c5f7(cx, fp.wrapping_add(9216), v314, splat64(a0 as u64), v64, v319, v258);
																	v322 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v320.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v323 = and_r(v314, v322);
																	v324 = bic_r(v314, v322);
																	v326 = bsl_r(v323, add_r(v319, splat(1u32 as u32)), v308);
																	v327 = bsl_r(v324, v319, v309);
																	(v307, v308, v309) = (v314, v326, v327);
																	continue 'l51;
																} else {
																	(v330, v331, v332) = (v264, v308, v93);
																	break 'b59;
																}
															} else {
																(v330, v331, v332) = (v264, v308, v93);
																break 'b59;
															}
														}
														'l59: loop {
															'b67: {
																v333 = any(&v330);
																if v333 {
																	v341 = clt_r(v331, v332);
																	v342 = and_r(v330, v341);
																	v343 = any(&v342);
																	if v343 {
																		v347 = R(core::array::from_fn(|r| vshlq_u32(add_r(v331, v332).0[r], vdupq_n_s32(-1))));
																		v348 = id20b50c58133c5f7(cx, fp.wrapping_add(9216), v342, splat64(a0 as u64), v64, v347, v258);
																		v350 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v348.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v351 = and_r(v342, v350);
																		v352 = bic_r(v342, v350);
																		v354 = bsl_r(v351, add_r(v347, splat(1u32 as u32)), v331);
																		v355 = bsl_r(v352, v347, v332);
																		(v330, v331, v332) = (v342, v354, v355);
																		continue 'l59;
																	} else {
																		break 'b67;
																	}
																} else {
																	break 'b67;
																}
															}
															v337 = bsl_r(v264, add_r(v241, sub_r(v331, v308)), v241);
															v338 = orr_r(v242, v264);
															(v302, v303) = (v338, v337);
															break 'b52;
														}
													}
												} else {
													(v302, v303) = (v242, v241);
													break 'b52;
												}
											}
											v304 = bic_r(v243, v302);
											v305 = any(&v304);
											if v305 {
												v358 = fla((fp as u64).wrapping_add(9216), 80);
												cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(768), &v304, 80);
												v360 = fla((fp as u64).wrapping_add(9280), 80);
												v361 = cne_r(ld_u8(((fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
												v362 = v361;
												v363 = bic_r(v304, v362);
												v364 = ld_u64(((fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
												v366 = lda_u32(add64(v364, splat64(36u64 as u64)), v363);
												v367 = bsl_r(v363, v366, splat(0u32 as u32));
												(v370, v371, v372) = (v304, 0u32, splat(4294967295u32 as u32));
												'l60: loop {
													'b70: {
														v373 = any(&v370);
														if v373 {
															v377 = clt_r(splat(v371 as u32), v367);
															v380 = and_r(v377, ceq_r(v372, splat(4294967295u32 as u32)));
															v381 = and_r(v370, v380);
															v382 = any(&v381);
															if v382 {
																v385 = ib737ef52a56dbd2f(cx, fp.wrapping_add(9216), v381, v64, v371);
																v387 = lda_u32(add64(v385, splat64(4u64 as u64)), v381);
																v388 = ceq_r(v387, splat(2u32 as u32));
																v389 = v388;
																v390 = and_r(v381, v389);
																v392 = lda_u32(add64(v385, splat64(0u64 as u64)), v390);
																v393 = (((base_on(&v390, (v215 as u64)) as u64)) as *const u32).read_unaligned();
																v395 = and_r(v388, cge_r(v392, splat(v393 as u32)));
																(v398, v399, v400) = (v381, 0u32, v395);
																'l71: loop {
																	'b80: {
																		v401 = any(&v398);
																		if v401 {
																			'b84: {
																				v410 = (((v215 as u64)) as *const u32).read_unaligned();
																				v411 = (v399 < v410);
																				if v411 {
																					v414 = bsl_r(v398, v400, splat(if v411 { u32::MAX } else { 0 }));
																					v417 = v414;
																					break 'b84;
																				} else {
																					v417 = splat(if v411 { u32::MAX } else { 0 });
																					break 'b84;
																				}
																			}
																			v418 = v417;
																			v419 = and_r(v398, v418);
																			v420 = any(&v419);
																			if v420 {
																				v422 = add64(v385, splat64(8u64 as u64));
																				v426 = lda_u16(add64(v422, splat64(((2u32.wrapping_mul(v399) as u64)) as u64)), v419);
																				v427 = v426;
																				v429 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v436 = bsl_r(v419, ceq_r(v427, splat(((((v429.wrapping_shr(((4u32.wrapping_mul(v399) as u64)) as u32) as u32)) & 15u32)) as u32)), v400);
																				if v420 {
																					v439 = v399.wrapping_add(1u32);
																					(v398, v399, v400) = (v419, v439, v436);
																					continue 'l71;
																				} else {
																					v403 = v436;
																					break 'b80;
																				}
																			} else {
																				v403 = v400;
																				break 'b80;
																			}
																		} else {
																			v403 = v400;
																			break 'b80;
																		}
																	}
																	'b92: {
																		v405 = ceq_r(v403, R([vdupq_n_u32(0); 2]));
																		v406 = and_r(v381, v405);
																		v407 = bic_r(v381, v406);
																		v408 = any(&v407);
																		if v408 {
																			ib4df7764d88c4456(cx, fp.wrapping_add(9216), v407, splat64(a0 as u64), v385);
																			v443 = (((v235 as u64)) as *const u32).read_unaligned();
																			v444 = (((v237 as u64)) as *const u32).read_unaligned();
																			v446 = bsl_r(v407, splat(v443.wrapping_sub(v444) as u32), v372);
																			v449 = v446;
																			break 'b92;
																		} else {
																			v449 = v372;
																			break 'b92;
																		}
																	}
																	if v382 {
																		v451 = v371.wrapping_add(1u32);
																		(v370, v371, v372) = (v381, v451, v449);
																		continue 'l60;
																	} else {
																		v375 = v449;
																		break 'b70;
																	}
																}
															} else {
																v375 = v372;
																break 'b70;
															}
														} else {
															v375 = v372;
															break 'b70;
														}
													}
													if v305 {
														'b83: {
															v454 = ceq_r(v375, splat(4294967295u32 as u32));
															v455 = v454;
															v456 = and_r(v304, v455);
															v457 = (((base_on(&v456, (v215 as u64)) as u64)) as *const u32).read_unaligned();
															v459 = and_r(v454, splat(if ((v457 == 1u32)) { u32::MAX } else { 0 }));
															v461 = and_r(v459, ne64(v90, splat64(0u64 as u64)));
															v464 = and_r(v461, cne_r(v91, splat(2u32 as u32)));
															v465 = and_r(v304, v464);
															v466 = any(&v465);
															if v466 {
																v470 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v474 = i9d4f360786739392(cx, fp.wrapping_add(9216), v465, v90, splat(((((v470.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
																v476 = v474;
																v478 = ne64(v476, splat64(0u64 as u64));
																v479 = and_r(v465, v478);
																v480 = any(&v479);
																if v480 {
																	'b93: {
																		v493 = fla((fp as u64).wrapping_add(7168), 4);
																		v494 = i68d48602704be2a7(cx, fp.wrapping_add(9216), v479, a0, 0u32);
																		v495 = fla((fp as u64).wrapping_add(7424), 4);
																		v496 = (l64(v476)[first(&v479) & 7] as u64);
																		v498 = eq64(v476, splat64(v496 as u64));
																		v499 = bic_r(v479, v498);
																		v500 = any(&v499);
																		if v500 {
																			i871e45a610114201(cx, fp.wrapping_add(9216), v479, v476, splat64(v494 as u64));
																			v504 = fla((fp as u64).wrapping_add(10752), 4);
																			cpyw((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(10752), &v479, 8);
																			break 'b93;
																		} else {
																			i1d4278034bef859e(cx, fp.wrapping_add(9216), v479, v496, splat64(v494 as u64));
																			v508 = fla((fp as u64).wrapping_add(10752), 4);
																			cpyw((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(10752), &v479, 8);
																			break 'b93;
																		}
																	}
																	cpyw((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(7424), &v479, 8);
																	v512 = fla((fp as u64).wrapping_add(7296), 4);
																	v513 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7296)).wrapping_add(0) as *const u32).add(4 * r))));
																	v514 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r))));
																	v516 = bsl_r(v479, sub_r(v513, v514), v375);
																	v483 = v516;
																	break 'b83;
																} else {
																	v483 = v375;
																	break 'b83;
																}
															} else {
																v483 = v375;
																break 'b83;
															}
														}
														cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(768), &v304, 80);
														v485 = cne_r(ld_u8(((fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
														v486 = v485;
														v487 = bic_r(v304, v486);
														v488 = ld_u64(((fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v490 = lda_u32(add64(v488, splat64(36u64 as u64)), v487);
														v491 = bsl_r(v487, v490, splat(0u32 as u32));
														(v518, v519, v520) = (v304, 0u32, v483);
														'l89: loop {
															'b102: {
																v521 = any(&v518);
																if v521 {
																	v531 = clt_r(splat(v519 as u32), v491);
																	v534 = and_r(v531, ceq_r(v520, splat(4294967295u32 as u32)));
																	v535 = and_r(v518, v534);
																	v536 = any(&v535);
																	if v536 {
																		v539 = ib737ef52a56dbd2f(cx, fp.wrapping_add(9216), v535, v64, v519);
																		v541 = lda_u32(add64(v539, splat64(4u64 as u64)), v535);
																		v542 = ceq_r(v541, splat(0u32 as u32));
																		v543 = v542;
																		v544 = and_r(v535, v543);
																		v546 = lda_u32(add64(v539, splat64(0u64 as u64)), v544);
																		v547 = (((base_on(&v544, (v215 as u64)) as u64)) as *const u32).read_unaligned();
																		v549 = and_r(v542, ceq_r(v546, splat(v547 as u32)));
																		(v552, v553, v554) = (v535, 0u32, v549);
																		'l103: loop {
																			'b108: {
																				v555 = any(&v552);
																				if v555 {
																					'b109: {
																						v564 = (((v215 as u64)) as *const u32).read_unaligned();
																						v565 = (v553 < v564);
																						if v565 {
																							v568 = bsl_r(v552, v554, splat(if v565 { u32::MAX } else { 0 }));
																							v571 = v568;
																							break 'b109;
																						} else {
																							v571 = splat(if v565 { u32::MAX } else { 0 });
																							break 'b109;
																						}
																					}
																					v572 = v571;
																					v573 = and_r(v552, v572);
																					v574 = any(&v573);
																					if v574 {
																						v576 = add64(v539, splat64(8u64 as u64));
																						v580 = lda_u16(add64(v576, splat64(((2u32.wrapping_mul(v553) as u64)) as u64)), v573);
																						v581 = v580;
																						v583 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v590 = bsl_r(v573, ceq_r(v581, splat(((((v583.wrapping_shr(((4u32.wrapping_mul(v553) as u64)) as u32) as u32)) & 15u32)) as u32)), v554);
																						if v574 {
																							v593 = v553.wrapping_add(1u32);
																							(v552, v553, v554) = (v573, v593, v590);
																							continue 'l103;
																						} else {
																							v557 = v590;
																							break 'b108;
																						}
																					} else {
																						v557 = v554;
																						break 'b108;
																					}
																				} else {
																					v557 = v554;
																					break 'b108;
																				}
																			}
																			'b116: {
																				v559 = ceq_r(v557, R([vdupq_n_u32(0); 2]));
																				v560 = and_r(v535, v559);
																				v561 = bic_r(v535, v560);
																				v562 = any(&v561);
																				if v562 {
																					'b121: {
																						if v562 {
																							v611 = (((v215 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v611)) {
																								(v600, v601) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l124: loop {
																									v602 = i68d48602704be2a7(cx, fp.wrapping_add(9216), v561, a0, v601);
																									v604 = i7040a244e02087ff(cx, fp.wrapping_add(9216), v561, v88, 0u32, v600, splat64(((v602 as u64)) as u64));
																									if v562 {
																										v617 = v601.wrapping_add(1u32);
																										if v562 {
																											v620 = (((v215 as u64)) as *const u32).read_unaligned();
																											if ((v617 < v620)) {
																												(v600, v601) = (v604, v617);
																												continue 'l124;
																											} else {
																												v606 = v604;
																												break 'b121;
																											}
																										} else {
																											v606 = v604;
																											break 'b121;
																										}
																									} else {
																										v606 = v604;
																										break 'b121;
																									}
																								}
																							} else {
																								v606 = splat64(2611923443488327891u64 as u64);
																								break 'b121;
																							}
																						} else {
																							v606 = splat64(2611923443488327891u64 as u64);
																							break 'b121;
																						}
																					}
																					v607 = i36518ad62d7e5d56(cx, fp.wrapping_add(9216), v561, v88, 0u32, v519, v606);
																					v609 = bsl_r(v561, (lo::<2, 4>(v607)), v520);
																					v598 = v609;
																					break 'b116;
																				} else {
																					v598 = v520;
																					break 'b116;
																				}
																			}
																			if v536 {
																				v626 = v519.wrapping_add(1u32);
																				(v518, v519, v520) = (v535, v626, v598);
																				continue 'l89;
																			} else {
																				v523 = v598;
																				break 'b102;
																			}
																		}
																	} else {
																		v523 = v520;
																		break 'b102;
																	}
																} else {
																	v523 = v520;
																	break 'b102;
																}
															}
															v525 = ceq_r(v523, splat(4294967295u32 as u32));
															v526 = bic_r(v304, v525);
															v529 = bsl_r(v304, add_r(v303, bsl_r(v526, v523, v97)), v303);
															(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v529);
															continue 'l1;
														}
													} else {
														(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v303);
														continue 'l1;
													}
												}
											} else {
												(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v303);
												continue 'l1;
											}
										}
									} else {
										(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v241);
										continue 'l1;
									}
								}
							} else {
								(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v241);
								continue 'l1;
							}
						} else {
							(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v118);
							continue 'l1;
						}
					} else {
						(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v118);
						continue 'l1;
					}
				} else {
					(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v55);
					continue 'l1;
				}
			} else {
				return v55;
			}
		} else {
			return v55;
		}
	}
}

