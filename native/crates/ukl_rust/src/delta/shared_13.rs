//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_measure`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i23b4ed4b1b0f0be7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v7: R<2>;
	let mut v18: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v187: i64;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v136: u32;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v149: u32;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v184: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v238: R<4>;
	let mut v385: u64;
	let mut v239: R<4>;
	let mut v386: u64;
	let mut v240: R<4>;
	let mut v387: u64;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: u32;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v283: u32;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v288: bool;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v309: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v375: u32;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v323: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v331: R<4>;
	let mut v388: u64;
	let mut v332: R<4>;
	let mut v389: u64;
	let mut v333: R<4>;
	let mut v390: u64;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v367: u32;
	v7 = k;
	v18 = R([vdupq_n_u32(0); 2]);
	v35 = add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), a2));
	v37 = add64(splat64(a1 as u64), cat_w(v35, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v35); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v39 = add_r(v35, splat(4u32 as u32));
	v41 = add64(splat64(a1 as u64), cat_w(v39, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v39); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(v35, splat(8u32 as u32));
	v45 = add64(splat64(a1 as u64), cat_w(v43, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v43); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v47 = add_r(v35, splat(12u32 as u32));
	v49 = add64(splat64(a1 as u64), cat_w(v47, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v47); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v51 = i8147f2e086876b9f(cx, fp.wrapping_add(15872), v7[0], v7[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1]);
	v53 = ceq_r(v51, splat(4294967295u32 as u32));
	v54 = and_r(v7, v53);
	v55 = bic_r(v7, v54);
	v56 = any(&v55);
	if v56 {
		v58 = add64(a0, splat64(176u64 as u64));
		v59 = lda_u32(v58, v55);
		v60 = { let c0: R<2> = splat(0u32 as u32); i5d86051d23bf3d2a(cx, fp.wrapping_add(15872), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], v59[0], v59[1], a2[0], a2[1], c0[0], c0[1]) };
		v61 = lda_u32(v58, v55);
		v62 = { let c0: R<2> = splat(1u32 as u32); i5d86051d23bf3d2a(cx, fp.wrapping_add(15872), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], v61[0], v61[1], a2[0], a2[1], c0[0], c0[1]) };
		v63 = { let c0: R<4> = splat64(a1 as u64); i3ecc402666c21f81(cx, fp.wrapping_add(15872), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], v60[0], v60[1], v60[2], v60[3], v62[0], v62[1], v62[2], v62[3]) };
		v64 = { let c0: R<2> = splat(if true { u32::MAX } else { 0 }); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); ied9e3b71406b7e66(cx, fp.wrapping_add(15872), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], v60[0], v60[1], v60[2], v60[3], v62[0], v62[1], v62[2], v62[3], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
		(v67, v68, v69, v70, v71, v72, v73) = (v55, v64, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v74 = any(&v67);
				if v74 {
					v80 = cne_r(v68, splat(4294967295u32 as u32));
					v81 = and_r(v67, v80);
					v82 = any(&v81);
					if v82 {
						'b13: {
							v85 = add64(a0, splat64(180u64 as u64));
							v86 = lda_u32(v85, v81);
							v87 = { let c0: R<2> = splat(2u32 as u32); i5d86051d23bf3d2a(cx, fp.wrapping_add(23552), v81[0], v81[1], a0[0], a0[1], a0[2], a0[3], v86[0], v86[1], v68[0], v68[1], c0[0], c0[1]) };
							v88 = bsl_w(v81, v87, v69);
							v89 = lda_u32(v85, v81);
							v90 = { let c0: R<2> = splat(3u32 as u32); i5d86051d23bf3d2a(cx, fp.wrapping_add(23552), v81[0], v81[1], a0[0], a0[1], a0[2], a0[3], v89[0], v89[1], v68[0], v68[1], c0[0], c0[1]) };
							v91 = bsl_w(v81, v90, v70);
							v92 = bsl_r(v81, splat(if false { u32::MAX } else { 0 }), v71);
							v93 = i074d5093eb866b94(cx, fp.wrapping_add(15872), v81[0], v81[1], a0[0], a0[1], a0[2], a0[3], v60[0], v60[1], v60[2], v60[3], v62[0], v62[1], v62[2], v62[3], v88[0], v88[1], v88[2], v88[3], v91[0], v91[1], v91[2], v91[3]);
							v94 = lda_u32(v85, v81);
							v95 = { let c0: R<2> = splat(4u32 as u32); i5d86051d23bf3d2a(cx, fp.wrapping_add(15872), v81[0], v81[1], a0[0], a0[1], a0[2], a0[3], v94[0], v94[1], v68[0], v68[1], c0[0], c0[1]) };
							v97 = bsl_r(v81, add_r(v72, splat(1u32 as u32)), v72);
							v98 = cgt_r(v93, splat(16u32 as u32));
							v101 = and_r(v98, ceq_r(v73, splat(0u32 as u32)));
							v102 = and_r(v81, v101);
							v103 = bsl_r(v102, splat(2u32 as u32), v73);
							v105 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
							v108 = eq64(v95, splat64(((v105 as i64)) as u64));
							v109 = and_r(v81, v108);
							v110 = any(&v109);
							if v110 {
								v113 = lda_u32(v85, v109);
								v114 = { let c0: R<2> = splat(5u32 as u32); i5d86051d23bf3d2a(cx, fp.wrapping_add(15872), v109[0], v109[1], a0[0], a0[1], a0[2], a0[3], v113[0], v113[1], v68[0], v68[1], c0[0], c0[1]) };
								v116 = ceq_r(v93, splat(0u32 as u32));
								v117 = bic_r(v109, v116);
								v120 = { let c0: R<2> = bsl_r(v117, sub_r(v93, splat(1u32 as u32)), splat(0u32 as u32)); i282f35fb45b46103(cx, fp.wrapping_add(15872), v109[0], v109[1], a1, v114[0], v114[1], v114[2], v114[3], c0[0], c0[1]) };
								v121 = ceq_r(v120, splat(4294967295u32 as u32));
								v124 = and_r(v121, ceq_r(v103, splat(0u32 as u32)));
								v125 = and_r(v109, v124);
								v126 = bsl_r(v125, splat(10u32 as u32), v103);
								(v129, v130) = (v109, v126);
								break 'b13;
							} else {
								(v129, v130) = (v18, v103);
								break 'b13;
							}
						}
						'b21: {
							v131 = bic_r(v81, v129);
							v132 = bic_r(v131, v54);
							v133 = any(&v132);
							if v133 {
								'b24: {
									v136 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
									v138 = eq64(v95, splat64(((v136 as i64)) as u64));
									v139 = v138;
									v140 = bic_r(v132, v139);
									v141 = any(&v140);
									if v141 {
										v149 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
										v152 = bsl_r(v140, eq64(v95, splat64(((v149 as i64)) as u64)), v138);
										v155 = v152;
										break 'b24;
									} else {
										v155 = v138;
										break 'b24;
									}
								}
								v156 = v155;
								v157 = and_r(v132, v156);
								v158 = orr_r(v129, v157);
								v159 = bic_r(v132, v158);
								v160 = bic_r(v159, v54);
								v161 = any(&v160);
								if v161 {
									v163 = fla((fp as u64).wrapping_add(10496), 4);
									v164 = lda_u32(v85, v160);
									v165 = { let c0: R<2> = splat(5u32 as u32); i5d86051d23bf3d2a(cx, fp.wrapping_add(15872), v160[0], v160[1], a0[0], a0[1], a0[2], a0[3], v164[0], v164[1], v68[0], v68[1], c0[0], c0[1]) };
									v166 = i89c520f2b19b165a(cx, fp.wrapping_add(15872), v160[0], v160[1], a1, v165[0], v165[1], v165[2], v165[3], v93[0], v93[1]);
									{ let v = v166; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v160, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v168 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v169 = cne_r(v168, splat(4294967295u32 as u32));
									v171 = and_r(v169, ceq_r(v63, R([vdupq_n_u32(0); 2])));
									v172 = v171;
									v173 = and_r(v160, v172);
									v174 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v176 = and_r(v171, cne_r(v174, splat(6u32 as u32)));
									v179 = and_r(v176, ceq_r(v130, splat(0u32 as u32)));
									v180 = and_r(v160, v179);
									v181 = bsl_r(v180, splat(3u32 as u32), v130);
									v144 = v181;
									break 'b21;
								} else {
									v144 = v130;
									break 'b21;
								}
							} else {
								v144 = v130;
								break 'b21;
							}
						}
						v145 = bic_r(v81, v54);
						v146 = any(&v145);
						if v146 {
							v184 = ied9e3b71406b7e66(cx, fp.wrapping_add(15872), v145[0], v145[1], a0[0], a0[1], a0[2], a0[3], v60[0], v60[1], v60[2], v60[3], v62[0], v62[1], v62[2], v62[3], v92[0], v92[1], v88[0], v88[1], v88[2], v88[3], v91[0], v91[1], v91[2], v91[3]);
							(v67, v68, v69, v70, v71, v72, v73) = (v145, v184, v88, v91, v92, v97, v144);
							continue 'l3;
						} else {
							(v76, v77) = (v97, v144);
							break 'b8;
						}
					} else {
						(v76, v77) = (v72, v73);
						break 'b8;
					}
				} else {
					(v76, v77) = (v72, v73);
					break 'b8;
				}
			}
			if v56 {
				'b18: {
					v187 = ((-1i64 as i32) as i64);
					v188 = { let c0: R<4> = splat64(v187 as u64); let c1: R<4> = splat64(v187 as u64); i074d5093eb866b94(cx, fp.wrapping_add(15872), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], v60[0], v60[1], v60[2], v60[3], v62[0], v62[1], v62[2], v62[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3]) };
					v189 = add_r(v35, splat(16u32 as u32));
					v192 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v189), 1);
					v194 = (((a1.wrapping_add(584u64) as u64)) as *const u32).read_unaligned();
					v195 = add_r(v35, splat(20u32 as u32));
					v198 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v195), 1);
					v200 = add_r(splat(v194 as u32), mul_r(splat(168u32 as u32), v198));
					v202 = cgt_r(v76, splat(64u32 as u32));
					v203 = and_r(v55, v202);
					v204 = bic_r(v55, v202);
					v205 = bsl_r(v203, splat(1u32 as u32), v77);
					v206 = cgt_r(v188, splat(16u32 as u32));
					v209 = and_r(v206, ceq_r(v205, splat(0u32 as u32)));
					v210 = and_r(v204, v209);
					v211 = bsl_r(v210, splat(2u32 as u32), v205);
					v212 = ceq_r(v211, splat(0u32 as u32));
					v215 = and_r(v212, cgt_r(v192, splat(0u32 as u32)));
					v216 = and_r(v55, v215);
					v217 = any(&v216);
					if v217 {
						v220 = { let c0: R<4> = splat64(a1 as u64); i07ec6f1fa960c8d1(cx, fp.wrapping_add(15872), v216[0], v216[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], v200[0], v200[1], v192[0], v192[1], v60[0], v60[1], v60[2], v60[3], v62[0], v62[1], v62[2], v62[3], v63[0], v63[1]) };
						v221 = bsl_r(v216, v220, v211);
						v224 = v221;
						break 'b18;
					} else {
						v224 = v211;
						break 'b18;
					}
				}
				'b27: {
					v226 = cne_r(v224, splat(0u32 as u32));
					v227 = and_r(v55, v226);
					v228 = any(&v227);
					if v228 {
						{ let i = words2(v47); stj_u32(v227, v224, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v231 = orr_r(v54, v227);
						v234 = v231;
						break 'b27;
					} else {
						v234 = v54;
						break 'b27;
					}
				}
				v235 = bic_r(v55, v234);
				v236 = any(&v235);
				if v236 {
					v238 = fla((fp as u64).wrapping_add(10496), 4);
					v385 = (fp as u64).wrapping_add(10496);
					v239 = fla((fp as u64).wrapping_add(10752), 4);
					v386 = (fp as u64).wrapping_add(10752);
					v240 = fla((fp as u64).wrapping_add(11008), 4);
					v387 = (fp as u64).wrapping_add(11008);
					v241 = { let c0: R<4> = splat64(a1 as u64); let c1: R<2> = splat(0u32 as u32); i1475948a0a0cd0cb(cx, fp.wrapping_add(15872), v235[0], v235[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], v60[0], v60[1], v60[2], v60[3], v62[0], v62[1], v62[2], v62[3], 0u32, c1[0], c1[1], v200[0], v200[1], v192[0], v192[1], v385, v386, v387) };
					v242 = v63;
					v243 = bic_r(v235, v242);
					v245 = add_r(v241, bsl_r(v243, splat(1u32 as u32), splat(0u32 as u32)));
					v246 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v249 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v245, splat(1u32 as u32))));
					v252 = add_r(v249, mul_r(splat(4u32 as u32), add_r(v246, v188)));
					v253 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v255 = bsl_r(v243, add_r(splat(2u32 as u32), v253), splat(1u32 as u32));
					v256 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					(v259, v260, v261, v262, v263, v264) = (v235, 0u32, v252, v245, v256, v255);
					'l32: loop {
						'b37: {
							v265 = any(&v259);
							if v265 {
								v273 = clt_r(splat(v260 as u32), v192);
								v274 = and_r(v259, v273);
								v275 = any(&v274);
								if v275 {
									'b43: {
										v278 = 168u32.wrapping_mul(v260);
										v279 = add_r(v200, splat(v278 as u32));
										if v275 {
											(v282, v283, v284, v285, v286, v287) = (v274, 1u32, v261, v262, v263, v264);
											'l42: loop {
												'b48: {
													v288 = (v283 == 1u32);
													if v288 {
														v299 = add_r(v279, splat(32u32 as u32));
														v302 = ld_u32(base_on(&v282, 0u64.wrapping_add((a1 as u64))), ix_on(v282, v299), 1);
														v309 = v302;
														break 'b48;
													} else {
														v304 = add_r(v279, splat(36u32 as u32));
														v307 = ld_u32(base_on(&v282, 0u64.wrapping_add((a1 as u64))), ix_on(v282, v304), 1);
														v309 = v307;
														break 'b48;
													}
												}
												'b51: {
													if v288 {
														v311 = add_r(v279, splat(16u32 as u32));
														v314 = ld_u32(base_on(&v282, 0u64.wrapping_add((a1 as u64))), ix_on(v282, v311), 1);
														v315 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(v314.0[r]); r += 1; } R(_o) };
														v323 = v315;
														break 'b51;
													} else {
														v317 = add_r(v279, splat(12u32 as u32));
														v320 = ld_u32(base_on(&v282, 0u64.wrapping_add((a1 as u64))), ix_on(v282, v317), 1);
														v321 = add_r(v320, splat(1u32 as u32));
														v323 = v321;
														break 'b51;
													}
												}
												'b54: {
													v325 = ceq_r(v309, splat(0u32 as u32));
													v326 = and_r(v282, v325);
													v327 = bic_r(v282, v326);
													v328 = bic_r(v327, v234);
													v329 = any(&v328);
													if v329 {
														v331 = fla((fp as u64).wrapping_add(14080), 4);
														v388 = (fp as u64).wrapping_add(14080);
														v332 = fla((fp as u64).wrapping_add(14336), 4);
														v389 = (fp as u64).wrapping_add(14336);
														v333 = fla((fp as u64).wrapping_add(14592), 4);
														v390 = (fp as u64).wrapping_add(14592);
														v334 = { let c0: R<4> = splat64(a1 as u64); i1475948a0a0cd0cb(cx, fp.wrapping_add(15872), v328[0], v328[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], v60[0], v60[1], v60[2], v60[3], v62[0], v62[1], v62[2], v62[3], v283, v279[0], v279[1], v200[0], v200[1], v192[0], v192[1], v388, v389, v390) };
														v335 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v338 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v334, splat(1u32 as u32))));
														v341 = add_r(v338, mul_r(splat(4u32 as u32), add_r(v335, v323)));
														v343 = cgt_r(v341, v284);
														v344 = and_r(v328, v343);
														v345 = bsl_r(v344, v341, v284);
														v347 = cgt_r(v334, v285);
														v348 = and_r(v328, v347);
														v349 = bsl_r(v348, v334, v285);
														v350 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v352 = cgt_r(v350, v286);
														v353 = and_r(v328, v352);
														v354 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v355 = bsl_r(v353, v354, v286);
														v357 = bsl_r(v328, add_r(v287, v309), v287);
														(v360, v361, v362, v363) = (v345, v349, v355, v357);
														break 'b54;
													} else {
														(v360, v361, v362, v363) = (v284, v285, v286, v287);
														break 'b54;
													}
												}
												v364 = bic_r(v282, v234);
												v365 = any(&v364);
												if v365 {
													v367 = v283.wrapping_add(1u32);
													if v365 {
														if ((v367 <= 2u32)) {
															(v282, v283, v284, v285, v286, v287) = (v364, v367, v360, v361, v362, v363);
															continue 'l42;
														} else {
															(v290, v291, v292, v293) = (v360, v361, v362, v363);
															break 'b43;
														}
													} else {
														(v290, v291, v292, v293) = (v360, v361, v362, v363);
														break 'b43;
													}
												} else {
													(v290, v291, v292, v293) = (v360, v361, v362, v363);
													break 'b43;
												}
											}
										} else {
											(v290, v291, v292, v293) = (v261, v262, v263, v264);
											break 'b43;
										}
									}
									v294 = bic_r(v274, v234);
									v295 = any(&v294);
									if v295 {
										v375 = v260.wrapping_add(1u32);
										(v259, v260, v261, v262, v263, v264) = (v294, v375, v290, v291, v292, v293);
										continue 'l32;
									} else {
										(v267, v268, v269, v270) = (v290, v293, v291, v292);
										break 'b37;
									}
								} else {
									(v267, v268, v269, v270) = (v261, v264, v262, v263);
									break 'b37;
								}
							} else {
								(v267, v268, v269, v270) = (v261, v264, v262, v263);
								break 'b37;
							}
						}
						if v236 {
							{ let i = words2(v35); stj_u32(v235, v267, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							{ let i = words2(v39); stj_u32(v235, v268, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							{ let i = words2(v43); stj_u32(v235, orr_r(v269, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v270.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
		}
	} else {
		return ;
	}
}

/// `order_rank_items`'s chunk of every lane.
pub(super) unsafe fn i23e6e3e31dec9d88(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i9b2c3a0209595801(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `state_owner`, called.
pub(super) unsafe extern "C" fn i2454f8bfb66f1304(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: bool;
	let mut v39: bool;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v34: R<2>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v53: u32;
	let mut v48: u32;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v49: R<2>;
	let mut v57: u32;
	let mut v60: bool;
	let mut v64: bool;
	let mut v67: bool;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = (a1 != 4294967295u32);
		if v14 {
			v39 = true;
			break 'b3;
		} else {
			v39 = v14;
			break 'b3;
		}
	}
	'b7: {
		if v39 {
			(v16, v17, v18, v19) = (a1, v6, 0u32, v13);
			'l6: loop {
				'b12: {
					v20 = (fp as u64).wrapping_add(9216);
					i03f375d68c48174a(cx, fp.wrapping_add(12288), v1[0], v1[1], a0, v16);
					v22 = (fp as u64).wrapping_add(20992);
					core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
					v25 = (((v20.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v29 = (((v20.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if ((a2 >= v25)) {
						'b13: {
							if ((a2 < v27)) {
								v48 = v16;
								break 'b13;
							} else {
								v48 = 4294967295u32;
								break 'b13;
							}
						}
						v49 = orr_r(v17, v1);
						(v51, v52, v53) = (v49, v16, v48);
						break 'b12;
					} else {
						(v51, v52, v53) = (v17, v29, v19);
						break 'b12;
					}
				}
				v54 = bic_r(v1, v51);
				v55 = any(&v54);
				if v55 {
					v57 = v18.wrapping_add(1u32);
					if v55 {
						'b20: {
							v60 = (v52 != 4294967295u32);
							if v60 {
								v64 = if any(&v54) { ((v57 < 65u32)) } else { v60 };
								v67 = v64;
								break 'b20;
							} else {
								v67 = v60;
								break 'b20;
							}
						}
						if v67 {
							(v16, v17, v18, v19) = (v52, v51, v57, v53);
							continue 'l6;
						} else {
							(v32, v33) = (v51, v53);
							break 'b7;
						}
					} else {
						(v32, v33) = (v51, v53);
						break 'b7;
					}
				} else {
					(v32, v33) = (v51, v53);
					break 'b7;
				}
			}
		} else {
			(v32, v33) = (v6, v13);
			break 'b7;
		}
	}
	v34 = bic_r(v1, v32);
	return (if any(&v34) { 4294967295u32 } else { v33 });
}

/// `ch_next_step`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i24ac430c1d8dc842(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: i64, a3: bool, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8960), 384);
			v19 = (fp as u64).wrapping_add(41728);
			v20 = (fp as u64).wrapping_add(54016);
			i8de0fde1f88efb1f(cx, fp.wrapping_add(78848), v2[0], v2[1], a0, v14);
			v22 = (fp as u64).wrapping_add(97280);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 384);
			core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 384);
			v25 = (fp as u64).wrapping_add(42032);
			(((v25 as u64)) as *mut u32).write_unaligned(2u32);
			v27 = (fp as u64).wrapping_add(42008);
			(((v27 as u64)) as *mut u64).write_unaligned(16u64);
			v29 = (fp as u64).wrapping_add(41992);
			(((v29 as u64)) as *mut i64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(42000);
			(((v31 as u64)) as *mut i64).write_unaligned(a2);
			v33 = (fp as u64).wrapping_add(66560);
			core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 384);
			v35 = (fp as u64).wrapping_add(21248);
			core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 384);
			cpy(at((fp as u64).wrapping_add(8960), iota(0), 384), [(v35 as u64); 8], &v2, 384);
			v38 = i05f4473db8dbb2a9(cx, fp.wrapping_add(34816), v2[0], v2[1], v18[0], v18[1], v18[2], v18[3]);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = { let c0: R<2> = splat(v14 as u32); let c1: R<2> = splat(2u32 as u32); ib1bfd41682c3cedf(cx, fp.wrapping_add(34816), v51[0], v51[1], a0, c0[0], c0[1], v43[0], v43[1], c1[0], c1[1]) };
							v56 = { let c0: R<2> = splat(v14 as u32); let c1: R<2> = splat(3u32 as u32); ib1bfd41682c3cedf(cx, fp.wrapping_add(34816), v51[0], v51[1], a0, c0[0], c0[1], v43[0], v43[1], c1[0], c1[1]) };
							v57 = (!a3);
							if v57 {
								v60 = lt64s(a4, v55);
								v61 = eq64(a4, v55);
								v66 = bsl_r(v51, ceq_r(orr_r(v60, and_r(v61, lt64s(a5, v56))), R([vdupq_n_u32(0); 2])), splat(if v57 { u32::MAX } else { 0 }));
								v69 = v66;
								break 'b11;
							} else {
								v69 = splat(if v57 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v70 = v69;
							v71 = and_r(v51, v70);
							v72 = bic_r(v51, v71);
							v73 = any(&v72);
							if v73 {
								'b17: {
									v75 = ceq_r(v44, splat(4294967295u32 as u32));
									v76 = v75;
									v77 = bic_r(v72, v76);
									v78 = any(&v77);
									if v78 {
										v85 = lt64s(v55, v45);
										v86 = eq64(v55, v45);
										v90 = bsl_r(v77, orr_r(v85, and_r(v86, lt64s(v56, v46))), v75);
										v93 = v90;
										break 'b17;
									} else {
										v93 = v75;
										break 'b17;
									}
								}
								v94 = v93;
								v95 = and_r(v72, v94);
								v96 = bsl_r(v95, v43, v44);
								v97 = bsl_w(v95, v55, v45);
								v98 = bsl_w(v95, v56, v46);
								(v81, v82, v83) = (v96, v97, v98);
								break 'b16;
							} else {
								(v81, v82, v83) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v100 = i05f4473db8dbb2a9(cx, fp.wrapping_add(34816), v51[0], v51[1], v18[0], v18[1], v18[2], v18[3]);
							(v42, v43, v44, v45, v46) = (v51, v100, v81, v82, v83);
							continue 'l4;
						} else {
							v40 = v81;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `wv_index`, called.
pub(super) unsafe extern "C" fn i24e62f093497bd70(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = add64(a0, splat64(8u64 as u64));
	v11 = lda_u64(v10, v1);
	v12 = add64(a0, splat64(40u64 as u64));
	v13 = lda_u64(v10, v1);
	v14 = ia95017a6ebd50c41(cx, fp.wrapping_add(3072), v1[0], v1[1], v11[0], v11[1], v11[2], v11[3], v12[0], v12[1], v12[2], v12[3], v13[0], v13[1], v13[2], v13[3], a1[0], a1[1]);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i394dff1897db63f9(cx, fp.wrapping_add(2048), v34[0], v34[1], a0[0], a0[1], a0[2], a0[3], v17[0], v17[1]);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i273dab9710d4264f(cx, fp.wrapping_add(2048), v34[0], v34[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v17[0], v17[1]);
						(v16, v17, v18, v19) = (v34, v47, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `ukl_tg_exclusive_sum_u64`, called.
pub(super) unsafe extern "C" fn i24f5d11ca8cbfe75(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32, a3: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v19: R<4>;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v34: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v51: R<4>;
	let mut v60: u32;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v63: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: u64;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v97: u32;
	v3 = k;
	v15 = and_r(a1, splat(7));
	v16 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
	v17 = a2.checked_div(8u32).unwrap_or(0);
	(v19, v20) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v21 = id6871cb91f0bf990(cx, fp.wrapping_add(3584), v3[0], v3[1], v19[0], v19[1], v19[2], v19[3], v20);
			v23 = cge_r(v15, splat(v20 as u32));
			v24 = and_r(v3, v23);
			v26 = bsl_w(v24, add64(v19, v21), v19);
			v27 = any(&v3);
			if v27 {
				v34 = v20.wrapping_shl(1u32 as u32);
				if v27 {
					if ((v34 < 8u32)) {
						(v19, v20) = (v26, v34);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b11: {
			v30 = ceq_r(v15, splat(7u32 as u32));
			v31 = and_r(v3, v30);
			v32 = any(&v31);
			if v32 {
				v42 = mul_r(splat(2u32 as u32), v16);
				v45 = add64(splat64(a3 as u64), mul64(cat_w(v42, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v42, 4, v31, (lo::<2, 4>(v26)));
				v48 = add_r(v42, splat(1u32 as u32));
				v51 = add64(splat64(a3 as u64), mul64(cat_w(v48, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v48, 4, v31, (lo::<2, 4>(shr64(v26, (32u64 as u32) % 64))));
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v17)) {
				(v60, v61, v62) = (0u32, splat64(0u64 as u64), 0u64);
				'l14: loop {
					v63 = 2u32.wrapping_mul(v60);
					v68 = (((a3.wrapping_add((((v63.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v70 = ((v68 as u64)).wrapping_shl(32u64 as u32);
					v74 = (((a3.wrapping_add((((v63 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v70 | ((v74 as u64)));
					v78 = clt_r(splat(v60 as u32), v16);
					v79 = bic_r(v3, v78);
					v81 = add64(v61, bsl_w(v79, splat64(0u64 as u64), splat64(v76 as u64)));
					v82 = v62.wrapping_add(v76);
					if v27 {
						v97 = v60.wrapping_add(1u32);
						if v27 {
							if ((v97 < v17)) {
								(v60, v61, v62) = (v97, v81, v82);
								continue 'l14;
							} else {
								(v84, v85) = (v81, v82);
								break 'b15;
							}
						} else {
							(v84, v85) = (v81, v82);
							break 'b15;
						}
					} else {
						(v84, v85) = (v81, v82);
						break 'b15;
					}
				}
			} else {
				(v84, v85) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v88 = sub64(add64(v84, v26), a0);
		v89 = fla((fp as u64).wrapping_add(3072), 4);
		{ let v: R<4> = v88; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v: R<4> = splat64(v85 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		return ;
	}
}

/// `rr_next`, called.
pub(super) unsafe extern "C" fn i25243438275094d0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	'b3: {
		v0 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = (((v7 as u64)) as *const u64).read_unaligned();
		v9 = a0.wrapping_add(40u64);
		v10 = (((v7 as u64)) as *const u64).read_unaligned();
		v11 = i8b395a119c907b9c(cx, fp.wrapping_add(1536), v0[0], v0[1], v8, v9, v10, a2);
		v12 = (((v7 as u64)) as *const u64).read_unaligned();
		v13 = (((v7 as u64)) as *const u64).read_unaligned();
		v14 = i8b395a119c907b9c(cx, fp.wrapping_add(1536), v0[0], v0[1], v12, v9, v13, a1);
		if ((v11 < v14)) {
			v19 = v11;
			break 'b3;
		} else {
			v19 = 4294967295u32;
			break 'b3;
		}
	}
	return v19;
}

/// `po_estimate`, called.
pub(super) unsafe extern "C" fn i25393e2682c061b1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v3: R<2>;
	let mut v210: R<4>;
	let mut v211: u64;
	let mut v212: u64;
	let mut v213: R<4>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v40: R<4>;
	let mut v49: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v163: R<2>;
	let mut v164: u32;
	let mut v165: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v166: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v157: u32;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v168: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v169: R<4>;
	let mut v118: bool;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v203: R<4>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v207: u32;
	let mut v146: bool;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	'b3: {
		v3 = k;
		v210 = fla((fp as u64).wrapping_add(0), 4);
		v211 = (fp as u64).wrapping_add(0);
		v212 = a6.wrapping_sub(v211);
		v213 = add64(v210, splat64(v212 as u64));
		v13 = R([vdupq_n_u32(0); 2]);
		v14 = 0u64;
		v19 = 0u32;
		v23 = iddb7ccbde7a70a91(cx, fp.wrapping_add(16384), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v212 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v212 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v26 = ceq_r(a4, splat(0u32 as u32));
		v27 = and_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v30 = i07c44e30126233ed(cx, fp.wrapping_add(16384), v27[0], v27[1], a5[0], a5[1], a5[2], a5[3], 65536u64);
			(v33, v34) = (v27, v30);
			break 'b3;
		} else {
			(v33, v34) = (v13, splat64(v14 as u64));
			break 'b3;
		}
	}
	'b7: {
		v35 = bic_r(v3, v33);
		v36 = any(&v35);
		if v36 {
			(v42, v43, v44, v45, v46, v47, v48) = (v35, 0u32, splat64(v14 as u64), splat(v19 as u32), splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v49 = any(&v42);
					if v49 {
						v55 = clt_r(splat(v43 as u32), v23);
						v58 = and_r(v55, splat(if ((v43 < 16u32)) { u32::MAX } else { 0 }));
						v59 = and_r(v42, v58);
						v60 = any(&v59);
						if v60 {
							'b19: {
								v66 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((v43 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
								v67 = and_r(v59, v66);
								v68 = bic_r(v59, v67);
								v69 = bic_r(v68, v33);
								v70 = any(&v69);
								if v70 {
									'b21: {
										v73 = fla((fp as u64).wrapping_add(13824), 8);
										v74 = lda_u64(a1, v69);
										v75 = add64(a1, splat64(72u64 as u64));
										v76 = lda_u64(a1, v69);
										v77 = i6b7262bd3e717b37(cx, fp.wrapping_add(28672), v69[0], v69[1], a0[0], a0[1], a0[2], a0[3], v76[0], v76[1], v76[2], v76[3], v75[0], v75[1], v75[2], v75[3], a2[0], a2[1]);
										v78 = { let c0: R<2> = splat(v43 as u32); i3fb498659f149a05(cx, fp.wrapping_add(28672), v69[0], v69[1], a0[0], a0[1], a0[2], a0[3], v74[0], v74[1], v74[2], v74[3], v75[0], v75[1], v75[2], v75[3], v77[0], v77[1], c0[0], c0[1], v73[0], v73[1], v73[2], v73[3]) };
										v79 = fla((fp as u64).wrapping_add(15104), 24);
										i56aff0d5ff9a1c46(cx, fp.wrapping_add(16384), v69[0], v69[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], v43, v79[0], v79[1], v79[2], v79[3]);
										v81 = ceq_r(v78, splat(4u32 as u32));
										v83 = orr_r(v81, ceq_r(v78, splat(5u32 as u32)));
										v84 = v83;
										v85 = and_r(v69, v84);
										v86 = any(&v85);
										if v86 {
											v97 = ld64n((fp as u64).wrapping_add(13824) as u64);
											v98 = fla((fp as u64).wrapping_add(14336), 8);
											v99 = i2083e550e91a788e(cx, fp.wrapping_add(16384), v85[0], v85[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], v43, v97[0], v97[1], v97[2], v97[3], v98[0], v98[1], v98[2], v98[3]);
											v100 = bsl_r(v85, v99, v83);
											v103 = v100;
											break 'b21;
										} else {
											v103 = v83;
											break 'b21;
										}
									}
									'b31: {
										v104 = v103;
										v105 = and_r(v69, v104);
										v106 = bic_r(v69, v104);
										v107 = any(&v105);
										if v107 {
											v109 = fla((fp as u64).wrapping_add(14336), 8);
											v110 = ld64n((fp as u64).wrapping_add(14336) as u64);
											v111 = { let c0: R<4> = splat64(65536u64 as u64); i4ff0ee04162d288b(cx, fp.wrapping_add(16384), v105[0], v105[1], v110[0], v110[1], v110[2], v110[3], c0[0], c0[1], c0[2], c0[3]) };
											v112 = bsl_w(v105, v111, v44);
											v113 = bsl_r(v105, splat(1u32 as u32), v45);
											(v116, v117) = (v112, v113);
											break 'b31;
										} else {
											(v116, v117) = (v44, v45);
											break 'b31;
										}
									}
									'b39: {
										v118 = any(&v106);
										if v118 {
											'b42: {
												v120 = ld_u64(((fp as u64).wrapping_add(15104)) as *const u8, iota(0), 24);
												v122 = eq64(v120, splat64(0u64 as u64));
												v123 = and_r(v106, v122);
												v124 = bic_r(v106, v122);
												v125 = any(&v123);
												if v125 {
													v139 = i07c44e30126233ed(cx, fp.wrapping_add(16384), v123[0], v123[1], a5[0], a5[1], a5[2], a5[3], 65536u64);
													v140 = bsl_w(v123, v139, v116);
													v141 = bsl_r(v123, splat(4u32 as u32), v117);
													(v144, v145) = (v140, v141);
													break 'b42;
												} else {
													(v144, v145) = (v116, v117);
													break 'b42;
												}
											}
											v146 = any(&v124);
											if v146 {
												v148 = fla((fp as u64).wrapping_add(15120), 24);
												v149 = ld_u64(((fp as u64).wrapping_add(15120)) as *const u8, iota(0), 24);
												v150 = { let c0: R<4> = splat64(65536u64 as u64); i4ff0ee04162d288b(cx, fp.wrapping_add(16384), v124[0], v124[1], v149[0], v149[1], v149[2], v149[3], c0[0], c0[1], c0[2], c0[3]) };
												v151 = ld_u64(((fp as u64).wrapping_add(15104)) as *const u8, iota(0), 24);
												v153 = bsl_w(v124, bsl_w(v124, { let w0 = l64(v150); let w1 = l64(v151); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), v144);
												v154 = bsl_r(v124, splat(2u32 as u32), v145);
												(v128, v129) = (v153, v154);
												break 'b39;
											} else {
												(v128, v129) = (v144, v145);
												break 'b39;
											}
										} else {
											(v128, v129) = (v116, v117);
											break 'b39;
										}
									}
									v130 = ceq_r(v46, splat(4294967295u32 as u32));
									v133 = orr_r(v130, lt64(v128, v47));
									v134 = and_r(v69, v133);
									v135 = bsl_w(v134, v128, v47);
									v136 = bsl_r(v134, v129, v48);
									v137 = bsl_r(v134, splat(v43 as u32), v46);
									(v89, v90, v91, v92, v93) = (v128, v129, v137, v135, v136);
									break 'b19;
								} else {
									(v89, v90, v91, v92, v93) = (v44, v45, v46, v47, v48);
									break 'b19;
								}
							}
							v94 = bic_r(v59, v33);
							v95 = any(&v94);
							if v95 {
								v157 = v43.wrapping_add(1u32);
								(v42, v43, v44, v45, v46, v47, v48) = (v94, v157, v89, v90, v91, v92, v93);
								continue 'l6;
							} else {
								(v51, v52, v53) = (v92, v93, v91);
								break 'b12;
							}
						} else {
							(v51, v52, v53) = (v47, v48, v46);
							break 'b12;
						}
					} else {
						(v51, v52, v53) = (v47, v48, v46);
						break 'b12;
					}
				}
				if v36 {
					{ let v = v52; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v212 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v35, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v212 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					(v163, v164, v165) = (v35, 0u32, v51);
					'l20: loop {
						'b30: {
							v166 = any(&v163);
							if v166 {
								v171 = clt_r(splat(v164 as u32), v23);
								v174 = and_r(v171, splat(if ((v164 < 16u32)) { u32::MAX } else { 0 }));
								v175 = and_r(v163, v174);
								v176 = any(&v175);
								if v176 {
									'b36: {
										v181 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((v164 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
										v184 = orr_r(v181, ceq_r(splat(v164 as u32), v53));
										v185 = and_r(v175, v184);
										v186 = bic_r(v175, v185);
										v187 = bic_r(v186, v33);
										v188 = any(&v187);
										if v188 {
											v191 = fla((fp as u64).wrapping_add(13824), 24);
											i56aff0d5ff9a1c46(cx, fp.wrapping_add(16384), v187[0], v187[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], v164, v191[0], v191[1], v191[2], v191[3]);
											v193 = fla((fp as u64).wrapping_add(13832), 24);
											v194 = ld_u64(((fp as u64).wrapping_add(13832)) as *const u8, iota(0), 24);
											v196 = lt64(splat64(1u64 as u64), v194);
											v197 = bic_r(v187, v196);
											v198 = bsl_w(v197, splat64(1u64 as u64), v194);
											v200 = bsl_w(v187, bsl_w(v187, { let w0 = l64(v165); let w1 = l64(v198); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), v165);
											v203 = v200;
											break 'b36;
										} else {
											v203 = v165;
											break 'b36;
										}
									}
									v204 = bic_r(v175, v33);
									v205 = any(&v204);
									if v205 {
										v207 = v164.wrapping_add(1u32);
										(v163, v164, v165) = (v204, v207, v203);
										continue 'l20;
									} else {
										v168 = v203;
										break 'b30;
									}
								} else {
									v168 = v165;
									break 'b30;
								}
							} else {
								v168 = v165;
								break 'b30;
							}
						}
						v169 = bsl_w(v35, v168, v34);
						v40 = v169;
						break 'b7;
					}
				} else {
					v40 = v34;
					break 'b7;
				}
			}
		} else {
			v40 = v34;
			break 'b7;
		}
	}
	return v40;
}

/// `ch_agg_result`, called.
pub(super) unsafe extern "C" fn i253c9aae74c532e5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v33: R<2>;
	let mut v51: R<4>;
	let mut v52: i64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v16 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v17 = fla((fp as u64).wrapping_add(7936), 384);
	v18 = fla((fp as u64).wrapping_add(20224), 384);
	idd09f1fbc88207fa(cx, fp.wrapping_add(33792), v2[0], v2[1], a0, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3]);
	v20 = fla((fp as u64).wrapping_add(53760), 384);
	cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(53760), &v2, 384);
	cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(20224), &v2, 384);
	v23 = i05f4473db8dbb2a9(cx, fp.wrapping_add(33792), v2[0], v2[1], v17[0], v17[1], v17[2], v17[3]);
	(v25, v26, v27, v28) = (v2, v23, v8, splat(if v14 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v25);
			if v29 {
				v37 = cne_r(v26, splat(4294967295u32 as u32));
				v38 = and_r(v25, v37);
				v39 = any(&v38);
				if v39 {
					'b11: {
						v42 = i0616efc2d351f857(cx, fp.wrapping_add(33792), v38[0], v38[1], a0, a1, v26[0], v26[1]);
						v44 = ceq_r(v42, R([vdupq_n_u32(0); 2]));
						v45 = and_r(v38, v44);
						v46 = bic_r(v38, v45);
						v47 = bic_r(v46, v27);
						v48 = any(&v47);
						if v48 {
							'b12: {
								v51 = { let c0: R<2> = splat(v16 as u32); let c1: R<2> = splat(2u32 as u32); ib1bfd41682c3cedf(cx, fp.wrapping_add(41472), v47[0], v47[1], a0, c0[0], c0[1], v26[0], v26[1], c1[0], c1[1]) };
								v52 = ((-1i64 as i32) as i64);
								v53 = ib62b0726215d7be0(cx, fp.wrapping_add(33792), v47[0], v47[1], a0, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], v51[0], v51[1], v51[2], v51[3], v52, v52);
								v54 = cne_r(v53, splat(4294967295u32 as u32));
								v55 = v54;
								v56 = and_r(v47, v55);
								v57 = any(&v56);
								if v57 {
									v65 = cat_w(v53, R([vdupq_n_u32(0); 2]));
									v66 = fla((fp as u64).wrapping_add(33024), 8);
									v67 = { let c0: R<4> = splat64(a0 as u64); i8cb4a96cdd5d7316(cx, fp.wrapping_add(33792), v56[0], v56[1], c0[0], c0[1], c0[2], c0[3], a2[0], a2[1], a2[2], a2[3], v65[0], v65[1], v65[2], v65[3], v66[0], v66[1], v66[2], v66[3]) };
									v69 = bsl_r(v56, ceq_r(v67, splat(1u32 as u32)), v54);
									v72 = v69;
									break 'b12;
								} else {
									v72 = v54;
									break 'b12;
								}
							}
							v73 = v72;
							v74 = and_r(v47, v73);
							v75 = fla((fp as u64).wrapping_add(33024), 8);
							v76 = ld64n((fp as u64).wrapping_add(33024) as u64);
							v79 = and_r(v72, eq64(v76, a4));
							v80 = and_r(v47, v79);
							v81 = bsl_r(v80, splat(if true { u32::MAX } else { 0 }), v28);
							v82 = orr_r(v27, v80);
							(v60, v61) = (v82, v81);
							break 'b11;
						} else {
							(v60, v61) = (v27, v28);
							break 'b11;
						}
					}
					v62 = bic_r(v38, v60);
					v63 = any(&v62);
					if v63 {
						v84 = i05f4473db8dbb2a9(cx, fp.wrapping_add(33792), v62[0], v62[1], v17[0], v17[1], v17[2], v17[3]);
						(v25, v26, v27, v28) = (v62, v84, v60, v61);
						continue 'l1;
					} else {
						(v31, v32) = (v60, v61);
						break 'b6;
					}
				} else {
					(v31, v32) = (v27, v28);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v28);
				break 'b6;
			}
		}
		v33 = bic_r(v2, v31);
		return bsl_r(v33, splat(if false { u32::MAX } else { 0 }), v32);
	}
}

/// `pcol_whole`, called.
pub(super) unsafe extern "C" fn i254f2fcce67e4031(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v37: R<4>;
	'b5: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u32_o(add64(a0, splat64(0u64 as u64)), v3);
			v17 = { let c0: R<4> = add64(a0, splat64(8u64 as u64)); i90fb35fa7aeb0594(cx, fp.wrapping_add(1536), v3[0], v3[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1]) };
			v18 = ceq_r(v15, splat(0u32 as u32));
			v21 = orr_r(v18, cge_r(v15, splat(64u32 as u32)));
			v22 = bic_r(v3, v21);
			v23 = any(&v22);
			if v23 {
				v29 = v17;
				v31 = shlv64(v29, and_r(lo::<2, 4>(cat_w(v15, R([vdupq_n_u32(0); 2]))), splat(63)));
				v33 = { let c0: R<4> = add64(a0, splat64(72u64 as u64)); i90fb35fa7aeb0594(cx, fp.wrapping_add(1536), v22[0], v22[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1]) };
				v37 = bsl_w(v22, orr_r(v31, v33), v17);
				v27 = v37;
				break 'b5;
			} else {
				v27 = v17;
				break 'b5;
			}
		} else {
			v25 = ic07350bdcb762c28(cx, fp.wrapping_add(0), v3[0], v3[1], v8, a1[0], a1[1]);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `k0_atom`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i257299c7d84215fd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a7_2: uint32x4_t, a7_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1, a7_2, a7_3]);
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v44: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	'b5: {
		v0 = k;
		v13 = fla((fp as u64).wrapping_add(2048), 4);
		v44 = (fp as u64).wrapping_add(2048);
		v14 = i4183b61a45acacb2(cx, fp.wrapping_add(3072), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a6[0], a6[1], v44, a7[0], a7[1], a7[2], a7[3]);
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v18);
				v23 = cat_w(a2, R([vdupq_n_u32(0); 2]));
				v24 = sx64(a3);
				v25 = sx64(a4);
				v26 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
				i71173c1646986a9b(cx, fp.wrapping_add(3072), v18[0], v18[1], a1[0], a1[1], a1[2], a1[3], 1u32, v22[0], v22[1], v22[2], v22[3], v23[0], v23[1], v23[2], v23[3], v24[0], v24[1], v24[2], v24[3], v25[0], v25[1], v25[2], v25[3], a5[0], a5[1], a5[2], a5[3], v26[0], v26[1], v26[2], v26[3]);
				v28 = i2a5fac71794ed239(cx, fp.wrapping_add(3072), v18[0], v18[1], a0[0], a0[1], a0[2], a0[3], a6[0], a6[1], 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = id41d232073b41bab(cx, fp.wrapping_add(3072), v31[0], v31[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], v28[0], v28[1], a7[0], a7[1], a7[2], a7[3]);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

/// `clif_f17_end_of`, called.
#[inline]
pub(super) unsafe extern "C" fn i25a6b77814654664(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = iea8653762786fb57(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3[0], a3[1]);
	v6 = i78aadbdd6f4c25b5(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3[0], a3[1], v5[0], v5[1]);
	return v6;
}

/// `runs_same`, called.
pub(super) unsafe extern "C" fn i25c296e8bd5cb31e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = i7a48aae16f2fc846(cx, fp.wrapping_add(2048), v15[0], v15[1], a0, a1[0], a1[1], v16);
				v20 = i7a48aae16f2fc846(cx, fp.wrapping_add(2048), v15[0], v15[1], a0, a2[0], a2[1], v16);
				v22 = ne64(v19, v20);
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `wv_counts`, called.
pub(super) unsafe extern "C" fn i25c57a7fea01d3b2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v15 = { let c0: R<4> = splat64(a1 as u64); i5c9181b89f9f7346(cx, fp.wrapping_add(2048), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a4) };
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v18);
			v29 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v22, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v18);
			v30 = { let c0: R<2> = splat(a4 as u32); i9d3c8b40de9f304e(cx, fp.wrapping_add(2048), v18[0], v18[1], a0[0], a0[1], a0[2], a0[3], v29[0], v29[1], c0[0], c0[1]) };
			v34 = lda_u32_o(add64(a0, cat_w(add_r(v30, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32))));
			v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `ch_parts_chains`, called.
pub(super) unsafe extern "C" fn i25e6d75e9312c6d2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v27: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v31: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a2)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				v14 = a1.wrapping_add(168u32.wrapping_mul(v11));
				v18 = (((a0.wrapping_add(((v14.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
				v22 = (((a0.wrapping_add(((v14.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
				v24 = v12.wrapping_add(v18.wrapping_add(v22));
				v25 = any(&v0);
				if v25 {
					v31 = v11.wrapping_add(1u32);
					if v25 {
						if ((v31 < a2)) {
							(v11, v12) = (v31, v24);
							continue 'l3;
						} else {
							v27 = v24;
							break 'b4;
						}
					} else {
						v27 = v24;
						break 'b4;
					}
				} else {
					v27 = v24;
					break 'b4;
				}
			}
		} else {
			v27 = 0u32;
			break 'b4;
		}
	}
	return v27;
}

/// `chains_count`'s chunk of every lane.
pub(super) unsafe fn i2662db5edf2016a1(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ib762e9c027db56ba(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wave_join_count_inner`, called.
pub(super) unsafe extern "C" fn i267fa27f8940a47c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: u32;
	let mut v112: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: R<2>;
	let mut v161: u32;
	let mut v165: R<2>;
	let mut v167: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(25088), v11[0], v11[1]);
	v61 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v11[0], v11[1], a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v11[0], v11[1], v64);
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
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v11, v105);
			v107 = bic_r(v11, v106);
			v108 = any(&v107);
			if v108 {
				v111 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v112 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v107[0], v107[1], v58, v111);
				v114 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v115 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v107[0], v107[1], v58, v114);
				v116 = v72.wrapping_add(20u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v107[0], v107[1], v58, v117);
				v119 = (((v75 as u64)) as *const u32).read_unaligned();
				v120 = v75.wrapping_add(8u64);
				v121 = (((v120 as u64)) as *const u32).read_unaligned();
				v122 = i4f0d367c3f68eb9a(cx, fp.wrapping_add(25088), v107[0], v107[1], v112, v118, v115, v98[0], v98[1], v119, 2u32, v121);
				v124 = ceq_r(v122, splat(4294967295u32 as u32));
				v125 = and_r(v107, v124);
				v126 = orr_r(v106, v125);
				v127 = bic_r(v107, v126);
				v128 = any(&v127);
				if v128 {
					v131 = (fp as u64).wrapping_add(20736);
					v132 = v72.wrapping_add(24u64);
					v133 = (((v132 as u64)) as *const u32).read_unaligned();
					v134 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v127[0], v127[1], v58, v133);
					v136 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v137 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v127[0], v127[1], v58, v136);
					v139 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v140 = (((v120 as u64)) as *const u32).read_unaligned();
					v142 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
					v143 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v127[0], v127[1], v58, v142);
					v144 = (fp as u64).wrapping_add(22528);
					i18dec6e21a19207b(cx, fp.wrapping_add(25088), v127[0], v127[1], v72, v134, v137, 8u32, v139, v140, v143);
					v146 = (fp as u64).wrapping_add(28672);
					core::ptr::copy((v146 as u64) as *const u8, (v144 as u64) as *mut u8, 56);
					core::ptr::copy((v144 as u64) as *const u8, (v131 as u64) as *mut u8, 56);
					v150 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v151 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v127[0], v127[1], v58, v150);
					v153 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v154 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v127[0], v127[1], v58, v153);
					v155 = (((v116 as u64)) as *const u32).read_unaligned();
					v156 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v127[0], v127[1], v58, v155);
					v157 = (((v132 as u64)) as *const u32).read_unaligned();
					v158 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v127[0], v127[1], v58, v157);
					v159 = i6c7f72cc56ad4e45(cx, fp.wrapping_add(25088), v127[0], v127[1], v58, v112, v151, v154, v156, v158, v131, v115, v98[0], v98[1], v122[0], v122[1], 2u32);
					v161 = (((v115.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v165 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v161 as u32), v98), splat(3u32 as u32))));
					v167 = add64(splat64(v115 as u64), cat_w(v165, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((v115 as u64))) as *mut u8, v165, 1, v127, orr_r(splat(536870912u32 as u32), v159));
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

/// `replace_rows_clear_items_n`, called.
pub(super) unsafe extern "C" fn i268045ecf3b2eea4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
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
			v20 = ifb64803d849ff25c(cx, fp.wrapping_add(8704), v4[0], v4[1], a0, v19);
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

/// `kill_place_pass`, called.
pub(super) unsafe extern "C" fn i27000f129b4ef414(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v0: R<2>;
	let mut v39: R<4>;
	let mut v40: u64;
	let mut v42: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v39 = fla((fp as u64).wrapping_add(0), 4);
	v40 = (fp as u64).wrapping_add(0);
	v42 = add64(v39, splat64(a0.wrapping_sub(v40) as u64));
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = ie9249c61ee6fdf22(cx, fp.wrapping_add(3584), v0[0], v0[1], a0, a3[0], a3[1], a3[2], a3[3], v18[0], v18[1], a6[0], a6[1], v26[0], v26[1], a7[0], a7[1]);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `text_ok`, called.
pub(super) unsafe extern "C" fn i271c538bfbc0b5cf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v8 = 0u32;
	v9 = false;
	v10 = fla((fp as u64).wrapping_add(768), 4);
	v12 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v2);
	{ let p = ((fp as u64).wrapping_add(768)) as *mut u32; let v: R<2> = v12; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v2.0[r], v.0[r], o)); } }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla((fp as u64).wrapping_add(1024), 4);
				v25 = ifa9149770a3b11e0(cx, fp.wrapping_add(2048), v15[0], v15[1], a0[0], a0[1], a0[2], a0[3], v10[0], v10[1], v10[2], v10[3], v24[0], v24[1], v24[2], v24[3]);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `rr_next`, called.
pub(super) unsafe extern "C" fn i273dab9710d4264f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	v0 = k;
	v7 = add64(a0, splat64(8u64 as u64));
	v8 = lda_u64(v7, v0);
	v9 = add64(a0, splat64(40u64 as u64));
	v10 = lda_u64(v7, v0);
	v11 = i900bce21495d7cda(cx, fp.wrapping_add(1536), v0[0], v0[1], v8[0], v8[1], v8[2], v8[3], v9[0], v9[1], v9[2], v9[3], v10[0], v10[1], v10[2], v10[3], a2[0], a2[1]);
	v12 = lda_u64(v7, v0);
	v13 = lda_u64(v7, v0);
	v14 = i900bce21495d7cda(cx, fp.wrapping_add(1536), v0[0], v0[1], v12[0], v12[1], v12[2], v12[3], v9[0], v9[1], v9[2], v9[3], v13[0], v13[1], v13[2], v13[3], a1[0], a1[1]);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `wv_memo_counts`, called.
pub(super) unsafe extern "C" fn i2742fcb777a18391(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v44: u32;
	let mut v50: bool;
	let mut v57: u32;
	let mut v59: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v91: u32;
	let mut v69: u32;
	let mut v67: u32;
	let mut v71: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v88: u32;
	let mut v86: u32;
	v1 = k;
	if ((a4 >= 64u32)) {
		return ;
	} else {
		if ((0u32 < a3)) {
			v27 = 0u32;
			'l5: loop {
				'b8: {
					v28 = a1.wrapping_add(324u64);
					v29 = (((v28 as u64)) as *const u32).read_unaligned();
					v36 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v29.wrapping_mul(v27).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v37 = (((v28 as u64)) as *const u32).read_unaligned();
					v44 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(v27).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v36.wrapping_shr(28u32 as u32) != a5)) {
						break 'b8;
					} else {
						if ((v44 == 4294967295u32)) {
							break 'b8;
						} else {
							'b17: {
								v57 = 336u32.wrapping_add(1704u32.wrapping_mul(v44));
								v59 = v57.wrapping_add(4u32.wrapping_mul(a4));
								v62 = a2.wrapping_add(((v59.wrapping_add(424u32) as u64)));
								v63 = (((v62 as u64)) as *const u32).read_unaligned();
								if ((v63 == 4294967295u32)) {
									v69 = v63;
									break 'b17;
								} else {
									v67 = v63.wrapping_add(1u32);
									v69 = v67;
									break 'b17;
								}
							}
							(((v62 as u64)) as *mut u32).write_unaligned(v69);
							v71 = ib54aaa70aa288198(cx, fp.wrapping_add(3584), v1[0], v1[1], a0, a1, v27, a4);
							if ((!v71)) {
								'b24: {
									v76 = a2.wrapping_add(((v59.wrapping_add(680u32) as u64)));
									v77 = (((v76 as u64)) as *const u32).read_unaligned();
									v78 = (v77 as u64);
									v81 = v78.wrapping_add(((((v36 & 268435455u32)) as u64)));
									if ((v81 > 4294967295u64)) {
										v88 = 4294967295u32;
										break 'b24;
									} else {
										v86 = (v81 as u32);
										v88 = v86;
										break 'b24;
									}
								}
								(((v76 as u64)) as *mut u32).write_unaligned(v88);
								break 'b8;
							} else {
								break 'b8;
							}
						}
					}
				}
				v50 = any(&v1);
				if v50 {
					v91 = v27.wrapping_add(1u32);
					if v50 {
						if ((v91 < a3)) {
							v27 = v91;
							continue 'l5;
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

/// `merge_seal`'s chunk of every lane.
pub(super) unsafe fn i2757e9db0641e8d1(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ic2da0821023db629(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `enc_form`, called.
pub(super) unsafe extern "C" fn i276434acda589038(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u32, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v2: R<2>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = sar64(a1, ((18i64 as i64) as u32) % 64);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = and_r(a1, splat64((262143i64 as i64) as u64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = a1;
						v29 = sub64(v26, a2);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = sar64(a1, ((18i64 as i64) as u32) % 64);
							v38 = sub64(v34, sar64(a2, ((18i64 as i64) as u32) % 64));
							v16 = v38;
							break 'b3;
						} else {
							v40 = and_r(a1, splat64((262143i64 as i64) as u64));
							v42 = sub64(v40, and_r(a2, splat64((262143i64 as i64) as u64)));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `merge_xpasses_again_inner`, called.
pub(super) unsafe extern "C" fn i277df2915f6fc82b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<2>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v109: R<2>;
	let mut v104: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(13312);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v5[0], v5[1]);
	v53 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v94[0], v94[1], v71, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = i3c0049732cc96207(cx, fp.wrapping_add(20480), v111[0], v111[1], v50, v117, v120, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = i351b23a19f9cdb54(cx, fp.wrapping_add(20480), v111[0], v111[1], v50, v117, v120, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v111[0], v111[1], v71, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v60 {
			i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v59[0], v59[1]);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `consolidate_pscan_inner`, called.
pub(super) unsafe extern "C" fn i279b28771d1a244c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	id61a63ee2e419770(cx, fp.wrapping_add(46592), v6[0], v6[1]);
	v55 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i21caf6f2fed31640(cx, fp.wrapping_add(46592), v6[0], v6[1], a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i7ae4700ab417ae6a(cx, fp.wrapping_add(46592), v6[0], v6[1], v58);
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
			v121 = fla((fp as u64).wrapping_add(20992), 216);
			v122 = fla((fp as u64).wrapping_add(27904), 216);
			i97e66e8787b56ea7(cx, fp.wrapping_add(46592), v6[0], v6[1], v52, v66, v69, true);
			v124 = fla((fp as u64).wrapping_add(66560), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66560), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v6, 216);
			v128 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = fla((fp as u64).wrapping_add(34816), 64);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v6[0], v6[1], v52, v131);
			v133 = fla((fp as u64).wrapping_add(36864), 64);
			i680594ae854a1e67(cx, fp.wrapping_add(46592), v6[0], v6[1], v132, v128[0], v128[1]);
			v135 = fla((fp as u64).wrapping_add(49664), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(49664), &v6, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v6, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v6[0], v6[1], v52, v138);
			v140 = fla((fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v6[0], v6[1], v52, v142);
			v144 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v6, 64);
			v146 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v148 = lda_u32_o(add64(v146, splat64(4u64 as u64)), v6);
			v149 = fla((fp as u64).wrapping_add(42496), 104);
			{ let c0: R<4> = splat64(v143 as u64); i0bbe45c827781826(cx, fp.wrapping_add(46592), v6[0], v6[1], c0[0], c0[1], c0[2], c0[3], v121[0], v121[1], v121[2], v121[3], v148[0], v148[1]) };
			v151 = fla((fp as u64).wrapping_add(72704), 104);
			cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(72704), &v6, 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(42496), &v6, 104);
			ie44435d25e7b634e(cx, fp.wrapping_add(46592), v6[0], v6[1], v129[0], v129[1], v129[2], v129[3], v139, a30[0], a30[1], a31, a27, v77);
			i4c161e8dc14302df(cx, fp.wrapping_add(46592), v6[0], v6[1], v129[0], v129[1], v129[2], v129[3], v140[0], v140[1], v140[2], v140[3], a30[0], a30[1], a31, a28);
			return ;
		}
	}
}

