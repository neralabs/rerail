//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `house_clear_inner`, called.
pub(super) unsafe fn iaff57469b0bcf7d0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v84: R<4>;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v94: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	v8 = k;
	v38 = 0u32;
	v49 = (l64(a3)[first(&v8)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v8, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 37376);
		{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v8, v63);
		v65 = bic_r(v8, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words2(v61)[first(&v65)] as u32);
				v71 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(8u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v130 = lda_u32(add64(v84, splat64(148u64 as u64)), v126);
					v134 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v135 = and_r(v126, v134);
					v136 = bic_r(v126, v134);
					v137 = any(&v135);
					if v137 {
						v141 = lda_u32(add64(v78, splat64(8u64 as u64)), v135);
						v142 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v55, v141);
						v144 = lda_u32(add64(v142, splat64(320u64 as u64)), v135);
						v145 = add_r(splat(320u32 as u32), v144);
						v147 = lda_u32(add64(v142, splat64(616u64 as u64)), v135);
						v149 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v145, v147).0[r], vdupq_n_s32(-2))));
						v152 = v149;
						break 'b12;
					} else {
						v152 = splat(v38 as u32);
						break 'b12;
					}
				}
				v155 = clt_r(v97, bsl_r(v136, splat(0u32 as u32), v152));
				v156 = and_r(v126, v155);
				v157 = any(&v156);
				if v157 {
					v159 = add64(v78, splat64(8u64 as u64));
					v160 = lda_u32(v159, v156);
					v161 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v160);
					v162 = lda_u32(v159, v156);
					v163 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v162);
					v165 = lda_u32(add64(v163, splat64(616u64 as u64)), v156);
					sta_u32(add64(v161, cat_w(add_r(v165, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 2]))), v156, splat(0u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ifb7924a6b1ec30c5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_rowsout_inner`, called.
pub(super) unsafe fn ib0515989468dbc0e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v84: R<4>;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v94: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: R<4>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: u64;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v152: R<4>;
	let mut v156: R<4>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: u64;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v184: R<4>;
	let mut v188: R<4>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v205: R<4>;
	let mut v206: bool;
	let mut v209: R<4>;
	let mut v213: u64;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v220: R<4>;
	let mut v224: u64;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<4>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v240: R<4>;
	let mut v241: u64;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: u64;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v265: R<4>;
	let mut v269: u64;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v257: R<4>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v291: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v294: R<4>;
	let mut v295: u64;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: u64;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v308: R<4>;
	let mut v312: u64;
	v6 = k;
	v49 = (l64(a3)[first(&v6)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 105984);
		{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v6, v63);
		v65 = bic_r(v6, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words2(v61)[first(&v65)] as u32);
				v71 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(8u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v129 = fla(cx.fp as u64 + 19968, 208);
					v130 = fla(cx.fp as u64 + 26624, 208);
					v131 = (l64(v78)[first(&v126)] as u64);
					v132 = (l64(v84)[first(&v126)] as u64);
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v131, v132, true);
					v134 = fla(cx.fp as u64 + 108544, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 108544), iota(0), 208), &v126, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v126, 208);
					v137 = fla(cx.fp as u64 + 33280, 64);
					v138 = add64(v78, splat64(4u64 as u64));
					v139 = lda_u32(v138, v126);
					v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v139);
					v141 = fla(cx.fp as u64 + 20172, 208);
					v142 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v143 = fla(cx.fp as u64 + 35328, 64);
					v144 = (l64(v140)[first(&v126)] as u64);
					v146 = eq64(v140, splat64(v144 as u64));
					v147 = bic_r(v126, v146);
					v148 = any(&v147);
					if v148 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v140, v142);
						v152 = fla(cx.fp as u64 + 92160, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 92160), iota(0), 64), &v126, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v144, v142);
						v156 = fla(cx.fp as u64 + 92160, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 92160), iota(0), 64), &v126, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v126, 64);
					v160 = lda_u32(v138, v126);
					v161 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v160);
					v162 = fla(cx.fp as u64 + 37632, 104);
					v164 = lda_u32(add64(v78, splat64(12u64 as u64)), v126);
					v165 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v164);
					v166 = fla(cx.fp as u64 + 89088, 64);
					cpy(at((cx.fp as u64 + 89088), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v126, 64);
					v168 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
					v170 = lda_u32(add64(v168, splat64(4u64 as u64)), v126);
					v171 = fla(cx.fp as u64 + 40960, 104);
					v172 = (l64(v165)[first(&v126)] as u64);
					v174 = eq64(v165, splat64(v172 as u64));
					v175 = bic_r(v126, v174);
					v176 = (l64(v129)[first(&v126)] as u64);
					v178 = eq64(v129, splat64(v176 as u64));
					v179 = bic_r(v126, v178);
					v180 = orr_r(v175, v179);
					v181 = any(&v180);
					if v181 {
						ia2f658618473226e(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v165, v129, v170);
						v184 = fla(cx.fp as u64 + 114688, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 114688), iota(0), 104), &v126, 104);
						break 'b15;
					} else {
						ifcc954ab7383a927(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v172, v176, v170);
						v188 = fla(cx.fp as u64 + 114688, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 114688), iota(0), 104), &v126, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v126, 104);
					cpy(at((cx.fp as u64 + 89088), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v126, 64);
					v193 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
					v195 = lda_u32(add64(v193, splat64(0u64 as u64)), v126);
					v197 = clt_r(v97, v195);
					v198 = and_r(v126, v197);
					v199 = any(&v198);
					if v199 {
						i99a03387b492dc0f(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v198, v129, v137, v97);
						i59ec0a77e15346ec(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v198, v129, v137, v97);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v205 = fla(cx.fp as u64 + 44288, 216);
					v206 = any(&v179);
					if v206 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v129);
						v209 = fla(cx.fp as u64 + 104448, 216);
						cpy(at((cx.fp as u64 + 44288), iota(0), 216), at((cx.fp as u64 + 104448), iota(0), 216), &v126, 216);
						break 'b21;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v176);
						v213 = (cx.fp as u64 + 104448);
						cpy(at((cx.fp as u64 + 44288), iota(0), 216), [(v213 as u64); 8], &v126, 216);
						break 'b21;
					}
				}
				'b24: {
					v216 = ld_u32(((cx.fp as u64 + 44288)) as *const u8, iota(0), 216);
					v217 = fla(cx.fp as u64 + 51200, 216);
					if v206 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v129);
						v220 = fla(cx.fp as u64 + 104448, 216);
						cpy(at((cx.fp as u64 + 51200), iota(0), 216), at((cx.fp as u64 + 104448), iota(0), 216), &v126, 216);
						break 'b24;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v176);
						v224 = (cx.fp as u64 + 104448);
						cpy(at((cx.fp as u64 + 51200), iota(0), 216), [(v224 as u64); 8], &v126, 216);
						break 'b24;
					}
				}
				'b29: {
					v228 = ld_u32(((cx.fp as u64 + 51200).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v229 = add_r(v216, v228);
					cpy(at((cx.fp as u64 + 89088), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v126, 64);
					v231 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
					v233 = lda_u32(add64(v231, splat64(4u64 as u64)), v126);
					v236 = clt_r(v97, mul_r(v229, v233));
					v237 = and_r(v126, v236);
					v238 = any(&v237);
					if v238 {
						'b30: {
							v240 = fla(cx.fp as u64 + 58112, 472);
							v241 = (l64(v129)[first(&v237)] as u64);
							v243 = eq64(v129, splat64(v241 as u64));
							v244 = bic_r(v237, v243);
							v245 = (l64(v161)[first(&v237)] as u64);
							v247 = eq64(v161, splat64(v245 as u64));
							v248 = bic_r(v237, v247);
							v249 = orr_r(v244, v248);
							v250 = any(&v249);
							if v250 {
								iee19c1017bf1e8f1(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v237, v129, v161);
								v265 = fla(cx.fp as u64 + 125952, 472);
								cpy(at((cx.fp as u64 + 58112), iota(0), 472), at((cx.fp as u64 + 125952), iota(0), 472), &v237, 472);
								break 'b30;
							} else {
								i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v237, v241, v245);
								v269 = (cx.fp as u64 + 125952);
								cpy(at((cx.fp as u64 + 58112), iota(0), 472), [(v269 as u64); 8], &v237, 472);
								break 'b30;
							}
						}
						i538ff83a49b2067b(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v237, v161, v162, v240, v97);
						break 'b29;
					} else {
						break 'b29;
					}
				}
				v253 = fla(cx.fp as u64 + 20152, 208);
				v254 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 208);
				v255 = i7df0cbc09f811e47(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v254);
				cpy(at((cx.fp as u64 + 89088), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v126, 64);
				v257 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
				v259 = lda_u32(add64(v257, splat64(4u64 as u64)), v126);
				v262 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v259, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v274, v275) = (v126, splat(1u32 as u32));
				'l31: loop {
					'b36: {
						v276 = any(&v274);
						if v276 {
							v285 = clt_r(v275, v262);
							v286 = and_r(v274, v285);
							v287 = any(&v286);
							if v287 {
								v291 = bsl_r(v286, mul_r(v275, splat(2u32 as u32)), v275);
								(v274, v275) = (v286, v291);
								continue 'l31;
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v280 = clt_r(v97, mul_r(v255, v275));
					v281 = and_r(v126, v280);
					v282 = any(&v281);
					if v282 {
						'b41: {
							v294 = fla(cx.fp as u64 + 73216, 472);
							v295 = (l64(v129)[first(&v281)] as u64);
							v297 = eq64(v129, splat64(v295 as u64));
							v298 = bic_r(v281, v297);
							v299 = (l64(v161)[first(&v281)] as u64);
							v301 = eq64(v161, splat64(v299 as u64));
							v302 = bic_r(v281, v301);
							v303 = orr_r(v298, v302);
							v304 = any(&v303);
							if v304 {
								iee19c1017bf1e8f1(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v281, v129, v161);
								v308 = fla(cx.fp as u64 + 125952, 472);
								cpy(at((cx.fp as u64 + 73216), iota(0), 472), at((cx.fp as u64 + 125952), iota(0), 472), &v281, 472);
								break 'b41;
							} else {
								i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v281, v295, v299);
								v312 = (cx.fp as u64 + 125952);
								cpy(at((cx.fp as u64 + 73216), iota(0), 472), [(v312 as u64); 8], &v281, 472);
								break 'b41;
							}
						}
						ic2b834cd4ae07f41(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v281, v129, v161, v294, v97);
						return ;
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i7f2b92e132a43b3f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_held_before`, called.
#[inline]
pub(super) unsafe fn ib0779e4eed42865c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	v0 = k;
	v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
	v21 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v0, v18), 1);
	v22 = i674019522ce21fec(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
	return v22;
}

