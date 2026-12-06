//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `ch_measure`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iee55c4075f49d552(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>) {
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
	v51 = i3a48fd084c83fa89(cx, fp.wrapping_add(15872), v7, a0, a2);
	v53 = ceq_r(v51, splat(4294967295u32 as u32));
	v54 = and_r(v7, v53);
	v55 = bic_r(v7, v54);
	v56 = any(&v55);
	if v56 {
		v58 = add64(a0, splat64(176u64 as u64));
		v59 = lda_u32(v58, v55);
		v60 = i577f513c44605e6f(cx, fp.wrapping_add(15872), v55, a0, v59, a2, splat(0u32 as u32));
		v61 = lda_u32(v58, v55);
		v62 = i577f513c44605e6f(cx, fp.wrapping_add(15872), v55, a0, v61, a2, splat(1u32 as u32));
		v63 = i1eea5a4f00ec5900(cx, fp.wrapping_add(15872), v55, a0, splat64(a1 as u64), v60, v62);
		v64 = i2bd5d9517cb1f77b(cx, fp.wrapping_add(15872), v55, a0, v60, v62, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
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
							v87 = i577f513c44605e6f(cx, fp.wrapping_add(23552), v81, a0, v86, v68, splat(2u32 as u32));
							v88 = bsl_w(v81, v87, v69);
							v89 = lda_u32(v85, v81);
							v90 = i577f513c44605e6f(cx, fp.wrapping_add(23552), v81, a0, v89, v68, splat(3u32 as u32));
							v91 = bsl_w(v81, v90, v70);
							v92 = bsl_r(v81, splat(if false { u32::MAX } else { 0 }), v71);
							v93 = i95e317f0cef43d18(cx, fp.wrapping_add(15872), v81, a0, v60, v62, v88, v91);
							v94 = lda_u32(v85, v81);
							v95 = i577f513c44605e6f(cx, fp.wrapping_add(15872), v81, a0, v94, v68, splat(4u32 as u32));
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
								v114 = i577f513c44605e6f(cx, fp.wrapping_add(15872), v109, a0, v113, v68, splat(5u32 as u32));
								v116 = ceq_r(v93, splat(0u32 as u32));
								v117 = bic_r(v109, v116);
								v120 = ifee890db530ee15d(cx, fp.wrapping_add(15872), v109, a1, v114, bsl_r(v117, sub_r(v93, splat(1u32 as u32)), splat(0u32 as u32)));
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
									v165 = i577f513c44605e6f(cx, fp.wrapping_add(15872), v160, a0, v164, v68, splat(5u32 as u32));
									v166 = i5b99a8197d686f2a(cx, fp.wrapping_add(15872), v160, a1, v165, v93);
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
							v184 = i2bd5d9517cb1f77b(cx, fp.wrapping_add(15872), v145, a0, v60, v62, v92, v88, v91);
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
					v188 = i95e317f0cef43d18(cx, fp.wrapping_add(15872), v55, a0, v60, v62, splat64(v187 as u64), splat64(v187 as u64));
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
						v220 = i6cf0cc298317c0cf(cx, fp.wrapping_add(15872), v216, a0, splat64(a1 as u64), v200, v192, v60, v62, v63);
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
					v241 = ie0330eb3fbf5697d(cx, fp.wrapping_add(15872), v235, a0, splat64(a1 as u64), v60, v62, 0u32, splat(0u32 as u32), v200, v192, v385, v386, v387);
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
														v334 = ie0330eb3fbf5697d(cx, fp.wrapping_add(15872), v328, a0, splat64(a1 as u64), v60, v62, v283, v279, v200, v192, v388, v389, v390);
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

/// `phase_dscan`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iee67547353e88220(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32, a4: u64) {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v49: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v62: R<4>;
	let mut v63: bool;
	let mut v65: u32;
	'b4: {
		v2 = k;
		v15 = (((a0 as u64)) as *const u64).read_unaligned();
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v20 = (((v15.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v23 = v20.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		if ((0u32 < v23)) {
			(v26, v27) = (0u32, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v28 = add_r(splat(v26 as u32), a2);
					v30 = clt_r(v28, splat(v23 as u32));
					v31 = and_r(v2, v30);
					v32 = bic_r(v2, v30);
					v34 = add_r(splat(v18 as u32), mul_r(splat(8u32 as u32), v28));
					v36 = add64(splat64(v16 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
					v37 = ld_u64(base_on(&v31, 0u64.wrapping_add((v16 as u64))), ix_on(v31, v34), 1);
					v38 = bsl_w(v32, splat64(0u64 as u64), v37);
					v39 = fla((fp as u64).wrapping_add(7936), 4);
					ibc97a4fa77096016(cx, fp.wrapping_add(9216), v2, v38, a2, a3, a4);
					v41 = fla((fp as u64).wrapping_add(12288), 4);
					cpyw((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(12288), &v2, 16);
					v44 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
					v46 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
					v47 = any(&v31);
					if v47 {
						{ let i = words2(v34); stj_u64(v31, add64(v27, v44), |j| ((0u64.wrapping_add((v16 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b9;
					} else {
						break 'b9;
					}
				}
				v62 = add64(v27, v46);
				v63 = any(&v2);
				if v63 {
					v65 = v26.wrapping_add(a3);
					if v63 {
						if ((v65 < v23)) {
							(v26, v27) = (v65, v62);
							continue 'l3;
						} else {
							v49 = v62;
							break 'b4;
						}
					} else {
						v49 = v62;
						break 'b4;
					}
				} else {
					v49 = v62;
					break 'b4;
				}
			}
		} else {
			v49 = splat64(0u64 as u64);
			break 'b4;
		}
	}
	v51 = cne_r(a2, splat(0u32 as u32));
	v52 = and_r(v2, v51);
	v53 = bic_r(v2, v52);
	v54 = any(&v53);
	if v54 {
		(((v16.wrapping_add(((v18.wrapping_add(8u32.wrapping_mul(v23)) as u64))) as u64)) as *mut u64).write_unaligned((l64(v49)[last(&v53)] as u64));
		(((v15.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned((l64(v49)[last(&v53)] as u64));
		return ;
	} else {
		return ;
	}
}

/// `sk_add`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ieeb6945a8b17c583(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v11: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v91: R<4>;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v98: i64;
	let mut v100: u64;
	let mut v103: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v201: u64;
	let mut v117: u32;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: u64;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v118: u64;
	let mut v127: u32;
	let mut v146: u64;
	let mut v147: u64;
	let mut v222: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: i64;
	let mut v175: u32;
	let mut v227: u32;
	let mut v154: u64;
	let mut v155: i64;
	let mut v177: u64;
	let mut v178: u8;
	let mut v228: u64;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v159: i64;
	let mut v160: i64;
	let mut v187: u32;
	let mut v236: u32;
	let mut v246: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v165: u32;
	let mut v263: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v168: u64;
	let mut v169: u64;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v299: R<2>;
	let mut v286: u32;
	let mut v271: i64;
	let mut v302: bool;
	let mut v277: bool;
	let mut v280: i64;
	let mut v307: u32;
	let mut v309: u64;
	let mut v310: u8;
	let mut v319: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		v37 = a1;
		v38 = iab5a03801773a859(cx, fp.wrapping_add(4096), v11, 0u64, 0u32, v37);
		v40 = lo::<2, 4>(shr64(v38, (56u64 as u32) % 64));
		v42 = orr_r(shl64(v38, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v44, v45, v46) = (v11, v42, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v47 = any(&v44);
				if v47 {
					v62 = eq64(and_r(v45, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v63 = and_r(v44, v62);
					v64 = any(&v63);
					if v64 {
						v68 = bsl_w(v63, shl64(v45, (1u64 as u32) % 64), v45);
						v70 = bsl_r(v63, add_r(v46, splat(1u32 as u32)), v46);
						(v44, v45, v46) = (v63, v68, v70);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v49 = add_r(v46, splat(1u32 as u32));
				v50 = a0.wrapping_add(80u64);
				v52 = add64(splat64(v50 as u64), cat_w(v40, R([vdupq_n_u32(0); 2])));
				v53 = ld_u8((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v11, v40), 1);
				v56 = cgt_r(v49, v53);
				v57 = and_r(v11, v56);
				v58 = any(&v57);
				if v58 {
					{ let i = words2(v40); stj_u8(v57, and_r(v49, splat(0xff)), |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b11;
				} else {
					break 'b11;
				}
			}
			'b14: {
				v77 = a0.wrapping_add(8u64);
				v78 = (((v77 as u64)) as *const u64).read_unaligned();
				if ((v78 == 3u64)) {
					v81 = a0.wrapping_add(51536u64);
					v82 = mul_r(v40, splat(32u32 as u32));
					v84 = clt_r(v49, splat(32u32 as u32));
					v85 = bic_r(v11, v84);
					v88 = sub_r(add_r(v82, bsl_r(v85, splat(32u32 as u32), v49)), splat(1u32 as u32));
					v91 = add64(splat64(v81 as u64), mul64(cat_w(v88, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v92 = (a2 as u32);
					v93 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v81 as u64))) as *const u32, v88.0[r], v11.0[r]); r += 1; } R(_o) };
					{ let (v, ix, km): (R<2>, R<2>, R<2>) = (add_r(v93, splat(v92 as u32)), v88, v11); for r in 0..2 { scatter_u32((0u64.wrapping_add((v81 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					break 'b14;
				} else {
					break 'b14;
				}
			}
			v98 = (a2 as i64);
			i888216265e0c8096(cx, fp.wrapping_add(3072), v11, a0, v38, v98);
			v100 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v100.wrapping_add(a2));
			v103 = (((v77 as u64)) as *const u64).read_unaligned();
			if ((v103 == 2u64)) {
				v106 = i45a2fb38c21d901f(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
				v107 = v106;
				v108 = and_r(v11, v107);
				v109 = bic_r(v11, v108);
				v110 = any(&v109);
				if v110 {
					'b28: {
						if v110 {
							v117 = 0u32;
							'l27: loop {
								v118 = a0.wrapping_add(51536u64);
								(((v118.wrapping_add((((v117 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v110 {
									v127 = v117.wrapping_add(1u32);
									if v110 {
										if ((v127 < 8192u32)) {
											v117 = v127;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					'b42: {
						if v110 {
							v146 = a0.wrapping_add(48u64);
							v147 = (((v146 as u64)) as *const u64).read_unaligned();
							if ((0u64 < v147)) {
								v135 = 0u32;
								'l47: loop {
									'b62: {
										v136 = a0.wrapping_add(18768u64);
										v139 = v136.wrapping_add((((v135 as u64)).wrapping_mul(16u64)));
										v140 = v139.wrapping_add(0u64);
										v141 = (((v140 as u64)) as *const i64).read_unaligned();
										if ((v141 != (-1i64 as i64))) {
											v154 = v139.wrapping_add(8u64);
											v155 = (((v154 as u64)) as *const i64).read_unaligned();
											if ((v155 > (0i64 as i64))) {
												v159 = (((v140 as u64)) as *const i64).read_unaligned();
												v160 = (((v154 as u64)) as *const i64).read_unaligned();
												i7f47001a4a3a52ec(cx, fp.wrapping_add(3072), v109, a0, v159, ((v160 as u64)));
												break 'b62;
											} else {
												break 'b62;
											}
										} else {
											break 'b62;
										}
									}
									if v110 {
										v165 = v135.wrapping_add(1u32);
										if v110 {
											v168 = (v165 as u64);
											v169 = (((v146 as u64)) as *const u64).read_unaligned();
											if ((v168 < v169)) {
												v135 = v165;
												continue 'l47;
											} else {
												break 'b42;
											}
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
					'b56: {
						i18bbc644227592d5(cx, fp.wrapping_add(3072), v109, a0, a1, a2);
						if v110 {
							v175 = 0u32;
							'l55: loop {
								v177 = v50.wrapping_add(((v175 as u64)));
								v178 = i1b1a43db55a54be8(cx, fp.wrapping_add(4096), v109, a0, v175);
								(((v177 as u64)) as *mut u8).write_unaligned(v178);
								if v110 {
									v187 = v175.wrapping_add(1u32);
									if v110 {
										if ((v187 < 256u32)) {
											v175 = v187;
											continue 'l55;
										} else {
											break 'b56;
										}
									} else {
										break 'b56;
									}
								} else {
									break 'b56;
								}
							}
						} else {
							break 'b56;
						}
					}
					(((v77 as u64)) as *mut u64).write_unaligned(3u64);
					(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
					return ;
				} else {
					return ;
				}
			} else {
				v112 = (((v77 as u64)) as *const u64).read_unaligned();
				if ((v112 == 1u64)) {
					v195 = iff8476202386b1e8(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
					v196 = v195;
					v197 = and_r(v11, v196);
					v198 = bic_r(v11, v197);
					v199 = any(&v198);
					if v199 {
						'b37: {
							v204 = ge64s(a1, splat64((0i64 as i64) as u64));
							v206 = and_r(v204, lt64(v37, splat64(4294967296u64 as u64)));
							v207 = v206;
							v208 = and_r(v198, v207);
							v210 = (((base_on(&v208, (a0.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
							v213 = and_r(v206, splat(if ((v210 < 1024u64)) { u32::MAX } else { 0 }));
							v214 = and_r(v198, v213);
							v215 = bic_r(v198, v213);
							v216 = any(&v214);
							if v216 {
								i15a2b60fb5b96d1d(cx, fp.wrapping_add(3072), v214, a0);
								break 'b37;
							} else {
								break 'b37;
							}
						}
						'b52: {
							v222 = any(&v215);
							if v222 {
								if v222 {
									v227 = 0u32;
									'l57: loop {
										v228 = a0.wrapping_add(51536u64);
										(((v228.wrapping_add((((v227 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v222 {
											v236 = v227.wrapping_add(1u32);
											if v222 {
												if ((v236 < 8192u32)) {
													v227 = v236;
													continue 'l57;
												} else {
													break 'b52;
												}
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
								} else {
									break 'b52;
								}
							} else {
								break 'b52;
							}
						}
						'b68: {
							if v199 {
								(v244, v245) = (v198, 0u32);
								'l67: loop {
									'b85: {
										v246 = a0.wrapping_add(2384u64);
										v250 = (((base_on(&v244, (v246.wrapping_add((((v245 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v251 = (v250 as u64);
										if ((v251 == 0u64)) {
											break 'b85;
										} else {
											v263 = any(&v244);
											if v263 {
												'b99: {
													v265 = and_r(v244, v213);
													v266 = bic_r(v244, v213);
													v267 = any(&v265);
													if v267 {
														v271 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
														if54060e6272ea084(cx, fp.wrapping_add(3072), v265, a0, v271.wrapping_add(((v245 as i64))), v251);
														break 'b99;
													} else {
														break 'b99;
													}
												}
												v277 = any(&v266);
												if v277 {
													v280 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
													i7f47001a4a3a52ec(cx, fp.wrapping_add(3072), v266, a0, v280.wrapping_add(((v245 as i64))), v251);
													break 'b85;
												} else {
													break 'b85;
												}
											} else {
												break 'b85;
											}
										}
									}
									v259 = bic_r(v244, v197);
									v260 = any(&v259);
									if v260 {
										v286 = v245.wrapping_add(1u32);
										if v260 {
											if ((v286 < 4096u32)) {
												(v244, v245) = (v259, v286);
												continue 'l67;
											} else {
												break 'b68;
											}
										} else {
											break 'b68;
										}
									} else {
										break 'b68;
									}
								}
							} else {
								break 'b68;
							}
						}
						v254 = bic_r(v198, v197);
						v255 = any(&v254);
						if v255 {
							'b96: {
								v294 = and_r(v254, v213);
								v295 = bic_r(v254, v213);
								v296 = any(&v294);
								if v296 {
									v299 = i45a2fb38c21d901f(cx, fp.wrapping_add(3072), v294, a0, a1, a2);
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v302 = any(&v295);
							if v302 {
								'b109: {
									i18bbc644227592d5(cx, fp.wrapping_add(3072), v295, a0, a1, a2);
									if v302 {
										v307 = 0u32;
										'l108: loop {
											v309 = v50.wrapping_add(((v307 as u64)));
											v310 = i1b1a43db55a54be8(cx, fp.wrapping_add(4096), v295, a0, v307);
											(((v309 as u64)) as *mut u8).write_unaligned(v310);
											if v302 {
												v319 = v307.wrapping_add(1u32);
												if v302 {
													if ((v319 < 256u32)) {
														v307 = v319;
														continue 'l108;
													} else {
														break 'b109;
													}
												} else {
													break 'b109;
												}
											} else {
												break 'b109;
											}
										}
									} else {
										break 'b109;
									}
								}
								(((v77 as u64)) as *mut u64).write_unaligned(3u64);
								(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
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
					v201 = (((v77 as u64)) as *const u64).read_unaligned();
					if ((v201 == 0u64)) {
						v327 = ie091a0380b82f806(cx, fp.wrapping_add(3072), v11, a0, a1, v98);
						v329 = ceq_r(v327, R([vdupq_n_u32(0); 2]));
						v330 = and_r(v11, v329);
						v331 = any(&v330);
						if v331 {
							i07e7322e3847d28b(cx, fp.wrapping_add(3072), v330, a0, a1, a2);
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
	}
}

/// `rr_string`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ieec71169d91ba77c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	'b3: {
		v2 = k;
		v15 = fla((fp as u64).wrapping_add(4096), 4);
		zrow((fp as u64).wrapping_add(4096), &v2, 24);
		v17 = lda_u64(a0, v2);
		{ let v: R<4> = v17; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v19 = fla((fp as u64).wrapping_add(4352), 4);
		v20 = add64(a0, splat64(8u64 as u64));
		v21 = lda_u64(v20, v2);
		v22 = add64(a0, splat64(40u64 as u64));
		v23 = lda_u64(v20, v2);
		v24 = i106d41b403b7ff9e(cx, fp.wrapping_add(6144), v2, v21, v22, v23, a1);
		{ let v = v24; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v26 = fla((fp as u64).wrapping_add(4480), 4);
		v27 = lda_u64(v20, v2);
		v28 = lda_u64(v20, v2);
		v29 = icfa658f6e4559555(cx, fp.wrapping_add(6144), v2, v27, v22, v28, a1);
		{ let v = v29; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4480)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v31 = fla((fp as u64).wrapping_add(4608), 4);
		{ let v = and_r(splat(if false { u32::MAX } else { 0 }), splat(1)); stj_u8(v2, v, |j| (((fp as u64).wrapping_add(4608)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
		v33 = fla((fp as u64).wrapping_add(5120), 4);
		v35 = fla((fp as u64).wrapping_add(1536), 4);
		cpyw((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(4096), &v2, 24);
		v38 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		v40 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		v42 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		v43 = i37095b1c0b0ad295(cx, fp.wrapping_add(4608), v2, a0, a1);
		v45 = cne_r(and_r(v43, splat(65535u32 as u32)), splat(46u32 as u32));
		v48 = orr_r(v45, clt_r(sub_r(v42, v40), splat(2u32 as u32)));
		v49 = v48;
		v50 = bic_r(v2, v49);
		v53 = lda_u8_o(add64(v38, cat_w(v40, R([vdupq_n_u32(0); 2]))), v50);
		v56 = orr_r(v48, cne_r(v53, splat((34i64 as i32) as u32)));
		v57 = v56;
		v58 = bic_r(v2, v57);
		v59 = sub_r(v42, splat(1u32 as u32));
		v62 = lda_u8_o(add64(v38, cat_w(v59, R([vdupq_n_u32(0); 2]))), v58);
		v66 = orr_r(v56, cne_r(v62, splat((34i64 as i32) as u32)));
		v67 = and_r(v2, v66);
		v68 = bic_r(v2, v67);
		v69 = any(&v68);
		if v69 {
			v71 = fla((fp as u64).wrapping_add(2304), 24);
			zrob((fp as u64).wrapping_add(2304), &v68, 24);
			stj_u64(v68, v38, |j| (((fp as u64).wrapping_add(2304)).wrapping_add(j as u64 * 24)) as *mut u8);
			v74 = fla((fp as u64).wrapping_add(2312), 24);
			stj_u32(v68, add_r(v40, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(2312)).wrapping_add(j as u64 * 24)) as *mut u8);
			v77 = fla((fp as u64).wrapping_add(2316), 24);
			stj_u32(v68, v59, |j| (((fp as u64).wrapping_add(2316)).wrapping_add(j as u64 * 24)) as *mut u8);
			v79 = fla((fp as u64).wrapping_add(2320), 24);
			stj_u8(v68, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(2320)).wrapping_add(j as u64 * 24)) as *mut u8);
			cpy(l64(a2), at((fp as u64).wrapping_add(2304), iota(0), 24), &v68, 24);
			v82 = i1fd6bbf6125b98b6(cx, fp.wrapping_add(3584), v68, v71);
			v83 = bsl_r(v68, v82, splat(if false { u32::MAX } else { 0 }));
			v86 = v83;
			break 'b3;
		} else {
			v86 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v86;
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ieef25f4b421d1ae8(cx: Cx) {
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
	ice1d6dd577c484b2(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ief6bbdf961d5ecc8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v53: bool;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v64: bool;
	let mut v56: u32;
	let mut v58: u64;
	let mut v59: u32;
	let mut v62: bool;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v94: bool;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v92: bool;
	'b3: {
		v5 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(14336);
		iad9e486a0ca9127d(cx, fp.wrapping_add(40448), v5, a0, a1, a2, false);
		v19 = (fp as u64).wrapping_add(60416);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		core::ptr::copy((v19 as u64) as *const u8, (v16 as u64) as *mut u8, 216);
		v23 = (((v17.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v24 = (fp as u64).wrapping_add(21248);
		v25 = a1.wrapping_add(4u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		v27 = if4d177b29973b08b(cx, fp.wrapping_add(40448), v5, a0, v26);
		v28 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(40448), v5, v27, v23);
		v30 = (fp as u64).wrapping_add(43520);
		core::ptr::copy((v30 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		core::ptr::copy((v30 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		v34 = (((v28.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v35 = (((v25 as u64)) as *const u32).read_unaligned();
		v36 = if4d177b29973b08b(cx, fp.wrapping_add(40448), v5, a0, v35);
		v37 = (fp as u64).wrapping_add(40448);
		core::ptr::copy((v24 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v53 = false;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v24 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = v34.wrapping_add(24u64);
				v50 = (((v49 as u64)) as *const u32).read_unaligned();
				if ((v50 >= v48)) {
					v64 = false;
					break 'b6;
				} else {
					v56 = 16u32.wrapping_mul(v50);
					(((v49 as u64)) as *mut u32).write_unaligned(v56);
					v58 = v34.wrapping_add(28u64);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					(((v58 as u64)) as *mut u32).write_unaligned(((v59 ^ 1u32)));
					v62 = (v56 < v48);
					v64 = v62;
					break 'b6;
				}
			}
			'b9: {
				v65 = (fp as u64).wrapping_add(26112);
				ibe55576298da7a80(cx, fp.wrapping_add(40448), v5, v16);
				v67 = (fp as u64).wrapping_add(56320);
				core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 216);
				v69 = (((v65 as u64)) as *const u32).read_unaligned();
				v70 = (fp as u64).wrapping_add(33024);
				ibe55576298da7a80(cx, fp.wrapping_add(40448), v5, v16);
				core::ptr::copy((v67 as u64) as *const u8, (v70 as u64) as *mut u8, 216);
				v74 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v75 = v69.wrapping_add(v74);
				core::ptr::copy((v24 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v77 = (((v37 as u64)) as *const u64).read_unaligned();
				v79 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v80 = v75.wrapping_mul(v79);
				v81 = v34.wrapping_add(32u64);
				v82 = (((v81 as u64)) as *const u32).read_unaligned();
				if ((v82 >= v80)) {
					v94 = false;
					break 'b9;
				} else {
					v86 = 16u32.wrapping_mul(v82);
					(((v81 as u64)) as *mut u32).write_unaligned(v86);
					v88 = v34.wrapping_add(36u64);
					v89 = (((v88 as u64)) as *const u32).read_unaligned();
					(((v88 as u64)) as *mut u32).write_unaligned(((v89 ^ 1u32)));
					v92 = (v86 < v80);
					v94 = v92;
					break 'b9;
				}
			}
			if v64 {
				v53 = v64;
				break 'b3;
			} else {
				v53 = v94;
				break 'b3;
			}
		}
	}
	return v53;
}

/// `ukl_blocks`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iefbf7a8af0e5b56f(cx: &Cx, fp: *mut u8, k: R<2>) {
	let a0: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v0: R<2>;
	let mut v43: u64;
	v0 = k;
	v43 = (fp as u64).wrapping_add(10752);
	(((v43.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v43.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v43.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v43.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a3);
	(((v43.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(a4);
	(((v43.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(a5);
	(((v43.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v43.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(a7);
	(((v43.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(a8);
	(((v43.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(a9);
	(((v43.wrapping_add(80u64) as u64)) as *mut u64).write_unaligned(a10);
	(((v43.wrapping_add(88u64) as u64)) as *mut u64).write_unaligned(a11);
	(((v43.wrapping_add(96u64) as u64)) as *mut u64).write_unaligned(a12);
	(((v43.wrapping_add(104u64) as u64)) as *mut u64).write_unaligned(a13);
	(((v43.wrapping_add(112u64) as u64)) as *mut u64).write_unaligned(a14);
	(((v43.wrapping_add(120u64) as u64)) as *mut u64).write_unaligned(a15);
	(((v43.wrapping_add(128u64) as u64)) as *mut u64).write_unaligned(a16);
	(((v43.wrapping_add(136u64) as u64)) as *mut u64).write_unaligned(a17);
	(((v43.wrapping_add(144u64) as u64)) as *mut u64).write_unaligned(a18);
	(((v43.wrapping_add(152u64) as u64)) as *mut u64).write_unaligned(a19);
	(((v43.wrapping_add(160u64) as u64)) as *mut u64).write_unaligned(a20);
	return ;
}

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ieff32122d14f320e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v11: R<2>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v181: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v232: u32;
	'b3: {
		v11 = k;
		v25 = a2.wrapping_add(20u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v26.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v32 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v33 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v32);
			v35 = (((v33.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v36 = 320u32.wrapping_add(v35);
			v38 = (((v33.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v40 = v36.wrapping_sub(v38).checked_div(4u32).unwrap_or(0);
			v43 = v40;
			break 'b3;
		} else {
			v43 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 > 0u32)) {
			v48 = v43;
			break 'b6;
		} else {
			v48 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v49 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v49.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v55 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v56 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v55);
			v58 = (((v56.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = 320u32.wrapping_add(v58);
			v61 = (((v56.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v63 = v59.wrapping_sub(v61).checked_div(4u32).unwrap_or(0);
			v66 = v63;
			break 'b9;
		} else {
			v66 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v66 > v48)) {
			v71 = v66;
			break 'b12;
		} else {
			v71 = v48;
			break 'b12;
		}
	}
	'b15: {
		v72 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v72.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v78 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v79 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v78);
			v81 = (((v79.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v82 = 320u32.wrapping_add(v81);
			v84 = (((v79.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v86 = v82.wrapping_sub(v84).checked_div(4u32).unwrap_or(0);
			v89 = v86;
			break 'b15;
		} else {
			v89 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v89 > v71)) {
			v94 = v89;
			break 'b18;
		} else {
			v94 = v71;
			break 'b18;
		}
	}
	'b21: {
		v95 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v95.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v101 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v102 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v101);
			v104 = (((v102.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v105 = 320u32.wrapping_add(v104);
			v107 = (((v102.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v109 = v105.wrapping_sub(v107).checked_div(4u32).unwrap_or(0);
			v112 = v109;
			break 'b21;
		} else {
			v112 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v112 > v94)) {
			v117 = v112;
			break 'b24;
		} else {
			v117 = v94;
			break 'b24;
		}
	}
	'b27: {
		v118 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v118.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v124 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v125 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v124);
			v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v128 = 320u32.wrapping_add(v127);
			v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
			v135 = v132;
			break 'b27;
		} else {
			v135 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v135 > v117)) {
			v140 = v135;
			break 'b30;
		} else {
			v140 = v117;
			break 'b30;
		}
	}
	'b33: {
		v141 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v141.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v147 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v148 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v151 = 320u32.wrapping_add(v150);
			v153 = (((v148.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v155 = v151.wrapping_sub(v153).checked_div(4u32).unwrap_or(0);
			v158 = v155;
			break 'b33;
		} else {
			v158 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v158 > v140)) {
			v163 = v158;
			break 'b36;
		} else {
			v163 = v140;
			break 'b36;
		}
	}
	'b39: {
		v164 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v164.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v170 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v170);
			v173 = (((v171.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v174 = 320u32.wrapping_add(v173);
			v176 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v178 = v174.wrapping_sub(v176).checked_div(4u32).unwrap_or(0);
			v181 = v178;
			break 'b39;
		} else {
			v181 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v181 > v163)) {
			v186 = v181;
			break 'b42;
		} else {
			v186 = v163;
			break 'b42;
		}
	}
	'b45: {
		v187 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v187.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v193 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v194 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v193);
			v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v197 = 320u32.wrapping_add(v196);
			v199 = (((v194.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v201 = v197.wrapping_sub(v199).checked_div(4u32).unwrap_or(0);
			v204 = v201;
			break 'b45;
		} else {
			v204 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v204 > v186)) {
			v209 = v204;
			break 'b48;
		} else {
			v209 = v186;
			break 'b48;
		}
	}
	'b51: {
		v210 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v210.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
			v216 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v217 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v216);
			v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v220 = 320u32.wrapping_add(v219);
			v222 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v224 = v220.wrapping_sub(v222).checked_div(4u32).unwrap_or(0);
			v227 = v224;
			break 'b51;
		} else {
			v227 = 0u32;
			break 'b51;
		}
	}
	'b54: {
		if ((v227 > v209)) {
			v232 = v227;
			break 'b54;
		} else {
			v232 = v209;
			break 'b54;
		}
	}
	return v232;
}

/// `wave_head_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ieffbe6c2ded1476d(cx: Cx) {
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
	ic4cfe400523f72a5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rl_cell`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if0061606d241fee8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<4>;
	let mut v38: u32;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = i67fa7c3f5b071640(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i8a7470ca59e482e1(cx, fp.wrapping_add(9216), v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla((fp as u64).wrapping_add(7168), 32);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v42 = add64(v39, splat64(v41 as u64));
						v44 = i250a94a332e75786(cx, fp.wrapping_add(9216), v31, a0, a3, a4, 11u32.wrapping_add(v38));
						stj_u64(v31, v44, |j| (((fp as u64).wrapping_add(7168).wrapping_add((v41 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla((fp as u64).wrapping_add(7168), 32);
			v55 = fla((fp as u64).wrapping_add(8192), 12);
			v56 = ia8bd261bd8f43673(cx, fp.wrapping_add(9216), v31, splat64(a0 as u64), v53, v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v76 = ie57194e366189d18(cx, fp.wrapping_add(9216), v62, a0, v75);
				v77 = fla((fp as u64).wrapping_add(8196), 12);
				v78 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v82 = lda_u32_o(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 2])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `clif_f17_first_child`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if02a015896fbeb88(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v7 = ia7ecbba02fba3551(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `enc_open`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if075a0d585cb5c80(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v12: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v46: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v57: u32;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v190: R<4>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v198: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v201: R<4>;
	let mut v205: R<4>;
	let mut v73: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v81: R<2>;
	let mut v92: bool;
	let mut v235: bool;
	let mut v87: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v252: R<2>;
	let mut v253: u32;
	let mut v109: R<2>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v243: R<2>;
	let mut v254: bool;
	let mut v115: u32;
	let mut v122: bool;
	let mut v249: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v271: R<2>;
	let mut v272: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v262: R<2>;
	let mut v273: bool;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v268: u32;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v298: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v283: R<2>;
	let mut v287: R<2>;
	let mut v307: R<2>;
	let mut v308: u32;
	let mut v153: bool;
	let mut v304: u32;
	let mut v309: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v181: u32;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v337: R<2>;
	let mut v338: u32;
	let mut v172: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v319: R<4>;
	let mut v321: u64;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v339: bool;
	let mut v178: u32;
	let mut v334: u32;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v357: u32;
	let mut v359: R<2>;
	let mut v361: R<4>;
	let mut v362: R<4>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v341: R<2>;
	let mut v349: R<2>;
	let mut v369: u32;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v3);
		v31 = lda_u32_o(add64(v29, splat64(0u64 as u64)), v3);
		v33 = cgt_r(v31, splat(1u32 as u32));
		v34 = bic_r(v3, v33);
		v35 = bsl_r(v34, splat(1u32 as u32), v31);
		v36 = lda_u64(v28, v3);
		v38 = lda_u32_o(add64(v36, splat64(12u64 as u64)), v3);
		v40 = ceq_r(v38, splat(2u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v46 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v46 > 1u32)) {
					v57 = v46;
					break 'b6;
				} else {
					v57 = 1u32;
					break 'b6;
				}
			}
			v58 = ia288e0eaed13e103(cx, fp.wrapping_add(17408), v41, a3, 1u32, 16u32, 4u32);
			v59 = mul_r(splat(24u32 as u32), v35);
			v60 = i30e5a7d3a877311f(cx, fp.wrapping_add(17408), v41, a3, 1u32, v59, 4u32);
			v61 = ceq_r(v58, splat(4294967295u32 as u32));
			v64 = orr_r(v61, ceq_r(v60, splat(4294967295u32 as u32)));
			v65 = and_r(v41, v64);
			v66 = bic_r(v41, v65);
			v67 = any(&v66);
			if v67 {
				(v71, v72) = (v66, 0u32);
				'l14: loop {
					'b22: {
						v73 = any(&v71);
						if v73 {
							v76 = splat(if ((v72 < 16u32)) { u32::MAX } else { 0 });
							v77 = and_r(v71, v76);
							v78 = any(&v77);
							if v78 {
								v81 = add_r(v58, splat(v72 as u32));
								{ let i = words2(v81); stj_u32(v77, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v78 {
									v87 = v72.wrapping_add(4u32);
									(v71, v72) = (v77, v87);
									continue 'l14;
								} else {
									(v90, v91) = (v66, 0u32);
									break 'b22;
								}
							} else {
								(v90, v91) = (v66, 0u32);
								break 'b22;
							}
						} else {
							(v90, v91) = (v66, 0u32);
							break 'b22;
						}
					}
					'l22: loop {
						'b32: {
							v92 = any(&v90);
							if v92 {
								v104 = clt_r(splat(v91 as u32), v59);
								v105 = and_r(v90, v104);
								v106 = any(&v105);
								if v106 {
									v109 = add_r(v60, splat(v91 as u32));
									{ let i = words2(v109); stj_u32(v105, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v106 {
										v115 = v91.wrapping_add(4u32);
										(v90, v91) = (v105, v115);
										continue 'l22;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
						v94 = add_r(v58, splat(0u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v94, 1, v66, v31);
						v98 = add_r(v58, splat(4u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v98, 1, v66, splat(a2 as u32));
						(v118, v119, v120, v121) = (v66, 0u32, splat(4294967295u32 as u32), v65);
						'l38: loop {
							'b50: {
								v122 = any(&v118);
								if v122 {
									v130 = clt_r(splat(v119 as u32), v31);
									v131 = and_r(v118, v130);
									v132 = any(&v131);
									if v132 {
										'b63: {
											v135 = v119.wrapping_mul(24u32);
											v136 = add_r(v60, splat(v135 as u32));
											v137 = 64u32.wrapping_mul(v57);
											v138 = ia288e0eaed13e103(cx, fp.wrapping_add(17408), v131, a3, 1u32, v137, 8u32);
											v140 = ceq_r(v138, splat(4294967295u32 as u32));
											v141 = and_r(v131, v140);
											v142 = bsl_r(v141, splat(4294967295u32 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v131, v143);
											v145 = any(&v144);
											if v145 {
												(v151, v152) = (v144, 0u32);
												'l62: loop {
													'b75: {
														v153 = any(&v151);
														if v153 {
															v167 = splat(if ((v152 < v137)) { u32::MAX } else { 0 });
															v168 = and_r(v151, v167);
															v169 = any(&v168);
															if v169 {
																v172 = add_r(v138, splat(v152 as u32));
																{ let i = words2(v172); stj_u32(v168, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v169 {
																	v178 = v152.wrapping_add(4u32);
																	(v151, v152) = (v168, v178);
																	continue 'l62;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v155 = add_r(v136, splat(0u32 as u32));
													{ let i = words2(v155); stj_u32(v144, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v159 = add_r(v136, splat(8u32 as u32));
													{ let i = words2(v159); stj_u32(v144, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													iea5e3e9c5c9963b1(cx, fp.wrapping_add(17408), v144, a1, add_r(v136, splat(16u32 as u32)), v138, v46, 8u32);
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										if v145 {
											v181 = v119.wrapping_add(1u32);
											(v118, v119, v120, v121) = (v144, v181, v142, v143);
											continue 'l38;
										} else {
											(v124, v125) = (v143, v142);
											break 'b50;
										}
									} else {
										(v124, v125) = (v121, v120);
										break 'b50;
									}
								} else {
									(v124, v125) = (v121, v120);
									break 'b50;
								}
							}
							v126 = bic_r(v66, v124);
							v127 = any(&v126);
							if v127 {
								id75f8c950ac19cda(cx, fp.wrapping_add(17408), v126, a1, add_r(v58, splat(8u32 as u32)), v60, v31, 4u32);
								v186 = bsl_r(v126, v58, v125);
								v187 = orr_r(v124, v126);
								(v50, v51) = (v187, v186);
								break 'b5;
							} else {
								(v50, v51) = (v124, v125);
								break 'b5;
							}
						}
					}
				}
			} else {
				(v50, v51) = (v65, splat(4294967295u32 as u32));
				break 'b5;
			}
		} else {
			(v50, v51) = (v8, splat(v12 as u32));
			break 'b5;
		}
	}
	'b13: {
		v52 = bic_r(v3, v50);
		v53 = any(&v52);
		if v53 {
			'b15: {
				v190 = fla((fp as u64).wrapping_add(8448), 216);
				v191 = (l64(a0)[first(&v52) & 7] as u64);
				v193 = eq64(a0, splat64(v191 as u64));
				v194 = bic_r(v52, v193);
				v195 = any(&v194);
				if v195 {
					i9a10bee460ee146e(cx, fp.wrapping_add(17408), v52, a0);
					v201 = fla((fp as u64).wrapping_add(33280), 216);
					cpyb((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(33280), &v52, 216);
					break 'b15;
				} else {
					i1b68d08d2b79bcba(cx, fp.wrapping_add(17408), v52, v191);
					v205 = fla((fp as u64).wrapping_add(33280), 216);
					cpyb((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(33280), &v52, 216);
					break 'b15;
				}
			}
			v209 = ld_u32(((fp as u64).wrapping_add(8448).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v211 = cgt_r(v209, splat(1u32 as u32));
			v212 = bic_r(v52, v211);
			v213 = bsl_r(v212, splat(1u32 as u32), v209);
			v214 = ia288e0eaed13e103(cx, fp.wrapping_add(17408), v52, a3, 1u32, 112u32, 8u32);
			v215 = mul_r(splat(136u32 as u32), v35);
			v216 = i30e5a7d3a877311f(cx, fp.wrapping_add(17408), v52, a3, 1u32, v215, 8u32);
			v217 = mul_r(splat(200u32 as u32), v213);
			v218 = i30e5a7d3a877311f(cx, fp.wrapping_add(17408), v52, a3, 1u32, v217, 8u32);
			v219 = ceq_r(v214, splat(4294967295u32 as u32));
			v221 = orr_r(v219, ceq_r(v216, splat(4294967295u32 as u32)));
			v224 = orr_r(v221, ceq_r(v218, splat(4294967295u32 as u32)));
			v225 = and_r(v52, v224);
			v226 = bsl_r(v225, splat(4294967295u32 as u32), v51);
			v227 = orr_r(v50, v225);
			v228 = bic_r(v52, v227);
			v229 = any(&v228);
			if v229 {
				(v233, v234) = (v228, 0u32);
				'l23: loop {
					'b35: {
						v235 = any(&v233);
						if v235 {
							v238 = splat(if ((v234 < 112u32)) { u32::MAX } else { 0 });
							v239 = and_r(v233, v238);
							v240 = any(&v239);
							if v240 {
								v243 = add_r(v214, splat(v234 as u32));
								{ let i = words2(v243); stj_u32(v239, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v240 {
									v249 = v234.wrapping_add(4u32);
									(v233, v234) = (v239, v249);
									continue 'l23;
								} else {
									(v252, v253) = (v228, 0u32);
									break 'b35;
								}
							} else {
								(v252, v253) = (v228, 0u32);
								break 'b35;
							}
						} else {
							(v252, v253) = (v228, 0u32);
							break 'b35;
						}
					}
					'l35: loop {
						'b47: {
							v254 = any(&v252);
							if v254 {
								v257 = clt_r(splat(v253 as u32), v215);
								v258 = and_r(v252, v257);
								v259 = any(&v258);
								if v259 {
									v262 = add_r(v216, splat(v253 as u32));
									{ let i = words2(v262); stj_u32(v258, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v259 {
										v268 = v253.wrapping_add(4u32);
										(v252, v253) = (v258, v268);
										continue 'l35;
									} else {
										(v271, v272) = (v228, 0u32);
										break 'b47;
									}
								} else {
									(v271, v272) = (v228, 0u32);
									break 'b47;
								}
							} else {
								(v271, v272) = (v228, 0u32);
								break 'b47;
							}
						}
						'l47: loop {
							'b61: {
								v273 = any(&v271);
								if v273 {
									v293 = clt_r(splat(v272 as u32), v217);
									v294 = and_r(v271, v293);
									v295 = any(&v294);
									if v295 {
										v298 = add_r(v218, splat(v272 as u32));
										{ let i = words2(v298); stj_u32(v294, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v295 {
											v304 = v272.wrapping_add(4u32);
											(v271, v272) = (v294, v304);
											continue 'l47;
										} else {
											break 'b61;
										}
									} else {
										break 'b61;
									}
								} else {
									break 'b61;
								}
							}
							v276 = clt_r(v31, splat(8u32 as u32));
							v277 = bic_r(v228, v276);
							v278 = bsl_r(v277, splat(8u32 as u32), v31);
							v279 = add_r(v214, splat(0u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v279, 1, v228, v31);
							v283 = add_r(v214, splat(4u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v283, 1, v228, splat(a2 as u32));
							v287 = add_r(v214, splat(8u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v287, 1, v228, v278);
							(v307, v308) = (v228, 0u32);
							'l66: loop {
								'b78: {
									v309 = any(&v307);
									if v309 {
										v312 = clt_r(splat(v308 as u32), v278);
										v313 = and_r(v307, v312);
										v314 = any(&v313);
										if v314 {
											v319 = add64(add64(splat64(a1 as u64), cat_w(v214, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
											v321 = (2u32.wrapping_mul(v308) as u64);
											v322 = add64(v319, splat64(v321 as u64));
											v323 = lda_u64(v28, v313);
											v327 = lda_u8(add64(v323, splat64(((48u32.wrapping_add(v308) as u64)) as u64)), v313);
											{ let i = words2(v214); stj_u16(v313, v327, |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v321 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v330 = bic_r(v313, v227);
											v331 = any(&v330);
											if v331 {
												v334 = v308.wrapping_add(1u32);
												(v307, v308) = (v330, v334);
												continue 'l66;
											} else {
												(v337, v338) = (v228, 0u32);
												break 'b78;
											}
										} else {
											(v337, v338) = (v228, 0u32);
											break 'b78;
										}
									} else {
										(v337, v338) = (v228, 0u32);
										break 'b78;
									}
								}
								'l78: loop {
									'b87: {
										v339 = any(&v337);
										if v339 {
											v352 = clt_r(splat(v338 as u32), v209);
											v353 = and_r(v337, v352);
											v354 = any(&v353);
											if v354 {
												v357 = v338.wrapping_mul(200u32);
												v359 = add_r(add_r(v218, splat(v357 as u32)), splat(0u32 as u32));
												v361 = add64(splat64(a1 as u64), cat_w(v359, R([vdupq_n_u32(0); 2])));
												v362 = lda_u64(v28, v353);
												v363 = i9ad522aaee75f25e(cx, fp.wrapping_add(17408), v353, v362, splat(v338 as u32));
												{ let i = words2(v359); stj_u32(v353, v363, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v365 = bic_r(v353, v227);
												v366 = any(&v365);
												if v366 {
													v369 = v338.wrapping_add(1u32);
													(v337, v338) = (v365, v369);
													continue 'l78;
												} else {
													break 'b87;
												}
											} else {
												break 'b87;
											}
										} else {
											break 'b87;
										}
									}
									v341 = add_r(v214, splat(12u32 as u32));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v341, 1, v228, v209);
									id75f8c950ac19cda(cx, fp.wrapping_add(17408), v228, a1, add_r(v214, splat(32u32 as u32)), v216, v31, 8u32);
									id75f8c950ac19cda(cx, fp.wrapping_add(17408), v228, a1, add_r(v214, splat(40u32 as u32)), v218, v209, 8u32);
									v349 = bsl_r(v228, v214, v226);
									v198 = v349;
									break 'b13;
								}
							}
						}
					}
				}
			} else {
				v198 = v226;
				break 'b13;
			}
		} else {
			v198 = v51;
			break 'b13;
		}
	}
	return v198;
}

/// `merge_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if07fd8ca9897d41f(cx: Cx) {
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
	i791f795bfc1dcca3(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ukl_blocks`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if0b366c035e6b65c(cx: &Cx, fp: *mut u8, k: R<2>) {
	let a0: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let mut v0: R<2>;
	let mut v43: u64;
	v0 = k;
	v43 = (fp as u64).wrapping_add(10752);
	(((v43.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v43.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v43.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v43.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a3);
	(((v43.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(a4);
	(((v43.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(a5);
	(((v43.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v43.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(a7);
	(((v43.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(a8);
	(((v43.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(a9);
	(((v43.wrapping_add(80u64) as u64)) as *mut u64).write_unaligned(a10);
	(((v43.wrapping_add(88u64) as u64)) as *mut u64).write_unaligned(a11);
	(((v43.wrapping_add(96u64) as u64)) as *mut u64).write_unaligned(a12);
	(((v43.wrapping_add(104u64) as u64)) as *mut u64).write_unaligned(a13);
	(((v43.wrapping_add(112u64) as u64)) as *mut u64).write_unaligned(a14);
	(((v43.wrapping_add(120u64) as u64)) as *mut u64).write_unaligned(a15);
	(((v43.wrapping_add(128u64) as u64)) as *mut u64).write_unaligned(a16);
	(((v43.wrapping_add(136u64) as u64)) as *mut u64).write_unaligned(a17);
	(((v43.wrapping_add(144u64) as u64)) as *mut u64).write_unaligned(a18);
	(((v43.wrapping_add(152u64) as u64)) as *mut u64).write_unaligned(a19);
	(((v43.wrapping_add(160u64) as u64)) as *mut u64).write_unaligned(a20);
	return ;
}

/// `clif_f16_columns`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if0de564133859031(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v12: u32;
	v0 = k;
	v12 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v12;
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if109092ab923e012(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `wv_live`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if1ae52dbee8bce2a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v107: R<4>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: R<4>;
	let mut v152: u64;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	'b5: {
		v2 = k;
		v21 = cle_r(a1, splat(1u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			'b8: {
				v27 = ceq_r(a1, splat(2u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v34 = i37095b1c0b0ad295(cx, fp.wrapping_add(3584), v28, a0, a2);
						v38 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(0u32 as u32));
						v39 = v38;
						v40 = and_r(v28, v39);
						v41 = any(&v40);
						if v41 {
							v49 = add64(a0, splat64(8u64 as u64));
							v50 = lda_u64(v49, v40);
							v51 = add64(a0, splat64(40u64 as u64));
							v52 = lda_u64(v49, v40);
							v53 = i9dd99e9cde5d3c23(cx, fp.wrapping_add(4096), v40, v50, v51, v52, a2);
							v55 = ceq_r(v53, splat(4294967295u32 as u32));
							v56 = bic_r(v40, v55);
							v59 = bsl_r(v40, cne_r(bsl_r(v56, v53, splat(4294967295u32 as u32)), splat(4294967295u32 as u32)), v38);
							v62 = v59;
							break 'b9;
						} else {
							v62 = v38;
							break 'b9;
						}
					}
					v63 = bsl_r(v28, v62, splat(if true { u32::MAX } else { 0 }));
					v64 = orr_r(v22, v28);
					(v44, v45) = (v64, v63);
					break 'b8;
				} else {
					(v44, v45) = (v22, splat(if true { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v46 = bic_r(v23, v44);
			v47 = any(&v46);
			if v47 {
				'b16: {
					v67 = ceq_r(a1, splat(3u32 as u32));
					v68 = and_r(v46, v67);
					v69 = any(&v68);
					if v69 {
						'b17: {
							v72 = if4bfde4381203db4(cx, fp.wrapping_add(2560), v68, a0, a2);
							v73 = v72;
							v74 = and_r(v68, v73);
							v75 = any(&v74);
							if v75 {
								v83 = add64(a0, splat64(8u64 as u64));
								v84 = lda_u64(v83, v74);
								v85 = add64(a0, splat64(40u64 as u64));
								v86 = lda_u64(v83, v74);
								v87 = i9dd99e9cde5d3c23(cx, fp.wrapping_add(4096), v74, v84, v85, v86, a2);
								v89 = ceq_r(v87, splat(4294967295u32 as u32));
								v90 = bic_r(v74, v89);
								v93 = bsl_r(v74, cne_r(bsl_r(v90, v87, splat(4294967295u32 as u32)), splat(4294967295u32 as u32)), v72);
								v96 = v93;
								break 'b17;
							} else {
								v96 = v72;
								break 'b17;
							}
						}
						v97 = bsl_r(v68, v96, v45);
						v98 = orr_r(v44, v68);
						(v78, v79) = (v98, v97);
						break 'b16;
					} else {
						(v78, v79) = (v44, v45);
						break 'b16;
					}
				}
				v80 = bic_r(v46, v78);
				v81 = any(&v80);
				if v81 {
					'b22: {
						v101 = ceq_r(a1, splat(4u32 as u32));
						v102 = and_r(v80, v101);
						v103 = any(&v102);
						if v103 {
							v107 = lda_u64(add64(a0, splat64(16u64 as u64)), v102);
							v112 = lda_u32_o(add64(v107, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v102);
							v114 = bsl_r(v102, cne_r(v112, splat(0u32 as u32)), v79);
							v115 = orr_r(v78, v102);
							(v118, v119) = (v115, v114);
							break 'b22;
						} else {
							(v118, v119) = (v78, v79);
							break 'b22;
						}
					}
					v120 = bic_r(v80, v118);
					v121 = any(&v120);
					if v121 {
						'b29: {
							v124 = ceq_r(a1, splat(5u32 as u32));
							v125 = and_r(v120, v124);
							v126 = any(&v125);
							if v126 {
								'b30: {
									v129 = fla((fp as u64).wrapping_add(768), 4);
									v152 = (fp as u64).wrapping_add(768);
									{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v125, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v125, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v131 = i215602370cd69759(cx, fp.wrapping_add(2560), v125, a0, a2, v152);
									v132 = v131;
									v133 = bic_r(v125, v132);
									v134 = any(&v133);
									if v134 {
										v143 = fla((fp as u64).wrapping_add(1024), 24);
										v144 = ieec71169d91ba77c(cx, fp.wrapping_add(2560), v133, a0, a2, v143);
										v145 = bsl_r(v133, v144, v131);
										v148 = v145;
										break 'b30;
									} else {
										v148 = v131;
										break 'b30;
									}
								}
								v149 = bsl_r(v125, v148, v119);
								v150 = orr_r(v118, v125);
								(v137, v138) = (v150, v149);
								break 'b29;
							} else {
								(v137, v138) = (v118, v119);
								break 'b29;
							}
						}
						v139 = bic_r(v120, v137);
						v141 = bsl_r(v139, ceq_r(a2, splat(0u32 as u32)), v138);
						v32 = v141;
						break 'b5;
					} else {
						v32 = v119;
						break 'b5;
					}
				} else {
					v32 = v79;
					break 'b5;
				}
			} else {
				v32 = v45;
				break 'b5;
			}
		} else {
			v32 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v32;
}

/// `k0_index_one`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if20dfb64cdc02143(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u32;
	let mut v21: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: u64;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = a0.wrapping_add(360u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = (v11 as u32);
		if ((v12 == 0u32)) {
			v21 = 0u32;
			break 'b3;
		} else {
			v19 = (((a0.wrapping_add(((v12.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = v19;
			break 'b3;
		}
	}
	v22 = (((v10 as u64)) as *const u64).read_unaligned();
	v24 = ((v22 as u32)).wrapping_add(32u32);
	v25 = (fp as u64).wrapping_add(1024);
	core::ptr::write_bytes((v25 as u64) as *mut u8, 0, 16);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v28 = (fp as u64).wrapping_add(1028);
	(((v28 as u64)) as *mut u32).write_unaligned(0u32);
	v30 = (fp as u64).wrapping_add(1032);
	(((v30 as u64)) as *mut u32).write_unaligned(0u32);
	v32 = (fp as u64).wrapping_add(1036);
	(((v32 as u64)) as *mut u32).write_unaligned(0u32);
	v36 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v37 = i06ccfcdda3f6aa2a(cx, fp.wrapping_add(2560), v1, v36, 0u32, v25);
	v38 = v21.wrapping_sub(1u32);
	v39 = and_r(v37, splat(v38 as u32));
	(v41, v42, v43) = (v1, v39, v4);
	'l4: loop {
		v45 = a0.wrapping_add(((v24 as u64)));
		v46 = mul_r(splat(4u32 as u32), v42);
		v49 = { let mut b = bits(&v41); let mut o = [0; 8]; if b != 0 { let _ix = words2(v46); let _ab: u64 = 0u64.wrapping_add((v45 as u64)); let xs = words2(splat(0u32 as u32)); let ys = words2(a1); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
		v51 = ceq_r(v49, splat(0u32 as u32));
		v52 = and_r(v41, v51);
		v53 = orr_r(v43, v52);
		v54 = bic_r(v41, v53);
		v55 = any(&v54);
		if v55 {
			v58 = and_r(add_r(v42, splat(1u32 as u32)), splat(v38 as u32));
			if v55 {
				(v41, v42, v43) = (v54, v58, v53);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_remove`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if211a52c8a23860f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v9: R<2>;
	let mut v24: u64;
	let mut v30: u64;
	let mut v28: u64;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v46: R<2>;
	let mut v47: i64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v72: u64;
	let mut v77: u64;
	let mut v80: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: u64;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v215: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v134: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v142: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v163: bool;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v166: i64;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: u64;
	let mut v205: u32;
	let mut v180: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v175: u64;
	let mut v176: u32;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u64;
	let mut v185: u8;
	let mut v177: u64;
	let mut v178: u32;
	'b3: {
		v9 = k;
		v24 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v24)) {
			v30 = a2;
			break 'b3;
		} else {
			v28 = (((a0 as u64)) as *const u64).read_unaligned();
			v30 = v28;
			break 'b3;
		}
	}
	if ((v30 == 0u64)) {
		return ;
	} else {
		v35 = iab5a03801773a859(cx, fp.wrapping_add(4096), v9, 0u64, 0u32, a1);
		v37 = lo::<2, 4>(shr64(v35, (56u64 as u32) % 64));
		v39 = orr_r(shl64(v35, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v41, v42, v43) = (v9, v39, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v44 = any(&v41);
				if v44 {
					v59 = eq64(and_r(v42, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v60 = and_r(v41, v59);
					v61 = any(&v60);
					if v61 {
						v65 = bsl_w(v60, shl64(v42, (1u64 as u32) % 64), v42);
						v67 = bsl_r(v60, add_r(v43, splat(1u32 as u32)), v43);
						(v41, v42, v43) = (v60, v65, v67);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v46 = add_r(v43, splat(1u32 as u32));
			v47 = (v30 as i64);
			i888216265e0c8096(cx, fp.wrapping_add(3072), v9, a0, v35, v47.wrapping_neg());
			v50 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v50.wrapping_sub(v30));
			v53 = a0.wrapping_add(8u64);
			v54 = (((v53 as u64)) as *const u64).read_unaligned();
			if ((v54 == 2u64)) {
				i5cf21391c53ae022(cx, fp.wrapping_add(3072), v9, a0, a1, v30);
				return ;
			} else {
				v72 = (((v53 as u64)) as *const u64).read_unaligned();
				if ((v72 == 1u64)) {
					i38ed4b770ec57322(cx, fp.wrapping_add(3072), v9, a0, a1, v30);
					return ;
				} else {
					v77 = (((v53 as u64)) as *const u64).read_unaligned();
					if ((v77 == 0u64)) {
						v80 = ifa570083c2eca59d(cx, fp.wrapping_add(3072), v9, a0, a1, v47);
						v82 = ne64(v80, splat64((0i64 as i64) as u64));
						v83 = and_r(v9, v82);
						v84 = bic_r(v9, v83);
						v85 = any(&v84);
						if v85 {
							'b25: {
								if v85 {
									v125 = 0u32;
									'l24: loop {
										v126 = a0.wrapping_add(80u64);
										(((v126.wrapping_add(((v125 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v85 {
											v134 = v125.wrapping_add(1u32);
											if v85 {
												if ((v134 < 256u32)) {
													v125 = v134;
													continue 'l24;
												} else {
													break 'b25;
												}
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									}
								} else {
									break 'b25;
								}
							}
							if v85 {
								v152 = a0.wrapping_add(16u64);
								v153 = (((v152 as u64)) as *const u64).read_unaligned();
								if ((0u64 < v153)) {
									(v142, v143) = (v84, 0u32);
									'l36: loop {
										'b39: {
											v144 = a0.wrapping_add(1360u64);
											v147 = v144.wrapping_add((((v143 as u64)).wrapping_mul(16u64)));
											v149 = (((base_on(&v142, (v147.wrapping_add(8u64) as u64)) as u64)) as *const i64).read_unaligned();
											if ((v149 <= (0i64 as i64))) {
												break 'b39;
											} else {
												v163 = any(&v142);
												if v163 {
													'b50: {
														v166 = (((v147.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
														v168 = i47232ea4154443f0(cx, fp.wrapping_add(4096), v142, 0u64, 0u32, ((v166 as u64)));
														v170 = (v168.wrapping_shr(56u64 as u32) as u32);
														v172 = (v168.wrapping_shl(8u64 as u32) | 128u64);
														if v163 {
															if ((((v172 & 9223372036854775808u64)) == 0u64)) {
																(v175, v176) = (v172, 0u32);
																'l53: loop {
																	v177 = v175.wrapping_shl(1u64 as u32);
																	v178 = v176.wrapping_add(1u32);
																	if v163 {
																		if ((((v177 & 9223372036854775808u64)) == 0u64)) {
																			(v175, v176) = (v177, v178);
																			continue 'l53;
																		} else {
																			v180 = v178;
																			break 'b50;
																		}
																	} else {
																		v180 = v178;
																		break 'b50;
																	}
																}
															} else {
																v180 = 0u32;
																break 'b50;
															}
														} else {
															v180 = 0u32;
															break 'b50;
														}
													}
													v181 = v180.wrapping_add(1u32);
													v182 = a0.wrapping_add(80u64);
													v184 = v182.wrapping_add(((v170 as u64)));
													v185 = (((v184 as u64)) as *const u8).read_unaligned();
													if ((v181 > ((v185 as u32)))) {
														(((v184 as u64)) as *mut u8).write_unaligned(((v181 as u8)));
														break 'b39;
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											}
										}
										v159 = bic_r(v142, v83);
										v160 = any(&v159);
										if v160 {
											v205 = v143.wrapping_add(1u32);
											if v160 {
												v208 = (v205 as u64);
												v209 = (((v152 as u64)) as *const u64).read_unaligned();
												if ((v208 < v209)) {
													(v142, v143) = (v159, v205);
													continue 'l36;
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
							} else {
								return ;
							}
						} else {
							return ;
						}
					} else {
						v87 = mul_r(v37, splat(32u32 as u32));
						v89 = clt_r(v46, splat(32u32 as u32));
						v90 = bic_r(v9, v89);
						v91 = bsl_r(v90, splat(32u32 as u32), v46);
						v93 = sub_r(add_r(v87, v91), splat(1u32 as u32));
						v94 = a0.wrapping_add(51536u64);
						v97 = add64(splat64(v94 as u64), mul64(cat_w(v93, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						v98 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v93.0[r], v9.0[r]); r += 1; } R(_o) };
						v99 = (v30 as u32);
						v101 = cgt_r(v98, splat(v99 as u32));
						v102 = and_r(v9, v101);
						v103 = bic_r(v9, v101);
						v104 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v93.0[r], v102.0[r]); r += 1; } R(_o) };
						{ let (v, ix, km): (R<2>, R<2>, R<2>) = (bsl_r(v103, splat(0u32 as u32), sub_r(v104, splat(v99 as u32))), v93, v9); for r in 0..2 { scatter_u32((0u64.wrapping_add((v94 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						v108 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v93.0[r], v9.0[r]); r += 1; } R(_o) };
						v109 = ceq_r(v108, splat(0u32 as u32));
						v110 = v109;
						v111 = and_r(v9, v110);
						v112 = a0.wrapping_add(80u64);
						v114 = add64(splat64(v112 as u64), cat_w(v37, R([vdupq_n_u32(0); 2])));
						v115 = ld_u8(base_on(&v111, 0u64.wrapping_add((v112 as u64))), ix_on(v111, v37), 1);
						v119 = and_r(v109, cge_r(v91, v115));
						v120 = and_r(v9, v119);
						v121 = any(&v120);
						if v121 {
							v215 = i2ed3d9523217ab37(cx, fp.wrapping_add(3072), v120, a0, v37);
							{ let i = words2(v37); stj_u8(v120, v215, |j| ((0u64.wrapping_add((v112 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

