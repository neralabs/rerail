//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_retract_write_items_inner`, called.
pub(super) unsafe fn if738e4df6c6c536d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_gate_items`'s chunk of every lane.
pub(super) unsafe fn if77f04c0c0cd6180(cx: Cx) {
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
	ief3a65889b794de0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_source_scan_inner`, called.
pub(super) unsafe fn if7941d97403c4da2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v153: u32;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v194: u32;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v205: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v190: R<2>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v211: u32;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v266: u64;
	let mut v267: u32;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v339: u64;
	let mut v340: R<4>;
	let mut v341: u64;
	let mut v296: u32;
	let mut v300: R<2>;
	let mut v302: R<4>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v311: bool;
	let mut v328: R<2>;
	let mut v313: u32;
	let mut v317: R<2>;
	let mut v319: R<4>;
	let mut v324: R<2>;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64 + 7936);
	v63 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64 + 41984);
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v63 as u64) as *mut u8, 176); }
	{ let f = [(v63 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v62 as u64) as *mut u8, 176); }
	v68 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v13, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v13, v107);
		v109 = bic_r(v13, v108);
		v110 = any(&v109);
		if v110 {
			v122 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v122);
			v125 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v125);
			v128 = (((v126.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v130 = (((v123.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
			v131 = 4u32.wrapping_add(v130);
			v132 = (((v79 as u64)) as *const u32).read_unaligned();
			(v135, v136, v137, v138, v139) = (v109, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v140 = any(&v135);
					if v140 {
						v147 = clt_r(v136, splat(v128 as u32));
						v148 = and_r(v135, v147);
						v149 = any(&v148);
						if v149 {
							'b21: {
								v153 = (((v126.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), v136), splat(3u32 as u32))));
								v160 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v148, v157), 1);
								v163 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
								v164 = and_r(v148, v163);
								v165 = bic_r(v148, v164);
								v166 = bic_r(v165, v108);
								v167 = any(&v166);
								if v167 {
									v170 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v166, splat64(v123 as u64), splat64(v126 as u64), v136, v132);
									v171 = v170;
									v172 = and_r(v166, v171);
									v173 = bic_r(v166, v171);
									v174 = and_r(v160, splat(268435455u32 as u32));
									v176 = bsl_r(v172, add_r(v137, v174), v137);
									v178 = bsl_r(v173, add_r(v138, v174), v138);
									v180 = bsl_r(v173, add_r(v139, splat(1u32 as u32)), v139);
									(v183, v184, v185) = (v176, v178, v180);
									break 'b21;
								} else {
									(v183, v184, v185) = (v137, v138, v139);
									break 'b21;
								}
							}
							v186 = bic_r(v148, v108);
							v187 = any(&v186);
							if v187 {
								v190 = bsl_r(v186, add_r(v136, splat(1u32 as u32)), v136);
								(v135, v136, v137, v138, v139) = (v186, v190, v183, v184, v185);
								continue 'l11;
							} else {
								(v142, v143, v144) = (v184, v183, v185);
								break 'b16;
							}
						} else {
							(v142, v143, v144) = (v138, v137, v139);
							break 'b16;
						}
					} else {
						(v142, v143, v144) = (v138, v137, v139);
						break 'b16;
					}
				}
				if v110 {
					'b26: {
						v194 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v194 != 0u32)) {
							v205 = 0u32;
							break 'b26;
						} else {
							v200 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v201 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v200);
							v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v205 = v203;
							break 'b26;
						}
					}
					v206 = v76.wrapping_add(28u64);
					v207 = (((v206 as u64)) as *const u32).read_unaligned();
					v208 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v207);
					v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v211 = 4u32.wrapping_mul(v131);
					v216 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v87, 4u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v205 as u32), v142))), R([vdupq_n_u32(0); 2])));
					v218 = ceq_r(v216, R([vdupq_n_u32(0); 2]));
					v219 = and_r(v109, v218);
					v220 = orr_r(v108, v219);
					v221 = bic_r(v109, v220);
					v222 = any(&v221);
					if v222 {
						v228 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v221, v87, 7u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v210 as u32), v143))), R([vdupq_n_u32(0); 2])));
						v230 = ceq_r(v228, R([vdupq_n_u32(0); 2]));
						v231 = and_r(v221, v230);
						v232 = orr_r(v220, v231);
						v233 = bic_r(v221, v232);
						v234 = any(&v233);
						if v234 {
							v238 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
							v239 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v62, v238);
							i0bb247a97f6f4ac8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v123, v126, v239, v128, v132, 1u32);
							v242 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v62, v242);
							v244 = (((v206 as u64)) as *const u32).read_unaligned();
							v245 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v62, v244);
							v247 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v248 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v62, v247);
							(v251, v252, v253, v254) = (v233, splat(0u32 as u32), splat(v210 as u32), splat(v205 as u32));
							'l31: loop {
								'b36: {
									v255 = any(&v251);
									if v255 {
										v261 = clt_r(v252, splat(v128 as u32));
										v262 = and_r(v251, v261);
										v263 = any(&v262);
										if v263 {
											'b43: {
												v266 = v126.wrapping_add(324u64);
												v267 = (((v266 as u64)) as *const u32).read_unaligned();
												v271 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v267 as u32), v252), splat(3u32 as u32))));
												v274 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v262, v271), 1);
												v277 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v274.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
												v278 = and_r(v262, v277);
												v279 = bic_r(v262, v278);
												v280 = bic_r(v279, v232);
												v281 = any(&v280);
												if v281 {
													'b44: {
														v284 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v280, splat64(v123 as u64), splat64(v126 as u64), v252, v132);
														v285 = v284;
														v286 = and_r(v280, v285);
														v287 = bic_r(v280, v285);
														v288 = any(&v286);
														if v288 {
															v296 = (((v266 as u64)) as *const u32).read_unaligned();
															v300 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v296 as u32), v252), splat(3u32 as u32))));
															v302 = add64(splat64(v126 as u64), cat_w(v300, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v300); stj_u32(v286, orr_r(splat(268435456u32 as u32), v253), |j| ((0u64.wrapping_add((v126 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v307 = bsl_r(v286, add_r(v253, and_r(v274, splat(268435455u32 as u32))), v253);
															v310 = v307;
															break 'b44;
														} else {
															v310 = v253;
															break 'b44;
														}
													}
													v311 = any(&v287);
													if v311 {
														v313 = (((v266 as u64)) as *const u32).read_unaligned();
														v317 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v313 as u32), v252), splat(3u32 as u32))));
														v319 = add64(splat64(v126 as u64), cat_w(v317, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v317); stj_u32(v287, orr_r(splat(268435456u32 as u32), v254), |j| ((0u64.wrapping_add((v126 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v324 = bsl_r(v287, add_r(v254, and_r(v274, splat(268435455u32 as u32))), v254);
														(v291, v292) = (v310, v324);
														break 'b43;
													} else {
														(v291, v292) = (v310, v254);
														break 'b43;
													}
												} else {
													(v291, v292) = (v253, v254);
													break 'b43;
												}
											}
											v293 = bic_r(v262, v232);
											v294 = any(&v293);
											if v294 {
												v328 = bsl_r(v293, add_r(v252, splat(1u32 as u32)), v252);
												(v251, v252, v253, v254) = (v293, v328, v291, v292);
												continue 'l31;
											} else {
												(v257, v258) = (v292, v291);
												break 'b36;
											}
										} else {
											(v257, v258) = (v254, v253);
											break 'b36;
										}
									} else {
										(v257, v258) = (v254, v253);
										break 'b36;
									}
								}
								if v234 {
									(((v243.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v257)[last(&v233)] as u32));
									(((v243.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v131);
									(((v245.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v258)[last(&v233)] as u32));
									(((v245.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v131);
									v339 = v248.wrapping_add(336u64);
									v340 = cat_w(v144, R([vdupq_n_u32(0); 2]));
									v341 = (((v339 as u64)) as *const u64).read_unaligned();
									(((v339 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v341 as u64), v340))[last(&v233)] as u64));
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
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `ch_derived`, called.
pub(super) unsafe fn if7da5eef0fe15d40(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(176u64 as u64));
			v17 = lda_u32(v16, v2);
			v19 = ceq_r(v17, splat(4294967295u32 as u32));
			v20 = and_r(v2, v19);
			v21 = bic_r(v2, v20);
			v22 = any(&v21);
			if v22 {
				v28 = lda_u32(v16, v21);
				v29 = i8752ad69ce110ddd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v21, a0, v28);
				(v32, v33, v34, v35) = (v21, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v20);
				'l6: loop {
					'b11: {
						v36 = any(&v32);
						if v36 {
							v44 = clt_r(v33, v29);
							v45 = and_r(v32, v44);
							v46 = any(&v45);
							if v46 {
								'b14: {
									v49 = lda_u32(v16, v45);
									v50 = icfeb273f2fca7594(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v45, a0, v49, v33);
									v51 = v50;
									v52 = and_r(v45, v51);
									v53 = any(&v52);
									if v53 {
										v56 = lda_u32(v16, v52);
										v57 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v52, a0, v56, v33, splat(2u32 as u32));
										v59 = bsl_r(v52, eq64(v57, a1), v50);
										v62 = v59;
										break 'b14;
									} else {
										v62 = v50;
										break 'b14;
									}
								}
								v63 = v62;
								v64 = and_r(v45, v63);
								v65 = bsl_r(v64, splat(if true { u32::MAX } else { 0 }), v34);
								v66 = orr_r(v35, v64);
								v67 = bic_r(v45, v66);
								v68 = any(&v67);
								if v68 {
									v71 = bsl_r(v67, add_r(v33, splat(1u32 as u32)), v33);
									(v32, v33, v34, v35) = (v67, v71, v65, v66);
									continue 'l6;
								} else {
									(v38, v39) = (v66, v65);
									break 'b11;
								}
							} else {
								(v38, v39) = (v35, v34);
								break 'b11;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b11;
						}
					}
					v40 = bic_r(v21, v38);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v39);
					v26 = v41;
					break 'b5;
				}
			} else {
				v26 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v24 = i4b3dc9f12323fad2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `chains_scan`'s chunk of every lane.
pub(super) unsafe fn if7dd90d0959f3781(cx: Cx) {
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
	i091c494c60225aca(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_item`, called.
pub(super) unsafe fn if7ed186285ce10f7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<2> {
	let mut v11: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v43: u64;
	let mut v45: u64;
	let mut v46: u32;
	let mut v49: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: u32;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v81: R<4>;
	let mut v85: u64;
	let mut v86: u32;
	let mut v93: u64;
	let mut v96: u64;
	let mut v98: u32;
	let mut v101: u64;
	let mut v103: u32;
	let mut v106: u64;
	let mut v108: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v140: R<2>;
	let mut v143: R<2>;
	'b3: {
		v11 = k;
		v36 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v37 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, v36);
		v38 = (((a2 as u64)) as *const u64).read_unaligned();
		v40 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v11, a0, ((v38 as u32)));
		v42 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v43 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, v42);
		v45 = (((v40.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v46 = (v45 as u32);
		v49 = 420u32.wrapping_add(4u32.wrapping_mul(v46.wrapping_add(1u32)));
		v53 = v37.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v46)) as u64)));
		v54 = (((v53 as u64)) as *const u32).read_unaligned();
		v56 = v49.wrapping_add(36u32.wrapping_mul(v54));
		v57 = mul_r(splat(2u32 as u32), a3);
		v60 = add_r(splat(v56 as u32), mul_r(splat(4u32 as u32), add_r(v57, splat(0u32 as u32))));
		v63 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v11, v60), 1);
		(((a5 as u64)) as *mut u32).write_unaligned((words2(v63)[last(&v11)] as u32));
		v65 = (((a5 as u64)) as *const u32).read_unaligned();
		v66 = fla(cx.fp as u64 + 7936, 168);
		v68 = splat(if ((v40 == v40)) { u32::MAX } else { 0 });
		v69 = bic_r(v11, v68);
		v71 = splat(if ((v43 == v43)) { u32::MAX } else { 0 });
		v72 = bic_r(v11, v71);
		v73 = orr_r(v69, v72);
		v74 = any(&v73);
		if v74 {
			i12724ed529e2ad50(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, splat64(a0 as u64), splat64(v40 as u64), splat64(v43 as u64), splat(v65 as u32));
			v77 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7936), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v11, 168);
			break 'b3;
		} else {
			i860be3477c541cf9(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, v40, v43, v65);
			v81 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7936), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v11, 168);
			break 'b3;
		}
	}
	{ let f = at((cx.fp as u64 + 7936), iota(0), 168); core::ptr::copy(f[first(&v11)] as *const u8, (a4 as u64) as *mut u8, 168); }
	v85 = a4.wrapping_add(168u64);
	v86 = (((a5 as u64)) as *const u32).read_unaligned();
	v93 = (((v40.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v86).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v85 as u64)) as *mut i64).write_unaligned(((v93 as i64)));
	v96 = a4.wrapping_add(176u64);
	v98 = (((v37.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v96 as u64)) as *mut i64).write_unaligned(((v98 as i64)));
	v101 = a4.wrapping_add(184u64);
	v103 = (((v37.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v101 as u64)) as *mut i64).write_unaligned(((v103 as i64)));
	v106 = a4.wrapping_add(192u64);
	v108 = (((v37.wrapping_add(396u64) as u64)) as *const u32).read_unaligned();
	(((v106 as u64)) as *mut i64).write_unaligned(((v108 as i64)));
	v111 = a4.wrapping_add(200u64);
	v113 = (((v37.wrapping_add(400u64) as u64)) as *const u32).read_unaligned();
	(((v111 as u64)) as *mut i64).write_unaligned(((v113 as i64)));
	v116 = a4.wrapping_add(208u64);
	v118 = (((v37.wrapping_add(404u64) as u64)) as *const u32).read_unaligned();
	(((v116 as u64)) as *mut i64).write_unaligned(((v118 as i64)));
	v121 = a4.wrapping_add(216u64);
	v123 = (((v37.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
	(((v121 as u64)) as *mut i64).write_unaligned(((v123 as i64)));
	(((a4.wrapping_add(224u64) as u64)) as *mut u64).write_unaligned(v37);
	(((a4.wrapping_add(232u64) as u64)) as *mut u32).write_unaligned(v46);
	(((a4.wrapping_add(236u64) as u64)) as *mut u32).write_unaligned((words2(a3)[last(&v11)] as u32));
	v132 = a4.wrapping_add(240u64);
	v133 = (((a5 as u64)) as *const u32).read_unaligned();
	(((v132 as u64)) as *mut u32).write_unaligned(v133);
	v135 = (((v53 as u64)) as *const u32).read_unaligned();
	v137 = v49.wrapping_add(36u32.wrapping_mul(v135));
	v140 = add_r(splat(v137 as u32), mul_r(splat(4u32 as u32), add_r(v57, splat(1u32 as u32))));
	v143 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v11, v140), 1);
	return v143;
}

/// `wave_retract_clear_items_n`, called.
pub(super) unsafe fn if8131b52555c6f5e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v54 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v77 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v100 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v192 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `consolidate_encruns_inner`, called.
pub(super) unsafe fn if8bcdb1e11fd5405(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v136: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v161: R<4>;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v183: R<4>;
	let mut v187: R<4>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73728);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v53);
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
				v106 = fla(cx.fp as u64 + 19968, 216);
				v107 = fla(cx.fp as u64 + 26880, 216);
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 76800, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v94, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v94, 216);
				v112 = fla(cx.fp as u64 + 33792, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v114);
				v116 = fla(cx.fp as u64 + 20180, 216);
				v117 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v118 = fla(cx.fp as u64 + 35840, 64);
				v120 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v121 = bic_r(v94, v120);
				v122 = any(&v121);
				if v122 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v115 as u64), v117);
					v126 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v115, v117);
					v130 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v94, 64);
				v134 = (((v113 as u64)) as *const u32).read_unaligned();
				v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v134);
				v136 = fla(cx.fp as u64 + 38144, 104);
				v138 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v138);
				v140 = fla(cx.fp as u64 + 56832, 64);
				cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v94, 64);
				v142 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v94);
				v145 = fla(cx.fp as u64 + 41472, 104);
				v147 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
				v148 = bic_r(v94, v147);
				v149 = (l64(v106)[first(&v94)] as u64);
				v151 = eq64(v106, splat64(v149 as u64));
				v152 = bic_r(v94, v151);
				v153 = orr_r(v148, v152);
				v154 = any(&v153);
				if v154 {
					ife8fc054dac84810(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v139 as u64), v106, v144);
					v157 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v94, 104);
					break 'b16;
				} else {
					i897e1a8cd2db1416(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v139, v149, v144);
					v161 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v94, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v94, 104);
				v165 = fla(cx.fp as u64 + 44800, 360);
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
					i31a07c89d030b6c1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v106, v112, splat64(v135 as u64), v136);
					v183 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v94, 360);
					break 'b19;
				} else {
					id6fb7d4026ccd2f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v149, v166, v135, v175);
					v187 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v94, 360);
					break 'b19;
				}
			}
			i9cd9846b431047b3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v165, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `house_clear_items_inner`, called.
pub(super) unsafe fn if8eba87802073a64(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = ie648a3f02155970e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `fx_checked_here`, called.
pub(super) unsafe fn if994d831c0d33372(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v3: R<2>;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	'b5: {
		v0 = k;
		v3 = R([vdupq_n_u32(0); 2]);
		v13 = false;
		v16 = (l64(a0)[first(&v0)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(8u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32(add64(v23, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
				v31 = add64(a0, splat64(44u64 as u64));
				v32 = lda_u32(v31, v0);
				v33 = ceq_r(v32, splat(4u32 as u32));
				v34 = v33;
				v35 = and_r(v0, v34);
				v37 = lda_u32(add64(a0, splat64(36u64 as u64)), v35);
				v40 = and_r(v33, ceq_r(v37, splat(1u32 as u32)));
				v41 = and_r(v0, v40);
				v42 = any(&v41);
				if v42 {
					v48 = ceq_r(v30, splat(1u32 as u32));
					v49 = v48;
					v50 = and_r(v41, v49);
					v51 = lda_u64(v22, v50);
					v57 = lda_u32(add64(v51, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					v59 = lda_u32(add64(a0, splat64(40u64 as u64)), v50);
					v61 = and_r(v48, ceq_r(v57, v59));
					(v64, v65) = (v41, v61);
					break 'b6;
				} else {
					(v64, v65) = (v3, splat(if v13 { u32::MAX } else { 0 }));
					break 'b6;
				}
			}
			v66 = bic_r(v0, v64);
			v67 = lda_u32(v31, v66);
			v69 = ceq_r(v67, splat(4u32 as u32));
			v70 = and_r(v66, v69);
			v72 = bsl_r(v70, ceq_r(v30, splat(3u32 as u32)), v65);
			v73 = orr_r(v64, v70);
			v74 = bic_r(v66, v73);
			v76 = bsl_r(v74, ceq_r(v30, splat(0u32 as u32)), v72);
			v46 = v76;
			break 'b5;
		} else {
			v44 = iddecc2e009ed8001(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v16, a1);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `po_added`, called.
pub(super) unsafe fn if9acb157a3c7ef0b(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b3: {
		v2 = k;
		v10 = (((a0 as u64)) as *const u64).read_unaligned();
		v12 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v15 = i9cd165166c577d67(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v10, 65536u64);
		v16 = v15.wrapping_add(v12);
		v18 = splat(if ((v16 < v15)) { u32::MAX } else { 0 });
		v19 = bic_r(v2, v18);
		v20 = if any(&v19) { v16 } else { 18446744073709551615u64 };
		v21 = ge64(splat64(4294967295u64 as u64), a2);
		v24 = and_r(v21, splat(if ((v20 <= 4294967295u64)) { u32::MAX } else { 0 }));
		v25 = and_r(v2, v24);
		v27 = shr64(mul64(a2, splat64(v20 as u64)), (16u64 as u32) % 64);
		v28 = bic_r(v2, v25);
		v29 = any(&v28);
		if v29 {
			v32 = ge64(a2, splat64(v20 as u64));
			v33 = bic_r(v28, v32);
			v34 = bsl_w(v33, splat64(v20 as u64), a2);
			v35 = bsl_w(v33, a2, splat64(v20 as u64));
			v37 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, shr64(v34, (16u64 as u32) % 64), v35);
			v38 = bsl_w(v28, v37, v27);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v27;
			break 'b3;
		}
	}
	v42 = add64(a1, v41);
	v44 = lt64(v42, a1);
	v45 = bic_r(v2, v44);
	v46 = bsl_w(v45, v42, splat64(18446744073709551615u64 as u64));
	v47 = i9cd165166c577d67(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v14, 65536u64);
	v48 = add64(v46, splat64(v47 as u64));
	v50 = lt64(v48, v46);
	v51 = bic_r(v2, v50);
	return bsl_w(v51, v48, splat64(18446744073709551615u64 as u64));
}

/// `probe_open`, called.
pub(super) unsafe fn if9c16f596b65371c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v13: R<2>;
	let mut v33: u64;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v80: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v143: R<4>;
	let mut v146: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<4>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v282: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v284: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v322: R<4>;
	let mut v324: R<4>;
	let mut v328: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v335: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v342: u64;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v350: R<4>;
	let mut v354: R<4>;
	let mut v375: R<4>;
	let mut v377: R<4>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<4>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v387: R<2>;
	let mut v560: bool;
	let mut v359: R<4>;
	let mut v361: R<4>;
	let mut v362: R<4>;
	let mut v364: R<4>;
	let mut v368: R<2>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v394: bool;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v542: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v402: u32;
	let mut v403: R<4>;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v435: R<2>;
	let mut v452: R<4>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v459: R<4>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: bool;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v472: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v479: R<2>;
	let mut v485: R<2>;
	let mut v488: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v538: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<4>;
	let mut v498: bool;
	let mut v516: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v500: R<4>;
	let mut v523: R<4>;
	let mut v524: u32;
	let mut v525: R<4>;
	let mut v527: R<4>;
	let mut v528: R<4>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v501: R<4>;
	let mut v502: u32;
	let mut v503: R<4>;
	let mut v510: R<2>;
	let mut v514: R<2>;
	let mut v534: R<2>;
	v13 = k;
	v33 = 0u64;
	v44 = (l64(a0)[first(&v13)] as u64);
	v46 = eq64(a0, splat64(v44 as u64));
	v47 = bic_r(v13, v46);
	v48 = any(&v47);
	if v48 {
		'b5: {
			v50 = fla(cx.fp as u64 + 512, 80);
			v51 = fla(cx.fp as u64 + 3072, 80);
			if v48 {
				i109159ceb49c965c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
				v56 = fla(cx.fp as u64 + 17408, 80);
				cpy(at((cx.fp as u64 + 3072), iota(0), 80), at((cx.fp as u64 + 17408), iota(0), 80), &v13, 80);
				break 'b5;
			} else {
				i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, v44, a1);
				v60 = fla(cx.fp as u64 + 17408, 80);
				cpy(at((cx.fp as u64 + 3072), iota(0), 80), at((cx.fp as u64 + 17408), iota(0), 80), &v13, 80);
				break 'b5;
			}
		}
		cpy(at((cx.fp as u64 + 512), iota(0), 80), at((cx.fp as u64 + 3072), iota(0), 80), &v13, 80);
		cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64 + 512), iota(0), 80), &v13, 80);
		sta_u32(add64(a0, splat64(312u64 as u64)), v13, a1);
		v68 = add64(a0, splat64(316u64 as u64));
		v69 = fla(cx.fp as u64 + 564, 80);
		v70 = ld_u32(((cx.fp as u64 + 564)) as *const u8, iota(0), 80);
		sta_u32(v68, v13, v70);
		v72 = add64(a0, splat64(328u64 as u64));
		v73 = fla(cx.fp as u64 + 556, 80);
		v74 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		sta_u32(v72, v13, v74);
		v76 = add64(a0, splat64(332u64 as u64));
		v77 = fla(cx.fp as u64 + 560, 80);
		v78 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		sta_u32(v76, v13, v78);
		v80 = add64(a0, splat64(320u64 as u64));
		sta_u32(v80, v13, splat(2u32 as u32));
		v82 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		v83 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		v84 = ceq_r(v82, v83);
		v85 = v84;
		v86 = bic_r(v13, v85);
		v87 = add64(a0, splat64(304u64 as u64));
		v88 = lda_u32(v87, v86);
		v89 = ceq_r(v88, splat(0u32 as u32));
		v90 = v89;
		v91 = and_r(v86, v90);
		v93 = lda_u32(add64(a0, splat64(352u64 as u64)), v91);
		v97 = orr_r(v84, and_r(v89, ceq_r(v93, splat(4294967295u32 as u32))));
		v98 = and_r(v13, v97);
		v99 = bic_r(v13, v98);
		v100 = any(&v99);
		if v100 {
			'b12: {
				v102 = fla(cx.fp as u64 + 576, 80);
				v103 = cne_r(ld_u8(((cx.fp as u64 + 576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
				v104 = v103;
				v105 = and_r(v99, v104);
				v106 = any(&v105);
				if v106 {
					v109 = lda_u32(v87, v105);
					v111 = ceq_r(v109, splat(0u32 as u32));
					v112 = and_r(v105, v111);
					v113 = orr_r(v98, v112);
					v114 = bic_r(v105, v113);
					v115 = any(&v114);
					if v115 {
						'b17: {
							v122 = add64(a0, splat64(280u64 as u64));
							v123 = lda_u64(v122, v114);
							v128 = clt_r(and_r((lo::<2, 4>(shr64(v123, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
							v129 = and_r(v114, v128);
							v130 = bic_r(v114, v128);
							v131 = any(&v129);
							if v131 {
								v134 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
								v135 = lda_u64(v122, v129);
								v143 = lda_u64(add64(v134, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v135, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v129);
								v146 = v143;
								break 'b17;
							} else {
								v146 = splat64(v33 as u64);
								break 'b17;
							}
						}
						v147 = bsl_w(v130, splat64(0u64 as u64), v146);
						v149 = eq64(v147, splat64(0u64 as u64));
						v150 = and_r(v114, v149);
						v151 = orr_r(v113, v150);
						v152 = bic_r(v114, v151);
						v153 = any(&v152);
						if v153 {
							v155 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v157 = lda_u32(add64(v155, splat64(632u64 as u64)), v152);
							sta_u32(v80, v152, splat(3u32 as u32));
							v159 = add64(a0, splat64(344u64 as u64));
							v161 = v147;
							sta_u64(v159, v152, mul64(shr64(add64(add64(v161, mul64(splat64(4u64 as u64), add64(cat_w(v157, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
							v170 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v171 = id089bf0b1e29a071(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v152, a0, 0u32);
							v184 = lda_u32(add64(v170, add64(v147, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<2, 4>(shr64(mul64(v171, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v157)), R([vdupq_n_u32(0); 2])))), v152);
							sta_u32(v72, v152, v184);
							sta_u32(v76, v152, splat(0u32 as u32));
							v187 = orr_r(v151, v152);
							v118 = v187;
							break 'b12;
						} else {
							v118 = v151;
							break 'b12;
						}
					} else {
						v118 = v113;
						break 'b12;
					}
				} else {
					v118 = v98;
					break 'b12;
				}
			}
			v119 = bic_r(v99, v118);
			v120 = any(&v119);
			if v120 {
				'b22: {
					v190 = lda_u32(v87, v119);
					v191 = cne_r(v190, splat(0u32 as u32));
					v192 = v191;
					v193 = and_r(v119, v192);
					v194 = any(&v193);
					if v194 {
						v197 = i05989d887be4b6ca(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v193, a0, a1);
						v199 = bsl_r(v193, ceq_r(v197, R([vdupq_n_u32(0); 2])), v191);
						v202 = v199;
						break 'b22;
					} else {
						v202 = v191;
						break 'b22;
					}
				}
				'b25: {
					v203 = v202;
					v204 = and_r(v119, v203);
					v205 = any(&v204);
					if v205 {
						v207 = lda_u32(v72, v204);
						sta_u32(v76, v204, v207);
						v209 = orr_r(v118, v204);
						v212 = v209;
						break 'b25;
					} else {
						v212 = v118;
						break 'b25;
					}
				}
				v213 = bic_r(v119, v212);
				v214 = any(&v213);
				if v214 {
					v216 = i8fd63f3a66e9e4b4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v213, a0, v50);
					v217 = v216;
					v218 = and_r(v213, v217);
					v219 = orr_r(v212, v218);
					v220 = bic_r(v213, v219);
					v221 = any(&v220);
					if v221 {
						v224 = lda_u32(v87, v220);
						v226 = ceq_r(v224, splat(0u32 as u32));
						v227 = and_r(v220, v226);
						v228 = orr_r(v219, v227);
						v229 = bic_r(v220, v228);
						v230 = any(&v229);
						if v230 {
							(v235, v236) = (v229, splat(0u32 as u32));
							'l32: loop {
								'b37: {
									v237 = any(&v235);
									if v237 {
										'b38: {
											v239 = lda_u32(v87, v235);
											v240 = clt_r(v236, v239);
											v241 = v240;
											v242 = and_r(v235, v241);
											v243 = fla(cx.fp as u64 + 568, 80);
											v244 = ld_u32(((cx.fp as u64 + 568)) as *const u8, iota(0), 80);
											v246 = and_r(v240, clt_r(v236, v244));
											v247 = v246;
											v248 = and_r(v235, v247);
											v249 = any(&v248);
											if v249 {
												v252 = fla(cx.fp as u64 + 536, 80);
												v253 = ld_u64(((cx.fp as u64 + 536)) as *const u8, iota(0), 80);
												v256 = lda_u8(add64(v253, cat_w(v236, R([vdupq_n_u32(0); 2]))), v248);
												v257 = v256;
												v259 = lda_u64(add64(a0, splat64(280u64 as u64)), v248);
												v266 = bsl_r(v248, ceq_r(v257, and_r((lo::<2, 4>(shrv64(v259, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v236), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v246);
												v269 = v266;
												break 'b38;
											} else {
												v269 = v246;
												break 'b38;
											}
										}
										v270 = v269;
										v271 = and_r(v235, v270);
										v272 = any(&v271);
										if v272 {
											v275 = bsl_r(v271, add_r(v236, splat(1u32 as u32)), v236);
											v276 = bic_r(v271, v228);
											(v235, v236) = (v276, v275);
											continue 'l32;
										} else {
											(v279, v280, v281) = (v229, splat(0u32 as u32), v228);
											break 'b37;
										}
									} else {
										(v279, v280, v281) = (v229, splat(0u32 as u32), v228);
										break 'b37;
									}
								}
								'l37: loop {
									'b45: {
										v282 = any(&v279);
										if v282 {
											v288 = clt_r(v280, splat(2u32 as u32));
											v289 = v288;
											v290 = and_r(v279, v289);
											v291 = lda_u32(v87, v290);
											v294 = and_r(v288, clt_r(v236, v291));
											v295 = and_r(v279, v294);
											v296 = any(&v295);
											if v296 {
												'b52: {
													v299 = ceq_r(v280, splat(1u32 as u32));
													v300 = v299;
													v301 = and_r(v295, v300);
													v302 = lda_u32(v87, v301);
													v304 = and_r(v299, ceq_r(v302, splat(1u32 as u32)));
													v305 = v304;
													v306 = and_r(v295, v305);
													v307 = fla(cx.fp as u64 + 544, 80);
													v308 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
													v310 = and_r(v304, ne64(v308, splat64(0u64 as u64)));
													v311 = v310;
													v312 = and_r(v295, v311);
													v313 = fla(cx.fp as u64 + 552, 80);
													v314 = ld_u32(((cx.fp as u64 + 552)) as *const u8, iota(0), 80);
													v317 = and_r(v310, cne_r(v314, splat(2u32 as u32)));
													v318 = and_r(v295, v317);
													v319 = any(&v318);
													if v319 {
														v322 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
														v324 = lda_u64(add64(a0, splat64(280u64 as u64)), v318);
														v328 = ie48652b40c73f82e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v318, v322, and_r((lo::<2, 4>(shr64(v324, (0u64 as u32) % 64))), splat(15u32 as u32)));
														v330 = ne64(v328, splat64(0u64 as u64));
														v331 = and_r(v318, v330);
														v332 = any(&v331);
														if v332 {
															'b60: {
																v339 = fla(cx.fp as u64 + 6400, 8);
																v340 = id089bf0b1e29a071(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v331, a0, 0u32);
																v341 = fla(cx.fp as u64 + 6656, 8);
																v342 = (l64(v328)[first(&v331)] as u64);
																v344 = eq64(v328, splat64(v342 as u64));
																v345 = bic_r(v331, v344);
																v346 = any(&v345);
																if v346 {
																	i24caeff77b0647e3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v331, v328, v340);
																	v350 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v331, 8);
																	break 'b60;
																} else {
																	i0468cfcad524d949(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v331, v342, v340);
																	v354 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v331, 8);
																	break 'b60;
																}
															}
															cpy(at((cx.fp as u64 + 6400), iota(0), 8), at((cx.fp as u64 + 6656), iota(0), 8), &v331, 8);
															sta_u32(v80, v331, splat(5u32 as u32));
															v359 = add64(a0, splat64(340u64 as u64));
															v361 = add64(v328, splat64(136u64 as u64));
															v362 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
															v364 = sub64(v361, v362);
															sta_u32(v359, v331, (lo::<2, 4>(({ let w0 = l64(v364); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
															v368 = ld_u32(((cx.fp as u64 + 6400)) as *const u8, iota(0), 8);
															sta_u32(v72, v331, v368);
															v370 = fla(cx.fp as u64 + 6404, 8);
															v371 = ld_u32(((cx.fp as u64 + 6404)) as *const u8, iota(0), 8);
															sta_u32(v76, v331, v371);
															v373 = orr_r(v281, v331);
															v335 = v373;
															break 'b52;
														} else {
															v335 = v281;
															break 'b52;
														}
													} else {
														v335 = v281;
														break 'b52;
													}
												}
												'b62: {
													v336 = bic_r(v295, v335);
													v337 = any(&v336);
													if v337 {
														v375 = fla(cx.fp as u64 + 8704, 80);
														cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 512), iota(0), 80), &v336, 80);
														v377 = fla(cx.fp as u64 + 8768, 80);
														v378 = cne_r(ld_u8(((cx.fp as u64 + 8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
														v379 = v378;
														v380 = bic_r(v336, v379);
														v381 = ld_u64(((cx.fp as u64 + 8704)) as *const u8, iota(0), 80);
														v383 = lda_u32(add64(v381, splat64(36u64 as u64)), v380);
														v384 = bsl_r(v380, v383, splat(0u32 as u32));
														(v391, v392, v393) = (v336, splat(0u32 as u32), v335);
														'l61: loop {
															v394 = any(&v391);
															if v394 {
																v397 = clt_r(v392, v384);
																v398 = and_r(v391, v397);
																v399 = any(&v398);
																if v399 {
																	v402 = (words2(v392)[first(&v398)] as u32);
																	v403 = ib8659f7e7c6c2fee(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v398, v50, v402);
																	v405 = lda_u32(add64(v403, splat64(0u64 as u64)), v398);
																	v407 = lda_u32(add64(v403, splat64(4u64 as u64)), v398);
																	v409 = ceq_r(v280, splat(0u32 as u32));
																	v410 = and_r(v398, v409);
																	v411 = bic_r(v398, v409);
																	v412 = ceq_r(v407, splat(2u32 as u32));
																	v413 = v412;
																	v414 = and_r(v410, v413);
																	v415 = lda_u32(v87, v414);
																	v418 = and_r(and_r(v412, cge_r(v405, v415)), splat(1));
																	v419 = ceq_r(v407, splat(0u32 as u32));
																	v420 = v419;
																	v421 = and_r(v411, v420);
																	v422 = lda_u32(v87, v421);
																	v427 = cne_r(bsl_r(v411, and_r(and_r(v419, ceq_r(v405, v422)), splat(1)), v418), R([vdupq_n_u32(0); 2]));
																	(v430, v431, v432) = (v398, splat(0u32 as u32), v427);
																	'l74: loop {
																		'b79: {
																			v433 = any(&v430);
																			if v433 {
																				v444 = lda_u32(v87, v430);
																				v447 = and_r(clt_r(v431, v444), v432);
																				v448 = and_r(v430, v447);
																				v449 = any(&v448);
																				if v449 {
																					v452 = add64(v403, splat64(8u64 as u64));
																					v456 = lda_u16(add64(v452, cat_w(mul_r(splat(2u32 as u32), v431), R([vdupq_n_u32(0); 2]))), v448);
																					v457 = v456;
																					v459 = lda_u64(add64(a0, splat64(280u64 as u64)), v448);
																					v466 = bsl_r(v448, ceq_r(v457, and_r((lo::<2, 4>(shrv64(v459, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v431), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v432);
																					v467 = bic_r(v448, v393);
																					v468 = any(&v467);
																					if v468 {
																						v472 = bsl_r(v467, add_r(v431, splat(1u32 as u32)), v431);
																						(v430, v431, v432) = (v467, v472, v466);
																						continue 'l74;
																					} else {
																						v435 = v466;
																						break 'b79;
																					}
																				} else {
																					v435 = v432;
																					break 'b79;
																				}
																			} else {
																				v435 = v432;
																				break 'b79;
																			}
																		}
																		'b86: {
																			v436 = bic_r(v398, v393);
																			v438 = ceq_r(v435, R([vdupq_n_u32(0); 2]));
																			v439 = and_r(v436, v438);
																			v440 = bic_r(v436, v439);
																			v441 = bic_r(v440, v393);
																			v442 = any(&v441);
																			if v442 {
																				'b87: {
																					v475 = and_r(v441, v409);
																					v476 = any(&v475);
																					if v476 {
																						sta_u32(v80, v475, splat(4u32 as u32));
																						ic9ee87fa6ae1371e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v475, a0, v403);
																						v485 = orr_r(v393, v475);
																						v488 = v485;
																						break 'b87;
																					} else {
																						v488 = v393;
																						break 'b87;
																					}
																				}
																				v489 = bic_r(v441, v439);
																				v490 = bic_r(v489, v488);
																				v491 = any(&v490);
																				if v491 {
																					(v495, v496, v497) = (v490, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
																					'l92: loop {
																						'b97: {
																							v498 = any(&v495);
																							if v498 {
																								v516 = lda_u32(v87, v495);
																								v518 = clt_r(v496, v516);
																								v519 = and_r(v495, v518);
																								v520 = any(&v519);
																								if v520 {
																									v523 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																									v524 = (words2(v496)[first(&v519)] as u32);
																									v525 = id089bf0b1e29a071(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v519, a0, v524);
																									v527 = ie813978ce3be84b1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v519, v523, 0u32, v497, v525);
																									v528 = bsl_w(v519, v527, v497);
																									v529 = bic_r(v519, v488);
																									v530 = any(&v529);
																									if v530 {
																										v534 = bsl_r(v529, add_r(v496, splat(1u32 as u32)), v496);
																										(v495, v496, v497) = (v529, v534, v528);
																										continue 'l92;
																									} else {
																										v500 = v528;
																										break 'b97;
																									}
																								} else {
																									v500 = v497;
																									break 'b97;
																								}
																							} else {
																								v500 = v497;
																								break 'b97;
																							}
																						}
																						v501 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																						v502 = (words2(v392)[first(&v490)] as u32);
																						v503 = i60f67929296d798f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v490, v501, 0u32, v502, v500);
																						sta_u32(v80, v490, splat(1u32 as u32));
																						sta_u32(add64(a0, splat64(324u64 as u64)), v490, v392);
																						sta_u32(v72, v490, (lo::<2, 4>(shr64(v503, (32u64 as u32) % 64))));
																						v510 = lda_u32(v72, v490);
																						sta_u32(v76, v490, add_r(v510, (lo::<2, 4>(v503))));
																						v514 = orr_r(v488, v490);
																						v479 = v514;
																						break 'b86;
																					}
																				} else {
																					v479 = v488;
																					break 'b86;
																				}
																			} else {
																				v479 = v393;
																				break 'b86;
																			}
																		}
																		v480 = bic_r(v398, v479);
																		v481 = any(&v480);
																		if v481 {
																			v538 = bsl_r(v480, add_r(v392, splat(1u32 as u32)), v392);
																			(v391, v392, v393) = (v480, v538, v479);
																			continue 'l61;
																		} else {
																			v387 = v479;
																			break 'b62;
																		}
																	}
																} else {
																	v387 = v393;
																	break 'b62;
																}
															} else {
																v387 = v393;
																break 'b62;
															}
														}
													} else {
														v387 = v335;
														break 'b62;
													}
												}
												v388 = bic_r(v295, v387);
												v389 = any(&v388);
												if v389 {
													v542 = bsl_r(v388, add_r(v280, splat(1u32 as u32)), v280);
													(v279, v280, v281) = (v388, v542, v387);
													continue 'l37;
												} else {
													v284 = v387;
													break 'b45;
												}
											} else {
												v284 = v281;
												break 'b45;
											}
										} else {
											v284 = v281;
											break 'b45;
										}
									}
									v285 = bic_r(v229, v284);
									v286 = any(&v285);
									if v286 {
										v546 = ceq_r(v236, splat(0u32 as u32));
										v547 = and_r(v285, v546);
										v548 = orr_r(v284, v547);
										v549 = bic_r(v285, v548);
										v550 = any(&v549);
										if v550 {
											v553 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
											v554 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
											(v557, v558, v559) = (v549, v553, v554);
											'l59: loop {
												'b71: {
													v560 = any(&v557);
													if v560 {
														v568 = clt_r(v558, v559);
														v569 = and_r(v557, v568);
														v570 = any(&v569);
														if v570 {
															v574 = R(core::array::from_fn(|r| vshlq_u32(add_r(v558, v559).0[r], vdupq_n_s32(-1))));
															v575 = i6cca567203e6dce4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v569, a0, v50, v574, v236);
															v577 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v575.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v578 = and_r(v569, v577);
															v579 = bic_r(v569, v577);
															v581 = bsl_r(v578, add_r(v574, splat(1u32 as u32)), v558);
															v582 = bsl_r(v579, v574, v559);
															v583 = bic_r(v569, v548);
															(v557, v558, v559) = (v583, v581, v582);
															continue 'l59;
														} else {
															break 'b71;
														}
													} else {
														break 'b71;
													}
												}
												sta_u32(v80, v549, splat(0u32 as u32));
												sta_u32(add64(a0, splat64(336u64 as u64)), v549, v236);
												sta_u32(v72, v549, v558);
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
		i4aebcfe273cb4102(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, v44, a1);
		return ;
	}
}

/// `plan_lines_fold_items`'s chunk of every lane.
pub(super) unsafe fn ifa0e0b6448c6d141(cx: Cx) {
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
	ie7636a3e1150bb0b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_ranks_items_n`, called.
pub(super) unsafe fn ifa3c5dd01add59f4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v82: R<4>;
	let mut v86: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 59904, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 39936, 64);
		cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v41 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
		v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v3);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			'b9: {
				v49 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				v51 = lda_u32(add64(v49, splat64(20u64 as u64)), v46);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v46, 64);
				v53 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v55 = lda_u32(add64(v53, splat64(0u64 as u64)), v46);
				v57 = cgt_r(v51, v55);
				v58 = bic_r(v46, v57);
				v59 = bsl_r(v58, v55, v51);
				v60 = fla(cx.fp as u64 + 25600, 216);
				v61 = (l64(v10)[first(&v46)] as u64);
				v63 = eq64(v10, splat64(v61 as u64));
				v64 = bic_r(v46, v63);
				v65 = any(&v64);
				if v65 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v10);
					v71 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b9;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v61);
					v75 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b9;
				}
			}
			'b12: {
				v78 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v79 = fla(cx.fp as u64 + 32512, 216);
				if v65 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v10);
					v82 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b12;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v61);
					v86 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b12;
				}
			}
			v90 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v91 = add_r(v78, v90);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v46, 64);
			v93 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v95 = lda_u32(add64(v93, splat64(4u64 as u64)), v46);
			v96 = mul_r(v91, v95);
			v98 = cgt_r(v59, v96);
			v99 = bic_r(v46, v98);
			v101 = bsl_r(v46, bsl_r(v99, v96, v59), splat(0u32 as u32));
			v68 = v101;
			break 'b8;
		} else {
			v68 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v68;
}

