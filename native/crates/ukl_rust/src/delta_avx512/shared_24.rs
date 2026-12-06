//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67f3b9eabd489d69(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v119: R<1>;
	let mut v147: u64;
	let mut v149: u64;
	let mut v151: u32;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u64;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: bool;
	let mut v187: bool;
	let mut v184: u32;
	let mut v185: bool;
	let mut v190: u64;
	let mut v192: u64;
	let mut v197: u32;
	let mut v198: bool;
	let mut v205: bool;
	let mut v202: u32;
	let mut v203: bool;
	let mut v208: u64;
	let mut v210: u64;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(93184);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 15] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			'b16: {
				v122 = (cx.fp as u64).wrapping_add(20992);
				v123 = (cx.fp as u64).wrapping_add(27648);
				if948a0a311911c3c(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v53, v67, v70, true);
				v125 = (cx.fp as u64).wrapping_add(95744);
				core::ptr::copy((v125 as u64) as *const u8, (v123 as u64) as *mut u8, 208);
				core::ptr::copy((v123 as u64) as *const u8, (v122 as u64) as *mut u8, 208);
				v129 = (((v123.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v130 = (cx.fp as u64).wrapping_add(34304);
				v131 = v67.wrapping_add(4u64);
				v132 = (((v131 as u64)) as *const u32).read_unaligned();
				v133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v53, v132);
				v134 = (cx.fp as u64).wrapping_add(36352);
				idef47040e179673a(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v133, v129);
				v136 = (cx.fp as u64).wrapping_add(79360);
				core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
				core::ptr::copy((v134 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
				v139 = (((v131 as u64)) as *const u32).read_unaligned();
				v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v53, v139);
				i0e7ff41cbc46260a(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v130, a30, a31, a27);
				v142 = cne_r(a30, splat(0u32 as u32));
				v143 = v142;
				v144 = bic_r(v7, v143);
				v145 = any(&v144);
				if v145 {
					v147 = (cx.fp as u64).wrapping_add(76288);
					core::ptr::copy((v130 as u64) as *const u8, (v147 as u64) as *mut u8, 64);
					v149 = (((v147 as u64)) as *const u64).read_unaligned();
					v151 = (((v149.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v153 = bsl_r(v144, splat(if ((v151 != 0u32)) { u32::MAX } else { 0 }), v142);
					v156 = v153;
					break 'b16;
				} else {
					v156 = v142;
					break 'b16;
				}
			}
			v157 = v156;
			v158 = and_r(v7, v157);
			v159 = bic_r(v7, v158);
			v160 = any(&v159);
			if v160 {
				'b21: {
					v162 = (cx.fp as u64).wrapping_add(38656);
					v164 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v53, v164);
					v166 = (cx.fp as u64).wrapping_add(76288);
					core::ptr::copy((v130 as u64) as *const u8, (v166 as u64) as *mut u8, 64);
					v168 = (((v166 as u64)) as *const u64).read_unaligned();
					v170 = (((v168.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v171 = (cx.fp as u64).wrapping_add(41984);
					i474718e2fca84754(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v165, v122, v170);
					v173 = (cx.fp as u64).wrapping_add(101888);
					core::ptr::copy((v173 as u64) as *const u8, (v171 as u64) as *mut u8, 104);
					core::ptr::copy((v171 as u64) as *const u8, (v162 as u64) as *mut u8, 104);
					i391917ac404c9fcf(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v122, v130, v140, v162, 3u32, v78);
					v177 = v78.wrapping_add(360u64);
					v178 = (((v177 as u64)) as *const u32).read_unaligned();
					v179 = (v178 != 0u32);
					if v179 {
						v187 = v179;
						break 'b21;
					} else {
						v184 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v185 = (v184 != 0u32);
						v187 = v185;
						break 'b21;
					}
				}
				'b24: {
					if ((!v187)) {
						v190 = (cx.fp as u64).wrapping_add(45312);
						i340b8e2a052f9db4(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v122, v140);
						v192 = (cx.fp as u64).wrapping_add(113152);
						core::ptr::copy((v192 as u64) as *const u8, (v190 as u64) as *mut u8, 472);
						icca04fb8b2a79b2f(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v140, v190, v78);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v197 = (((v177 as u64)) as *const u32).read_unaligned();
					v198 = (v197 != 0u32);
					if v198 {
						v205 = v198;
						break 'b27;
					} else {
						v202 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v203 = (v202 != 0u32);
						v205 = v203;
						break 'b27;
					}
				}
				if ((!v205)) {
					v208 = (cx.fp as u64).wrapping_add(60416);
					i340b8e2a052f9db4(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v122, v140);
					v210 = (cx.fp as u64).wrapping_add(113152);
					core::ptr::copy((v210 as u64) as *const u8, (v208 as u64) as *mut u8, 472);
					ic7565cc5913e43cd(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v122, v140, v208, v78);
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

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67f6b3b07ec09f4e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v53: u32;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v68: R<1>;
	let mut v69: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v87: u32;
	let mut v80: bool;
	let mut v83: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v43 = (v37.wrapping_add(v40.wrapping_mul((8i64 as i32))) as u32);
	v45 = (a2.wrapping_shr(32u64 as u32) as u32);
	v47 = (((a2 as u32)) & v33);
	(v49, v50, v51) = (v47, v10, v8);
	'l1: loop {
		'b4: {
			v53 = v43.wrapping_add(8u32.wrapping_mul(v49));
			v56 = (((v18.wrapping_add(((v53 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v56 == 0u32)) {
				v59 = orr_r(v51, v3);
				(v68, v69) = (v59, 4294967295u32);
				break 'b4;
			} else {
				v61 = v56.wrapping_sub(1u32);
				v65 = (((v18.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v65 == v45)) {
					if ((v61 >= v24)) {
						if ((v61 < v29)) {
							v80 = i878d5461b79c4fa4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v61.wrapping_sub(v24), a1);
							if v80 {
								v83 = orr_r(v51, v3);
								(v68, v69) = (v83, v61);
								break 'b4;
							} else {
								(v68, v69) = (v51, v50);
								break 'b4;
							}
						} else {
							(v68, v69) = (v51, v50);
							break 'b4;
						}
					} else {
						(v68, v69) = (v51, v50);
						break 'b4;
					}
				} else {
					(v68, v69) = (v51, v50);
					break 'b4;
				}
			}
		}
		v70 = bic_r(v3, v68);
		v71 = any(&v70);
		if v71 {
			v87 = (v49.wrapping_add(1u32) & v33);
			if v71 {
				(v49, v50, v51) = (v87, v69, v68);
				continue 'l1;
			} else {
				return v69;
			}
		} else {
			return v69;
		}
	}
}

/// `merge_pscan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6801baf8145cb2e7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = if606c15054919a0d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `cache_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i680ee7875a66a1a3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v45: u32;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v50: bool;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v61: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = 4294967295u32;
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i9a88bce65e9e1bb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = (v32 & v33);
			(v38, v39, v40) = (v34, v7, v6);
			'l7: loop {
				'b10: {
					v45 = (((a0.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v38)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v45 == 0u32)) {
						v48 = orr_r(v40, v1);
						(v52, v53) = (v48, 4294967295u32);
						break 'b10;
					} else {
						v50 = ic3da18a88b423117(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v45, a1, a2, a3);
						if v50 {
							v57 = orr_r(v40, v1);
							(v52, v53) = (v57, v45);
							break 'b10;
						} else {
							(v52, v53) = (v40, v39);
							break 'b10;
						}
					}
				}
				v54 = bic_r(v1, v52);
				v55 = any(&v54);
				if v55 {
					v61 = (v38.wrapping_add(1u32) & v33);
					if v55 {
						(v38, v39, v40) = (v61, v53, v52);
						continue 'l7;
					} else {
						v36 = v53;
						break 'b6;
					}
				} else {
					v36 = v53;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `blob_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i684d96b8cb08e45f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: i64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v41: R<1>;
	let mut v56: bool;
	let mut v68: bool;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: u64;
	let mut v149: u64;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v96: u32;
	let mut v136: R<1>;
	v3 = k;
	v139 = fla((cx.fp as u64).wrapping_add(0), 4);
	v140 = (cx.fp as u64).wrapping_add(0);
	v141 = a2.wrapping_sub(v140);
	v142 = add64(v139, splat64(v141 as u64));
	v143 = fla((cx.fp as u64).wrapping_add(0), 4);
	v144 = (cx.fp as u64).wrapping_add(0);
	v145 = a3.wrapping_sub(v144);
	v146 = add64(v143, splat64(v145 as u64));
	v10 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	v18 = 0i64;
	v19 = fla((cx.fp as u64).wrapping_add(6400), 352);
	v21 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v141 as u64)).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v141 as u64)).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v22 = fla((cx.fp as u64).wrapping_add(17664), 352);
	i3419dcd39742362e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, a1, 0u32, v21);
	v24 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v3, 352);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v3, 352);
	v27 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v19);
	(v29, v30, v31, v32, v33, v34, v35, v36) = (v3, v27, splat64(v18 as u64), v10, splat64(v18 as u64), splat64(v18 as u64), splat64(v18 as u64), splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v37 = any(&v29);
			if v37 {
				v45 = cne_r(v30, splat(4294967295u32 as u32));
				v46 = and_r(v29, v45);
				v47 = any(&v46);
				if v47 {
					(v52, v53, v54, v55) = (v46, 1u32, splat(if true { u32::MAX } else { 0 }), v31);
					'l7: loop {
						'b12: {
							v56 = any(&v52);
							if v56 {
								'b13: {
									v68 = (v53 < 4u32);
									if v68 {
										v71 = bsl_r(v52, v54, splat(if v68 { u32::MAX } else { 0 }));
										v74 = v71;
										break 'b13;
									} else {
										v74 = splat(if v68 { u32::MAX } else { 0 });
										break 'b13;
									}
								}
								v75 = v74;
								v76 = and_r(v52, v75);
								v77 = any(&v76);
								if v77 {
									v79 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, splat64(a0 as u64), a1, v30);
									v80 = fla((cx.fp as u64).wrapping_add(36608), 80);
									i14696d64ed205058(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, v79);
									v82 = fla((cx.fp as u64).wrapping_add(48640), 80);
									cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v76, 80);
									v84 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v80, v30, splat(v53 as u32));
									v85 = bsl_w(v76, v84, v55);
									v87 = ((v53 as u64)).wrapping_mul(8u64);
									v149 = v87.wrapping_shl(5u64 as u32);
									v89 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v141 as u64)).wrapping_add((v149 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v141 as u64)).wrapping_add((v149 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									v91 = bsl_r(v76, eq64(v85, v89), v54);
									v92 = bic_r(v76, v32);
									v93 = any(&v92);
									if v93 {
										v96 = v53.wrapping_add(1u32);
										(v52, v53, v54, v55) = (v92, v96, v91, v85);
										continue 'l7;
									} else {
										(v58, v59) = (v91, v85);
										break 'b12;
									}
								} else {
									(v58, v59) = (v54, v55);
									break 'b12;
								}
							} else {
								(v58, v59) = (v54, v55);
								break 'b12;
							}
						}
						'b18: {
							v60 = bic_r(v46, v32);
							v62 = ceq_r(v58, R([vdupq_n_u32(0); 1]));
							v63 = and_r(v60, v62);
							v64 = bic_r(v60, v63);
							v65 = bic_r(v64, v32);
							v66 = any(&v65);
							if v66 {
								v99 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, splat64(a0 as u64), a1, v30);
								v100 = fla((cx.fp as u64).wrapping_add(36608), 80);
								i14696d64ed205058(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v99);
								v102 = fla((cx.fp as u64).wrapping_add(48640), 80);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v104 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(4u32 as u32));
								v105 = bsl_w(v65, v104, v33);
								{ let v = (lo::<1, 2>(v105)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v145 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v65, v, o); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v145 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v108 = add64(v146, splat64(128u64 as u64));
								v109 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, splat64(a0 as u64), a1, v30);
								i14696d64ed205058(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v109);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v112 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(5u32 as u32));
								v113 = bsl_w(v65, v112, v34);
								{ let v = (lo::<1, 2>(v113)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v145 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v65, v, o); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v145 as u64)).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v116 = add64(v146, splat64(256u64 as u64));
								v117 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, splat64(a0 as u64), a1, v30);
								i14696d64ed205058(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v117);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v120 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(6u32 as u32));
								v121 = bsl_w(v65, v120, v35);
								{ let v = (lo::<1, 2>(v121)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v145 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v65, v, o); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v145 as u64)).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v124 = bsl_r(v65, splat(if true { u32::MAX } else { 0 }), v36);
								v125 = orr_r(v32, v65);
								(v128, v129, v130, v131, v132) = (v125, v105, v113, v121, v124);
								break 'b18;
							} else {
								(v128, v129, v130, v131, v132) = (v32, v33, v34, v35, v36);
								break 'b18;
							}
						}
						v133 = bic_r(v46, v128);
						v134 = any(&v133);
						if v134 {
							v136 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v133, v19);
							(v29, v30, v31, v32, v33, v34, v35, v36) = (v133, v136, v59, v128, v129, v130, v131, v132);
							continue 'l1;
						} else {
							(v39, v40) = (v128, v132);
							break 'b6;
						}
					}
				} else {
					(v39, v40) = (v32, v36);
					break 'b6;
				}
			} else {
				(v39, v40) = (v32, v36);
				break 'b6;
			}
		}
		v41 = bic_r(v3, v39);
		return bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v40);
	}
}

/// `semi_change_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i684df49091659637(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	ief473b69c136f34f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68572c2ea895dade(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v11, v12, v13, v14, v15, v16, v17, v18) = (v0, a1, splat(v4 as u32), splat(v4 as u32), splat(v4 as u32), splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v11);
			if v19 {
				v25 = cne_r(v12, splat(4294967295u32 as u32));
				v26 = and_r(v11, v25);
				v27 = any(&v26);
				if v27 {
					v30 = fla((cx.fp as u64).wrapping_add(8960), 80);
					i041c58e0c8e8c4e3(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v26, splat64(a0 as u64), v12);
					v32 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v26, 80);
					v35 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v37 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v39 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v40 = bsl_r(v26, v35, v13);
					v41 = bsl_r(v26, v37, v14);
					v42 = bsl_r(v26, v39, v15);
					v44 = cge_r(a2, v40);
					v45 = and_r(v26, v44);
					v47 = clt_r(a2, v41);
					v48 = and_r(v45, v47);
					v49 = bic_r(v45, v47);
					v51 = bsl_r(v49, splat(4294967295u32 as u32), bsl_r(v48, v12, v16));
					v52 = bsl_r(v45, v51, v17);
					v53 = orr_r(v18, v45);
					v54 = bic_r(v26, v53);
					v55 = bsl_r(v54, v42, v12);
					(v11, v12, v13, v14, v15, v16, v17, v18) = (v54, v55, v40, v41, v42, v51, v52, v53);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v0, v18);
		return bsl_r(v21, splat(4294967295u32 as u32), v17);
	}
}

/// `ch_projects`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i685a4db45d455737(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v14: bool;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v23: u32;
	let mut v34: u32;
	let mut v27: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v38: u32;
	let mut v42: u32;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v53: u32;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v57: u32;
	let mut v62: R<1>;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v73: u32;
	let mut v76: u32;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: bool;
	let mut v172: u32;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v114: bool;
	let mut v164: u32;
	let mut v98: u32;
	let mut v108: bool;
	let mut v102: u32;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: u32;
	let mut v125: u32;
	let mut v126: bool;
	let mut v129: bool;
	let mut v160: bool;
	let mut v161: R<1>;
	let mut v134: u32;
	let mut v138: u32;
	let mut v139: bool;
	let mut v142: bool;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: u32;
	let mut v149: bool;
	let mut v153: bool;
	let mut v156: bool;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v18 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(48u32);
		v20 = (0u32 < v18);
		if v20 {
			(v22, v23) = (v19, 0u32);
			'l3: loop {
				v27 = (((a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v31 = v22.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))));
				v32 = any(&v3);
				if v32 {
					v42 = v23.wrapping_add(1u32);
					if v32 {
						if ((v42 < v18)) {
							(v22, v23) = (v31, v42);
							continue 'l3;
						} else {
							v34 = v31;
							break 'b4;
						}
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = v19;
			break 'b4;
		}
	}
	'b12: {
		v38 = (((a0.wrapping_add(((v34.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if v20 {
			(v50, v51, v52, v53) = (v19, v10, v14, 0u32);
			'l11: loop {
				'b18: {
					v57 = (((a0.wrapping_add(((v50.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v57)) {
						(v67, v68, v69) = (0u32, v51, v52);
						'l17: loop {
							'b23: {
								v73 = v50.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v67))));
								v76 = (((a0.wrapping_add(((v73 as u64))) as u64)) as *const u32).read_unaligned();
								if ((v76 != 1u32)) {
									(v90, v91) = (v68, v69);
									break 'b23;
								} else {
									'b30: {
										v96 = (0u32 < v38);
										if v96 {
											v114 = true;
											break 'b30;
										} else {
											v114 = v96;
											break 'b30;
										}
									}
									'b40: {
										if v114 {
											v98 = 0u32;
											'l39: loop {
												'b45: {
													v102 = v34.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v98))));
													v105 = (((a0.wrapping_add(((v102 as u64))) as u64)) as *const u32).read_unaligned();
													v106 = (v105 == 2u32);
													if v106 {
														v121 = (((a0.wrapping_add(((v102.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														v125 = (((a0.wrapping_add(((v73.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														v126 = (v121 == v125);
														v129 = v126;
														break 'b45;
													} else {
														v129 = v106;
														break 'b45;
													}
												}
												'b48: {
													if v129 {
														v134 = (((a0.wrapping_add(((v102.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v138 = (((a0.wrapping_add(((v73.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v139 = (v134 == v138);
														v142 = v139;
														break 'b48;
													} else {
														v142 = v129;
														break 'b48;
													}
												}
												v143 = bic_r(v3, v68);
												v144 = any(&v143);
												if v144 {
													v146 = v98.wrapping_add(1u32);
													if v144 {
														'b55: {
															v149 = (v146 < v38);
															if v149 {
																v153 = if any(&v143) { ((!v142)) } else { v149 };
																v156 = v153;
																break 'b55;
															} else {
																v156 = v149;
																break 'b55;
															}
														}
														if v156 {
															v98 = v146;
															continue 'l39;
														} else {
															v108 = v142;
															break 'b40;
														}
													} else {
														v108 = v142;
														break 'b40;
													}
												} else {
													v108 = v142;
													break 'b40;
												}
											}
										} else {
											v108 = false;
											break 'b40;
										}
									}
									v109 = bic_r(v3, v68);
									if ((!v108)) {
										v160 = if any(&v109) { true } else { v69 };
										v161 = orr_r(v68, v109);
										(v90, v91) = (v161, v160);
										break 'b23;
									} else {
										(v90, v91) = (v68, v69);
										break 'b23;
									}
								}
							}
							v92 = bic_r(v3, v90);
							v93 = any(&v92);
							if v93 {
								v164 = v67.wrapping_add(1u32);
								if v93 {
									if ((v164 < v57)) {
										(v67, v68, v69) = (v164, v90, v91);
										continue 'l17;
									} else {
										(v79, v80) = (v90, v91);
										break 'b18;
									}
								} else {
									(v79, v80) = (v90, v91);
									break 'b18;
								}
							} else {
								(v79, v80) = (v90, v91);
								break 'b18;
							}
						}
					} else {
						(v79, v80) = (v51, v52);
						break 'b18;
					}
				}
				v84 = v50.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v57))));
				v85 = bic_r(v3, v79);
				v86 = any(&v85);
				if v86 {
					v172 = v53.wrapping_add(1u32);
					if v86 {
						if ((v172 < v18)) {
							(v50, v51, v52, v53) = (v84, v79, v80, v172);
							continue 'l11;
						} else {
							(v60, v61) = (v79, v80);
							break 'b12;
						}
					} else {
						(v60, v61) = (v79, v80);
						break 'b12;
					}
				} else {
					(v60, v61) = (v79, v80);
					break 'b12;
				}
			}
		} else {
			(v60, v61) = (v10, v14);
			break 'b12;
		}
	}
	v62 = bic_r(v3, v60);
	return (if any(&v62) { false } else { v61 });
}

/// `k0_pass_place_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i685f64ff90bf10e1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v39: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v189: u64;
	let mut v114: R<1>;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v143: i64;
	let mut v148: u32;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: R<2>;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v168: R<2>;
	let mut v173: u32;
	let mut v174: u64;
	let mut v177: R<1>;
	let mut v181: u32;
	v9 = k;
	v39 = 0u32;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v9, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v9, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(16u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v9, v105);
			v107 = bic_r(v9, v106);
			v108 = any(&v107);
			if v108 {
				'b13: {
					v110 = fla((cx.fp as u64).wrapping_add(26624), 4);
					stj_u32(v107, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(26624)).wrapping_add(j as u64 * 4)) as *mut u8);
					v112 = fla((cx.fp as u64).wrapping_add(19968), 200);
					v113 = fla((cx.fp as u64).wrapping_add(26368), 4);
					v189 = (cx.fp as u64).wrapping_add(26368);
					v114 = i0993a93cfb67d77c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v107, v58, v72, v75, v98, v112, v189);
					v116 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v117 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v107, v58, v116);
					v118 = (cx.fp as u64).wrapping_add(33280);
					core::ptr::copy((v58 as u64) as *const u8, (v118 as u64) as *mut u8, 176);
					v120 = (((v75 as u64)) as *const u64).read_unaligned();
					v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v107, v118, ((v120 as u32)));
					v124 = (((v72.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v107, v58, v124);
					v127 = (((v122.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v128 = (v127 as u32);
					v129 = fla((cx.fp as u64).wrapping_add(28160), 136);
					zrob((cx.fp as u64).wrapping_add(28160), &v107, 136);
					zro(at((cx.fp as u64).wrapping_add(28160), iota(0), 136), &v107, 32);
					stj_u32(v107, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28160)).wrapping_add(j as u64 * 136)) as *mut u8);
					v133 = fla((cx.fp as u64).wrapping_add(28192), 136);
					zro(at((cx.fp as u64).wrapping_add(28192), iota(0), 136), &v107, 32);
					stj_u32(v107, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28192)).wrapping_add(j as u64 * 136)) as *mut u8);
					v136 = fla((cx.fp as u64).wrapping_add(28224), 136);
					zro(at((cx.fp as u64).wrapping_add(28224), iota(0), 136), &v107, 64);
					stj_u64(v107, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(28224)).wrapping_add(j as u64 * 136)) as *mut u8);
					v139 = fla((cx.fp as u64).wrapping_add(28288), 136);
					stj_u8(v107, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(28288)).wrapping_add(j as u64 * 136)) as *mut u8);
					v141 = fla((cx.fp as u64).wrapping_add(28292), 136);
					v143 = (((v75.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
					stj_u32(v107, splat(((v143 as i32)) as u32), |j| (((cx.fp as u64).wrapping_add(28292)).wrapping_add(j as u64 * 136)) as *mut u8);
					if v108 {
						(v148, v149) = (0u32, splat(v39 as u32));
						'l12: loop {
							v150 = add64(v129, splat64(32u64 as u64));
							v151 = (v148 as u64);
							v152 = v151.wrapping_mul(4u64);
							v153 = add64(v150, splat64(v152 as u64));
							v157 = bsl_r(v107, splat(400u32.wrapping_add(4u32.wrapping_mul(v128.wrapping_add(1u32))) as u32), v149);
							v161 = add_r(v157, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v98), splat(v148 as u32))));
							v164 = ld_u32((0u64.wrapping_add((v117 as u64))) as *const u8, ix_on(v107, v161), 1);
							stj_u32(v107, v164, |j| (((cx.fp as u64).wrapping_add(28160).wrapping_add(32u64).wrapping_add((v152 as u64))).wrapping_add(j as u64 * 136)) as *mut u8);
							v166 = add64(v129, splat64(64u64 as u64));
							v167 = v151.wrapping_mul(8u64);
							v168 = add64(v166, splat64(v167 as u64));
							v173 = (((v72.wrapping_add((((4u32.wrapping_add(v148) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v107, v58, v173);
							stj_u64(v107, splat64(v174 as u64), |j| (((cx.fp as u64).wrapping_add(28160).wrapping_add(64u64).wrapping_add((v167 as u64))).wrapping_add(j as u64 * 136)) as *mut u8);
							if v108 {
								v181 = v148.wrapping_add(1u32);
								if v108 {
									if ((v181 < 8u32)) {
										(v148, v149) = (v181, v157);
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
				v177 = ice4a78cd261ad409(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v107, v112, v129, v114, v110);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `phase_sketch`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i685fc574e9228934(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v30: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v46: i32;
	let mut v50: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v64: u32;
	let mut v67: u64;
	let mut v68: u32;
	let mut v62: bool;
	let mut v73: i64;
	let mut v76: i32;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v112: bool;
	let mut v113: bool;
	let mut v104: u64;
	let mut v106: u64;
	let mut v110: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u32;
	let mut v131: u32;
	let mut v135: R<1>;
	let mut v137: u32;
	let mut v140: i64;
	let mut v143: i32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v150: u32;
	'b5: {
		v6 = k;
		v26 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v30 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v33 = v30.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		if ((v26 != 4294967295u32)) {
			v36 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, a0, v26);
			v38 = (((v36.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v40 = ((v38 as u32)).wrapping_add(216u32);
			v41 = (!0u32);
			v43 = (((v40 & v41)) as i64);
			v46 = (((v36.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
			v50 = (v43.wrapping_add((((v46 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			v54 = (((v36.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v55 = 8u32.wrapping_mul(a3);
			if ((v54 > v55)) {
				v64 = v50.wrapping_add(v55);
				v67 = v36.wrapping_add(((v64.wrapping_add(4u32) as u64)));
				v68 = (((v67 as u64)) as *const u32).read_unaligned();
				if ((v68 > 0u32)) {
					v73 = (((v64 & v41)) as i64);
					v76 = (((v36.wrapping_add(((v64 as u64))) as u64)) as *const i32).read_unaligned();
					v80 = (v73.wrapping_add((((v76 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v81 = (((v67 as u64)) as *const u32).read_unaligned();
					v82 = v80.wrapping_add(v81);
					(v59, v60, v61) = (v80, v36, v82);
					break 'b5;
				} else {
					(v59, v60, v61) = (4294967295u32, v36, 0u32);
					break 'b5;
				}
			} else {
				(v59, v60, v61) = (4294967295u32, v36, 0u32);
				break 'b5;
			}
		} else {
			(v59, v60, v61) = (4294967295u32, 0u64, 0u32);
			break 'b5;
		}
	}
	'b10: {
		v62 = (v59 != 4294967295u32);
		if v62 {
			iabead357c8e216a4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v33, v60, v59, v61, a4, a5);
			break 'b10;
		} else {
			break 'b10;
		}
	}
	'b15: {
		v90 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v91 = (v90 as u32);
		v93 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v94 = (v93 as u32);
		v96 = ceq_r(a4, splat(0u32 as u32));
		v97 = and_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v97, v33);
			if v62 {
				'b20: {
					v112 = i3a89fe08b3da0fc9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v97, v33, v60, v59, v61, true);
					v113 = (!v112);
					if v113 {
						ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v97, v33);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				if v113 {
					ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v97, v33);
					break 'b15;
				} else {
					break 'b15;
				}
			} else {
				break 'b15;
			}
		} else {
			break 'b15;
		}
	}
	'b21: {
		v104 = (cx.fp as u64).wrapping_add(10240);
		i1d8e63b816456f30(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, a0, a1);
		v106 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v106 as u64) as *const u8, (v104 as u64) as *mut u8, 240);
		i73fb87bab34de2bf(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v33, v104, a3, a4, a5, a6);
		i32d64ad203c669d7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v33, a0, v26, a1, v94, a3, a4, a5, a6);
		v110 = i4e994b30964c178d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v33, 0u64, 0u32, a4, a5, a6);
		if v98 {
			v123 = a7.wrapping_add(0u64);
			v124 = (words1(v110)[first(&v97) & 15] as u32);
			v125 = i132ca224889ee1b1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v97, a8, 1u32, v124, 8u32);
			(((v123 as u64)) as *mut u32).write_unaligned(v125);
			break 'b21;
		} else {
			break 'b21;
		}
	}
	v131 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v131 == 4294967295u32)) {
		return ;
	} else {
		v135 = i4e994b30964c178d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v33, a1, v131, a4, a5, a6);
		if v98 {
			v137 = v91.wrapping_add(216u32);
			v140 = (((v137 & ((!0u32)))) as i64);
			v143 = (((a1.wrapping_add(((v137 as u64))) as u64)) as *const i32).read_unaligned();
			v147 = (v140.wrapping_add((((v143 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			v149 = v147.wrapping_add(8u32.wrapping_mul(a3));
			v150 = (words1(v110)[first(&v97) & 15] as u32);
			ifb0a6959cda1b3bd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v97, a1, v149, splat(v131 as u32), splat(v150 as u32), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68909e2ba69a8ecf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<1>;
	let mut v125: R<1>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v5, v97);
			v99 = bic_r(v5, v98);
			v100 = any(&v99);
			if v100 {
				v102 = (cx.fp as u64).wrapping_add(19968);
				v103 = (cx.fp as u64).wrapping_add(26624);
				if948a0a311911c3c(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v50, v64, v67, true);
				v105 = (cx.fp as u64).wrapping_add(57856);
				core::ptr::copy((v105 as u64) as *const u8, (v103 as u64) as *mut u8, 208);
				core::ptr::copy((v103 as u64) as *const u8, (v102 as u64) as *mut u8, 208);
				v109 = (((v103.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v110 = v64.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v50, v111);
				v113 = (cx.fp as u64).wrapping_add(35328);
				idef47040e179673a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v112, v109);
				v115 = (cx.fp as u64).wrapping_add(41472);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
				v118 = (((v113.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v120 = (((v113.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v121 = (((v110 as u64)) as *const u32).read_unaligned();
				v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v50, v121);
				v123 = ib17ebb73a7effd41(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v102, v109, v90);
				v125 = add_r(splat(v120 as u32), mul_r(splat(4u32 as u32), v123));
				stg_u32_o((0u64.wrapping_add((v118 as u64))) as *mut u8, v125, 1, v99, v90);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `reach`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68b3ddff28543154(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words1(bsl_r(v29, (lo::<1, 2>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `order_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68fc28e130a3b9a9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v117: u32;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v5, v97);
			v99 = bic_r(v5, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((cx.fp as u64).wrapping_add(24576), 144);
				ic38b902d6f53baaf(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v99, v50, v64, v67);
				v104 = fla((cx.fp as u64).wrapping_add(44544), 144);
				cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v99, 144);
				v107 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(116u64)) as *const u8, iota(0), 144);
				v109 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
				v111 = (((v64.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v112 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v99, v50, v111);
				v113 = v112.wrapping_add(352u64);
				(((v113 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v109, splat(384u32 as u32)), R([vdupq_n_u32(0); 1])))[last(&v99)] as u64));
				v117 = (((cx.fp as u64).wrapping_add(24576).wrapping_add(116u64).wrapping_add(first(&v99) as u64 * 144)) as *const u32).read_unaligned();
				ie74f866316a18164(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v99, v112, v117);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6920af7e99f88e69(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v27: R<1>;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v57: u32;
	let mut v53: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27) = (v23, v16, v7);
	'l1: loop {
		'b4: {
			v29 = a1.wrapping_add(8u32.wrapping_mul(v25));
			v31 = a0.wrapping_add(((v29 as u64)));
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			v35 = a0.wrapping_add(((v29.wrapping_add(4u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v32 == 0u32)) {
				(((v31 as u64)) as *mut u32).write_unaligned(a3);
				(((v35 as u64)) as *mut u32).write_unaligned(a4);
				v41 = orr_r(v27, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v27, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v27, v26);
						break 'b4;
					}
				} else {
					(v45, v46) = (v27, v26);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v57 = (v25.wrapping_add(1u32) & v22);
			if v48 {
				(v25, v26, v27) = (v57, v46, v45);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `ukl_tg_min`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69859da3acc702da(cx: Cx, k: R<1>, a0: u32, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v24: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v40: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v41: u32;
	let mut v64: R<1>;
	'b3: {
		v0 = k;
		v6 = 0u32;
		v11 = and_r(a1, splat(15));
		v12 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-4))));
		v13 = a2.checked_div(16u32).unwrap_or(0);
		if ((v13 <= 1u32)) {
			v16 = { let v = words1(splat(a0 as u32)); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v24 = v16;
			break 'b3;
		} else {
			'b6: {
				v18 = { let v = words1(splat(a0 as u32)); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v20 = ceq_r(v11, splat(0u32 as u32));
				v21 = and_r(v0, v20);
				v22 = any(&v21);
				if v22 {
					stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v12, 4, v21, splat(v18 as u32));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v34, v35, v36, v37) = (v0, v11, splat(4294967295u32 as u32), splat(v6 as u32));
			'l7: loop {
				'b12: {
					v38 = any(&v34);
					if v38 {
						v45 = clt_r(v35, splat(v13 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							v52 = add64(splat64(a3 as u64), mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v53 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v46, v35), 4);
							v55 = clt_r(v53, v36);
							v56 = and_r(v46, v55);
							v57 = bic_r(v46, v55);
							v58 = ld_u32(base_on(&v56, 0u64.wrapping_add((a3 as u64))), ix_on(v56, v35), 4);
							v60 = bsl_r(v57, v36, bsl_r(v56, v58, v37));
							v61 = bsl_r(v46, v60, v36);
							if v47 {
								v64 = add_r(v35, splat(16u32 as u32));
								(v34, v35, v36, v37) = (v46, v64, v61, v60);
								continue 'l7;
							} else {
								v40 = v61;
								break 'b12;
							}
						} else {
							v40 = v36;
							break 'b12;
						}
					} else {
						v40 = v36;
						break 'b12;
					}
				}
				v41 = { let v = words1(v40); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v24 = v41;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `merge_rowsout`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69966c8e4a806725(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	id1df12f9d461af79(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `replace_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69c87067d7e094b9(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i7e2b23d287155a0a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69ff3a3204be0dbc(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v25: R<2>;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: i64;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v5 = k;
		v10 = ibb6003859fa024e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = i86b469f70964bfc9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = ibb6003859fa024e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = i86b469f70964bfc9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v17, a1);
			v20 = i868f7d976e78902b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i868f7d976e78902b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `ix_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a2b56c66a275f1f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v23: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	v1 = k;
	v7 = 0u32;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, splat(a1 as u32));
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, splat(a1 as u32), v11);
	(v17, v18, v19, v20) = (v1, v10, splat(v7 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v26 = clt_r(v18, v15);
				v27 = and_r(v17, v26);
				v28 = any(&v27);
				if v28 {
					'b9: {
						v31 = cne_r(v18, a2);
						v32 = v31;
						v33 = and_r(v27, v32);
						v34 = any(&v33);
						if v34 {
							v37 = i9e593872b575f179(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v33, splat64(a0 as u64), v18, a2);
							v38 = bsl_r(v33, v37, v31);
							v41 = v38;
							break 'b9;
						} else {
							v41 = v31;
							break 'b9;
						}
					}
					v42 = v41;
					v43 = and_r(v27, v42);
					v44 = bic_r(v27, v42);
					v46 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, splat(1u32 as u32), v19));
					v48 = bsl_r(v27, add_r(v20, v46), v20);
					if v28 {
						v50 = add_r(v18, splat(1u32 as u32));
						(v17, v18, v19, v20) = (v27, v50, v46, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `consolidate_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a39720494c7a75a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v101 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v102 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v48, v101);
				ib1f9efbc795e6d07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v102, v65.wrapping_add(0u64), 1u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `probe_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6abeefd7e028391f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(6400), 352);
	v7 = (cx.fp as u64).wrapping_add(17664);
	i1c7ba2a076b852ad(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
	v9 = (cx.fp as u64).wrapping_add(57856);
	core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 352);
	cpy(at((cx.fp as u64).wrapping_add(6400), iota(0), 352), [(v7 as u64); 16], &v0, 352);
	v12 = fla((cx.fp as u64).wrapping_add(6700), 352);
	stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(6700)).wrapping_add(j as u64 * 352)) as *mut u8);
	v14 = fla((cx.fp as u64).wrapping_add(6680), 352);
	stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(6680)).wrapping_add(j as u64 * 352)) as *mut u8);
	v17 = fla((cx.fp as u64).wrapping_add(6664), 352);
	stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(6664)).wrapping_add(j as u64 * 352)) as *mut u8);
	v19 = fla((cx.fp as u64).wrapping_add(29184), 352);
	cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(6400), &v0, 352);
	return ;
}

/// `refs_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ac0db58c9cf1ba5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v101 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v102 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v48, v101);
				ib1f9efbc795e6d07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v102, v65.wrapping_add(0u64), 30u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `k0_is_statement`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ac9d49741392ade(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v6 = cne_r(a1, splat(0u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = add64(a0, splat64(8u64 as u64));
			v12 = lda_u64(v11, v8);
			v13 = add64(a0, splat64(32u64 as u64));
			v14 = lda_u64(v11, v8);
			v15 = i54c2c5b33c22646e(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v8, v12, v13, v14, a1);
			v17 = bsl_r(v8, ceq_r(v15, splat(0u32 as u32)), v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	'b6: {
		v21 = v20;
		v22 = and_r(v0, v21);
		v23 = any(&v22);
		if v23 {
			v25 = ib8f9764232536d7e(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v22, a0, a1);
			v26 = bsl_r(v22, v25, v20);
			v29 = v26;
			break 'b6;
		} else {
			v29 = v20;
			break 'b6;
		}
	}
	return v29;
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ad885be499daa40(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v18: R<1>;
	let mut v24: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v56: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v80: u64;
	let mut v81: u32;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u32;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v125: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v153: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v154: R<1>;
	let mut v205: bool;
	let mut v171: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v207: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v254: R<1>;
	'b5: {
		v4 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v24 = 0u32;
		v39 = (cx.fp as u64).wrapping_add(9984);
		v40 = (cx.fp as u64).wrapping_add(47360);
		core::ptr::copy((a0 as u64) as *const u8, (v40 as u64) as *mut u8, 176);
		v42 = v40.wrapping_add(200u64);
		core::ptr::copy((a6 as u64) as *const u8, (v42 as u64) as *mut u8, 48);
		v44 = (cx.fp as u64).wrapping_add(55296);
		v45 = v44.wrapping_add(0u64);
		v46 = v40.wrapping_add(0u64);
		core::ptr::copy((v46 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
		v48 = v44.wrapping_add(200u64);
		core::ptr::copy((v42 as u64) as *const u8, (v48 as u64) as *mut u8, 48);
		(((v44.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(a1);
		(((v44.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(a4);
		(((v44.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(a7);
		v56 = (cx.fp as u64).wrapping_add(17920);
		core::ptr::copy((v44 as u64) as *const u8, (v56 as u64) as *mut u8, 248);
		core::ptr::copy((v56 as u64) as *const u8, (v39 as u64) as *mut u8, 248);
		v61 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, a9), 1);
		v62 = ceq_r(v61, splat(6u32 as u32));
		v65 = orr_r(v62, ceq_r(v61, splat(8u32 as u32)));
		v66 = and_r(v4, v65);
		v67 = any(&v66);
		if v67 {
			if ((a11 != 0u64)) {
				i66b4b1640bd4f4e0(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v66, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v72, v73) = (v66, 1u32);
				break 'b5;
			} else {
				(v72, v73) = (v66, 1u32);
				break 'b5;
			}
		} else {
			(v72, v73) = (v18, v24);
			break 'b5;
		}
	}
	'b10: {
		v74 = bic_r(v4, v72);
		v75 = any(&v74);
		if v75 {
			'b11: {
				v80 = a7.wrapping_add(324u64);
				v81 = (((v80 as u64)) as *const u32).read_unaligned();
				v85 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v81 as u32), a8), splat(0u32 as u32))));
				v88 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v74, v85), 1);
				v89 = i6feec58eb5643995(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v74, a1, v88);
				v91 = cne_r(v89, splat(0u32 as u32));
				v92 = and_r(v74, v91);
				v93 = any(&v92);
				if v93 {
					v98 = i0217e8a8cce6b2e3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v92, v39, a8, a5, a9, a11, a12);
					v99 = bsl_r(v92, v98, splat(v73 as u32));
					v100 = orr_r(v72, v92);
					(v103, v104) = (v100, v99);
					break 'b11;
				} else {
					(v103, v104) = (v72, splat(v73 as u32));
					break 'b11;
				}
			}
			v105 = bic_r(v74, v103);
			v106 = any(&v105);
			if v106 {
				'b16: {
					v108 = (((v80 as u64)) as *const u32).read_unaligned();
					v112 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v108 as u32), a8), splat(1u32 as u32))));
					v115 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v105, v112), 1);
					v116 = fla((cx.fp as u64).wrapping_add(26112), 168);
					v117 = fla((cx.fp as u64).wrapping_add(31488), 168);
					ibc88ce956bdfa3f4(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, a0, a2, v115, a3);
					v119 = fla((cx.fp as u64).wrapping_add(51200), 168);
					cpyb((cx.fp as u64).wrapping_add(31488), (cx.fp as u64).wrapping_add(51200), &v105, 168);
					cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(31488), &v105, 168);
					v125 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v115), splat(0u32 as u32))));
					v128 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v105, v125), 1);
					v129 = v128;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v106 {
								'b30: {
									if ((a10 == 3u32)) {
										v188 = ib15c8ebaf0c37d94(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, a1, v116, v129, a7, a8, a9);
										v189 = lo::<1, 2>(v188);
										v191 = lo::<1, 2>(shr64(v188, (32u64 as u32) % 64));
										v192 = i5141ddb6ddc79fe3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, v116, v191, v189);
										(v201, v202, v203, v204) = (v105, v192, splat(if false { u32::MAX } else { 0 }), v18);
										'l29: loop {
											'b42: {
												v205 = any(&v201);
												if v205 {
													v210 = cne_r(v202, splat(4294967295u32 as u32));
													v211 = and_r(v201, v210);
													v212 = any(&v211);
													if v212 {
														v215 = i45d819abbd4d33c0(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v211, a1, v116, v129, a7, a8, a9, v202);
														v216 = v215;
														v217 = and_r(v211, v216);
														v218 = bsl_r(v217, splat(if true { u32::MAX } else { 0 }), v203);
														v219 = orr_r(v204, v217);
														v220 = bic_r(v211, v219);
														v221 = bic_r(v220, v103);
														v222 = any(&v221);
														if v222 {
															v225 = i3b3a42e8562c7743(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v221, v116, v191, v189, v202);
															(v201, v202, v203, v204) = (v221, v225, v218, v219);
															continue 'l29;
														} else {
															v207 = v218;
															break 'b42;
														}
													} else {
														v207 = v203;
														break 'b42;
													}
												} else {
													v207 = v203;
													break 'b42;
												}
											}
											if v106 {
												v228 = and_r(v207, splat(1));
												v229 = add_r(a9, splat(12u32 as u32));
												v232 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v105, v229), 1);
												v238 = cne_r(v228, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v232.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v239 = bic_r(v105, v238);
												v240 = bsl_r(v239, splat(0u32 as u32), splat(1u32 as u32));
												v199 = v240;
												break 'b30;
											} else {
												v199 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v194 = ie31bba29d5059d1c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, a1, v116, v129, a7, a8, a9);
										v195 = v194;
										v196 = bic_r(v105, v195);
										v197 = bsl_r(v196, splat(0u32 as u32), splat(1u32 as u32));
										v199 = v197;
										break 'b30;
									}
								}
								if v106 {
									'b52: {
										v243 = ceq_r(v199, splat(1u32 as u32));
										v246 = and_r(v243, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v247 = and_r(v105, v246);
										v248 = any(&v247);
										if v248 {
											i66b4b1640bd4f4e0(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v247, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v254 = bsl_r(v105, v199, v104);
									v96 = v254;
									break 'b10;
								} else {
									v96 = v104;
									break 'b10;
								}
							} else {
								v96 = v104;
								break 'b10;
							}
						}
					}
				}
				v133 = add_r(a9, splat(24u32 as u32));
				v136 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v105, v133), 1);
				v137 = ib15c8ebaf0c37d94(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, a1, v116, v129, a7, a8, a9);
				v138 = lo::<1, 2>(v137);
				v140 = lo::<1, 2>(shr64(v137, (32u64 as u32) % 64));
				v141 = i5141ddb6ddc79fe3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, v116, v140, v138);
				(v148, v149, v150) = (v105, v141, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v151 = any(&v148);
						if v151 {
							v157 = cne_r(v149, splat(4294967295u32 as u32));
							v158 = and_r(v148, v157);
							v159 = any(&v158);
							if v159 {
								'b39: {
									v162 = i45d819abbd4d33c0(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v158, a1, v116, v129, a7, a8, a9, v149);
									v163 = v162;
									v164 = and_r(v158, v163);
									v165 = any(&v164);
									if v165 {
										'b45: {
											if ((a11 != 0u64)) {
												ic4df3246ca783a69(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v164, a7, a8, a11, add_r(a12, v150), splat((1i64 as i32) as u32), v136, v149);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v180 = bsl_r(v164, add_r(v150, splat(1u32 as u32)), v150);
										v171 = v180;
										break 'b39;
									} else {
										v171 = v150;
										break 'b39;
									}
								}
								v172 = bic_r(v158, v103);
								v173 = any(&v172);
								if v173 {
									v182 = i3b3a42e8562c7743(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v172, v116, v140, v138, v149);
									(v148, v149, v150) = (v172, v182, v171);
									continue 'l19;
								} else {
									v153 = v171;
									break 'b28;
								}
							} else {
								v153 = v150;
								break 'b28;
							}
						} else {
							v153 = v150;
							break 'b28;
						}
					}
					v154 = bsl_r(v105, v153, v104);
					v96 = v154;
					break 'b10;
				}
			} else {
				v96 = v104;
				break 'b10;
			}
		} else {
			v96 = splat(v73 as u32);
			break 'b10;
		}
	}
	return v96;
}

/// `house_hash_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ae501292c3ac94a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i8f30984ca76c08c7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `consolidate_places_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6af076afe5ceed69(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i1f3c6565f1b2b187(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b3100d26ca4aab5(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v9: bool;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v23: R<1>;
	let mut v28: R<2>;
	let mut v26: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v9 = false;
		v10 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v16 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v17 = i185b68c7ec02a4e8(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		if ((!v17)) {
			v23 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b6: {
				if ((v16 == 4294967295u32)) {
					v28 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v26 = i94fe031a511e1e67(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a3, a4, v16);
					v28 = v26;
					break 'b6;
				}
			}
			(v30, v31, v32, v33, v34) = (v3, splat(a1 as u32), splat(v13 as u32), splat(if v9 { u32::MAX } else { 0 }), v10);
			'l7: loop {
				'b12: {
					v35 = any(&v30);
					if v35 {
						v41 = cne_r(v31, splat(a2 as u32));
						v42 = and_r(v30, v41);
						v43 = any(&v42);
						if v43 {
							v46 = fla((cx.fp as u64).wrapping_add(9472), 80);
							v47 = fla((cx.fp as u64).wrapping_add(12032), 80);
							i041c58e0c8e8c4e3(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v42, splat64(a0 as u64), v31);
							v49 = fla((cx.fp as u64).wrapping_add(24064), 80);
							cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v42, 80);
							cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v42, 80);
							v53 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v54 = bsl_r(v42, v53, v32);
							v55 = i5170a971a21a60ec(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v42, v46, splat64(a3 as u64), v28, splat(a4 as u32));
							v56 = v55;
							v57 = and_r(v42, v56);
							v58 = bsl_r(v57, splat(if false { u32::MAX } else { 0 }), v33);
							v59 = orr_r(v34, v57);
							v60 = bic_r(v42, v59);
							v61 = bsl_r(v60, v54, v31);
							(v30, v31, v32, v33, v34) = (v60, v61, v54, v58, v59);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v37 = bic_r(v3, v34);
				v38 = bsl_r(v37, splat(if true { u32::MAX } else { 0 }), v33);
				v23 = v38;
				break 'b3;
			}
		}
	}
	return v23;
}

