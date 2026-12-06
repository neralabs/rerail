//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_xprobe`, called.
pub(super) unsafe fn ic96fc9a8db71bb57(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: bool;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v107: R<4>;
	let mut v111: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: bool;
	let mut v103: u32;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	v2 = k;
	(v15, v16, v17, v18, v19, v20, v21) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v15);
			if v22 {
				v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v15);
				v42 = lda_u32(add64(v38, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v15);
				v43 = clt_r(splat(v16 as u32), v42);
				v46 = and_r(v43, clt_r(v17, splat(2u32 as u32)));
				v47 = and_r(v15, v46);
				v48 = any(&v47);
				if v48 {
					'b11: {
						v52 = lda_u64(add64(a0, splat64(184u64 as u64)), v47);
						v53 = id34828185720a773(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v47, v52, a2, splat(v16 as u32));
						v54 = ceq_r(v53, splat(4294967295u32 as u32));
						v55 = v54;
						v56 = bic_r(v47, v55);
						v57 = any(&v56);
						if v57 {
							v60 = i11adf7ef2aa4dd01(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v56, a0, a1, v16);
							v62 = bsl_r(v56, ceq_r(v60, R([vdupq_n_u32(0); 2])), v54);
							v65 = v62;
							break 'b11;
						} else {
							v65 = v54;
							break 'b11;
						}
					}
					'b17: {
						v66 = v65;
						v67 = and_r(v47, v66);
						v68 = bic_r(v47, v67);
						v69 = any(&v68);
						if v69 {
							'b18: {
								v72 = ceq_r(v17, splat(0u32 as u32));
								v73 = and_r(v68, v72);
								v74 = bic_r(v68, v72);
								v75 = any(&v73);
								if v75 {
									v84 = bsl_r(v73, v53, v18);
									v85 = i387d26e51c97a3f3(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v73, a0, a1, v16);
									v86 = bsl_w(v73, v85, v19);
									(v89, v90) = (v84, v86);
									break 'b18;
								} else {
									(v89, v90) = (v18, v19);
									break 'b18;
								}
							}
							'b23: {
								v91 = any(&v74);
								if v91 {
									v93 = bsl_r(v74, v53, v20);
									v94 = i387d26e51c97a3f3(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v74, a0, a1, v16);
									v95 = bsl_w(v74, v94, v21);
									(v98, v99) = (v93, v95);
									break 'b23;
								} else {
									(v98, v99) = (v20, v21);
									break 'b23;
								}
							}
							v101 = bsl_r(v68, add_r(v17, splat(1u32 as u32)), v17);
							(v78, v79, v80, v81, v82) = (v101, v89, v90, v98, v99);
							break 'b17;
						} else {
							(v78, v79, v80, v81, v82) = (v17, v18, v19, v20, v21);
							break 'b17;
						}
					}
					if v48 {
						v103 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18, v19, v20, v21) = (v47, v103, v78, v79, v80, v81, v82);
						continue 'l1;
					} else {
						(v24, v25, v26, v27, v28) = (v78, v79, v81, v80, v82);
						break 'b6;
					}
				} else {
					(v24, v25, v26, v27, v28) = (v17, v18, v20, v19, v21);
					break 'b6;
				}
			} else {
				(v24, v25, v26, v27, v28) = (v17, v18, v20, v19, v21);
				break 'b6;
			}
		}
		'b12: {
			v29 = fla((cx.fp as u64).wrapping_add(11264), 368);
			v30 = fla((cx.fp as u64).wrapping_add(23040), 368);
			v31 = (l64(a0)[first(&v2) & 7] as u64);
			v33 = eq64(a0, splat64(v31 as u64));
			v34 = bic_r(v2, v33);
			v35 = any(&v34);
			if v35 {
				i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, a0, a3);
				v107 = fla((cx.fp as u64).wrapping_add(64512), 368);
				cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(64512), &v2, 368);
				break 'b12;
			} else {
				ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, v31, a3);
				v111 = fla((cx.fp as u64).wrapping_add(64512), 368);
				cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(64512), &v2, 368);
				break 'b12;
			}
		}
		cpyb((cx.fp as u64).wrapping_add(11264), (cx.fp as u64).wrapping_add(23040), &v2, 368);
		v115 = fla((cx.fp as u64).wrapping_add(11568), 368);
		{ let i = words2(iota(0)); stj_u32(v2, v24, |j| (((cx.fp as u64).wrapping_add(11568)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v117 = fla((cx.fp as u64).wrapping_add(11544), 368);
		v118 = cat_w(v25, R([vdupq_n_u32(0); 2]));
		{ let i = words2(iota(0)); stj_u64(v2, orr_r(v118, shl64(cat_w(v26, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11544)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v123 = fla((cx.fp as u64).wrapping_add(11528), 368);
		{ let i = words2(iota(0)); stj_u64(v2, v27, |j| (((cx.fp as u64).wrapping_add(11528)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v125 = fla((cx.fp as u64).wrapping_add(11536), 368);
		{ let i = words2(iota(0)); stj_u64(v2, v28, |j| (((cx.fp as u64).wrapping_add(11536)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v127 = fla((cx.fp as u64).wrapping_add(34816), 368);
		cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(11264), &v2, 368);
		return ;
	}
}

/// `consolidate_digests_inner`, called.
pub(super) unsafe fn ic971b95f48567039(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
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
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v118: R<2>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v122 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i98b1f216b959aaa6(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v52, v66, v69, true);
			v124 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v6, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v6, 216);
			v128 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v52, v131);
			v133 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v132, v128);
			v135 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v6, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v52, v138);
			v140 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v52, v142);
			v144 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v6, 64);
			v146 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v6);
			v149 = fla((cx.fp as u64).wrapping_add(42496), 104);
			i5d46a516a578dc24(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, splat64(v143 as u64), v121, v148);
			v151 = fla((cx.fp as u64).wrapping_add(72704), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(72704), &v6, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v6, 104);
			i1e0aa53d8eb2326b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v121, v129, v140, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `probe_none`, called.
pub(super) unsafe fn ic978fda851c43683(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 368);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 368), [(a0 as u64); 8], &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6196), 368);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6200), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6204), 368);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6192), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6208), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6212), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6216), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6220), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6224), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6228), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6228)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6240), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6240)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6248), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6248)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6064), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6184), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6188), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6152), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(6160), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(6168), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(6176), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v51 = fla((cx.fp as u64).wrapping_add(17920), 368);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(5888), &v3, 368);
	return ;
}

