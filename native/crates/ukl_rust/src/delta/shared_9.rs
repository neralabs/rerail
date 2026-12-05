//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_open_inner`, called.
pub(super) unsafe fn i26e09e94412bcc98(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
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
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v129: u32;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v119: R<2>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v152: u32;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v163: R<4>;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: bool;
	let mut v188: bool;
	let mut v185: u32;
	let mut v186: bool;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v198: u32;
	let mut v199: bool;
	let mut v206: bool;
	let mut v203: u32;
	let mut v204: bool;
	let mut v209: R<4>;
	let mut v211: R<4>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(93184);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a5, a3, v59);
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
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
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
				i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v53, v67, v70, false);
				v125 = (cx.fp as u64).wrapping_add(95744);
				core::ptr::copy((v125 as u64) as *const u8, (v123 as u64) as *mut u8, 208);
				core::ptr::copy((v123 as u64) as *const u8, (v122 as u64) as *mut u8, 208);
				v129 = (((v123.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v130 = fla((cx.fp as u64).wrapping_add(34304), 64);
				v131 = v67.wrapping_add(4u64);
				v132 = (((v131 as u64)) as *const u32).read_unaligned();
				v133 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v53, v132);
				v134 = fla((cx.fp as u64).wrapping_add(36352), 64);
				i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v133, splat(v129 as u32));
				v136 = fla((cx.fp as u64).wrapping_add(79360), 64);
				cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(79360), &v7, 64);
				cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v7, 64);
				v139 = (((v131 as u64)) as *const u32).read_unaligned();
				v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v53, v139);
				ia32259ba2e223461(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v130, a30, a31, a27);
				v142 = cne_r(a30, splat(0u32 as u32));
				v143 = v142;
				v144 = bic_r(v7, v143);
				v145 = any(&v144);
				if v145 {
					v147 = fla((cx.fp as u64).wrapping_add(76288), 64);
					cpyb((cx.fp as u64).wrapping_add(76288), (cx.fp as u64).wrapping_add(34304), &v144, 64);
					v149 = ld_u64(((cx.fp as u64).wrapping_add(76288)) as *const u8, iota(0), 64);
					v150 = (((cx.fp as u64).wrapping_add(76288).wrapping_add(first(&v144) as u64 * 64)) as *const u64).read_unaligned();
					v152 = (((v150.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v154 = bsl_r(v144, splat(if ((v152 != 0u32)) { u32::MAX } else { 0 }), v142);
					v157 = v154;
					break 'b16;
				} else {
					v157 = v142;
					break 'b16;
				}
			}
			v158 = v157;
			v159 = and_r(v7, v158);
			v160 = bic_r(v7, v159);
			v161 = any(&v160);
			if v161 {
				'b21: {
					v163 = fla((cx.fp as u64).wrapping_add(38656), 104);
					v165 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v166 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v53, v165);
					v167 = fla((cx.fp as u64).wrapping_add(76288), 64);
					cpyb((cx.fp as u64).wrapping_add(76288), (cx.fp as u64).wrapping_add(34304), &v160, 64);
					v169 = ld_u64(((cx.fp as u64).wrapping_add(76288)) as *const u8, iota(0), 64);
					v171 = lda_u32(add64(v169, splat64(4u64 as u64)), v160);
					v172 = fla((cx.fp as u64).wrapping_add(41984), 104);
					i52731383dc0380b3(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v166, v122, v171);
					v174 = fla((cx.fp as u64).wrapping_add(101888), 104);
					cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(101888), &v160, 104);
					cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v160, 104);
					ibfbaf08eceeff136(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, splat64(v122 as u64), v130, v140, v163, 2u32, v78);
					v178 = v78.wrapping_add(360u64);
					v179 = (((v178 as u64)) as *const u32).read_unaligned();
					v180 = (v179 != 0u32);
					if v180 {
						v188 = v180;
						break 'b21;
					} else {
						v185 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v186 = (v185 != 0u32);
						v188 = v186;
						break 'b21;
					}
				}
				'b24: {
					if ((!v188)) {
						v191 = fla((cx.fp as u64).wrapping_add(45312), 472);
						i7e7927cd44631bb6(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v122, v140);
						v193 = fla((cx.fp as u64).wrapping_add(113152), 472);
						cpyb((cx.fp as u64).wrapping_add(45312), (cx.fp as u64).wrapping_add(113152), &v160, 472);
						i44ad788beb631258(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v140, v191, v78);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v198 = (((v178 as u64)) as *const u32).read_unaligned();
					v199 = (v198 != 0u32);
					if v199 {
						v206 = v199;
						break 'b27;
					} else {
						v203 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v204 = (v203 != 0u32);
						v206 = v204;
						break 'b27;
					}
				}
				if ((!v206)) {
					v209 = fla((cx.fp as u64).wrapping_add(60416), 472);
					i7e7927cd44631bb6(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v122, v140);
					v211 = fla((cx.fp as u64).wrapping_add(113152), 472);
					cpyb((cx.fp as u64).wrapping_add(60416), (cx.fp as u64).wrapping_add(113152), &v160, 472);
					i93ed80ac28aedb55(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, splat64(v122 as u64), v140, v209, v78);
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

/// `wv_xoutputs`, called.
pub(super) unsafe fn i26efd145be73d28b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v80: R<4>;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v172: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v105: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v148: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v5);
		v32 = lda_u32(add64(v29, cat_w(a2, R([vdupq_n_u32(0); 2]))), v5);
		v33 = ceq_r(v32, splat(1u32 as u32));
		v36 = orr_r(v33, ceq_r(v32, splat(2u32 as u32)));
		v37 = and_r(v5, v36);
		v38 = any(&v37);
		if v38 {
			v40 = i2587ad6c52644db2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v37, a0, a2, false, a3, a4);
			(v43, v44) = (v37, v40);
			break 'b3;
		} else {
			(v43, v44) = (v12, splat(v13 as u32));
			break 'b3;
		}
	}
	'b8: {
		v45 = bic_r(v5, v43);
		v46 = any(&v45);
		if v46 {
			'b9: {
				v49 = ceq_r(v32, splat(7u32 as u32));
				v50 = and_r(v45, v49);
				v51 = bic_r(v45, v49);
				v52 = any(&v50);
				if v52 {
					v57 = ic3ace8e29574afd9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v50, a0, a1, a2);
					v58 = v57;
					v59 = bic_r(v50, v58);
					v60 = bsl_r(v59, splat(0u32 as u32), splat(1u32 as u32));
					v63 = v60;
					break 'b9;
				} else {
					v63 = splat(v13 as u32);
					break 'b9;
				}
			}
			'b14: {
				v64 = any(&v51);
				if v64 {
					'b15: {
						v66 = ceq_r(v32, splat(4u32 as u32));
						v67 = v66;
						v68 = and_r(v51, v67);
						v69 = any(&v68);
						if v69 {
							v80 = lda_u64(v28, v68);
							v84 = lda_u32(add64(v80, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v68);
							v88 = bsl_r(v68, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v66);
							v91 = v88;
							break 'b15;
						} else {
							v91 = v66;
							break 'b15;
						}
					}
					'b23: {
						v92 = v91;
						v93 = and_r(v51, v92);
						v94 = bic_r(v51, v92);
						v95 = any(&v93);
						if v95 {
							'b24: {
								v97 = i7a2b23f3a417d758(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v93, a0, a2, 0u32);
								v98 = ceq_r(v97, R([vdupq_n_u32(0); 2]));
								v99 = v98;
								v100 = and_r(v93, v99);
								v101 = any(&v100);
								if v101 {
									v107 = i7a2b23f3a417d758(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v100, a0, a2, 1u32);
									v109 = bsl_r(v100, ceq_r(v107, R([vdupq_n_u32(0); 2])), v98);
									v112 = v109;
									break 'b24;
								} else {
									v112 = v98;
									break 'b24;
								}
							}
							v113 = v112;
							v114 = bic_r(v93, v113);
							v116 = bsl_r(v93, bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)), v63);
							v104 = v116;
							break 'b23;
						} else {
							v104 = v63;
							break 'b23;
						}
					}
					v105 = any(&v94);
					if v105 {
						'b29: {
							v120 = orr_r(ceq_r(v32, splat(3u32 as u32)), v66);
							v121 = and_r(v94, v120);
							v122 = bic_r(v94, v120);
							v123 = any(&v121);
							if v123 {
								v126 = i2587ad6c52644db2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v121, a0, a2, true, splat64(0u64 as u64), splat(0u32 as u32));
								v127 = cgt_r(v126, splat(0u32 as u32));
								v128 = lda_u64(v28, v121);
								v132 = lda_u32(add64(v128, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v121);
								v136 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
								v139 = cne_r(and_r(v127, splat(1)), v136);
								v140 = bic_r(v121, v139);
								v142 = bsl_r(v121, bsl_r(v140, splat(0u32 as u32), splat(1u32 as u32)), v104);
								v145 = v142;
								break 'b29;
							} else {
								v145 = v104;
								break 'b29;
							}
						}
						v146 = any(&v122);
						if v146 {
							v148 = lda_u64(v28, v122);
							v152 = lda_u32(add64(v148, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v122);
							v153 = and_r(v152, splat(255u32 as u32));
							v155 = i5ea004b88d21c0b5(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v122, a0, add_r(a2, splat(32u32 as u32)));
							v157 = i5ea004b88d21c0b5(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v122, a0, add_r(a2, splat(48u32 as u32)));
							v158 = i666126ce3a9f4857(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v122, v153, v155, v157);
							v159 = v158;
							v160 = bic_r(v122, v159);
							v162 = bsl_r(v122, bsl_r(v160, splat(0u32 as u32), splat(1u32 as u32)), v145);
							v72 = v162;
							break 'b14;
						} else {
							v72 = v145;
							break 'b14;
						}
					} else {
						v72 = v104;
						break 'b14;
					}
				} else {
					v72 = v63;
					break 'b14;
				}
			}
			'b20: {
				v73 = ceq_r(v72, splat(1u32 as u32));
				v76 = and_r(v73, ne64(a3, splat64(0u64 as u64)));
				v77 = and_r(v45, v76);
				v78 = any(&v77);
				if v78 {
					v166 = lda_u64(add64(a0, splat64(192u64 as u64)), v77);
					v168 = lda_u32(add64(a0, splat64(200u64 as u64)), v77);
					i7653ed4e58f93274(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v77, v166, v168, a3, a4, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
					break 'b20;
				} else {
					break 'b20;
				}
			}
			v172 = bsl_r(v45, v72, v44);
			v55 = v172;
			break 'b8;
		} else {
			v55 = v44;
			break 'b8;
		}
	}
	return v55;
}

