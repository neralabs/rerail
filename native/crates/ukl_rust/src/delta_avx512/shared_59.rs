//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `named_blocks_named_blocks_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad0c889d2d12b9e9(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v6: R<1>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<1>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: u32;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v122: R<1>;
	let mut v150: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v148: u32;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v285: u64;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v175: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: u64;
	let mut v213: bool;
	let mut v215: u32;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: u64;
	let mut v287: u64;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v247: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: R<2>;
	let mut v264: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v249: u32;
	let mut v277: u32;
	v6 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(8704);
	v56 = (fp as u64).wrapping_add(45056);
	i9698089b3dd3cd53(cx, fp.wrapping_add(28160), v6, v55.wrapping_sub(v56));
	v59 = fla((fp as u64).wrapping_add(8704), 176);
	v60 = (l64(v59)[first(&v6) & 15] as u64);
	core::ptr::copy((v60 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v62 = iaa5f307f01ec3341(cx, fp.wrapping_add(28160), v6, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = id1ba8af78dbc54b1(cx, fp.wrapping_add(28160), v6, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v53) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = a29.wrapping_sub(v66);
			v84 = ceq_r(a30, splat(0u32 as u32));
			v85 = and_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v88 = a27.wrapping_add(0u64);
					v93 = (((v80.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = (v82 >= v93);
					if v94 {
						v108 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v105 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v106 = (v105 != 0u32);
							if v106 {
								v121 = splat(if v106 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v117 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v119 = bsl_r(v85, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
								v121 = v119;
								break 'b13;
							}
						}
						v122 = bsl_r(v85, v121, splat(if v94 { u32::MAX } else { 0 }));
						v108 = v122;
						break 'b8;
					}
				}
				v109 = v108;
				v110 = bic_r(v85, v109);
				v112 = (words1(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 15] as u32);
				(((v88 as u64)) as *mut u32).write_unaligned(v112);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v99 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v100 = (v99 != 0u32);
		if v100 {
			return ;
		} else {
			'b16: {
				v125 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v73 as u64) as *const u8, (v125 as u64) as *mut u8, 40);
				v128 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = i69bb0c54529c180e(cx, fp.wrapping_add(28160), v6, v55, v128);
				v131 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v132 = i69bb0c54529c180e(cx, fp.wrapping_add(28160), v6, v55, v131);
				v133 = (((v125 as u64)) as *const u64).read_unaligned();
				v134 = (v133 as u32);
				v135 = (fp as u64).wrapping_add(28160);
				core::ptr::copy((v55 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
				if ((v134 == 4294967295u32)) {
					v150 = 0u32;
					break 'b16;
				} else {
					v140 = (fp as u64).wrapping_add(34048);
					v141 = (fp as u64).wrapping_add(46080);
					ia4a1aba8766a849a(cx, fp.wrapping_add(37376), v6, v135, v134, v140.wrapping_sub(v141));
					v144 = fla((fp as u64).wrapping_add(34048), 80);
					v145 = (l64(v144)[first(&v6) & 15] as u64);
					core::ptr::copy((v145 as u64) as *const u8, (v140 as u64) as *mut u8, 80);
					v148 = (((v140.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v150 = v148;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v150)) {
					(v153, v154, v155) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l19: loop {
						'b23: {
							v156 = add_r(splat(v153 as u32), a30);
							v157 = fla((fp as u64).wrapping_add(24320), 4);
							v285 = (fp as u64).wrapping_add(24320);
							zrow((fp as u64).wrapping_add(24320), &v6, 12);
							{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v6, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v160 = fla((fp as u64).wrapping_add(24448), 4);
							{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24448)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v6, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24448)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v162 = fla((fp as u64).wrapping_add(24576), 4);
							{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v6, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v164 = clt_r(v156, splat(v150 as u32));
							v165 = v164;
							v166 = and_r(v6, v165);
							v167 = any(&v166);
							if v167 {
								v179 = i9e49908103704b56(cx, fp.wrapping_add(28160), v166, v55, v134, v156);
								v180 = bsl_r(v166, v179, v164);
								v183 = v180;
								break 'b23;
							} else {
								v183 = v164;
								break 'b23;
							}
						}
						'b26: {
							v184 = v183;
							v185 = and_r(v6, v184);
							v186 = any(&v185);
							if v186 {
								v188 = i3e67ac6745a96cb0(cx, fp.wrapping_add(28160), v185, splat64(v55 as u64), splat64(v125 as u64), v156, v285);
								v189 = bsl_r(v185, v188, splat(0u32 as u32));
								v192 = v189;
								break 'b26;
							} else {
								v192 = splat(0u32 as u32);
								break 'b26;
							}
						}
						'b30: {
							v193 = and_r(v192, splat(1u32 as u32));
							v196 = add_r(v193, and_r(R([{ let r = 0usize; vshlq_u32(v192.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)));
							v199 = add_r(v196, and_r(R([{ let r = 0usize; vshlq_u32(v192.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)));
							v202 = and_r(v183, cne_r(and_r(v192, splat(3u32 as u32)), splat(3u32 as u32)));
							v203 = (fp as u64).wrapping_add(25856);
							v204 = (fp as u64).wrapping_add(31232);
							i2b706c2eb3b712eb(cx, fp.wrapping_add(28160), v6, v199, a30, a31, a27, v203.wrapping_sub(v204));
							v207 = v202;
							v208 = bic_r(v6, v207);
							v209 = bsl_r(v208, splat(0u32 as u32), splat(1u32 as u32));
							v210 = (fp as u64).wrapping_add(26368);
							i2b706c2eb3b712eb(cx, fp.wrapping_add(28160), v6, v209, a30, a31, a27, v210.wrapping_sub(v204));
							v213 = any(&v6);
							if v213 {
								(v215, v216) = (0u32, splat(0u32 as u32));
								'l29: loop {
									'b35: {
										v220 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v192.0[r], vdupq_n_s32(-(((v215 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
										v221 = and_r(v6, v220);
										v222 = any(&v221);
										if v222 {
											v229 = fla((fp as u64).wrapping_add(25856), 8);
											v230 = ld_u32(((fp as u64).wrapping_add(25856)) as *const u8, iota(0), 8);
											v231 = add_r(v154, v230);
											v233 = bsl_r(v221, add_r(v216, splat(1u32 as u32)), v216);
											v234 = add_r(v231, v216);
											v236 = ((v215 as u64)).wrapping_mul(4u64);
											v287 = v236.wrapping_shl(5u64 as u32);
											v238 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v287 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
											v239 = cat_w(v238, R([vdupq_n_u32(0); 1]));
											v241 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v234));
											{ let i = words1(v241); stj_u64(v221, v239, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v247 = v233;
											break 'b35;
										} else {
											v247 = v216;
											break 'b35;
										}
									}
									if v213 {
										v249 = v215.wrapping_add(1u32);
										if v213 {
											if ((v249 < 3u32)) {
												(v215, v216) = (v249, v247);
												continue 'l29;
											} else {
												break 'b30;
											}
										} else {
											break 'b30;
										}
									} else {
										break 'b30;
									}
								}
							} else {
								break 'b30;
							}
						}
						'b36: {
							v224 = and_r(v6, v207);
							v225 = any(&v224);
							if v225 {
								v257 = fla((fp as u64).wrapping_add(26368), 8);
								v258 = ld_u32(((fp as u64).wrapping_add(26368)) as *const u8, iota(0), 8);
								v259 = add_r(v155, v258);
								v260 = (fp as u64).wrapping_add(21012);
								v261 = (((v260 as u64)) as *const u32).read_unaligned();
								v262 = ib1c45eee33ebe147(cx, fp.wrapping_add(28160), v224, v55, v134, v156, v261);
								v264 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v259));
								{ let i = words1(v264); stj_u64(v224, v262, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b36;
							} else {
								break 'b36;
							}
						}
						v270 = fla((fp as u64).wrapping_add(25860), 8);
						v271 = ld_u32(((fp as u64).wrapping_add(25860)) as *const u8, iota(0), 8);
						v272 = add_r(v154, v271);
						v273 = fla((fp as u64).wrapping_add(26372), 8);
						v274 = ld_u32(((fp as u64).wrapping_add(26372)) as *const u8, iota(0), 8);
						v275 = add_r(v155, v274);
						if v213 {
							v277 = v153.wrapping_add(a31);
							if v213 {
								if ((v277 < v150)) {
									(v153, v154, v155) = (v277, v272, v275);
									continue 'l19;
								} else {
									(v169, v170) = (v272, v275);
									break 'b20;
								}
							} else {
								(v169, v170) = (v272, v275);
								break 'b20;
							}
						} else {
							(v169, v170) = (v272, v275);
							break 'b20;
						}
					}
				} else {
					(v169, v170) = (splat(0u32 as u32), splat(0u32 as u32));
					break 'b20;
				}
			}
			v172 = (words1(v169)[first(&v6) & 15] as u32);
			v173 = iea48263045f55314(cx, fp.wrapping_add(28160), v6, v129, v172, a30, a31, a27);
			v174 = (words1(v170)[first(&v6) & 15] as u32);
			v175 = iea48263045f55314(cx, fp.wrapping_add(28160), v6, v132, v174, a30, a31, a27);
			return ;
		}
	}
}

/// `probe_built`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad27571ddcda1bca(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v17: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v34: R<2>;
	let mut v43: bool;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v45: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v46: R<2>;
	let mut v64: u64;
	let mut v65: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: u32;
	'b3: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v17 = 0u32;
		sta_u64(a4, v2, splat64(0u64 as u64));
		v20 = ceq_r(a3, splat(0u32 as u32));
		v21 = and_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v24 = if2130b3d62c94d5c(cx, fp.wrapping_add(13312), v21, a0, a1, a2, a3);
			(v27, v28) = (v21, v24);
			break 'b3;
		} else {
			(v27, v28) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b7: {
		v29 = bic_r(v2, v27);
		v30 = any(&v29);
		if v30 {
			(v36, v37, v38, v39, v40, v41, v42) = (v29, a1, 0u32, splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat64(0u64 as u64));
			'l6: loop {
				'b12: {
					v43 = any(&v36);
					if v43 {
						v48 = cne_r(v37, splat(4294967295u32 as u32));
						v51 = and_r(v48, splat(if ((v38 < 65u32)) { u32::MAX } else { 0 }));
						v52 = and_r(v36, v51);
						v53 = any(&v52);
						if v53 {
							'b15: {
								v56 = fla((fp as u64).wrapping_add(7424), 80);
								v57 = (l64(a0)[first(&v52) & 15] as u64);
								v59 = eq64(a0, splat64(v57 as u64));
								v60 = bic_r(v52, v59);
								v61 = any(&v60);
								if v61 {
									v64 = (fp as u64).wrapping_add(7424);
									v65 = (fp as u64).wrapping_add(22016);
									i23d9d4a003f669ea(cx, fp.wrapping_add(13312), v52, a0, v37, v64.wrapping_sub(v65));
									break 'b15;
								} else {
									v69 = (fp as u64).wrapping_add(7424);
									v70 = (fp as u64).wrapping_add(22016);
									i66d9b3ba0075fbd4(cx, fp.wrapping_add(13312), v52, v57, v37, v69.wrapping_sub(v70));
									break 'b15;
								}
							}
							'b18: {
								v75 = ld_u32(((fp as u64).wrapping_add(7424).wrapping_add(44u64)) as *const u8, iota(0), 80);
								v77 = ld_u32(((fp as u64).wrapping_add(7424).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v79 = ld_u32(((fp as u64).wrapping_add(7424).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v80 = bsl_r(v52, v75, v39);
								v81 = bsl_r(v52, v77, v40);
								v82 = bsl_r(v52, v79, v41);
								v84 = bsl_w(v52, add64(v42, splat64(1u64 as u64)), v42);
								v85 = i26f7c5294c3ba93b(cx, fp.wrapping_add(13312), v52, v56, a2, a3);
								v87 = ceq_r(v85, R([vdupq_n_u32(0); 1]));
								v88 = and_r(v52, v87);
								v89 = any(&v88);
								if v89 {
									v92 = cat_w(sub_r(v81, v80), R([vdupq_n_u32(0); 1]));
									v93 = lda_u64(a4, v88);
									sta_u64(a4, v88, add64(v93, v92));
									break 'b18;
								} else {
									break 'b18;
								}
							}
							v98 = bic_r(v52, v27);
							v99 = any(&v98);
							if v99 {
								v101 = v38.wrapping_add(1u32);
								(v36, v37, v38, v39, v40, v41, v42) = (v98, v82, v101, v80, v81, v82, v84);
								continue 'l6;
							} else {
								v45 = v84;
								break 'b12;
							}
						} else {
							v45 = v42;
							break 'b12;
						}
					} else {
						v45 = v42;
						break 'b12;
					}
				}
				v46 = bsl_w(v29, v45, v28);
				v34 = v46;
				break 'b7;
			}
		} else {
			v34 = v28;
			break 'b7;
		}
	}
	return v34;
}

/// `house_adds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad70366d9fdda3c0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v19: bool;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v49: R<1>;
	let mut v97: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v61: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v67: i64;
	let mut v70: R<1>;
	let mut v73: R<2>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v92: u32;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v104: u64;
	let mut v110: i32;
	let mut v111: bool;
	let mut v112: bool;
	let mut v84: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v179: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: u64;
	let mut v191: u64;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v142: i64;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v149: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v168: u32;
	let mut v213: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v160: u32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: u32;
	let mut v235: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v246: R<2>;
	let mut v247: u32;
	let mut v248: R<1>;
	let mut v251: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v270: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v262: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 1]);
	v19 = false;
	(v23, v24, v25, v26) = (v4, 0u32, v12, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v27 = any(&v23);
			if v27 {
				v35 = clt_r(splat(v24 as u32), a5);
				v36 = and_r(v23, v35);
				v37 = any(&v36);
				if v37 {
					'b12: {
						if v37 {
							(v42, v43, v44) = (v36, splat(if true { u32::MAX } else { 0 }), 0u32);
							'l11: loop {
								'b23: {
									v45 = v43;
									v46 = and_r(v42, v45);
									v47 = any(&v46);
									if v47 {
										v61 = 320u32.wrapping_add(40u32.wrapping_mul(v24));
										v62 = 8u32.wrapping_mul(v44);
										v66 = (((a1.wrapping_add(((v61.wrapping_add(v62) as u64))) as u64)) as *const u64).read_unaligned();
										v67 = (v66 as i64);
										v70 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v62 as u32));
										v73 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v46, v70), 1);
										v76 = bsl_r(v46, eq64(splat64(v67 as u64), v73), v43);
										v79 = v76;
										break 'b23;
									} else {
										v79 = v43;
										break 'b23;
									}
								}
								v80 = bsl_r(v42, v79, v43);
								v81 = bic_r(v42, v25);
								v82 = any(&v81);
								if v82 {
									v84 = v44.wrapping_add(1u32);
									if v82 {
										if ((v84 < 4u32)) {
											(v42, v43, v44) = (v81, v80, v84);
											continue 'l11;
										} else {
											v49 = v80;
											break 'b12;
										}
									} else {
										v49 = v80;
										break 'b12;
									}
								} else {
									v49 = v80;
									break 'b12;
								}
							}
						} else {
							v49 = splat(if true { u32::MAX } else { 0 });
							break 'b12;
						}
					}
					v50 = bic_r(v36, v25);
					v51 = v49;
					v52 = and_r(v50, v51);
					v53 = bsl_r(v52, splat(if false { u32::MAX } else { 0 }), v26);
					v54 = orr_r(v25, v52);
					v55 = bic_r(v36, v54);
					v56 = any(&v55);
					if v56 {
						v92 = v24.wrapping_add(1u32);
						(v23, v24, v25, v26) = (v55, v92, v54, v53);
						continue 'l1;
					} else {
						(v29, v30) = (v54, v53);
						break 'b6;
					}
				} else {
					(v29, v30) = (v25, v26);
					break 'b6;
				}
			} else {
				(v29, v30) = (v25, v26);
				break 'b6;
			}
		}
		'b15: {
			v31 = bic_r(v4, v29);
			v32 = any(&v31);
			if v32 {
				'b22: {
					if v32 {
						if ((0u32 < a3)) {
							(v99, v100, v101, v102) = (v31, 0u32, v29, v30);
							'l24: loop {
								'b36: {
									v104 = (((base_on(&v99, (a2.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
									v110 = (((base_on(&v99, (a2.wrapping_add(((v104.wrapping_add(4u64.wrapping_mul(((v100 as u64)))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
									v111 = (v110 > (0i64 as i32));
									v112 = any(&v99);
									if v112 {
										(v124, v125, v126) = (v99, splat(if v111 { u32::MAX } else { 0 }), 0u32);
										'l35: loop {
											'b46: {
												v127 = v125;
												v128 = and_r(v124, v127);
												v129 = any(&v128);
												if v129 {
													v142 = i268fd943359c15b0(cx, fp.wrapping_add(32768), v128, a2, v100, v126);
													v144 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v145 = 8u32.wrapping_mul(v126);
													v146 = add_r(v144, splat(v145 as u32));
													v149 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v128, v146), 1);
													v152 = bsl_r(v128, eq64(splat64(v142 as u64), v149), v125);
													v155 = v152;
													break 'b46;
												} else {
													v155 = v125;
													break 'b46;
												}
											}
											v156 = bsl_r(v124, v155, v125);
											v157 = bic_r(v124, v101);
											v158 = any(&v157);
											if v158 {
												v160 = v126.wrapping_add(1u32);
												if v158 {
													if ((v160 < 4u32)) {
														(v124, v125, v126) = (v157, v156, v160);
														continue 'l35;
													} else {
														v131 = v156;
														break 'b36;
													}
												} else {
													v131 = v156;
													break 'b36;
												}
											} else {
												v131 = v156;
												break 'b36;
											}
										}
									} else {
										v131 = splat(if v111 { u32::MAX } else { 0 });
										break 'b36;
									}
								}
								v132 = bic_r(v99, v101);
								v133 = v131;
								v134 = and_r(v132, v133);
								v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v102);
								v136 = orr_r(v101, v134);
								v137 = bic_r(v99, v136);
								v138 = any(&v137);
								if v138 {
									v168 = v100.wrapping_add(1u32);
									if v138 {
										if ((v168 < a3)) {
											(v99, v100, v101, v102) = (v137, v168, v136, v135);
											continue 'l24;
										} else {
											(v114, v115) = (v136, v135);
											break 'b22;
										}
									} else {
										(v114, v115) = (v136, v135);
										break 'b22;
									}
								} else {
									(v114, v115) = (v136, v135);
									break 'b22;
								}
							}
						} else {
							(v114, v115) = (v29, v30);
							break 'b22;
						}
					} else {
						(v114, v115) = (v29, v30);
						break 'b22;
					}
				}
				v116 = bic_r(v31, v114);
				v117 = any(&v116);
				if v117 {
					if ((a4 == 4294967295u32)) {
						v179 = bsl_r(v116, splat(if true { u32::MAX } else { 0 }), v115);
						v97 = v179;
						break 'b15;
					} else {
						if v117 {
							v182 = fla((fp as u64).wrapping_add(6912), 384);
							v184 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
							v185 = add_r(v184, splat(0u32 as u32));
							v188 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v116, v185), 1);
							v189 = v188;
							v190 = (fp as u64).wrapping_add(39168);
							v191 = (fp as u64).wrapping_add(94720);
							i1350765690b361da(cx, fp.wrapping_add(76288), v116, a0, a4, v190.wrapping_sub(v191));
							v194 = fla((fp as u64).wrapping_add(39472), 384);
							stj_u32(v116, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(39472)).wrapping_add(j as u64 * 384)) as *mut u8);
							v196 = fla((fp as u64).wrapping_add(39448), 384);
							stj_u64(v116, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(39448)).wrapping_add(j as u64 * 384)) as *mut u8);
							v198 = fla((fp as u64).wrapping_add(39432), 384);
							stj_u64(v116, v189, |j| (((fp as u64).wrapping_add(39432)).wrapping_add(j as u64 * 384)) as *mut u8);
							v200 = fla((fp as u64).wrapping_add(39168), 384);
							v201 = fla((fp as u64).wrapping_add(64000), 4);
							v203 = fla((fp as u64).wrapping_add(19200), 4);
							cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(39168), &v116, 384);
							v206 = id8de6f534f9a2dfd(cx, fp.wrapping_add(32768), v116, v182);
							(v209, v210, v211, v212) = (v116, v206, v114, v115);
							'l45: loop {
								'b57: {
									v213 = any(&v209);
									if v213 {
										v221 = cne_r(v210, splat(4294967295u32 as u32));
										v222 = and_r(v209, v221);
										v223 = any(&v222);
										if v223 {
											'b65: {
												if v223 {
													(v228, v229, v230) = (v222, splat(if true { u32::MAX } else { 0 }), 1u32);
													'l64: loop {
														'b70: {
															v231 = v229;
															v232 = and_r(v228, v231);
															v233 = any(&v232);
															if v233 {
																v246 = ib1c45eee33ebe147(cx, fp.wrapping_add(32768), v232, a0, a4, v210, v230);
																v247 = 8u32.wrapping_mul(v230);
																v248 = add_r(v184, splat(v247 as u32));
																v251 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v232, v248), 1);
																v254 = bsl_r(v232, eq64(v246, v251), v229);
																v257 = v254;
																break 'b70;
															} else {
																v257 = v229;
																break 'b70;
															}
														}
														v258 = bsl_r(v228, v257, v229);
														v259 = bic_r(v228, v211);
														v260 = any(&v259);
														if v260 {
															v262 = v230.wrapping_add(1u32);
															if v260 {
																if ((v262 < 4u32)) {
																	(v228, v229, v230) = (v259, v258, v262);
																	continue 'l64;
																} else {
																	v235 = v258;
																	break 'b65;
																}
															} else {
																v235 = v258;
																break 'b65;
															}
														} else {
															v235 = v258;
															break 'b65;
														}
													}
												} else {
													v235 = splat(if true { u32::MAX } else { 0 });
													break 'b65;
												}
											}
											v236 = bic_r(v222, v211);
											v237 = v235;
											v238 = and_r(v236, v237);
											v239 = bsl_r(v238, splat(if false { u32::MAX } else { 0 }), v212);
											v240 = orr_r(v211, v238);
											v241 = bic_r(v222, v240);
											v242 = any(&v241);
											if v242 {
												v270 = id8de6f534f9a2dfd(cx, fp.wrapping_add(32768), v241, v182);
												(v209, v210, v211, v212) = (v241, v270, v240, v239);
												continue 'l45;
											} else {
												(v215, v216) = (v240, v239);
												break 'b57;
											}
										} else {
											(v215, v216) = (v211, v212);
											break 'b57;
										}
									} else {
										(v215, v216) = (v211, v212);
										break 'b57;
									}
								}
								v217 = bic_r(v116, v215);
								v218 = bsl_r(v217, splat(if true { u32::MAX } else { 0 }), v216);
								v97 = v218;
								break 'b15;
							}
						} else {
							v97 = v115;
							break 'b15;
						}
					}
				} else {
					v97 = v115;
					break 'b15;
				}
			} else {
				v97 = v30;
				break 'b15;
			}
		}
		return v97;
	}
}