/// `wave_join_count_inner`, called.
pub(super) unsafe fn ic97e931066423eb7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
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
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v167: u32;
	let mut v171: R<2>;
	let mut v173: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v11, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v11, v103);
		v105 = bic_r(v11, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = i10baac677206cb9f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v119, v125, v122, v86, v126, 2u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (cx.fp as u64).wrapping_add(20736);
				v137 = v72.wrapping_add(24u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v138);
				v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v142 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v141);
				v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v149 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v148);
				v150 = (cx.fp as u64).wrapping_add(22528);
				i61c823f52504b3f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v72, v139, v142, 8u32, v144, v146, v149);
				v152 = (cx.fp as u64).wrapping_add(28672);
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 56);
				core::ptr::copy((v150 as u64) as *const u8, (v136 as u64) as *mut u8, 56);
				v156 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v157 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v156);
				v159 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v160 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v159);
				v161 = (((v123 as u64)) as *const u32).read_unaligned();
				v162 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v161);
				v163 = (((v137 as u64)) as *const u32).read_unaligned();
				v164 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v163);
				v165 = i9955b893aff9d547(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v119, v157, v160, v162, v164, v136, v122, v86, v127, 2u32);
				v167 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v167 as u32), v86), splat(3u32 as u32))));
				v173 = add64(splat64(v122 as u64), cat_w(v171, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v171); stj_u32(v132, orr_r(splat(536870912u32 as u32), v165), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rel_seal`, called.
pub(super) unsafe fn ic988518b04cff925(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v38: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	'b3: {
		v1 = k;
		v16 = a0.wrapping_add(((a1 as u64))).wrapping_add(16u64);
		v17 = (a2 == 4294967295u32);
		if v17 {
			v21 = 0u32;
			break 'b3;
		} else {
			v21 = a2;
			break 'b3;
		}
	}
	'b6: {
		(((v16 as u64)) as *mut u16).write_unaligned(((v21 as u16)));
		v26 = a0.wrapping_add(((a1.wrapping_add(32u32) as u64)));
		if v17 {
			v30 = 0u32;
			break 'b6;
		} else {
			v30 = 1u32;
			break 'b6;
		}
	}
	(((v26 as u64)) as *mut u32).write_unaligned(v30);
	(((a0.wrapping_add(((a1.wrapping_add(36u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	v38 = a0.wrapping_add(((a1.wrapping_add(12u32) as u64)));
	v43 = (((a0.wrapping_add(((a1.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v43);
	v47 = a0.wrapping_add(((a1.wrapping_add(4u32) as u64)));
	v48 = (((v47 as u64)) as *const u32).read_unaligned();
	(((v47 as u64)) as *mut u32).write_unaligned(((v48 | 1u32)));
	return ;
}

/// `replace_rows_header_inner`, called.
pub(super) unsafe fn ic9bb2c7766499bb1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v116: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v152: u32;
	let mut v135: u32;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v158: u32;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = (((v55.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v52) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v6, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v6, v101);
		v103 = bic_r(v6, v102);
		v104 = any(&v103);
		if v104 {
			v116 = (((v73.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v116.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				'b17: {
					v122 = v70.wrapping_add(8u64);
					v123 = (((v122 as u64)) as *const u32).read_unaligned();
					v124 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, v54, v123);
					v126 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v127 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, v54, v126);
					v129 = (((v73.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v132 = v127.wrapping_add(((((v129 as u32)) as u64)));
					if v104 {
						v152 = 128u32.checked_div(4u32).unwrap_or(0);
						if ((0u32 < v152)) {
							v135 = 0u32;
							'l18: loop {
								v138 = (344u32.wrapping_add(4u32.wrapping_mul(v135)) as u64);
								v139 = v124.wrapping_add(v138);
								v141 = (((v132.wrapping_add(v138) as u64)) as *const u32).read_unaligned();
								(((v139 as u64)) as *mut u32).write_unaligned(v141);
								if v104 {
									v158 = v135.wrapping_add(1u32);
									if v104 {
										if ((v158 < v152)) {
											v135 = v158;
											continue 'l18;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				v144 = (((v122 as u64)) as *const u32).read_unaligned();
				v145 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, v54, v144);
				v146 = (((v122 as u64)) as *const u32).read_unaligned();
				v147 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, v61, v146);
				v149 = (((v147.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i0cd2b90c09356527(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, v145, v149);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `intern_scan_inner`, called.
pub(super) unsafe fn ic9dab963d64d0677(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v12: R<2>;
	let mut v56: bool;
	let mut v57: u32;
	let mut v69: u64;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v132: R<2>;
	let mut v129: u32;
	let mut v130: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v145: R<2>;
	let mut v141: u32;
	let mut v143: R<2>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u64;
	let mut v162: u64;
	let mut v164: u32;
	let mut v166: u64;
	let mut v168: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v190: u64;
	let mut v192: R<4>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v219: R<2>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v228: R<4>;
	let mut v229: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v240: u64;
	let mut v244: u64;
	let mut v246: R<2>;
	let mut v247: u32;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v146: R<2>;
	let mut v253: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v262: u64;
	let mut v264: u32;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<4>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v293: R<4>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v661: u64;
	let mut v662: u32;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v319: R<4>;
	let mut v320: R<4>;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v326: R<4>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v338: R<4>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v346: R<4>;
	let mut v347: R<2>;
	let mut v351: R<2>;
	let mut v352: u32;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v356: R<2>;
	let mut v373: u32;
	let mut v376: u64;
	let mut v377: u32;
	let mut v378: bool;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v385: u32;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v413: R<4>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v418: R<2>;
	let mut v419: R<4>;
	let mut v420: R<2>;
	let mut v421: R<4>;
	let mut v423: R<4>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v432: R<4>;
	let mut v433: R<2>;
	let mut v437: R<2>;
	let mut v439: R<4>;
	let mut v440: R<2>;
	let mut v444: R<2>;
	let mut v446: R<4>;
	let mut v447: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v395: u32;
	let mut v396: R<4>;
	let mut v398: R<4>;
	let mut v400: R<4>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v478: R<2>;
	let mut v479: R<4>;
	let mut v482: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<4>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v511: bool;
	let mut v497: R<2>;
	let mut v499: u32;
	let mut v500: R<4>;
	let mut v502: u32;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v410: u32;
	let mut v562: R<4>;
	let mut v563: R<4>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: bool;
	let mut v513: R<2>;
	let mut v601: u32;
	let mut v602: u32;
	let mut v603: u32;
	let mut v604: u32;
	let mut v605: R<2>;
	let mut v606: u32;
	let mut v576: R<2>;
	let mut v577: u32;
	let mut v578: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: u32;
	let mut v519: R<2>;
	let mut v520: R<4>;
	let mut v523: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v532: R<4>;
	let mut v533: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v543: R<4>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v553: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: bool;
	let mut v579: bool;
	let mut v617: R<4>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v627: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v630: R<4>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v646: R<2>;
	let mut v588: R<2>;
	let mut v590: R<4>;
	let mut v591: R<2>;
	let mut v592: u32;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v650: R<2>;
	let mut v654: R<2>;
	let mut v657: R<4>;
	let mut v658: R<2>;
	let mut v598: u32;
	v12 = k;
	v56 = false;
	v57 = 0u32;
	v69 = 0u64;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (cx.fp as u64).wrapping_add(8704);
	v81 = (cx.fp as u64).wrapping_add(14336);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v83 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v83 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	core::ptr::copy((v81 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v86 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, a5, a3, a29);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, a5, a3, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v106 = a29.wrapping_sub(v90);
			v108 = ceq_r(a30, splat(0u32 as u32));
			v109 = and_r(v12, v108);
			v110 = any(&v109);
			if v110 {
				'b8: {
					v112 = a27.wrapping_add(0u64);
					v117 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v118 = (v106 >= v117);
					if v118 {
						v132 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v129 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v130 = (v129 != 0u32);
							if v130 {
								v145 = splat(if v130 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v141 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v143 = bsl_r(v109, splat(if ((v141 != 0u32)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
								v145 = v143;
								break 'b13;
							}
						}
						v146 = bsl_r(v109, v145, splat(if v118 { u32::MAX } else { 0 }));
						v132 = v146;
						break 'b8;
					}
				}
				v133 = v132;
				v134 = bic_r(v109, v133);
				v136 = (words2(bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)))[first(&v109) & 7] as u32);
				(((v112 as u64)) as *mut u32).write_unaligned(v136);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v123 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v124 = (v123 != 0u32);
		if v124 {
			return ;
		} else {
			v149 = fla((cx.fp as u64).wrapping_add(20992), 176);
			v150 = fla((cx.fp as u64).wrapping_add(26624), 176);
			i11b146967ff50a9a(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v80, v94, v97);
			v152 = fla((cx.fp as u64).wrapping_add(59392), 176);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(59392), &v12, 176);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(26624), &v12, 176);
			v155 = (cx.fp as u64).wrapping_add(32256);
			v157 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v158 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v80, v157);
			v159 = (cx.fp as u64).wrapping_add(46848);
			core::ptr::write_bytes((v159 as u64) as *mut u8, 0, 16);
			(((v159 as u64)) as *mut u64).write_unaligned(v158);
			v162 = (cx.fp as u64).wrapping_add(46856);
			v164 = (((v158.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v162 as u64)) as *mut u32).write_unaligned(v164);
			v166 = (cx.fp as u64).wrapping_add(47616);
			core::ptr::copy((v159 as u64) as *const u8, (v166 as u64) as *mut u8, 16);
			v168 = (cx.fp as u64).wrapping_add(32768);
			core::ptr::copy((v166 as u64) as *const u8, (v168 as u64) as *mut u8, 16);
			core::ptr::copy((v168 as u64) as *const u8, (v155 as u64) as *mut u8, 16);
			v172 = (((v168.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v174 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v175 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v80, v174);
			v177 = (((v94.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v178 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v80, v177);
			v179 = fla((cx.fp as u64).wrapping_add(21016), 176);
			v180 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v182 = lda_u32(add64(v180, splat64(332u64 as u64)), v12);
			v185 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64)) as *const u8, iota(0), 176);
			v186 = fla((cx.fp as u64).wrapping_add(34304), 24);
			v187 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v188 = sub_r(v182, splat(1u32 as u32));
			v189 = fla((cx.fp as u64).wrapping_add(35072), 24);
			v190 = (((cx.fp as u64).wrapping_add(21016).wrapping_add(first(&v12) as u64 * 176)) as *const u64).read_unaligned();
			i9cf0d7b4b7a4e42e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v190, v188);
			v192 = fla((cx.fp as u64).wrapping_add(49152), 24);
			cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(49152), &v12, 24);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35072), &v12, 24);
			v195 = ib1eb386ffc6afad2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, v186);
			v196 = i59a9b8b573961733(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v12, splat64(v155 as u64), v186, v195);
			v198 = ceq_r(v196, splat(4294967295u32 as u32));
			v199 = bic_r(v12, v198);
			v200 = bsl_r(v199, splat(0u32 as u32), v182);
			v201 = add_r(v200, splat(2u32 as u32));
			v203 = add_r(v201, mul_r(splat(2u32 as u32), v185));
			v204 = fla((cx.fp as u64).wrapping_add(46592), 16);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v12, 16);
			v206 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v207 = fla((cx.fp as u64).wrapping_add(46600), 16);
			v208 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v212 = lda_u32(add64(v206, cat_w(add_r(v208, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v12);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v12, 16);
			v214 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v215 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v219 = lda_u32(add64(v214, cat_w(add_r(v215, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v12);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v12, 16);
			v221 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v222 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v226 = lda_u32(add64(v221, cat_w(add_r(v222, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v12);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v12, 16);
			v228 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v229 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v233 = lda_u32(add64(v228, cat_w(add_r(v229, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v12);
			v236 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v233, splat(1u32 as u32)).0[r], vdupq_n_s32(-2)))), splat(3u32 as u32));
			v240 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v244 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v246, v247, v248, v249, v250, v251, v252) = (v12, 0u32, splat(if v56 { u32::MAX } else { 0 }), splat(if v56 { u32::MAX } else { 0 }), splat(v57 as u32), splat(v57 as u32), splat(v57 as u32));
			'l14: loop {
				'b19: {
					v253 = any(&v246);
					if v253 {
						v257 = clt_r(splat(v247 as u32), v203);
						v258 = and_r(v246, v257);
						v259 = any(&v258);
						if v259 {
							'b24: {
								v262 = i9cc15ecc6b90dfb2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, v149, v175, v200, v203, v247, v244, a30, a31, a27);
								v264 = (v262.wrapping_shr(32u64 as u32) as u32);
								v267 = clt_r(a30, splat(((v262 as u32)) as u32));
								v268 = and_r(v258, v267);
								v269 = bic_r(v258, v267);
								v271 = mul64(cat_w(a30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v273 = ld_u32(base_on(&v268, 0u64.wrapping_add((v244 as u64))), ix_on(v268, a30), 4);
								v274 = bsl_r(v269, splat(4294967295u32 as u32), v273);
								v275 = fla((cx.fp as u64).wrapping_add(38680), 32);
								{ let i = words2(iota(0)); stj_u8(v258, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38680)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v277 = bsl_r(v258, splat(if false { u32::MAX } else { 0 }), v248);
								v278 = fla((cx.fp as u64).wrapping_add(38681), 32);
								{ let i = words2(iota(0)); stj_u8(v258, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38681)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v280 = bsl_r(v258, splat(if false { u32::MAX } else { 0 }), v249);
								v281 = fla((cx.fp as u64).wrapping_add(38684), 32);
								{ let i = words2(iota(0)); stj_u32(v258, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(38684)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v283 = bsl_r(v258, splat(4294967295u32 as u32), v250);
								v285 = cne_r(v274, splat(4294967295u32 as u32));
								v286 = and_r(v258, v285);
								v287 = any(&v286);
								if v287 {
									v290 = fla((cx.fp as u64).wrapping_add(38656), 32);
									v291 = fla((cx.fp as u64).wrapping_add(39680), 32);
									i00ba93297d80fef4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v286, v149, v175, v178, v200, v274);
									v293 = fla((cx.fp as u64).wrapping_add(54272), 32);
									cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(54272), &v286, 32);
									cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(39680), &v286, 32);
									v297 = ld_u32(((cx.fp as u64).wrapping_add(39680).wrapping_add(8u64)) as *const u8, iota(0), 32);
									v299 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(39680).wrapping_add(24u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v301 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(39680).wrapping_add(25u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v303 = ld_u32(((cx.fp as u64).wrapping_add(39680).wrapping_add(28u64)) as *const u8, iota(0), 32);
									v304 = bsl_r(v286, v297, v251);
									v305 = bsl_r(v286, v299, v277);
									v306 = bsl_r(v286, v301, v280);
									v307 = bsl_r(v286, v303, v283);
									(v310, v311, v312, v313) = (v305, v306, v304, v307);
									break 'b24;
								} else {
									(v310, v311, v312, v313) = (v277, v280, v251, v283);
									break 'b24;
								}
							}
							'b27: {
								v314 = v310;
								v315 = and_r(v258, v314);
								v316 = bic_r(v258, v314);
								v317 = any(&v315);
								if v317 {
									v319 = fla((cx.fp as u64).wrapping_add(38656), 32);
									v320 = ib1eb386ffc6afad2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v315, v319);
									v323 = v320;
									break 'b27;
								} else {
									v323 = splat64(v69 as u64);
									break 'b27;
								}
							}
							'b30: {
								v324 = bsl_w(v316, splat64(0u64 as u64), v323);
								if v317 {
									v326 = fla((cx.fp as u64).wrapping_add(38656), 32);
									v327 = i59a9b8b573961733(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v315, splat64(v155 as u64), v326, v324);
									v330 = v327;
									break 'b30;
								} else {
									v330 = splat(v57 as u32);
									break 'b30;
								}
							}
							v331 = bsl_r(v316, splat(4294967295u32 as u32), v330);
							v332 = and_r(v310, v311);
							v333 = ceq_r(v331, splat(4294967295u32 as u32));
							v334 = and_r(v332, v333);
							v335 = mul_r(splat(2u32 as u32), a30);
							v338 = add64(splat64(a28 as u64), mul64(cat_w(v335, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v339 = v334;
							v340 = bic_r(v258, v339);
							{ let i = words2(v335); stj_u32(v258, bsl_r(v340, splat(4294967295u32 as u32), v274), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v343 = add_r(v335, splat(1u32 as u32));
							v346 = add64(splat64(a28 as u64), mul64(cat_w(v343, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v347 = lo::<2, 4>(v324);
							{ let i = words2(v343); stj_u32(v258, v347, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v351, v352, v353) = (v258, 0u32, splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v354 = any(&v351);
									if v354 {
										v365 = and_r(v334, clt_r(splat(v352 as u32), a30));
										v368 = and_r(v365, ceq_r(v353, splat(4294967295u32 as u32)));
										v369 = and_r(v351, v368);
										v370 = any(&v369);
										if v370 {
											'b41: {
												v373 = 2u32.wrapping_mul(v352);
												v376 = a28.wrapping_add((((v373 as u64)).wrapping_mul(4u64)));
												v377 = (((v376 as u64)) as *const u32).read_unaligned();
												v378 = (v377 != 4294967295u32);
												if v378 {
													v385 = (((a28.wrapping_add((((v373.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v387 = bsl_r(v369, ceq_r(splat(v385 as u32), v347), splat(if v378 { u32::MAX } else { 0 }));
													v390 = v387;
													break 'b41;
												} else {
													v390 = splat(if v378 { u32::MAX } else { 0 });
													break 'b41;
												}
											}
											'b47: {
												v391 = v390;
												v392 = and_r(v369, v391);
												v393 = any(&v392);
												if v393 {
													v395 = (((v376 as u64)) as *const u32).read_unaligned();
													v396 = fla((cx.fp as u64).wrapping_add(41984), 32);
													i00ba93297d80fef4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v392, v149, v175, v178, v200, splat(v395 as u32));
													v398 = fla((cx.fp as u64).wrapping_add(54272), 32);
													cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(54272), &v392, 32);
													v400 = fla((cx.fp as u64).wrapping_add(38656), 32);
													v401 = if474db75ffc7253d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v392, v396, v400);
													v402 = bsl_r(v392, v401, v390);
													v405 = v402;
													break 'b47;
												} else {
													v405 = v390;
													break 'b47;
												}
											}
											v406 = v405;
											v407 = and_r(v369, v406);
											v408 = bsl_r(v407, splat(v352 as u32), v353);
											if v370 {
												v410 = v352.wrapping_add(1u32);
												(v351, v352, v353) = (v369, v410, v408);
												continue 'l31;
											} else {
												v356 = v408;
												break 'b36;
											}
										} else {
											v356 = v353;
											break 'b36;
										}
									} else {
										v356 = v353;
										break 'b36;
									}
								}
								'b42: {
									v358 = and_r(v334, ceq_r(v356, splat(4294967295u32 as u32)));
									v359 = v358;
									v360 = and_r(v258, v359);
									v361 = bic_r(v258, v359);
									v362 = any(&v360);
									if v362 {
										v413 = fla((cx.fp as u64).wrapping_add(38656), 32);
										v414 = i4773ab774a6cd578(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v360, v413);
										v417 = v414;
										break 'b42;
									} else {
										v417 = splat(v57 as u32);
										break 'b42;
									}
								}
								'b49: {
									v418 = bsl_r(v361, splat(0u32 as u32), v417);
									v419 = fla((cx.fp as u64).wrapping_add(42240), 8);
									v420 = bsl_r(v361, splat(0u32 as u32), splat(1u32 as u32));
									v421 = fla((cx.fp as u64).wrapping_add(42496), 8);
									ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, v420, a30, a31, a27);
									v423 = fla((cx.fp as u64).wrapping_add(49664), 8);
									cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(49664), &v258, 8);
									cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(42496), &v258, 8);
									v426 = fla((cx.fp as u64).wrapping_add(42752), 8);
									v427 = fla((cx.fp as u64).wrapping_add(43008), 8);
									ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, v418, a30, a31, a27);
									cpyb((cx.fp as u64).wrapping_add(43008), (cx.fp as u64).wrapping_add(49664), &v258, 8);
									cpyb((cx.fp as u64).wrapping_add(42752), (cx.fp as u64).wrapping_add(43008), &v258, 8);
									cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v258, 16);
									v432 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
									v433 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
									v437 = lda_u32(add64(v432, cat_w(add_r(v433, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v258);
									cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v258, 16);
									v439 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
									v440 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
									v444 = lda_u32(add64(v439, cat_w(add_r(v440, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v258);
									cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v258, 16);
									v446 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
									v447 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
									v451 = lda_u32(add64(v446, cat_w(add_r(v447, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v258);
									v452 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v455 = and_r(v358, clt_r(add_r(v437, v452), v219));
									v456 = v455;
									v457 = and_r(v258, v456);
									v458 = ld_u32(((cx.fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v462 = and_r(v455, cle_r(add_r(add_r(v444, v458), v418), v226));
									v463 = v462;
									v464 = and_r(v258, v463);
									v465 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v469 = and_r(v462, clt_r(add_r(v451, v465), v236));
									v470 = and_r(v258, v469);
									v471 = any(&v470);
									if v471 {
										cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v470, 16);
										v474 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
										v475 = add_r(v474, splat(88u32 as u32));
										v478 = and_r(v475, splat(((!0u32)) as u32));
										v479 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
										v482 = lda_u32(add64(v479, cat_w(v475, R([vdupq_n_u32(0); 2]))), v470);
										v486 = add_r(add_r(v478, mul_r(v482, splat((1i64 as i32) as u32))), v444);
										v487 = ld_u32(((cx.fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
										v488 = add_r(v486, v487);
										v489 = fla((cx.fp as u64).wrapping_add(44800), 4);
										{ let i = words2(iota(0)); stj_u32(v470, v312, |j| (((cx.fp as u64).wrapping_add(44800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v508, v509, v510) = (v470, v252, v488);
										'l48: loop {
											'b58: {
												v511 = any(&v508);
												if v511 {
													v562 = fla((cx.fp as u64).wrapping_add(38656), 32);
													v563 = fla((cx.fp as u64).wrapping_add(45056), 4);
													v564 = i57b1956a00cd4f86(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v508, v562, v489, v563);
													v565 = bsl_r(v508, v564, v509);
													v566 = cne_r(v564, splat(0u32 as u32));
													v569 = and_r(v566, cne_r(v565, splat(4294967295u32 as u32)));
													v570 = and_r(v508, v569);
													v571 = any(&v570);
													if v571 {
														(v576, v577, v578) = (v570, 0u32, v510);
														'l60: loop {
															v579 = any(&v576);
															if v579 {
																v582 = clt_r(splat(v577 as u32), v565);
																v583 = and_r(v576, v582);
																v584 = any(&v583);
																if v584 {
																	v588 = bsl_r(v583, add_r(v578, splat(1u32 as u32)), v578);
																	v590 = add64(splat64(v172 as u64), cat_w(v578, R([vdupq_n_u32(0); 2])));
																	v591 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(45056)) as *const u32).add(4 * r))));
																	v592 = 8u32.wrapping_mul(v577);
																	{ let i = words2(v578); stj_u8(v583, and_r(R(core::array::from_fn(|r| vshlq_u32(v591.0[r], vdupq_n_s32(-(((v592 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v584 {
																		v598 = v577.wrapping_add(1u32);
																		(v576, v577, v578) = (v583, v598, v588);
																		continue 'l60;
																	} else {
																		(v508, v509, v510) = (v570, v565, v588);
																		continue 'l48;
																	}
																} else {
																	(v508, v509, v510) = (v570, v565, v578);
																	continue 'l48;
																}
															} else {
																(v508, v509, v510) = (v570, v565, v578);
																continue 'l48;
															}
														}
													} else {
														v513 = v565;
														break 'b58;
													}
												} else {
													v513 = v509;
													break 'b58;
												}
											}
											cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v470, 16);
											v515 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
											v516 = add_r(v515, splat(64u32 as u32));
											v517 = (!7u32);
											v519 = and_r(v516, splat(v517 as u32));
											v520 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
											v523 = lda_u32(add64(v520, cat_w(v516, R([vdupq_n_u32(0); 2]))), v470);
											v526 = add_r(v519, mul_r(v523, splat((8i64 as i32) as u32)));
											v527 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v530 = add_r(v526, mul_r(splat(8u32 as u32), add_r(v437, v527)));
											v532 = add64(splat64(v172 as u64), cat_w(v530, R([vdupq_n_u32(0); 2])));
											v533 = ld_u32(((cx.fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											{ let i = words2(v530); stj_u64(v470, cat_w(add_r(add_r(v444, v533), v418), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v155 as u64); 8], &v470, 16);
											v539 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
											v540 = add_r(v539, splat(72u32 as u32));
											v542 = and_r(v540, splat(v517 as u32));
											v543 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
											v546 = lda_u32(add64(v543, cat_w(v540, R([vdupq_n_u32(0); 2]))), v470);
											v549 = add_r(v542, mul_r(v546, splat((8i64 as i32) as u32)));
											v550 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v553 = add_r(v549, mul_r(splat(8u32 as u32), add_r(v437, v550)));
											{ let i = words2(v553); stj_u64(v470, v324, |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v557 = add_r(v212, v437);
											v558 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v560 = bsl_r(v470, add_r(v557, v558), splat(4294967295u32 as u32));
											(v493, v494) = (v560, v513);
											break 'b49;
										}
									} else {
										(v493, v494) = (splat(4294967295u32 as u32), v252);
										break 'b49;
									}
								}
								'b59: {
									{ let i = words2(a30); stj_u32(v258, v493, |j| ((0u64.wrapping_add((v240 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v497 = bic_r(v258, v469);
									v499 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, bsl_r(v497, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
									v500 = fla((cx.fp as u64).wrapping_add(44800), 4);
									v502 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, bsl_r(v497, splat(0u32 as u32), v418), a30, a31, a27);
									{ let i = words2(iota(0)); stj_u32(v258, splat(v502 as u32), |j| (((cx.fp as u64).wrapping_add(44800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v505 = and_r(v258, v108);
									v506 = any(&v505);
									if v506 {
										v601 = (words2(v212)[first(&v505) & 7] as u32);
										v602 = (words2(v437)[first(&v505) & 7] as u32);
										v603 = (words2(v451)[first(&v505) & 7] as u32);
										v604 = (words2(v444)[first(&v505) & 7] as u32);
										v605 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44800)) as *const u32).add(4 * r))));
										v606 = (((cx.fp as u64).wrapping_add(44800).wrapping_add(first(&v505) as u64 * 4)) as *const u32).read_unaligned();
										i2cf10de048dd8b84(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v505, v155, v601, v602, v499, v603, v604, v606);
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b67: {
									v613 = and_r(v310, cne_r(v313, splat(4294967295u32 as u32)));
									v614 = and_r(v258, v613);
									v615 = any(&v614);
									if v615 {
										'b70: {
											v617 = fla((cx.fp as u64).wrapping_add(45056), 4);
											{ let i = words2(iota(0)); stj_u32(v614, v331, |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v621 = and_r(ceq_r(v311, R([vdupq_n_u32(0); 2])), v333);
											v622 = and_r(v614, v621);
											v623 = bic_r(v614, v621);
											v624 = any(&v622);
											if v624 {
												v630 = fla((cx.fp as u64).wrapping_add(38656), 32);
												v631 = i59a9b8b573961733(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v622, splat64(v155 as u64), v630, v324);
												v632 = cne_r(v631, splat(4294967295u32 as u32));
												v633 = v632;
												v634 = and_r(v622, v633);
												v635 = add_r(v212, v437);
												v636 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
												v640 = and_r(v632, clt_r(v631, add_r(v635, v636)));
												v641 = bic_r(v622, v640);
												{ let i = words2(iota(0)); stj_u32(v622, bsl_r(v641, splat(0u32 as u32), v631), |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v646 = v631;
												break 'b70;
											} else {
												v646 = v494;
												break 'b70;
											}
										}
										v647 = and_r(v623, v359);
										v648 = bic_r(v623, v359);
										{ let i = words2(iota(0)); stj_u32(v647, v493, |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v650 = and_r(v648, v339);
										v654 = ld_u32(base_on(&v650, 0u64.wrapping_add((v240 as u64))), ix_on(v650, v356), 4);
										{ let i = words2(iota(0)); stj_u32(v650, v654, |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v657 = add64(splat64(v175 as u64), cat_w(v313, R([vdupq_n_u32(0); 2])));
										v658 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(45056)) as *const u32).add(4 * r))));
										{ let i = words2(v313); stj_u32(v614, v658, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v627 = v646;
										break 'b67;
									} else {
										v627 = v494;
										break 'b67;
									}
								}
								(v246, v247, v248, v249, v250, v251, v252) = (v258, v264, v310, v311, v313, v312, v627);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v110 {
					v661 = v105.wrapping_add(380u64);
					v662 = (((cx.fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64).wrapping_add(first(&v109) as u64 * 176)) as *const u32).read_unaligned();
					(((v661 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v662)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `merge_encruns`'s chunk of every lane.
pub(super) unsafe fn ica4dbe556bb4c2a2(cx: Cx) {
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
	i097ce2f6525e978b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_sketch_items`'s chunk of every lane.
pub(super) unsafe fn ica7e06d89766a4f7(cx: Cx) {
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
	ia9f94c5342efbb69(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `anti_rows_clear_items_n`, called.
pub(super) unsafe fn ica9268e55ebb0e84(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `wv_rhead`, called.
pub(super) unsafe fn icb199b1ea5b6300b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v22: u32;
	let mut v30: u32;
	let mut v39: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v46: bool;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v54: u32;
	let mut v56: u32;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v16 = 8u32.wrapping_mul(a1);
		v22 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v22 != 4294967295u32)) {
			v30 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v30;
			break 'b3;
		} else {
			'b6: {
				v32 = a0.wrapping_add(208u64);
				v33 = (cx.fp as u64).wrapping_add(10752);
				core::ptr::copy((v32 as u64) as *const u8, (v33 as u64) as *mut u8, 56);
				v35 = (cx.fp as u64).wrapping_add(10792);
				v36 = (((v35 as u64)) as *const u32).read_unaligned();
				v37 = (v36 <= 1u32);
				if v37 {
					v46 = v37;
					break 'b6;
				} else {
					v42 = (cx.fp as u64).wrapping_add(10796);
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v44 = (v43 == 2u32);
					v46 = v44;
					break 'b6;
				}
			}
			if ((!v46)) {
				v54 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v39 = v54;
				break 'b3;
			} else {
				v56 = ia02a34facaadfa56(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v15, a1, a2, a3);
				v39 = v56;
				break 'b3;
			}
		}
	}
	return v39;
}