/// `cache_index_room`, called.
pub(super) unsafe fn i275aaaae5514b05e(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `clif_tape_end_of`, called.
pub(super) unsafe fn i27a3046ee74f8e88(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i05bd9c4731abc54f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = icfaf35bd4319cd16(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `blob_find`, called.
pub(super) unsafe fn i27be14eb40c6aa2b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: i64;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v41: R<2>;
	let mut v56: bool;
	let mut v68: bool;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v96: u32;
	let mut v136: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v17 = false;
	v18 = 0i64;
	v19 = fla((cx.fp as u64).wrapping_add(6400), 352);
	v21 = lda_u64(add64(a2, splat64(0u64 as u64)), v3);
	v22 = fla((cx.fp as u64).wrapping_add(17664), 352);
	i8aae7c398d4a61f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, a1, 0u32, v21);
	v24 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v3, 352);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v3, 352);
	v27 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v19);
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
									v79 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, a1, v30);
									v80 = fla((cx.fp as u64).wrapping_add(36608), 80);
									ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, v79);
									v82 = fla((cx.fp as u64).wrapping_add(48640), 80);
									cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v76, 80);
									v84 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v80, v30, splat(v53 as u32));
									v85 = bsl_w(v76, v84, v55);
									v89 = lda_u64(add64(a2, splat64((((v53 as u64)).wrapping_mul(8u64)) as u64)), v76);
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
							v62 = ceq_r(v58, R([vdupq_n_u32(0); 2]));
							v63 = and_r(v60, v62);
							v64 = bic_r(v60, v63);
							v65 = bic_r(v64, v32);
							v66 = any(&v65);
							if v66 {
								v99 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								v100 = fla((cx.fp as u64).wrapping_add(36608), 80);
								ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v99);
								v102 = fla((cx.fp as u64).wrapping_add(48640), 80);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v104 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(4u32 as u32));
								v105 = bsl_w(v65, v104, v33);
								sta_u32(a3, v65, (lo::<2, 4>(v105)));
								v108 = add64(a3, splat64(4u64 as u64));
								v109 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v109);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v112 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(5u32 as u32));
								v113 = bsl_w(v65, v112, v34);
								sta_u32(v108, v65, (lo::<2, 4>(v113)));
								v116 = add64(a3, splat64(8u64 as u64));
								v117 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v117);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v120 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(6u32 as u32));
								v121 = bsl_w(v65, v120, v35);
								sta_u32(v116, v65, (lo::<2, 4>(v121)));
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
							v136 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v133, v19);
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