/// `k0_walk`, called.
pub(super) unsafe fn ib07e25878b313c49(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v8: u32;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v297: R<4>;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v308: bool;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v336: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v396: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v409: R<4>;
	let mut v410: R<4>;
	let mut v411: i64;
	let mut v413: R<4>;
	let mut v414: R<4>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v437: u32;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v455: R<4>;
	let mut v456: R<4>;
	let mut v459: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v473: R<2>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v46 = (l64(a0)[first(&v1)] as u64);
		v48 = eq64(a0, splat64(v46 as u64));
		v49 = bic_r(v1, v48);
		v50 = (l64(a1)[first(&v1)] as u64);
		v52 = eq64(a1, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = (l64(a3)[first(&v1)] as u64);
		v57 = eq64(a3, splat64(v55 as u64));
		v58 = bic_r(v1, v57);
		v59 = orr_r(v54, v58);
		v60 = any(&v59);
		if v60 {
			'b6: {
				v62 = i4aa7c36e865c152f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
				v65 = cne_r(and_r(v62, splat(65535u32 as u32)), splat(21u32 as u32));
				v66 = and_r(v1, v65);
				v67 = any(&v66);
				if v67 {
					sta_u32(a3, v66, a2);
					(v76, v77) = (v66, 4u32);
					break 'b6;
				} else {
					(v76, v77) = (v6, v8);
					break 'b6;
				}
			}
			v78 = bic_r(v1, v76);
			v79 = any(&v78);
			if v79 {
				v81 = add64(a0, splat64(8u64 as u64));
				v82 = lda_u64(v81, v78);
				v83 = add64(a0, splat64(32u64 as u64));
				v84 = lda_u64(v81, v78);
				v85 = ieec14a7304f7d4a5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v78, v82, v83, v84, a2);
				(v88, v89, v90, v91, v92, v93) = (v78, v85, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v94 = any(&v88);
						if v94 {
							v104 = cne_r(v89, splat(4294967295u32 as u32));
							v105 = and_r(v88, v104);
							v106 = any(&v105);
							if v106 {
								v109 = i4aa7c36e865c152f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v105, a0, v89);
								v113 = bsl_r(v105, R(core::array::from_fn(|r| vshlq_u32(and_r(v109, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v90);
								v115 = ceq_r(v113, splat(26u32 as u32));
								v116 = and_r(v105, v115);
								v118 = ceq_r(v91, splat(0u32 as u32));
								v119 = and_r(v116, v118);
								v120 = bic_r(v116, v118);
								v122 = bsl_r(v120, v93, bsl_r(v119, v89, v92));
								v123 = bsl_r(v116, v122, v93);
								v125 = bsl_r(v116, add_r(v91, splat(1u32 as u32)), v91);
								v126 = bic_r(v105, v76);
								v127 = any(&v126);
								if v127 {
									v130 = i86b3ec673fa41e38(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v126, a0, a2, v89);
									v131 = bsl_r(v126, v130, v89);
									(v88, v89, v90, v91, v92, v93) = (v126, v131, v113, v125, v122, v123);
									continue 'l9;
								} else {
									(v96, v97) = (v125, v123);
									break 'b14;
								}
							} else {
								(v96, v97) = (v91, v93);
								break 'b14;
							}
						} else {
							(v96, v97) = (v91, v93);
							break 'b14;
						}
					}
					'b19: {
						v99 = cne_r(v96, splat(1u32 as u32));
						v100 = and_r(v78, v99);
						v101 = any(&v100);
						if v101 {
							sta_u32(a3, v100, a2);
							v135 = bsl_r(v100, splat(5u32 as u32), splat(v77 as u32));
							v136 = orr_r(v76, v100);
							(v139, v140) = (v136, v135);
							break 'b19;
						} else {
							(v139, v140) = (v76, splat(v77 as u32));
							break 'b19;
						}
					}
					v141 = bic_r(v78, v139);
					v142 = any(&v141);
					if v142 {
						'b24: {
							v144 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v141, a0, v97, 29u32);
							v146 = cne_r(v144, splat(4294967295u32 as u32));
							v147 = and_r(v141, v146);
							v148 = any(&v147);
							if v148 {
								sta_u32(a3, v147, v97);
								v152 = bsl_r(v147, splat(6u32 as u32), v140);
								v153 = orr_r(v139, v147);
								(v156, v157) = (v153, v152);
								break 'b24;
							} else {
								(v156, v157) = (v139, v140);
								break 'b24;
							}
						}
						v158 = bic_r(v141, v156);
						v159 = any(&v158);
						if v159 {
							'b29: {
								v161 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v158, a0, a2, 28u32);
								v163 = cne_r(v161, splat(4294967295u32 as u32));
								v164 = and_r(v158, v163);
								v165 = any(&v164);
								if v165 {
									sta_u32(a3, v164, a2);
									v169 = bsl_r(v164, splat(7u32 as u32), v157);
									v170 = orr_r(v156, v164);
									(v173, v174) = (v170, v169);
									break 'b29;
								} else {
									(v173, v174) = (v156, v157);
									break 'b29;
								}
							}
							v175 = bic_r(v158, v173);
							v176 = any(&v175);
							if v176 {
								v178 = fla(cx.fp as u64 + 1792, 8);
								v179 = ie8fd468321002e1e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v175, a0, v97, v178, a3);
								v181 = cne_r(v179, splat(4294967295u32 as u32));
								v182 = and_r(v175, v181);
								v183 = bsl_r(v182, v179, v174);
								v184 = orr_r(v173, v182);
								v185 = bic_r(v175, v184);
								v186 = any(&v185);
								if v186 {
									'b36: {
										v189 = add64(a0, splat64(168u64 as u64));
										v190 = lda_u64(v189, v185);
										v191 = cat_w(a2, R([vdupq_n_u32(0); 2]));
										v192 = ld64n((cx.fp as u64 + 1792) as u64);
										ifa7162c88a5889af(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v185, a1, 0u32, v190, v191, v192, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v194 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v185, a0, v97, 30u32);
										v196 = cne_r(v194, splat(4294967295u32 as u32));
										v197 = and_r(v185, v196);
										v198 = any(&v197);
										if v198 {
											v201 = i00e3fa035d9c4eb1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v197, a0, a1, a2, splat((-1i64 as i32) as u32), v194, a3);
											v203 = cne_r(v201, splat(4294967295u32 as u32));
											v204 = and_r(v197, v203);
											v205 = bsl_r(v204, v201, v183);
											v206 = orr_r(v184, v204);
											(v209, v210) = (v206, v205);
											break 'b36;
										} else {
											(v209, v210) = (v184, v183);
											break 'b36;
										}
									}
									v211 = bic_r(v185, v209);
									v212 = any(&v211);
									if v212 {
										v214 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v211, a0, a2, 27u32);
										v216 = ceq_r(v214, splat(4294967295u32 as u32));
										v217 = and_r(v211, v216);
										v218 = bsl_r(v217, splat(4294967295u32 as u32), v210);
										v219 = orr_r(v209, v217);
										v220 = bic_r(v211, v219);
										v221 = any(&v220);
										if v221 {
											'b43: {
												v224 = i4aa7c36e865c152f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v220, a0, v214);
												v227 = cne_r(and_r(v224, splat(65535u32 as u32)), splat(23u32 as u32));
												v228 = and_r(v220, v227);
												v229 = any(&v228);
												if v229 {
													sta_u32(a3, v228, v214);
													v233 = bsl_r(v228, splat(8u32 as u32), v218);
													v234 = orr_r(v219, v228);
													(v237, v238) = (v234, v233);
													break 'b43;
												} else {
													(v237, v238) = (v219, v218);
													break 'b43;
												}
											}
											v239 = bic_r(v220, v237);
											v240 = any(&v239);
											if v240 {
												v242 = lda_u64(v81, v239);
												v243 = lda_u64(v81, v239);
												v244 = ieec14a7304f7d4a5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v239, v242, v83, v243, v214);
												(v247, v248, v249, v250, v251, v252, v253, v254) = (v239, v244, v237, splat(v8 as u32), splat((0i64 as i32) as u32), v238, splat(v8 as u32), splat(v8 as u32));
												'l46: loop {
													'b51: {
														v255 = any(&v247);
														if v255 {
															v263 = cne_r(v248, splat(4294967295u32 as u32));
															v264 = and_r(v247, v263);
															v265 = any(&v264);
															if v265 {
																'b56: {
																	v268 = i708ba7a2face432e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v264, a0, v248);
																	v270 = ceq_r(v268, R([vdupq_n_u32(0); 2]));
																	v271 = and_r(v264, v270);
																	v272 = bic_r(v264, v271);
																	v273 = bic_r(v272, v249);
																	v274 = any(&v273);
																	if v274 {
																		'b57: {
																			v277 = i4aa7c36e865c152f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v273, a0, v248);
																			v279 = bsl_r(v273, and_r(v277, splat(65535u32 as u32)), v250);
																			v281 = ceq_r(v279, splat(25u32 as u32));
																			v282 = and_r(v273, v281);
																			v283 = bic_r(v273, v281);
																			v284 = any(&v282);
																			if v284 {
																				v297 = lda_u64(add64(a0, splat64(176u64 as u64)), v282);
																				v298 = i3aa73c8a071c3a15(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v282, a0, a1, a2, v251, v297, v248, a3);
																				v300 = cne_r(v298, splat(4294967295u32 as u32));
																				v301 = and_r(v282, v300);
																				v302 = bsl_r(v301, v298, v252);
																				v303 = orr_r(v249, v301);
																				(v306, v307) = (v302, v303);
																				break 'b57;
																			} else {
																				(v306, v307) = (v252, v249);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v308 = any(&v283);
																			if v308 {
																				'b67: {
																					v311 = ceq_r(v279, splat(26u32 as u32));
																					v312 = and_r(v283, v311);
																					v313 = bic_r(v283, v311);
																					v314 = any(&v312);
																					if v314 {
																						'b68: {
																							v326 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v312, a0, v248, 33u32);
																							v328 = ceq_r(v326, splat(4294967295u32 as u32));
																							v329 = and_r(v312, v328);
																							v330 = any(&v329);
																							if v330 {
																								sta_u32(a3, v329, v248);
																								v339 = bsl_r(v329, splat(9u32 as u32), v306);
																								v340 = orr_r(v307, v329);
																								(v343, v344) = (v340, v339);
																								break 'b68;
																							} else {
																								(v343, v344) = (v307, v306);
																								break 'b68;
																							}
																						}
																						v345 = bic_r(v312, v271);
																						v346 = bic_r(v345, v343);
																						v347 = any(&v346);
																						if v347 {
																							'b80: {
																								v349 = i4aa7c36e865c152f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v346, a0, v326);
																								v351 = bsl_r(v346, and_r(v349, splat(65535u32 as u32)), v253);
																								v353 = cne_r(v351, splat(25u32 as u32));
																								v354 = and_r(v346, v353);
																								v355 = any(&v354);
																								if v355 {
																									sta_u32(a3, v354, v326);
																									v359 = bsl_r(v354, splat(10u32 as u32), v344);
																									v360 = orr_r(v343, v354);
																									(v363, v364) = (v360, v359);
																									break 'b80;
																								} else {
																									(v363, v364) = (v343, v344);
																									break 'b80;
																								}
																							}
																							v365 = bic_r(v346, v271);
																							v366 = bic_r(v365, v363);
																							v367 = any(&v366);
																							if v367 {
																								v370 = lda_u64(add64(a0, splat64(184u64 as u64)), v366);
																								v371 = i3aa73c8a071c3a15(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v366, a0, a1, a2, v251, v370, v326, a3);
																								v373 = cne_r(v371, splat(4294967295u32 as u32));
																								v374 = and_r(v366, v373);
																								v375 = bsl_r(v374, v371, v364);
																								v376 = orr_r(v363, v374);
																								(v333, v334, v335) = (v375, v376, v351);
																								break 'b67;
																							} else {
																								(v333, v334, v335) = (v364, v363, v351);
																								break 'b67;
																							}
																						} else {
																							(v333, v334, v335) = (v344, v343, v253);
																							break 'b67;
																						}
																					} else {
																						(v333, v334, v335) = (v306, v307, v253);
																						break 'b67;
																					}
																				}
																				v336 = any(&v313);
																				if v336 {
																					'b79: {
																						v380 = ceq_r(v279, splat(27u32 as u32));
																						v381 = and_r(v313, v380);
																						v382 = bic_r(v313, v380);
																						v383 = any(&v381);
																						if v383 {
																							'b81: {
																								v386 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v381, a0, v248, 35u32);
																								v388 = ceq_r(v386, splat(4294967295u32 as u32));
																								v389 = and_r(v381, v388);
																								v390 = any(&v389);
																								if v390 {
																									sta_u32(a3, v389, v248);
																									v399 = bsl_r(v389, splat(11u32 as u32), v333);
																									v400 = orr_r(v334, v389);
																									(v403, v404) = (v400, v399);
																									break 'b81;
																								} else {
																									(v403, v404) = (v334, v333);
																									break 'b81;
																								}
																							}
																							v405 = bic_r(v381, v271);
																							v406 = bic_r(v405, v403);
																							v407 = any(&v406);
																							if v407 {
																								v409 = lda_u64(v189, v406);
																								v410 = sx64(v251);
																								v411 = ((-1i64 as i32) as i64);
																								v413 = lda_u64(add64(a0, splat64(192u64 as u64)), v406);
																								v414 = i24cf5332ba61b2d3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v406, a0, v386);
																								ifa7162c88a5889af(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v406, a1, 1u32, v409, v191, v410, v411, v413, v414);
																								(v418, v419, v420, v421, v422) = (v406, splat(0u32 as u32), v254, v404, v403);
																								'l88: loop {
																									v423 = any(&v418);
																									if v423 {
																										v426 = clt_r(v419, splat(2u32 as u32));
																										v427 = and_r(v418, v426);
																										v428 = any(&v427);
																										if v428 {
																											'b95: {
																												v432 = ceq_r(v419, splat(0u32 as u32));
																												v433 = and_r(v427, v432);
																												v434 = bic_r(v427, v432);
																												v436 = bsl_r(v434, splat(36u32 as u32), bsl_r(v433, splat(34u32 as u32), v420));
																												v437 = (words2(v436)[first(&v427)] as u32);
																												v438 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v427, a0, v248, v437);
																												v440 = ceq_r(v438, splat(4294967295u32 as u32));
																												v441 = and_r(v427, v440);
																												v442 = any(&v441);
																												if v442 {
																													sta_u32(a3, v441, v248);
																													v446 = bsl_r(v441, splat(12u32 as u32), v421);
																													v447 = orr_r(v422, v441);
																													(v450, v451) = (v447, v446);
																													break 'b95;
																												} else {
																													(v450, v451) = (v422, v421);
																													break 'b95;
																												}
																											}
																											'b98: {
																												v452 = bic_r(v427, v450);
																												v453 = any(&v452);
																												if v453 {
																													v455 = lda_u64(v189, v452);
																													v456 = cat_w(v419, R([vdupq_n_u32(0); 2]));
																													ifa7162c88a5889af(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v452, a1, 2u32, v455, v191, v410, v411, v456, cat_w(v438, R([vdupq_n_u32(0); 2])));
																													v459 = i580727d3f68606af(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v452, a0, a1, v438, a3);
																													v461 = cne_r(v459, splat(4294967295u32 as u32));
																													v462 = and_r(v452, v461);
																													v463 = bsl_r(v462, v459, v451);
																													v464 = orr_r(v450, v462);
																													(v467, v468) = (v464, v463);
																													break 'b98;
																												} else {
																													(v467, v468) = (v450, v451);
																													break 'b98;
																												}
																											}
																											v469 = bic_r(v427, v467);
																											v470 = any(&v469);
																											if v470 {
																												v473 = bsl_r(v469, add_r(v419, splat(1u32 as u32)), v419);
																												(v418, v419, v420, v421, v422) = (v469, v473, v436, v468, v467);
																												continue 'l88;
																											} else {
																												(v393, v394, v395) = (v468, v467, v436);
																												break 'b79;
																											}
																										} else {
																											(v393, v394, v395) = (v421, v422, v420);
																											break 'b79;
																										}
																									} else {
																										(v393, v394, v395) = (v421, v422, v420);
																										break 'b79;
																									}
																								}
																							} else {
																								(v393, v394, v395) = (v404, v403, v254);
																								break 'b79;
																							}
																						} else {
																							(v393, v394, v395) = (v333, v334, v254);
																							break 'b79;
																						}
																					}
																					v396 = any(&v382);
																					if v396 {
																						sta_u32(a3, v382, v248);
																						v477 = bsl_r(v382, splat(13u32 as u32), v393);
																						v478 = orr_r(v394, v382);
																						(v317, v318, v319, v320) = (v478, v477, v335, v395);
																						break 'b64;
																					} else {
																						(v317, v318, v319, v320) = (v394, v393, v335, v395);
																						break 'b64;
																					}
																				} else {
																					(v317, v318, v319, v320) = (v334, v333, v335, v254);
																					break 'b64;
																				}
																			} else {
																				(v317, v318, v319, v320) = (v307, v306, v253, v254);
																				break 'b64;
																			}
																		}
																		v321 = bic_r(v273, v271);
																		v322 = bic_r(v321, v317);
																		v324 = bsl_r(v322, add_r(v251, splat((1i64 as i32) as u32)), v251);
																		(v287, v288, v289, v290, v291, v292) = (v317, v279, v324, v318, v319, v320);
																		break 'b56;
																	} else {
																		(v287, v288, v289, v290, v291, v292) = (v249, v250, v251, v252, v253, v254);
																		break 'b56;
																	}
																}
																v293 = bic_r(v264, v287);
																v294 = any(&v293);
																if v294 {
																	v481 = i86b3ec673fa41e38(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v293, a0, v214, v248);
																	v482 = bsl_r(v293, v481, v248);
																	(v247, v248, v249, v250, v251, v252, v253, v254) = (v293, v482, v287, v288, v289, v290, v291, v292);
																	continue 'l46;
																} else {
																	(v257, v258) = (v287, v290);
																	break 'b51;
																}
															} else {
																(v257, v258) = (v249, v252);
																break 'b51;
															}
														} else {
															(v257, v258) = (v249, v252);
															break 'b51;
														}
													}
													v259 = bic_r(v239, v257);
													v260 = bsl_r(v259, splat(4294967295u32 as u32), v258);
													v71 = v260;
													break 'b5;
												}
											} else {
												v71 = v238;
												break 'b5;
											}
										} else {
											v71 = v218;
											break 'b5;
										}
									} else {
										v71 = v210;
										break 'b5;
									}
								} else {
									v71 = v183;
									break 'b5;
								}
							} else {
								v71 = v174;
								break 'b5;
							}
						} else {
							v71 = v157;
							break 'b5;
						}
					} else {
						v71 = v140;
						break 'b5;
					}
				}
			} else {
				v71 = splat(v77 as u32);
				break 'b5;
			}
		} else {
			v69 = ibe6603eb7cac230f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v46, v50, a2, v55);
			v71 = v69;
			break 'b5;
		}
	}
	return v71;
}

