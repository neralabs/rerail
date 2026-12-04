//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `chains_names_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c8a7da4fa27a040(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v140: u32;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v149: u32;
	let mut v150: R<2>;
	let mut v152: u32;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v175: u32;
	let mut v183: u32;
	let mut v226: R<1>;
	let mut v222: R<2>;
	let mut v230: u64;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v237: u32;
	let mut v241: u32;
	let mut v239: u32;
	let mut v250: u32;
	let mut v242: R<2>;
	let mut v244: u64;
	let mut v247: R<2>;
	let mut v248: R<1>;
	v24 = k;
	v67 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a3 as u64)) as *const u32).read_unaligned();
	v69 = (cx.fp as u64 + 7936);
	v70 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v72 = (cx.fp as u64 + 40960);
	{ let f = [(v72 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v70 as u64) as *mut u8, 176); }
	{ let f = [(v70 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v69 as u64) as *mut u8, 176); }
	v75 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v79 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v89 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(16u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v68) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v24, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v24, v111);
		v113 = bic_r(v24, v112);
		v114 = any(&v113);
		if v114 {
			'b14: {
				v126 = (((v83.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v127 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v69, v126);
				v129 = (((v83.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v130 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v69, v129);
				v131 = fla(cx.fp as u64 + 20480, 16);
				v133 = (((v83.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				v134 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v69, v133);
				v135 = fla(cx.fp as u64 + 24320, 16);
				zro(at((cx.fp as u64 + 24320), iota(0), 16), &v113, 16);
				{ let i = words1(iota(0)); stj_u64(v113, splat64(v134 as u64), |j| (((cx.fp as u64 + 24320)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v138 = fla(cx.fp as u64 + 24328, 16);
				v140 = (((v134.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v113, splat(v140 as u32), |j| (((cx.fp as u64 + 24328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v142 = fla(cx.fp as u64 + 25088, 16);
				cpy(at((cx.fp as u64 + 25088), iota(0), 16), at((cx.fp as u64 + 24320), iota(0), 16), &v113, 16);
				v144 = fla(cx.fp as u64 + 20992, 16);
				cpy(at((cx.fp as u64 + 20992), iota(0), 16), at((cx.fp as u64 + 25088), iota(0), 16), &v113, 16);
				cpy(at((cx.fp as u64 + 20480), iota(0), 16), at((cx.fp as u64 + 20992), iota(0), 16), &v113, 16);
				if v114 {
					v149 = 0u32;
					'l13: loop {
						v150 = fla(cx.fp as u64 + 21760, 24);
						v152 = (((v130.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
						v154 = v152.wrapping_sub(27u32).wrapping_add(v149);
						v155 = fla(cx.fp as u64 + 22528, 24);
						i6b160cc2acb95006(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v130, splat(v154 as u32));
						v157 = fla(cx.fp as u64 + 26624, 24);
						cpy(at((cx.fp as u64 + 22528), iota(0), 24), at((cx.fp as u64 + 26624), iota(0), 24), &v113, 24);
						cpy(at((cx.fp as u64 + 21760), iota(0), 24), at((cx.fp as u64 + 22528), iota(0), 24), &v113, 24);
						v160 = i14f4ed4cb11a3809(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v150);
						v161 = i9936b924d78bad13(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v131, v150, v160);
						v165 = v127.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v149)) as u64)));
						v167 = ceq_r(v161, splat(4294967295u32 as u32));
						v168 = bic_r(v113, v167);
						(((v165 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v168, v161, splat(0u32 as u32)))[last(&v113)] as u32));
						if v114 {
							v175 = v149.wrapping_add(1u32);
							if v114 {
								if ((v175 < 27u32)) {
									v149 = v175;
									continue 'l13;
								} else {
									break 'b14;
								}
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					}
				} else {
					break 'b14;
				}
			}
			'b22: {
				if v114 {
					v183 = 0u32;
					'l21: loop {
						'b29: {
							if ((v183 != 0u32)) {
								if ((v183 != 111u32)) {
									'b34: {
										v222 = fla(cx.fp as u64 + 22016, 24);
										if ((v183 < 111u32)) {
											v237 = v183.wrapping_sub(1u32);
											v241 = v237;
											break 'b34;
										} else {
											v239 = v183.wrapping_sub(2u32);
											v241 = v239;
											break 'b34;
										}
									}
									v242 = fla(cx.fp as u64 + 22784, 24);
									i1d2663e648eaa1c0(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v130, v241);
									v244 = (cx.fp as u64 + 26624);
									cpy(at((cx.fp as u64 + 22784), iota(0), 24), [(v244 as u64); 16], &v113, 24);
									cpy(at((cx.fp as u64 + 22016), iota(0), 24), at((cx.fp as u64 + 22784), iota(0), 24), &v113, 24);
									v247 = i14f4ed4cb11a3809(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v222);
									v248 = i9936b924d78bad13(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v131, v222, v247);
									v226 = v248;
									break 'b29;
								} else {
									v226 = splat(4294967295u32 as u32);
									break 'b29;
								}
							} else {
								v226 = splat(4294967295u32 as u32);
								break 'b29;
							}
						}
						v230 = v127.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(v183)) as u64)));
						v232 = ceq_r(v226, splat(4294967295u32 as u32));
						v233 = bic_r(v113, v232);
						(((v230 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v233, v226, splat(0u32 as u32)))[last(&v113)] as u32));
						if v114 {
							v250 = v183.wrapping_add(1u32);
							if v114 {
								if ((v250 < 156u32)) {
									v183 = v250;
									continue 'l21;
								} else {
									break 'b22;
								}
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					}
				} else {
					break 'b22;
				}
			}
			(((v127.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned(0u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `seq_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c9c1b01c7db8c9a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) {
	let mut v2: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	'b3: {
		v2 = k;
		v21 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v32 = fla(cx.fp as u64 + 4096, 32);
		v34 = clt_r(a1, splat(v21 as u32));
		v35 = bic_r(v2, v34);
		v38 = clt_r(a1, splat(v21.wrapping_add(v23) as u32));
		v39 = bic_r(v35, v38);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla(cx.fp as u64 + 4100, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64 + 4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla(cx.fp as u64 + 4104, 32);
		{ let i = words1(iota(0)); stj_u32(v2, splat(a2 as u32), |j| (((cx.fp as u64 + 4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v47 = fla(cx.fp as u64 + 4108, 32);
		v48 = any(&v35);
		if v48 {
			v50 = sub_r(a1, splat(v21 as u32));
			v53 = bsl_r(v35, bsl_r(v39, sub_r(v50, splat(v23 as u32)), v50), splat(0u32 as u32));
			v56 = v53;
			break 'b3;
		} else {
			v56 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64 + 4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla(cx.fp as u64 + 4112, 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		{ let i = words1(iota(0)); stj_u32(v2, v64, |j| (((cx.fp as u64 + 4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v66 = fla(cx.fp as u64 + 4116, 32);
		if v59 {
			v68 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
			v69 = sub_r(splat(v27 as u32), v68);
			v71 = clt_r(splat(4096u32 as u32), v69);
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v69, splat(4096u32 as u32));
			v76 = v73;
			break 'b9;
		} else {
			v76 = splat(v27 as u32);
			break 'b9;
		}
	}
	{ let i = words1(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64 + 4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla(cx.fp as u64 + 4120, 32);
	v79 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64 + 4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla(cx.fp as u64 + 4124, 32);
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64 + 4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 4096), iota(0), 32), &v2, 32);
	return ;
}

/// `pl_init`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cdb5af35c9e1034(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v2: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v52: u32;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v91: bool;
	let mut v93: u32;
	v2 = k;
	v23 = add_r(a1, splat(0u32 as u32));
	{ let i = words1(v23); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v27 = add_r(a1, splat(8u32 as u32));
	{ let i = words1(v27); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(408u32 as u32));
	{ let i = words1(v31); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v35 = add_r(a1, splat(16u32 as u32));
	{ let i = words1(v35); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v39 = add_r(a1, splat(20u32 as u32));
	{ let i = words1(v39); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(a1, splat(416u32 as u32));
	{ let i = words1(v43); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v47 = add_r(a1, splat(420u32 as u32));
	{ let i = words1(v47); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v52 = 0u32;
	'l1: loop {
		v54 = add_r(add_r(a1, splat(24u32 as u32)), splat(v52 as u32));
		v56 = add64(splat64(a0 as u64), cat_w(v54, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v54); stj_u8(v2, splat(((v52 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v60 = add_r(add_r(a1, splat(88u32 as u32)), splat(v52 as u32));
		{ let i = words1(v60); stj_u8(v2, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v64 = add_r(a1, splat(152u32 as u32));
		v65 = 4u32.wrapping_mul(v52);
		v66 = add_r(v64, splat(v65 as u32));
		{ let i = words1(v66); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = add_r(add_r(a1, splat(424u32 as u32)), splat(v65 as u32));
		{ let i = words1(v71); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v76 = add_r(add_r(a1, splat(680u32 as u32)), splat(v65 as u32));
		{ let i = words1(v76); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v80 = add_r(a1, splat(936u32 as u32));
		v81 = 8u32.wrapping_mul(v52);
		v82 = add_r(v80, splat(v81 as u32));
		{ let i = words1(v82); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v87 = add_r(add_r(a1, splat(1448u32 as u32)), splat(v65 as u32));
		{ let i = words1(v87); stj_u32(v2, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v91 = any(&v2);
		if v91 {
			v93 = v52.wrapping_add(1u32);
			if v91 {
				if ((v93 < 64u32)) {
					v52 = v93;
					continue 'l1;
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

/// `wave_filter_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ce1bb0bad653f0b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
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
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v159: R<2>;
	let mut v163: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: R<1>;
	let mut v179: u32;
	let mut v183: R<1>;
	let mut v185: R<2>;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64 + 7936);
	v59 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64 + 41472);
	{ let f = [(v61 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v59 as u64) as *mut u8, 176); }
	{ let f = [(v59 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
	v64 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(16u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v10, v93);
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
		v104 = and_r(v10, v103);
		v105 = bic_r(v10, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = i073fc0a6411cee88(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, splat64(v119 as u64), splat64(v125 as u64), splat64(v122 as u64), v86, v126, 5u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				'b15: {
					v136 = fla(cx.fp as u64 + 20736, 48);
					v137 = v72.wrapping_add(24u64);
					v138 = (((v137 as u64)) as *const u32).read_unaligned();
					v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v138);
					v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v141);
					v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v147 = fla(cx.fp as u64 + 22272, 48);
					v149 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
					v150 = bic_r(v132, v149);
					v152 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
					v153 = bic_r(v132, v152);
					v154 = orr_r(v150, v153);
					v155 = any(&v154);
					if v155 {
						ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v72, splat64(v139 as u64), splat64(v142 as u64), 8u32, v144, v146);
						v159 = fla(cx.fp as u64 + 27648, 48);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v132, 48);
						break 'b15;
					} else {
						i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v72, v139, v142, 8u32, v144, v146);
						v163 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v163 as u64); 16], &v132, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v132, 48);
				v168 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v168);
				v171 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v172 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v171);
				v173 = (((v123 as u64)) as *const u32).read_unaligned();
				v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v173);
				v175 = (((v137 as u64)) as *const u32).read_unaligned();
				v176 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v175);
				v177 = ia8b3001cecd219f6(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, splat64(v58 as u64), splat64(v119 as u64), splat64(v169 as u64), splat64(v172 as u64), splat64(v174 as u64), splat64(v176 as u64), v136, splat64(v122 as u64), v86, v127, 5u32);
				v179 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v183 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v179 as u32), v86), splat(3u32 as u32))));
				v185 = add64(splat64(v122 as u64), cat_w(v183, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v183); stj_u32(v132, orr_r(splat(1342177280u32 as u32), v177), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ce7857d8cae4efb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v44: u32;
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v159: u32;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v198: u32;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v61, v114);
							if v116 {
								'b28: {
									v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
									v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
									v146 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v115, 176);
									v148 = fla(cx.fp as u64 + 27904, 216);
									v149 = fla(cx.fp as u64 + 34816, 216);
									v150 = (l64(v146)[first(&v115)] as u64);
									v152 = eq64(v146, splat64(v150 as u64));
									v153 = bic_r(v115, v152);
									v154 = any(&v153);
									if v154 {
										i27bc46649d70917d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, v142, v145, true);
										v163 = fla(cx.fp as u64 + 66560, 216);
										cpy(at((cx.fp as u64 + 34816), iota(0), 216), at((cx.fp as u64 + 66560), iota(0), 216), &v115, 216);
										break 'b28;
									} else {
										if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v150, v142, v145, true);
										v167 = fla(cx.fp as u64 + 66560, 216);
										cpy(at((cx.fp as u64 + 34816), iota(0), 216), at((cx.fp as u64 + 66560), iota(0), 216), &v115, 216);
										break 'b28;
									}
								}
								'b35: {
									cpy(at((cx.fp as u64 + 27904), iota(0), 216), at((cx.fp as u64 + 34816), iota(0), 216), &v115, 216);
									v171 = fla(cx.fp as u64 + 41728, 64);
									v172 = v142.wrapping_add(4u64);
									v173 = (((v172 as u64)) as *const u32).read_unaligned();
									v174 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v173 as u32));
									v175 = fla(cx.fp as u64 + 28116, 216);
									v176 = ld_u32(((cx.fp as u64 + 28116)) as *const u8, iota(0), 216);
									v177 = fla(cx.fp as u64 + 43776, 64);
									v178 = (l64(v174)[first(&v115)] as u64);
									v180 = eq64(v174, splat64(v178 as u64));
									v181 = bic_r(v115, v180);
									v182 = any(&v181);
									if v182 {
										i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v174, v176);
										v185 = fla(cx.fp as u64 + 49664, 64);
										cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 49664), iota(0), 64), &v115, 64);
										break 'b35;
									} else {
										i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v178, v176);
										v189 = fla(cx.fp as u64 + 49664, 64);
										cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 49664), iota(0), 64), &v115, 64);
										break 'b35;
									}
								}
								cpy(at((cx.fp as u64 + 41728), iota(0), 64), at((cx.fp as u64 + 43776), iota(0), 64), &v115, 64);
								v193 = (((v172 as u64)) as *const u32).read_unaligned();
								v194 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v193 as u32));
								v195 = fla(cx.fp as u64 + 41740, 64);
								v196 = ld_u32(((cx.fp as u64 + 41740)) as *const u8, iota(0), 64);
								v157 = v196;
								break 'b27;
							} else {
								v157 = splat(v44 as u32);
								break 'b27;
							}
						}
						v159 = (words1(bsl_r(v137, splat(0u32 as u32), v157))[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v159);
						if v62 {
							v198 = v85.wrapping_add(1u32);
							if v62 {
								if ((v198 < v47)) {
									v85 = v198;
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

/// `probe_of_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cf3cb6f1fddceb9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<2>, a5: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 6912, 368);
	v8 = fla(cx.fp as u64 + 18688, 368);
	i3c5fed7401b6b61e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
	v10 = fla(cx.fp as u64 + 60416, 368);
	cpy(at((cx.fp as u64 + 18688), iota(0), 368), at((cx.fp as u64 + 60416), iota(0), 368), &v0, 368);
	cpy(at((cx.fp as u64 + 6912), iota(0), 368), at((cx.fp as u64 + 18688), iota(0), 368), &v0, 368);
	v13 = fla(cx.fp as u64 + 7216, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a5, |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 7088, 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7208, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 7192, 368);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 7200, 368);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 30720, 368);
	cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v0, 368);
	return ;
}

