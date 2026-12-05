//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_keep_items_inner`, called.
pub(super) unsafe fn i4bf6945ad4487085(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `semi_change_clear_inner`, called.
pub(super) unsafe fn i4c35cd4d204df620(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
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
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v112: u64;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<2>;
	let mut v151: u32;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u32;
	let mut v163: u32;
	let mut v165: u32;
	let mut v168: u32;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v180: u32;
	let mut v182: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 37376);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = v70.wrapping_add(60u64);
				v113 = (((v112 as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v133 = clt_r(v81, splat(v131 as u32));
				v134 = and_r(v100, v133);
				v135 = any(&v134);
				if v135 {
					v137 = v67.wrapping_add(8u64);
					v138 = (((v137 as u64)) as *const u32).read_unaligned();
					v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
					v140 = (((v137 as u64)) as *const u32).read_unaligned();
					v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
					v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
					{ let i = words2(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v151 = (((v112 as u64)) as *const u32).read_unaligned();
				if ((((v151.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v157 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v158 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v157);
					v160 = (((v158.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v161 = 320u32.wrapping_add(v160);
					v163 = (((v158.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v165 = v161.wrapping_sub(v163).checked_div(4u32).unwrap_or(0);
					v168 = v165;
					break 'b19;
				} else {
					v168 = 0u32;
					break 'b19;
				}
			}
			v170 = clt_r(v81, splat(v168 as u32));
			v171 = and_r(v100, v170);
			v172 = any(&v171);
			if v172 {
				v174 = v67.wrapping_add(16u64);
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				v176 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v171, v53, v175);
				v177 = (((v174 as u64)) as *const u32).read_unaligned();
				v178 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v171, v53, v177);
				v180 = (((v178.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v182 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words2(v182); stj_u32(v171, splat(0u32 as u32), |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `chains_names_items_inner`, called.
pub(super) unsafe fn i4c3fcb2d80041c1f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_segments_inner`, called.
pub(super) unsafe fn i4c742d5ecc80f8b3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<4>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v135: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 55296);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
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
				i250a55ad7b21dd60(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 57856, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 57856), &v94, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v94, 208);
				v112 = fla(cx.fp as u64 + 33280, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v114);
				v116 = fla(cx.fp as u64 + 20172, 208);
				v117 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v118 = fla(cx.fp as u64 + 35328, 64);
				v120 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v121 = bic_r(v94, v120);
				v122 = any(&v121);
				if v122 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, splat64(v115 as u64), v117);
					v126 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v94, 64);
					break 'b13;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v115, v117);
					v130 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v94, 64);
					break 'b13;
				}
			}
			cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v94, 64);
			v134 = (((v113 as u64)) as *const u32).read_unaligned();
			v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v134);
			idc82a62f90de5763(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v106, v112, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_header_items`'s chunk of every lane.
pub(super) unsafe fn i4c8fd61aed969e7c(cx: Cx) {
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
	i02ee8fc8e5324ddc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_tape_start`, called.
pub(super) unsafe fn i4ce751489fa33aca(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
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
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i3d0a3e7b189e81d3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i5a84240c1be7ce5b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ic76b3ac96bbe96f8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `consolidate_encwords_items_inner`, called.
pub(super) unsafe fn i4d298d6bfc3b50cc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = i91b39e12221c6d1a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rr_next`, called.
pub(super) unsafe fn i4d539b3935b629e0(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(32u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i8025b29bb8c43796(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i8025b29bb8c43796(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `chains_finish_inner`, called.
pub(super) unsafe fn i4d6bd82d60387571(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v58: u32;
	let mut v60: R<2>;
	let mut v71: bool;
	let mut v87: i64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: R<2>;
	let mut v127: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v150: R<2>;
	let mut v146: u32;
	let mut v148: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v170: u64;
	let mut v174: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v183: u32;
	let mut v185: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v266: bool;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v238: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v251: u32;
	let mut v252: bool;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v239: R<2>;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<4>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v326: bool;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: u32;
	let mut v301: bool;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v382: bool;
	let mut v311: R<2>;
	let mut v355: u32;
	let mut v356: bool;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v425: bool;
	let mut v320: R<2>;
	let mut v365: R<2>;
	let mut v367: R<4>;
	let mut v368: R<2>;
	let mut v403: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v409: R<2>;
	let mut v410: bool;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v377: R<2>;
	let mut v413: R<2>;
	let mut v460: u32;
	let mut v461: bool;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v607: R<2>;
	let mut v609: R<2>;
	let mut v611: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<4>;
	let mut v618: R<4>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v483: bool;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v632: bool;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v603: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: bool;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v493: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v515: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v649: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v660: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: bool;
	let mut v526: R<2>;
	let mut v529: R<2>;
	let mut v668: R<2>;
	let mut v669: R<4>;
	let mut v670: R<2>;
	let mut v671: R<4>;
	let mut v673: R<2>;
	let mut v674: R<4>;
	let mut v676: R<4>;
	let mut v678: R<4>;
	let mut v679: R<4>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v683: R<2>;
	let mut v686: R<4>;
	let mut v687: R<4>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<4>;
	let mut v706: R<4>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v1099: R<2>;
	let mut v1100: R<2>;
	let mut v1101: bool;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: bool;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: bool;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v714: u32;
	let mut v715: bool;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v1112: u64;
	let mut v1114: u32;
	let mut v1118: R<2>;
	let mut v1119: R<2>;
	let mut v1120: bool;
	let mut v569: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: bool;
	let mut v583: R<2>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v743: bool;
	let mut v728: R<2>;
	let mut v729: bool;
	let mut v1122: u64;
	let mut v589: u32;
	let mut v590: u32;
	let mut v591: bool;
	let mut v592: R<2>;
	let mut v595: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v587: R<2>;
	let mut v599: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: bool;
	let mut v1070: R<2>;
	let mut v596: R<2>;
	let mut v751: R<2>;
	let mut v753: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v765: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v780: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v791: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: bool;
	let mut v801: R<2>;
	let mut v803: R<4>;
	let mut v804: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v821: bool;
	let mut v815: R<2>;
	let mut v816: bool;
	let mut v849: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: bool;
	let mut v823: R<2>;
	let mut v1066: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v862: R<2>;
	let mut v865: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: bool;
	let mut v824: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v837: R<4>;
	let mut v838: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v847: bool;
	let mut v876: R<2>;
	let mut v880: R<2>;
	let mut v882: R<2>;
	let mut v888: R<2>;
	let mut v889: bool;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: bool;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v904: R<2>;
	let mut v906: R<2>;
	let mut v912: R<2>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v987: R<2>;
	let mut v988: R<2>;
	let mut v913: bool;
	let mut v989: bool;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: bool;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v997: bool;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v921: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: bool;
	let mut v932: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1018: R<2>;
	let mut v1019: R<2>;
	let mut v1021: R<2>;
	let mut v1024: R<2>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1028: R<2>;
	let mut v1029: bool;
	let mut v938: u32;
	let mut v939: u32;
	let mut v940: bool;
	let mut v941: R<2>;
	let mut v944: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: bool;
	let mut v1033: R<2>;
	let mut v1034: u32;
	let mut v1035: u32;
	let mut v1036: bool;
	let mut v1037: R<2>;
	let mut v1040: R<2>;
	let mut v1057: R<2>;
	let mut v1059: R<4>;
	let mut v1060: R<2>;
	let mut v945: R<2>;
	let mut v948: R<2>;
	let mut v950: R<2>;
	let mut v956: R<2>;
	let mut v1041: R<2>;
	let mut v1042: R<2>;
	let mut v1044: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1051: bool;
	let mut v957: bool;
	let mut v1054: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: bool;
	let mut v965: R<2>;
	let mut v967: R<2>;
	let mut v973: R<2>;
	let mut v974: bool;
	let mut v977: R<2>;
	let mut v979: R<2>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 2]);
	v71 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (cx.fp as u64 + 7936);
	v95 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (cx.fp as u64 + 62464);
	{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v95 as u64) as *mut u8, 176); }
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
	v100 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v104 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v122 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(8u32) as u32), a28);
			v127 = (((v118.wrapping_add((((0u32.wrapping_add(v93) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v122, splat(v127 as u32));
			v129 = v128;
			v130 = bic_r(v28, v129);
			v131 = any(&v130);
			if v131 {
				'b8: {
					v134 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v135 = (v134 != 0u32);
					if v135 {
						v150 = splat(if v135 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v146 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v148 = bsl_r(v130, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v150 = v148;
						break 'b8;
					}
				}
				v151 = bsl_r(v130, v150, v128);
				v138 = v151;
				break 'b7;
			} else {
				v138 = v128;
				break 'b7;
			}
		}
		v139 = v138;
		v140 = and_r(v28, v139);
		v141 = bic_r(v28, v140);
		v142 = any(&v141);
		if v142 {
			v154 = cne_r(v122, splat(0u32 as u32));
			v155 = and_r(v141, v154);
			v156 = orr_r(v140, v155);
			v157 = bic_r(v141, v156);
			v158 = any(&v157);
			if v158 {
				'b15: {
					v161 = fla(cx.fp as u64 + 19968, 208);
					v162 = fla(cx.fp as u64 + 26624, 208);
					v164 = splat(if ((v111 == v111)) { u32::MAX } else { 0 });
					v165 = bic_r(v157, v164);
					v166 = any(&v165);
					if v166 {
						ifeb16811ed7153c4(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
						v170 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v170 as u64); 8], &v157, 208);
						break 'b15;
					} else {
						ifeb16811ed7153c4(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
						v174 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v174 as u64); 8], &v157, 208);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v157, 208);
				v179 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v179);
				v181 = ibda31f1dc5125cc6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v183 = (((v180.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v185 = (((v180.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v187 = (((v180.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v188 = v180.wrapping_add(504u64);
				v189 = (((v188 as u64)) as *const u32).read_unaligned();
				(v191, v192, v193) = (v157, splat(0u32 as u32), splat(v58 as u32));
				'l16: loop {
					'b21: {
						v194 = any(&v191);
						if v194 {
							v197 = clt_r(v192, splat(v181 as u32));
							v198 = and_r(v191, v197);
							v199 = any(&v198);
							if v199 {
								'b28: {
									v203 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v192));
									v206 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v198, v203), 1);
									v207 = add_r(v203, splat(4u32 as u32));
									v210 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v198, v207), 1);
									v211 = add_r(v203, splat(12u32 as u32));
									v214 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v198, v211), 1);
									v215 = ceq_r(v214, splat(0u32 as u32));
									v218 = and_r(v215, cgt_r(v210, splat(0u32 as u32)));
									v219 = and_r(v198, v218);
									v220 = any(&v219);
									if v220 {
										'b32: {
											v224 = add_r(splat(v187 as u32), mul_r(splat(4u32 as u32), v206));
											v227 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v219, v224), 1);
											v228 = add_r(v227, splat(20u32 as u32));
											v231 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v219, v228), 1);
											v232 = cne_r(v231, splat(0u32 as u32));
											v233 = v232;
											v234 = and_r(v219, v233);
											v235 = any(&v234);
											if v235 {
												v251 = (words2(v227)[first(&v234)] as u32);
												v252 = if930789122f90fb5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v234, v180, v251);
												v253 = bsl_r(v234, splat(if v252 { u32::MAX } else { 0 }), v232);
												v256 = v253;
												break 'b32;
											} else {
												v256 = v232;
												break 'b32;
											}
										}
										v257 = bsl_r(v219, v256, splat(if false { u32::MAX } else { 0 }));
										v238 = v257;
										break 'b28;
									} else {
										v238 = splat(if false { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v239 = add_r(v203, splat(8u32 as u32));
								v241 = add64(splat64(v180 as u64), cat_w(v239, R([vdupq_n_u32(0); 2])));
								v242 = v238;
								v243 = and_r(v198, v242);
								v244 = bic_r(v198, v242);
								v246 = bsl_r(v244, splat(0u32 as u32), bsl_r(v243, splat(1u32 as u32), v193));
								{ let i = words2(v239); stj_u32(v198, v246, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v248 = bic_r(v198, v156);
								v249 = any(&v248);
								if v249 {
									v260 = bsl_r(v248, add_r(v192, splat(1u32 as u32)), v192);
									(v191, v192, v193) = (v248, v260, v246);
									continue 'l16;
								} else {
									(v263, v264, v265) = (v157, splat(0u32 as u32), splat(v58 as u32));
									break 'b21;
								}
							} else {
								(v263, v264, v265) = (v157, splat(0u32 as u32), splat(v58 as u32));
								break 'b21;
							}
						} else {
							(v263, v264, v265) = (v157, splat(0u32 as u32), splat(v58 as u32));
							break 'b21;
						}
					}
					'l21: loop {
						'b31: {
							v266 = any(&v263);
							if v266 {
								v269 = clt_r(v264, splat(v181 as u32));
								v270 = and_r(v263, v269);
								v271 = any(&v270);
								if v271 {
									'b39: {
										v275 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v264));
										v276 = add_r(v275, splat(8u32 as u32));
										v278 = add64(splat64(v180 as u64), cat_w(v276, R([vdupq_n_u32(0); 2])));
										v279 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v270, v276), 1);
										v281 = cne_r(and_r(v279, splat(1u32 as u32)), splat(0u32 as u32));
										v282 = v281;
										v283 = and_r(v270, v282);
										v284 = any(&v283);
										if v284 {
											v289 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v283, v275), 1);
											v291 = add_r(splat(v187 as u32), mul_r(splat(4u32 as u32), v289));
											v294 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v283, v291), 1);
											v295 = add_r(v294, splat(8u32 as u32));
											v298 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v283, v295), 1);
											v299 = bsl_r(v283, v298, v265);
											v300 = (words2(v299)[first(&v283)] as u32);
											v301 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v283, v180, v181, v187, v300, v300);
											v302 = bsl_r(v283, splat(if v301 { u32::MAX } else { 0 }), v281);
											(v305, v306) = (v302, v299);
											break 'b39;
										} else {
											(v305, v306) = (v281, v265);
											break 'b39;
										}
									}
									'b49: {
										v307 = v305;
										v308 = and_r(v270, v307);
										v309 = any(&v308);
										if v309 {
											v311 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v308, v276), 1);
											{ let i = words2(v276); stj_u32(v308, orr_r(v311, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v316 = bic_r(v270, v156);
									v317 = any(&v316);
									if v317 {
										v320 = bsl_r(v316, add_r(v264, splat(1u32 as u32)), v264);
										(v263, v264, v265) = (v316, v320, v306);
										continue 'l21;
									} else {
										(v323, v324, v325) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b31;
									}
								} else {
									(v323, v324, v325) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b31;
								}
							} else {
								(v323, v324, v325) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b31;
							}
						}
						'l31: loop {
							'b42: {
								v326 = any(&v323);
								if v326 {
									v329 = clt_r(v324, splat(v181 as u32));
									v330 = and_r(v323, v329);
									v331 = any(&v330);
									if v331 {
										'b50: {
											v335 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v324));
											v336 = add_r(v335, splat(12u32 as u32));
											v339 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v330, v336), 1);
											v340 = ceq_r(v339, splat(0u32 as u32));
											v341 = v340;
											v342 = and_r(v330, v341);
											v343 = add_r(v335, splat(4u32 as u32));
											v346 = ld_u32(base_on(&v342, 0u64.wrapping_add((v180 as u64))), ix_on(v342, v343), 1);
											v349 = bsl_r(v330, and_r(v340, cgt_r(v346, splat(0u32 as u32))), v325);
											v350 = v349;
											v351 = and_r(v330, v350);
											v352 = any(&v351);
											if v352 {
												v355 = (words2(v324)[first(&v351)] as u32);
												v356 = i6b8c6bbf330ee88f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v351, v180, v181, v187, v355);
												v357 = bsl_r(v351, splat(if v356 { u32::MAX } else { 0 }), v349);
												v360 = v357;
												break 'b50;
											} else {
												v360 = v349;
												break 'b50;
											}
										}
										'b62: {
											v361 = v360;
											v362 = and_r(v330, v361);
											v363 = any(&v362);
											if v363 {
												v365 = add_r(v335, splat(8u32 as u32));
												v367 = add64(splat64(v180 as u64), cat_w(v365, R([vdupq_n_u32(0); 2])));
												v368 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v362, v365), 1);
												{ let i = words2(v365); stj_u32(v362, orr_r(v368, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v373 = bic_r(v330, v156);
										v374 = any(&v373);
										if v374 {
											v377 = bsl_r(v373, add_r(v324, splat(1u32 as u32)), v324);
											(v323, v324, v325) = (v373, v377, v349);
											continue 'l31;
										} else {
											(v380, v381) = (v157, splat(0u32 as u32));
											break 'b42;
										}
									} else {
										(v380, v381) = (v157, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v380, v381) = (v157, splat(0u32 as u32));
									break 'b42;
								}
							}
							'l42: loop {
								'b53: {
									v382 = any(&v380);
									if v382 {
										v385 = clt_r(v381, splat(v181 as u32));
										v386 = and_r(v380, v385);
										v387 = any(&v386);
										if v387 {
											'b63: {
												v391 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v381));
												v392 = add_r(v391, splat(8u32 as u32));
												v395 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v386, v392), 1);
												v398 = cne_r(and_r(v395, splat(8u32 as u32)), splat(0u32 as u32));
												v399 = and_r(v386, v398);
												v400 = any(&v399);
												if v400 {
													v403 = add_r(v391, splat(12u32 as u32));
													{ let i = words2(v403); stj_u32(v399, splat(9u32 as u32), |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v409 = bic_r(v386, v156);
											v410 = any(&v409);
											if v410 {
												v413 = bsl_r(v409, add_r(v381, splat(1u32 as u32)), v381);
												(v380, v381) = (v409, v413);
												continue 'l42;
											} else {
												(v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v425 = any(&v416);
										if v425 {
											v434 = clt_r(v417, splat(v181 as u32));
											v435 = and_r(v416, v434);
											v436 = any(&v435);
											if v436 {
												'b76: {
													v440 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v417));
													v443 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v435, v440), 1);
													v444 = add_r(v440, splat(4u32 as u32));
													v447 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v435, v444), 1);
													v448 = add_r(v440, splat(12u32 as u32));
													v451 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v435, v448), 1);
													v453 = cne_r(v451, splat(0u32 as u32));
													v454 = and_r(v435, v453);
													v455 = bic_r(v435, v454);
													v456 = bic_r(v455, v156);
													v457 = any(&v456);
													if v457 {
														v460 = (words2(v417)[first(&v456)] as u32);
														v461 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v456, v180, v181, v187, v460);
														(v474, v475, v476, v477, v478, v479, v480, v481, v482) = (v456, splat(0u32 as u32), v418, v419, v420, v421, v422, v423, v424);
														'l75: loop {
															v483 = any(&v474);
															if v483 {
																v486 = clt_r(v475, v447);
																v487 = and_r(v474, v486);
																v488 = any(&v487);
																if v488 {
																	'b95: {
																		v493 = add_r(splat(v187 as u32), mul_r(splat(4u32 as u32), add_r(v443, v475)));
																		v496 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v487, v493), 1);
																		v497 = add_r(v496, splat(20u32 as u32));
																		v500 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v487, v497), 1);
																		v502 = ceq_r(v500, splat(0u32 as u32));
																		v503 = and_r(v487, v502);
																		v504 = bsl_r(v503, splat(0u32 as u32), v476);
																		v505 = bic_r(v487, v503);
																		v507 = ceq_r(v500, splat(2u32 as u32));
																		v508 = and_r(v505, v507);
																		v509 = bsl_r(v508, splat(3u32 as u32), v504);
																		v510 = orr_r(v503, v508);
																		v511 = bic_r(v505, v510);
																		v512 = add_r(v496, splat(16u32 as u32));
																		v515 = ld_u32(base_on(&v511, 0u64.wrapping_add((v180 as u64))), ix_on(v511, v512), 1);
																		v517 = ceq_r(v515, splat(4294967295u32 as u32));
																		v518 = and_r(v511, v517);
																		v519 = bic_r(v511, v517);
																		v521 = bsl_r(v519, splat(2u32 as u32), bsl_r(v518, splat(1u32 as u32), v477));
																		v522 = bsl_r(v511, v521, v509);
																		if v461 {
																			v526 = bsl_r(v487, ceq_r(v522, splat(3u32 as u32)), splat(if v461 { u32::MAX } else { 0 }));
																			v529 = v526;
																			break 'b95;
																		} else {
																			v529 = splat(if v461 { u32::MAX } else { 0 });
																			break 'b95;
																		}
																	}
																	'b106: {
																		v530 = v529;
																		v531 = and_r(v487, v530);
																		v532 = bic_r(v487, v531);
																		v533 = bic_r(v532, v156);
																		v534 = any(&v533);
																		if v534 {
																			'b113: {
																				v537 = ceq_r(v522, splat(0u32 as u32));
																				v538 = and_r(v533, v537);
																				v539 = bic_r(v533, v537);
																				v541 = bsl_r(v538, add_r(v478, splat(1u32 as u32)), v478);
																				v543 = ceq_r(v522, splat(1u32 as u32));
																				v544 = and_r(v539, v543);
																				v545 = bic_r(v539, v543);
																				v547 = bsl_r(v544, add_r(v479, splat(1u32 as u32)), v479);
																				v548 = ceq_r(v522, splat(2u32 as u32));
																				v549 = v548;
																				v550 = and_r(v545, v549);
																				v551 = bic_r(v545, v549);
																				v553 = bsl_r(v550, add_r(v480, splat(1u32 as u32)), v480);
																				v555 = bsl_r(v551, add_r(v481, splat(1u32 as u32)), v481);
																				v556 = and_r(v533, v549);
																				v557 = any(&v556);
																				if v557 {
																					'b120: {
																						v569 = add_r(add_r(v496, splat(48u32 as u32)), splat(4u32 as u32));
																						v572 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v556, v569), 1);
																						v573 = add_r(v496, splat(8u32 as u32));
																						v576 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v556, v573), 1);
																						v577 = ceq_r(v572, v576);
																						v578 = v577;
																						v579 = bic_r(v556, v578);
																						v580 = any(&v579);
																						if v580 {
																							v589 = (words2(v572)[first(&v579)] as u32);
																							v590 = (words2(v576)[first(&v579)] as u32);
																							v591 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v579, v180, v181, v187, v589, v590);
																							v592 = bsl_r(v579, splat(if v591 { u32::MAX } else { 0 }), v577);
																							v595 = v592;
																							break 'b120;
																						} else {
																							v595 = v577;
																							break 'b120;
																						}
																					}
																					v596 = bsl_r(v556, v595, v548);
																					v583 = v596;
																					break 'b113;
																				} else {
																					v583 = v548;
																					break 'b113;
																				}
																			}
																			v584 = v583;
																			v585 = and_r(v533, v584);
																			v587 = bsl_r(v585, add_r(v482, splat(1u32 as u32)), v482);
																			(v560, v561, v562, v563, v564) = (v541, v547, v553, v555, v587);
																			break 'b106;
																		} else {
																			(v560, v561, v562, v563, v564) = (v478, v479, v480, v481, v482);
																			break 'b106;
																		}
																	}
																	v565 = bic_r(v487, v156);
																	v566 = any(&v565);
																	if v566 {
																		v599 = bsl_r(v565, add_r(v475, splat(1u32 as u32)), v475);
																		(v474, v475, v476, v477, v478, v479, v480, v481, v482) = (v565, v599, v522, v521, v560, v561, v562, v563, v564);
																		continue 'l75;
																	} else {
																		(v464, v465, v466, v467, v468, v469, v470) = (v522, v521, v560, v561, v562, v563, v564);
																		break 'b76;
																	}
																} else {
																	(v464, v465, v466, v467, v468, v469, v470) = (v476, v477, v478, v479, v480, v481, v482);
																	break 'b76;
																}
															} else {
																(v464, v465, v466, v467, v468, v469, v470) = (v476, v477, v478, v479, v480, v481, v482);
																break 'b76;
															}
														}
													} else {
														(v464, v465, v466, v467, v468, v469, v470) = (v418, v419, v420, v421, v422, v423, v424);
														break 'b76;
													}
												}
												v471 = bic_r(v435, v156);
												v472 = any(&v471);
												if v472 {
													v603 = bsl_r(v471, add_r(v417, splat(1u32 as u32)), v417);
													(v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v471, v603, v464, v465, v466, v467, v468, v469, v470);
													continue 'l53;
												} else {
													(v427, v428, v429, v430, v431) = (v466, v467, v468, v470, v469);
													break 'b66;
												}
											} else {
												(v427, v428, v429, v430, v431) = (v420, v421, v422, v424, v423);
												break 'b66;
											}
										} else {
											(v427, v428, v429, v430, v431) = (v420, v421, v422, v424, v423);
											break 'b66;
										}
									}
									if v158 {
										v607 = add_r(splat(v189 as u32), mul_r(splat(4u32 as u32), v427));
										v609 = add_r(v607, mul_r(splat(4u32 as u32), v428));
										v611 = add_r(v609, mul_r(splat(4u32 as u32), v429));
										(v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631) = (v157, splat(0u32 as u32), splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v430, splat(0u32 as u32), splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v632 = any(&v614);
												if v632 {
													v643 = clt_r(v615, splat(v181 as u32));
													v644 = and_r(v614, v643);
													v645 = any(&v644);
													if v645 {
														'b96: {
															v649 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v615));
															v652 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v644, v649), 1);
															v653 = add_r(v649, splat(4u32 as u32));
															v656 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v644, v653), 1);
															v657 = add_r(v649, splat(12u32 as u32));
															v660 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v644, v657), 1);
															v662 = cne_r(v660, splat(0u32 as u32));
															v663 = and_r(v644, v662);
															v664 = any(&v663);
															if v664 {
																v668 = bsl_r(v663, add_r(v616, splat(1u32 as u32)), v616);
																v669 = fla(cx.fp as u64 + 20144, 208);
																v670 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v671 = fla(cx.fp as u64 + 45568, 176);
																cpy(at((cx.fp as u64 + 45568), iota(0), 176), [(v94 as u64); 8], &v663, 176);
																v673 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v671, v670, v615);
																v674 = fla(cx.fp as u64 + 51968, 80);
																i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v671, v673);
																v676 = fla(cx.fp as u64 + 64000, 80);
																cpyb((cx.fp as u64 + 51968), (cx.fp as u64 + 64000), &v663, 80);
																v678 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v674, v615, splat(0u32 as u32));
																v679 = bsl_w(v663, v678, v617);
																v680 = lo::<2, 4>(v679);
																v681 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																cpy(at((cx.fp as u64 + 45568), iota(0), 176), [(v94 as u64); 8], &v663, 176);
																v683 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v671, v681, v615);
																i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v671, v683);
																cpyb((cx.fp as u64 + 51968), (cx.fp as u64 + 64000), &v663, 80);
																v686 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v674, v615, splat(1u32 as u32));
																v687 = bsl_w(v663, v686, v618);
																v688 = lo::<2, 4>(v687);
																v689 = ceq_r(v619, splat(0u32 as u32));
																v691 = orr_r(v689, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v680.0[r]), vreinterpretq_s32_u32(v620.0[r])))));
																v692 = ceq_r(v680, v620);
																v696 = orr_r(v691, and_r(v692, clt_r(v688, v621)));
																v697 = and_r(v663, v696);
																v698 = bsl_r(v697, v680, v620);
																v699 = bsl_r(v697, v688, v621);
																v700 = bsl_r(v697, v660, v619);
																(v703, v704, v705, v706, v707, v708, v709) = (v663, v668, v679, v687, v700, v698, v699);
																break 'b96;
															} else {
																(v703, v704, v705, v706, v707, v708, v709) = (v60, v616, v617, v618, v619, v620, v621);
																break 'b96;
															}
														}
														'b108: {
															v710 = bic_r(v644, v703);
															v711 = bic_r(v710, v156);
															v712 = any(&v711);
															if v712 {
																v714 = (words2(v615)[first(&v711)] as u32);
																v715 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v711, v180, v181, v187, v714);
																(v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v711, splat(0u32 as u32), v622, v623, v624, v625, v626, v627, v628, v629, v630, v631);
																'l107: loop {
																	v743 = any(&v731);
																	if v743 {
																		v746 = clt_r(v732, v656);
																		v747 = and_r(v731, v746);
																		v748 = any(&v747);
																		if v748 {
																			'b125: {
																				v751 = add_r(v652, v732);
																				v753 = add_r(splat(v187 as u32), mul_r(splat(4u32 as u32), v751));
																				v756 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v747, v753), 1);
																				v757 = add_r(v756, splat(24u32 as u32));
																				v760 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v747, v757), 1);
																				v761 = add_r(v756, splat(48u32 as u32));
																				v762 = add_r(v756, splat(20u32 as u32));
																				v765 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v747, v762), 1);
																				v767 = ceq_r(v765, splat(0u32 as u32));
																				v768 = and_r(v747, v767);
																				v769 = bsl_r(v768, splat(0u32 as u32), v733);
																				v770 = bic_r(v747, v768);
																				v772 = ceq_r(v765, splat(2u32 as u32));
																				v773 = and_r(v770, v772);
																				v774 = bsl_r(v773, splat(3u32 as u32), v769);
																				v775 = orr_r(v768, v773);
																				v776 = bic_r(v770, v775);
																				v777 = add_r(v756, splat(16u32 as u32));
																				v780 = ld_u32(base_on(&v776, 0u64.wrapping_add((v180 as u64))), ix_on(v776, v777), 1);
																				v782 = ceq_r(v780, splat(4294967295u32 as u32));
																				v783 = and_r(v776, v782);
																				v784 = bic_r(v776, v782);
																				v786 = bsl_r(v784, splat(2u32 as u32), bsl_r(v783, splat(1u32 as u32), v734));
																				v787 = bsl_r(v776, v786, v774);
																				if v715 {
																					v791 = bsl_r(v747, ceq_r(v787, splat(3u32 as u32)), splat(if v715 { u32::MAX } else { 0 }));
																					v794 = v791;
																					break 'b125;
																				} else {
																					v794 = splat(if v715 { u32::MAX } else { 0 });
																					break 'b125;
																				}
																			}
																			'b129: {
																				v795 = v794;
																				v796 = and_r(v747, v795);
																				v797 = bic_r(v747, v796);
																				v798 = bic_r(v797, v156);
																				v799 = any(&v798);
																				if v799 {
																					v801 = add_r(v756, splat(8u32 as u32));
																					v803 = add64(splat64(v180 as u64), cat_w(v801, R([vdupq_n_u32(0); 2])));
																					v804 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v798, v801), 1);
																					(v818, v819, v820) = (v798, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l128: loop {
																						'b136: {
																							v821 = any(&v818);
																							if v821 {
																								v849 = clt_r(v819, splat(8u32 as u32));
																								v852 = and_r(v849, ceq_r(v820, splat(4294967295u32 as u32)));
																								v853 = and_r(v818, v852);
																								v854 = any(&v853);
																								if v854 {
																									v857 = cne_r(v804, splat(0u32 as u32));
																									v858 = v857;
																									v859 = and_r(v853, v858);
																									v862 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v819)));
																									v865 = ld_u32(base_on(&v859, 0u64.wrapping_add((v180 as u64))), ix_on(v859, v862), 1);
																									v868 = and_r(v857, ceq_r(v865, v804));
																									v869 = and_r(v853, v868);
																									v870 = bsl_r(v869, v819, v820);
																									v871 = bic_r(v853, v156);
																									v872 = any(&v871);
																									if v872 {
																										v876 = bsl_r(v871, add_r(v819, splat(1u32 as u32)), v819);
																										(v818, v819, v820) = (v871, v876, v870);
																										continue 'l128;
																									} else {
																										v823 = v870;
																										break 'b136;
																									}
																								} else {
																									v823 = v820;
																									break 'b136;
																								}
																							} else {
																								v823 = v820;
																								break 'b136;
																							}
																						}
																						'b141: {
																							v824 = add_r(v756, splat(44u32 as u32));
																							{ let i = words2(v824); stj_u32(v798, v823, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v828 = ceq_r(v823, splat(4294967295u32 as u32));
																							v829 = ceq_r(v787, splat(0u32 as u32));
																							v831 = and_r(v828, v829);
																							v832 = and_r(v798, v831);
																							v834 = bsl_r(v832, add_r(v735, splat(1u32 as u32)), v735);
																							v835 = add_r(v756, splat(28u32 as u32));
																							v837 = add64(splat64(v180 as u64), cat_w(v835, R([vdupq_n_u32(0); 2])));
																							v838 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v798, v835), 1);
																							v840 = cgt_r(v838, v736);
																							v841 = and_r(v798, v840);
																							v842 = ld_u32(base_on(&v841, 0u64.wrapping_add((v180 as u64))), ix_on(v841, v835), 1);
																							v843 = bsl_r(v841, v842, v736);
																							v844 = v829;
																							v845 = and_r(v798, v844);
																							v846 = bic_r(v798, v844);
																							v847 = any(&v845);
																							if v847 {
																								v880 = bsl_r(v845, add_r(v737, splat(1u32 as u32)), v737);
																								v882 = add_r(splat(v189 as u32), mul_r(splat(4u32 as u32), v737));
																								{ let i = words2(v882); stj_u32(v845, v751, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v888 = v880;
																								break 'b141;
																							} else {
																								v888 = v737;
																								break 'b141;
																							}
																						}
																						'b146: {
																							v889 = any(&v846);
																							if v889 {
																								'b147: {
																									v892 = ceq_r(v787, splat(1u32 as u32));
																									v893 = and_r(v846, v892);
																									v894 = bic_r(v846, v892);
																									v895 = any(&v893);
																									if v895 {
																										v904 = bsl_r(v893, add_r(v738, splat(1u32 as u32)), v738);
																										v906 = add_r(v607, mul_r(splat(4u32 as u32), v738));
																										{ let i = words2(v906); stj_u32(v893, v751, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v912 = v904;
																										break 'b147;
																									} else {
																										v912 = v738;
																										break 'b147;
																									}
																								}
																								v913 = any(&v894);
																								if v913 {
																									'b160: {
																										v915 = ceq_r(v787, splat(2u32 as u32));
																										v916 = v915;
																										v917 = and_r(v894, v916);
																										v918 = any(&v917);
																										if v918 {
																											'b165: {
																												v921 = add_r(v761, splat(4u32 as u32));
																												v924 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v917, v921), 1);
																												v925 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v917, v801), 1);
																												v926 = ceq_r(v924, v925);
																												v927 = v926;
																												v928 = bic_r(v917, v927);
																												v929 = any(&v928);
																												if v929 {
																													v938 = (words2(v924)[first(&v928)] as u32);
																													v939 = (words2(v925)[first(&v928)] as u32);
																													v940 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v928, v180, v181, v187, v938, v939);
																													v941 = bsl_r(v928, splat(if v940 { u32::MAX } else { 0 }), v926);
																													v944 = v941;
																													break 'b165;
																												} else {
																													v944 = v926;
																													break 'b165;
																												}
																											}
																											v945 = bsl_r(v917, v944, v915);
																											v932 = v945;
																											break 'b160;
																										} else {
																											v932 = v915;
																											break 'b160;
																										}
																									}
																									'b169: {
																										v933 = v932;
																										v934 = and_r(v894, v933);
																										v935 = bic_r(v894, v933);
																										v936 = any(&v934);
																										if v936 {
																											v948 = bsl_r(v934, add_r(v739, splat(1u32 as u32)), v739);
																											v950 = add_r(v609, mul_r(splat(4u32 as u32), v739));
																											{ let i = words2(v950); stj_u32(v934, v751, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v956 = v948;
																											break 'b169;
																										} else {
																											v956 = v739;
																											break 'b169;
																										}
																									}
																									v957 = any(&v935);
																									if v957 {
																										'b176: {
																											v959 = and_r(v935, v916);
																											v960 = bic_r(v935, v916);
																											v961 = any(&v959);
																											if v961 {
																												v965 = bsl_r(v959, add_r(v740, splat(1u32 as u32)), v740);
																												v967 = add_r(v609, mul_r(splat(4u32 as u32), v740));
																												{ let i = words2(v967); stj_u32(v959, v751, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v973 = v965;
																												break 'b176;
																											} else {
																												v973 = v740;
																												break 'b176;
																											}
																										}
																										v974 = any(&v960);
																										if v974 {
																											v977 = bsl_r(v960, add_r(v741, splat(1u32 as u32)), v741);
																											v979 = add_r(v611, mul_r(splat(4u32 as u32), v741));
																											{ let i = words2(v979); stj_u32(v960, v751, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v898, v899, v900, v901) = (v912, v956, v973, v977);
																											break 'b146;
																										} else {
																											(v898, v899, v900, v901) = (v912, v956, v973, v741);
																											break 'b146;
																										}
																									} else {
																										(v898, v899, v900, v901) = (v912, v956, v740, v741);
																										break 'b146;
																									}
																								} else {
																									(v898, v899, v900, v901) = (v912, v739, v740, v741);
																									break 'b146;
																								}
																							} else {
																								(v898, v899, v900, v901) = (v738, v739, v740, v741);
																								break 'b146;
																							}
																						}
																						(v985, v986, v987, v988) = (v798, splat(0u32 as u32), v761, v742);
																						'l148: loop {
																							'b157: {
																								v989 = any(&v985);
																								if v989 {
																									v995 = clt_r(v986, v760);
																									v996 = and_r(v985, v995);
																									v997 = any(&v996);
																									if v997 {
																										'b168: {
																											v1002 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v996, v987), 1);
																											v1003 = add_r(v987, splat(4u32 as u32));
																											v1006 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v996, v1003), 1);
																											v1007 = add_r(v987, splat(8u32 as u32));
																											v1010 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v996, v1007), 1);
																											v1011 = add_r(v987, splat(12u32 as u32));
																											v1014 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v996, v1011), 1);
																											v1015 = add_r(v987, splat(28u32 as u32));
																											v1018 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v996, v1015), 1);
																											v1019 = cne_r(v1002, splat(5u32 as u32));
																											v1021 = and_r(v1019, cne_r(v1002, splat(7u32 as u32)));
																											v1024 = and_r(v1021, ceq_r(and_r(v1014, splat(255u32 as u32)), splat(255u32 as u32)));
																											v1026 = and_r(v1024, cne_r(v1018, splat(0u32 as u32)));
																											v1027 = v1026;
																											v1028 = and_r(v996, v1027);
																											v1029 = any(&v1028);
																											if v1029 {
																												v1033 = orr_r(v1010, R(core::array::from_fn(|r| vshlq_u32(v1018.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v1034 = (words2(v1006)[first(&v1028)] as u32);
																												v1035 = (words2(v1033)[first(&v1028)] as u32);
																												v1036 = i73945fe00172c21e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1028, v180, v183, v185, v1034, v1035);
																												v1037 = bsl_r(v1028, splat(if v1036 { u32::MAX } else { 0 }), v1026);
																												v1040 = v1037;
																												break 'b168;
																											} else {
																												v1040 = v1026;
																												break 'b168;
																											}
																										}
																										v1041 = v1040;
																										v1042 = and_r(v996, v1041);
																										v1044 = bsl_r(v1042, add_r(v988, splat(1u32 as u32)), v988);
																										v1049 = bsl_r(v996, add_r(v987, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1010)))), v987);
																										v1050 = bic_r(v996, v156);
																										v1051 = any(&v1050);
																										if v1051 {
																											v1054 = bsl_r(v1050, add_r(v986, splat(1u32 as u32)), v986);
																											(v985, v986, v987, v988) = (v1050, v1054, v1049, v1044);
																											continue 'l148;
																										} else {
																											(v991, v992) = (v1049, v1044);
																											break 'b157;
																										}
																									} else {
																										(v991, v992) = (v987, v988);
																										break 'b157;
																									}
																								} else {
																									(v991, v992) = (v987, v988);
																									break 'b157;
																								}
																							}
																							if v715 {
																								v1057 = add_r(v991, splat(12u32 as u32));
																								v1059 = add64(splat64(v180 as u64), cat_w(v1057, R([vdupq_n_u32(0); 2])));
																								v1060 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v798, v1057), 1);
																								{ let i = words2(v1057); stj_u32(v798, orr_r(v1060, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v807, v808, v809, v810, v811, v812, v813, v814) = (v834, v843, v888, v898, v899, v900, v901, v992);
																								break 'b129;
																							} else {
																								(v807, v808, v809, v810, v811, v812, v813, v814) = (v834, v843, v888, v898, v899, v900, v901, v992);
																								break 'b129;
																							}
																						}
																					}
																				} else {
																					(v807, v808, v809, v810, v811, v812, v813, v814) = (v735, v736, v737, v738, v739, v740, v741, v742);
																					break 'b129;
																				}
																			}
																			v815 = bic_r(v747, v156);
																			v816 = any(&v815);
																			if v816 {
																				v1066 = bsl_r(v815, add_r(v732, splat(1u32 as u32)), v732);
																				(v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v815, v1066, v787, v786, v807, v808, v809, v810, v811, v812, v813, v814);
																				continue 'l107;
																			} else {
																				(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v787, v786, v807, v808, v809, v810, v811, v812, v813, v814);
																				break 'b108;
																			}
																		} else {
																			(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v733, v734, v735, v736, v737, v738, v739, v740, v741, v742);
																			break 'b108;
																		}
																	} else {
																		(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v733, v734, v735, v736, v737, v738, v739, v740, v741, v742);
																		break 'b108;
																	}
																}
															} else {
																(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v622, v623, v624, v625, v626, v627, v628, v629, v630, v631);
																break 'b108;
															}
														}
														v728 = bic_r(v644, v156);
														v729 = any(&v728);
														if v729 {
															v1070 = bsl_r(v728, add_r(v615, splat(1u32 as u32)), v615);
															(v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631) = (v728, v1070, v704, v705, v706, v707, v708, v709, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727);
															continue 'l77;
														} else {
															(v634, v635, v636, v637, v638, v639, v640) = (v727, v704, v721, v720, v707, v708, v709);
															break 'b88;
														}
													} else {
														(v634, v635, v636, v637, v638, v639, v640) = (v631, v616, v625, v624, v619, v620, v621);
														break 'b88;
													}
												} else {
													(v634, v635, v636, v637, v638, v639, v640) = (v631, v616, v625, v624, v619, v620, v621);
													break 'b88;
												}
											}
											if v158 {
												'b103: {
													(((v180.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words2(v634)[last(&v157)] as u32));
													(((v180.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v635)[last(&v157)] as u32));
													(((v180.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v636)[last(&v157)] as u32));
													(((v180.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v427)[last(&v157)] as u32));
													(((v188 as u64)) as *mut u32).write_unaligned(v189);
													(((v180.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v428)[last(&v157)] as u32));
													(((v180.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v607)[last(&v157)] as u32));
													(((v180.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v429)[last(&v157)] as u32));
													(((v180.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v609)[last(&v157)] as u32));
													(((v180.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v431)[last(&v157)] as u32));
													(((v180.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v611)[last(&v157)] as u32));
													(((v180.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v637)[last(&v157)] as u32));
													(((v180.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v430)[last(&v157)] as u32));
													v1099 = cne_r(v638, splat(0u32 as u32));
													v1100 = and_r(v157, v1099);
													v1101 = any(&v1100);
													if v1101 {
														(((v180.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v638)[last(&v1100)] as u32));
														(((v180.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v639)[last(&v1100)] as i32));
														(((v180.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v640)[last(&v1100)] as u32));
														break 'b103;
													} else {
														break 'b103;
													}
												}
												v1112 = v119.wrapping_add(408u64);
												v1114 = (((v180.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1112 as u64)) as *mut u32).write_unaligned(v1114.wrapping_sub(320u32));
												v1118 = cne_r(v635, splat(0u32 as u32));
												v1119 = and_r(v157, v1118);
												v1120 = any(&v1119);
												if v1120 {
													v1122 = v119.wrapping_add(360u64);
													(((v1122 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v638))[last(&v1119)] as u32));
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

/// `merge_encsum_items_inner`, called.
pub(super) unsafe fn i4d9d1105cf9fa6f2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = i22a1206011a6555e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_cmp_at`, called.
pub(super) unsafe fn i4de06c7d338002b3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(184u64 as u64));
			v14 = lda_u64(v13, v0);
			v16 = lda_u32(add64(a0, splat64(336u64 as u64)), v0);
			v21 = lda_u32(add64(v14, cat_w(add_r(v16, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v0);
			v22 = ie234bb2793f9fd8d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, v13, v21, a2);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i88e14c781f2b050d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `wave_retract_scan_items`'s chunk of every lane.
pub(super) unsafe fn i4e0c715567e218e8(cx: Cx) {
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
	i880affb6adefc907(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_seal`'s chunk of every lane.
pub(super) unsafe fn i4e2e5fcf50de0072(cx: Cx) {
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
	i9a5a24413f0c222d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_rel_get`, called.
pub(super) unsafe fn i4e3e239e65b9109c(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v119: R<4>;
	'b4: {
		v3 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 2]);
		v18 = (a4 as u32);
		v22 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v22 != 0u64)) as i32)) != (0i64 as i32))) {
			(v38, v39, v40, v41, v42, v43, v44, v45) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), splat(0u32 as u32), v13);
			'l3: loop {
				'b7: {
					v46 = add_r(v39, splat(8u32 as u32));
					v49 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v46), 1);
					v50 = add_r(v39, splat(144u32 as u32));
					v53 = ld_u64(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v50), 1);
					v54 = bsl_w(v38, v53, v40);
					v56 = and_r(clt_r(a2, v49), splat(1));
					v63 = cne_r(and_r(and_r(v56, and_r(ne64(v54, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v64 = and_r(v38, v63);
					v65 = bic_r(v38, v63);
					v66 = any(&v64);
					if v66 {
						v68 = add_r(v39, splat(4u32 as u32));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v68), 1);
						v74 = cne_r(and_r(v71, splat(64u32 as u32)), splat(0u32 as u32));
						v75 = and_r(v64, v74);
						v76 = bic_r(v64, v74);
						v78 = bsl_r(v76, v39, bsl_r(v75, splat(v18 as u32), v41));
						v80 = add_r(v78, (lo::<2, 4>(v54)));
						v81 = add_r(v39, splat(152u32 as u32));
						v84 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v81), 1);
						v85 = add_r(v39, splat(160u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v85), 1);
						v90 = and_r(ne64(v84, splat64(0u64 as u64)), splat(1));
						v94 = and_r(and_r(v90, and_r(clt_r(a2, v88), splat(1))), splat(0xff));
						v96 = add_r(v39, (lo::<2, 4>(v84)));
						v99 = cne_r(v94, splat((0i64 as i32) as u32));
						v100 = and_r(v64, v99);
						v101 = bic_r(v64, v99);
						v103 = bsl_r(v101, v80, bsl_r(v100, v96, v42));
						v104 = bsl_r(v64, v103, v39);
						(v107, v108, v109) = (v104, v78, v103);
						break 'b7;
					} else {
						(v107, v108, v109) = (v39, v41, v42);
						break 'b7;
					}
				}
				v110 = bsl_r(v65, v107, v43);
				v111 = bsl_r(v65, v49, v44);
				v112 = orr_r(v45, v65);
				v113 = bic_r(v38, v112);
				v114 = any(&v113);
				if v114 {
					(v38, v39, v40, v41, v42, v43, v44, v45) = (v113, v107, v54, v108, v109, v110, v111, v112);
					continue 'l3;
				} else {
					v117 = sub_r(a2, v111);
					v119 = icb647396daed0255(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v110, splat(40u32 as u32)), v117, a3);
					v36 = v119;
					break 'b4;
				}
			}
		} else {
			v31 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = sub_r(a2, splat(v31 as u32));
			v34 = i38ba5c14884cd26d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v32, a3);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