/// `ch_rules`, called.
pub(super) unsafe fn ib0e6a60eacf87b1b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0)] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u64(a1, v0);
			v19 = eq64(v17, splat64(18446744073709551615u64 as u64));
			v20 = bic_r(v0, v19);
			v24 = ceq_r(bsl_r(v20, (lo::<2, 4>(v17)), splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
			v25 = bic_r(v0, v24);
			v26 = any(&v25);
			if v26 {
				v32 = lda_u64(a1, v25);
				v34 = eq64(v32, splat64(18446744073709551615u64 as u64));
				v35 = bic_r(v25, v34);
				v38 = i027ba29acc579c15(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v25, a0, bsl_r(v35, (lo::<2, 4>(v32)), splat(4294967295u32 as u32)));
				v39 = bsl_r(v25, v38, splat(0u32 as u32));
				v30 = v39;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i539d885915fc1b3a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `phase_ixhash`, called.
pub(super) unsafe fn ib11ae16e10ea4e43(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v64: R<4>;
	'b3: {
		v1 = k;
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v18 = (cx.fp as u64 + 3584);
		{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v18 as u64) as *mut u8, 472); }
		v20 = (cx.fp as u64 + 3804);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = bsl_r(v1, { let w0 = words2(a3); let w1 = words2(splat(v21 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v24 = add_r(splat(v17 as u32), mul_r(splat(8u32 as u32), a3));
		v26 = add64(splat64(v15 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = cge_r(v22, splat(v27 as u32));
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 20224, 472);
			cpy(at((cx.fp as u64 + 20224), iota(0), 472), [(v18 as u64); 8], &v30, 472);
			v35 = i984d3f8cf8df5747(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v30, splat64(a0 as u64), v33, v22);
			v36 = add_r(v35, splat(4u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v36), 1);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = v18.wrapping_add(232u64);
			v50 = (((v20 as u64)) as *const u32).read_unaligned();
			v51 = bsl_r(v46, { let w0 = words2(a3); let w1 = words2(splat(v50 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v52 = v18.wrapping_add(56u64);
			v53 = cat_w(v22, R([vdupq_n_u32(0); 2]));
			v55 = add64(splat64(v52 as u64), mul64(v53, splat64(32u64 as u64)));
			v56 = v18.wrapping_add(16u64);
			v59 = ld_u32((0u64.wrapping_add((v56 as u64))) as *const u8, ix_on(v46, v22), 4);
			v60 = i1102552412406f55(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v46, splat64(v49 as u64), v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	{ let i = words2(v24); stj_u64(v1, v64, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `ix_place_pass`, called.
pub(super) unsafe fn ib147d30c2413c984(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v25: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i3a7ad389dc9aa7f3(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(v25, mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 2])));
	v35 = add_r(v19, mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words2(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `ic_lower_bound`, called.
pub(super) unsafe fn ib14a126129add671(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = i9f831067ca339887(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v17, splat64(a0 as u64), v22);
				v25 = lt64s(v23, a1);
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `fx_own`, called.
pub(super) unsafe fn ib160fce2ee2013d5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v0 = k;
		v10 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 4294967295u32);
		if v18 {
			v21 = (v17.checked_div(8u32).unwrap_or(0) == v10);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v26 = v17.checked_rem(8u32).unwrap_or(0);
			v29 = v26;
			break 'b6;
		} else {
			v29 = 4294967295u32;
			break 'b6;
		}
	}
	return v29;
}

/// `probe_of`, called.
pub(super) unsafe fn ib161eff5d4a21862(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	v0 = k;
	v6 = fla(cx.fp as u64 + 6400, 352);
	v7 = fla(cx.fp as u64 + 17664, 352);
	i2b693e42d052462c(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
	v9 = fla(cx.fp as u64 + 57856, 352);
	cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 57856), iota(0), 352), &v0, 352);
	cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v0, 352);
	v12 = fla(cx.fp as u64 + 6700, 352);
	{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64 + 6700)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 6680, 352);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64 + 6680)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6664, 352);
	{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64 + 6664)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 29184, 352);
	cpy(at((cx.fp as u64 + 29184), iota(0), 352), at((cx.fp as u64 + 6400), iota(0), 352), &v0, 352);
	return ;
}

/// `probe_of`, called.
pub(super) unsafe fn ib1d8b91afe859e85(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: i64) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	v0 = k;
	v6 = fla(cx.fp as u64 + 6400, 352);
	v7 = fla(cx.fp as u64 + 17664, 352);
	i2b693e42d052462c(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
	v9 = fla(cx.fp as u64 + 57856, 352);
	cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 57856), iota(0), 352), &v0, 352);
	cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v0, 352);
	v12 = fla(cx.fp as u64 + 6700, 352);
	{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64 + 6700)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 6680, 352);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64 + 6680)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6664, 352);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64 + 6664)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 29184, 352);
	cpy(at((cx.fp as u64 + 29184), iota(0), 352), at((cx.fp as u64 + 6400), iota(0), 352), &v0, 352);
	return ;
}