/// `merge_stats_items_inner`, called.
pub(super) unsafe fn ifa4abecb46693a20(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i62b50c5db43dfc35(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_run_key`, called.
pub(super) unsafe fn ifa5edc0c0c58cb36(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v20: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	v1 = k;
	v12 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v13 = iebc7af6948950cc6(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v12, a1);
	(v15, v16, v17) = (v1, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v22 = add_r(a1, splat(8u32 as u32));
				v25 = ld_u32((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v15, v22), 1);
				v28 = and_r(clt_r(v16, v25), v17);
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					'b9: {
						v36 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
						v37 = and_r(v29, v36);
						v38 = any(&v37);
						if v38 {
							v41 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v37, splat64(a2 as u64), a3, v16);
							v46 = i2fa66f30d4d9f0ec(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v37, a0, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v16)))));
							v48 = bsl_r(v37, eq64(v41, v46), v17);
							v51 = v48;
							break 'b9;
						} else {
							v51 = v17;
							break 'b9;
						}
					}
					if v30 {
						v54 = bsl_r(v29, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17) = (v29, v54, v51);
						continue 'l1;
					} else {
						v20 = v51;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `enc_sample_wraps`, called.
pub(super) unsafe fn ifa7385be2427a2f6(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: bool;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v40: R<2>;
	let mut v49: u32;
	let mut v92: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v79: u32;
	let mut v82: u32;
	let mut v87: u32;
	'b5: {
		v2 = k;
		v15 = (l64(a0)[first(&v2)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			if ((0u32 < a2)) {
				(v27, v28) = (0u32, splat(if false { u32::MAX } else { 0 }));
				'l6: loop {
					'b11: {
						v29 = v27.checked_div(128u32).unwrap_or(0);
						v30 = any(&v2);
						if v30 {
							'b12: {
								v42 = v29.wrapping_mul(128u32);
								v43 = v27.wrapping_add(256u32);
								v44 = (v43 < a2);
								if v44 {
									v49 = v43;
									break 'b12;
								} else {
									v49 = a2;
									break 'b12;
								}
							}
							if ((v42 < v49)) {
								(v34, v35) = (v28, v29);
								'l19: loop {
									'b24: {
										v36 = v34;
										v37 = bic_r(v2, v36);
										v38 = any(&v37);
										if v38 {
											v54 = add64(a0, splat64(248u64 as u64));
											v55 = lda_u64(v54, v37);
											v56 = fla(cx.fp as u64 + 13312, 104);
											cpy(at((cx.fp as u64 + 13312), iota(0), 104), l64(v54), &v37, 104);
											v58 = fla(cx.fp as u64 + 13348, 104);
											v59 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 104);
											v60 = fla(cx.fp as u64 + 13400, 104);
											v61 = ld_u32(((cx.fp as u64 + 13400)) as *const u8, iota(0), 104);
											v71 = lda_u32(add64(v55, cat_w(add_r(add_r(v59, mul_r(add_r(mul_r(add_r(mul_r(splat(a1 as u32), v61), splat(v35 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v37);
											v74 = bsl_r(v37, cne_r(R(core::array::from_fn(|r| vshlq_u32(v71.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32)), v34);
											v77 = v74;
											break 'b24;
										} else {
											v77 = v34;
											break 'b24;
										}
									}
									if v30 {
										v79 = v35.wrapping_add(1u32);
										if v30 {
											'b31: {
												v82 = v79.wrapping_mul(128u32);
												if v44 {
													v87 = v43;
													break 'b31;
												} else {
													v87 = a2;
													break 'b31;
												}
											}
											if ((v82 < v87)) {
												(v34, v35) = (v77, v79);
												continue 'l19;
											} else {
												v40 = v77;
												break 'b11;
											}
										} else {
											v40 = v77;
											break 'b11;
										}
									} else {
										v40 = v77;
										break 'b11;
									}
								}
							} else {
								v40 = v28;
								break 'b11;
							}
						} else {
							v40 = v28;
							break 'b11;
						}
					}
					if v30 {
						v92 = v27.wrapping_add(2048u32);
						if v30 {
							if ((v92 < a2)) {
								(v27, v28) = (v92, v40);
								continue 'l6;
							} else {
								v25 = v40;
								break 'b5;
							}
						} else {
							v25 = v40;
							break 'b5;
						}
					} else {
						v25 = v40;
						break 'b5;
					}
				}
			} else {
				v25 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v23 = i2fb6bf03f1588d20(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, a1, a2);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `merge_enc`'s chunk of every lane.
pub(super) unsafe fn ifa94b2d94486a9e5(cx: Cx) {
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
	i87c60a6b1224ee33(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_px_code`, called.
pub(super) unsafe fn ifb0ea354471bf9a1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v1: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v30: bool;
	let mut v28: bool;
	let mut v60: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v47: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v78: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v93: u32;
	'b3: {
		v1 = k;
		v20 = i7af7547b0a3ef9cb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a3);
		v21 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v20, a4);
		v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
		v25 = (v24 == 6u32);
		if v25 {
			v30 = v25;
			break 'b3;
		} else {
			v28 = (v24 == 8u32);
			v30 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v30 {
			v60 = 0u32;
			break 'b6;
		} else {
			v35 = a0.wrapping_add(((v21.wrapping_add(12u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((((v36 & 255u32)) != 255u32)) {
				v60 = 0u32;
				break 'b6;
			} else {
				if ((v24 == 7u32)) {
					v60 = 0u32;
					break 'b6;
				} else {
					if ((v24 == 5u32)) {
						v60 = 0u32;
						break 'b6;
					} else {
						v47 = (((v35 as u64)) as *const u32).read_unaligned();
						if ((((v47.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v60 = 0u32;
							break 'b6;
						} else {
							v56 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v57 = i434e77a1a391f423(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a1, v56);
							if ((v57 == 4294967295u32)) {
								v60 = 0u32;
								break 'b6;
							} else {
								v69 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v57).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v69 == 4294967295u32)) {
									v60 = 0u32;
									break 'b6;
								} else {
									if ((v69.checked_div(8u32).unwrap_or(0) != a2)) {
										v60 = 0u32;
										break 'b6;
									} else {
										v78 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v84 = (((a1.wrapping_add(((v78.wrapping_add(128u32.wrapping_mul(v69)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((!((v84 != 0u32)))) {
											v60 = 0u32;
											break 'b6;
										} else {
											v89 = v69.checked_rem(8u32).unwrap_or(0);
											v90 = i876484710c5a5a4c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v21);
											v93 = ((v89 | v90.wrapping_shl(8u32 as u32))).wrapping_add(1u32);
											v60 = v93;
											break 'b6;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v60;
}

