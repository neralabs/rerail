//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `sk_end_few`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4dcfef1a408fc9f(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v8: R<1>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: i64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: i64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: i64;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v76: bool;
	let mut v98: u32;
	let mut v96: bool;
	let mut v84: R<1>;
	let mut v86: u32;
	let mut v99: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v114: u32;
	let mut v122: u32;
	let mut v131: R<1>;
	let mut v184: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v186: u32;
	let mut v198: R<1>;
	let mut v212: i64;
	let mut v142: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: i64;
	let mut v194: i64;
	let mut v215: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v151: R<1>;
	let mut v154: R<2>;
	let mut v155: i64;
	let mut v158: i64;
	let mut v159: u64;
	let mut v160: i64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v204: u32;
	let mut v217: u64;
	let mut v167: u32;
	let mut v226: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u64;
	let mut v240: i64;
	let mut v242: i64;
	let mut v260: u32;
	let mut v252: u32;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v265: u8;
	let mut v268: u64;
	let mut v276: u32;
	'b4: {
		v8 = k;
		v29 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v30 = a0.wrapping_add(16u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v32 = (v31 as u32);
		v33 = ge64s(a1, splat64((0i64 as i64) as u64));
		v36 = and_r(v33, lt64(a1, splat64(4294967296u64 as u64)));
		v37 = (0u32 < v32);
		if v37 {
			(v39, v40, v41) = (v36, 0u32, v36);
			'l3: loop {
				'b11: {
					v42 = v39;
					v43 = and_r(v8, v42);
					v44 = a0.wrapping_add(1360u64);
					v48 = v44.wrapping_add((((v40 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v49 = (((base_on(&v43, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v51 = and_r(v39, ge64s(splat64(v49 as u64), v29));
					v52 = v51;
					v53 = and_r(v8, v52);
					v54 = (((base_on(&v53, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v57 = and_r(v51, lt64s(sub64(splat64(v54 as u64), v29), splat64((4096i64 as i64) as u64)));
					v58 = v41;
					v59 = and_r(v8, v58);
					v60 = any(&v59);
					if v60 {
						'b15: {
							v71 = (((v48 as u64)) as *const i64).read_unaligned();
							v72 = (v71 >= (0i64 as i64));
							if v72 {
								v80 = bsl_r(v59, splat(if ((((v71 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v72 { u32::MAX } else { 0 }));
								v83 = v80;
								break 'b15;
							} else {
								v83 = splat(if v72 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v84 = bsl_r(v59, v83, v41);
						v75 = v84;
						break 'b11;
					} else {
						v75 = v41;
						break 'b11;
					}
				}
				v76 = any(&v8);
				if v76 {
					v86 = v40.wrapping_add(1u32);
					if v76 {
						if ((v86 < v32)) {
							(v39, v40, v41) = (v57, v86, v75);
							continue 'l3;
						} else {
							(v62, v63) = (v57, v75);
							break 'b4;
						}
					} else {
						(v62, v63) = (v57, v75);
						break 'b4;
					}
				} else {
					(v62, v63) = (v57, v75);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v36, v36);
			break 'b4;
		}
	}
	'b14: {
		v64 = v62;
		v65 = and_r(v8, v64);
		v66 = bic_r(v8, v64);
		v67 = any(&v65);
		if v67 {
			'b19: {
				if v67 {
					v98 = 0u32;
					'l18: loop {
						v99 = a0.wrapping_add(2384u64);
						(((v99.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v67 {
							v114 = v98.wrapping_add(1u32);
							if v67 {
								if ((v114 < 4096u32)) {
									v98 = v114;
									continue 'l18;
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					}
				} else {
					break 'b19;
				}
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v29)[last(&v65)] as i64));
				v107 = a0.wrapping_add(32u64);
				(((v107 as u64)) as *mut u64).write_unaligned(0u64);
				v109 = a0.wrapping_add(40u64);
				(((v109 as u64)) as *mut u64).write_unaligned(0u64);
				if v67 {
					if v37 {
						v122 = 0u32;
						'l42: loop {
							'b53: {
								v123 = a0.wrapping_add(1360u64);
								v126 = v123.wrapping_add((((v122 as u64)).wrapping_mul(16u64)));
								v127 = v126.wrapping_add(8u64);
								v128 = (((v127 as u64)) as *const i64).read_unaligned();
								if ((v128 > (0i64 as i64))) {
									v142 = 1u32;
									break 'b53;
								} else {
									v142 = 0u32;
									break 'b53;
								}
							}
							v143 = (v142 as u64);
							v144 = (((v107 as u64)) as *const u64).read_unaligned();
							(((v107 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
							v147 = a0.wrapping_add(2384u64);
							v149 = (((v126.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v151 = lo::<1, 2>(sub64(splat64(v149 as u64), v29));
							v154 = add64(splat64(v147 as u64), mul64(cat_w(v151, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v155 = (((v127 as u64)) as *const i64).read_unaligned();
							{ let i = words1(v151); stj_u32(v65, splat(((v155 as u32)) as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v158 = (((v127 as u64)) as *const i64).read_unaligned();
							v159 = (v158 as u64);
							v160 = (((v127 as u64)) as *const i64).read_unaligned();
							v162 = v159.wrapping_mul(((v160 as u64)));
							v163 = (((v109 as u64)) as *const u64).read_unaligned();
							(((v109 as u64)) as *mut u64).write_unaligned(v163.wrapping_add(v162));
							if v67 {
								v167 = v122.wrapping_add(1u32);
								if v67 {
									if ((v167 < v32)) {
										v122 = v167;
										continue 'l42;
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v131 = i03434eea15c775fb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v65, a0, a1, a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v96 = any(&v66);
	if v96 {
		'b39: {
			v175 = v63;
			v176 = and_r(v66, v175);
			v177 = bic_r(v66, v175);
			v178 = any(&v176);
			if v178 {
				'b45: {
					ib9eb7e5df3c8910b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v176, a0);
					if v178 {
						if v37 {
							v186 = 0u32;
							'l50: loop {
								v187 = a0.wrapping_add(1360u64);
								v190 = v187.wrapping_add((((v186 as u64)).wrapping_mul(16u64)));
								v192 = (((v190.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v194 = (((v190.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								ief0da7a727b40765(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v176, a0, v192, ((v194 as u64)));
								if v178 {
									v204 = v186.wrapping_add(1u32);
									if v178 {
										if ((v204 < v32)) {
											v186 = v204;
											continue 'l50;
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
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v198 = if05b564e4e7d7000(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v176, a0, a1, a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v184 = any(&v177);
		if v184 {
			'b57: {
				v212 = (a0 as i64);
				if v184 {
					v215 = 0u32;
					'l56: loop {
						v217 = ((v212 as u64)).wrapping_add(51536u64);
						(((v217.wrapping_add((((v215 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v184 {
							v226 = v215.wrapping_add(1u32);
							if v184 {
								if ((v226 < 8192u32)) {
									v215 = v226;
									continue 'l56;
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						} else {
							break 'b57;
						}
					}
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v184 {
					if v37 {
						v234 = 0u32;
						'l79: loop {
							v235 = a0.wrapping_add(1360u64);
							v238 = v235.wrapping_add((((v234 as u64)).wrapping_mul(16u64)));
							v240 = (((v238.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v242 = (((v238.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							i7a3f49b9df624ce5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v177, a0, v240, ((v242 as u64)));
							if v184 {
								v252 = v234.wrapping_add(1u32);
								if v184 {
									if ((v252 < v32)) {
										v234 = v252;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i99aa1d748aae770f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v177, a0, a1, a2);
				if v184 {
					v260 = 0u32;
					'l84: loop {
						v261 = (v212 as u64);
						v262 = v261.wrapping_add(80u64);
						v264 = v262.wrapping_add(((v260 as u64)));
						v265 = id159069fb927d55b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v177, v261, v260);
						(((v264 as u64)) as *mut u8).write_unaligned(v265);
						if v184 {
							v276 = v260.wrapping_add(1u32);
							if v184 {
								if ((v276 < 256u32)) {
									v260 = v276;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			v268 = (v212 as u64);
			(((v268.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v268.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `po_line_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4e3b11a8bc76b1b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: R<1>) {
	let mut v3: R<1>;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v53: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: R<1>;
	let mut v90: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v25 = fla(cx.fp as u64 + 8192, 64);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(a1 as u64), |j| (((cx.fp as u64 + 8192)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v27 = fla(cx.fp as u64 + 8200, 64);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(a2 as u64), |j| (((cx.fp as u64 + 8200)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v29 = fla(cx.fp as u64 + 8208, 64);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(a3 as u64), |j| (((cx.fp as u64 + 8208)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v31 = fla(cx.fp as u64 + 8216, 64);
		v34 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, a5), 1);
		{ let i = words1(iota(0)); stj_u64(v3, sx64(v34), |j| (((cx.fp as u64 + 8216)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v38 = fla(cx.fp as u64 + 8224, 64);
		v39 = add_r(a5, splat(4u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v39), 1);
		{ let i = words1(iota(0)); stj_u64(v3, sx64(v42), |j| (((cx.fp as u64 + 8224)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		if ((v22 == 4294967295u32)) {
			v53 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v49 = ld_u64(((cx.fp as u64 + 8216)) as *const u8, iota(0), 64);
			v50 = ld_u64(((cx.fp as u64 + 8224)) as *const u8, iota(0), 64);
			v51 = i9a3a0a863776163a(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v3, a0, v22, v49, v50);
			v53 = v51;
			break 'b3;
		}
	}
	'b6: {
		v54 = fla(cx.fp as u64 + 8232, 64);
		v56 = ceq_r(v53, splat(4294967295u32 as u32));
		v57 = bic_r(v3, v56);
		v58 = any(&v57);
		if v58 {
			v60 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v57, a0, v22, v53, 2u32);
			v61 = bsl_w(v57, v60, splat64((0i64 as i64) as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	{ let i = words1(iota(0)); stj_u64(v3, v64, |j| (((cx.fp as u64 + 8232)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 8240, 64);
	v67 = add_r(a5, splat(20u32 as u32));
	v70 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v67), 1);
	v72 = ceq_r(v70, splat(2u32 as u32));
	v73 = bic_r(v3, v72);
	{ let i = words1(iota(0)); stj_u32(v3, bsl_r(v73, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 8240)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v76 = fla(cx.fp as u64 + 8248, 64);
	{ let i = words1(iota(0)); stj_u32(v3, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4)), |j| (((cx.fp as u64 + 8248)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v80 = fla(cx.fp as u64 + 8244, 64);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 8244)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v82 = ld_u64(((cx.fp as u64 + 8216)) as *const u8, iota(0), 64);
	v83 = ld_u64(((cx.fp as u64 + 8224)) as *const u8, iota(0), 64);
	v84 = if308e6282d16aead(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v3, a0, v82, v83, true, (0i64 as i64), (0i64 as i64));
	(v86, v87) = (v3, v84);
	'l7: loop {
		'b12: {
			v88 = any(&v86);
			if v88 {
				v94 = cne_r(v87, splat(4294967295u32 as u32));
				v95 = and_r(v86, v94);
				v96 = any(&v95);
				if v96 {
					v99 = ld_u32(((cx.fp as u64 + 8244)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v95, add_r(v99, splat(1u32 as u32)), |j| (((cx.fp as u64 + 8244)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					if v96 {
						v104 = ld_u64(((cx.fp as u64 + 8216)) as *const u8, iota(0), 64);
						v105 = ld_u64(((cx.fp as u64 + 8224)) as *const u8, iota(0), 64);
						v106 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, a0, v24, v87, 2u32);
						v107 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, a0, v24, v87, 3u32);
						v108 = i2da819d222785389(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v95, a0, v104, v105, false, v106, v107);
						v109 = bsl_r(v95, v108, v87);
						(v86, v87) = (v95, v109);
						continue 'l7;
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
		v90 = fla(cx.fp as u64 + 10752, 64);
		cpy(at((cx.fp as u64 + 10752), iota(0), 64), at((cx.fp as u64 + 8192), iota(0), 64), &v3, 64);
		return ;
	}
}

/// `phase_encsum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4f5ea2efffa02c7(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	v0 = k;
	v9 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
	v12 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
	v13 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
	v14 = bsl_r(v0, { let w0 = words1(v13); let w1 = words1(splat(v9 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v15 = bsl_r(v0, { let w0 = words1(v13); let w1 = words1(splat(v9 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v16 = a0.wrapping_add(248u64);
	v17 = i46fe6515e24ae508(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v0, v16, v11, v15);
	v19 = cge_r(v12, v17);
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v22 = any(&v21);
	if v22 {
		v24 = fla(cx.fp as u64 + 12544, 32);
		i7ab273c5ff744081(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v21, v16, v15, v12, v14);
		v26 = fla(cx.fp as u64 + 19456, 32);
		cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 19456), iota(0), 32), &v21, 32);
		v28 = fla(cx.fp as u64 + 14336, 104);
		cpy(at((cx.fp as u64 + 14336), iota(0), 104), [(v16 as u64); 16], &v21, 104);
		v30 = fla(cx.fp as u64 + 14376, 104);
		v31 = ld_u32(((cx.fp as u64 + 14376)) as *const u8, iota(0), 104);
		v32 = fla(cx.fp as u64 + 14432, 104);
		v33 = ld_u32(((cx.fp as u64 + 14432)) as *const u8, iota(0), 104);
		id0e8f46ccdd11807(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v21, splat64(a0 as u64), v24, add_r(v31, mul_r(add_r(mul_r(add_r(mul_r(v15, v33), v14), splat(6u32 as u32)), v12), splat(128u32 as u32))));
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encplan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic500ab6e125165b4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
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
								v145 = ia98e1552c220781a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `state_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic507d9bf9d9e954b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = id5f25d3a6993eda4(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla(cx.fp as u64 + 6400, 80);
					v22 = (l64(a0)[first(&v14)] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						id71e5632ebc0cf52(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, a0, v11);
						v30 = fla(cx.fp as u64 + 18432, 80);
						cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v14, 80);
						break 'b8;
					} else {
						ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, v22, v11);
						v34 = fla(cx.fp as u64 + 18432, 80);
						cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v14, 80);
						break 'b8;
					}
				}
				v37 = i23cfc1d559ddeb47(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, a0, a1, v11, v21, a2);
				v38 = bsl_r(v14, v37, v12);
				v19 = v38;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = i87ce6192ca3d67fa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `po_colset`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic540a76b22ef250e(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v54: R<2>;
	let mut v57: R<1>;
	'b4: {
		v1 = k;
		v9 = (l64(a2)[first(&v1)] as u64);
		v11 = eq64(a2, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			sta_u32(a2, v1, splat(0u32 as u32));
			(v21, v22, v23) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
			'l3: loop {
				v24 = any(&v21);
				if v24 {
					v26 = clt_r(v22, a0);
					v29 = and_r(v26, clt_r(v22, splat(16u32 as u32)));
					v30 = and_r(v21, v29);
					v31 = any(&v30);
					if v31 {
						'b11: {
							v37 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v38 = and_r(v30, v37);
							v39 = any(&v38);
							if v39 {
								v42 = cat_w(v22, R([vdupq_n_u32(0); 1]));
								v43 = lda_u32(a2, v38);
								v48 = bsl_w(v38, orr_r(v23, shlv64(v42, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v43), R([vdupq_n_u32(0); 1]))), splat(63)))), v23);
								v49 = lda_u32(a2, v38);
								sta_u32(a2, v38, add_r(v49, splat(1u32 as u32)));
								v54 = v48;
								break 'b11;
							} else {
								v54 = v23;
								break 'b11;
							}
						}
						if v31 {
							v57 = bsl_r(v30, add_r(v22, splat(1u32 as u32)), v22);
							(v21, v22, v23) = (v30, v57, v54);
							continue 'l3;
						} else {
							v19 = v54;
							break 'b4;
						}
					} else {
						v19 = v23;
						break 'b4;
					}
				} else {
					v19 = v23;
					break 'b4;
				}
			}
		} else {
			v17 = i0c43b6e04ac39387(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, a1, v9);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic54616cb27ebf801(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: bool;
	let mut v28: R<1>;
	let mut v30: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v61: u32;
	let mut v55: bool;
	let mut v56: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27, v28) = (v1, v23, v16, v7);
	'l1: loop {
		'b4: {
			v30 = a1.wrapping_add(8u32.wrapping_mul(v26));
			v32 = a0.wrapping_add(((v30 as u64)));
			v33 = (((base_on(&v25, (v32 as u64)) as u64)) as *const u32).read_unaligned();
			v36 = a0.wrapping_add(((v30.wrapping_add(4u32) as u64)));
			v37 = (((base_on(&v25, (v36 as u64)) as u64)) as *const u32).read_unaligned();
			if ((v33 == 0u32)) {
				if any(&v25) { (((v32 as u64)) as *mut u32).write_unaligned(a3); }
				if any(&v25) { (((v36 as u64)) as *mut u32).write_unaligned(a4); }
				v42 = if any(&v25) { true } else { v27 };
				v43 = orr_r(v28, v25);
				(v47, v48) = (v43, v42);
				break 'b4;
			} else {
				if ((v33 == a3)) {
					if ((v37 == a4)) {
						v55 = if any(&v25) { false } else { v27 };
						v56 = orr_r(v28, v25);
						(v47, v48) = (v56, v55);
						break 'b4;
					} else {
						(v47, v48) = (v28, v27);
						break 'b4;
					}
				} else {
					(v47, v48) = (v28, v27);
					break 'b4;
				}
			}
		}
		v49 = bic_r(v25, v47);
		v50 = any(&v49);
		if v50 {
			v61 = if any(&v49) { ((v26.wrapping_add(1u32) & v22)) } else { v26 };
			if v50 {
				(v25, v26, v27, v28) = (v49, v61, v48, v47);
				continue 'l1;
			} else {
				return v48;
			}
		} else {
			return v48;
		}
	}
}

/// `src_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic559cca14d40a5e4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v10: i32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v27: R<1>;
	let mut v57: R<1>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v10 = 0i32;
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v17 = (((v15.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	(v19, v20, v21, v22) = (v1, splat(0u32 as u32), splat(v10 as u32), v6);
	'l1: loop {
		'b6: {
			v23 = any(&v19);
			if v23 {
				v31 = clt_r(v20, splat(v17 as u32));
				v32 = and_r(v19, v31);
				v33 = any(&v32);
				if v33 {
					v36 = add_r(splat(48u32 as u32), v20);
					v39 = ld_u8((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v32, v36), 1);
					v40 = v39;
					v41 = ib9d0e9168dc671fd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v32, a0, a1, v40);
					v42 = ib9d0e9168dc671fd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v32, a0, a2, v40);
					v44 = ne64(v41, v42);
					v45 = and_r(v32, v44);
					v47 = lt64s(v41, v42);
					v48 = bic_r(v45, v47);
					v50 = bsl_r(v45, bsl_r(v48, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v21);
					v51 = orr_r(v22, v45);
					v52 = bic_r(v32, v51);
					v53 = any(&v52);
					if v53 {
						v57 = bsl_r(v52, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21, v22) = (v52, v57, v50, v51);
						continue 'l1;
					} else {
						(v25, v26) = (v51, v50);
						break 'b6;
					}
				} else {
					(v25, v26) = (v22, v21);
					break 'b6;
				}
			} else {
				(v25, v26) = (v22, v21);
				break 'b6;
			}
		}
		v27 = bic_r(v1, v25);
		return bsl_r(v27, splat((0i64 as i32) as u32), v26);
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic55b8b1c56a9480a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v33: u64;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v14.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *mut i64).write_unaligned(a3);
		return ;
	} else {
		v33 = a0.wrapping_add(((v14.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64)));
		(((v33 as u64)) as *mut i32).write_unaligned(((a3 as i32)));
		return ;
	}
}

/// `src_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic56443ba2bdec808(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	v0 = k;
	v11 = (l64(a0)[first(&v0)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = (l64(a1)[first(&v0)] as u64);
	v17 = eq64(a1, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = orr_r(v14, v18);
	v20 = (l64(a3)[first(&v0)] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v29 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
		v30 = lda_u32(v29, v0);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = bsl_r(v33, splat(a4 as u32), a5);
		v35 = lda_u32(v29, v0);
		v37 = cne_r(v35, splat(0u32 as u32));
		v38 = bic_r(v0, v37);
		v39 = bsl_r(v38, a5, splat(a4 as u32));
		v42 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
		v43 = iee5745daaf6a902f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v34, a6, v42, a7);
		v47 = add64(a3, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 1])));
		v52 = lda_u32(add64(a3, cat_w(add_r(v34, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
		sta_u32(v47, v0, v52);
		return ;
	} else {
		ied04e0f187252db8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, v20, a4, a5, a6, a7);
		return ;
	}
}

/// `scan_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5667f6410cb018e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v194: R<2>;
	let mut v198: R<2>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v22 = fla(cx.fp as u64 + 1304, 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla(cx.fp as u64 + 1305, 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla(cx.fp as u64 + 1308, 32);
		{ let i = words1(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(a4, a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 1280, 32);
			v35 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
			v36 = fla(cx.fp as u64 + 2304, 24);
			i6b160cc2acb95006(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v35, a4);
			v38 = fla(cx.fp as u64 + 11264, 24);
			cpy(at((cx.fp as u64 + 2304), iota(0), 24), at((cx.fp as u64 + 11264), iota(0), 24), &v30, 24);
			cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2304), iota(0), 24), &v30, 24);
			v41 = fla(cx.fp as u64 + 7680, 32);
			cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v30, 32);
			v45 = v30;
			break 'b3;
		} else {
			v45 = v11;
			break 'b3;
		}
	}
	v46 = bic_r(v4, v45);
	v47 = any(&v46);
	if v47 {
		'b8: {
			v50 = bsl_r(v46, sub_r(a4, a3), a4);
			v52 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v54 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v56 = ceq_r(v50, splat(0u32 as u32));
			v57 = and_r(v46, v56);
			v58 = any(&v57);
			if v58 {
				v61 = fla(cx.fp as u64 + 1280, 32);
				v62 = 328u32.wrapping_add(v52);
				v63 = fla(cx.fp as u64 + 9472, 24);
				zro(at((cx.fp as u64 + 9472), iota(0), 24), &v57, 24);
				{ let i = words1(iota(0)); stj_u64(v57, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v66 = fla(cx.fp as u64 + 9480, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(328u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v68 = fla(cx.fp as u64 + 9484, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(v62 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v70 = fla(cx.fp as u64 + 9488, 24);
				{ let i = words1(iota(0)); stj_u8(v57, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v72 = fla(cx.fp as u64 + 10240, 24);
				cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v57, 24);
				v74 = fla(cx.fp as u64 + 2816, 24);
				cpy(at((cx.fp as u64 + 2816), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v57, 24);
				cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v57, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(320u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v78 = fla(cx.fp as u64 + 7680, 32);
				cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v57, 32);
				v80 = orr_r(v45, v57);
				v83 = v80;
				break 'b8;
			} else {
				v83 = v45;
				break 'b8;
			}
		}
		v84 = bic_r(v46, v83);
		v85 = any(&v84);
		if v85 {
			'b13: {
				v88 = ceq_r(v50, splat(1u32 as u32));
				v89 = and_r(v84, v88);
				v90 = any(&v89);
				if v90 {
					v93 = fla(cx.fp as u64 + 1280, 32);
					v94 = 328u32.wrapping_add(v52);
					v95 = v94.wrapping_add(v54);
					v96 = fla(cx.fp as u64 + 9472, 24);
					zro(at((cx.fp as u64 + 9472), iota(0), 24), &v89, 24);
					{ let i = words1(iota(0)); stj_u64(v89, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v99 = fla(cx.fp as u64 + 9480, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(v94 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v101 = fla(cx.fp as u64 + 9484, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(v95 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v103 = fla(cx.fp as u64 + 9488, 24);
					{ let i = words1(iota(0)); stj_u8(v89, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v105 = fla(cx.fp as u64 + 10240, 24);
					cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v89, 24);
					v107 = fla(cx.fp as u64 + 2816, 24);
					cpy(at((cx.fp as u64 + 2816), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v89, 24);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v89, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(324u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v111 = fla(cx.fp as u64 + 7680, 32);
					cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v89, 32);
					v113 = orr_r(v83, v89);
					v116 = v113;
					break 'b13;
				} else {
					v116 = v83;
					break 'b13;
				}
			}
			v117 = bic_r(v84, v116);
			v118 = any(&v117);
			if v118 {
				'b18: {
					v120 = sub_r(v50, splat(2u32 as u32));
					v121 = R(core::array::from_fn(|r| vshlq_u32(v120.0[r], vdupq_n_s32(-1))));
					v123 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v121));
					v124 = and_r(v120, splat(1));
					v126 = add_r(v123, mul_r(splat(4u32 as u32), v124));
					v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v117, v126), 1);
					v130 = ceq_r(v124, splat(1u32 as u32));
					v131 = v130;
					v132 = bic_r(v117, v131);
					{ let i = words1(iota(0)); stj_u32(v117, add_r(v123, bsl_r(v132, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v136 = ceq_r(v129, splat(4294967295u32 as u32));
					v137 = and_r(v136, splat(1));
					{ let i = words1(iota(0)); stj_u8(v117, and_r(cne_r(bsl_r(v132, and_r(orr_r(v136, ceq_r(v129, splat(4294967294u32 as u32))), splat(1)), v137), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v144 = cne_r(ld_u8(((cx.fp as u64 + 1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
					v146 = ceq_r(v144, R([vdupq_n_u32(0); 1]));
					v147 = and_r(v117, v146);
					v148 = any(&v147);
					if v148 {
						v151 = fla(cx.fp as u64 + 1280, 32);
						v152 = fla(cx.fp as u64 + 9472, 24);
						zro(at((cx.fp as u64 + 9472), iota(0), 24), &v147, 24);
						{ let i = words1(iota(0)); stj_u64(v147, splat64(a1 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v155 = fla(cx.fp as u64 + 9480, 24);
						{ let i = words1(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v157 = fla(cx.fp as u64 + 9484, 24);
						{ let i = words1(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v159 = fla(cx.fp as u64 + 9488, 24);
						{ let i = words1(iota(0)); stj_u8(v147, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v161 = fla(cx.fp as u64 + 10240, 24);
						cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v147, 24);
						v163 = fla(cx.fp as u64 + 3840, 24);
						cpy(at((cx.fp as u64 + 3840), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v147, 24);
						cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 24), &v147, 24);
						v166 = fla(cx.fp as u64 + 7680, 32);
						cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v147, 32);
						v168 = orr_r(v116, v147);
						v171 = v168;
						break 'b18;
					} else {
						v171 = v116;
						break 'b18;
					}
				}
				v172 = bic_r(v117, v171);
				v173 = any(&v172);
				if v173 {
					v175 = fla(cx.fp as u64 + 3840, 56);
					v176 = fla(cx.fp as u64 + 5632, 56);
					i6cdb1b2c0bf37b0f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, a0, v121);
					v178 = fla(cx.fp as u64 + 12288, 56);
					cpy(at((cx.fp as u64 + 5632), iota(0), 56), at((cx.fp as u64 + 12288), iota(0), 56), &v172, 56);
					cpy(at((cx.fp as u64 + 3840), iota(0), 56), at((cx.fp as u64 + 5632), iota(0), 56), &v172, 56);
					v181 = and_r(v172, v131);
					v182 = bic_r(v172, v131);
					v183 = fla(cx.fp as u64 + 3890, 56);
					v184 = cne_r(ld_u8(((cx.fp as u64 + 3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v185 = and_r(v184, splat(1));
					v186 = fla(cx.fp as u64 + 3888, 56);
					v187 = cne_r(ld_u8(((cx.fp as u64 + 3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u8(v172, and_r(cne_r(bsl_r(v182, and_r(v187, splat(1)), v185), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u8(v172, and_r(orr_r(v130, v136), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v194 = fla(cx.fp as u64 + 1280, 32);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), l64(bsl_w(v182, v175, add64(v175, splat64(24u64 as u64)))), &v172, 24);
					v198 = fla(cx.fp as u64 + 7680, 32);
					cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v172, 32);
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

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5aab574a8154650(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v33: R<2>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		{ let i = words1(v22); stj_u64(v0, a3, |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 1]))));
		{ let i = words1(v29); stj_u32(v0, (lo::<1, 2>(a3)), |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

/// `wv_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5b5ffe38906173d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	'b5: {
		v2 = k;
		v19 = cle_r(a1, splat(1u32 as u32));
		v20 = and_r(v2, v19);
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			'b8: {
				v25 = ceq_r(a1, splat(2u32 as u32));
				v26 = and_r(v21, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v32 = iaf6071256e791ced(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v26, a0, a2);
						v36 = cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v32, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32));
						v37 = v36;
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							v47 = i6ee1716c49108f54(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v38, a0, a2);
							v49 = bsl_r(v38, cne_r(v47, splat(4294967295u32 as u32)), v36);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v36;
							break 'b9;
						}
					}
					v53 = bsl_r(v26, v52, splat(if true { u32::MAX } else { 0 }));
					v54 = orr_r(v20, v26);
					(v42, v43) = (v54, v53);
					break 'b8;
				} else {
					(v42, v43) = (v20, splat(if true { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v44 = bic_r(v21, v42);
			v45 = any(&v44);
			if v45 {
				'b16: {
					v57 = ceq_r(a1, splat(3u32 as u32));
					v58 = and_r(v44, v57);
					v59 = any(&v58);
					if v59 {
						'b17: {
							v62 = i0850e8c3e9b947bb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v58, a0, a2);
							v63 = v62;
							v64 = and_r(v58, v63);
							v65 = any(&v64);
							if v65 {
								v73 = i6ee1716c49108f54(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v64, a0, a2);
								v75 = bsl_r(v64, cne_r(v73, splat(4294967295u32 as u32)), v62);
								v78 = v75;
								break 'b17;
							} else {
								v78 = v62;
								break 'b17;
							}
						}
						v79 = bsl_r(v58, v78, v43);
						v80 = orr_r(v42, v58);
						(v68, v69) = (v80, v79);
						break 'b16;
					} else {
						(v68, v69) = (v42, v43);
						break 'b16;
					}
				}
				v70 = bic_r(v44, v68);
				v71 = any(&v70);
				if v71 {
					'b22: {
						v83 = ceq_r(a1, splat(4u32 as u32));
						v84 = and_r(v70, v83);
						v85 = any(&v84);
						if v85 {
							v89 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
							v91 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
							v94 = ld_u32((0u64.wrapping_add((v89 as u64))) as *const u8, ix_on(v84, v91), 1);
							v96 = bsl_r(v84, cne_r(v94, splat(0u32 as u32)), v69);
							v97 = orr_r(v68, v84);
							(v100, v101) = (v97, v96);
							break 'b22;
						} else {
							(v100, v101) = (v68, v69);
							break 'b22;
						}
					}
					v102 = bic_r(v70, v100);
					v103 = any(&v102);
					if v103 {
						'b29: {
							v106 = ceq_r(a1, splat(5u32 as u32));
							v107 = and_r(v102, v106);
							v108 = any(&v107);
							if v108 {
								'b30: {
									v111 = fla(cx.fp as u64 + 768, 8);
									{ let i = words1(iota(0)); stj_u64(v107, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v113 = i906fe8626fec60a1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v107, splat64(a0 as u64), a2, v111);
									v114 = v113;
									v115 = bic_r(v107, v114);
									v116 = any(&v115);
									if v116 {
										v125 = fla(cx.fp as u64 + 1024, 24);
										v126 = i82bd54ccaa5a87e2(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, splat64(a0 as u64), a2, v125);
										v127 = bsl_r(v115, v126, v113);
										v130 = v127;
										break 'b30;
									} else {
										v130 = v113;
										break 'b30;
									}
								}
								v131 = bsl_r(v107, v130, v101);
								v132 = orr_r(v100, v107);
								(v119, v120) = (v132, v131);
								break 'b29;
							} else {
								(v119, v120) = (v100, v101);
								break 'b29;
							}
						}
						v121 = bic_r(v102, v119);
						v123 = bsl_r(v121, ceq_r(a2, splat(0u32 as u32)), v120);
						v30 = v123;
						break 'b5;
					} else {
						v30 = v101;
						break 'b5;
					}
				} else {
					v30 = v69;
					break 'b5;
				}
			} else {
				v30 = v43;
				break 'b5;
			}
		} else {
			v30 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v30;
}

/// `ch_derived`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6748eb1cfb67b5e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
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
				v29 = i7c1b6a5b56905bc6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v21, a0, v28);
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
									v50 = ic507d9bf9d9e954b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v45, a0, v49, v33);
									v51 = v50;
									v52 = and_r(v45, v51);
									v53 = any(&v52);
									if v53 {
										v56 = lda_u32(v16, v52);
										v57 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v52, a0, v56, v33, splat(2u32 as u32));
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
			v24 = iace46c67e5209aa5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `k0_pass_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6ce20f64325013a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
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
								v145 = i10ceaea0f7c2b105(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_docs_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6ebfc98f5be188c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v137: u64;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v142: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v152: u32;
	let mut v155: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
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
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v137 = a2.wrapping_add(((v81.wrapping_mul(v47) as u64)));
								v138 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 16], &v111, 176);
								v140 = fla(cx.fp as u64 + 28672, 176);
								cpy(at((cx.fp as u64 + 28672), iota(0), 176), at((cx.fp as u64 + 20480), iota(0), 176), &v111, 176);
								v142 = (((v137 as u64)) as *const u64).read_unaligned();
								v144 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v111, v140, splat(((v142 as u32)) as u32));
								v146 = lda_u64(add64(v144, splat64(328u64 as u64)), v111);
								v147 = lo::<1, 2>(v146);
								v150 = v147;
								break 'b25;
							} else {
								v150 = splat(v42 as u32);
								break 'b25;
							}
						}
						v152 = (words1(bsl_r(v133, splat(0u32 as u32), v150))[first(&v57)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v152);
						if v58 {
							v155 = v81.wrapping_add(1u32);
							if v58 {
								if ((v155 < v45)) {
									v81 = v155;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_rowsout_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic71454cd1d6ccd6b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v110: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<2>;
	let mut v137: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v221: u64;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v270: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v273: R<2>;
	let mut v274: u64;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v286: R<2>;
	let mut v290: R<2>;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64 + 7936);
	v55 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64 + 107008);
	{ let f = [(v57 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v55 as u64) as *mut u8, 176); }
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v54 as u64) as *mut u8, 176); }
	v60 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v6, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v6, v99);
		v101 = bic_r(v6, v100);
		v102 = any(&v101);
		if v102 {
			'b13: {
				v113 = fla(cx.fp as u64 + 19968, 216);
				v114 = fla(cx.fp as u64 + 26880, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v68, v71, false);
				v116 = fla(cx.fp as u64 + 110080, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 110080), iota(0), 216), &v101, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v101, 216);
				v119 = fla(cx.fp as u64 + 33792, 64);
				v120 = v68.wrapping_add(4u64);
				v121 = (((v120 as u64)) as *const u32).read_unaligned();
				v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v121);
				v123 = fla(cx.fp as u64 + 20180, 216);
				v124 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v125 = fla(cx.fp as u64 + 35840, 64);
				v127 = splat(if ((v122 == v122)) { u32::MAX } else { 0 });
				v128 = bic_r(v101, v127);
				v129 = any(&v128);
				if v129 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, splat64(v122 as u64), v124);
					v133 = fla(cx.fp as u64 + 93184, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 93184), iota(0), 64), &v101, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v122, v124);
					v137 = fla(cx.fp as u64 + 93184, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 93184), iota(0), 64), &v101, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v101, 64);
				v141 = (((v120 as u64)) as *const u32).read_unaligned();
				v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v141);
				v143 = fla(cx.fp as u64 + 38144, 104);
				v145 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v145);
				v147 = fla(cx.fp as u64 + 90112, 64);
				cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v101, 64);
				v149 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
				v151 = lda_u32(add64(v149, splat64(4u64 as u64)), v101);
				v152 = fla(cx.fp as u64 + 41472, 104);
				v154 = splat(if ((v146 == v146)) { u32::MAX } else { 0 });
				v155 = bic_r(v101, v154);
				v156 = (l64(v113)[first(&v101)] as u64);
				v158 = eq64(v113, splat64(v156 as u64));
				v159 = bic_r(v101, v158);
				v160 = orr_r(v155, v159);
				v161 = any(&v160);
				if v161 {
					ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, splat64(v146 as u64), v113, v151);
					v164 = fla(cx.fp as u64 + 116224, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 116224), iota(0), 104), &v101, 104);
					break 'b16;
				} else {
					id0e6d2572c3ac151(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v146, v156, v151);
					v168 = fla(cx.fp as u64 + 116224, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 116224), iota(0), 104), &v101, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v101, 104);
				cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v101, 64);
				v173 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
				v175 = lda_u32(add64(v173, splat64(0u64 as u64)), v101);
				v177 = clt_r(v82, v175);
				v178 = and_r(v101, v177);
				v179 = any(&v178);
				if v179 {
					i333f70dc3d6ecc83(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v178, v113, v119, v82);
					i1881eca61f235619(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v178, v113, v119, v82);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v185 = fla(cx.fp as u64 + 44800, 216);
				v186 = any(&v159);
				if v186 {
					ic7bdcc9b2de7ea79(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v113);
					v189 = fla(cx.fp as u64 + 105984, 216);
					cpy(at((cx.fp as u64 + 44800), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v101, 216);
					break 'b22;
				} else {
					ice990deb45193a4d(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v156);
					v193 = fla(cx.fp as u64 + 105984, 216);
					cpy(at((cx.fp as u64 + 44800), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v101, 216);
					break 'b22;
				}
			}
			'b25: {
				v196 = ld_u32(((cx.fp as u64 + 44800)) as *const u8, iota(0), 216);
				v197 = fla(cx.fp as u64 + 51712, 216);
				if v186 {
					ic7bdcc9b2de7ea79(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v113);
					v200 = fla(cx.fp as u64 + 105984, 216);
					cpy(at((cx.fp as u64 + 51712), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v101, 216);
					break 'b25;
				} else {
					ice990deb45193a4d(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v156);
					v204 = fla(cx.fp as u64 + 105984, 216);
					cpy(at((cx.fp as u64 + 51712), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v101, 216);
					break 'b25;
				}
			}
			'b30: {
				v208 = ld_u32(((cx.fp as u64 + 51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v209 = add_r(v196, v208);
				cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v101, 64);
				v211 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
				v213 = lda_u32(add64(v211, splat64(4u64 as u64)), v101);
				v216 = clt_r(v82, mul_r(v209, v213));
				v217 = and_r(v101, v216);
				v218 = any(&v217);
				if v218 {
					'b31: {
						v220 = fla(cx.fp as u64 + 58624, 480);
						v221 = (l64(v113)[first(&v217)] as u64);
						v223 = eq64(v113, splat64(v221 as u64));
						v224 = bic_r(v217, v223);
						v226 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
						v227 = bic_r(v217, v226);
						v228 = orr_r(v224, v227);
						v229 = any(&v228);
						if v229 {
							i6f8362f95eab523c(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v217, v113, splat64(v142 as u64));
							v244 = fla(cx.fp as u64 + 127488, 480);
							cpy(at((cx.fp as u64 + 58624), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v217, 480);
							break 'b31;
						} else {
							i774ba38a857cd829(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v217, v221, v142);
							v248 = fla(cx.fp as u64 + 127488, 480);
							cpy(at((cx.fp as u64 + 58624), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v217, 480);
							break 'b31;
						}
					}
					id8a032ee330fc2ee(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v217, splat64(v142 as u64), v143, v220, v82);
					break 'b30;
				} else {
					break 'b30;
				}
			}
			v232 = fla(cx.fp as u64 + 20152, 216);
			v233 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 216);
			v234 = i61258da3f46cf348(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v233);
			cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v101, 64);
			v236 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
			v238 = lda_u32(add64(v236, splat64(4u64 as u64)), v101);
			v241 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v238, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v253, v254) = (v101, splat(1u32 as u32));
			'l32: loop {
				'b37: {
					v255 = any(&v253);
					if v255 {
						v264 = clt_r(v254, v241);
						v265 = and_r(v253, v264);
						v266 = any(&v265);
						if v266 {
							v270 = bsl_r(v265, mul_r(v254, splat(2u32 as u32)), v254);
							(v253, v254) = (v265, v270);
							continue 'l32;
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				v259 = clt_r(v82, mul_r(v234, v254));
				v260 = and_r(v101, v259);
				v261 = any(&v260);
				if v261 {
					'b42: {
						v273 = fla(cx.fp as u64 + 73984, 480);
						v274 = (l64(v113)[first(&v260)] as u64);
						v276 = eq64(v113, splat64(v274 as u64));
						v277 = bic_r(v260, v276);
						v279 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
						v280 = bic_r(v260, v279);
						v281 = orr_r(v277, v280);
						v282 = any(&v281);
						if v282 {
							i6f8362f95eab523c(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v260, v113, splat64(v142 as u64));
							v286 = fla(cx.fp as u64 + 127488, 480);
							cpy(at((cx.fp as u64 + 73984), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v260, 480);
							break 'b42;
						} else {
							i774ba38a857cd829(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v260, v274, v142);
							v290 = fla(cx.fp as u64 + 127488, 480);
							cpy(at((cx.fp as u64 + 73984), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v260, 480);
							break 'b42;
						}
					}
					ica4b9a12961809b2(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v260, v113, splat64(v142 as u64), v273, v82);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_start`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic71d475b77fe401c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v8 = i9a55e45d60eedd3f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `ungiven_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic71dd3aaf523c7b1(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<2>, a4: u32, a5: R<2>, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v72: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v98: R<1>;
	let mut v113: bool;
	let mut v109: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v115: R<1>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v123: R<2>;
	let mut v124: i32;
	let mut v141: R<1>;
	'b5: {
		v4 = k;
		v17 = (l64(a0)[first(&v4)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = (l64(a3)[first(&v4)] as u64);
		v23 = eq64(a3, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a5)[first(&v4)] as u64);
		v28 = eq64(a5, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			v33 = ic507d9bf9d9e954b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, splat(a1 as u32), a2);
			v35 = ceq_r(v33, R([vdupq_n_u32(0); 1]));
			v36 = and_r(v4, v35);
			v37 = bic_r(v4, v36);
			v38 = any(&v37);
			if v38 {
				v45 = lda_u32(add64(a3, splat64(336u64 as u64)), v37);
				v47 = lda_u32(add64(a3, splat64(332u64 as u64)), v37);
				v49 = clt_r(v45, v47);
				v50 = bic_r(v37, v49);
				v51 = bsl_r(v50, v47, v45);
				(v54, v55, v56, v57) = (v37, splat(0u32 as u32), splat(0u32 as u32), v36);
				'l6: loop {
					'b11: {
						v58 = any(&v54);
						if v58 {
							v66 = clt_r(v55, v51);
							v67 = and_r(v54, v66);
							v68 = any(&v67);
							if v68 {
								'b16: {
									v72 = lda_u64(add64(a3, splat64(600u64 as u64)), v67);
									v78 = lda_u32(add64(a3, add64(v72, cat_w(mul_r(splat(4u32 as u32), v55), R([vdupq_n_u32(0); 1])))), v67);
									v79 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v78.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v80 = v79;
									v81 = and_r(v67, v80);
									v82 = any(&v81);
									if v82 {
										v85 = i49ec15b3449018a5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v81, a0, a1, a2, a3, v55, a4);
										v86 = bsl_r(v81, v85, v79);
										v89 = v86;
										break 'b16;
									} else {
										v89 = v79;
										break 'b16;
									}
								}
								v90 = v89;
								v91 = and_r(v67, v90);
								v92 = bsl_r(v91, splat(0u32 as u32), v56);
								v93 = orr_r(v57, v91);
								v94 = bic_r(v67, v93);
								v95 = any(&v94);
								if v95 {
									v98 = bsl_r(v94, add_r(v55, splat(1u32 as u32)), v55);
									(v54, v55, v56, v57) = (v94, v98, v92, v93);
									continue 'l6;
								} else {
									(v60, v61) = (v93, v92);
									break 'b11;
								}
							} else {
								(v60, v61) = (v57, v56);
								break 'b11;
							}
						} else {
							(v60, v61) = (v57, v56);
							break 'b11;
						}
					}
					v62 = bic_r(v37, v60);
					v63 = any(&v62);
					if v63 {
						'b22: {
							v102 = ne64(a5, splat64(0u64 as u64));
							v103 = and_r(v62, v102);
							v104 = any(&v103);
							if v104 {
								(v111, v112) = (v103, splat(0u32 as u32));
								'l21: loop {
									'b27: {
										v113 = any(&v111);
										if v113 {
											v129 = clt_r(v112, splat(a4 as u32));
											v130 = and_r(v111, v129);
											v131 = any(&v130);
											if v131 {
												v134 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v130, a0, splat(a1 as u32), a2, v112);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v130, a5, a6, v112, v134);
												v136 = bic_r(v130, v60);
												v137 = any(&v136);
												if v137 {
													v141 = bsl_r(v136, add_r(v112, splat(1u32 as u32)), v112);
													(v111, v112) = (v136, v141);
													continue 'l21;
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
									v115 = bic_r(v103, v60);
									v116 = ((-1i64 as i32) as u32);
									v118 = lda_u64(add64(a5, splat64(600u64 as u64)), v115);
									v123 = add64(a5, add64(v118, cat_w(mul_r(splat(4u32 as u32), a6), R([vdupq_n_u32(0); 1]))));
									v124 = (v116 as i32);
									sta_u32(v123, v115, splat(v124 as u32));
									i35ea26f7c2ef3a52(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v115, a5, a6, splat(v124 as u32));
									break 'b22;
								}
							} else {
								break 'b22;
							}
						}
						v109 = bsl_r(v62, splat(1u32 as u32), v61);
						v42 = v109;
						break 'b5;
					} else {
						v42 = v61;
						break 'b5;
					}
				}
			} else {
				v42 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v40 = i252bd3cf18026c68(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, a1, a2, v21, a4, v26, a6);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