/// `semi_change_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad9989702d12d3f9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v59: u32;
	'b3: {
		v5 = k;
		v13 = a2.wrapping_add(60u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v14.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v20 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = i69bb0c54529c180e(cx, fp.wrapping_add(8704), v5, a0, v20);
			v23 = (((v21.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v24 = 320u32.wrapping_add(v23);
			v26 = (((v21.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v28 = v24.wrapping_sub(v26).checked_div(4u32).unwrap_or(0);
			v31 = v28;
			break 'b3;
		} else {
			v31 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v31 > 0u32)) {
			v36 = v31;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v37 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v37.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v43 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v44 = i69bb0c54529c180e(cx, fp.wrapping_add(8704), v5, a0, v43);
			v46 = (((v44.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v47 = 320u32.wrapping_add(v46);
			v49 = (((v44.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v51 = v47.wrapping_sub(v49).checked_div(4u32).unwrap_or(0);
			v54 = v51;
			break 'b9;
		} else {
			v54 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v54 > v36)) {
			v59 = v54;
			break 'b12;
		} else {
			v59 = v36;
			break 'b12;
		}
	}
	return v59;
}

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iada6b00efe71f8ad(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v11: R<1>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: u32;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v122: u64;
	let mut v123: u64;
	let mut v180: u32;
	let mut v181: bool;
	let mut v130: u64;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v150: R<1>;
	let mut v152: u64;
	let mut v161: i64;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v193: u32;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v222: u32;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v256: R<1>;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: u64;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v259: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v265: bool;
	let mut v261: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v268: u32;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v278: bool;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v281: u32;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v515: bool;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v296: u64;
	let mut v300: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v307: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v311: i64;
	let mut v312: u64;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v319: u64;
	let mut v320: u64;
	let mut v324: u64;
	let mut v325: u64;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v362: R<1>;
	let mut v363: u32;
	let mut v364: R<1>;
	let mut v358: R<1>;
	let mut v330: u64;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v365: bool;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v499: u32;
	let mut v373: R<2>;
	let mut v375: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: u32;
	let mut v387: R<1>;
	let mut v397: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: u32;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v400: R<1>;
	let mut v401: u32;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v414: u32;
	let mut v415: bool;
	let mut v405: R<1>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v450: R<1>;
	let mut v426: R<2>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v433: u64;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v456: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v445: u32;
	let mut v496: u32;
	let mut v481: u32;
	let mut v467: R<2>;
	let mut v461: R<2>;
	let mut v462: u32;
	let mut v468: R<2>;
	let mut v475: u32;
	let mut v479: R<1>;
	let mut v463: i64;
	let mut v465: R<2>;
	let mut v487: u32;
	let mut v490: u32;
	'b3: {
		v11 = k;
		v51 = fla((fp as u64).wrapping_add(512), 80);
		v52 = (fp as u64).wrapping_add(512);
		v53 = (fp as u64).wrapping_add(17920);
		i66d9b3ba0075fbd4(cx, fp.wrapping_add(9216), v11, a0, a1, v52.wrapping_sub(v53));
		v57 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(0u64)) as *const u8, iota(0), 80);
		v59 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(24u64)) as *const u8, iota(0), 80);
		v61 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(32u64)) as *const u8, iota(0), 80);
		v63 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(40u64)) as *const u8, iota(0), 80);
		v65 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(44u64)) as *const u8, iota(0), 80);
		v67 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(48u64)) as *const u8, iota(0), 80);
		v69 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(52u64)) as *const u8, iota(0), 80);
		v71 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(56u64)) as *const u8, iota(0), 80);
		v73 = cne_r(ld_u8(((fp as u64).wrapping_add(512).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
		v74 = a0.wrapping_add(184u64);
		{ let f = at((fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v11) & 15] as *const u8, (v74 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v11)] as u32));
		(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned((words1(v69)[last(&v11)] as u32));
		v80 = a0.wrapping_add(328u64);
		(((v80 as u64)) as *mut u32).write_unaligned((words1(v65)[last(&v11)] as u32));
		v82 = a0.wrapping_add(332u64);
		(((v82 as u64)) as *mut u32).write_unaligned((words1(v67)[last(&v11)] as u32));
		v84 = a0.wrapping_add(320u64);
		(((v84 as u64)) as *mut u32).write_unaligned(2u32);
		v86 = ceq_r(v67, v65);
		v87 = v86;
		v88 = bic_r(v11, v87);
		v89 = a0.wrapping_add(304u64);
		v90 = (((base_on(&v88, (v89 as u64)) as u64)) as *const u32).read_unaligned();
		v91 = (v90 == 0u32);
		if v91 {
			v94 = (((base_on(&v88, (a0.wrapping_add(360u64) as u64)) as u64)) as *const u32).read_unaligned();
			v96 = bsl_r(v88, splat(if ((v94 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
			v99 = v96;
			break 'b3;
		} else {
			v99 = splat(if v91 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v101 = orr_r(v86, v99);
	v102 = and_r(v11, v101);
	v103 = bic_r(v11, v102);
	v104 = any(&v103);
	if v104 {
		'b10: {
			v106 = v73;
			v107 = and_r(v103, v106);
			v108 = any(&v107);
			if v108 {
				v111 = (((v89 as u64)) as *const u32).read_unaligned();
				if ((v111 == 0u32)) {
					v119 = orr_r(v102, v107);
					v115 = v119;
					break 'b10;
				} else {
					if v108 {
						'b19: {
							v122 = a0.wrapping_add(280u64);
							v123 = (((v122 as u64)) as *const u64).read_unaligned();
							if ((((((v123.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v130 = (((v122 as u64)) as *const u64).read_unaligned();
								v138 = lda_u64(add64(v57, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v130.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v107);
								v141 = v138;
								break 'b19;
							} else {
								v141 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v143 = eq64(v141, splat64(0u64 as u64));
						v144 = and_r(v107, v143);
						v145 = orr_r(v102, v144);
						v146 = bic_r(v107, v145);
						v147 = any(&v146);
						if v147 {
							v150 = lda_u32(add64(v57, splat64(632u64 as u64)), v146);
							(((v84 as u64)) as *mut u32).write_unaligned(3u32);
							v152 = a0.wrapping_add(352u64);
							(((v152 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v141, mul64(splat64(4u64 as u64), add64(cat_w(v150, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v146)] as u64));
							v161 = ibccc90ca85e88690(cx, fp.wrapping_add(9216), v146, a0, 0u32);
							v172 = lda_u32_o(add64(v57, add64(v141, mul64(splat64(4u64 as u64), cat_w(and_r(splat(((((((v161 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v150), R([vdupq_n_u32(0); 1]))))), v146);
							(((v80 as u64)) as *mut u32).write_unaligned((words1(v172)[last(&v146)] as u32));
							v175 = lda_u32(add64(v57, splat64(332u64 as u64)), v146);
							(((v82 as u64)) as *mut u32).write_unaligned((words1(v175)[last(&v146)] as u32));
							v177 = orr_r(v145, v146);
							v115 = v177;
							break 'b10;
						} else {
							v115 = v145;
							break 'b10;
						}
					} else {
						v115 = v102;
						break 'b10;
					}
				}
			} else {
				v115 = v102;
				break 'b10;
			}
		}
		v116 = bic_r(v103, v115);
		v117 = any(&v116);
		if v117 {
			'b20: {
				v180 = (((v89 as u64)) as *const u32).read_unaligned();
				v181 = (v180 != 0u32);
				if v181 {
					v184 = ia173afab937641a2(cx, fp.wrapping_add(9216), v116, a0, a1);
					v185 = ceq_r(v184, R([vdupq_n_u32(0); 1]));
					v188 = v185;
					break 'b20;
				} else {
					v188 = splat(if v181 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v189 = v188;
				v190 = and_r(v116, v189);
				v191 = any(&v190);
				if v191 {
					v193 = (((v80 as u64)) as *const u32).read_unaligned();
					(((v82 as u64)) as *mut u32).write_unaligned(v193);
					v195 = orr_r(v115, v190);
					v198 = v195;
					break 'b25;
				} else {
					v198 = v115;
					break 'b25;
				}
			}
			v199 = bic_r(v116, v198);
			v200 = any(&v199);
			if v200 {
				v202 = i814d328c651b6159(cx, fp.wrapping_add(9216), v199, splat64(a0 as u64), v51);
				v203 = v202;
				v204 = and_r(v199, v203);
				v205 = orr_r(v198, v204);
				v206 = bic_r(v199, v205);
				v207 = any(&v206);
				if v207 {
					v210 = (((v89 as u64)) as *const u32).read_unaligned();
					if ((v210 == 0u32)) {
						return ;
					} else {
						if v207 {
							(v218, v219) = (v206, splat(0u32 as u32));
							'l34: loop {
								'b39: {
									v220 = any(&v218);
									if v220 {
										'b40: {
											v222 = (((v89 as u64)) as *const u32).read_unaligned();
											v223 = clt_r(v219, splat(v222 as u32));
											v225 = and_r(v223, clt_r(v219, v71));
											v226 = v225;
											v227 = and_r(v218, v226);
											v228 = any(&v227);
											if v228 {
												v233 = lda_u8(add64(v59, cat_w(v219, R([vdupq_n_u32(0); 1]))), v227);
												v234 = v233;
												v236 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v243 = bsl_r(v227, ceq_r(v234, and_r((lo::<1, 2>(shrv64(splat64(v236 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v219), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v225);
												v246 = v243;
												break 'b40;
											} else {
												v246 = v225;
												break 'b40;
											}
										}
										v247 = v246;
										v248 = and_r(v218, v247);
										v249 = any(&v248);
										if v249 {
											v252 = bsl_r(v248, add_r(v219, splat(1u32 as u32)), v219);
											v253 = bic_r(v248, v205);
											(v218, v219) = (v253, v252);
											continue 'l34;
										} else {
											(v256, v257, v258) = (v206, 0u32, v205);
											break 'b39;
										}
									} else {
										(v256, v257, v258) = (v206, 0u32, v205);
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v259 = any(&v256);
										if v259 {
											'b48: {
												v265 = (v257 < 2u32);
												if v265 {
													v268 = (((v89 as u64)) as *const u32).read_unaligned();
													v270 = bsl_r(v256, clt_r(v219, splat(v268 as u32)), splat(if v265 { u32::MAX } else { 0 }));
													v273 = v270;
													break 'b48;
												} else {
													v273 = splat(if v265 { u32::MAX } else { 0 });
													break 'b48;
												}
											}
											v274 = v273;
											v275 = and_r(v256, v274);
											v276 = any(&v275);
											if v276 {
												'b58: {
													v278 = (v257 == 1u32);
													if v278 {
														v281 = (((v89 as u64)) as *const u32).read_unaligned();
														v283 = bsl_r(v275, splat(if ((v281 == 1u32)) { u32::MAX } else { 0 }), splat(if v278 { u32::MAX } else { 0 }));
														v286 = v283;
														break 'b58;
													} else {
														v286 = splat(if v278 { u32::MAX } else { 0 });
														break 'b58;
													}
												}
												'b68: {
													v288 = and_r(v286, ne64(v61, splat64(0u64 as u64)));
													v291 = and_r(v288, cne_r(v63, splat(2u32 as u32)));
													v292 = and_r(v275, v291);
													v293 = any(&v292);
													if v293 {
														v296 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v300 = iac434ff3c88a1dfd(cx, fp.wrapping_add(9216), v292, v61, splat(((((v296.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
														v302 = ne64(v300, splat64(0u64 as u64));
														v303 = and_r(v292, v302);
														v304 = any(&v303);
														if v304 {
															'b73: {
																v311 = ibccc90ca85e88690(cx, fp.wrapping_add(9216), v303, a0, 0u32);
																v312 = (l64(v300)[first(&v303) & 15] as u64);
																v314 = eq64(v300, splat64(v312 as u64));
																v315 = bic_r(v303, v314);
																v316 = any(&v315);
																if v316 {
																	v319 = (fp as u64).wrapping_add(6400);
																	v320 = (fp as u64).wrapping_add(10752);
																	ie68bb34e1c300712(cx, fp.wrapping_add(9216), v303, v300, splat64(v311 as u64), v319.wrapping_sub(v320));
																	break 'b73;
																} else {
																	v324 = (fp as u64).wrapping_add(6400);
																	v325 = (fp as u64).wrapping_add(10752);
																	if5ed9df8aede5a75(cx, fp.wrapping_add(9216), v303, v312, v311, v324.wrapping_sub(v325));
																	break 'b73;
																}
															}
															(((v84 as u64)) as *mut u32).write_unaligned(5u32);
															v330 = a0.wrapping_add(340u64);
															v332 = add64(v300, splat64(136u64 as u64));
															v334 = sub64(v332, v61);
															(((v330 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v334); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }))))[last(&v303)] as u32));
															v338 = fla((fp as u64).wrapping_add(6400), 8);
															v339 = ld_u32(((fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															(((v80 as u64)) as *mut u32).write_unaligned((words1(v339)[last(&v303)] as u32));
															v341 = fla((fp as u64).wrapping_add(6404), 8);
															v342 = ld_u32(((fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															(((v82 as u64)) as *mut u32).write_unaligned((words1(v342)[last(&v303)] as u32));
															v344 = orr_r(v258, v303);
															v307 = v344;
															break 'b68;
														} else {
															v307 = v258;
															break 'b68;
														}
													} else {
														v307 = v258;
														break 'b68;
													}
												}
												'b75: {
													v308 = bic_r(v275, v307);
													v309 = any(&v308);
													if v309 {
														v346 = fla((fp as u64).wrapping_add(9216), 80);
														cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(512), &v308, 80);
														v348 = fla((fp as u64).wrapping_add(9280), 80);
														v349 = cne_r(ld_u8(((fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v350 = v349;
														v351 = bic_r(v308, v350);
														v352 = ld_u64(((fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v354 = lda_u32(add64(v352, splat64(36u64 as u64)), v351);
														v355 = bsl_r(v351, v354, splat(0u32 as u32));
														(v362, v363, v364) = (v308, 0u32, v307);
														'l74: loop {
															v365 = any(&v362);
															if v365 {
																v368 = clt_r(splat(v363 as u32), v355);
																v369 = and_r(v362, v368);
																v370 = any(&v369);
																if v370 {
																	'b84: {
																		v373 = ib52a70e6908baee3(cx, fp.wrapping_add(9216), v369, v51, v363);
																		v375 = lda_u32(add64(v373, splat64(0u64 as u64)), v369);
																		v377 = lda_u32(add64(v373, splat64(4u64 as u64)), v369);
																		v378 = (v257 == 0u32);
																		if v378 {
																			v381 = ceq_r(v377, splat(2u32 as u32));
																			v382 = v381;
																			v383 = and_r(v369, v382);
																			v384 = (((base_on(&v383, (v89 as u64)) as u64)) as *const u32).read_unaligned();
																			v387 = and_r(and_r(v381, cge_r(v375, splat(v384 as u32))), splat(1));
																			v397 = v387;
																			break 'b84;
																		} else {
																			v389 = ceq_r(v377, splat(0u32 as u32));
																			v390 = v389;
																			v391 = and_r(v369, v390);
																			v392 = (((base_on(&v391, (v89 as u64)) as u64)) as *const u32).read_unaligned();
																			v395 = and_r(and_r(v389, ceq_r(v375, splat(v392 as u32))), splat(1));
																			v397 = v395;
																			break 'b84;
																		}
																	}
																	v398 = cne_r(v397, R([vdupq_n_u32(0); 1]));
																	(v400, v401, v402) = (v369, 0u32, v398);
																	'l85: loop {
																		'b90: {
																			v403 = any(&v400);
																			if v403 {
																				'b91: {
																					v414 = (((v89 as u64)) as *const u32).read_unaligned();
																					v415 = (v401 < v414);
																					if v415 {
																						v418 = bsl_r(v400, v402, splat(if v415 { u32::MAX } else { 0 }));
																						v421 = v418;
																						break 'b91;
																					} else {
																						v421 = splat(if v415 { u32::MAX } else { 0 });
																						break 'b91;
																					}
																				}
																				v422 = v421;
																				v423 = and_r(v400, v422);
																				v424 = any(&v423);
																				if v424 {
																					v426 = add64(v373, splat64(8u64 as u64));
																					v430 = lda_u16(add64(v426, splat64(((2u32.wrapping_mul(v401) as u64)) as u64)), v423);
																					v431 = v430;
																					v433 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v440 = bsl_r(v423, ceq_r(v431, splat(((((v433.wrapping_shr(((4u32.wrapping_mul(v401) as u64)) as u32) as u32)) & 15u32)) as u32)), v402);
																					v441 = bic_r(v423, v364);
																					v442 = any(&v441);
																					if v442 {
																						v445 = v401.wrapping_add(1u32);
																						(v400, v401, v402) = (v441, v445, v440);
																						continue 'l85;
																					} else {
																						v405 = v440;
																						break 'b90;
																					}
																				} else {
																					v405 = v402;
																					break 'b90;
																				}
																			} else {
																				v405 = v402;
																				break 'b90;
																			}
																		}
																		'b98: {
																			v406 = bic_r(v369, v364);
																			v408 = ceq_r(v405, R([vdupq_n_u32(0); 1]));
																			v409 = and_r(v406, v408);
																			v410 = bic_r(v406, v409);
																			v411 = bic_r(v410, v364);
																			v412 = any(&v411);
																			if v412 {
																				if v378 {
																					(((v84 as u64)) as *mut u32).write_unaligned(4u32);
																					ia718af72ff78e6e5(cx, fp.wrapping_add(9216), v411, splat64(a0 as u64), v373);
																					v456 = orr_r(v364, v411);
																					v450 = v456;
																					break 'b98;
																				} else {
																					if v412 {
																						'b109: {
																							if v412 {
																								v481 = (((v89 as u64)) as *const u32).read_unaligned();
																								if ((0u32 < v481)) {
																									(v461, v462) = (splat64(2611923443488327891u64 as u64), 0u32);
																									'l110: loop {
																										v463 = ibccc90ca85e88690(cx, fp.wrapping_add(9216), v411, a0, v462);
																										v465 = ia56349ad4f0a53bd(cx, fp.wrapping_add(9216), v411, v57, 0u32, v461, splat64(((v463 as u64)) as u64));
																										if v412 {
																											v487 = v462.wrapping_add(1u32);
																											if v412 {
																												v490 = (((v89 as u64)) as *const u32).read_unaligned();
																												if ((v487 < v490)) {
																													(v461, v462) = (v465, v487);
																													continue 'l110;
																												} else {
																													v467 = v465;
																													break 'b109;
																												}
																											} else {
																												v467 = v465;
																												break 'b109;
																											}
																										} else {
																											v467 = v465;
																											break 'b109;
																										}
																									}
																								} else {
																									v467 = splat64(2611923443488327891u64 as u64);
																									break 'b109;
																								}
																							} else {
																								v467 = splat64(2611923443488327891u64 as u64);
																								break 'b109;
																							}
																						}
																						v468 = iaacae63481324932(cx, fp.wrapping_add(9216), v411, v57, 0u32, v363, v467);
																						(((v84 as u64)) as *mut u32).write_unaligned(1u32);
																						(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v363);
																						(((v80 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v468, (32u64 as u32) % 64))))[last(&v411)] as u32));
																						v475 = (((v80 as u64)) as *const u32).read_unaligned();
																						(((v82 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v475 as u32), (lo::<1, 2>(v468))))[last(&v411)] as u32));
																						v479 = orr_r(v364, v411);
																						v450 = v479;
																						break 'b98;
																					} else {
																						v450 = v364;
																						break 'b98;
																					}
																				}
																			} else {
																				v450 = v364;
																				break 'b98;
																			}
																		}
																		v451 = bic_r(v369, v450);
																		v452 = any(&v451);
																		if v452 {
																			v496 = v363.wrapping_add(1u32);
																			(v362, v363, v364) = (v451, v496, v450);
																			continue 'l74;
																		} else {
																			v358 = v450;
																			break 'b75;
																		}
																	}
																} else {
																	v358 = v364;
																	break 'b75;
																}
															} else {
																v358 = v364;
																break 'b75;
															}
														}
													} else {
														v358 = v307;
														break 'b75;
													}
												}
												v359 = bic_r(v275, v358);
												v360 = any(&v359);
												if v360 {
													v499 = v257.wrapping_add(1u32);
													(v256, v257, v258) = (v359, v499, v358);
													continue 'l39;
												} else {
													v261 = v358;
													break 'b47;
												}
											} else {
												v261 = v258;
												break 'b47;
											}
										} else {
											v261 = v258;
											break 'b47;
										}
									}
									v262 = bic_r(v206, v261);
									v263 = any(&v262);
									if v263 {
										v503 = ceq_r(v219, splat(0u32 as u32));
										v504 = and_r(v262, v503);
										v505 = orr_r(v261, v504);
										v506 = bic_r(v262, v505);
										v507 = any(&v506);
										if v507 {
											(v512, v513, v514) = (v506, v65, v67);
											'l57: loop {
												'b65: {
													v515 = any(&v512);
													if v515 {
														v523 = clt_r(v513, v514);
														v524 = and_r(v512, v523);
														v525 = any(&v524);
														if v525 {
															v530 = add_r(v513, R([{ let r = 0usize; vshlq_u32(sub_r(v514, v513).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
															v531 = id1504c1435e8ce25(cx, fp.wrapping_add(9216), v524, splat64(a0 as u64), v51, v530, v219);
															v533 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v531.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
															v534 = and_r(v524, v533);
															v535 = bic_r(v524, v533);
															v537 = bsl_r(v534, add_r(v530, splat(1u32 as u32)), v513);
															v538 = bsl_r(v535, v530, v514);
															v539 = bic_r(v524, v505);
															(v512, v513, v514) = (v539, v537, v538);
															continue 'l57;
														} else {
															break 'b65;
														}
													} else {
														break 'b65;
													}
												}
												(((v84 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words1(v219)[last(&v506)] as u32));
												(((v80 as u64)) as *mut u32).write_unaligned((words1(v513)[last(&v506)] as u32));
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
}

/// `own_len`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iadadb7d63f025492(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v18: u32;
	let mut v26: u32;
	let mut v24: u32;
	'b3: {
		v1 = k;
		v9 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u32)) {
			v18 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v26 = v18;
			break 'b3;
		} else {
			v24 = (((v12.wrapping_add(((v14.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `wv_settled`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iadb5a0c4c182cded(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v0: R<1>;
	let mut v17: u32;
	let mut v23: u32;
	let mut v30: u32;
	let mut v36: u32;
	let mut v46: u32;
	let mut v48: bool;
	let mut v50: bool;
	let mut v58: bool;
	let mut v56: bool;
	let mut v66: bool;
	let mut v69: bool;
	let mut v63: bool;
	let mut v61: bool;
	let mut v76: u32;
	let mut v77: bool;
	let mut v80: bool;
	let mut v64: i32;
	let mut v52: i32;
	let mut v81: i32;
	let mut v83: u32;
	'b3: {
		v0 = k;
		v17 = 8u32.wrapping_mul(a2);
		v23 = (((a1.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v30 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v23).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v36 = (((a1.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v30 == 4294967295u32)) {
			v46 = 4294967295u32;
			break 'b3;
		} else {
			if ((v30.checked_div(8u32).unwrap_or(0) != a3)) {
				v46 = 4294967295u32;
				break 'b3;
			} else {
				'b20: {
					if ((a4 == 4u32)) {
						'b12: {
							v48 = (v36 == 5u32);
							if v48 {
								v58 = v48;
								break 'b12;
							} else {
								v56 = (v36 == 6u32);
								v58 = v56;
								break 'b12;
							}
						}
						'b18: {
							if v58 {
								v63 = v58;
								break 'b18;
							} else {
								v61 = (v36 == 7u32);
								v63 = v61;
								break 'b18;
							}
						}
						v64 = (v63 as i32);
						v52 = v64;
						break 'b20;
					} else {
						'b13: {
							v50 = (a4 == 3u32);
							if v50 {
								v66 = (v36 == 0u32);
								v69 = v66;
								break 'b13;
							} else {
								v69 = v50;
								break 'b13;
							}
						}
						'b19: {
							if v69 {
								v76 = (((a1.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
								v77 = (v76 == 0u32);
								v80 = v77;
								break 'b19;
							} else {
								v80 = v69;
								break 'b19;
							}
						}
						v81 = (v80 as i32);
						v52 = v81;
						break 'b20;
					}
				}
				if ((v52 != 0)) {
					v83 = v30.checked_rem(8u32).unwrap_or(0);
					v46 = v83;
					break 'b3;
				} else {
					v46 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v46;
}

