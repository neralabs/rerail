//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_docs`'s chunk of every lane.
pub(super) unsafe fn i1078d554e5579c87(cx: Cx) {
	let mut v11: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v124: u64;
	let mut v129: u32;
	let mut v130: bool;
	let mut v144: R<2>;
	let mut v141: u32;
	let mut v142: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v145: bool;
	let mut v153: R<2>;
	let mut v149: u32;
	let mut v151: R<2>;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: u64;
	let mut v170: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v177: u64;
	let mut v183: bool;
	let mut v161: u32;
	let mut v155: i32;
	let mut v157: R<2>;
	let mut v187: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v195: R<4>;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: R<4>;
	let mut v202: R<4>;
	let mut v204: u32;
	let mut v206: R<4>;
	let mut v208: R<4>;
	let mut v221: R<2>;
	let mut v222: u32;
	let mut v223: R<2>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v219: u32;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v224: R<4>;
	let mut v226: u32;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: R<4>;
	let mut v232: R<4>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v240: u64;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v263: bool;
	let mut v251: u32;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v265: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: u32;
	let mut v288: R<2>;
	let mut v291: u32;
	let mut v298: u32;
	let mut v293: u32;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v313: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v314: u32;
	let mut v332: R<2>;
	'b5: {
		v11 = R([vdupq_n_u32(u32::MAX); 2]);
		v12 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(3) as u64);
		v16 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v44 = (cx.tg as u64 + 0);
		v45 = 0u32;
		v56 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v39 != 0)) {
			v62 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v66 = (((v39.wrapping_add((((v40 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v62 >= v66)) {
				return;
			} else {
				v71 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v76 = (((v39.wrapping_add((((v40.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v71 >= v76)) {
					return;
				} else {
					v80 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v85 = (((v39.wrapping_add((((v40.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v80 >= v85)) {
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
	v90 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v91 = iota(cx.lid0);
	v92 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v93 = (cx.fp as u64 + 16896);
	v94 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v12, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38);
	v96 = (cx.fp as u64 + 59392);
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v17, v15, v90);
	if ((v99 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v103 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v17, v15, v99);
			v107 = v13.wrapping_add((((v99.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v110 = v14.wrapping_add(((v99.wrapping_mul(v58) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = v16.wrapping_add(v116);
			v118 = v17.wrapping_add(v116);
			v119 = v90.wrapping_sub(v103);
			v120 = ceq_r(v91, splat(0u32 as u32));
			v121 = v120;
			v122 = any(&v121);
			if v122 {
				'b17: {
					v124 = v44.wrapping_add(0u64);
					v129 = (((v117.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v130 = (v119 >= v129);
					if v130 {
						v144 = splat(if v130 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v141 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v142 = (v141 != 0u32);
							if v142 {
								v153 = splat(if v142 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v149 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v151 = bsl_r(v121, splat(if ((v149 != 0u32)) { u32::MAX } else { 0 }), splat(if v142 { u32::MAX } else { 0 }));
								v153 = v151;
								break 'b24;
							}
						}
						v155 = (words2(and_r(v153, splat(1)))[first(&v121)] as i32);
						v157 = bsl_r(v121, splat(if ((v155 != 0)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
						v144 = v157;
						break 'b17;
					}
				}
				'b27: {
					v145 = (words2(v144)[first(&v121)] != 0);
					if v145 {
						v161 = 1u32;
						break 'b27;
					} else {
						v161 = 0u32;
						break 'b27;
					}
				}
				(((v124 as u64)) as *mut u32).write_unaligned(v161);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v135 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v136 = (v135 != 0u32);
		if v136 {
			return;
		} else {
			v166 = (((v107.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v167 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v93, v166);
			v168 = (cx.fp as u64 + 42496);
			{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v168 as u64) as *mut u8, 176); }
			v170 = (((v110 as u64)) as *const u64).read_unaligned();
			v172 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v11, v168, ((v170 as u32)));
			v174 = (((v107.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v93, v174);
			v177 = (((v172.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v183 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v118, 2u32, ((400u32.wrapping_add(4u32.wrapping_mul((((v177 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v183)) {
				return;
			} else {
				'b30: {
					v187 = (v119 == 0u32);
					if v187 {
						v191 = v120;
						break 'b30;
					} else {
						v191 = splat(if v187 { u32::MAX } else { 0 });
						break 'b30;
					}
				}
				'b35: {
					v192 = v191;
					v193 = any(&v192);
					if v193 {
						v195 = fla(cx.fp as u64 + 30208, 16);
						v197 = (((v107.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v198 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v192, v93, v197);
						v199 = fla(cx.fp as u64 + 42752, 16);
						zrob((cx.fp as u64 + 42752), &v192, 16);
						{ let i = words2(iota(0)); stj_u64(v192, splat64(v198 as u64), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v202 = fla(cx.fp as u64 + 42760, 16);
						v204 = (((v198.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						{ let i = words2(iota(0)); stj_u32(v192, splat(v204 as u32), |j| (((cx.fp as u64 + 42760)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v206 = fla(cx.fp as u64 + 43520, 16);
						cpyb((cx.fp as u64 + 43520), (cx.fp as u64 + 42752), &v192, 16);
						v208 = fla(cx.fp as u64 + 30720, 16);
						cpyb((cx.fp as u64 + 30720), (cx.fp as u64 + 43520), &v192, 16);
						cpyb((cx.fp as u64 + 30208), (cx.fp as u64 + 30720), &v192, 16);
						if v193 {
							(v221, v222, v223) = (splat(v45 as u32), 0u32, splat(v45 as u32));
							'l36: loop {
								v224 = fla(cx.fp as u64 + 31488, 24);
								v226 = (((v175.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
								v227 = bsl_r(v192, splat(v226 as u32), v221);
								v229 = add_r(sub_r(v227, splat(3u32 as u32)), splat(v222 as u32));
								v230 = fla(cx.fp as u64 + 32256, 24);
								idc424677789c8c9d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v192, v175, v229);
								v232 = fla(cx.fp as u64 + 45056, 24);
								cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 45056), &v192, 24);
								cpyb((cx.fp as u64 + 31488), (cx.fp as u64 + 32256), &v192, 24);
								v235 = i36720d66177b7807(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v192, v224);
								v236 = i75728756d38a7ffb(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v192, v195, v224, v235);
								v240 = v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v222)) as u64)));
								v242 = ceq_r(v236, splat(4294967295u32 as u32));
								v243 = and_r(v192, v242);
								v244 = bic_r(v192, v242);
								v246 = bsl_r(v244, v236, bsl_r(v243, splat(0u32 as u32), v223));
								(((v240 as u64)) as *mut u32).write_unaligned((words2(v246)[last(&v192)] as u32));
								if v193 {
									v251 = v222.wrapping_add(1u32);
									if v193 {
										if ((v251 < 3u32)) {
											(v221, v222, v223) = (v227, v251, v246);
											continue 'l36;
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
					} else {
						break 'b35;
					}
				}
				v213 = fla(cx.fp as u64 + 30208, 168);
				v214 = fla(cx.fp as u64 + 35584, 168);
				ib1fabec5fb1b164c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v93, v172, v175, v119);
				v216 = fla(cx.fp as u64 + 54272, 168);
				cpyb((cx.fp as u64 + 35584), (cx.fp as u64 + 54272), &v11, 168);
				cpyb((cx.fp as u64 + 30208), (cx.fp as u64 + 35584), &v11, 168);
				v219 = i9cb1736a1eabcfef(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v93, v172, v119);
				(v259, v260, v261, v262) = (v11, v91, splat(v45 as u32), splat(0u32 as u32));
				'l37: loop {
					'b46: {
						v263 = any(&v259);
						if v263 {
							v272 = clt_r(v260, splat(v219 as u32));
							v273 = and_r(v259, v272);
							v274 = any(&v273);
							if v274 {
								v277 = ifb3973921c12def4(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v273, v213, v260);
								v278 = v277;
								v279 = and_r(v273, v278);
								v280 = bic_r(v273, v278);
								v282 = bsl_r(v280, splat(0u32 as u32), bsl_r(v279, splat(1u32 as u32), v261));
								v284 = bsl_r(v273, add_r(v262, v282), v262);
								if v274 {
									v288 = bsl_r(v273, add_r(v260, splat(v92 as u32)), v260);
									(v259, v260, v261, v262) = (v273, v288, v282, v284);
									continue 'l37;
								} else {
									v265 = v284;
									break 'b46;
								}
							} else {
								v265 = v262;
								break 'b46;
							}
						} else {
							v265 = v262;
							break 'b46;
						}
					}
					'b53: {
						v266 = and_r(v91, splat(7));
						v267 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-3))));
						v268 = v92.checked_div(8u32).unwrap_or(0);
						if ((v268 <= 1u32)) {
							v291 = { let v = words2(v265); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v298 = v291;
							break 'b53;
						} else {
							'b58: {
								v293 = { let v = words2(v265); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v295 = ceq_r(v266, splat(0u32 as u32));
								v296 = any(&v295);
								if v296 {
									{ let i = words2(v267); stj_u32(v295, splat(v293 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b58;
								} else {
									break 'b58;
								}
							}
							(v308, v309, v310) = (v11, v266, splat(0u32 as u32));
							'l59: loop {
								'b64: {
									v311 = any(&v308);
									if v311 {
										v318 = clt_r(v309, splat(v268 as u32));
										v319 = and_r(v308, v318);
										v320 = any(&v319);
										if v320 {
											v326 = ld_u32((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v319, v309), 4);
											v328 = bsl_r(v319, add_r(v310, v326), v310);
											if v320 {
												v332 = bsl_r(v319, add_r(v309, splat(8u32 as u32)), v309);
												(v308, v309, v310) = (v319, v332, v328);
												continue 'l59;
											} else {
												v313 = v328;
												break 'b64;
											}
										} else {
											v313 = v310;
											break 'b64;
										}
									} else {
										v313 = v310;
										break 'b64;
									}
								}
								v314 = { let v = words2(v313); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v298 = v314;
								break 'b53;
							}
						}
					}
					if v122 {
						(((v167.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v119)) as u64))) as u64)) as *mut u32).write_unaligned(v298);
						return;
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `house_adds`, called.
pub(super) unsafe fn i109ad24b1959a567(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v49: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v111: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v119: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v84: R<2>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v106: R<2>;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v148: bool;
	let mut v102: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v202: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v215: R<4>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v196: R<2>;
	let mut v227: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v192: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v247: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v274: R<4>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v279: R<2>;
	let mut v282: R<4>;
	let mut v284: R<4>;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v297: R<2>;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	v19 = 0i64;
	v20 = 0i32;
	(v23, v24, v25, v26, v27, v28) = (v3, splat(0u32 as u32), splat64(v19 as u64), splat64(v19 as u64), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v23);
			if v29 {
				v37 = clt_r(v24, a5);
				v38 = and_r(v23, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v25, v26);
					'l7: loop {
						'b16: {
							v49 = any(&v44);
							if v49 {
								v63 = clt_r(v45, splat(4u32 as u32));
								v64 = and_r(v44, v63);
								v65 = any(&v64);
								if v65 {
									'b26: {
										v68 = v46;
										v69 = and_r(v64, v68);
										v70 = any(&v69);
										if v70 {
											v74 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v24));
											v75 = mul_r(splat(8u32 as u32), v45);
											v76 = add_r(v74, v75);
											v79 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v69, v76), 1);
											v81 = bsl_w(v69, v79, v47);
											v84 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), v75);
											v87 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v69, v84), 1);
											v89 = bsl_w(v69, v87, v48);
											v91 = bsl_r(v69, eq64(v81, v89), v46);
											(v94, v95, v96) = (v91, v81, v89);
											break 'b26;
										} else {
											(v94, v95, v96) = (v46, v47, v48);
											break 'b26;
										}
									}
									v97 = bsl_r(v64, v94, v46);
									v98 = bic_r(v64, v27);
									v99 = any(&v98);
									if v99 {
										v102 = bsl_r(v98, add_r(v45, splat(1u32 as u32)), v45);
										(v44, v45, v46, v47, v48) = (v98, v102, v97, v95, v96);
										continue 'l7;
									} else {
										(v51, v52, v53) = (v97, v95, v96);
										break 'b16;
									}
								} else {
									(v51, v52, v53) = (v46, v47, v48);
									break 'b16;
								}
							} else {
								(v51, v52, v53) = (v46, v47, v48);
								break 'b16;
							}
						}
						v54 = bic_r(v38, v27);
						v55 = v51;
						v56 = and_r(v54, v55);
						v57 = bsl_r(v56, splat(if false { u32::MAX } else { 0 }), v28);
						v58 = orr_r(v27, v56);
						v59 = bic_r(v38, v58);
						v60 = any(&v59);
						if v60 {
							v106 = bsl_r(v59, add_r(v24, splat(1u32 as u32)), v24);
							(v23, v24, v25, v26, v27, v28) = (v59, v106, v52, v53, v58, v57);
							continue 'l1;
						} else {
							(v31, v32) = (v58, v57);
							break 'b6;
						}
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
		'b13: {
			v33 = bic_r(v3, v31);
			v34 = any(&v33);
			if v34 {
				(v113, v114, v115, v116, v117, v118) = (v33, splat(0u32 as u32), splat(v20 as u32), splat64(v19 as u64), v31, v32);
				'l12: loop {
					'b25: {
						v119 = any(&v113);
						if v119 {
							v127 = clt_r(v114, a3);
							v128 = and_r(v113, v127);
							v129 = any(&v128);
							if v129 {
								v133 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v134 = mul_r(splat(4u32 as u32), v114);
								v139 = ld_u32((0u64.wrapping_add((v133 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v128, v134), 1);
								v140 = bsl_r(v128, v139, v115);
								v141 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v140.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								(v144, v145, v146, v147) = (v128, splat(0u32 as u32), v141, v116);
								'l27: loop {
									'b38: {
										v148 = any(&v144);
										if v148 {
											v161 = clt_r(v145, splat(4u32 as u32));
											v162 = and_r(v144, v161);
											v163 = any(&v162);
											if v163 {
												'b46: {
													v166 = v146;
													v167 = and_r(v162, v166);
													v168 = any(&v167);
													if v168 {
														v171 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v167, splat64(a2 as u64), v114, v145);
														v173 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
														v175 = add_r(v173, mul_r(splat(8u32 as u32), v145));
														v178 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v167, v175), 1);
														v180 = bsl_w(v167, v178, v147);
														v182 = bsl_r(v167, eq64(v171, v180), v146);
														(v185, v186) = (v182, v180);
														break 'b46;
													} else {
														(v185, v186) = (v146, v147);
														break 'b46;
													}
												}
												v187 = bsl_r(v162, v185, v146);
												v188 = bic_r(v162, v117);
												v189 = any(&v188);
												if v189 {
													v192 = bsl_r(v188, add_r(v145, splat(1u32 as u32)), v145);
													(v144, v145, v146, v147) = (v188, v192, v187, v186);
													continue 'l27;
												} else {
													(v150, v151) = (v187, v186);
													break 'b38;
												}
											} else {
												(v150, v151) = (v146, v147);
												break 'b38;
											}
										} else {
											(v150, v151) = (v146, v147);
											break 'b38;
										}
									}
									v152 = bic_r(v128, v117);
									v153 = v150;
									v154 = and_r(v152, v153);
									v155 = bsl_r(v154, splat(if false { u32::MAX } else { 0 }), v118);
									v156 = orr_r(v117, v154);
									v157 = bic_r(v128, v156);
									v158 = any(&v157);
									if v158 {
										v196 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
										(v113, v114, v115, v116, v117, v118) = (v157, v196, v140, v151, v156, v155);
										continue 'l12;
									} else {
										(v121, v122) = (v156, v155);
										break 'b25;
									}
								}
							} else {
								(v121, v122) = (v117, v118);
								break 'b25;
							}
						} else {
							(v121, v122) = (v117, v118);
							break 'b25;
						}
					}
					v123 = bic_r(v33, v121);
					v124 = any(&v123);
					if v124 {
						if ((a4 == 4294967295u32)) {
							v202 = bsl_r(v123, splat(if true { u32::MAX } else { 0 }), v122);
							v111 = v202;
							break 'b13;
						} else {
							if v124 {
								v205 = fla(cx.fp as u64 + 6912, 352);
								v207 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v208 = add_r(v207, splat(0u32 as u32));
								v211 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v123, v208), 1);
								v212 = v211;
								v213 = fla(cx.fp as u64 + 18176, 352);
								i4ed09a5e4418fb86(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v123, a0, a4, 0u32, v212);
								v215 = fla(cx.fp as u64 + 59904, 352);
								cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 59904), &v123, 352);
								cpyb((cx.fp as u64 + 6912), (cx.fp as u64 + 18176), &v123, 352);
								v218 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v123, v205);
								(v221, v222, v223, v224, v225, v226) = (v123, v218, splat64(v19 as u64), splat64(v19 as u64), v121, v122);
								'l45: loop {
									'b53: {
										v227 = any(&v221);
										if v227 {
											v235 = cne_r(v222, splat(4294967295u32 as u32));
											v236 = and_r(v221, v235);
											v237 = any(&v236);
											if v237 {
												(v242, v243, v244, v245, v246) = (v236, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }), v223, v224);
												'l54: loop {
													'b59: {
														v247 = any(&v242);
														if v247 {
															v261 = clt_r(v243, splat(4u32 as u32));
															v262 = and_r(v242, v261);
															v263 = any(&v262);
															if v263 {
																'b64: {
																	v266 = v244;
																	v267 = and_r(v262, v266);
																	v268 = any(&v267);
																	if v268 {
																		v271 = i6229144da768993e(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v267, a0, a4, v222);
																		v272 = fla(cx.fp as u64 + 37120, 80);
																		i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v267, a0, v271);
																		v274 = fla(cx.fp as u64 + 49152, 80);
																		cpyb((cx.fp as u64 + 37120), (cx.fp as u64 + 49152), &v267, 80);
																		v276 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v267, v272, v222, v243);
																		v277 = bsl_w(v267, v276, v245);
																		v279 = add_r(v207, mul_r(splat(8u32 as u32), v243));
																		v282 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v267, v279), 1);
																		v284 = bsl_w(v267, v282, v246);
																		v286 = bsl_r(v267, eq64(v277, v284), v244);
																		(v289, v290, v291) = (v286, v277, v284);
																		break 'b64;
																	} else {
																		(v289, v290, v291) = (v244, v245, v246);
																		break 'b64;
																	}
																}
																v292 = bsl_r(v262, v289, v244);
																v293 = bic_r(v262, v225);
																v294 = any(&v293);
																if v294 {
																	v297 = bsl_r(v293, add_r(v243, splat(1u32 as u32)), v243);
																	(v242, v243, v244, v245, v246) = (v293, v297, v292, v290, v291);
																	continue 'l54;
																} else {
																	(v249, v250, v251) = (v292, v290, v291);
																	break 'b59;
																}
															} else {
																(v249, v250, v251) = (v244, v245, v246);
																break 'b59;
															}
														} else {
															(v249, v250, v251) = (v244, v245, v246);
															break 'b59;
														}
													}
													v252 = bic_r(v236, v225);
													v253 = v249;
													v254 = and_r(v252, v253);
													v255 = bsl_r(v254, splat(if false { u32::MAX } else { 0 }), v226);
													v256 = orr_r(v225, v254);
													v257 = bic_r(v236, v256);
													v258 = any(&v257);
													if v258 {
														v300 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v257, v205);
														v301 = bsl_r(v257, v300, v222);
														(v221, v222, v223, v224, v225, v226) = (v257, v301, v250, v251, v256, v255);
														continue 'l45;
													} else {
														(v229, v230) = (v256, v255);
														break 'b53;
													}
												}
											} else {
												(v229, v230) = (v225, v226);
												break 'b53;
											}
										} else {
											(v229, v230) = (v225, v226);
											break 'b53;
										}
									}
									v231 = bic_r(v123, v229);
									v232 = bsl_r(v231, splat(if true { u32::MAX } else { 0 }), v230);
									v111 = v232;
									break 'b13;
								}
							} else {
								v111 = v122;
								break 'b13;
							}
						}
					} else {
						v111 = v122;
						break 'b13;
					}
				}
			} else {
				v111 = v32;
				break 'b13;
			}
		}
		return v111;
	}
}

/// `clif_f17_end_stated`, called.
pub(super) unsafe fn i10af19d303f29807(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0)] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i956be356d50b8474(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = iab7effc9b5834a2a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = add_r(v21, v22);
			v27 = v23;
			break 'b3;
		} else {
			v25 = i71186cf65daee9a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `same_key`, called.
pub(super) unsafe fn i10b238125d103c3e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v13: bool;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v59: R<2>;
	'b4: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = false;
		v14 = (l64(a0)[first(&v3)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			(v25, v26, v27, v28) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v37 = clt_r(v26, a2);
						v38 = and_r(v25, v37);
						v39 = any(&v38);
						if v39 {
							v46 = and_r((lo::<2, 4>(shrv64(a1, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v26), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32));
							v47 = i2441dbd1d84665e5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v38, a0, a3, v46);
							v48 = i2441dbd1d84665e5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v38, a0, a4, v46);
							v50 = ne64(v47, v48);
							v51 = and_r(v38, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v27);
							v53 = orr_r(v28, v51);
							v54 = bic_r(v38, v53);
							v55 = any(&v54);
							if v55 {
								v59 = bsl_r(v54, add_r(v26, splat(1u32 as u32)), v26);
								(v25, v26, v27, v28) = (v54, v59, v52, v53);
								continue 'l3;
							} else {
								(v31, v32) = (v53, v52);
								break 'b9;
							}
						} else {
							(v31, v32) = (v28, v27);
							break 'b9;
						}
					} else {
						(v31, v32) = (v28, v27);
						break 'b9;
					}
				}
				v33 = bic_r(v3, v31);
				v34 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v32);
				v23 = v34;
				break 'b4;
			}
		} else {
			v21 = ib83cf02de3098929(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2, a3, a4);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `extra_col`, called.
pub(super) unsafe fn i110ea30c6984e83b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v6: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v29: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v72: R<2>;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v6 = 0u32;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27, v28) = (v1, splat(0u32 as u32), splat(v6 as u32), a1, splat(v6 as u32), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v23);
					if v29 {
						v38 = lda_u32(add64(a0, splat64(24u64 as u64)), v23);
						v40 = clt_r(v24, v38);
						v41 = and_r(v23, v40);
						v42 = any(&v41);
						if v42 {
							v46 = add_r(splat(64u32 as u32), mul_r(v24, splat(16u32 as u32)));
							v49 = lda_u32(add64(a0, cat_w(v46, R([vdupq_n_u32(0); 2]))), v41);
							v50 = bsl_r(v41, v49, v25);
							v51 = ceq_r(v50, splat(32u32 as u32));
							v52 = v51;
							v53 = and_r(v41, v52);
							v55 = bsl_r(v53, sub_r(v26, splat(1u32 as u32)), v26);
							v58 = bsl_r(v53, ceq_r(v26, splat(0u32 as u32)), v51);
							v59 = and_r(v41, v58);
							v63 = lda_u8(add64(a0, cat_w(add_r(v46, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v59);
							v65 = bsl_r(v59, v63, v27);
							v66 = orr_r(v28, v59);
							v67 = bic_r(v41, v66);
							v68 = any(&v67);
							if v68 {
								v72 = bsl_r(v67, add_r(v24, splat(1u32 as u32)), v24);
								(v23, v24, v25, v26, v27, v28) = (v67, v72, v50, v55, v65, v66);
								continue 'l3;
							} else {
								(v31, v32, v33) = (v66, v55, v65);
								break 'b9;
							}
						} else {
							(v31, v32, v33) = (v28, v26, v27);
							break 'b9;
						}
					} else {
						(v31, v32, v33) = (v28, v26, v27);
						break 'b9;
					}
				}
				v34 = bic_r(v1, v31);
				v35 = bsl_r(v34, v32, v33);
				v21 = v35;
				break 'b4;
			}
		} else {
			v19 = ia6b6c37dc709e7cd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `enc_row`, called.
pub(super) unsafe fn i11afc183959fac26(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u64(add64(a0, splat64(240u64 as u64)), v0);
			v18 = lda_u32(add64(a0, splat64(344u64 as u64)), v0);
			v20 = lda_u32(add64(a0, splat64(324u64 as u64)), v0);
			v21 = add_r(v20, a1);
			v22 = add64(a0, splat64(304u64 as u64));
			v23 = lda_u32(v22, v0);
			v30 = lda_u32(add64(v16, cat_w(add_r(v18, mul_r(splat(4u32 as u32), add_r(mul_r(v21, v23), a2))), R([vdupq_n_u32(0); 2]))), v0);
			v31 = lda_u32(v22, v0);
			v32 = bsl_r(v0, { let w0 = words2(v30); let w1 = words2(v31); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v36 = v32;
			break 'b3;
		} else {
			v34 = ie8c3e05777a2a518(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, a2);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn i11be4baf418472f7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v24: R<2>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v143: R<2>;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: R<4>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v196: u64;
	let mut v200: u64;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v210: R<2>;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: bool;
	let mut v211: u32;
	let mut v212: u64;
	let mut v214: u32;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v251: u64;
	let mut v252: bool;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v244: R<2>;
	let mut v264: u32;
	let mut v265: u64;
	let mut v267: u32;
	let mut v268: bool;
	let mut v272: u32;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v284: R<2>;
	let mut v294: bool;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v308: R<2>;
	let mut v310: u32;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v853: u32;
	let mut v854: R<2>;
	let mut v855: R<4>;
	let mut v857: R<4>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v332: R<2>;
	let mut v333: R<4>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v364: bool;
	let mut v864: bool;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1018: R<2>;
	let mut v353: R<2>;
	let mut v372: u32;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v366: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v866: R<2>;
	let mut v1019: bool;
	let mut v380: R<2>;
	let mut v383: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: bool;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: bool;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: bool;
	let mut v1021: R<2>;
	let mut v400: u32;
	let mut v403: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v887: R<2>;
	let mut v889: R<2>;
	let mut v892: R<2>;
	let mut v915: u32;
	let mut v916: u64;
	let mut v917: u32;
	let mut v918: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v924: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: R<4>;
	let mut v927: R<2>;
	let mut v928: R<4>;
	let mut v1029: u32;
	let mut v1030: u32;
	let mut v1031: bool;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v441: bool;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: bool;
	let mut v934: bool;
	let mut v1039: R<2>;
	let mut v1035: R<2>;
	let mut v1037: R<2>;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v897: u32;
	let mut v898: u32;
	let mut v900: R<2>;
	let mut v903: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: bool;
	let mut v1004: u32;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1044: bool;
	let mut v1076: u32;
	let mut v1077: R<2>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<4>;
	let mut v1082: R<4>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v443: R<2>;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v449: u32;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v904: R<2>;
	let mut v905: bool;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: bool;
	let mut v1047: u32;
	let mut v1048: R<2>;
	let mut v1053: R<2>;
	let mut v1055: R<4>;
	let mut v1059: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<2>;
	let mut v1064: R<2>;
	let mut v1086: R<2>;
	let mut v1087: R<2>;
	let mut v1088: R<2>;
	let mut v434: R<2>;
	let mut v471: bool;
	let mut v908: R<2>;
	let mut v949: R<2>;
	let mut v951: R<2>;
	let mut v954: R<2>;
	let mut v1065: R<2>;
	let mut v1066: bool;
	let mut v1089: bool;
	let mut v1218: u64;
	let mut v1219: u64;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v957: bool;
	let mut v1069: R<2>;
	let mut v1100: R<2>;
	let mut v1101: R<2>;
	let mut v1102: bool;
	let mut v1091: R<2>;
	let mut v484: u32;
	let mut v486: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v492: u32;
	let mut v494: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v502: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v475: bool;
	let mut v959: u32;
	let mut v960: u32;
	let mut v962: R<2>;
	let mut v965: R<2>;
	let mut v1105: u32;
	let mut v1106: u32;
	let mut v1107: bool;
	let mut v1093: R<2>;
	let mut v1094: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1097: bool;
	let mut v511: bool;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v970: bool;
	let mut v1110: R<2>;
	let mut v1112: R<2>;
	let mut v1115: R<2>;
	let mut v1131: u32;
	let mut v1132: u64;
	let mut v1133: u32;
	let mut v1134: R<2>;
	let mut v1136: R<2>;
	let mut v1137: R<2>;
	let mut v1138: R<2>;
	let mut v1140: R<2>;
	let mut v1148: R<2>;
	let mut v1149: R<2>;
	let mut v1150: R<2>;
	let mut v1151: R<2>;
	let mut v1152: R<2>;
	let mut v1153: R<4>;
	let mut v1143: R<2>;
	let mut v1144: R<2>;
	let mut v1145: R<2>;
	let mut v1146: R<4>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v605: R<2>;
	let mut v606: u64;
	let mut v609: R<2>;
	let mut v612: R<2>;
	let mut v975: R<2>;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: bool;
	let mut v985: R<2>;
	let mut v986: R<4>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1119: R<2>;
	let mut v1120: R<2>;
	let mut v1121: bool;
	let mut v1154: bool;
	let mut v526: u32;
	let mut v527: u32;
	let mut v528: u32;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v613: R<2>;
	let mut v614: bool;
	let mut v990: u32;
	let mut v991: u32;
	let mut v993: R<2>;
	let mut v994: u32;
	let mut v997: R<4>;
	let mut v987: R<2>;
	let mut v988: bool;
	let mut v1124: R<2>;
	let mut v1157: R<2>;
	let mut v1158: R<2>;
	let mut v1159: bool;
	let mut v1210: u32;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v533: bool;
	let mut v595: R<2>;
	let mut v617: u64;
	let mut v618: bool;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v1001: R<2>;
	let mut v1162: u32;
	let mut v1163: u32;
	let mut v1164: bool;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v627: u32;
	let mut v628: u64;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v1171: R<2>;
	let mut v1168: R<2>;
	let mut v1169: R<2>;
	let mut v591: R<2>;
	let mut v551: u32;
	let mut v552: u64;
	let mut v554: u32;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v561: u32;
	let mut v563: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v633: bool;
	let mut v1172: R<2>;
	let mut v1173: R<2>;
	let mut v1174: R<2>;
	let mut v1175: R<2>;
	let mut v1176: bool;
	let mut v568: bool;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v1179: u32;
	let mut v1180: R<2>;
	let mut v1185: R<2>;
	let mut v1187: R<4>;
	let mut v1191: R<2>;
	let mut v1192: R<2>;
	let mut v1194: R<2>;
	let mut v1196: R<4>;
	let mut v1199: R<2>;
	let mut v1200: R<2>;
	let mut v1201: R<2>;
	let mut v1202: R<4>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: bool;
	let mut v648: R<2>;
	let mut v652: R<2>;
	let mut v653: bool;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v1203: R<2>;
	let mut v1204: bool;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v576: R<2>;
	let mut v657: R<2>;
	let mut v669: bool;
	let mut v1207: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: bool;
	let mut v679: u32;
	let mut v681: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v687: u32;
	let mut v689: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v697: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: bool;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: bool;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v723: u32;
	let mut v724: u32;
	let mut v725: u32;
	let mut v714: R<2>;
	let mut v715: bool;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v730: bool;
	let mut v844: R<2>;
	let mut v740: R<2>;
	let mut v741: bool;
	let mut v840: R<2>;
	let mut v743: u32;
	let mut v744: u32;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v748: R<2>;
	let mut v753: u32;
	let mut v754: u64;
	let mut v756: u32;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v763: u32;
	let mut v765: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: bool;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: bool;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v777: R<2>;
	let mut v779: R<4>;
	let mut v782: R<2>;
	let mut v786: R<2>;
	let mut v790: R<2>;
	let mut v792: R<4>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: bool;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: bool;
	let mut v827: R<2>;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v816: R<2>;
	let mut v818: R<2>;
	let mut v836: R<2>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64 + 7936);
	v88 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64 + 48640);
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
	{ let f = [(v88 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v87 as u64) as *mut u8, 176); }
	v93 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v24, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v24, v132);
		v134 = bic_r(v24, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				'b15: {
					v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v156 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
					v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
					v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v162 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
					v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v165 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
					v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v168 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
					v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
					v172 = (((v104 as u64)) as *const u32).read_unaligned();
					v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v177 = fla(cx.fp as u64 + 22528, 48);
					v178 = v101.wrapping_add(56u64);
					v179 = (((v178 as u64)) as *const u32).read_unaligned();
					v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
					v181 = v101.wrapping_add(60u64);
					v182 = (((v181 as u64)) as *const u32).read_unaligned();
					v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
					v184 = fla(cx.fp as u64 + 24064, 48);
					v186 = splat(if ((v180 == v180)) { u32::MAX } else { 0 });
					v187 = bic_r(v150, v186);
					v189 = splat(if ((v183 == v183)) { u32::MAX } else { 0 });
					v190 = bic_r(v150, v189);
					v191 = orr_r(v187, v190);
					v192 = any(&v191);
					if v192 {
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
						v196 = (cx.fp as u64 + 34816);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v196 as u64); 8], &v150, 48);
						break 'b15;
					} else {
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
						v200 = (cx.fp as u64 + 34816);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v200 as u64); 8], &v150, 48);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 22528), (cx.fp as u64 + 24064), &v150, 48);
				(v205, v206, v207) = (v150, splat(0u32 as u32), splat(0u32 as u32));
				'l16: loop {
					'b21: {
						v208 = any(&v205);
						if v208 {
							v221 = clt_r(v206, splat(v176 as u32));
							v222 = and_r(v205, v221);
							v223 = any(&v222);
							if v223 {
								'b26: {
									v226 = (words2(v206)[first(&v222)] as u32);
									v227 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v156, v165, v168, v226, v172, v174);
									v228 = (v227 != 4294967295u32);
									if v228 {
										v231 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v156, v165, v168, v226, v172);
										v232 = bsl_r(v222, v231, splat(if v228 { u32::MAX } else { 0 }));
										v235 = v232;
										break 'b26;
									} else {
										v235 = splat(if v228 { u32::MAX } else { 0 });
										break 'b26;
									}
								}
								v236 = v235;
								v237 = and_r(v222, v236);
								v239 = bsl_r(v237, add_r(v207, splat(1u32 as u32)), v207);
								v240 = bic_r(v222, v149);
								v241 = any(&v240);
								if v241 {
									v244 = bsl_r(v240, add_r(v206, splat(1u32 as u32)), v206);
									(v205, v206, v207) = (v240, v244, v239);
									continue 'l16;
								} else {
									v210 = v239;
									break 'b21;
								}
							} else {
								v210 = v207;
								break 'b21;
							}
						} else {
							v210 = v207;
							break 'b21;
						}
					}
					'b27: {
						v211 = (((v178 as u64)) as *const u32).read_unaligned();
						v212 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v211);
						v214 = (((v212.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v215 = cgt_r(v210, splat(0u32 as u32));
						v216 = v215;
						v217 = and_r(v150, v216);
						v218 = any(&v217);
						if v218 {
							v251 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v214 as u32), v210))), R([vdupq_n_u32(0); 2])))[first(&v217)] as u64);
							v252 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v217, v112, 14u32, v251);
							v254 = bsl_r(v217, splat(if ((!v252)) { u32::MAX } else { 0 }), v215);
							v257 = v254;
							break 'b27;
						} else {
							v257 = v215;
							break 'b27;
						}
					}
					v258 = v257;
					v259 = and_r(v150, v258);
					v260 = orr_r(v149, v259);
					v261 = bic_r(v150, v260);
					v262 = any(&v261);
					if v262 {
						'b34: {
							v264 = (((v178 as u64)) as *const u32).read_unaligned();
							v265 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v261, v87, v264);
							v267 = (((v265.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v268 = (v267 != 0u32);
							if v268 {
								v272 = (((v265.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v274 = bsl_r(v261, splat(if ((v272 == 0u32)) { u32::MAX } else { 0 }), splat(if v268 { u32::MAX } else { 0 }));
								v277 = v274;
								break 'b34;
							} else {
								v277 = splat(if v268 { u32::MAX } else { 0 });
								break 'b34;
							}
						}
						'b38: {
							v278 = v277;
							v279 = and_r(v261, v278);
							v280 = any(&v279);
							if v280 {
								(v288, v289, v290, v291, v292, v293) = (v279, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l37: loop {
									'b45: {
										v294 = any(&v288);
										if v294 {
											v302 = clt_r(v289, splat(8u32 as u32));
											v303 = and_r(v288, v302);
											v304 = any(&v303);
											if v304 {
												'b54: {
													v308 = add_r(splat(v174.wrapping_mul(8u32) as u32), v289);
													v310 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v313 = add_r(add_r(splat(v310 as u32), mul_r(splat(128u32 as u32), v308)), splat(8u32 as u32));
													v316 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v303, v313), 1);
													v318 = bsl_r(v303, cne_r(v316, splat(0u32 as u32)), v290);
													v320 = ceq_r(v318, R([vdupq_n_u32(0); 2]));
													v321 = and_r(v303, v320);
													v322 = bic_r(v303, v321);
													v323 = bic_r(v322, v260);
													v324 = any(&v323);
													if v324 {
														v327 = bsl_r(v323, splat(if true { u32::MAX } else { 0 }), v291);
														v328 = add_r(splat(5u32 as u32), v289);
														v332 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v323, v328), 4);
														v333 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v323, v87, v332);
														v335 = lda_u32(add64(v333, splat64(328u64 as u64)), v323);
														v337 = bsl_r(v323, ceq_r(v335, splat(810440018u32 as u32)), v292);
														v338 = v337;
														v339 = and_r(v323, v338);
														v341 = lda_u32(add64(v333, splat64(332u64 as u64)), v339);
														v343 = bsl_r(v339, add_r(v293, v341), v293);
														(v346, v347, v348) = (v327, v337, v343);
														break 'b54;
													} else {
														(v346, v347, v348) = (v291, v292, v293);
														break 'b54;
													}
												}
												v349 = bic_r(v303, v260);
												v350 = any(&v349);
												if v350 {
													v353 = bsl_r(v349, add_r(v289, splat(1u32 as u32)), v289);
													(v288, v289, v290, v291, v292, v293) = (v349, v353, v318, v346, v347, v348);
													continue 'l37;
												} else {
													(v296, v297) = (v348, v346);
													break 'b45;
												}
											} else {
												(v296, v297) = (v293, v291);
												break 'b45;
											}
										} else {
											(v296, v297) = (v293, v291);
											break 'b45;
										}
									}
									v298 = bic_r(v279, v260);
									v299 = any(&v298);
									if v299 {
										(v358, v359, v360, v361, v362, v363) = (v298, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v296);
										'l55: loop {
											'b68: {
												v364 = any(&v358);
												if v364 {
													v372 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v373 = bsl_r(v358, splat(v372 as u32), v360);
													v375 = clt_r(v359, v373);
													v376 = and_r(v358, v375);
													v377 = any(&v376);
													if v377 {
														'b85: {
															v380 = mul_r(splat(8u32 as u32), v359);
															v383 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v380, splat(4u32 as u32))));
															v386 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v376, v383), 1);
															v387 = bsl_r(v376, v386, v361);
															v388 = cne_r(v387, splat(4294967295u32 as u32));
															v389 = v388;
															v390 = and_r(v376, v389);
															v393 = and_r(v388, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v387.0[r], vdupq_n_s32(-3)))), splat(v174 as u32)));
															v394 = v393;
															v395 = and_r(v376, v394);
															v396 = any(&v395);
															if v396 {
																v400 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v403 = add_r(add_r(splat(v400 as u32), mul_r(splat(128u32 as u32), v387)), splat(8u32 as u32));
																v406 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v395, v403), 1);
																v408 = bsl_r(v395, cne_r(v406, splat(0u32 as u32)), v393);
																v411 = v408;
																break 'b85;
															} else {
																v411 = v393;
																break 'b85;
															}
														}
														'b107: {
															v412 = v411;
															v413 = and_r(v376, v412);
															v414 = any(&v413);
															if v414 {
																v418 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v380, splat(2u32 as u32))));
																v421 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v413, v418), 1);
																v422 = bsl_r(v413, v421, v362);
																v423 = ib2023156da930aaa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v413, v87, v422);
																v425 = bsl_r(v413, add_r(v363, v423), v363);
																(v428, v429) = (v422, v425);
																break 'b107;
															} else {
																(v428, v429) = (v362, v363);
																break 'b107;
															}
														}
														v430 = bic_r(v376, v260);
														v431 = any(&v430);
														if v431 {
															v434 = bsl_r(v430, add_r(v359, splat(1u32 as u32)), v359);
															(v358, v359, v360, v361, v362, v363) = (v430, v434, v373, v387, v428, v429);
															continue 'l55;
														} else {
															v366 = v429;
															break 'b68;
														}
													} else {
														v366 = v363;
														break 'b68;
													}
												} else {
													v366 = v363;
													break 'b68;
												}
											}
											v367 = v297;
											v368 = and_r(v298, v367);
											v369 = any(&v368);
											if v369 {
												(v439, v440) = (v368, splat(16u32 as u32));
												'l86: loop {
													'b110: {
														v441 = any(&v439);
														if v441 {
															v453 = clt_r(v440, mul_r(splat(2u32 as u32), v366));
															v454 = and_r(v439, v453);
															v455 = any(&v454);
															if v455 {
																v459 = bsl_r(v454, mul_r(v440, splat(2u32 as u32)), v440);
																v460 = bic_r(v454, v260);
																(v439, v440) = (v460, v459);
																continue 'l86;
															} else {
																break 'b110;
															}
														} else {
															break 'b110;
														}
													}
													v443 = bic_r(v368, v260);
													v445 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v440));
													v447 = add_r(add_r(v445, splat(4u32 as u32)), splat(160u32 as u32));
													v449 = (((base_on(&v443, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													(v463, v464, v465, v466, v467, v468, v469, v470) = (v443, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v447);
													'l122: loop {
														'b142: {
															v471 = any(&v463);
															if v471 {
																v478 = clt_r(v464, splat(v449 as u32));
																v479 = and_r(v463, v478);
																v480 = any(&v479);
																if v480 {
																	v484 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																	v486 = add_r(splat(v484 as u32), mul_r(splat(4u32 as u32), v464));
																	v489 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v479, v486), 1);
																	v490 = bsl_r(v479, v489, v465);
																	v492 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v494 = add_r(splat(v492 as u32), mul_r(splat(4u32 as u32), v490));
																	v497 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v479, v494), 1);
																	v498 = bsl_r(v479, v497, v466);
																	v499 = add_r(v498, splat(24u32 as u32));
																	v502 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v479, v499), 1);
																	(v505, v506, v507, v508, v509, v510) = (v479, splat(1u32 as u32), v467, v468, v469, v470);
																	'l148: loop {
																		'b167: {
																			v511 = any(&v505);
																			if v511 {
																				v521 = clt_r(v506, v502);
																				v522 = and_r(v505, v521);
																				v523 = any(&v522);
																				if v523 {
																					'b190: {
																						v526 = (words2(v464)[first(&v522)] as u32);
																						v527 = (words2(v506)[first(&v522)] as u32);
																						v528 = ia765f8cc2826a82b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v522, v156, v165, v174, v526, v527);
																						if ((v528 == 0u32)) {
																							(v538, v539, v540, v541) = (v507, v508, v509, v510);
																							break 'b190;
																						} else {
																							v533 = i7e694d076d2cea0a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v522, v156, v165, v174, v526, v527, v528);
																							if ((!v533)) {
																								(v538, v539, v540, v541) = (v507, v508, v509, v510);
																								break 'b190;
																							} else {
																								if v523 {
																									v551 = (((v101.wrapping_add((((5u32.wrapping_add(((v528.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v552 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v522, v87, v551);
																									v554 = (((v552.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									v556 = bsl_r(v522, splat(if ((v554 == 810440018u32)) { u32::MAX } else { 0 }), v507);
																									v557 = v556;
																									v558 = and_r(v522, v557);
																									v559 = bic_r(v522, v557);
																									v561 = (((base_on(&v558, (v552.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																									v563 = bsl_r(v559, splat(0u32 as u32), bsl_r(v558, splat(v561 as u32), v508));
																									(v566, v567) = (v522, splat(16u32 as u32));
																									'l205: loop {
																										'b218: {
																											v568 = any(&v566);
																											if v568 {
																												v580 = clt_r(v567, mul_r(splat(2u32 as u32), v563));
																												v581 = and_r(v566, v580);
																												v582 = any(&v581);
																												if v582 {
																													v586 = bsl_r(v581, mul_r(v567, splat(2u32 as u32)), v567);
																													v587 = bic_r(v581, v260);
																													(v566, v567) = (v587, v586);
																													continue 'l205;
																												} else {
																													break 'b218;
																												}
																											} else {
																												break 'b218;
																											}
																										}
																										v570 = bic_r(v522, v260);
																										v572 = bsl_r(v570, add_r(v509, splat(1u32 as u32)), v509);
																										v576 = bsl_r(v570, add_r(v510, mul_r(splat(4u32 as u32), add_r(v567, v563))), v510);
																										(v538, v539, v540, v541) = (v556, v563, v572, v576);
																										break 'b190;
																									}
																								} else {
																									(v538, v539, v540, v541) = (v507, v508, v509, v510);
																									break 'b190;
																								}
																							}
																						}
																					}
																					v542 = bic_r(v522, v260);
																					v543 = any(&v542);
																					if v543 {
																						v591 = bsl_r(v542, add_r(v506, splat(1u32 as u32)), v506);
																						(v505, v506, v507, v508, v509, v510) = (v542, v591, v538, v539, v540, v541);
																						continue 'l148;
																					} else {
																						(v513, v514, v515, v516) = (v538, v539, v540, v541);
																						break 'b167;
																					}
																				} else {
																					(v513, v514, v515, v516) = (v507, v508, v509, v510);
																					break 'b167;
																				}
																			} else {
																				(v513, v514, v515, v516) = (v507, v508, v509, v510);
																				break 'b167;
																			}
																		}
																		v517 = bic_r(v479, v260);
																		v518 = any(&v517);
																		if v518 {
																			v595 = bsl_r(v517, add_r(v464, splat(1u32 as u32)), v464);
																			(v463, v464, v465, v466, v467, v468, v469, v470) = (v517, v595, v490, v498, v513, v514, v515, v516);
																			continue 'l122;
																		} else {
																			(v473, v474) = (v515, v516);
																			break 'b142;
																		}
																	}
																} else {
																	(v473, v474) = (v469, v470);
																	break 'b142;
																}
															} else {
																(v473, v474) = (v469, v470);
																break 'b142;
															}
														}
														v475 = any(&v443);
														if v475 {
															'b168: {
																v599 = cgt_r(v473, splat(8u32 as u32));
																v600 = and_r(v443, v599);
																v601 = any(&v600);
																if v601 {
																	{ let a = [(v265.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v600); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																	v606 = v112.wrapping_add(360u64);
																	(((v606 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v609 = orr_r(v260, v600);
																	v612 = v609;
																	break 'b168;
																} else {
																	v612 = v260;
																	break 'b168;
																}
															}
															v613 = bic_r(v443, v612);
															v614 = any(&v613);
															if v614 {
																v617 = (l64(cat_w(v474, R([vdupq_n_u32(0); 2])))[first(&v613)] as u64);
																v618 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v613, v112, 15u32, v617);
																v620 = splat(if ((!v618)) { u32::MAX } else { 0 });
																v621 = and_r(v613, v620);
																v622 = orr_r(v612, v621);
																v623 = bic_r(v613, v622);
																v624 = any(&v623);
																if v624 {
																	v627 = (((v181 as u64)) as *const u32).read_unaligned();
																	v628 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v623, v87, v627);
																	(v631, v632) = (v623, splat(0u32 as u32));
																	'l203: loop {
																		'b214: {
																			v633 = any(&v631);
																			if v633 {
																				v642 = clt_r(v632, v440);
																				v643 = and_r(v631, v642);
																				v644 = any(&v643);
																				if v644 {
																					v648 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v632));
																					{ let i = words2(v648); stj_u32(v643, splat(0u32 as u32), |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v652 = bic_r(v643, v622);
																					v653 = any(&v652);
																					if v653 {
																						v657 = bsl_r(v652, add_r(v632, splat(1u32 as u32)), v632);
																						(v631, v632) = (v652, v657);
																						continue 'l203;
																					} else {
																						break 'b214;
																					}
																				} else {
																					break 'b214;
																				}
																			} else {
																				break 'b214;
																			}
																		}
																		(((v628.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v440)[last(&v623)] as u32));
																		{ let i = words2(v445); stj_u32(v623, v473, |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v660, v661, v662, v663, v664, v665, v666, v667, v668) = (v623, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v447);
																		'l221: loop {
																			'b228: {
																				v669 = any(&v660);
																				if v669 {
																					v673 = clt_r(v661, splat(v449 as u32));
																					v674 = and_r(v660, v673);
																					v675 = any(&v674);
																					if v675 {
																						v679 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																						v681 = add_r(splat(v679 as u32), mul_r(splat(4u32 as u32), v661));
																						v684 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v674, v681), 1);
																						v685 = bsl_r(v674, v684, v662);
																						v687 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v689 = add_r(splat(v687 as u32), mul_r(splat(4u32 as u32), v685));
																						v692 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v674, v689), 1);
																						v693 = bsl_r(v674, v692, v663);
																						v694 = add_r(v693, splat(24u32 as u32));
																						v697 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v674, v694), 1);
																						(v700, v701, v702, v703, v704, v705, v706) = (v674, splat(1u32 as u32), v664, v665, v666, v667, v668);
																						'l229: loop {
																							'b236: {
																								v707 = any(&v700);
																								if v707 {
																									v718 = clt_r(v701, v697);
																									v719 = and_r(v700, v718);
																									v720 = any(&v719);
																									if v720 {
																										'b241: {
																											v723 = (words2(v661)[first(&v719)] as u32);
																											v724 = (words2(v701)[first(&v719)] as u32);
																											v725 = ia765f8cc2826a82b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v719, v156, v165, v174, v723, v724);
																											if ((v725 == 0u32)) {
																												(v735, v736, v737, v738, v739) = (v702, v703, v704, v705, v706);
																												break 'b241;
																											} else {
																												v730 = i7e694d076d2cea0a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v719, v156, v165, v174, v723, v724, v725);
																												if ((!v730)) {
																													(v735, v736, v737, v738, v739) = (v702, v703, v704, v705, v706);
																													break 'b241;
																												} else {
																													if v720 {
																														v743 = v725.wrapping_sub(1u32);
																														v744 = (v743 & 255u32);
																														v745 = bsl_r(v719, v445, v702);
																														v746 = add_r(v745, splat(4u32 as u32));
																														v748 = add_r(v746, mul_r(splat(20u32 as u32), v703));
																														v753 = (((v101.wrapping_add((((5u32.wrapping_add(v744) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																														v754 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v719, v87, v753);
																														v756 = (((v754.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																														v758 = bsl_r(v719, splat(if ((v756 == 810440018u32)) { u32::MAX } else { 0 }), v704);
																														v759 = v758;
																														v760 = and_r(v719, v759);
																														v761 = bic_r(v719, v759);
																														v763 = (((base_on(&v760, (v754.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																														v765 = bsl_r(v761, splat(0u32 as u32), bsl_r(v760, splat(v763 as u32), v705));
																														(v768, v769) = (v719, splat(16u32 as u32));
																														'l248: loop {
																															'b253: {
																																v770 = any(&v768);
																																if v770 {
																																	v799 = clt_r(v769, mul_r(splat(2u32 as u32), v765));
																																	v800 = and_r(v768, v799);
																																	v801 = any(&v800);
																																	if v801 {
																																		v805 = bsl_r(v800, mul_r(v769, splat(2u32 as u32)), v769);
																																		v806 = bic_r(v800, v622);
																																		(v768, v769) = (v806, v805);
																																		continue 'l248;
																																	} else {
																																		break 'b253;
																																	}
																																} else {
																																	break 'b253;
																																}
																															}
																															v772 = bic_r(v719, v622);
																															v773 = add_r(v748, splat(0u32 as u32));
																															{ let i = words2(v773); stj_u32(v772, splat(v744 as u32), |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v777 = add_r(v748, splat(4u32 as u32));
																															v779 = add64(splat64(v628 as u64), cat_w(v777, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v777); stj_u32(v772, splat(v743.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v782 = add_r(v748, splat(8u32 as u32));
																															{ let i = words2(v782); stj_u32(v772, v769, |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v786 = add_r(v748, splat(12u32 as u32));
																															{ let i = words2(v786); stj_u32(v772, v706, |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v790 = add_r(v748, splat(16u32 as u32));
																															v792 = add64(splat64(v628 as u64), cat_w(v790, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v790); stj_u32(v772, add_r(v706, mul_r(splat(4u32 as u32), v769)), |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v809, v810) = (v772, splat(0u32 as u32));
																															'l254: loop {
																																'b259: {
																																	v811 = any(&v809);
																																	if v811 {
																																		v821 = clt_r(v810, v769);
																																		v822 = and_r(v809, v821);
																																		v823 = any(&v822);
																																		if v823 {
																																			v827 = add_r(v706, mul_r(splat(4u32 as u32), v810));
																																			{ let i = words2(v827); stj_u32(v822, splat(0u32 as u32), |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v831 = bic_r(v822, v622);
																																			v832 = any(&v831);
																																			if v832 {
																																				v836 = bsl_r(v831, add_r(v810, splat(1u32 as u32)), v810);
																																				(v809, v810) = (v831, v836);
																																				continue 'l254;
																																			} else {
																																				break 'b259;
																																			}
																																		} else {
																																			break 'b259;
																																		}
																																	} else {
																																		break 'b259;
																																	}
																																}
																																v816 = bsl_r(v772, add_r(v706, mul_r(splat(4u32 as u32), add_r(v769, v765))), v706);
																																v818 = bsl_r(v772, add_r(v703, splat(1u32 as u32)), v703);
																																(v735, v736, v737, v738, v739) = (v745, v818, v758, v765, v816);
																																break 'b241;
																															}
																														}
																													} else {
																														(v735, v736, v737, v738, v739) = (v702, v703, v704, v705, v706);
																														break 'b241;
																													}
																												}
																											}
																										}
																										v740 = bic_r(v719, v622);
																										v741 = any(&v740);
																										if v741 {
																											v840 = bsl_r(v740, add_r(v701, splat(1u32 as u32)), v701);
																											(v700, v701, v702, v703, v704, v705, v706) = (v740, v840, v735, v736, v737, v738, v739);
																											continue 'l229;
																										} else {
																											(v709, v710, v711, v712, v713) = (v735, v736, v737, v738, v739);
																											break 'b236;
																										}
																									} else {
																										(v709, v710, v711, v712, v713) = (v702, v703, v704, v705, v706);
																										break 'b236;
																									}
																								} else {
																									(v709, v710, v711, v712, v713) = (v702, v703, v704, v705, v706);
																									break 'b236;
																								}
																							}
																							v714 = bic_r(v674, v622);
																							v715 = any(&v714);
																							if v715 {
																								v844 = bsl_r(v714, add_r(v661, splat(1u32 as u32)), v661);
																								(v660, v661, v662, v663, v664, v665, v666, v667, v668) = (v714, v844, v685, v693, v709, v710, v711, v712, v713);
																								continue 'l221;
																							} else {
																								break 'b228;
																							}
																						}
																					} else {
																						break 'b228;
																					}
																				} else {
																					break 'b228;
																				}
																			}
																			if v624 {
																				(((v265.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v440)[last(&v623)] as u32));
																				v284 = v622;
																				break 'b38;
																			} else {
																				v284 = v622;
																				break 'b38;
																			}
																		}
																	}
																} else {
																	v284 = v622;
																	break 'b38;
																}
															} else {
																v284 = v612;
																break 'b38;
															}
														} else {
															v284 = v260;
															break 'b38;
														}
													}
												}
											} else {
												v284 = v260;
												break 'b38;
											}
										}
									} else {
										v284 = v260;
										break 'b38;
									}
								}
							} else {
								v284 = v260;
								break 'b38;
							}
						}
						v285 = bic_r(v261, v284);
						v286 = any(&v285);
						if v286 {
							'b53: {
								if v286 {
									(v853, v854, v855) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l52: loop {
										(v861, v862, v863) = (v285, splat(0u32 as u32), splat(0u32 as u32));
										'l56: loop {
											'b71: {
												v864 = any(&v861);
												if v864 {
													v875 = clt_r(v862, splat(v176 as u32));
													v876 = and_r(v861, v875);
													v877 = any(&v876);
													if v877 {
														'b87: {
															v880 = i3dc18efeaa62678a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v876, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v862, v172, v174);
															v881 = cne_r(v880, splat(4294967295u32 as u32));
															v882 = v881;
															v883 = and_r(v876, v882);
															v884 = any(&v883);
															if v884 {
																v887 = i3a2fa25f0677b4a6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v883, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v862, v172);
																v889 = bsl_r(v883, ceq_r(v887, splat(v853 as u32)), v881);
																v892 = v889;
																break 'b87;
															} else {
																v892 = v881;
																break 'b87;
															}
														}
														'b111: {
															v893 = v892;
															v894 = and_r(v876, v893);
															v895 = any(&v894);
															if v895 {
																v897 = (words2(v880)[first(&v894)] as u32);
																v898 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v894, v171, v897);
																v900 = bsl_r(v894, add_r(v863, splat(v898 as u32)), v863);
																v903 = v900;
																break 'b111;
															} else {
																v903 = v863;
																break 'b111;
															}
														}
														v904 = bic_r(v876, v284);
														v905 = any(&v904);
														if v905 {
															v908 = bsl_r(v904, add_r(v862, splat(1u32 as u32)), v862);
															(v861, v862, v863) = (v904, v908, v903);
															continue 'l56;
														} else {
															v866 = v903;
															break 'b71;
														}
													} else {
														v866 = v863;
														break 'b71;
													}
												} else {
													v866 = v863;
													break 'b71;
												}
											}
											'b89: {
												v868 = ceq_r(v866, splat(0u32 as u32));
												v869 = and_r(v285, v868);
												v870 = bic_r(v285, v869);
												v871 = bic_r(v870, v284);
												v872 = any(&v871);
												if v872 {
													v915 = (((v101.wrapping_add((((5u32.wrapping_add(v853) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v916 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v871, v87, v915);
													v917 = (words2(v866)[first(&v871)] as u32);
													v918 = iaef0e73fc654889b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v871, splat64(v916 as u64), v917);
													v920 = ceq_r(v918, splat(4294967295u32 as u32));
													v921 = and_r(v871, v920);
													v922 = bic_r(v871, v920);
													v924 = bsl_r(v922, v918, bsl_r(v921, splat(268435455u32 as u32), v854));
													(v930, v931, v932, v933) = (v871, splat(0u32 as u32), v924, v855);
													'l88: loop {
														v934 = any(&v930);
														if v934 {
															v937 = clt_r(v931, splat(v176 as u32));
															v938 = and_r(v930, v937);
															v939 = any(&v938);
															if v939 {
																'b135: {
																	v942 = i3dc18efeaa62678a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v938, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v931, v172, v174);
																	v943 = ceq_r(v942, splat(4294967295u32 as u32));
																	v944 = v943;
																	v945 = bic_r(v938, v944);
																	v946 = any(&v945);
																	if v946 {
																		v949 = i3a2fa25f0677b4a6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v945, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v931, v172);
																		v951 = bsl_r(v945, cne_r(v949, splat(v853 as u32)), v943);
																		v954 = v951;
																		break 'b135;
																	} else {
																		v954 = v943;
																		break 'b135;
																	}
																}
																'b151: {
																	v955 = v954;
																	v956 = bic_r(v938, v955);
																	v957 = any(&v956);
																	if v957 {
																		v959 = (words2(v942)[first(&v956)] as u32);
																		v960 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v956, v171, v959);
																		v962 = bsl_r(v956, splat(if ((v960 == 0u32)) { u32::MAX } else { 0 }), v954);
																		v965 = v962;
																		break 'b151;
																	} else {
																		v965 = v954;
																		break 'b151;
																	}
																}
																'b171: {
																	v966 = v965;
																	v967 = and_r(v938, v966);
																	v968 = bic_r(v938, v967);
																	v969 = bic_r(v968, v284);
																	v970 = any(&v969);
																	if v970 {
																		v975 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v942), splat(3u32 as u32))));
																		{ let i = words2(v975); stj_u32(v969, v932, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v980 = cne_r(v932, splat(268435455u32 as u32));
																		v981 = and_r(v969, v980);
																		v982 = any(&v981);
																		if v982 {
																			v990 = (words2(v942)[first(&v981)] as u32);
																			v991 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v981, v171, v990);
																			v993 = bsl_r(v981, add_r(v932, splat(v991 as u32)), v932);
																			v994 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v981, v171, v990);
																			v997 = bsl_w(v981, add64(v933, splat64(((v994 as u64)) as u64)), v933);
																			(v985, v986) = (v993, v997);
																			break 'b171;
																		} else {
																			(v985, v986) = (v932, v933);
																			break 'b171;
																		}
																	} else {
																		(v985, v986) = (v932, v933);
																		break 'b171;
																	}
																}
																v987 = bic_r(v938, v284);
																v988 = any(&v987);
																if v988 {
																	v1001 = bsl_r(v987, add_r(v931, splat(1u32 as u32)), v931);
																	(v930, v931, v932, v933) = (v987, v1001, v985, v986);
																	continue 'l88;
																} else {
																	(v927, v928) = (v924, v986);
																	break 'b89;
																}
															} else {
																(v927, v928) = (v924, v933);
																break 'b89;
															}
														} else {
															(v927, v928) = (v924, v933);
															break 'b89;
														}
													}
												} else {
													(v927, v928) = (v854, v855);
													break 'b89;
												}
											}
											if v286 {
												v1004 = v853.wrapping_add(1u32);
												if v286 {
													if ((v1004 < 8u32)) {
														(v853, v854, v855) = (v1004, v927, v928);
														continue 'l52;
													} else {
														v857 = v928;
														break 'b53;
													}
												} else {
													v857 = v928;
													break 'b53;
												}
											} else {
												v857 = v928;
												break 'b53;
											}
										}
									}
								} else {
									v857 = splat64(0u64 as u64);
									break 'b53;
								}
							}
							if v286 {
								(v1014, v1015, v1016, v1017, v1018) = (v285, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v214 as u32));
								'l65: loop {
									'b84: {
										v1019 = any(&v1014);
										if v1019 {
											v1024 = clt_r(v1015, splat(v176 as u32));
											v1025 = and_r(v1014, v1024);
											v1026 = any(&v1025);
											if v1026 {
												'b104: {
													v1029 = (words2(v1015)[first(&v1025)] as u32);
													v1030 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1025, v156, v165, v168, v1029, v172, v174);
													v1031 = (v1030 == 4294967295u32);
													if v1031 {
														v1039 = splat(if v1031 { u32::MAX } else { 0 });
														break 'b104;
													} else {
														v1035 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1025, v156, v165, v168, v1029, v172);
														v1037 = bsl_r(v1025, ceq_r(v1035, R([vdupq_n_u32(0); 2])), splat(if v1031 { u32::MAX } else { 0 }));
														v1039 = v1037;
														break 'b104;
													}
												}
												'b129: {
													v1040 = v1039;
													v1041 = and_r(v1025, v1040);
													v1042 = bic_r(v1025, v1041);
													v1043 = bic_r(v1042, v284);
													v1044 = any(&v1043);
													if v1044 {
														v1047 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v1048 = bsl_r(v1043, splat(v1047 as u32), v1016);
														v1053 = bsl_r(v1043, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1048, v1015), splat(3u32 as u32)))), v1017);
														v1055 = add64(splat64(v168 as u64), cat_w(v1053, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1053); stj_u32(v1043, orr_r(splat(1610612736u32 as u32), v1018), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1059 = bsl_r(v1043, add_r(v1018, splat(1u32 as u32)), v1018);
														(v1062, v1063, v1064) = (v1048, v1053, v1059);
														break 'b129;
													} else {
														(v1062, v1063, v1064) = (v1016, v1017, v1018);
														break 'b129;
													}
												}
												v1065 = bic_r(v1025, v284);
												v1066 = any(&v1065);
												if v1066 {
													v1069 = bsl_r(v1065, add_r(v1015, splat(1u32 as u32)), v1015);
													(v1014, v1015, v1016, v1017, v1018) = (v1065, v1069, v1062, v1063, v1064);
													continue 'l65;
												} else {
													v1021 = v1064;
													break 'b84;
												}
											} else {
												v1021 = v1018;
												break 'b84;
											}
										} else {
											v1021 = v1018;
											break 'b84;
										}
									}
									if v286 {
										'b119: {
											(((v265.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v1021)[last(&v285)] as u32));
											if v286 {
												(v1076, v1077, v1078, v1079, v1080) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v857);
												'l118: loop {
													(v1086, v1087, v1088) = (v285, splat(0u32 as u32), splat(0u32 as u32));
													'l130: loop {
														'b147: {
															v1089 = any(&v1086);
															if v1089 {
																v1100 = clt_r(v1087, splat(v176 as u32));
																v1101 = and_r(v1086, v1100);
																v1102 = any(&v1101);
																if v1102 {
																	'b162: {
																		v1105 = (words2(v1087)[first(&v1101)] as u32);
																		v1106 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1101, v156, v165, v168, v1105, v172, v174);
																		v1107 = (v1106 == v1076);
																		if v1107 {
																			v1110 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1101, v156, v165, v168, v1105, v172);
																			v1112 = bsl_r(v1101, ceq_r(v1110, R([vdupq_n_u32(0); 2])), splat(if v1107 { u32::MAX } else { 0 }));
																			v1115 = v1112;
																			break 'b162;
																		} else {
																			v1115 = splat(if v1107 { u32::MAX } else { 0 });
																			break 'b162;
																		}
																	}
																	v1116 = v1115;
																	v1117 = and_r(v1101, v1116);
																	v1119 = bsl_r(v1117, add_r(v1088, splat(1u32 as u32)), v1088);
																	v1120 = bic_r(v1101, v284);
																	v1121 = any(&v1120);
																	if v1121 {
																		v1124 = bsl_r(v1120, add_r(v1087, splat(1u32 as u32)), v1087);
																		(v1086, v1087, v1088) = (v1120, v1124, v1119);
																		continue 'l130;
																	} else {
																		v1091 = v1119;
																		break 'b147;
																	}
																} else {
																	v1091 = v1088;
																	break 'b147;
																}
															} else {
																v1091 = v1088;
																break 'b147;
															}
														}
														'b164: {
															v1093 = ceq_r(v1091, splat(0u32 as u32));
															v1094 = and_r(v285, v1093);
															v1095 = bic_r(v285, v1094);
															v1096 = bic_r(v1095, v284);
															v1097 = any(&v1096);
															if v1097 {
																v1131 = (((v101.wrapping_add((((5u32.wrapping_add(v1076) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																v1132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, v87, v1131);
																v1133 = (words2(v1091)[first(&v1096)] as u32);
																v1134 = iaef0e73fc654889b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, splat64(v1132 as u64), v1133);
																v1136 = ceq_r(v1134, splat(4294967295u32 as u32));
																v1137 = and_r(v1096, v1136);
																v1138 = bic_r(v1096, v1136);
																v1140 = bsl_r(v1138, v1134, bsl_r(v1137, splat(268435455u32 as u32), v1077));
																(v1148, v1149, v1150, v1151, v1152, v1153) = (v1096, splat(0u32 as u32), v1078, v1079, v1140, v1080);
																'l163: loop {
																	v1154 = any(&v1148);
																	if v1154 {
																		v1157 = clt_r(v1149, splat(v176 as u32));
																		v1158 = and_r(v1148, v1157);
																		v1159 = any(&v1158);
																		if v1159 {
																			'b204: {
																				v1162 = (words2(v1149)[first(&v1158)] as u32);
																				v1163 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1158, v156, v165, v168, v1162, v172, v174);
																				v1164 = (v1163 != v1076);
																				if v1164 {
																					v1171 = splat(if v1164 { u32::MAX } else { 0 });
																					break 'b204;
																				} else {
																					v1168 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1158, v156, v165, v168, v1162, v172);
																					v1169 = bsl_r(v1158, v1168, splat(if v1164 { u32::MAX } else { 0 }));
																					v1171 = v1169;
																					break 'b204;
																				}
																			}
																			'b215: {
																				v1172 = v1171;
																				v1173 = and_r(v1158, v1172);
																				v1174 = bic_r(v1158, v1173);
																				v1175 = bic_r(v1174, v284);
																				v1176 = any(&v1175);
																				if v1176 {
																					v1179 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1180 = bsl_r(v1175, splat(v1179 as u32), v1150);
																					v1185 = bsl_r(v1175, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1180, v1149), splat(3u32 as u32)))), v1151);
																					v1187 = add64(splat64(v168 as u64), cat_w(v1185, R([vdupq_n_u32(0); 2])));
																					{ let i = words2(v1185); stj_u32(v1175, orr_r(splat(1610612736u32 as u32), v1152), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v1191 = cne_r(v1152, splat(268435455u32 as u32));
																					v1192 = and_r(v1175, v1191);
																					v1194 = bsl_r(v1192, add_r(v1152, splat(1u32 as u32)), v1152);
																					v1196 = bsl_w(v1192, add64(v1153, splat64(1u64 as u64)), v1153);
																					(v1199, v1200, v1201, v1202) = (v1180, v1185, v1194, v1196);
																					break 'b215;
																				} else {
																					(v1199, v1200, v1201, v1202) = (v1150, v1151, v1152, v1153);
																					break 'b215;
																				}
																			}
																			v1203 = bic_r(v1158, v284);
																			v1204 = any(&v1203);
																			if v1204 {
																				v1207 = bsl_r(v1203, add_r(v1149, splat(1u32 as u32)), v1149);
																				(v1148, v1149, v1150, v1151, v1152, v1153) = (v1203, v1207, v1199, v1200, v1201, v1202);
																				continue 'l163;
																			} else {
																				(v1143, v1144, v1145, v1146) = (v1140, v1199, v1200, v1202);
																				break 'b164;
																			}
																		} else {
																			(v1143, v1144, v1145, v1146) = (v1140, v1150, v1151, v1153);
																			break 'b164;
																		}
																	} else {
																		(v1143, v1144, v1145, v1146) = (v1140, v1150, v1151, v1153);
																		break 'b164;
																	}
																}
															} else {
																(v1143, v1144, v1145, v1146) = (v1077, v1078, v1079, v1080);
																break 'b164;
															}
														}
														if v286 {
															v1210 = v1076.wrapping_add(1u32);
															if v286 {
																if ((v1210 < 8u32)) {
																	(v1076, v1077, v1078, v1079, v1080) = (v1210, v1143, v1144, v1145, v1146);
																	continue 'l118;
																} else {
																	v1082 = v1146;
																	break 'b119;
																}
															} else {
																v1082 = v1146;
																break 'b119;
															}
														} else {
															v1082 = v1146;
															break 'b119;
														}
													}
												}
											} else {
												v1082 = v857;
												break 'b119;
											}
										}
										if v286 {
											v1218 = v265.wrapping_add(344u64);
											v1219 = (((v1218 as u64)) as *const u64).read_unaligned();
											(((v1218 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1219 as u64), v1082))[last(&v285)] as u64));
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
	}
}