/// `consolidate_enc_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cf4a807ae184c00(cx: Cx) {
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i83ae1e8ab607a4f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d129028b4e3d9df(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<2>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	'b3: {
		v3 = k;
		v18 = lo::<1, 2>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 1])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d3174c0bb78b21b(cx: Cx) {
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i0041cb5631fdf9c6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `drop_parts_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d35d80c5d25816e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d39b75a7f239b1e(cx: Cx) {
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i397f9b84fcbb8242(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_net`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d3fc037d43fe222(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(608u64 as u64)), v1);
			v18 = lda_u32(add64(a0, add64(v12, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v1);
			v19 = i7af9284bd8e46d9c(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v18);
			v23 = v19;
			break 'b3;
		} else {
			v21 = i779acf4345e9dbbd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `probe_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d7c67e2ec09bb5a(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v12: R<1>;
	let mut v31: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: u64;
	let mut v85: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v96: u64;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: bool;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v149: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v151: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: u32;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v152: R<1>;
	let mut v228: u32;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v233: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v185: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v240: bool;
	let mut v248: u32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v268: u64;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v242: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v284: R<1>;
	let mut v299: bool;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v301: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v364: bool;
	let mut v324: bool;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v366: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v376: u32;
	let mut v377: R<2>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v385: u32;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v393: bool;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: u32;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<2>;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v402: u32;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v395: R<1>;
	let mut v467: R<2>;
	let mut v469: u64;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v482: R<1>;
	let mut v410: R<2>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v417: u64;
	let mut v424: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: u64;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v428: R<1>;
	let mut v432: u32;
	let mut v433: u32;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v503: R<2>;
	let mut v507: R<2>;
	let mut v520: bool;
	let mut v511: R<2>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v530: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v522: R<1>;
	let mut v441: R<1>;
	let mut v538: u32;
	let mut v539: R<2>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v547: u32;
	let mut v549: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v555: bool;
	let mut v564: u32;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v557: R<1>;
	let mut v572: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v579: u64;
	let mut v586: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: bool;
	let mut v590: R<1>;
	let mut v595: R<1>;
	let mut v611: u32;
	let mut v604: R<2>;
	let mut v597: R<2>;
	let mut v598: u32;
	let mut v605: R<2>;
	let mut v606: u32;
	let mut v607: R<2>;
	let mut v609: R<1>;
	let mut v627: R<1>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v602: R<2>;
	let mut v617: u32;
	let mut v620: u32;
	v12 = k;
	v31 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v33, v34, v35) = (v12, splat(v31 as u32), splat(0u32 as u32));
	'l1: loop {
		v36 = any(&v33);
		if v36 {
			v39 = cne_r(v34, splat(4294967295u32 as u32));
			v40 = and_r(v33, v39);
			v41 = any(&v40);
			if v41 {
				'b8: {
					v44 = fla(cx.fp as u64 + 768, 80);
					v45 = fla(cx.fp as u64 + 3328, 80);
					v47 = splat(if ((a0 == a0)) { u32::MAX } else { 0 });
					v48 = bic_r(v40, v47);
					v49 = any(&v48);
					if v49 {
						id71e5632ebc0cf52(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v40, splat64(a0 as u64), v34);
						v53 = fla(cx.fp as u64 + 17920, 80);
						cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v40, 80);
						break 'b8;
					} else {
						ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v40, a0, v34);
						v57 = fla(cx.fp as u64 + 17920, 80);
						cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v40, 80);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 768), iota(0), 80), at((cx.fp as u64 + 3328), iota(0), 80), &v40, 80);
				v61 = fla(cx.fp as u64 + 816, 80);
				v62 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
				v63 = fla(cx.fp as u64 + 812, 80);
				v64 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
				v65 = sub_r(v62, v64);
				v66 = fla(cx.fp as u64 + 820, 80);
				v67 = ld_u32(((cx.fp as u64 + 820)) as *const u8, iota(0), 80);
				v68 = bsl_r(v40, v67, v34);
				v69 = a0.wrapping_add(184u64);
				{ let f = at((cx.fp as u64 + 768), iota(0), 80); core::ptr::copy(f[first(&v40)] as *const u8, (v69 as u64) as *mut u8, 80); }
				v72 = ceq_r(v65, splat(0u32 as u32));
				v73 = and_r(v40, v72);
				v74 = bic_r(v40, v73);
				v75 = any(&v74);
				if v75 {
					'b15: {
						v77 = fla(cx.fp as u64 + 832, 80);
						v78 = cne_r(ld_u8(((cx.fp as u64 + 832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v79 = v78;
						v80 = and_r(v74, v79);
						v81 = any(&v80);
						if v81 {
							'b16: {
								v84 = a0.wrapping_add(304u64);
								v85 = (((v84 as u64)) as *const u32).read_unaligned();
								if ((v85 != 0u32)) {
									v94 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
									v96 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v104 = lda_u64(add64(v94, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v96.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v80);
									v107 = v104;
									break 'b16;
								} else {
									v107 = splat64(0u64 as u64);
									break 'b16;
								}
							}
							v109 = eq64(v107, splat64(0u64 as u64));
							v110 = and_r(v80, v109);
							v112 = bsl_r(v110, add_r(v35, v65), v35);
							v113 = orr_r(v73, v110);
							v114 = bic_r(v80, v113);
							v115 = any(&v114);
							if v115 {
								v117 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
								v119 = lda_u32(add64(v117, splat64(632u64 as u64)), v114);
								v121 = v107;
								v128 = mul64(shr64(add64(add64(v121, mul64(splat64(4u64 as u64), add64(cat_w(v119, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v129 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
								v130 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v114, splat64(a0 as u64), 0u32);
								v143 = lda_u32(add64(v129, add64(v107, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v130, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v119)), R([vdupq_n_u32(0); 1])))), v114);
								(v146, v147, v148) = (v114, v143, v112);
								'l23: loop {
									'b31: {
										v149 = any(&v146);
										if v149 {
											v155 = cne_r(v147, splat(0u32 as u32));
											v156 = and_r(v146, v155);
											v157 = any(&v156);
											if v157 {
												'b38: {
													v160 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
													v162 = sub_r(add_r(v160, v147), splat(1u32 as u32));
													v163 = (((v84 as u64)) as *const u32).read_unaligned();
													v164 = ibd55144183a5d8d4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v156, splat64(a0 as u64), v44, v162, splat(v163 as u32));
													v165 = ceq_r(v164, splat((0i64 as i32) as u32));
													v166 = v165;
													v167 = and_r(v156, v166);
													v168 = any(&v167);
													if v168 {
														v171 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
														v174 = ia0a77de13a1ba987(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v167, splat64(a0 as u64), v44, sub_r(add_r(v171, v147), splat(1u32 as u32)));
														v176 = bsl_r(v167, ceq_r(v174, R([vdupq_n_u32(0); 1])), v165);
														v179 = v176;
														break 'b38;
													} else {
														v179 = v165;
														break 'b38;
													}
												}
												v180 = v179;
												v181 = and_r(v156, v180);
												v183 = bsl_r(v181, add_r(v148, splat(1u32 as u32)), v148);
												if v157 {
													v185 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
													v192 = lda_u32(add64(v185, add64(v128, cat_w(mul_r(splat(4u32 as u32), sub_r(v147, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v156);
													v193 = bsl_r(v156, v192, v147);
													(v146, v147, v148) = (v156, v193, v183);
													continue 'l23;
												} else {
													v151 = v183;
													break 'b31;
												}
											} else {
												v151 = v148;
												break 'b31;
											}
										} else {
											v151 = v148;
											break 'b31;
										}
									}
									v152 = orr_r(v113, v114);
									(v89, v90) = (v152, v151);
									break 'b15;
								}
							} else {
								(v89, v90) = (v113, v112);
								break 'b15;
							}
						} else {
							(v89, v90) = (v73, v35);
							break 'b15;
						}
					}
					v91 = bic_r(v74, v89);
					v92 = any(&v91);
					if v92 {
						'b24: {
							v196 = a0.wrapping_add(304u64);
							v197 = (((v196 as u64)) as *const u32).read_unaligned();
							v198 = (v197 != 0u32);
							if v198 {
								v201 = id23370e646be1383(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v91, splat64(a0 as u64), v34);
								v203 = bsl_r(v91, ceq_r(v201, R([vdupq_n_u32(0); 1])), splat(if v198 { u32::MAX } else { 0 }));
								v206 = v203;
								break 'b24;
							} else {
								v206 = splat(if v198 { u32::MAX } else { 0 });
								break 'b24;
							}
						}
						v207 = v206;
						v208 = and_r(v91, v207);
						v209 = orr_r(v89, v208);
						v210 = bic_r(v91, v209);
						v211 = any(&v210);
						if v211 {
							v213 = ie61ab93cb6b5aa1e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v210, splat64(a0 as u64), v44);
							v214 = v213;
							v215 = and_r(v210, v214);
							v216 = a0.wrapping_add(332u64);
							v217 = (((base_on(&v215, (v216 as u64)) as u64)) as *const u32).read_unaligned();
							v218 = a0.wrapping_add(328u64);
							v219 = (((base_on(&v215, (v218 as u64)) as u64)) as *const u32).read_unaligned();
							v222 = bsl_r(v215, add_r(v90, splat(v217.wrapping_sub(v219) as u32)), v90);
							v223 = orr_r(v209, v215);
							v224 = bic_r(v210, v223);
							v225 = any(&v224);
							if v225 {
								v228 = (((v196 as u64)) as *const u32).read_unaligned();
								if ((v228 == 0u32)) {
									v233 = bsl_r(v224, add_r(v222, v65), v222);
									(v33, v34, v35) = (v40, v68, v233);
									continue 'l1;
								} else {
									if v225 {
										(v238, v239) = (v224, splat(0u32 as u32));
										'l43: loop {
											'b48: {
												v240 = any(&v238);
												if v240 {
													'b49: {
														v248 = (((v196 as u64)) as *const u32).read_unaligned();
														v249 = clt_r(v239, splat(v248 as u32));
														v250 = v249;
														v251 = and_r(v238, v250);
														v252 = fla(cx.fp as u64 + 824, 80);
														v253 = ld_u32(((cx.fp as u64 + 824)) as *const u8, iota(0), 80);
														v255 = and_r(v249, clt_r(v239, v253));
														v256 = v255;
														v257 = and_r(v238, v256);
														v258 = any(&v257);
														if v258 {
															v261 = fla(cx.fp as u64 + 792, 80);
															v262 = ld_u64(((cx.fp as u64 + 792)) as *const u8, iota(0), 80);
															v265 = lda_u8(add64(v262, cat_w(v239, R([vdupq_n_u32(0); 1]))), v257);
															v266 = v265;
															v268 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v275 = bsl_r(v257, ceq_r(v266, and_r((lo::<1, 2>(shrv64(splat64(v268 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v239), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v255);
															v278 = v275;
															break 'b49;
														} else {
															v278 = v255;
															break 'b49;
														}
													}
													v279 = v278;
													v280 = and_r(v238, v279);
													v281 = any(&v280);
													if v281 {
														v284 = bsl_r(v280, add_r(v239, splat(1u32 as u32)), v239);
														(v238, v239) = (v280, v284);
														continue 'l43;
													} else {
														break 'b48;
													}
												} else {
													break 'b48;
												}
											}
											'b55: {
												v242 = (((v196 as u64)) as *const u32).read_unaligned();
												v244 = ceq_r(v239, splat(v242 as u32));
												v245 = and_r(v224, v244);
												v246 = any(&v245);
												if v246 {
													v287 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
													v288 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
													(v296, v297, v298) = (v245, v287, v288);
													'l54: loop {
														'b62: {
															v299 = any(&v296);
															if v299 {
																v304 = clt_r(v297, v298);
																v305 = and_r(v296, v304);
																v306 = any(&v305);
																if v306 {
																	v310 = R(core::array::from_fn(|r| vshlq_u32(add_r(v297, v298).0[r], vdupq_n_s32(-1))));
																	v311 = ibd55144183a5d8d4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v305, splat64(a0 as u64), v44, v310, v239);
																	v313 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v311.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v314 = and_r(v305, v313);
																	v315 = bic_r(v305, v313);
																	v317 = bsl_r(v314, add_r(v310, splat(1u32 as u32)), v297);
																	v318 = bsl_r(v315, v310, v298);
																	(v296, v297, v298) = (v305, v317, v318);
																	continue 'l54;
																} else {
																	break 'b62;
																}
															} else {
																break 'b62;
															}
														}
														v301 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
														(v321, v322, v323) = (v245, v297, v301);
														'l64: loop {
															'b74: {
																v324 = any(&v321);
																if v324 {
																	v332 = clt_r(v322, v323);
																	v333 = and_r(v321, v332);
																	v334 = any(&v333);
																	if v334 {
																		v338 = R(core::array::from_fn(|r| vshlq_u32(add_r(v322, v323).0[r], vdupq_n_s32(-1))));
																		v339 = ibd55144183a5d8d4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v333, splat64(a0 as u64), v44, v338, v239);
																		v341 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v339.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v342 = and_r(v333, v341);
																		v343 = bic_r(v333, v341);
																		v345 = bsl_r(v342, add_r(v338, splat(1u32 as u32)), v322);
																		v346 = bsl_r(v343, v338, v323);
																		(v321, v322, v323) = (v333, v345, v346);
																		continue 'l64;
																	} else {
																		break 'b74;
																	}
																} else {
																	break 'b74;
																}
															}
															v328 = bsl_r(v245, add_r(v222, sub_r(v322, v297)), v222);
															v329 = orr_r(v223, v245);
															(v291, v292) = (v329, v328);
															break 'b55;
														}
													}
												} else {
													(v291, v292) = (v223, v222);
													break 'b55;
												}
											}
											v293 = bic_r(v224, v291);
											v294 = any(&v293);
											if v294 {
												v349 = fla(cx.fp as u64 + 9216, 80);
												cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v293, 80);
												v351 = fla(cx.fp as u64 + 9280, 80);
												v352 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
												v353 = v352;
												v354 = bic_r(v293, v353);
												v355 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
												v357 = lda_u32(add64(v355, splat64(36u64 as u64)), v354);
												v358 = bsl_r(v354, v357, splat(0u32 as u32));
												(v361, v362, v363) = (v293, splat(0u32 as u32), splat(4294967295u32 as u32));
												'l63: loop {
													'b71: {
														v364 = any(&v361);
														if v364 {
															v368 = clt_r(v362, v358);
															v371 = and_r(v368, ceq_r(v363, splat(4294967295u32 as u32)));
															v372 = and_r(v361, v371);
															v373 = any(&v372);
															if v373 {
																v376 = (words1(v362)[first(&v372)] as u32);
																v377 = i7bef509ecefe9894(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v372, v44, v376);
																v379 = lda_u32(add64(v377, splat64(4u64 as u64)), v372);
																v380 = ceq_r(v379, splat(2u32 as u32));
																v381 = v380;
																v382 = and_r(v372, v381);
																v384 = lda_u32(add64(v377, splat64(0u64 as u64)), v382);
																v385 = (((base_on(&v382, (v196 as u64)) as u64)) as *const u32).read_unaligned();
																v387 = and_r(v380, cge_r(v384, splat(v385 as u32)));
																(v390, v391, v392) = (v372, splat(0u32 as u32), v387);
																'l75: loop {
																	'b84: {
																		v393 = any(&v390);
																		if v393 {
																			v402 = (((v196 as u64)) as *const u32).read_unaligned();
																			v405 = and_r(clt_r(v391, splat(v402 as u32)), v392);
																			v406 = and_r(v390, v405);
																			v407 = any(&v406);
																			if v407 {
																				v410 = add64(v377, splat64(8u64 as u64));
																				v414 = lda_u16(add64(v410, cat_w(mul_r(splat(2u32 as u32), v391), R([vdupq_n_u32(0); 1]))), v406);
																				v415 = v414;
																				v417 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v424 = bsl_r(v406, ceq_r(v415, and_r((lo::<1, 2>(shrv64(splat64(v417 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v391), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v392);
																				if v407 {
																					v428 = bsl_r(v406, add_r(v391, splat(1u32 as u32)), v391);
																					(v390, v391, v392) = (v406, v428, v424);
																					continue 'l75;
																				} else {
																					v395 = v424;
																					break 'b84;
																				}
																			} else {
																				v395 = v392;
																				break 'b84;
																			}
																		} else {
																			v395 = v392;
																			break 'b84;
																		}
																	}
																	'b95: {
																		v397 = ceq_r(v395, R([vdupq_n_u32(0); 1]));
																		v398 = and_r(v372, v397);
																		v399 = bic_r(v372, v398);
																		v400 = any(&v399);
																		if v400 {
																			i11fa6c5054427aaa(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v399, splat64(a0 as u64), v377);
																			v432 = (((v216 as u64)) as *const u32).read_unaligned();
																			v433 = (((v218 as u64)) as *const u32).read_unaligned();
																			v435 = bsl_r(v399, splat(v432.wrapping_sub(v433) as u32), v363);
																			v438 = v435;
																			break 'b95;
																		} else {
																			v438 = v363;
																			break 'b95;
																		}
																	}
																	if v373 {
																		v441 = bsl_r(v372, add_r(v362, splat(1u32 as u32)), v362);
																		(v361, v362, v363) = (v372, v441, v438);
																		continue 'l63;
																	} else {
																		v366 = v438;
																		break 'b71;
																	}
																}
															} else {
																v366 = v363;
																break 'b71;
															}
														} else {
															v366 = v363;
															break 'b71;
														}
													}
													if v294 {
														'b87: {
															v444 = ceq_r(v366, splat(4294967295u32 as u32));
															v445 = v444;
															v446 = and_r(v293, v445);
															v447 = (((base_on(&v446, (v196 as u64)) as u64)) as *const u32).read_unaligned();
															v449 = and_r(v444, splat(if ((v447 == 1u32)) { u32::MAX } else { 0 }));
															v450 = v449;
															v451 = and_r(v293, v450);
															v452 = fla(cx.fp as u64 + 800, 80);
															v453 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
															v455 = and_r(v449, ne64(v453, splat64(0u64 as u64)));
															v456 = v455;
															v457 = and_r(v293, v456);
															v458 = fla(cx.fp as u64 + 808, 80);
															v459 = ld_u32(((cx.fp as u64 + 808)) as *const u8, iota(0), 80);
															v462 = and_r(v455, cne_r(v459, splat(2u32 as u32)));
															v463 = and_r(v293, v462);
															v464 = any(&v463);
															if v464 {
																v467 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
																v469 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v473 = ia90afb1970d08ac2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v463, v467, splat(((((v469.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
																v475 = v473;
																v477 = ne64(v475, splat64(0u64 as u64));
																v478 = and_r(v463, v477);
																v479 = any(&v478);
																if v479 {
																	'b96: {
																		v492 = fla(cx.fp as u64 + 7168, 8);
																		v493 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v478, splat64(a0 as u64), 0u32);
																		v494 = fla(cx.fp as u64 + 7424, 8);
																		v495 = (l64(v475)[first(&v478)] as u64);
																		v497 = eq64(v475, splat64(v495 as u64));
																		v498 = bic_r(v478, v497);
																		v499 = any(&v498);
																		if v499 {
																			i4920286b7489c03d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v478, v475, v493);
																			v503 = fla(cx.fp as u64 + 10752, 8);
																			cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v478, 8);
																			break 'b96;
																		} else {
																			i13dea87c4066182e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v478, v495, v493);
																			v507 = fla(cx.fp as u64 + 10752, 8);
																			cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v478, 8);
																			break 'b96;
																		}
																	}
																	cpy(at((cx.fp as u64 + 7168), iota(0), 8), at((cx.fp as u64 + 7424), iota(0), 8), &v478, 8);
																	v511 = fla(cx.fp as u64 + 7172, 8);
																	v512 = ld_u32(((cx.fp as u64 + 7172)) as *const u8, iota(0), 8);
																	v513 = ld_u32(((cx.fp as u64 + 7168)) as *const u8, iota(0), 8);
																	v515 = bsl_r(v478, sub_r(v512, v513), v366);
																	v482 = v515;
																	break 'b87;
																} else {
																	v482 = v366;
																	break 'b87;
																}
															} else {
																v482 = v366;
																break 'b87;
															}
														}
														cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v293, 80);
														v484 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v485 = v484;
														v486 = bic_r(v293, v485);
														v487 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
														v489 = lda_u32(add64(v487, splat64(36u64 as u64)), v486);
														v490 = bsl_r(v486, v489, splat(0u32 as u32));
														(v517, v518, v519) = (v293, splat(0u32 as u32), v482);
														'l94: loop {
															'b103: {
																v520 = any(&v517);
																if v520 {
																	v530 = clt_r(v518, v490);
																	v533 = and_r(v530, ceq_r(v519, splat(4294967295u32 as u32)));
																	v534 = and_r(v517, v533);
																	v535 = any(&v534);
																	if v535 {
																		v538 = (words1(v518)[first(&v534)] as u32);
																		v539 = i7bef509ecefe9894(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v534, v44, v538);
																		v541 = lda_u32(add64(v539, splat64(4u64 as u64)), v534);
																		v542 = ceq_r(v541, splat(0u32 as u32));
																		v543 = v542;
																		v544 = and_r(v534, v543);
																		v546 = lda_u32(add64(v539, splat64(0u64 as u64)), v544);
																		v547 = (((base_on(&v544, (v196 as u64)) as u64)) as *const u32).read_unaligned();
																		v549 = and_r(v542, ceq_r(v546, splat(v547 as u32)));
																		(v552, v553, v554) = (v534, splat(0u32 as u32), v549);
																		'l104: loop {
																			'b109: {
																				v555 = any(&v552);
																				if v555 {
																					v564 = (((v196 as u64)) as *const u32).read_unaligned();
																					v567 = and_r(clt_r(v553, splat(v564 as u32)), v554);
																					v568 = and_r(v552, v567);
																					v569 = any(&v568);
																					if v569 {
																						v572 = add64(v539, splat64(8u64 as u64));
																						v576 = lda_u16(add64(v572, cat_w(mul_r(splat(2u32 as u32), v553), R([vdupq_n_u32(0); 1]))), v568);
																						v577 = v576;
																						v579 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v586 = bsl_r(v568, ceq_r(v577, and_r((lo::<1, 2>(shrv64(splat64(v579 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v553), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v554);
																						if v569 {
																							v590 = bsl_r(v568, add_r(v553, splat(1u32 as u32)), v553);
																							(v552, v553, v554) = (v568, v590, v586);
																							continue 'l104;
																						} else {
																							v557 = v586;
																							break 'b109;
																						}
																					} else {
																						v557 = v554;
																						break 'b109;
																					}
																				} else {
																					v557 = v554;
																					break 'b109;
																				}
																			}
																			'b116: {
																				v559 = ceq_r(v557, R([vdupq_n_u32(0); 1]));
																				v560 = and_r(v534, v559);
																				v561 = bic_r(v534, v560);
																				v562 = any(&v561);
																				if v562 {
																					'b119: {
																						if v562 {
																							v611 = (((v196 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v611)) {
																								(v597, v598) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l122: loop {
																									v599 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																									v600 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v561, splat64(a0 as u64), v598);
																									v602 = i03329aa79067c3ab(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v561, v599, 0u32, v597, v600);
																									if v562 {
																										v617 = v598.wrapping_add(1u32);
																										if v562 {
																											v620 = (((v196 as u64)) as *const u32).read_unaligned();
																											if ((v617 < v620)) {
																												(v597, v598) = (v602, v617);
																												continue 'l122;
																											} else {
																												v604 = v602;
																												break 'b119;
																											}
																										} else {
																											v604 = v602;
																											break 'b119;
																										}
																									} else {
																										v604 = v602;
																										break 'b119;
																									}
																								}
																							} else {
																								v604 = splat64(2611923443488327891u64 as u64);
																								break 'b119;
																							}
																						} else {
																							v604 = splat64(2611923443488327891u64 as u64);
																							break 'b119;
																						}
																					}
																					v605 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																					v606 = (words1(v518)[first(&v561)] as u32);
																					v607 = i647d65eeae57c84d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v561, v605, 0u32, v606, v604);
																					v609 = bsl_r(v561, (lo::<1, 2>(v607)), v519);
																					v595 = v609;
																					break 'b116;
																				} else {
																					v595 = v519;
																					break 'b116;
																				}
																			}
																			if v535 {
																				v627 = bsl_r(v534, add_r(v518, splat(1u32 as u32)), v518);
																				(v517, v518, v519) = (v534, v627, v595);
																				continue 'l94;
																			} else {
																				v522 = v595;
																				break 'b103;
																			}
																		}
																	} else {
																		v522 = v519;
																		break 'b103;
																	}
																} else {
																	v522 = v519;
																	break 'b103;
																}
															}
															v524 = ceq_r(v522, splat(4294967295u32 as u32));
															v525 = bic_r(v293, v524);
															v528 = bsl_r(v293, add_r(v292, bsl_r(v525, v522, v65)), v292);
															(v33, v34, v35) = (v40, v68, v528);
															continue 'l1;
														}
													} else {
														(v33, v34, v35) = (v40, v68, v292);
														continue 'l1;
													}
												}
											} else {
												(v33, v34, v35) = (v40, v68, v292);
												continue 'l1;
											}
										}
									} else {
										(v33, v34, v35) = (v40, v68, v222);
										continue 'l1;
									}
								}
							} else {
								(v33, v34, v35) = (v40, v68, v222);
								continue 'l1;
							}
						} else {
							(v33, v34, v35) = (v40, v68, v90);
							continue 'l1;
						}
					} else {
						(v33, v34, v35) = (v40, v68, v90);
						continue 'l1;
					}
				} else {
					(v33, v34, v35) = (v40, v68, v35);
					continue 'l1;
				}
			} else {
				return v35;
			}
		} else {
			return v35;
		}
	}
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2da819d222785389(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v27: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v27 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla(cx.fp as u64 + 8960, 368);
			v20 = fla(cx.fp as u64 + 20736, 368);
			i1969e2bf190b1530(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, a0, v15, 0u32, a1, 1u32, a2);
			v22 = fla(cx.fp as u64 + 64512, 368);
			cpy(at((cx.fp as u64 + 20736), iota(0), 368), at((cx.fp as u64 + 64512), iota(0), 368), &v1, 368);
			cpy(at((cx.fp as u64 + 8960), iota(0), 368), at((cx.fp as u64 + 20736), iota(0), 368), &v1, 368);
			v25 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, v19);
			(v29, v30, v31, v32, v33) = (v1, v25, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v34 = any(&v29);
				if v34 {
					v37 = cne_r(v30, splat(4294967295u32 as u32));
					v38 = and_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						'b11: {
							v42 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, a0, v15, v30, 2u32);
							v43 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, a0, v15, v30, 3u32);
							v44 = (!a3);
							if v44 {
								v47 = lt64s(a4, v42);
								v48 = eq64(a4, v42);
								v53 = bsl_r(v38, ceq_r(orr_r(v47, and_r(v48, lt64s(a5, v43))), R([vdupq_n_u32(0); 1])), splat(if v44 { u32::MAX } else { 0 }));
								v56 = v53;
								break 'b11;
							} else {
								v56 = splat(if v44 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v57 = v56;
							v58 = and_r(v38, v57);
							v59 = bic_r(v38, v58);
							v60 = any(&v59);
							if v60 {
								'b17: {
									v62 = ceq_r(v31, splat(4294967295u32 as u32));
									v63 = v62;
									v64 = bic_r(v59, v63);
									v65 = any(&v64);
									if v65 {
										v72 = lt64s(v42, v32);
										v73 = eq64(v42, v32);
										v77 = bsl_r(v64, orr_r(v72, and_r(v73, lt64s(v43, v33))), v62);
										v80 = v77;
										break 'b17;
									} else {
										v80 = v62;
										break 'b17;
									}
								}
								v81 = v80;
								v82 = and_r(v59, v81);
								v83 = bsl_r(v82, v30, v31);
								v84 = bsl_w(v82, v42, v32);
								v85 = bsl_w(v82, v43, v33);
								(v68, v69, v70) = (v83, v84, v85);
								break 'b16;
							} else {
								(v68, v69, v70) = (v31, v32, v33);
								break 'b16;
							}
						}
						if v39 {
							v87 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, v19);
							v88 = bsl_r(v38, v87, v30);
							(v29, v30, v31, v32, v33) = (v38, v88, v68, v69, v70);
							continue 'l4;
						} else {
							v27 = v68;
							break 'b3;
						}
					} else {
						v27 = v31;
						break 'b3;
					}
				} else {
					v27 = v31;
					break 'b3;
				}
			}
		}
	}
	return v27;
}

/// `wv_hole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dcc18cbdc18e482(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v47: R<1>;
	v1 = k;
	v9 = (l64(a0)[first(&v1)] as u64);
	v11 = eq64(a0, splat64(v9 as u64));
	v12 = bic_r(v1, v11);
	v13 = any(&v12);
	if v13 {
		v15 = add64(a0, splat64(324u64 as u64));
		v16 = lda_u32(v15, v1);
		v17 = lda_u32(v15, v1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v17, a1), splat(0u32 as u32))));
		(v25, v26) = (v1, splat(0u32 as u32));
		'l3: loop {
			v27 = any(&v25);
			if v27 {
				v30 = clt_r(v26, v16);
				v31 = and_r(v25, v30);
				v32 = any(&v31);
				if v32 {
					v38 = add64(a0, cat_w(add_r(v21, mul_r(splat(4u32 as u32), v26)), R([vdupq_n_u32(0); 1])));
					v40 = ceq_r(v26, splat(0u32 as u32));
					v41 = bic_r(v31, v40);
					sta_u32(v38, v31, bsl_r(v41, splat(0u32 as u32), splat(4294967295u32 as u32)));
					if v32 {
						v47 = bsl_r(v31, add_r(v26, splat(1u32 as u32)), v26);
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
		i45af0541dc1e0650(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1);
		return ;
	}
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dfcace1e4d12baf(cx: Cx) {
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
	i3bf637f767ed5c55(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

