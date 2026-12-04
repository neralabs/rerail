//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7408e97d74fa619(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v183: R<2>;
	let mut v187: u64;
	let mut v180: bool;
	let mut v191: u64;
	let mut v192: u32;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v218: R<1>;
	let mut v219: u64;
	let mut v224: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v233: R<1>;
	let mut v234: u64;
	v11 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 42496);
	{ let f = [(v67 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v11, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v11, v109);
		v111 = bic_r(v11, v110);
		v112 = any(&v111);
		if v112 {
			'b15: {
				v124 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v111, v64, v124);
				v127 = (((v78.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v111, v64, v127);
				v130 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v111, v64, v130);
				v133 = (((v78.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v134 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v111, v64, v133);
				v136 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v137 = (((v81 as u64)) as *const u32).read_unaligned();
				v138 = ie094f5493c6b5387(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v111, splat64(v131 as u64), splat64(v134 as u64), splat64(v125 as u64), v92, v137, v136);
				v139 = v125.wrapping_add(324u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				v144 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v140 as u32), v92), splat(3u32 as u32))));
				v146 = add64(splat64(v125 as u64), cat_w(v144, R([vdupq_n_u32(0); 1])));
				v147 = cne_r(v138, splat(4294967295u32 as u32));
				v149 = and_r(v147, cne_r(v138, splat(4294967294u32 as u32)));
				v151 = and_r(v149, cne_r(v138, splat(4294967293u32 as u32)));
				v154 = and_r(v151, cne_r(v138, splat(4294967292u32 as u32)));
				v155 = bic_r(v111, v154);
				{ let i = words1(v144); stj_u32(v111, bsl_r(v155, splat(0u32 as u32), splat(1610612737u32 as u32)), |j| ((0u64.wrapping_add((v125 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v159 = ceq_r(v138, splat(4294967294u32 as u32));
				v160 = and_r(v111, v159);
				v161 = bic_r(v111, v159);
				v162 = any(&v160);
				if v162 {
					'b16: {
						v165 = fla(cx.fp as u64 + 21504, 48);
						v167 = (((v78.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v168 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v160, v64, v167);
						v169 = fla(cx.fp as u64 + 23040, 48);
						v171 = splat(if ((v128 == v128)) { u32::MAX } else { 0 });
						v172 = bic_r(v160, v171);
						v174 = splat(if ((v168 == v168)) { u32::MAX } else { 0 });
						v175 = bic_r(v160, v174);
						v176 = orr_r(v172, v175);
						v177 = any(&v176);
						if v177 {
							ieaa6e73336e506e3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v160, v78, splat64(v128 as u64), splat64(v168 as u64), 5u32, v136, 2u32);
							v183 = fla(cx.fp as u64 + 28672, 48);
							cpyb((cx.fp as u64 + 23040), (cx.fp as u64 + 28672), &v160, 48);
							break 'b16;
						} else {
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v160, v78, v128, v168, 5u32, v136, 2u32);
							v187 = (cx.fp as u64 + 28672);
							cpy(at((cx.fp as u64 + 23040), iota(0), 48), [(v187 as u64); 16], &v160, 48);
							break 'b16;
						}
					}
					cpyb((cx.fp as u64 + 21504), (cx.fp as u64 + 23040), &v160, 48);
					v191 = v128.wrapping_add(448u64);
					v192 = (((v139 as u64)) as *const u32).read_unaligned();
					v196 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v192 as u32), v92), splat(1u32 as u32))));
					v199 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v160, v196), 1);
					v202 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v199), splat(2u32 as u32)));
					v204 = add64(splat64(v191 as u64), cat_w(v202, R([vdupq_n_u32(0); 1])));
					v205 = i2fa30ab67d3014e6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v160, splat64(v64 as u64), splat64(v131 as u64), splat64(v134 as u64), v165, splat64(v125 as u64), v92);
					{ let a = at(0u64.wrapping_add((v191 as u64)), v202, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v205)))); let ys = [0; 16]; let b = bits(&v160); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b15;
				} else {
					break 'b15;
				}
			}
			v180 = any(&v161);
			if v180 {
				'b21: {
					v211 = ceq_r(v138, splat(4294967293u32 as u32));
					v212 = and_r(v161, v211);
					v213 = bic_r(v161, v211);
					v214 = any(&v212);
					if v214 {
						{ let a = [(v128.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v212); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v219 = v89.wrapping_add(360u64);
						(((v219 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				v224 = any(&v213);
				if v224 {
					v227 = ceq_r(v138, splat(4294967292u32 as u32));
					v228 = and_r(v213, v227);
					v229 = any(&v228);
					if v229 {
						{ let a = [(v128.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v228); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v234 = v89.wrapping_add(360u64);
						(((v234 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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
			return ;
		}
	}
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia74de1dcc8fb044f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: u64;
	let mut v143: R<2>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v163: R<2>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v177: u32;
	let mut v187: R<1>;
	let mut v191: R<1>;
	v10 = k;
	v40 = 0u32;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64 + 7936);
	v58 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64 + 50688);
	{ let f = [(v60 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
	{ let f = [(v58 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	v63 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(16u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			'b14: {
				v116 = fla(cx.fp as u64 + 26624, 4);
				{ let i = words1(iota(0)); stj_u32(v104, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 26624)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v118 = fla(cx.fp as u64 + 19968, 200);
				v119 = fla(cx.fp as u64 + 26368, 4);
				v120 = i26f75dee965b2049(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v104, splat64(v57 as u64), v71, v74, v85, v118, v119);
				v121 = fla(cx.fp as u64 + 27136, 136);
				zrob((cx.fp as u64 + 27136), &v104, 136);
				zro(at((cx.fp as u64 + 27136), iota(0), 136), &v104, 32);
				{ let i = words1(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64 + 27136)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v125 = fla(cx.fp as u64 + 27168, 136);
				zro(at((cx.fp as u64 + 27168), iota(0), 136), &v104, 32);
				{ let i = words1(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64 + 27168)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v128 = fla(cx.fp as u64 + 27200, 136);
				zro(at((cx.fp as u64 + 27200), iota(0), 136), &v104, 64);
				{ let i = words1(iota(0)); stj_u64(v104, splat64(0u64 as u64), |j| (((cx.fp as u64 + 27200)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v131 = fla(cx.fp as u64 + 27264, 136);
				{ let i = words1(iota(0)); stj_u8(v104, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 27264)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v133 = fla(cx.fp as u64 + 27268, 136);
				{ let i = words1(iota(0)); stj_u32(v104, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 27268)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v135 = i6789742892b8fb0c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v104, v118, v121, v120, v116);
				v137 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v104, v57, v137);
				v139 = fla(cx.fp as u64 + 33792, 176);
				cpy(at((cx.fp as u64 + 33792), iota(0), 176), [(v57 as u64); 16], &v104, 176);
				v141 = (((v74 as u64)) as *const u64).read_unaligned();
				v143 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v104, v139, splat(((v141 as u32)) as u32));
				v145 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v104, v57, v145);
				v148 = lda_u64(add64(v143, splat64(328u64 as u64)), v104);
				v149 = lo::<1, 2>(v148);
				if v105 {
					(v152, v153) = (splat(v40 as u32), 0u32);
					'l13: loop {
						v157 = bsl_r(v104, add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), add_r(v149, splat(1u32 as u32)))), v152);
						v161 = add_r(v157, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v85), splat(v153 as u32))));
						v163 = add64(splat64(v138 as u64), cat_w(v161, R([vdupq_n_u32(0); 1])));
						v165 = ((v153 as u64)).wrapping_mul(4u64);
						v167 = ld_u32(((cx.fp as u64 + 27136).wrapping_add((v165 as u64))) as *const u8, iota(0), 136);
						{ let i = words1(v161); stj_u32(v104, v167, |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v105 {
							v177 = v153.wrapping_add(1u32);
							if v105 {
								if ((v177 < 8u32)) {
									(v152, v153) = (v157, v177);
									continue 'l13;
								} else {
									break 'b14;
								}
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					}
				} else {
					break 'b14;
				}
			}
			v171 = cne_r(v135, splat(4294967295u32 as u32));
			v172 = and_r(v104, v171);
			v173 = any(&v172);
			if v173 {
				v187 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), add_r(v149, splat(1u32 as u32))));
				v191 = add_r(v187, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v85), splat(0u32 as u32))));
				{ let i = words1(v191); stj_u32(v172, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia76aaace7db9cdcd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = ief709f31211f362a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(shr64(v24, (32u64 as u32) % 64));
			v28 = i31c9d8bfc288dfb9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v26, (lo::<1, 2>(v24)), 0u32, 1u32, a3);
			v30 = clt_r(v28, splat(1u32 as u32));
			v31 = bic_r(v1, v30);
			v32 = bsl_r(v31, v28, splat(1u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = i61d5b55ea593ed08(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, v17, a3);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `wave_gate_pick_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia776e70bb9adfff3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = id1164ad8e8e2f48e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7d63c0f507570d9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v18: R<1>;
	let mut v48: u32;
	let mut v60: bool;
	let mut v67: u64;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v102: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v239: u32;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v315: u32;
	let mut v318: R<2>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v339: u32;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v368: R<2>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v389: R<2>;
	let mut v387: bool;
	let mut v394: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<1>;
	let mut v411: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v414: R<1>;
	v18 = k;
	v48 = 0u32;
	v60 = false;
	v67 = (l64(a3)[first(&v18)] as u64);
	v69 = eq64(a3, splat64(v67 as u64));
	v70 = bic_r(v18, v69);
	v71 = any(&v70);
	if v71 {
		v73 = (cx.fp as u64 + 7936);
		v74 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v76 = (cx.fp as u64 + 40960);
		{ let f = [(v76 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v74 as u64) as *mut u8, 176); }
		{ let f = [(v74 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v73 as u64) as *mut u8, 176); }
		v79 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v18, a5, a3, a27);
		v81 = ceq_r(v79, splat(4294967295u32 as u32));
		v82 = and_r(v18, v81);
		v83 = bic_r(v18, v82);
		v84 = any(&v83);
		if v84 {
			'b7: {
				v88 = (words1(v79)[first(&v83)] as u32);
				v89 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v83, a5, a3, v88);
				v91 = lda_u32(add64(a3, splat64(12u64 as u64)), v83);
				v96 = bsl_w(v83, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v79, v91), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v98 = lda_u32(add64(a3, splat64(16u64 as u64)), v83);
				v102 = bsl_w(v83, add64(splat64(a2 as u64), cat_w(mul_r(v79, v98), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v108 = mul64(cat_w(mul_r(v79, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v110 = bsl_w(v83, add64(splat64(a4 as u64), v108), splat64(a4 as u64));
				v112 = bsl_w(v83, add64(splat64(a5 as u64), v108), splat64(a5 as u64));
				v115 = add_r(mul_r(sub_r(splat(a27 as u32), v89), splat(16u32 as u32)), a28);
				v116 = lda_u32(a3, v83);
				v121 = lda_u32(add64(v110, mul64(cat_w(add_r(splat(0u32 as u32), v116), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v83);
				v122 = cge_r(v115, v121);
				v123 = v122;
				v124 = bic_r(v83, v123);
				v125 = any(&v124);
				if v125 {
					v129 = lda_u32(add64(v112, splat64(360u64 as u64)), v124);
					v130 = cne_r(v129, splat(0u32 as u32));
					v131 = v130;
					v132 = bic_r(v124, v131);
					v134 = lda_u32(add64(v112, splat64(364u64 as u64)), v132);
					v137 = bsl_r(v124, orr_r(v130, cne_r(v134, splat(0u32 as u32))), v122);
					v140 = v137;
					break 'b7;
				} else {
					v140 = v122;
					break 'b7;
				}
			}
			v141 = v140;
			v142 = and_r(v83, v141);
			v143 = orr_r(v82, v142);
			v144 = bic_r(v83, v143);
			v145 = any(&v144);
			if v145 {
				v148 = cne_r(v115, splat(0u32 as u32));
				v149 = and_r(v144, v148);
				v150 = orr_r(v143, v149);
				v151 = bic_r(v144, v150);
				v152 = any(&v151);
				if v152 {
					'b16: {
						v156 = lda_u32(add64(v102, splat64(12u64 as u64)), v151);
						v158 = lda_u32(add64(v102, splat64(8u64 as u64)), v151);
						v159 = ceq_r(v158, splat(4u32 as u32));
						v160 = ceq_r(v158, splat(3u32 as u32));
						v162 = orr_r(v159, v160);
						v163 = and_r(v151, v162);
						v164 = any(&v163);
						if v164 {
							v168 = lda_u32(add64(v96, splat64(4u64 as u64)), v163);
							v169 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v163, v73, v168);
							v171 = lda_u32(add64(v169, splat64(320u64 as u64)), v163);
							v174 = cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v171)), R([vdupq_n_u32(0); 1]));
							v175 = (l64(v112)[first(&v163)] as u64);
							v176 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v163, v175, 10u32, v174);
							v178 = ceq_r(v176, R([vdupq_n_u32(0); 1]));
							v179 = and_r(v163, v178);
							v180 = orr_r(v150, v179);
							v181 = bic_r(v163, v180);
							v182 = any(&v181);
							if v182 {
								v190 = lda_u32(add64(v96, splat64(40u64 as u64)), v181);
								v191 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v181, v73, v190);
								sta_u32(add64(v191, splat64(320u64 as u64)), v181, splat(0u32 as u32));
								v194 = v160;
								v195 = and_r(v181, v194);
								v196 = orr_r(v180, v195);
								v185 = v196;
								break 'b16;
							} else {
								v185 = v180;
								break 'b16;
							}
						} else {
							v185 = v150;
							break 'b16;
						}
					}
					v186 = bic_r(v151, v185);
					v187 = any(&v186);
					if v187 {
						v200 = lda_u32(add64(v96, splat64(0u64 as u64)), v186);
						v201 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v186, v73, v200);
						v203 = lda_u32(add64(v96, splat64(4u64 as u64)), v186);
						v204 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v186, v73, v203);
						v205 = add64(v204, splat64(352u64 as u64));
						v206 = lda_u32(v205, v186);
						v207 = ceq_r(v206, splat(0u32 as u32));
						v208 = v207;
						v209 = bic_r(v186, v208);
						v210 = add64(v204, splat64(356u64 as u64));
						v211 = lda_u32(v210, v209);
						v214 = orr_r(v207, cne_r(v211, splat(0u32 as u32)));
						v215 = and_r(v186, v214);
						v216 = orr_r(v185, v215);
						v217 = bic_r(v186, v216);
						v218 = any(&v217);
						if v218 {
							'b23: {
								v222 = lda_u32(add64(v204, splat64(324u64 as u64)), v217);
								v224 = cne_r(v222, splat(0u32 as u32));
								v225 = and_r(v217, v224);
								v226 = any(&v225);
								if v226 {
									sta_u32(v210, v225, splat(1u32 as u32));
									v230 = orr_r(v216, v225);
									v233 = v230;
									break 'b23;
								} else {
									v233 = v216;
									break 'b23;
								}
							}
							v234 = bic_r(v217, v233);
							v235 = any(&v234);
							if v235 {
								'b29: {
									if v235 {
										(v239, v240, v241, v242, v243, v244, v245, v246) = (0u32, splat(if v60 { u32::MAX } else { 0 }), splat(if v60 { u32::MAX } else { 0 }), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										'l28: loop {
											'b36: {
												v248 = add_r(mul_r(v156, splat(8u32 as u32)), splat(v239 as u32));
												v250 = lda_u32(add64(v201, splat64(324u64 as u64)), v234);
												v256 = lda_u32(add64(v201, cat_w(add_r(add_r(v250, mul_r(splat(128u32 as u32), v248)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v234);
												v258 = bsl_r(v234, cne_r(v256, splat(0u32 as u32)), v240);
												v260 = ceq_r(v258, R([vdupq_n_u32(0); 1]));
												v261 = and_r(v234, v260);
												v262 = bic_r(v234, v261);
												v263 = bic_r(v262, v233);
												v264 = any(&v263);
												if v264 {
													'b39: {
														v275 = lda_u32(add64(v96, splat64((((2u32.wrapping_add(v239) as u64)).wrapping_mul(4u64)) as u64)), v263);
														v276 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v263, v73, v275);
														v278 = lda_u32(add64(v276, splat64(328u64 as u64)), v263);
														v280 = bsl_r(v263, ceq_r(v278, splat(810440018u32 as u32)), v241);
														v281 = v280;
														v282 = and_r(v263, v281);
														v283 = bic_r(v263, v281);
														v284 = any(&v282);
														if v284 {
															v295 = lda_u32(add64(v276, splat64(336u64 as u64)), v282);
															v297 = lda_u32(add64(v276, splat64(332u64 as u64)), v282);
															v299 = clt_r(v295, v297);
															v300 = and_r(v282, v299);
															v301 = bic_r(v282, v299);
															v303 = bsl_r(v301, v297, bsl_r(v300, v295, v242));
															v304 = bsl_r(v282, v303, v243);
															(v307, v308) = (v304, v303);
															break 'b39;
														} else {
															(v307, v308) = (v243, v242);
															break 'b39;
														}
													}
													v309 = bsl_r(v283, splat(0u32 as u32), v307);
													v311 = lda_u32(add64(v276, splat64(340u64 as u64)), v282);
													v313 = bsl_r(v283, splat(0u32 as u32), bsl_r(v282, v311, v244));
													v315 = 384u32.wrapping_add(8u32.wrapping_mul(v239));
													v318 = add64(v204, splat64(((v315.wrapping_add(4u32) as u64)) as u64));
													v319 = lda_u32(v318, v263);
													v321 = cgt_r(v313, splat(0u32 as u32));
													v322 = and_r(v263, v321);
													v323 = bsl_r(v322, splat(if true { u32::MAX } else { 0 }), v245);
													v325 = cgt_r(v309, v319);
													v326 = and_r(v263, v325);
													v327 = bsl_r(v326, splat(if true { u32::MAX } else { 0 }), v246);
													v329 = ceq_r(v158, splat(2u32 as u32));
													v330 = and_r(v263, v329);
													v331 = any(&v330);
													if v331 {
														sta_u32(add64(v204, splat64(((v315 as u64)) as u64)), v330, v319);
														sta_u32(v318, v330, v309);
														(v287, v288, v289, v290, v291, v292) = (v280, v308, v309, v313, v323, v327);
														break 'b36;
													} else {
														(v287, v288, v289, v290, v291, v292) = (v280, v308, v309, v313, v323, v327);
														break 'b36;
													}
												} else {
													(v287, v288, v289, v290, v291, v292) = (v241, v242, v243, v244, v245, v246);
													break 'b36;
												}
											}
											if v235 {
												v339 = v239.wrapping_add(1u32);
												if v235 {
													if ((v339 < 8u32)) {
														(v239, v240, v241, v242, v243, v244, v245, v246) = (v339, v258, v287, v288, v289, v290, v291, v292);
														continue 'l28;
													} else {
														(v266, v267) = (v291, v292);
														break 'b29;
													}
												} else {
													(v266, v267) = (v291, v292);
													break 'b29;
												}
											} else {
												(v266, v267) = (v291, v292);
												break 'b29;
											}
										}
									} else {
										(v266, v267) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										break 'b29;
									}
								}
								if v235 {
									v348 = ceq_r(v158, splat(2u32 as u32));
									v349 = and_r(v234, v348);
									v350 = orr_r(v233, v349);
									v351 = bic_r(v234, v350);
									v352 = any(&v351);
									if v352 {
										'b48: {
											v355 = v266;
											v356 = and_r(v351, v355);
											v357 = any(&v356);
											if v357 {
												sta_u32(v210, v356, splat(2u32 as u32));
												v361 = orr_r(v350, v356);
												v364 = v361;
												break 'b48;
											} else {
												v364 = v350;
												break 'b48;
											}
										}
										v365 = bic_r(v351, v364);
										v366 = any(&v365);
										if v366 {
											'b57: {
												v368 = add64(v204, splat64(364u64 as u64));
												v369 = lda_u32(v368, v365);
												v371 = ceq_r(v369, splat(1u32 as u32));
												v372 = and_r(v365, v371);
												v373 = bic_r(v365, v371);
												v374 = any(&v372);
												if v374 {
													'b58: {
														v377 = add64(v204, splat64(372u64 as u64));
														v378 = lda_u32(v377, v372);
														sta_u32(v377, v372, splat(0u32 as u32));
														v381 = cne_r(v378, splat(0u32 as u32));
														v382 = and_r(v372, v381);
														v383 = bic_r(v372, v381);
														v384 = any(&v382);
														if v384 {
															v389 = add64(v204, splat64(368u64 as u64));
															sta_u32(v389, v382, sub_r(splat(4294967295u32 as u32), v378));
															break 'b58;
														} else {
															break 'b58;
														}
													}
													v394 = any(&v383);
													if v394 {
														sta_u32(v368, v383, splat(2u32 as u32));
														break 'b57;
													} else {
														break 'b57;
													}
												} else {
													break 'b57;
												}
											}
											'b65: {
												v387 = any(&v373);
												if v387 {
													sta_u32(v368, v373, splat(0u32 as u32));
													v401 = ceq_r(v267, R([vdupq_n_u32(0); 1]));
													v402 = and_r(v373, v401);
													v403 = any(&v402);
													if v403 {
														sta_u32(v210, v402, splat(1u32 as u32));
														v411 = orr_r(v364, v402);
														v406 = v411;
														break 'b65;
													} else {
														v406 = v364;
														break 'b65;
													}
												} else {
													v406 = v364;
													break 'b65;
												}
											}
											v407 = bic_r(v365, v406);
											v408 = any(&v407);
											if v408 {
												v414 = lda_u32(v205, v407);
												sta_u32(v205, v407, add_r(v414, splat(1u32 as u32)));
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
									return ;
								}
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
					return ;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		id55e75d04e685284(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v18, a0, a1, a2, v67, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7e3e83662335f09(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28416, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				}
			}
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v2, 104);
			cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = fla(cx.fp as u64 + 25188, 104);
			v102 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v103 = fla(cx.fp as u64 + 25184, 104);
			v104 = ld_u32(((cx.fp as u64 + 25184)) as *const u8, iota(0), 104);
			v107 = bsl_r(v100, mul_r(mul_r(v102, v104), splat(6u32 as u32)), splat(0u32 as u32));
			v29 = v107;
			break 'b5;
		} else {
			v27 = ib278492ecbedf66b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `consolidate_encwords_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia815f8f9c61d5441(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u64;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: u64;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<2>;
	let mut v187: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73216);
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(16u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			'b13: {
				v106 = fla(cx.fp as u64 + 19968, 208);
				v107 = fla(cx.fp as u64 + 26624, 208);
				i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 75776, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v94, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v94, 208);
				v112 = fla(cx.fp as u64 + 33280, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v114);
				v116 = fla(cx.fp as u64 + 20172, 208);
				v117 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v118 = fla(cx.fp as u64 + 35328, 64);
				v120 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v121 = bic_r(v94, v120);
				v122 = any(&v121);
				if v122 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, splat64(v115 as u64), v117);
					v126 = fla(cx.fp as u64 + 59392, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v94, 64);
					break 'b13;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v115, v117);
					v130 = fla(cx.fp as u64 + 59392, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v94, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v94, 64);
				v134 = (((v113 as u64)) as *const u32).read_unaligned();
				v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v134);
				v136 = fla(cx.fp as u64 + 37632, 104);
				v138 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v138);
				v140 = fla(cx.fp as u64 + 56320, 64);
				cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v94, 64);
				v142 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v94);
				v145 = fla(cx.fp as u64 + 40960, 104);
				v147 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
				v148 = bic_r(v94, v147);
				v149 = (l64(v106)[first(&v94)] as u64);
				v151 = eq64(v106, splat64(v149 as u64));
				v152 = bic_r(v94, v151);
				v153 = orr_r(v148, v152);
				v154 = any(&v153);
				if v154 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, splat64(v139 as u64), v106, v144);
					v157 = fla(cx.fp as u64 + 81920, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v94, 104);
					break 'b16;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v139, v149, v144);
					v161 = fla(cx.fp as u64 + 81920, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v94, 104);
					break 'b16;
				}
			}
			'b19: {
				cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v94, 104);
				v165 = fla(cx.fp as u64 + 44288, 352);
				v166 = (l64(v112)[first(&v94)] as u64);
				v168 = eq64(v112, splat64(v166 as u64));
				v169 = bic_r(v94, v168);
				v170 = orr_r(v152, v169);
				v172 = splat(if ((v135 == v135)) { u32::MAX } else { 0 });
				v173 = bic_r(v94, v172);
				v174 = orr_r(v170, v173);
				v175 = (l64(v136)[first(&v94)] as u64);
				v177 = eq64(v136, splat64(v175 as u64));
				v178 = bic_r(v94, v177);
				v179 = orr_r(v174, v178);
				v180 = any(&v179);
				if v180 {
					iccb32a4c5248bdcc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v106, v112, splat64(v135 as u64), v136);
					v183 = fla(cx.fp as u64 + 87552, 352);
					cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v94, 352);
					break 'b19;
				} else {
					ifa1a9a142d246e70(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v149, v166, v135, v175);
					v187 = (cx.fp as u64 + 87552);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v187 as u64); 16], &v94, 352);
					break 'b19;
				}
			}
			ifbb8ffbd6426565b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v165, splat64(v135 as u64), v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia81c051df1bf1d96(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: R<1>;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v149: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v169: R<2>;
	let mut v173: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: R<1>;
	let mut v182: u32;
	let mut v184: u32;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v265: bool;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v237: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v250: u32;
	let mut v251: bool;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v238: R<1>;
	let mut v240: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v326: bool;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: u32;
	let mut v300: u32;
	let mut v301: bool;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v383: bool;
	let mut v311: R<1>;
	let mut v355: u32;
	let mut v356: u32;
	let mut v357: bool;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v426: bool;
	let mut v320: R<1>;
	let mut v366: R<1>;
	let mut v368: R<2>;
	let mut v369: R<1>;
	let mut v404: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v378: R<1>;
	let mut v414: R<1>;
	let mut v461: u32;
	let mut v462: u32;
	let mut v463: bool;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v614: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v485: bool;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v633: bool;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v606: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v495: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v502: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v661: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: bool;
	let mut v528: R<1>;
	let mut v531: R<1>;
	let mut v669: R<1>;
	let mut v670: R<2>;
	let mut v671: R<1>;
	let mut v672: R<2>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<2>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: bool;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v700: u32;
	let mut v701: u32;
	let mut v702: bool;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v1100: u64;
	let mut v1102: u32;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: bool;
	let mut v571: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v585: R<1>;
	let mut v567: R<1>;
	let mut v568: bool;
	let mut v730: bool;
	let mut v715: R<1>;
	let mut v716: bool;
	let mut v1110: u64;
	let mut v591: u32;
	let mut v592: u32;
	let mut v593: u32;
	let mut v594: bool;
	let mut v595: R<1>;
	let mut v598: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v589: R<1>;
	let mut v602: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: bool;
	let mut v1058: R<1>;
	let mut v599: R<1>;
	let mut v738: R<1>;
	let mut v740: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v767: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v778: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: bool;
	let mut v788: R<1>;
	let mut v790: R<2>;
	let mut v791: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v808: bool;
	let mut v802: R<1>;
	let mut v803: bool;
	let mut v836: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v810: R<1>;
	let mut v1054: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v849: R<1>;
	let mut v852: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: bool;
	let mut v811: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v824: R<2>;
	let mut v825: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v863: R<1>;
	let mut v867: R<1>;
	let mut v869: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v891: R<1>;
	let mut v893: R<1>;
	let mut v899: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v900: bool;
	let mut v977: bool;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: bool;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v985: bool;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v908: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: bool;
	let mut v919: R<1>;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1009: R<1>;
	let mut v1012: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1017: bool;
	let mut v925: u32;
	let mut v926: u32;
	let mut v927: u32;
	let mut v928: bool;
	let mut v929: R<1>;
	let mut v932: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: bool;
	let mut v1021: R<1>;
	let mut v1022: u32;
	let mut v1023: u32;
	let mut v1024: bool;
	let mut v1025: R<1>;
	let mut v1028: R<1>;
	let mut v1045: R<1>;
	let mut v1047: R<2>;
	let mut v1048: R<1>;
	let mut v933: R<1>;
	let mut v936: R<1>;
	let mut v938: R<1>;
	let mut v944: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1032: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: bool;
	let mut v945: bool;
	let mut v1042: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: bool;
	let mut v953: R<1>;
	let mut v955: R<1>;
	let mut v961: R<1>;
	let mut v962: bool;
	let mut v965: R<1>;
	let mut v967: R<1>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v89 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3 as u64)) as *const u32).read_unaligned();
	v93 = (cx.fp as u64 + 7936);
	v94 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v96 = (cx.fp as u64 + 62464);
	{ let f = [(v96 as u64); 16]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v28)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v103 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v89) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v91) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v121 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(16u32) as u32), a28);
			v126 = (((v117.wrapping_add((((0u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v127 = cge_r(v121, splat(v126 as u32));
			v128 = v127;
			v129 = bic_r(v28, v128);
			v130 = any(&v129);
			if v130 {
				'b8: {
					v133 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v134 = (v133 != 0u32);
					if v134 {
						v149 = splat(if v134 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v145 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v147 = bsl_r(v129, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v134 { u32::MAX } else { 0 }));
						v149 = v147;
						break 'b8;
					}
				}
				v150 = bsl_r(v129, v149, v127);
				v137 = v150;
				break 'b7;
			} else {
				v137 = v127;
				break 'b7;
			}
		}
		v138 = v137;
		v139 = and_r(v28, v138);
		v140 = bic_r(v28, v139);
		v141 = any(&v140);
		if v141 {
			v153 = cne_r(v121, splat(0u32 as u32));
			v154 = and_r(v140, v153);
			v155 = orr_r(v139, v154);
			v156 = bic_r(v140, v155);
			v157 = any(&v156);
			if v157 {
				'b15: {
					v160 = fla(cx.fp as u64 + 19968, 208);
					v161 = fla(cx.fp as u64 + 26624, 208);
					v163 = splat(if ((v110 == v110)) { u32::MAX } else { 0 });
					v164 = bic_r(v156, v163);
					v165 = any(&v164);
					if v165 {
						i7717e3a9e47519a6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, splat64(v93 as u64), splat64(v110 as u64));
						v169 = fla(cx.fp as u64 + 59904, 208);
						cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 59904), &v156, 208);
						break 'b15;
					} else {
						ic14b71609b8cce63(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v110);
						v173 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v173 as u64); 16], &v156, 208);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v156, 208);
				v178 = (((v107.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v178);
				v180 = id042868f1661f654(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, splat64(v93 as u64), splat64(v110 as u64));
				v182 = (((v179.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v184 = (((v179.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v186 = (((v179.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v187 = v179.wrapping_add(504u64);
				v188 = (((v187 as u64)) as *const u32).read_unaligned();
				(v190, v191, v192) = (v156, splat(0u32 as u32), splat(v58 as u32));
				'l16: loop {
					'b21: {
						v193 = any(&v190);
						if v193 {
							v196 = clt_r(v191, v180);
							v197 = and_r(v190, v196);
							v198 = any(&v197);
							if v198 {
								'b28: {
									v202 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v191));
									v205 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v202), 1);
									v206 = add_r(v202, splat(4u32 as u32));
									v209 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v206), 1);
									v210 = add_r(v202, splat(12u32 as u32));
									v213 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v210), 1);
									v214 = ceq_r(v213, splat(0u32 as u32));
									v217 = and_r(v214, cgt_r(v209, splat(0u32 as u32)));
									v218 = and_r(v197, v217);
									v219 = any(&v218);
									if v219 {
										'b32: {
											v223 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v205));
											v226 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v218, v223), 1);
											v227 = add_r(v226, splat(20u32 as u32));
											v230 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v218, v227), 1);
											v231 = cne_r(v230, splat(0u32 as u32));
											v232 = v231;
											v233 = and_r(v218, v232);
											v234 = any(&v233);
											if v234 {
												v250 = (words1(v226)[first(&v233)] as u32);
												v251 = ie400200122a37830(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v233, v179, v250);
												v252 = bsl_r(v233, splat(if v251 { u32::MAX } else { 0 }), v231);
												v255 = v252;
												break 'b32;
											} else {
												v255 = v231;
												break 'b32;
											}
										}
										v256 = bsl_r(v218, v255, splat(if false { u32::MAX } else { 0 }));
										v237 = v256;
										break 'b28;
									} else {
										v237 = splat(if false { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v238 = add_r(v202, splat(8u32 as u32));
								v240 = add64(splat64(v179 as u64), cat_w(v238, R([vdupq_n_u32(0); 1])));
								v241 = v237;
								v242 = and_r(v197, v241);
								v243 = bic_r(v197, v241);
								v245 = bsl_r(v243, splat(0u32 as u32), bsl_r(v242, splat(1u32 as u32), v192));
								{ let i = words1(v238); stj_u32(v197, v245, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v247 = bic_r(v197, v155);
								v248 = any(&v247);
								if v248 {
									v259 = bsl_r(v247, add_r(v191, splat(1u32 as u32)), v191);
									(v190, v191, v192) = (v247, v259, v245);
									continue 'l16;
								} else {
									(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
									break 'b21;
								}
							} else {
								(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
								break 'b21;
							}
						} else {
							(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
							break 'b21;
						}
					}
					'l21: loop {
						'b31: {
							v265 = any(&v262);
							if v265 {
								v268 = clt_r(v263, v180);
								v269 = and_r(v262, v268);
								v270 = any(&v269);
								if v270 {
									'b39: {
										v274 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v263));
										v275 = add_r(v274, splat(8u32 as u32));
										v277 = add64(splat64(v179 as u64), cat_w(v275, R([vdupq_n_u32(0); 1])));
										v278 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v269, v275), 1);
										v280 = cne_r(and_r(v278, splat(1u32 as u32)), splat(0u32 as u32));
										v281 = v280;
										v282 = and_r(v269, v281);
										v283 = any(&v282);
										if v283 {
											v288 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v274), 1);
											v290 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v288));
											v293 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v290), 1);
											v294 = add_r(v293, splat(8u32 as u32));
											v297 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v294), 1);
											v298 = bsl_r(v282, v297, v264);
											v299 = (words1(v180)[first(&v282)] as u32);
											v300 = (words1(v298)[first(&v282)] as u32);
											v301 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v282, v179, v299, v186, v300, v300);
											v302 = bsl_r(v282, splat(if v301 { u32::MAX } else { 0 }), v280);
											(v305, v306) = (v302, v298);
											break 'b39;
										} else {
											(v305, v306) = (v280, v264);
											break 'b39;
										}
									}
									'b49: {
										v307 = v305;
										v308 = and_r(v269, v307);
										v309 = any(&v308);
										if v309 {
											v311 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v308, v275), 1);
											{ let i = words1(v275); stj_u32(v308, orr_r(v311, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v316 = bic_r(v269, v155);
									v317 = any(&v316);
									if v317 {
										v320 = bsl_r(v316, add_r(v263, splat(1u32 as u32)), v263);
										(v262, v263, v264) = (v316, v320, v306);
										continue 'l21;
									} else {
										(v323, v324, v325) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b31;
									}
								} else {
									(v323, v324, v325) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b31;
								}
							} else {
								(v323, v324, v325) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b31;
							}
						}
						'l31: loop {
							'b42: {
								v326 = any(&v323);
								if v326 {
									v329 = clt_r(v324, v180);
									v330 = and_r(v323, v329);
									v331 = any(&v330);
									if v331 {
										'b50: {
											v335 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v324));
											v336 = add_r(v335, splat(12u32 as u32));
											v339 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v330, v336), 1);
											v340 = ceq_r(v339, splat(0u32 as u32));
											v341 = v340;
											v342 = and_r(v330, v341);
											v343 = add_r(v335, splat(4u32 as u32));
											v346 = ld_u32(base_on(&v342, 0u64.wrapping_add((v179 as u64))), ix_on(v342, v343), 1);
											v349 = bsl_r(v330, and_r(v340, cgt_r(v346, splat(0u32 as u32))), v325);
											v350 = v349;
											v351 = and_r(v330, v350);
											v352 = any(&v351);
											if v352 {
												v355 = (words1(v180)[first(&v351)] as u32);
												v356 = (words1(v324)[first(&v351)] as u32);
												v357 = i148025da1d3824a9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v351, v179, v355, v186, v356);
												v358 = bsl_r(v351, splat(if v357 { u32::MAX } else { 0 }), v349);
												v361 = v358;
												break 'b50;
											} else {
												v361 = v349;
												break 'b50;
											}
										}
										'b62: {
											v362 = v361;
											v363 = and_r(v330, v362);
											v364 = any(&v363);
											if v364 {
												v366 = add_r(v335, splat(8u32 as u32));
												v368 = add64(splat64(v179 as u64), cat_w(v366, R([vdupq_n_u32(0); 1])));
												v369 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v363, v366), 1);
												{ let i = words1(v366); stj_u32(v363, orr_r(v369, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v374 = bic_r(v330, v155);
										v375 = any(&v374);
										if v375 {
											v378 = bsl_r(v374, add_r(v324, splat(1u32 as u32)), v324);
											(v323, v324, v325) = (v374, v378, v349);
											continue 'l31;
										} else {
											(v381, v382) = (v156, splat(0u32 as u32));
											break 'b42;
										}
									} else {
										(v381, v382) = (v156, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v381, v382) = (v156, splat(0u32 as u32));
									break 'b42;
								}
							}
							'l42: loop {
								'b53: {
									v383 = any(&v381);
									if v383 {
										v386 = clt_r(v382, v180);
										v387 = and_r(v381, v386);
										v388 = any(&v387);
										if v388 {
											'b63: {
												v392 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v382));
												v393 = add_r(v392, splat(8u32 as u32));
												v396 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v387, v393), 1);
												v399 = cne_r(and_r(v396, splat(8u32 as u32)), splat(0u32 as u32));
												v400 = and_r(v387, v399);
												v401 = any(&v400);
												if v401 {
													v404 = add_r(v392, splat(12u32 as u32));
													{ let i = words1(v404); stj_u32(v400, splat(9u32 as u32), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v410 = bic_r(v387, v155);
											v411 = any(&v410);
											if v411 {
												v414 = bsl_r(v410, add_r(v382, splat(1u32 as u32)), v382);
												(v381, v382) = (v410, v414);
												continue 'l42;
											} else {
												(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v426 = any(&v417);
										if v426 {
											v435 = clt_r(v418, v180);
											v436 = and_r(v417, v435);
											v437 = any(&v436);
											if v437 {
												'b76: {
													v441 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v418));
													v444 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v436, v441), 1);
													v445 = add_r(v441, splat(4u32 as u32));
													v448 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v436, v445), 1);
													v449 = add_r(v441, splat(12u32 as u32));
													v452 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v436, v449), 1);
													v454 = cne_r(v452, splat(0u32 as u32));
													v455 = and_r(v436, v454);
													v456 = bic_r(v436, v455);
													v457 = bic_r(v456, v155);
													v458 = any(&v457);
													if v458 {
														v461 = (words1(v180)[first(&v457)] as u32);
														v462 = (words1(v418)[first(&v457)] as u32);
														v463 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v457, v179, v461, v186, v462);
														(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v457, splat(0u32 as u32), v419, v420, v421, v422, v423, v424, v425);
														'l75: loop {
															v485 = any(&v476);
															if v485 {
																v488 = clt_r(v477, v448);
																v489 = and_r(v476, v488);
																v490 = any(&v489);
																if v490 {
																	'b95: {
																		v495 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), add_r(v444, v477)));
																		v498 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v489, v495), 1);
																		v499 = add_r(v498, splat(20u32 as u32));
																		v502 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v489, v499), 1);
																		v504 = ceq_r(v502, splat(0u32 as u32));
																		v505 = and_r(v489, v504);
																		v506 = bsl_r(v505, splat(0u32 as u32), v478);
																		v507 = bic_r(v489, v505);
																		v509 = ceq_r(v502, splat(2u32 as u32));
																		v510 = and_r(v507, v509);
																		v511 = bsl_r(v510, splat(3u32 as u32), v506);
																		v512 = orr_r(v505, v510);
																		v513 = bic_r(v507, v512);
																		v514 = add_r(v498, splat(16u32 as u32));
																		v517 = ld_u32(base_on(&v513, 0u64.wrapping_add((v179 as u64))), ix_on(v513, v514), 1);
																		v519 = ceq_r(v517, splat(4294967295u32 as u32));
																		v520 = and_r(v513, v519);
																		v521 = bic_r(v513, v519);
																		v523 = bsl_r(v521, splat(2u32 as u32), bsl_r(v520, splat(1u32 as u32), v479));
																		v524 = bsl_r(v513, v523, v511);
																		if v463 {
																			v528 = bsl_r(v489, ceq_r(v524, splat(3u32 as u32)), splat(if v463 { u32::MAX } else { 0 }));
																			v531 = v528;
																			break 'b95;
																		} else {
																			v531 = splat(if v463 { u32::MAX } else { 0 });
																			break 'b95;
																		}
																	}
																	'b106: {
																		v532 = v531;
																		v533 = and_r(v489, v532);
																		v534 = bic_r(v489, v533);
																		v535 = bic_r(v534, v155);
																		v536 = any(&v535);
																		if v536 {
																			'b113: {
																				v539 = ceq_r(v524, splat(0u32 as u32));
																				v540 = and_r(v535, v539);
																				v541 = bic_r(v535, v539);
																				v543 = bsl_r(v540, add_r(v480, splat(1u32 as u32)), v480);
																				v545 = ceq_r(v524, splat(1u32 as u32));
																				v546 = and_r(v541, v545);
																				v547 = bic_r(v541, v545);
																				v549 = bsl_r(v546, add_r(v481, splat(1u32 as u32)), v481);
																				v550 = ceq_r(v524, splat(2u32 as u32));
																				v551 = v550;
																				v552 = and_r(v547, v551);
																				v553 = bic_r(v547, v551);
																				v555 = bsl_r(v552, add_r(v482, splat(1u32 as u32)), v482);
																				v557 = bsl_r(v553, add_r(v483, splat(1u32 as u32)), v483);
																				v558 = and_r(v535, v551);
																				v559 = any(&v558);
																				if v559 {
																					'b120: {
																						v571 = add_r(add_r(v498, splat(48u32 as u32)), splat(4u32 as u32));
																						v574 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v558, v571), 1);
																						v575 = add_r(v498, splat(8u32 as u32));
																						v578 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v558, v575), 1);
																						v579 = ceq_r(v574, v578);
																						v580 = v579;
																						v581 = bic_r(v558, v580);
																						v582 = any(&v581);
																						if v582 {
																							v591 = (words1(v180)[first(&v581)] as u32);
																							v592 = (words1(v574)[first(&v581)] as u32);
																							v593 = (words1(v578)[first(&v581)] as u32);
																							v594 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v581, v179, v591, v186, v592, v593);
																							v595 = bsl_r(v581, splat(if v594 { u32::MAX } else { 0 }), v579);
																							v598 = v595;
																							break 'b120;
																						} else {
																							v598 = v579;
																							break 'b120;
																						}
																					}
																					v599 = bsl_r(v558, v598, v550);
																					v585 = v599;
																					break 'b113;
																				} else {
																					v585 = v550;
																					break 'b113;
																				}
																			}
																			v586 = v585;
																			v587 = and_r(v535, v586);
																			v589 = bsl_r(v587, add_r(v484, splat(1u32 as u32)), v484);
																			(v562, v563, v564, v565, v566) = (v543, v549, v555, v557, v589);
																			break 'b106;
																		} else {
																			(v562, v563, v564, v565, v566) = (v480, v481, v482, v483, v484);
																			break 'b106;
																		}
																	}
																	v567 = bic_r(v489, v155);
																	v568 = any(&v567);
																	if v568 {
																		v602 = bsl_r(v567, add_r(v477, splat(1u32 as u32)), v477);
																		(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v567, v602, v524, v523, v562, v563, v564, v565, v566);
																		continue 'l75;
																	} else {
																		(v466, v467, v468, v469, v470, v471, v472) = (v524, v523, v562, v563, v564, v565, v566);
																		break 'b76;
																	}
																} else {
																	(v466, v467, v468, v469, v470, v471, v472) = (v478, v479, v480, v481, v482, v483, v484);
																	break 'b76;
																}
															} else {
																(v466, v467, v468, v469, v470, v471, v472) = (v478, v479, v480, v481, v482, v483, v484);
																break 'b76;
															}
														}
													} else {
														(v466, v467, v468, v469, v470, v471, v472) = (v419, v420, v421, v422, v423, v424, v425);
														break 'b76;
													}
												}
												v473 = bic_r(v436, v155);
												v474 = any(&v473);
												if v474 {
													v606 = bsl_r(v473, add_r(v418, splat(1u32 as u32)), v418);
													(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v473, v606, v466, v467, v468, v469, v470, v471, v472);
													continue 'l53;
												} else {
													(v428, v429, v430, v431, v432) = (v468, v469, v470, v472, v471);
													break 'b66;
												}
											} else {
												(v428, v429, v430, v431, v432) = (v421, v422, v423, v425, v424);
												break 'b66;
											}
										} else {
											(v428, v429, v430, v431, v432) = (v421, v422, v423, v425, v424);
											break 'b66;
										}
									}
									if v157 {
										v610 = add_r(splat(v188 as u32), mul_r(splat(4u32 as u32), v428));
										v612 = add_r(v610, mul_r(splat(4u32 as u32), v429));
										v614 = add_r(v612, mul_r(splat(4u32 as u32), v430));
										(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v156, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v431, splat(0u32 as u32), splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v633 = any(&v617);
												if v633 {
													v644 = clt_r(v618, v180);
													v645 = and_r(v617, v644);
													v646 = any(&v645);
													if v646 {
														'b96: {
															v650 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v618));
															v653 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v645, v650), 1);
															v654 = add_r(v650, splat(4u32 as u32));
															v657 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v645, v654), 1);
															v658 = add_r(v650, splat(12u32 as u32));
															v661 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v645, v658), 1);
															v663 = cne_r(v661, splat(0u32 as u32));
															v664 = and_r(v645, v663);
															v665 = any(&v664);
															if v665 {
																v669 = bsl_r(v664, add_r(v619, splat(1u32 as u32)), v619);
																v670 = fla(cx.fp as u64 + 20144, 208);
																v671 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v672 = i321d6cce1407f050(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v664, v93, v671, v618, 0u32);
																v673 = lo::<1, 2>(v672);
																v674 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v675 = i321d6cce1407f050(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v664, v93, v674, v618, 1u32);
																v676 = lo::<1, 2>(v675);
																v677 = ceq_r(v620, splat(0u32 as u32));
																v679 = orr_r(v677, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v673.0[r]), vreinterpretq_s32_u32(v621.0[r])))));
																v680 = ceq_r(v673, v621);
																v684 = orr_r(v679, and_r(v680, clt_r(v676, v622)));
																v685 = and_r(v664, v684);
																v686 = bsl_r(v685, v673, v621);
																v687 = bsl_r(v685, v676, v622);
																v688 = bsl_r(v685, v661, v620);
																(v691, v692, v693, v694, v695) = (v664, v669, v688, v686, v687);
																break 'b96;
															} else {
																(v691, v692, v693, v694, v695) = (v60, v619, v620, v621, v622);
																break 'b96;
															}
														}
														'b108: {
															v696 = bic_r(v645, v691);
															v697 = bic_r(v696, v155);
															v698 = any(&v697);
															if v698 {
																v700 = (words1(v180)[first(&v697)] as u32);
																v701 = (words1(v618)[first(&v697)] as u32);
																v702 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v697, v179, v700, v186, v701);
																(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729) = (v697, splat(0u32 as u32), v623, v624, v625, v626, v627, v628, v629, v630, v631, v632);
																'l107: loop {
																	v730 = any(&v718);
																	if v730 {
																		v733 = clt_r(v719, v657);
																		v734 = and_r(v718, v733);
																		v735 = any(&v734);
																		if v735 {
																			'b125: {
																				v738 = add_r(v653, v719);
																				v740 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v738));
																				v743 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v734, v740), 1);
																				v744 = add_r(v743, splat(24u32 as u32));
																				v747 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v734, v744), 1);
																				v748 = add_r(v743, splat(48u32 as u32));
																				v749 = add_r(v743, splat(20u32 as u32));
																				v752 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v734, v749), 1);
																				v754 = ceq_r(v752, splat(0u32 as u32));
																				v755 = and_r(v734, v754);
																				v756 = bsl_r(v755, splat(0u32 as u32), v720);
																				v757 = bic_r(v734, v755);
																				v759 = ceq_r(v752, splat(2u32 as u32));
																				v760 = and_r(v757, v759);
																				v761 = bsl_r(v760, splat(3u32 as u32), v756);
																				v762 = orr_r(v755, v760);
																				v763 = bic_r(v757, v762);
																				v764 = add_r(v743, splat(16u32 as u32));
																				v767 = ld_u32(base_on(&v763, 0u64.wrapping_add((v179 as u64))), ix_on(v763, v764), 1);
																				v769 = ceq_r(v767, splat(4294967295u32 as u32));
																				v770 = and_r(v763, v769);
																				v771 = bic_r(v763, v769);
																				v773 = bsl_r(v771, splat(2u32 as u32), bsl_r(v770, splat(1u32 as u32), v721));
																				v774 = bsl_r(v763, v773, v761);
																				if v702 {
																					v778 = bsl_r(v734, ceq_r(v774, splat(3u32 as u32)), splat(if v702 { u32::MAX } else { 0 }));
																					v781 = v778;
																					break 'b125;
																				} else {
																					v781 = splat(if v702 { u32::MAX } else { 0 });
																					break 'b125;
																				}
																			}
																			'b129: {
																				v782 = v781;
																				v783 = and_r(v734, v782);
																				v784 = bic_r(v734, v783);
																				v785 = bic_r(v784, v155);
																				v786 = any(&v785);
																				if v786 {
																					v788 = add_r(v743, splat(8u32 as u32));
																					v790 = add64(splat64(v179 as u64), cat_w(v788, R([vdupq_n_u32(0); 1])));
																					v791 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v785, v788), 1);
																					(v805, v806, v807) = (v785, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l128: loop {
																						'b136: {
																							v808 = any(&v805);
																							if v808 {
																								v836 = clt_r(v806, splat(8u32 as u32));
																								v839 = and_r(v836, ceq_r(v807, splat(4294967295u32 as u32)));
																								v840 = and_r(v805, v839);
																								v841 = any(&v840);
																								if v841 {
																									v844 = cne_r(v791, splat(0u32 as u32));
																									v845 = v844;
																									v846 = and_r(v840, v845);
																									v849 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v806)));
																									v852 = ld_u32(base_on(&v846, 0u64.wrapping_add((v179 as u64))), ix_on(v846, v849), 1);
																									v855 = and_r(v844, ceq_r(v852, v791));
																									v856 = and_r(v840, v855);
																									v857 = bsl_r(v856, v806, v807);
																									v858 = bic_r(v840, v155);
																									v859 = any(&v858);
																									if v859 {
																										v863 = bsl_r(v858, add_r(v806, splat(1u32 as u32)), v806);
																										(v805, v806, v807) = (v858, v863, v857);
																										continue 'l128;
																									} else {
																										v810 = v857;
																										break 'b136;
																									}
																								} else {
																									v810 = v807;
																									break 'b136;
																								}
																							} else {
																								v810 = v807;
																								break 'b136;
																							}
																						}
																						'b141: {
																							v811 = add_r(v743, splat(44u32 as u32));
																							{ let i = words1(v811); stj_u32(v785, v810, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v815 = ceq_r(v810, splat(4294967295u32 as u32));
																							v816 = ceq_r(v774, splat(0u32 as u32));
																							v818 = and_r(v815, v816);
																							v819 = and_r(v785, v818);
																							v821 = bsl_r(v819, add_r(v722, splat(1u32 as u32)), v722);
																							v822 = add_r(v743, splat(28u32 as u32));
																							v824 = add64(splat64(v179 as u64), cat_w(v822, R([vdupq_n_u32(0); 1])));
																							v825 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v785, v822), 1);
																							v827 = cgt_r(v825, v723);
																							v828 = and_r(v785, v827);
																							v829 = ld_u32(base_on(&v828, 0u64.wrapping_add((v179 as u64))), ix_on(v828, v822), 1);
																							v830 = bsl_r(v828, v829, v723);
																							v831 = v816;
																							v832 = and_r(v785, v831);
																							v833 = bic_r(v785, v831);
																							v834 = any(&v832);
																							if v834 {
																								v867 = bsl_r(v832, add_r(v724, splat(1u32 as u32)), v724);
																								v869 = add_r(splat(v188 as u32), mul_r(splat(4u32 as u32), v724));
																								{ let i = words1(v869); stj_u32(v832, v738, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v875 = v867;
																								break 'b141;
																							} else {
																								v875 = v724;
																								break 'b141;
																							}
																						}
																						'b146: {
																							v876 = any(&v833);
																							if v876 {
																								'b147: {
																									v879 = ceq_r(v774, splat(1u32 as u32));
																									v880 = and_r(v833, v879);
																									v881 = bic_r(v833, v879);
																									v882 = any(&v880);
																									if v882 {
																										v891 = bsl_r(v880, add_r(v725, splat(1u32 as u32)), v725);
																										v893 = add_r(v610, mul_r(splat(4u32 as u32), v725));
																										{ let i = words1(v893); stj_u32(v880, v738, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v899 = v891;
																										break 'b147;
																									} else {
																										v899 = v725;
																										break 'b147;
																									}
																								}
																								v900 = any(&v881);
																								if v900 {
																									'b160: {
																										v902 = ceq_r(v774, splat(2u32 as u32));
																										v903 = v902;
																										v904 = and_r(v881, v903);
																										v905 = any(&v904);
																										if v905 {
																											'b165: {
																												v908 = add_r(v748, splat(4u32 as u32));
																												v911 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v904, v908), 1);
																												v912 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v904, v788), 1);
																												v913 = ceq_r(v911, v912);
																												v914 = v913;
																												v915 = bic_r(v904, v914);
																												v916 = any(&v915);
																												if v916 {
																													v925 = (words1(v180)[first(&v915)] as u32);
																													v926 = (words1(v911)[first(&v915)] as u32);
																													v927 = (words1(v912)[first(&v915)] as u32);
																													v928 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v915, v179, v925, v186, v926, v927);
																													v929 = bsl_r(v915, splat(if v928 { u32::MAX } else { 0 }), v913);
																													v932 = v929;
																													break 'b165;
																												} else {
																													v932 = v913;
																													break 'b165;
																												}
																											}
																											v933 = bsl_r(v904, v932, v902);
																											v919 = v933;
																											break 'b160;
																										} else {
																											v919 = v902;
																											break 'b160;
																										}
																									}
																									'b169: {
																										v920 = v919;
																										v921 = and_r(v881, v920);
																										v922 = bic_r(v881, v920);
																										v923 = any(&v921);
																										if v923 {
																											v936 = bsl_r(v921, add_r(v726, splat(1u32 as u32)), v726);
																											v938 = add_r(v612, mul_r(splat(4u32 as u32), v726));
																											{ let i = words1(v938); stj_u32(v921, v738, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v944 = v936;
																											break 'b169;
																										} else {
																											v944 = v726;
																											break 'b169;
																										}
																									}
																									v945 = any(&v922);
																									if v945 {
																										'b176: {
																											v947 = and_r(v922, v903);
																											v948 = bic_r(v922, v903);
																											v949 = any(&v947);
																											if v949 {
																												v953 = bsl_r(v947, add_r(v727, splat(1u32 as u32)), v727);
																												v955 = add_r(v612, mul_r(splat(4u32 as u32), v727));
																												{ let i = words1(v955); stj_u32(v947, v738, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v961 = v953;
																												break 'b176;
																											} else {
																												v961 = v727;
																												break 'b176;
																											}
																										}
																										v962 = any(&v948);
																										if v962 {
																											v965 = bsl_r(v948, add_r(v728, splat(1u32 as u32)), v728);
																											v967 = add_r(v614, mul_r(splat(4u32 as u32), v728));
																											{ let i = words1(v967); stj_u32(v948, v738, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v885, v886, v887, v888) = (v899, v944, v961, v965);
																											break 'b146;
																										} else {
																											(v885, v886, v887, v888) = (v899, v944, v961, v728);
																											break 'b146;
																										}
																									} else {
																										(v885, v886, v887, v888) = (v899, v944, v727, v728);
																										break 'b146;
																									}
																								} else {
																									(v885, v886, v887, v888) = (v899, v726, v727, v728);
																									break 'b146;
																								}
																							} else {
																								(v885, v886, v887, v888) = (v725, v726, v727, v728);
																								break 'b146;
																							}
																						}
																						(v973, v974, v975, v976) = (v785, splat(0u32 as u32), v748, v729);
																						'l148: loop {
																							'b157: {
																								v977 = any(&v973);
																								if v977 {
																									v983 = clt_r(v974, v747);
																									v984 = and_r(v973, v983);
																									v985 = any(&v984);
																									if v985 {
																										'b168: {
																											v990 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v984, v975), 1);
																											v991 = add_r(v975, splat(4u32 as u32));
																											v994 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v984, v991), 1);
																											v995 = add_r(v975, splat(8u32 as u32));
																											v998 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v984, v995), 1);
																											v999 = add_r(v975, splat(12u32 as u32));
																											v1002 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v984, v999), 1);
																											v1003 = add_r(v975, splat(28u32 as u32));
																											v1006 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v984, v1003), 1);
																											v1007 = cne_r(v990, splat(5u32 as u32));
																											v1009 = and_r(v1007, cne_r(v990, splat(7u32 as u32)));
																											v1012 = and_r(v1009, ceq_r(and_r(v1002, splat(255u32 as u32)), splat(255u32 as u32)));
																											v1014 = and_r(v1012, cne_r(v1006, splat(0u32 as u32)));
																											v1015 = v1014;
																											v1016 = and_r(v984, v1015);
																											v1017 = any(&v1016);
																											if v1017 {
																												v1021 = orr_r(v998, R(core::array::from_fn(|r| vshlq_u32(v1006.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v1022 = (words1(v994)[first(&v1016)] as u32);
																												v1023 = (words1(v1021)[first(&v1016)] as u32);
																												v1024 = ic54616cb27ebf801(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1016, v179, v182, v184, v1022, v1023);
																												v1025 = bsl_r(v1016, splat(if v1024 { u32::MAX } else { 0 }), v1014);
																												v1028 = v1025;
																												break 'b168;
																											} else {
																												v1028 = v1014;
																												break 'b168;
																											}
																										}
																										v1029 = v1028;
																										v1030 = and_r(v984, v1029);
																										v1032 = bsl_r(v1030, add_r(v976, splat(1u32 as u32)), v976);
																										v1037 = bsl_r(v984, add_r(v975, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v998)))), v975);
																										v1038 = bic_r(v984, v155);
																										v1039 = any(&v1038);
																										if v1039 {
																											v1042 = bsl_r(v1038, add_r(v974, splat(1u32 as u32)), v974);
																											(v973, v974, v975, v976) = (v1038, v1042, v1037, v1032);
																											continue 'l148;
																										} else {
																											(v979, v980) = (v1037, v1032);
																											break 'b157;
																										}
																									} else {
																										(v979, v980) = (v975, v976);
																										break 'b157;
																									}
																								} else {
																									(v979, v980) = (v975, v976);
																									break 'b157;
																								}
																							}
																							if v702 {
																								v1045 = add_r(v979, splat(12u32 as u32));
																								v1047 = add64(splat64(v179 as u64), cat_w(v1045, R([vdupq_n_u32(0); 1])));
																								v1048 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v785, v1045), 1);
																								{ let i = words1(v1045); stj_u32(v785, orr_r(v1048, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v794, v795, v796, v797, v798, v799, v800, v801) = (v821, v830, v875, v885, v886, v887, v888, v980);
																								break 'b129;
																							} else {
																								(v794, v795, v796, v797, v798, v799, v800, v801) = (v821, v830, v875, v885, v886, v887, v888, v980);
																								break 'b129;
																							}
																						}
																					}
																				} else {
																					(v794, v795, v796, v797, v798, v799, v800, v801) = (v722, v723, v724, v725, v726, v727, v728, v729);
																					break 'b129;
																				}
																			}
																			v802 = bic_r(v734, v155);
																			v803 = any(&v802);
																			if v803 {
																				v1054 = bsl_r(v802, add_r(v719, splat(1u32 as u32)), v719);
																				(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729) = (v802, v1054, v774, v773, v794, v795, v796, v797, v798, v799, v800, v801);
																				continue 'l107;
																			} else {
																				(v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v774, v773, v794, v795, v796, v797, v798, v799, v800, v801);
																				break 'b108;
																			}
																		} else {
																			(v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v720, v721, v722, v723, v724, v725, v726, v727, v728, v729);
																			break 'b108;
																		}
																	} else {
																		(v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v720, v721, v722, v723, v724, v725, v726, v727, v728, v729);
																		break 'b108;
																	}
																}
															} else {
																(v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v623, v624, v625, v626, v627, v628, v629, v630, v631, v632);
																break 'b108;
															}
														}
														v715 = bic_r(v645, v155);
														v716 = any(&v715);
														if v716 {
															v1058 = bsl_r(v715, add_r(v618, splat(1u32 as u32)), v618);
															(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v715, v1058, v692, v693, v694, v695, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714);
															continue 'l77;
														} else {
															(v635, v636, v637, v638, v639, v640, v641) = (v714, v692, v708, v707, v693, v694, v695);
															break 'b88;
														}
													} else {
														(v635, v636, v637, v638, v639, v640, v641) = (v632, v619, v626, v625, v620, v621, v622);
														break 'b88;
													}
												} else {
													(v635, v636, v637, v638, v639, v640, v641) = (v632, v619, v626, v625, v620, v621, v622);
													break 'b88;
												}
											}
											if v157 {
												'b103: {
													(((v179.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v635)[last(&v156)] as u32));
													(((v179.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v636)[last(&v156)] as u32));
													(((v179.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v637)[last(&v156)] as u32));
													(((v179.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v428)[last(&v156)] as u32));
													(((v187 as u64)) as *mut u32).write_unaligned(v188);
													(((v179.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v429)[last(&v156)] as u32));
													(((v179.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v610)[last(&v156)] as u32));
													(((v179.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v430)[last(&v156)] as u32));
													(((v179.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v612)[last(&v156)] as u32));
													(((v179.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v432)[last(&v156)] as u32));
													(((v179.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v614)[last(&v156)] as u32));
													(((v179.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v638)[last(&v156)] as u32));
													(((v179.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v431)[last(&v156)] as u32));
													v1087 = cne_r(v639, splat(0u32 as u32));
													v1088 = and_r(v156, v1087);
													v1089 = any(&v1088);
													if v1089 {
														(((v179.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v639)[last(&v1088)] as u32));
														(((v179.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v640)[last(&v1088)] as i32));
														(((v179.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v641)[last(&v1088)] as u32));
														break 'b103;
													} else {
														break 'b103;
													}
												}
												v1100 = v118.wrapping_add(408u64);
												v1102 = (((v179.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1100 as u64)) as *mut u32).write_unaligned(v1102.wrapping_sub(320u32));
												v1106 = cne_r(v636, splat(0u32 as u32));
												v1107 = and_r(v156, v1106);
												v1108 = any(&v1107);
												if v1108 {
													v1110 = v118.wrapping_add(360u64);
													(((v1110 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v639))[last(&v1107)] as u32));
													return ;
												} else {
													return ;
												}
											} else {
												return ;
											}
										}
									} else {
										return ;
									}
								}
							}
						}
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