/// `wave_source_count_inner`, called.
pub(super) unsafe fn i27cc9a0c800ff350(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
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
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: R<2>;
	let mut v163: u32;
	let mut v167: R<2>;
	let mut v169: R<4>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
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
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v120);
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v123);
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = ia803f005e1502479(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v118, v124, v121, v85, v125, 1u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				v135 = (cx.fp as u64).wrapping_add(20736);
				v136 = v71.wrapping_add(24u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v137);
				v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v140);
				v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v146 = (cx.fp as u64).wrapping_add(22272);
				if43f96b001c56725(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
				v148 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v148 as u64) as *const u8, (v146 as u64) as *mut u8, 48);
				core::ptr::copy((v146 as u64) as *const u8, (v135 as u64) as *mut u8, 48);
				v152 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v153 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v152);
				v155 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v156 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v155);
				v157 = (((v122 as u64)) as *const u32).read_unaligned();
				v158 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v157);
				v159 = (((v136 as u64)) as *const u32).read_unaligned();
				v160 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v159);
				v161 = ic10826a74479d696(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v118, v153, v156, v158, v160, v135, v121, v85, v126, 1u32, 0u64, 0u32);
				v163 = (((v121.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v163 as u32), v85), splat(3u32 as u32))));
				v169 = add64(splat64(v121 as u64), cat_w(v167, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v167); stj_u32(v131, orr_r(splat(268435456u32 as u32), v161), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `house_probe_items`'s chunk of every lane.
pub(super) unsafe fn i2864e019bd77eb49(cx: Cx) {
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
	if9f6948605b9afae(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_present`, called.
pub(super) unsafe fn i28808098c1728b4b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v63: R<2>;
	let mut v67: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<4>;
	let mut v90: u64;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v98: u32;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v109: R<4>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	'b3: {
		v3 = k;
		v32 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
		v33 = sub_r(v32, splat(1u32 as u32));
		v35 = lda_u32(add64(a2, splat64(44u64 as u64)), v3);
		v36 = ceq_r(v35, splat(4u32 as u32));
		v37 = v36;
		v38 = and_r(v3, v37);
		v40 = lda_u32(add64(a2, splat64(36u64 as u64)), v38);
		v42 = and_r(v36, ceq_r(v40, splat(1u32 as u32)));
		v43 = v42;
		v44 = and_r(v3, v43);
		v45 = any(&v44);
		if v45 {
			v47 = if182c867ab4ab335(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v44, a0, a1, a3, a5, a6, v33);
			v49 = lda_u32(add64(a2, splat64(40u64 as u64)), v44);
			v52 = bsl_r(v44, ge64s(v47, cat_w(v49, R([vdupq_n_u32(0); 2]))), v42);
			v55 = v52;
			break 'b3;
		} else {
			v55 = v42;
			break 'b3;
		}
	}
	'b7: {
		v56 = v55;
		v57 = and_r(v3, v56);
		v58 = bic_r(v3, v57);
		v59 = any(&v58);
		if v59 {
			(v65, v66) = (v58, 0u32);
			'l6: loop {
				'b12: {
					v67 = any(&v65);
					if v67 {
						v83 = clt_r(splat(v66 as u32), v33);
						v84 = and_r(v65, v83);
						v85 = any(&v84);
						if v85 {
							v88 = fla((cx.fp as u64).wrapping_add(8960), 128);
							v90 = ((v66 as u64)).wrapping_mul(8u64);
							v91 = add64(v88, splat64(v90 as u64));
							v92 = if182c867ab4ab335(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v84, a0, a1, a3, a5, a6, splat(v66 as u32));
							{ let i = words2(iota(0)); stj_u64(v84, v92, |j| (((cx.fp as u64).wrapping_add(8960).wrapping_add((v90 as u64))).wrapping_add(i[j] as u64 * 128)) as *mut u8); }
							v94 = bic_r(v84, v57);
							v95 = any(&v94);
							if v95 {
								v98 = v66.wrapping_add(1u32);
								(v65, v66) = (v94, v98);
								continue 'l6;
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
				v69 = fla((cx.fp as u64).wrapping_add(8960), 128);
				v70 = i9825e9e2c9dc719f(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v58, a0, a1, a2, a4, v69, v33);
				v71 = ceq_r(v70, splat(0u32 as u32));
				v75 = orr_r(v71, cne_r(and_r(v70, splat(2147483648u32 as u32)), splat(0u32 as u32)));
				v76 = and_r(v58, v75);
				v77 = bsl_r(v76, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v78 = orr_r(v57, v76);
				v79 = bic_r(v58, v78);
				v80 = any(&v79);
				if v80 {
					'b19: {
						v102 = sub_r(and_r(v70, splat(268435455u32 as u32)), splat(1u32 as u32));
						v103 = a7;
						v104 = and_r(v79, v103);
						v105 = any(&v104);
						if v105 {
							v109 = lda_u64(add64(a2, splat64(8u64 as u64)), v104);
							v114 = lda_u32(add64(v109, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v104);
							v116 = bsl_r(v104, cge_r(v102, v114), a7);
							v119 = v116;
							break 'b19;
						} else {
							v119 = a7;
							break 'b19;
						}
					}
					'b22: {
						v120 = v119;
						v121 = and_r(v79, v120);
						v122 = any(&v121);
						if v122 {
							v125 = lda_u64(add64(a2, splat64(8u64 as u64)), v121);
							v131 = lda_u32(add64(v125, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v121);
							v133 = bsl_r(v121, clt_r(v102, v131), v119);
							v136 = v133;
							break 'b22;
						} else {
							v136 = v119;
							break 'b22;
						}
					}
					'b25: {
						v137 = v136;
						v138 = and_r(v79, v137);
						v139 = any(&v138);
						if v139 {
							v141 = lda_u64(a2, v138);
							v143 = lda_u32(add64(a2, splat64(24u64 as u64)), v138);
							v148 = lda_u32(add64(v141, mul64(cat_w(add_r(v143, a4), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v138);
							v149 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v138, a0, v148);
							v151 = lda_u64(add64(v149, splat64(600u64 as u64)), v138);
							v157 = lda_u32(add64(v149, add64(v151, cat_w(mul_r(splat(4u32 as u32), v102), R([vdupq_n_u32(0); 2])))), v138);
							v159 = bsl_r(v138, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v157.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v136);
							v162 = v159;
							break 'b25;
						} else {
							v162 = v136;
							break 'b25;
						}
					}
					v163 = bsl_r(v79, v162, v77);
					v63 = v163;
					break 'b7;
				} else {
					v63 = v77;
					break 'b7;
				}
			}
		} else {
			v63 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v63;
}

/// `consolidate_sort_items_inner`, called.
pub(super) unsafe fn i2882d28654d0e892(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = i6197517cdb1c9669(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ord_a0`, called.
pub(super) unsafe fn i29048e5198a71787(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v18: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v41: u64;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, 64u64, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(splat64(v14 as u64), cat_w(v11, R([vdupq_n_u32(0); 2])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v41 = v14.wrapping_mul(16u64);
						(v13, v14, v15) = (v33, v41, v38);
						continue 'l1;
					} else {
						v18 = v38;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		v21 = ceq_r(and_r(v18, splat(1)), splat(0u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v21);
		v25 = lda_u32(add64(a0, splat64(120u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(132u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

/// `intern_scan_items`'s chunk of every lane.
pub(super) unsafe fn i292a07c47272278f(cx: Cx) {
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
	i422f4f7844c10ca9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_of`, called.
pub(super) unsafe fn i294d32f63dfe5611(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v20: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v35: u32;
	let mut v36: bool;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: R<4>;
	v3 = k;
	v18 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v24 = a1.wrapping_add(((((623u32 & ((!63u32)))) as u64)));
	v26 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	v27 = (v26 as u32);
	v28 = fla((cx.fp as u64).wrapping_add(14592), 64);
	i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, a1, splat(v18 as u32));
	v30 = fla((cx.fp as u64).wrapping_add(27648), 64);
	cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(27648), &v3, 64);
	v33 = ld_u32(((cx.fp as u64).wrapping_add(14592).wrapping_add(60u64)) as *const u8, iota(0), 64);
	v35 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v36 = (v35 != 0u32);
	v37 = (cx.fp as u64).wrapping_add(6912);
	v38 = v37.wrapping_add(32u64);
	core::ptr::copy((a0 as u64) as *const u8, (v38 as u64) as *mut u8, 208);
	v40 = fla((cx.fp as u64).wrapping_add(16896), 240);
	cpy(at((cx.fp as u64).wrapping_add(16896).wrapping_add(32u64), iota(0), 240), [(v38 as u64); 8], &v3, 208);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v24 as u64), |j| (((cx.fp as u64).wrapping_add(16896).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v3, splat(v27 as u32), |j| (((cx.fp as u64).wrapping_add(16896).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v3, v33, |j| (((cx.fp as u64).wrapping_add(16896).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u8(v3, and_r(splat(if v36 { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(16896).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	return ;
}

/// `consolidate_count`'s chunk of every lane.
pub(super) unsafe fn i2962349de1ce848a(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i56902272b2d0f0c1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `layer_kills_n`, called.
pub(super) unsafe fn i29b7045ec04d71fe(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v7: bool;
	let mut v9: u64;
	let mut v17: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	'b3: {
		v1 = k;
		v7 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v9 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v7 {
			v17 = 0u32;
			break 'b3;
		} else {
			v12 = id59c7ae05c93466d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v9);
			v14 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v15 = v12.wrapping_sub(v14);
			v17 = v15;
			break 'b3;
		}
	}
	return v17;
}

/// `wave_semi_count_items`'s chunk of every lane.
pub(super) unsafe fn i2a0aaaa12da9fedc(cx: Cx) {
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
	ib2446d6e40bee817(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_probe`'s chunk of every lane.
pub(super) unsafe fn i2a2d5e78e773719a(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i5ad5471a34eae53a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `rel_claim_rows`, called.
pub(super) unsafe fn i2a342d2821b6795d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v26: u64;
	let mut v27: bool;
	let mut v28: u32;
	let mut v32: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v40: i64;
	let mut v43: i32;
	let mut v47: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: bool;
	let mut v70: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v82: R<4>;
	let mut v85: R<4>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v192: u64;
	let mut v193: u32;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v102: R<2>;
	let mut v103: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v108: u32;
	let mut v112: u32;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v169: u64;
	let mut v171: u64;
	let mut v176: R<4>;
	let mut v179: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v141: u32;
	let mut v145: u64;
	let mut v146: R<4>;
	let mut v187: u32;
	let mut v152: u32;
	v4 = k;
	v11 = 0u32;
	v15 = R([vdupq_n_u32(0); 2]);
	v26 = 0u64;
	v27 = false;
	v28 = a3.wrapping_add(40u32);
	v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v36 = (((a0.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
	v37 = v28.wrapping_add(24u32);
	v40 = (((v37 & ((!7u32)))) as i64);
	v43 = (((a0.wrapping_add(((v37 as u64))) as u64)) as *const i32).read_unaligned();
	v47 = (v40.wrapping_add((((v43 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	v50 = a0.wrapping_add(((v28.wrapping_add(12u32) as u64)));
	v51 = (((v50 as u64)) as *const u32).read_unaligned();
	(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v4, v51, splat64(v26 as u64), splat64(v26 as u64), splat64(v26 as u64), splat(v11 as u32), splat(if v27 { u32::MAX } else { 0 }), v15, splat64(v26 as u64), splat64(v26 as u64));
	'l1: loop {
		'b6: {
			v63 = any(&v53);
			if v63 {
				v70 = v54.checked_div(4u32).unwrap_or(0);
				v73 = 1u64.wrapping_shl(((v70 as u64)) as u32).wrapping_sub(1u64);
				v74 = (v32 as u64);
				v75 = v73.wrapping_shl(v74 as u32);
				v77 = (v54.checked_rem(4u32).unwrap_or(0) as u64);
				v82 = bsl_w(v53, splat64(1u64.wrapping_shl(((v32.wrapping_add(v70).wrapping_sub(2u32) as u64)) as u32) as u64), v55);
				v85 = bsl_w(v53, add64(splat64(v75 as u64), mul64(splat64(v77 as u64), v82)), v56);
				v88 = lt64(v85, splat64(((a4 as u64)) as u64));
				v89 = and_r(v53, v88);
				v90 = any(&v89);
				if v90 {
					'b13: {
						v98 = bsl_w(v89, splat64(1u64.wrapping_shl(((v32.wrapping_add(v54.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64)) as u32) as u64), v57);
						v99 = lo::<2, 4>(v98);
						if v90 {
							if ((0u32 < v36)) {
								(v102, v103, v104, v105, v106) = (v89, 0u32, v58, v59, v60);
								'l15: loop {
									'b21: {
										v108 = v47.wrapping_add(v103.wrapping_mul(776u32));
										v112 = (((base_on(&v102, (a0.wrapping_add(((v108.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v113 = mul_r(v99, splat(v112 as u32));
										v115 = cge_r(v113, splat(16384u32 as u32));
										v116 = and_r(v102, v115);
										v117 = bic_r(v102, v115);
										v119 = bsl_r(v117, splat(64u32 as u32), bsl_r(v116, splat(16384u32 as u32), v104));
										v120 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v102, a1, a2, v113, v119);
										v122 = ceq_r(v120, splat(4294967295u32 as u32));
										v123 = and_r(v102, v122);
										v124 = bsl_r(v123, splat(if false { u32::MAX } else { 0 }), v105);
										v125 = orr_r(v106, v123);
										v126 = bic_r(v102, v125);
										v127 = any(&v126);
										if v127 {
											v141 = v108.wrapping_add(8u32);
											v145 = a0.wrapping_add(((v141.wrapping_add(8u32.wrapping_mul(v54)) as u64)));
											v146 = cat_w(v120, R([vdupq_n_u32(0); 2]));
											(((v145 as u64)) as *mut i64).write_unaligned((l64(sub64(v146, splat64(((v108 as i64)) as u64)))[last(&v126)] as i64));
											break 'b21;
										} else {
											break 'b21;
										}
									}
									if v127 {
										v152 = v103.wrapping_add(1u32);
										if v127 {
											if ((v152 < v36)) {
												(v102, v103, v104, v105, v106) = (v126, v152, v119, v124, v125);
												continue 'l15;
											} else {
												(v129, v130, v131) = (v125, v119, v124);
												break 'b13;
											}
										} else {
											(v129, v130, v131) = (v125, v119, v124);
											break 'b13;
										}
									} else {
										(v129, v130, v131) = (v125, v119, v124);
										break 'b13;
									}
								}
							} else {
								(v129, v130, v131) = (v60, v58, v59);
								break 'b13;
							}
						} else {
							(v129, v130, v131) = (v60, v58, v59);
							break 'b13;
						}
					}
					'b20: {
						v132 = bic_r(v89, v129);
						v133 = any(&v132);
						if v133 {
							v160 = v54.wrapping_add(1u32);
							(((v50 as u64)) as *mut u32).write_unaligned(v160);
							v164 = a0.wrapping_add(((v28.wrapping_add(4u32) as u64)));
							v165 = v160.checked_div(4u32).unwrap_or(0);
							v169 = 1u64.wrapping_shl(((v165 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v74 as u32);
							v171 = (v160.checked_rem(4u32).unwrap_or(0) as u64);
							v176 = bsl_w(v132, splat64(1u64.wrapping_shl(((v32.wrapping_add(v165).wrapping_sub(2u32) as u64)) as u32) as u64), v61);
							v179 = bsl_w(v132, add64(splat64(v169 as u64), mul64(splat64(v171 as u64), v176)), v62);
							(((v164 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v179)))[last(&v132)] as u32));
							(v184, v185) = (v176, v179);
							break 'b20;
						} else {
							(v184, v185) = (v61, v62);
							break 'b20;
						}
					}
					if v133 {
						v187 = v54.wrapping_add(1u32);
						(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v132, v187, v82, v85, v98, v130, v131, v129, v184, v185);
						continue 'l1;
					} else {
						(v65, v66) = (v129, v131);
						break 'b6;
					}
				} else {
					(v65, v66) = (v60, v59);
					break 'b6;
				}
			} else {
				(v65, v66) = (v60, v59);
				break 'b6;
			}
		}
		'b14: {
			v67 = bic_r(v4, v65);
			v68 = any(&v67);
			if v68 {
				v192 = a0.wrapping_add(((v28.wrapping_add(0u32) as u64)));
				v193 = (((v192 as u64)) as *const u32).read_unaligned();
				(((v192 as u64)) as *mut u32).write_unaligned(v193.wrapping_add(a4));
				v196 = bsl_r(v67, splat(if true { u32::MAX } else { 0 }), v66);
				v199 = v196;
				break 'b14;
			} else {
				v199 = v66;
				break 'b14;
			}
		}
		return v199;
	}
}

/// `merge_encplan_items`'s chunk of every lane.
pub(super) unsafe fn i2a584ea180c9acf5(cx: Cx) {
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
	i0b5afcb28a60fb17(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_ranks_items`'s chunk of every lane.
pub(super) unsafe fn i2a799e411ce7b567(cx: Cx) {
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
	ia76e3a65f62e8a6e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_xpasses_again`'s chunk of every lane.
pub(super) unsafe fn i2af2f550618cbe73(cx: Cx) {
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
	i7f63221f7689f4ff(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `anti_rows_anti`'s chunk of every lane.
pub(super) unsafe fn i2b26b3ed5610ba0b(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i56ed093018befa1b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `change_rows_change`'s chunk of every lane.
pub(super) unsafe fn i2b6b922400815e11(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i1ef742cb0f36f0dc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `member_kills`, called.
pub(super) unsafe fn i2b6c1aa4186d0e23(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: bool;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v17: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	'b3: {
		v0 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		if v8 {
			v10 = i903b0c51d74b84c6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a1, a3);
			v12 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v10.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
			v17 = v12;
			break 'b3;
		} else {
			v14 = ie26c5afe2613ebaa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a2, a3);
			v15 = and_r(v14, splat(1));
			v17 = v15;
			break 'b3;
		}
	}
	return cne_r(v17, R([vdupq_n_u32(0); 2]));
}