/// `intern_made_scan`'s chunk of every lane.
pub(super) unsafe fn icb3dde9b7220d742(cx: Cx) {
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
	i185cd2e6397bbf70(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_vput`, called.
pub(super) unsafe fn icb40a9030cd3c6f8(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v13: R<2>;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v36: R<4>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v10); stj_u8(v22, and_r(lo::<2, 4>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v13); stj_u8(v2, and_r(lo::<2, 4>(v9), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return v14;
	}
}

/// `sk_atomic_register`, called.
pub(super) unsafe fn icb4a413ca2f6c61a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v9 = a0.wrapping_add(80u64);
	v11 = and_r(a1, splat(((!3u32)) as u32));
	v13 = add64(splat64(v9 as u64), cat_w(v11, R([vdupq_n_u32(0); 2])));
	v15 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v16 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v18, v19, v20) = (v0, v16, v7);
	'l1: loop {
		'b4: {
			v24 = cge_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), a2);
			v25 = and_r(v18, v24);
			v26 = orr_r(v20, v25);
			v27 = bic_r(v18, v26);
			v28 = any(&v27);
			if v28 {
				v32 = and_r(v19, mvn_r(R(core::array::from_fn(|r| vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))));
				v35 = { let a = at(0u64.wrapping_add((v9 as u64)), v11, 1); let xs = words2(v19); let ys = words2(orr_r(v32, R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))))))); let b = bits(&v27); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v37 = ceq_r(v35, v19);
				v38 = and_r(v27, v37);
				v39 = orr_r(v26, v38);
				v40 = bic_r(v27, v39);
				v41 = bsl_r(v40, v35, v19);
				(v44, v45) = (v39, v41);
				break 'b4;
			} else {
				(v44, v45) = (v26, v19);
				break 'b4;
			}
		}
		v46 = bic_r(v18, v44);
		v47 = any(&v46);
		if v47 {
			(v18, v19, v20) = (v46, v45, v44);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `wv_hole`, called.
pub(super) unsafe fn icb77ad32ed57b174(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v38: R<4>;
	let mut v44: u32;
	let mut v47: u32;
	v1 = k;
	v9 = (l64(a0)[first(&v1) & 7] as u64);
	v11 = eq64(a0, splat64(v9 as u64));
	v12 = bic_r(v1, v11);
	v13 = any(&v12);
	if v13 {
		v15 = add64(a0, splat64(324u64 as u64));
		v16 = lda_u32(v15, v1);
		v17 = lda_u32(v15, v1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v17, a1), splat(0u32 as u32))));
		(v25, v26) = (v1, 0u32);
		'l3: loop {
			v27 = any(&v25);
			if v27 {
				v30 = clt_r(splat(v26 as u32), v16);
				v31 = and_r(v25, v30);
				v32 = any(&v31);
				if v32 {
					'b10: {
						v38 = add64(a0, cat_w(add_r(v21, splat(4u32.wrapping_mul(v26) as u32)), R([vdupq_n_u32(0); 2])));
						if ((v26 == 0u32)) {
							v44 = 4294967295u32;
							break 'b10;
						} else {
							v44 = 0u32;
							break 'b10;
						}
					}
					sta_u32(v38, v31, splat(v44 as u32));
					if v32 {
						v47 = v26.wrapping_add(1u32);
						(v25, v26) = (v31, v47);
						continue 'l3;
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
	} else {
		i4ed3cb8df0583ca6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1);
		return ;
	}
}

/// `wave_head_claim_inner`, called.
pub(super) unsafe fn icba748a5ffaa905d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v17: R<2>;
	let mut v48: R<2>;
	let mut v60: bool;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v132: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: u32;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v185: u32;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v203: u32;
	let mut v204: u32;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: R<2>;
	let mut v228: R<4>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v333: u64;
	let mut v336: R<2>;
	let mut v338: R<4>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v344: bool;
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v257: u32;
	let mut v259: u32;
	let mut v260: u32;
	let mut v262: R<2>;
	let mut v271: R<2>;
	let mut v272: u32;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v350: u32;
	let mut v353: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v363: R<2>;
	let mut v273: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v369: u64;
	let mut v372: R<2>;
	let mut v374: R<4>;
	let mut v375: R<4>;
	let mut v378: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v511: u32;
	let mut v515: R<2>;
	let mut v288: u32;
	let mut v289: R<2>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v298: u32;
	let mut v319: u32;
	let mut v396: R<4>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v409: bool;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v423: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: bool;
	let mut v426: R<4>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v424: bool;
	let mut v486: R<2>;
	let mut v489: R<2>;
	let mut v490: R<4>;
	let mut v495: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v505: R<2>;
	let mut v508: R<2>;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v509: R<2>;
	let mut v450: R<4>;
	let mut v452: R<4>;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v461: R<2>;
	let mut v462: R<4>;
	let mut v464: R<2>;
	let mut v466: R<4>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v60 = false;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	v77 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(50688);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v17, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v17, v121);
		v123 = bic_r(v17, v122);
		v124 = any(&v123);
		if v124 {
			v136 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v137 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v151);
			v153 = v149.wrapping_add(324u64);
			v154 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v154 as u32), v104), splat(3u32 as u32))));
			v161 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v123, v158), 1);
			v164 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v165 = and_r(v123, v164);
			v166 = orr_r(v122, v165);
			v167 = bic_r(v123, v166);
			v168 = any(&v167);
			if v168 {
				'b17: {
					v171 = (((v93 as u64)) as *const u32).read_unaligned();
					v173 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v174 = i5f7fbb290d92393d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v146, v149, v104, v171);
					v175 = (((v153 as u64)) as *const u32).read_unaligned();
					v179 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v175 as u32), v104), splat(0u32 as u32))));
					v182 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v167, v179), 1);
					v183 = i084d581858ad588a(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v182, v171);
					v184 = v152.wrapping_add(320u64);
					v185 = (((v184 as u64)) as *const u32).read_unaligned();
					v186 = v185.wrapping_sub(1u32);
					v187 = (cx.fp as u64).wrapping_add(22784);
					v189 = (((v90.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v190 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v189);
					v192 = (((v90.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v193 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v192);
					v195 = (((v90.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v196 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v195);
					v197 = (cx.fp as u64).wrapping_add(24576);
					i61c823f52504b3f3(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v90, v190, v193, 5u32, v173, 2u32, v196);
					v199 = (cx.fp as u64).wrapping_add(37376);
					core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 56);
					core::ptr::copy((v197 as u64) as *const u8, (v187 as u64) as *mut u8, 56);
					v203 = (((v197.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v204 = (((v153 as u64)) as *const u32).read_unaligned();
					v208 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v204 as u32), v104), splat(2u32 as u32))));
					v211 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v167, v208), 1);
					v212 = v211;
					v213 = iac526fa6dc74a09a(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v146, v149, v104, v171);
					v214 = cne_r(v213, splat(4294967295u32 as u32));
					v215 = ie85c5aab841888e6(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v146, v149, v104, v171, v173);
					v216 = i7b1a2941b153135f(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v137, v140, v143, v146, v187, v149, v104, v183, v215);
					v217 = and_r(v216, splat(v186 as u32));
					if v168 {
						if ((0u32 <= v186)) {
							(v220, v221, v222, v223, v224) = (v167, v217, splat(if false { u32::MAX } else { 0 }), v48, 0u32);
							'l18: loop {
								'b25: {
									v225 = v152.wrapping_add(384u64);
									v226 = mul_r(splat(16u32 as u32), v221);
									v228 = add64(splat64(v225 as u64), cat_w(v226, R([vdupq_n_u32(0); 2])));
									v229 = { let a = at(0u64.wrapping_add((v225 as u64)), v226, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v220); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v231 = ceq_r(v229, splat(0u32 as u32));
									v232 = and_r(v220, v231);
									v233 = any(&v232);
									if v233 {
										v244 = { let a = at(0u64.wrapping_add((v225 as u64)), v226, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v104, splat(1u32 as u32))); let b = bits(&v232); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
										v245 = bsl_r(v232, v244, v229);
										v248 = v245;
										break 'b25;
									} else {
										v248 = v229;
										break 'b25;
									}
								}
								'b32: {
									v250 = ceq_r(v248, splat(0u32 as u32));
									v251 = and_r(v220, v250);
									v252 = any(&v251);
									if v252 {
										v254 = bsl_r(v251, splat(if true { u32::MAX } else { 0 }), v222);
										v255 = (((v184 as u64)) as *const u32).read_unaligned();
										v257 = 384u32.wrapping_add(16u32.wrapping_mul(v255));
										v259 = (((v152.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v260 = 8u32.wrapping_mul(v259);
										v262 = add_r(splat(v257 as u32), mul_r(splat(v260 as u32), v221));
										(v271, v272) = (v251, 0u32);
										'l31: loop {
											'b45: {
												v273 = any(&v271);
												if v273 {
													v278 = add_r(v183, splat(8u32 as u32));
													v281 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v271, v278), 1);
													v283 = clt_r(splat(v272 as u32), v281);
													v284 = and_r(v271, v283);
													v285 = any(&v284);
													if v285 {
														v288 = 8u32.wrapping_mul(v272);
														v289 = add_r(v262, splat(v288 as u32));
														v291 = add64(splat64(v152 as u64), cat_w(v289, R([vdupq_n_u32(0); 2])));
														v292 = ia8b5d609b1dd6b5b(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v284, v76, v137, v140, v143, v146, v187, v149, v104, v183, v272);
														{ let i = words2(v289); stj_u64(v284, v292, |j| ((0u64.wrapping_add((v152 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v294 = bic_r(v284, v166);
														v295 = any(&v294);
														if v295 {
															v298 = v272.wrapping_add(1u32);
															(v271, v272) = (v294, v298);
															continue 'l31;
														} else {
															break 'b45;
														}
													} else {
														break 'b45;
													}
												} else {
													break 'b45;
												}
											}
											v275 = bic_r(v251, v166);
											v276 = orr_r(v223, v275);
											(v265, v266) = (v276, v254);
											break 'b32;
										}
									} else {
										(v265, v266) = (v223, v222);
										break 'b32;
									}
								}
								'b46: {
									v267 = bic_r(v220, v265);
									v268 = bic_r(v267, v166);
									v269 = any(&v268);
									if v269 {
										v302 = i53a955a3308170e9(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v268, v76, v137, v140, v143, v146, v187, v149, v104, v183, v215, sub_r(v248, splat(1u32 as u32)), v171, v173);
										v303 = v302;
										v304 = and_r(v268, v303);
										v305 = orr_r(v265, v304);
										v306 = bic_r(v268, v305);
										v307 = bic_r(v306, v166);
										v310 = bsl_r(v307, and_r(add_r(v221, splat(1u32 as u32)), splat(v186 as u32)), v221);
										(v313, v314) = (v305, v310);
										break 'b46;
									} else {
										(v313, v314) = (v265, v221);
										break 'b46;
									}
								}
								v315 = bic_r(v220, v313);
								v316 = bic_r(v315, v166);
								v317 = any(&v316);
								if v317 {
									v319 = v224.wrapping_add(1u32);
									if v317 {
										if ((v319 <= v186)) {
											(v220, v221, v222, v223, v224) = (v316, v314, v266, v313, v319);
											continue 'l18;
										} else {
											(v235, v236) = (v314, v266);
											break 'b17;
										}
									} else {
										(v235, v236) = (v314, v266);
										break 'b17;
									}
								} else {
									(v235, v236) = (v314, v266);
									break 'b17;
								}
							}
						} else {
							(v235, v236) = (v217, splat(if false { u32::MAX } else { 0 }));
							break 'b17;
						}
					} else {
						(v235, v236) = (v217, splat(if false { u32::MAX } else { 0 }));
						break 'b17;
					}
				}
				if v168 {
					'b26: {
						v327 = v214;
						v328 = and_r(v167, v327);
						v329 = bic_r(v167, v327);
						v330 = any(&v328);
						if v330 {
							v333 = v152.wrapping_add(384u64);
							v336 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v235), splat(1u32 as u32)));
							v338 = add64(splat64(v333 as u64), cat_w(v336, R([vdupq_n_u32(0); 2])));
							{ let a = at(0u64.wrapping_add((v333 as u64)), v336, 1); let xs = words2(v212); let ys = [0; 8]; let b = bits(&v328); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v343 = v236;
							break 'b26;
						} else {
							v343 = splat(if v60 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					'b35: {
						v344 = any(&v329);
						if v344 {
							'b40: {
								v346 = and_r(v215, splat(2147483647u32 as u32));
								v348 = add_r(splat(v173.wrapping_mul(8u32) as u32), v346);
								v350 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v353 = add_r(add_r(splat(v350 as u32), mul_r(splat(128u32 as u32), v348)), splat(8u32 as u32));
								v356 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v329, v353), 1);
								v357 = cne_r(v356, splat(0u32 as u32));
								v358 = v357;
								v359 = and_r(v329, v358);
								v360 = any(&v359);
								if v360 {
									v369 = v152.wrapping_add(384u64);
									v372 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v235), splat(2u32 as u32)));
									v374 = add64(splat64(v369 as u64), cat_w(v372, R([vdupq_n_u32(0); 2])));
									v375 = i0daa878e5e95fd44(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v359, v76, v137, v146, v187, v149, v104);
									{ let a = at(0u64.wrapping_add((v369 as u64)), v372, 1); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v375)))); let ys = [0; 8]; let b = bits(&v359); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
									break 'b40;
								} else {
									break 'b40;
								}
							}
							v382 = ceq_r(v236, R([vdupq_n_u32(0); 2]));
							v383 = and_r(v329, v382);
							v384 = bic_r(v329, v382);
							v385 = bsl_r(v383, splat(if false { u32::MAX } else { 0 }), v343);
							v386 = any(&v384);
							if v386 {
								'b59: {
									v390 = and_r(v357, splat(if ((v203 != 0u32)) { u32::MAX } else { 0 }));
									v391 = and_r(v384, v390);
									v392 = bic_r(v384, v390);
									v393 = any(&v391);
									if v393 {
										v396 = fla((cx.fp as u64).wrapping_add(28416), 128);
										v397 = ibdc6b837d7d41243(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v391, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), splat64(v187 as u64), splat64(v149 as u64), v104, v183, v396);
										v398 = i293c3c3a959a9e07(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v391, splat64(v76 as u64), splat64(v146 as u64), splat64(v187 as u64), v346, v396, v397);
										v400 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v212.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v401 = and_r(v391, v400);
										v402 = bic_r(v391, v400);
										v403 = ceq_r(v398, splat(0u32 as u32));
										v404 = bsl_r(v401, v403, v385);
										v405 = any(&v402);
										if v405 {
											'b68: {
												v411 = v403;
												v412 = and_r(v402, v411);
												v413 = bic_r(v402, v411);
												v414 = any(&v412);
												if v414 {
													'b71: {
														v417 = ceq_r(v174, splat(4294967295u32 as u32));
														v418 = v417;
														v419 = bic_r(v412, v418);
														v420 = any(&v419);
														if v420 {
															v426 = fla((cx.fp as u64).wrapping_add(33792), 176);
															cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v76 as u64); 8], &v419, 176);
															v431 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v174), splat(2u32 as u32))));
															v434 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v419, v431), 1);
															v435 = i6650d12b0d450569(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v419, v426, splat64(v152 as u64), v235, v397, v434);
															v437 = bsl_r(v419, ceq_r(v435, splat(4294967295u32 as u32)), v417);
															v440 = v437;
															break 'b71;
														} else {
															v440 = v417;
															break 'b71;
														}
													}
													v441 = bsl_r(v412, v440, v404);
													v423 = v441;
													break 'b68;
												} else {
													v423 = v404;
													break 'b68;
												}
											}
											v424 = any(&v413);
											if v424 {
												'b77: {
													v444 = ceq_r(and_r(v398, splat(2147483648u32 as u32)), splat(0u32 as u32));
													v445 = v444;
													v446 = and_r(v413, v445);
													v447 = any(&v446);
													if v447 {
														v450 = fla((cx.fp as u64).wrapping_add(33792), 176);
														cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v76 as u64); 8], &v446, 176);
														v452 = fla((cx.fp as u64).wrapping_add(39424), 56);
														cpy(at((cx.fp as u64).wrapping_add(39424), iota(0), 56), [(v187 as u64); 8], &v446, 56);
														v454 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 56);
														v455 = fla((cx.fp as u64).wrapping_add(39456), 56);
														v456 = ld_u32(((cx.fp as u64).wrapping_add(39456)) as *const u8, iota(0), 56);
														v461 = lda_u32(add64(v454, mul64(cat_w(add_r(v456, v346), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v446);
														v462 = i3bee7927786c9e19(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v446, v450, v461);
														v464 = sub_r(and_r(v398, splat(268435455u32 as u32)), splat(1u32 as u32));
														v466 = lda_u64(add64(v462, splat64(600u64 as u64)), v446);
														v472 = lda_u32(add64(v462, add64(v466, cat_w(mul_r(splat(4u32 as u32), v464), R([vdupq_n_u32(0); 2])))), v446);
														v474 = bsl_r(v446, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v472.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v444);
														v477 = v474;
														break 'b77;
													} else {
														v477 = v444;
														break 'b77;
													}
												}
												v478 = bsl_r(v413, v477, v423);
												v408 = v478;
												break 'b59;
											} else {
												v408 = v423;
												break 'b59;
											}
										} else {
											v408 = v404;
											break 'b59;
										}
									} else {
										v408 = v385;
										break 'b59;
									}
								}
								v409 = any(&v392);
								if v409 {
									'b74: {
										v480 = ceq_r(v174, splat(4294967295u32 as u32));
										v481 = v480;
										v482 = bic_r(v392, v481);
										v483 = any(&v482);
										if v483 {
											v486 = add_r(v183, splat(8u32 as u32));
											v489 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v482, v486), 1);
											v490 = fla((cx.fp as u64).wrapping_add(33792), 176);
											cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v76 as u64); 8], &v482, 176);
											v495 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v174), splat(2u32 as u32))));
											v498 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v482, v495), 1);
											v499 = i6650d12b0d450569(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v482, v490, splat64(v152 as u64), v235, v489, v498);
											v500 = cne_r(v499, splat(4294967295u32 as u32));
											v501 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v212.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v502 = and_r(v500, splat(1));
											v505 = bsl_r(v482, ceq_r(v502, and_r(v501, splat(1))), v480);
											v508 = v505;
											break 'b74;
										} else {
											v508 = v480;
											break 'b74;
										}
									}
									v509 = bsl_r(v392, v508, v408);
									v363 = v509;
									break 'b35;
								} else {
									v363 = v408;
									break 'b35;
								}
							} else {
								v363 = v385;
								break 'b35;
							}
						} else {
							v363 = v343;
							break 'b35;
						}
					}
					v365 = ceq_r(v363, R([vdupq_n_u32(0); 2]));
					v366 = and_r(v167, v365);
					v367 = any(&v366);
					if v367 {
						v511 = (((v153 as u64)) as *const u32).read_unaligned();
						v515 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v511 as u32), v104), splat(3u32 as u32))));
						{ let i = words2(v515); stj_u32(v366, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `delta_instance`, called.
pub(super) unsafe fn icbc085ff8cb333e7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<2>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v23: u64;
	let mut v28: u64;
	let mut v32: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v52: u32;
	'b3: {
		v4 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v23 = a0.wrapping_add((((v15.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
		v28 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
		v32 = (((v28.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 >= v32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v37 = (((v28.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v37 <= a2)) {
				v42 = 0u32;
				'l6: loop {
					v43 = v42.wrapping_add(1u32);
					v44 = any(&v4);
					if v44 {
						v52 = (((v28.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						if ((v52 <= a2)) {
							v42 = v43;
							continue 'l6;
						} else {
							v40 = v43;
							break 'b3;
						}
					} else {
						v40 = v43;
						break 'b3;
					}
				}
			} else {
				v40 = 0u32;
				break 'b3;
			}
		}
	}
	return v40;
}