/// `i128_sub`, called.
pub(super) unsafe fn ib1e89630b36be985(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v29: R<4>;
	v0 = k;
	v6 = fla(cx.fp as u64 + 1024, 16);
	v7 = lda_u64(a0, v0);
	v8 = lda_u64(a1, v0);
	{ let i = words2(iota(0)); stj_u64(v0, sub64(v7, v8), |j| (((cx.fp as u64 + 1024)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v11 = fla(cx.fp as u64 + 1032, 16);
	v13 = lda_u64(add64(a0, splat64(8u64 as u64)), v0);
	v14 = v13;
	v16 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v18 = sub64(v14, v16);
	v19 = lda_u64(a0, v0);
	v20 = lda_u64(a1, v0);
	v22 = lt64(v19, v20);
	v23 = bic_r(v0, v22);
	{ let i = words2(iota(0)); stj_u64(v0, sub64(v18, cat_w(bsl_r(v23, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))), |j| (((cx.fp as u64 + 1032)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 1536, 16);
	cpy(at((cx.fp as u64 + 1536), iota(0), 16), at((cx.fp as u64 + 1024), iota(0), 16), &v0, 16);
	return ;
}

/// `clif_f16_checkpoint`, called.
pub(super) unsafe fn ib1f7cf0cd19d3015(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v46: R<4>;
	let mut v50: R<4>;
	let mut v48: R<4>;
	'b3: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v3)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ieda640e9c86ea1a8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
			v31 = i90e7d84e5feaf9aa(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
			v36 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v31, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v29), 8u32);
			v38 = cge_r(v29, splat(8u32 as u32));
			v39 = bic_r(v3, v38);
			v40 = (!0u64);
			v46 = and_r(v36, bsl_w(v39, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v40 as u64)));
			v50 = v46;
			break 'b3;
		} else {
			v48 = i0b12af8cc09235ac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, v22, a3);
			v50 = v48;
			break 'b3;
		}
	}
	return v50;
}

/// `runs_same`, called.
pub(super) unsafe fn ib1f9e8bcd9d463a8(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v22: R<2>;
	let mut v43: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v10 = false;
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(v14, v15, v16, v17) = (v3, splat(0u32 as u32), splat(if v10 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, splat(v12 as u32));
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, splat64(a0 as u64), a1, v15);
					v32 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, splat64(a0 as u64), a2, v15);
					v34 = ne64(v31, v32);
					v35 = and_r(v27, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v16);
					v37 = orr_r(v17, v35);
					v38 = bic_r(v27, v37);
					v39 = any(&v38);
					if v39 {
						v43 = bsl_r(v38, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v38, v43, v36, v37);
						continue 'l1;
					} else {
						(v20, v21) = (v37, v36);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v3, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `consolidate_xpasses_inner`, called.
pub(super) unsafe fn ib206a149b92016b1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: u64;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: R<4>;
	let mut v166: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v213: u32;
	let mut v217: bool;
	let mut v219: R<4>;
	let mut v220: u64;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v232: R<4>;
	let mut v236: u64;
	let mut v239: R<4>;
	let mut v240: u64;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: u64;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v253: R<4>;
	let mut v257: u64;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v267: bool;
	let mut v270: R<4>;
	let mut v274: u64;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v281: R<4>;
	let mut v285: u64;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 100352);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 208);
				v112 = fla(cx.fp as u64 + 26624, 208);
				ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v66, v69, true);
				v114 = fla(cx.fp as u64 + 102912, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102912), iota(0), 208), &v99, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v99, 208);
				v117 = fla(cx.fp as u64 + 33280, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20172, 208);
				v122 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v123 = fla(cx.fp as u64 + 35328, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 86528, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v99, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 86528, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 37632, 104);
				v143 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v143);
				v145 = fla(cx.fp as u64 + 83456, 64);
				cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v147 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v99);
				v150 = fla(cx.fp as u64 + 40960, 104);
				v152 = splat(if ((v144 == v144)) { u32::MAX } else { 0 });
				v153 = bic_r(v99, v152);
				v154 = (l64(v111)[first(&v99)] as u64);
				v156 = eq64(v111, splat64(v154 as u64));
				v157 = bic_r(v99, v156);
				v158 = orr_r(v153, v157);
				v159 = any(&v158);
				if v159 {
					ia2f658618473226e(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, splat64(v144 as u64), v111, v149);
					v162 = fla(cx.fp as u64 + 109056, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v99, 104);
					break 'b16;
				} else {
					ifcc954ab7383a927(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v144, v154, v149);
					v166 = fla(cx.fp as u64 + 109056, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v99, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v99, 104);
				v170 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v172 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
				v174 = lda_u32(add64(v172, splat64(0u64 as u64)), v99);
				v176 = lda_u32(add64(v170, splat64(24u64 as u64)), v99);
				v178 = clt_r(v176, v174);
				v179 = bic_r(v99, v178);
				v180 = bsl_r(v179, splat(0u32 as u32), v174);
				v182 = clt_r(v80, v180);
				v183 = and_r(v99, v182);
				v184 = bic_r(v99, v182);
				v185 = any(&v183);
				if v185 {
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v183, 64);
					v188 = fla(cx.fp as u64 + 85504, 16);
					v189 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u64(v183, v189, |j| (((cx.fp as u64 + 85504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v191 = fla(cx.fp as u64 + 85512, 16);
					v192 = fla(cx.fp as u64 + 83480, 64);
					v193 = ld_u32(((cx.fp as u64 + 83480)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v183, v193, |j| (((cx.fp as u64 + 85512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v195 = fla(cx.fp as u64 + 85516, 16);
					v196 = fla(cx.fp as u64 + 83500, 64);
					v197 = ld_u32(((cx.fp as u64 + 83500)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v183, v197, |j| (((cx.fp as u64 + 85516)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v199 = fla(cx.fp as u64 + 86016, 16);
					cpy(at((cx.fp as u64 + 86016), iota(0), 16), at((cx.fp as u64 + 85504), iota(0), 16), &v183, 16);
					v201 = fla(cx.fp as u64 + 44544, 16);
					cpy(at((cx.fp as u64 + 44544), iota(0), 16), at((cx.fp as u64 + 86016), iota(0), 16), &v183, 16);
					v203 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v204 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v205 = fla(cx.fp as u64 + 33296, 64);
					v206 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
					v207 = fla(cx.fp as u64 + 33300, 64);
					v208 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v183, 64);
					v210 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v212 = lda_u32(add64(v210, splat64(0u64 as u64)), v183);
					v213 = (((cx.fp as u64 + 33296).wrapping_add(first(&v183) as u64 * 64)) as *const u32).read_unaligned();
					i2d5bd1a203fa3da2(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v183, v201, v203, 24u32, v204, v213, v208, v212, v80);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v217 = any(&v184);
			if v217 {
				'b24: {
					v219 = fla(cx.fp as u64 + 54016, 472);
					v220 = (l64(v111)[first(&v184)] as u64);
					v222 = eq64(v111, splat64(v220 as u64));
					v223 = bic_r(v184, v222);
					v225 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
					v226 = bic_r(v184, v225);
					v227 = orr_r(v223, v226);
					v228 = any(&v227);
					if v228 {
						iee19c1017bf1e8f1(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v111, splat64(v140 as u64));
						v232 = fla(cx.fp as u64 + 120320, 472);
						cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v184, 472);
						break 'b24;
					} else {
						i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v220, v140);
						v236 = (cx.fp as u64 + 120320);
						cpy(at((cx.fp as u64 + 54016), iota(0), 472), [(v236 as u64); 8], &v184, 472);
						break 'b24;
					}
				}
				'b27: {
					v239 = fla(cx.fp as u64 + 45056, 280);
					v240 = (l64(v141)[first(&v184)] as u64);
					v242 = eq64(v141, splat64(v240 as u64));
					v243 = bic_r(v184, v242);
					v244 = (l64(v219)[first(&v184)] as u64);
					v246 = eq64(v219, splat64(v244 as u64));
					v247 = bic_r(v184, v246);
					v248 = orr_r(v243, v247);
					v249 = orr_r(v248, v226);
					v250 = any(&v249);
					if v250 {
						id50502d03de48862(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v141, v219, splat64(v140 as u64));
						v253 = fla(cx.fp as u64 + 111104, 280);
						cpy(at((cx.fp as u64 + 45056), iota(0), 280), at((cx.fp as u64 + 111104), iota(0), 280), &v184, 280);
						break 'b27;
					} else {
						i23287b9cb206c9c0(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v240, v244, v140);
						v257 = (cx.fp as u64 + 111104);
						cpy(at((cx.fp as u64 + 45056), iota(0), 280), [(v257 as u64); 8], &v184, 280);
						break 'b27;
					}
				}
				'b30: {
					v260 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v261 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
					v262 = fla(cx.fp as u64 + 37656, 104);
					v263 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
					v264 = fla(cx.fp as u64 + 37660, 104);
					v265 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
					v266 = fla(cx.fp as u64 + 69120, 216);
					v267 = any(&v223);
					if v267 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v111);
						v270 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v184, 216);
						break 'b30;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v220);
						v274 = (cx.fp as u64 + 98816);
						cpy(at((cx.fp as u64 + 69120), iota(0), 216), [(v274 as u64); 8], &v184, 216);
						break 'b30;
					}
				}
				'b33: {
					v277 = ld_u32(((cx.fp as u64 + 69120)) as *const u8, iota(0), 216);
					v278 = fla(cx.fp as u64 + 76032, 216);
					if v267 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v111);
						v281 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v184, 216);
						break 'b33;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v220);
						v285 = (cx.fp as u64 + 98816);
						cpy(at((cx.fp as u64 + 76032), iota(0), 216), [(v285 as u64); 8], &v184, 216);
						break 'b33;
					}
				}
				v289 = ld_u32(((cx.fp as u64 + 76032).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v290 = add_r(v277, v289);
				cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v184, 64);
				v292 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
				v294 = lda_u32(add64(v292, splat64(4u64 as u64)), v184);
				v295 = mul_r(v290, v294);
				i1a80e4d6cfa26a57(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v239, v260, 32u32, v261, v263, v265, v295, sub_r(v80, v180));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_segments_items_n`, called.
pub(super) unsafe fn ib21f627026276081(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: R<2>;
	'b3: {
		v1 = k;
		v6 = fla(cx.fp as u64 + 7424, 208);
		v7 = fla(cx.fp as u64 + 14080, 208);
		ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
		v9 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
		v12 = fla(cx.fp as u64 + 20736, 64);
		v13 = a1.wrapping_add(4u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v15 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v14);
		v16 = fla(cx.fp as u64 + 7628, 208);
		v17 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v18 = fla(cx.fp as u64 + 22784, 64);
		v20 = splat(if ((v15 == v15)) { u32::MAX } else { 0 });
		v21 = bic_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, splat64(v15 as u64), v17);
			v25 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
			v29 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
	v33 = (((v13 as u64)) as *const u32).read_unaligned();
	v34 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v33);
	v35 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
	return v35;
}

/// `merge_sort_items_n`, called.
pub(super) unsafe fn ib26030c91a1ca90d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<4>;
	let mut v30: R<4>;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: R<2>;
	'b3: {
		v1 = k;
		v7 = fla(cx.fp as u64 + 7424, 208);
		v8 = fla(cx.fp as u64 + 14080, 208);
		ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
		v10 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
		v13 = fla(cx.fp as u64 + 20736, 64);
		v14 = a1.wrapping_add(4u64);
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		v16 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v15);
		v17 = fla(cx.fp as u64 + 7628, 208);
		v18 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v19 = fla(cx.fp as u64 + 22784, 64);
		v21 = splat(if ((v16 == v16)) { u32::MAX } else { 0 });
		v22 = bic_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, splat64(v16 as u64), v18);
			v26 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v16, v18);
			v30 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
	v34 = (((v14 as u64)) as *const u32).read_unaligned();
	v35 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v34);
	v36 = i9257fc8bc44d53ae(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7, v13, a5);
	return v36;
}

/// `src_place_pass`, called.
pub(super) unsafe fn ib26402a4e7361f67(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	v0 = k;
	v11 = (l64(a0)[first(&v0)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = (l64(a1)[first(&v0)] as u64);
	v17 = eq64(a1, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = orr_r(v14, v18);
	v20 = (l64(a3)[first(&v0)] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v29 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
		v30 = lda_u32(v29, v0);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = bsl_r(v33, splat(a4 as u32), a5);
		v35 = lda_u32(v29, v0);
		v37 = cne_r(v35, splat(0u32 as u32));
		v38 = bic_r(v0, v37);
		v39 = bsl_r(v38, a5, splat(a4 as u32));
		v42 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
		v43 = i022f82a26d757457(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v34, a6, v42, a7);
		v47 = add64(a3, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 2])));
		v52 = lda_u32(add64(a3, cat_w(add_r(v34, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
		sta_u32(v47, v0, v52);
		return ;
	} else {
		ia0b5e270d85f7f68(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, v20, a4, a5, a6, a7);
		return ;
	}
}

/// `wave_seed_open`'s chunk of every lane.
pub(super) unsafe fn ib27418c01aaf0311(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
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
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	iea2cd89851ba0f77(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_rel`, called.
pub(super) unsafe fn ib277e25f142f5ed5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v36: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v77: R<2>;
	'b5: {
		v2 = k;
		v7 = 0u32;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			v19 = ceq_r(a2, splat(0u32 as u32));
			v20 = and_r(v2, v19);
			v21 = bic_r(v2, v20);
			v22 = any(&v21);
			if v22 {
				(v30, v31, v32, v33) = (v21, splat(0u32 as u32), splat(v7 as u32), splat(if false { u32::MAX } else { 0 }));
				'l6: loop {
					'b11: {
						v34 = any(&v30);
						if v34 {
							v51 = clt_r(a1, splat(8u32 as u32));
							v52 = and_r(v30, v51);
							v53 = bic_r(v30, v51);
							v55 = bsl_r(v53, splat(8u32 as u32), bsl_r(v52, a1, v32));
							v57 = clt_r(v31, v55);
							v58 = and_r(v30, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v33;
								v63 = bic_r(v58, v62);
								v67 = lda_u8(add64(a0, cat_w(add_r(splat(48u32 as u32), v31), R([vdupq_n_u32(0); 2]))), v63);
								v71 = bsl_r(v58, orr_r(v33, ceq_r(v67, a2)), v33);
								v72 = bic_r(v58, v20);
								v73 = any(&v72);
								if v73 {
									v77 = bsl_r(v72, add_r(v31, splat(1u32 as u32)), v31);
									(v30, v31, v32, v33) = (v72, v77, v55, v71);
									continue 'l6;
								} else {
									v36 = v71;
									break 'b11;
								}
							} else {
								v36 = v33;
								break 'b11;
							}
						} else {
							v36 = v33;
							break 'b11;
						}
					}
					v38 = ceq_r(v36, R([vdupq_n_u32(0); 2]));
					v39 = bic_r(v21, v38);
					v41 = lda_u8(add64(a0, splat64(48u64 as u64)), v39);
					v44 = ceq_r(v41, splat(0u32 as u32));
					v45 = bic_r(v39, v44);
					v48 = bsl_r(v21, bsl_r(v39, bsl_r(v45, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
					v26 = v48;
					break 'b5;
				}
			} else {
				v26 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v24 = i6bf9a12ce3f51c76(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `delta_batch_out`'s chunk of every lane.
pub(super) unsafe fn ib2de8c348f63377d(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<2>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i18cfe2cc05c6c700(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `runs_index`, called.
pub(super) unsafe fn ib2f039e33d29960a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v18: R<2>;
	let mut v22: u64;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v40: R<4>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v192: u32;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v140: R<2>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v236: bool;
	let mut v196: u64;
	let mut v198: u64;
	let mut v201: R<4>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v161: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v176: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v321: u64;
	let mut v323: R<2>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v263: R<2>;
	let mut v267: R<2>;
	let mut v268: u64;
	let mut v269: R<2>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v327: R<4>;
	let mut v328: u64;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: u64;
	let mut v340: R<2>;
	let mut v188: R<2>;
	let mut v280: R<2>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v291: R<2>;
	let mut v294: R<4>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v302: R<2>;
	let mut v305: R<4>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v313: R<2>;
	let mut v318: R<2>;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 2]);
	v24 = 0u32;
	v40 = ic92312b3049b8be0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<2, 4>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v50); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v62); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v67 = bsl_r(v62, v66, v59);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v62, v69);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v53);
				v72 = orr_r(v54, v70);
				v73 = bic_r(v62, v72);
				v75 = ceq_r(v67, splat(4294967295u32 as u32));
				v76 = and_r(v73, v75);
				(v79, v80, v81, v82) = (v72, v76, v67, v71);
				break 'b4;
			} else {
				(v79, v80, v81, v82) = (v54, v23, v59, v53);
				break 'b4;
			}
		}
		'b7: {
			v83 = bic_r(v50, v79);
			v84 = bic_r(v83, v80);
			v85 = any(&v84);
			if v85 {
				v88 = ia1a8c8ae3b8060f7(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, splat64(a0 as u64), sub_r(v81, splat(1u32 as u32)), a1);
				v89 = v88;
				v90 = and_r(v84, v89);
				v91 = orr_r(v79, v90);
				v92 = bic_r(v84, v91);
				v93 = bic_r(v92, v80);
				v96 = bsl_r(v93, and_r(add_r(v51, splat(1u32 as u32)), splat(v46 as u32)), v51);
				(v99, v100) = (v91, v96);
				break 'b7;
			} else {
				(v99, v100) = (v79, v51);
				break 'b7;
			}
		}
		v101 = bic_r(v50, v99);
		v102 = any(&v101);
		if v102 {
			(v50, v51, v52, v53, v54) = (v101, v100, v59, v82, v99);
			continue 'l1;
		} else {
			'b13: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v107 = mul_r(splat(4u32 as u32), a1);
				v108 = cat_w(v107, R([vdupq_n_u32(0); 2]));
				{ let i = words2(v107); stj_u32(v18, v100, |j| ((0u64.wrapping_add((v106 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v126, v127, v128, v129, v130) = (v114, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
					'l12: loop {
						v131 = any(&v126);
						if v131 {
							v134 = clt_r(v127, splat(v118 as u32));
							v135 = and_r(v126, v134);
							v136 = any(&v135);
							if v136 {
								'b28: {
									v140 = add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v127));
									v143 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v135, v140), 1);
									v145 = eq64(v143, splat64(0u64 as u64));
									v146 = and_r(v135, v145);
									v147 = bic_r(v135, v146);
									v148 = any(&v147);
									if v148 {
										v151 = v143;
										v152 = add64(splat64(a0 as u64), v151);
										v153 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v147, splat64(a0 as u64), a1, v127);
										v161 = bsl_r(v147, and_r((lo::<2, 4>(shr64(mul64(v153, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v128);
										v164 = add64(v152, mul64(cat_w(v161, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v166 = { let a = l64(v164); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v147); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										v167 = bsl_r(v147, v166, v129);
										v168 = v151;
										v176 = bsl_w(v147, mul64(shr64(add64(add64(v168, splat64(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64))) as u64)), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v130);
										sta_u32(add64(splat64(a0 as u64), add64(v176, v108)), v147, v167);
										(v183, v184, v185) = (v161, v167, v176);
										break 'b28;
									} else {
										(v183, v184, v185) = (v128, v129, v130);
										break 'b28;
									}
								}
								if v136 {
									v188 = bsl_r(v135, add_r(v127, splat(1u32 as u32)), v127);
									(v126, v127, v128, v129, v130) = (v135, v188, v183, v184, v185);
									continue 'l12;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						} else {
							break 'b13;
						}
					}
				} else {
					break 'b13;
				}
			}
			'b21: {
				v122 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v123 = and_r(v18, v122);
				v124 = any(&v123);
				if v124 {
					v192 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v228, v229, v230, v231, v232, v233, v234, v235) = (v123, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
					'l20: loop {
						v236 = any(&v228);
						if v236 {
							v239 = clt_r(v229, splat(v192 as u32));
							v240 = and_r(v228, v239);
							v241 = any(&v240);
							if v241 {
								'b36: {
									v244 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v240, splat64(a0 as u64), a1, v229);
									v245 = v244;
									v246 = add_r(splat(376u32 as u32), v229);
									v249 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v240, v246), 1);
									v251 = ceq_r(v249, splat(1u32 as u32));
									v252 = v245;
									v254 = eor_r(v252, splat64(9223372036854775808u64 as u64));
									v255 = v251;
									v256 = and_r(v240, v255);
									v257 = bic_r(v240, v255);
									v259 = bsl_r(v256, (lo::<2, 4>(v254)), v230);
									v263 = bsl_r(v257, eor_r(((lo::<2, 4>(v252))), splat(2147483648u32 as u32)), v259);
									v267 = bsl_r(v257, splat(0u32 as u32), bsl_r(v256, (lo::<2, 4>(shr64(v254, (32u64 as u32) % 64))), v231));
									v268 = a0.wrapping_add(776u64);
									v269 = mul_r(splat(16u32 as u32), v229);
									v271 = add64(splat64(v268 as u64), cat_w(v269, R([vdupq_n_u32(0); 2])));
									v272 = { let a = at(0u64.wrapping_add((v268 as u64)), v269, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v273 = bsl_r(v240, v272, v232);
									v275 = clt_r(v263, v273);
									v276 = and_r(v240, v275);
									v277 = any(&v276);
									if v277 {
										{ let a = at(0u64.wrapping_add((v268 as u64)), v269, 1); let xs = words2(v263); let ys = [0; 8]; let b = bits(&v276); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b36;
									} else {
										break 'b36;
									}
								}
								'b39: {
									v283 = add64(v271, splat64(4u64 as u64));
									v284 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(4u64), v269, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v285 = bsl_r(v240, v284, v233);
									v287 = cgt_r(v263, v285);
									v288 = and_r(v240, v287);
									v289 = any(&v288);
									if v289 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(4u64), v269, 1); let xs = words2(v263); let ys = [0; 8]; let b = bits(&v288); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b39;
									} else {
										break 'b39;
									}
								}
								'b42: {
									v294 = add64(v271, splat64(8u64 as u64));
									v295 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(8u64), v269, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v296 = bsl_r(v240, v295, v234);
									v298 = clt_r(v267, v296);
									v299 = and_r(v240, v298);
									v300 = any(&v299);
									if v300 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(8u64), v269, 1); let xs = words2(v267); let ys = [0; 8]; let b = bits(&v299); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b42;
									} else {
										break 'b42;
									}
								}
								'b45: {
									v305 = add64(v271, splat64(12u64 as u64));
									v306 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(12u64), v269, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v307 = bsl_r(v240, v306, v235);
									v309 = cgt_r(v267, v307);
									v310 = and_r(v240, v309);
									v311 = any(&v310);
									if v311 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(12u64), v269, 1); let xs = words2(v267); let ys = [0; 8]; let b = bits(&v310); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b45;
									} else {
										break 'b45;
									}
								}
								if v241 {
									v318 = bsl_r(v240, add_r(v229, splat(1u32 as u32)), v229);
									(v228, v229, v230, v231, v232, v233, v234, v235) = (v240, v318, v263, v267, v273, v285, v296, v307);
									continue 'l20;
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					}
				} else {
					break 'b21;
				}
			}
			'b31: {
				v196 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
				v198 = a0.wrapping_add(((v196 as u64)));
				v201 = add64(splat64(v198 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v203 = { let a = at(0u64.wrapping_add((v198 as u64)), v100, 4); let xs = words2(a2); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v206 = v203;
				v207 = ceq_r(v206, splat((0i64 as i32) as u32));
				v210 = and_r(v207, cne_r(a2, splat((0i64 as i32) as u32)));
				v211 = bic_r(v18, v210);
				v212 = bsl_r(v211, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v213 = cne_r(v206, splat((0i64 as i32) as u32));
				v217 = and_r(v213, ceq_r(add_r(v206, a2), splat((0i64 as i32) as u32)));
				v218 = bic_r(v18, v217);
				v222 = sub_r(v212, bsl_r(v218, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v224 = cne_r(v222, splat((0i64 as i32) as u32));
				v225 = and_r(v18, v224);
				v226 = any(&v225);
				if v226 {
					v321 = a0.wrapping_add(644u64);
					{ let a = [(v321 as u64); 8]; let xs = words2(v222); let ys = [0; 8]; let b = bits(&v225); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v327 = mul64(v40, sx64(a2));
			v328 = a0.wrapping_add(636u64);
			v329 = lo::<2, 4>(v327);
			v330 = { let a = [(v328 as u64); 8]; let xs = words2(v329); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v333 = clt_r(add_r(v330, v329), v330);
			v334 = bic_r(v18, v333);
			v335 = bsl_r(v334, splat(0u32 as u32), splat(1u32 as u32));
			v336 = a0.wrapping_add(640u64);
			{ let a = [(v336 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v327, (32u64 as u32) % 64))), v335)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			return ;
		}
	}
}

/// `semi_change_semi_items`'s chunk of every lane.
pub(super) unsafe fn ib2f6e9250d4939b4(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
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
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	i0b92f1281823ff2a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

