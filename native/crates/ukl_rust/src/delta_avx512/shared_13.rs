//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `delta_begin_runs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dda5a281d7e32d9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v25: R<1>;
	let mut v40: u32;
	let mut v42: u32;
	let mut v52: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v59: u64;
	let mut v60: bool;
	let mut v81: u64;
	let mut v87: u8;
	let mut v92: u64;
	let mut v97: u32;
	let mut v93: bool;
	let mut v98: u64;
	let mut v104: u64;
	let mut v106: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v114: u64;
	let mut v117: u64;
	let mut v115: u64;
	let mut v120: u64;
	let mut v124: u64;
	let mut v130: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: bool;
	let mut v148: bool;
	let mut v151: bool;
	let mut v155: u64;
	let mut v159: u64;
	let mut v169: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v143: u64;
	let mut v182: u32;
	let mut v184: u32;
	let mut v215: u32;
	let mut v211: u64;
	v25 = k;
	v40 = ic8f2c59594f49a95(cx, fp.wrapping_add(2560), v25, a0, a1);
	v42 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(810440018u32);
	(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v40);
	(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	v52 = 1103u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	(v54, v55) = (0u32, v52);
	'l1: loop {
		'b4: {
			v59 = a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(v54)) as u64)));
			v60 = (v54 < v42);
			if v60 {
				v81 = v55;
				break 'b4;
			} else {
				v81 = 0u64;
				break 'b4;
			}
		}
		'b9: {
			(((v59 as u64)) as *mut u64).write_unaligned(v81);
			if v60 {
				'b10: {
					v87 = (((a0.wrapping_add(((376u32.wrapping_add(v54) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v87 as u32)) == 1u32)) {
						v97 = 8u32;
						break 'b10;
					} else {
						v97 = 4u32;
						break 'b10;
					}
				}
				v98 = (v97 as u64);
				v104 = v55.wrapping_add(v98.wrapping_mul(((v40 as u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v92 = v104;
				break 'b9;
			} else {
				v92 = v55;
				break 'b9;
			}
		}
		'b15: {
			v93 = any(&v25);
			if v93 {
				v106 = v54.wrapping_add(1u32);
				if v93 {
					if ((v106 < 16u32)) {
						(v54, v55) = (v106, v92);
						continue 'l1;
					} else {
						break 'b15;
					}
				} else {
					break 'b15;
				}
			} else {
				break 'b15;
			}
		}
		'b21: {
			(((a0.wrapping_add(600u64) as u64)) as *mut u64).write_unaligned(v92);
			v64 = (v40 as u64);
			v65 = 4u64.wrapping_mul(v64);
			v69 = v92.wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			(((a0.wrapping_add(608u64) as u64)) as *mut u64).write_unaligned(v69);
			v75 = v69.wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			v76 = 2u64.wrapping_mul(v64);
			if ((16u64 < v76)) {
				v114 = 16u64;
				'l20: loop {
					v115 = v114.wrapping_mul(2u64);
					if v93 {
						if ((v115 < v76)) {
							v114 = v115;
							continue 'l20;
						} else {
							v117 = v115;
							break 'b21;
						}
					} else {
						v117 = v115;
						break 'b21;
					}
				}
			} else {
				v117 = 16u64;
				break 'b21;
			}
		}
		(((a0.wrapping_add(616u64) as u64)) as *mut u64).write_unaligned(v75);
		v120 = 4u64.wrapping_mul(v117);
		v124 = v75.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(((a0.wrapping_add(624u64) as u64)) as *mut u64).write_unaligned(v124);
		v130 = v124.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(v139, v140) = (0u32, v130);
		'l24: loop {
			'b29: {
				v141 = (v139 < v42);
				if v141 {
					v148 = ifaaa957d47d31b6d(cx, fp.wrapping_add(2560), v25, a0, v139);
					v151 = v148;
					break 'b29;
				} else {
					v151 = v141;
					break 'b29;
				}
			}
			'b32: {
				v155 = a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v139)) as u64)));
				if v151 {
					v159 = v140;
					break 'b32;
				} else {
					v159 = 0u64;
					break 'b32;
				}
			}
			'b35: {
				(((v155 as u64)) as *mut u64).write_unaligned(v159);
				if v151 {
					v169 = v140.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
					v172 = v169;
					break 'b35;
				} else {
					v172 = v140;
					break 'b35;
				}
			}
			'b40: {
				if v93 {
					v174 = v139.wrapping_add(1u32);
					if v93 {
						if ((v174 < 16u32)) {
							(v139, v140) = (v174, v172);
							continue 'l24;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				} else {
					break 'b40;
				}
			}
			v143 = a0.wrapping_add(632u64);
			(((v143 as u64)) as *mut u32).write_unaligned(((v117.wrapping_sub(1u64) as u32)));
			v182 = 0u32;
			'l43: loop {
				'b48: {
					v184 = 776u32.wrapping_add(16u32.wrapping_mul(v182));
					(((a0.wrapping_add(((v184 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v184.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v184.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v184.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					if v93 {
						v215 = v182.wrapping_add(1u32);
						if v93 {
							if ((v215 < 16u32)) {
								v182 = v215;
								continue 'l43;
							} else {
								break 'b48;
							}
						} else {
							break 'b48;
						}
					} else {
						break 'b48;
					}
				}
				(((a0.wrapping_add(636u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(640u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(644u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(1032u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(1036u64) as u64)) as *mut u32).write_unaligned(0u32);
				v211 = a0.wrapping_add(320u64);
				(((v211 as u64)) as *mut u64).write_unaligned(v172.wrapping_sub(320u64));
				return ;
			}
		}
	}
}

/// `wv_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2decdee209bdb73b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u64, a5: u64) {
	let mut v0: R<1>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v29: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u64;
	v0 = k;
	v15 = 8u32.wrapping_mul(a2);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = i69bb0c54529c180e(cx, fp.wrapping_add(23552), v0, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = i69bb0c54529c180e(cx, fp.wrapping_add(23552), v0, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = i69bb0c54529c180e(cx, fp.wrapping_add(23552), v0, a0, ((v55 as u32)));
	v58 = (fp as u64).wrapping_add(6656);
	v59 = (fp as u64).wrapping_add(31232);
	i40bbc47f24c8e354(cx, fp.wrapping_add(23552), v0, v23, v29, v37, v43, v49, v57, a3, v58.wrapping_sub(v59));
	v62 = (fp as u64).wrapping_add(6688);
	(((v62 as u64)) as *mut u64).write_unaligned(a4);
	v64 = (fp as u64).wrapping_add(17920);
	v65 = a5.wrapping_add(v64);
	core::ptr::copy((v58 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	return ;
}

/// `room_of_room_of_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e2f1d1cfa5f7f19(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v8: R<1>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v102: R<1>;
	let mut v99: u32;
	let mut v100: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: u32;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v116: R<1>;
	let mut v133: R<2>;
	let mut v206: u64;
	let mut v135: u64;
	let mut v205: u64;
	let mut v138: bool;
	let mut v144: u32;
	let mut v141: u64;
	let mut v142: u32;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v167: R<1>;
	let mut v170: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v178: u32;
	let mut v175: R<1>;
	let mut v180: u64;
	let mut v208: u64;
	let mut v182: R<1>;
	let mut v183: u32;
	let mut v189: u64;
	let mut v190: u64;
	let mut v196: u32;
	v8 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(41984);
	i9698089b3dd3cd53(cx, fp.wrapping_add(25088), v8, v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(8704), 176);
	v57 = (l64(v56)[first(&v8) & 15] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = iaa5f307f01ec3341(cx, fp.wrapping_add(25088), v8, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = id1ba8af78dbc54b1(cx, fp.wrapping_add(25088), v8, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v76 = a29.wrapping_sub(v63);
			v78 = ceq_r(a30, splat(0u32 as u32));
			v79 = and_r(v8, v78);
			v80 = any(&v79);
			if v80 {
				'b8: {
					v82 = a27.wrapping_add(0u64);
					v87 = (((v74.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v88 = (v76 >= v87);
					if v88 {
						v102 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v99 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								v115 = splat(if v100 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v111 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v113 = bsl_r(v79, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v100 { u32::MAX } else { 0 }));
								v115 = v113;
								break 'b13;
							}
						}
						v116 = bsl_r(v79, v115, splat(if v88 { u32::MAX } else { 0 }));
						v102 = v116;
						break 'b8;
					}
				}
				v103 = v102;
				v104 = bic_r(v79, v103);
				v106 = (words1(bsl_r(v104, splat(0u32 as u32), splat(1u32 as u32)))[first(&v79) & 15] as u32);
				(((v82 as u64)) as *mut u32).write_unaligned(v106);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v93 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v94 = (v93 != 0u32);
		if v94 {
			return ;
		} else {
			v120 = (((v67.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v121 = i69bb0c54529c180e(cx, fp.wrapping_add(25088), v8, v52, v120);
			v123 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = i69bb0c54529c180e(cx, fp.wrapping_add(25088), v8, v52, v123);
			v126 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v127 = i69bb0c54529c180e(cx, fp.wrapping_add(25088), v8, v52, v126);
			v129 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v130 = i69bb0c54529c180e(cx, fp.wrapping_add(25088), v8, v52, v129);
			v132 = 0u32;
			'l14: loop {
				'b19: {
					v133 = fla((fp as u64).wrapping_add(22016), 4);
					v206 = (fp as u64).wrapping_add(22016);
					v135 = ((v132 as u64)).wrapping_mul(4u64);
					v205 = v135.wrapping_shl(5u64 as u32);
					{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v205 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v8, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v205 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v138 = any(&v8);
					if v138 {
						v144 = v132.wrapping_add(1u32);
						if v138 {
							if ((v144 < 9u32)) {
								v132 = v144;
								continue 'l14;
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
				v141 = (((v124.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v142 = (v141 as u32);
				(v152, v153) = (v8, a30);
				'l22: loop {
					'b27: {
						v154 = any(&v152);
						if v154 {
							v161 = clt_r(v153, splat(v142 as u32));
							v162 = and_r(v152, v161);
							v163 = any(&v162);
							if v163 {
								v167 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v153));
								v170 = ld_u64((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v162, v167), 1);
								i260b5048f50a7cef(cx, fp.wrapping_add(25088), v162, v121, (lo::<1, 2>(v170)), v206);
								if v163 {
									v175 = add_r(v153, splat(a31 as u32));
									(v152, v153) = (v162, v175);
									continue 'l22;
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
					v157 = (((v127.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v158 = (v157 as u32);
					v178 = 0u32;
					'l30: loop {
						'b33: {
							v180 = ((v178 as u64)).wrapping_mul(4u64);
							v208 = v180.wrapping_shl(5u64 as u32);
							v182 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v208 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v183 = i5c351b337da47a6e(cx, fp.wrapping_add(25088), v8, v182, a30, a31, a27);
							if v80 {
								v189 = v130.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v178)) as u64)));
								v190 = (v183 as u64);
								(((v189 as u64)) as *mut u64).write_unaligned(v190.wrapping_add(((v158 as u64))));
								break 'b33;
							} else {
								break 'b33;
							}
						}
						if v138 {
							v196 = v178.wrapping_add(1u32);
							if v138 {
								if ((v196 < 9u32)) {
									v178 = v196;
									continue 'l30;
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
			}
		}
	}
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e7b3ea3877753ee(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v7: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v55: u32;
	let mut v57: u64;
	let mut v60: u64;
	'b3: {
		v7 = k;
		v15 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v17)) {
			v21 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v21;
			break 'b3;
		} else {
			'b6: {
				v23 = i311a1dd8c86217bb(cx, fp.wrapping_add(1536), v7, a0);
				v24 = (a1 as u64);
				v25 = (v15 as u64);
				v26 = v24.wrapping_mul(v25);
				if ((v15 == 0u32)) {
					v34 = 0u64;
					break 'b6;
				} else {
					if ((v15 >= 64u32)) {
						v57 = (!0u64);
						v34 = v57;
						break 'b6;
					} else {
						v60 = 1u64.wrapping_shl(v25 as u32).wrapping_sub(1u64);
						v34 = v60;
						break 'b6;
					}
				}
			}
			v36 = (v26.wrapping_shr(6u64 as u32) as u32);
			v38 = (((v26 & 63u64)) as u32);
			v39 = 8u32.wrapping_mul(v36);
			v42 = (((v23.wrapping_add(((v39 as u64))) as u64)) as *const u64).read_unaligned();
			v46 = (((v23.wrapping_add(((v39.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
			v48 = v42.wrapping_shr(((v38 as u64)) as u32);
			v49 = v46.wrapping_shl(1u64 as u32);
			v55 = (((((v48 | v49.wrapping_shl(((63u32.wrapping_sub(v38) as u64)) as u32))) & v34)) as u32);
			v29 = v55;
			break 'b3;
		}
	}
	return v29;
}

/// `wv_pcol`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e8b32a431e7dd90(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v84: u32;
	'b4: {
		v0 = k;
		v14 = add64(a0, splat64(260u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = ceq_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(4294967295u32 as u32), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v37 = add64(a0, splat64(176u64 as u64));
						v38 = lda_u64(v37, v26);
						v39 = lda_u32(v14, v26);
						v43 = lda_u32(add64(v38, cat_w(add_r(v39, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v26);
						v45 = clt_r(splat(v27 as u32), v43);
						v46 = and_r(v26, v45);
						v47 = any(&v46);
						if v47 {
							v50 = lda_u32(v14, v46);
							v54 = add_r(v50, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))) as u32));
							v55 = lda_u64(v37, v46);
							v59 = lda_u32(add64(v55, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
							v60 = lda_u64(v37, v46);
							v63 = lda_u32(add64(v60, cat_w(v54, R([vdupq_n_u32(0); 1]))), v46);
							v64 = ceq_r(v63, splat(2u32 as u32));
							v65 = v64;
							v66 = and_r(v46, v65);
							v67 = and_r(v59, splat(255u32 as u32));
							v69 = lda_u32(add64(a0, splat64(276u64 as u64)), v66);
							v71 = and_r(v64, ceq_r(v67, v69));
							v76 = and_r(v71, ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v59.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(a2 as u32)));
							v77 = and_r(v46, v76);
							v78 = bsl_r(v77, splat(v27 as u32), v28);
							v79 = orr_r(v29, v77);
							v80 = bic_r(v46, v79);
							v81 = any(&v80);
							if v81 {
								v84 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v80, v84, v78, v79);
								continue 'l3;
							} else {
								(v32, v33) = (v79, v78);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `wave_retract_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e8f5218b98348cb(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 15] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i87057725da760e23(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_ranges_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e931c14c874c78e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v109: u64;
	let mut v113: R<1>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u64;
	let mut v123: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u64;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v166: u64;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<2>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v187: R<2>;
	let mut v188: u64;
	let mut v189: u64;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(82432);
	i9698089b3dd3cd53(cx, fp.wrapping_add(65536), v6, v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7936), 176);
	v59 = (l64(v58)[first(&v6) & 15] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = iaa5f307f01ec3341(cx, fp.wrapping_add(65536), v6, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v65 = id1ba8af78dbc54b1(cx, fp.wrapping_add(65536), v6, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v52) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v82 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 0u32);
			if v83 {
				v90 = v83;
				break 'b5;
			} else {
				v87 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v88 = (v87 != 0u32);
				v90 = v88;
				break 'b5;
			}
		}
		if v90 {
			return ;
		} else {
			v95 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(16u32) as u32), a28);
			v100 = (((v79.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v95, splat(v100 as u32));
			v103 = and_r(v6, v102);
			v104 = bic_r(v6, v103);
			v105 = any(&v104);
			if v105 {
				'b12: {
					v107 = fla((fp as u64).wrapping_add(19968), 216);
					v108 = (fp as u64).wrapping_add(19968);
					v109 = (fp as u64).wrapping_add(85504);
					i4efe80f14eb920c3(cx, fp.wrapping_add(65536), v104, v54, v69, v72, true, v108.wrapping_sub(v109));
					v113 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v114 = v69.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = i69bb0c54529c180e(cx, fp.wrapping_add(65536), v104, v54, v115);
					v117 = fla((fp as u64).wrapping_add(33792), 64);
					v118 = (fp as u64).wrapping_add(33792);
					v119 = (fp as u64).wrapping_add(68608);
					i9544cc2ab58bbe17(cx, fp.wrapping_add(65536), v104, v116, v113, v118.wrapping_sub(v119));
					v123 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v124 = (((v114 as u64)) as *const u32).read_unaligned();
					v125 = i69bb0c54529c180e(cx, fp.wrapping_add(65536), v104, v54, v124);
					v127 = (((v69.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v128 = i69bb0c54529c180e(cx, fp.wrapping_add(65536), v104, v54, v127);
					v129 = fla((fp as u64).wrapping_add(65536), 64);
					cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(33792), &v104, 64);
					v131 = ld_u64(((fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
					v133 = lda_u32_o(add64(v131, splat64(4u64 as u64)), v104);
					v134 = fla((fp as u64).wrapping_add(38144), 104);
					v135 = (fp as u64).wrapping_add(38144);
					v136 = (fp as u64).wrapping_add(79360);
					i1ddf26122bc9f811(cx, fp.wrapping_add(65536), v104, splat64(v128 as u64), v107, v133, v135.wrapping_sub(v136));
					v140 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v142 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v143 = fla((fp as u64).wrapping_add(65536), 216);
					cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(19968), &v104, 216);
					v145 = fla((fp as u64).wrapping_add(65720), 216);
					v146 = ld_u64(((fp as u64).wrapping_add(65720)) as *const u8, iota(0), 216);
					v148 = lda_u32_o(add64(v146, splat64(0u64 as u64)), v104);
					v151 = clt_r(v95, add_r(v148, splat(8u32 as u32)));
					v152 = and_r(v104, v151);
					v153 = any(&v152);
					if v153 {
						v156 = fla((fp as u64).wrapping_add(44800), 288);
						v157 = (fp as u64).wrapping_add(44800);
						v158 = (fp as u64).wrapping_add(90624);
						i07f09083e6f26ebf(cx, fp.wrapping_add(65536), v152, v107, splat64(v125 as u64), v157.wrapping_sub(v158));
						ic30d8fb8d47d2694(cx, fp.wrapping_add(65536), v152, splat64(v125 as u64), v134, v156, v95);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v164 = fla((fp as u64).wrapping_add(54016), 20);
				v165 = (fp as u64).wrapping_add(54016);
				v166 = (fp as u64).wrapping_add(75264);
				i295a5688b184c3af(cx, fp.wrapping_add(65536), v104, v107, v165.wrapping_sub(v166));
				v169 = ld_u32(((fp as u64).wrapping_add(54016)) as *const u8, iota(0), 20);
				v170 = fla((fp as u64).wrapping_add(54784), 20);
				v171 = (fp as u64).wrapping_add(54784);
				i295a5688b184c3af(cx, fp.wrapping_add(65536), v104, v107, v171.wrapping_sub(v166));
				v175 = ld_u32(((fp as u64).wrapping_add(54784).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v176 = add_r(v169, v175);
				cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(33792), &v104, 64);
				v178 = ld_u64(((fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
				v180 = lda_u32_o(add64(v178, splat64(4u64 as u64)), v104);
				v183 = clt_r(v95, mul_r(v176, v180));
				v184 = and_r(v104, v183);
				v185 = any(&v184);
				if v185 {
					v187 = fla((fp as u64).wrapping_add(55552), 288);
					v188 = (fp as u64).wrapping_add(55552);
					v189 = (fp as u64).wrapping_add(90624);
					i04d4f0e12fefb54e(cx, fp.wrapping_add(65536), v184, v107, splat64(v125 as u64), v188.wrapping_sub(v189));
					v193 = lda_u32_o(add64(v123, splat64(36u64 as u64)), v184);
					v195 = cne_r(v193, splat(0u32 as u32));
					v196 = bic_r(v184, v195);
					ibc182e429e83208c(cx, fp.wrapping_add(65536), v184, splat64(v125 as u64), v134, v187, bsl_r(v196, v140, v142), v95);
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

/// `delta_instance`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ea9403b2f6fdaca(cx: &Cx, fp: *mut u8, k: R<1>, a1: R<2>, a2: u32) -> R<1> {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v56: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a1)[first(&v4) & 15] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v4);
			v28 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v21, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v29 = lda_u32(a1, v4);
			v34 = add64(add64(v28, mul64(cat_w(mul_r(v29, splat(36u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(v20, v4);
			v39 = lda_u32_o(add64(v34, mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4);
			v41 = cge_r(splat(a2 as u32), v39);
			v42 = and_r(v4, v41);
			v43 = bic_r(v4, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53) = (v43, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v54 = any(&v52);
						if v54 {
							v58 = add_r(v53, splat(1u32 as u32));
							v62 = lda_u32(add64(v34, mul64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v52);
							v64 = cle_r(v62, splat(a2 as u32));
							v65 = and_r(v52, v64);
							v66 = any(&v65);
							if v66 {
								v69 = bsl_r(v65, v58, v53);
								v70 = bic_r(v65, v42);
								(v52, v53) = (v70, v69);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v56 = bsl_r(v43, v53, splat(4294967295u32 as u32));
					v48 = v56;
					break 'b5;
				}
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = i5513b4afeeb3063f(cx, fp.wrapping_add(0), v4, v14, a2);
			v48 = splat(v46 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ebbd572dcce0797(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v25: bool;
	let mut v26: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v38: i64;
	let mut v41: i32;
	let mut v45: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v76: u32;
	let mut v77: bool;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v187: u64;
	let mut v188: u32;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v87: R<1>;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v92: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v142: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v164: u32;
	let mut v123: u32;
	let mut v127: u64;
	let mut v128: R<2>;
	let mut v167: u32;
	let mut v171: u64;
	let mut v173: u64;
	let mut v134: u32;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v25 = false;
		v26 = a3.wrapping_add(40u32);
		v30 = (((a0.wrapping_add(((v26.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(((v26.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = v26.wrapping_add(24u32);
		v38 = (((v35 & ((!7u32)))) as i64);
		v41 = (((a0.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		v45 = (v38.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v48 = a0.wrapping_add(((v26.wrapping_add(12u32) as u64)));
		v49 = (((v48 as u64)) as *const u32).read_unaligned();
		v50 = v49.checked_div(4u32).unwrap_or(0);
		v53 = 1u64.wrapping_shl(((v50 as u64)) as u32).wrapping_sub(1u64);
		v54 = (v30 as u64);
		v55 = v53.wrapping_shl(v54 as u32);
		v57 = (v49.checked_rem(4u32).unwrap_or(0) as u64);
		v63 = v55.wrapping_add(v57.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v50).wrapping_sub(2u32) as u64)) as u32)));
		v64 = (a4 as u64);
		if ((v63 < v64)) {
			(v67, v68, v69, v70) = (v4, v49, splat(if v25 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v76 = (1u64.wrapping_shl(((v30.wrapping_add(v68.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64)) as u32) as u32);
					v77 = any(&v67);
					if v77 {
						if ((0u32 < v34)) {
							(v87, v88, v89, v90) = (v67, 0u32, v69, v70);
							'l13: loop {
								'b19: {
									v92 = v45.wrapping_add(v88.wrapping_mul(776u32));
									v96 = (((base_on(&v87, (a0.wrapping_add(((v92.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v97 = v76.wrapping_mul(v96);
									if ((v97 >= 16384u32)) {
										v113 = 16384u32;
										break 'b19;
									} else {
										v113 = 64u32;
										break 'b19;
									}
								}
								'b26: {
									v114 = ib623af8fb34bfcf3(cx, fp.wrapping_add(4608), v87, a1, a2, v97, v113);
									v116 = ceq_r(v114, splat(4294967295u32 as u32));
									v117 = and_r(v87, v116);
									v118 = bsl_r(v117, splat(if false { u32::MAX } else { 0 }), v89);
									v119 = orr_r(v90, v117);
									v120 = bic_r(v87, v119);
									v121 = any(&v120);
									if v121 {
										v123 = v92.wrapping_add(8u32);
										v127 = a0.wrapping_add(((v123.wrapping_add(8u32.wrapping_mul(v68)) as u64)));
										v128 = cat_w(v114, R([vdupq_n_u32(0); 1]));
										(((v127 as u64)) as *mut i64).write_unaligned((l64(sub64(v128, splat64(((v92 as i64)) as u64)))[last(&v120)] as i64));
										break 'b26;
									} else {
										break 'b26;
									}
								}
								if v121 {
									v134 = v88.wrapping_add(1u32);
									if v121 {
										if ((v134 < v34)) {
											(v87, v88, v89, v90) = (v120, v134, v118, v119);
											continue 'l13;
										} else {
											(v100, v101) = (v119, v118);
											break 'b11;
										}
									} else {
										(v100, v101) = (v119, v118);
										break 'b11;
									}
								} else {
									(v100, v101) = (v119, v118);
									break 'b11;
								}
							}
						} else {
							(v100, v101) = (v70, v69);
							break 'b11;
						}
					} else {
						(v100, v101) = (v70, v69);
						break 'b11;
					}
				}
				'b18: {
					v102 = bic_r(v67, v100);
					v103 = any(&v102);
					if v103 {
						v142 = v68.wrapping_add(1u32);
						(((v48 as u64)) as *mut u32).write_unaligned(v142);
						v146 = a0.wrapping_add(((v26.wrapping_add(4u32) as u64)));
						v147 = v142.checked_div(4u32).unwrap_or(0);
						v151 = 1u64.wrapping_shl(((v147 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v153 = (v142.checked_rem(4u32).unwrap_or(0) as u64);
						(((v146 as u64)) as *mut u32).write_unaligned(((v151.wrapping_add(v153.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v147).wrapping_sub(2u32) as u64)) as u32))) as u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				if v103 {
					v164 = v68.wrapping_add(1u32);
					if v103 {
						v167 = v164.checked_div(4u32).unwrap_or(0);
						v171 = 1u64.wrapping_shl(((v167 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v173 = (v164.checked_rem(4u32).unwrap_or(0) as u64);
						if ((v171.wrapping_add(v173.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v167).wrapping_sub(2u32) as u64)) as u32))) < v64)) {
							(v67, v68, v69, v70) = (v102, v164, v101, v100);
							continue 'l3;
						} else {
							(v79, v80) = (v100, v101);
							break 'b4;
						}
					} else {
						(v79, v80) = (v100, v101);
						break 'b4;
					}
				} else {
					(v79, v80) = (v100, v101);
					break 'b4;
				}
			}
		} else {
			(v79, v80) = (v14, splat(if v25 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v81 = bic_r(v4, v79);
		v82 = any(&v81);
		if v82 {
			v187 = a0.wrapping_add(((v26.wrapping_add(0u32) as u64)));
			v188 = (((v187 as u64)) as *const u32).read_unaligned();
			(((v187 as u64)) as *mut u32).write_unaligned(v188.wrapping_add(a4));
			v191 = bsl_r(v81, splat(if true { u32::MAX } else { 0 }), v80);
			v194 = v191;
			break 'b12;
		} else {
			v194 = v80;
			break 'b12;
		}
	}
	return v194;
}

/// `rows_init`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ecfe53d28f82c5c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: u32, a5: u32) {
	let mut v0: R<1>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v28: u64;
	let mut v71: u64;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		v66 = fla((fp as u64).wrapping_add(0), 4);
		v67 = (fp as u64).wrapping_add(0);
		v68 = a3.wrapping_sub(v67);
		v69 = add64(v66, splat64(v68 as u64));
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				v22 = v21.wrapping_mul(776u32);
				v23 = add_r(a2, splat(v22 as u32));
				v24 = add_r(v23, splat(0u32 as u32));
				v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 1])));
				v28 = ((v21 as u64)).wrapping_mul(4u64);
				v71 = v28.wrapping_shl(5u64 as u32);
				v29 = add64(v69, splat64(v71 as u64));
				v30 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v68 as u64)).wrapping_add((v71 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
				{ let i = words1(v24); stj_u32(v0, and_r(v30, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v33 = add_r(v23, splat(4u32 as u32));
				v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 1])));
				v36 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v68 as u64)).wrapping_add((v71 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v38 = ceq_r(v36, splat(65540u32 as u32));
				v39 = bic_r(v0, v38);
				{ let i = words1(v33); stj_u32(v0, bsl_r(v39, splat((0i64 as i32) as u32), splat(((2147483648u32 as i32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v43 = any(&v0);
				if v43 {
					v58 = v21.wrapping_add(1u32);
					if v43 {
						if ((v58 < a4)) {
							v21 = v58;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v45 = add_r(a1, splat(8u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v45, 1, v0, splat(a5 as u32));
	v49 = add_r(a1, splat(20u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v49, 1, v0, splat(a4 as u32));
	i3443460591542a2b(cx, fp.wrapping_add(2560), v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `wave_semi_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f0f15fa8d13abcc(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i87057725da760e23(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = i69bb0c54529c180e(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `wv_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f537dda62980be7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v18: u32;
	let mut v30: i64;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: u64;
	let mut v87: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v96: R<2>;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v106: R<2>;
	let mut v115: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v107: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v347: u32;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v231: R<1>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v273: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v281: R<1>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v297: R<2>;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v313: R<1>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v320: bool;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v341: R<1>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	'b5: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v18 = 0u32;
		v30 = 0i64;
		v31 = (l64(a0)[first(&v5) & 15] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v5, v33);
		v35 = (l64(a1)[first(&v5) & 15] as u64);
		v37 = eq64(a1, splat64(v35 as u64));
		v38 = bic_r(v5, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a2)[first(&v5) & 15] as u64);
		v42 = eq64(a2, splat64(v40 as u64));
		v43 = bic_r(v5, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a3)[first(&v5) & 15] as u64);
		v47 = eq64(a3, splat64(v45 as u64));
		v48 = bic_r(v5, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a4)[first(&v5) & 15] as u64);
		v52 = eq64(a4, splat64(v50 as u64));
		v53 = bic_r(v5, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			'b6: {
				v57 = add64(a4, splat64(324u64 as u64));
				v58 = lda_u32(v57, v5);
				v65 = lda_u32_o(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v58, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v5);
				v67 = lda_u32_o(add64(a1, splat64(488u64 as u64)), v5);
				v72 = lda_u32_o(add64(a1, cat_w(add_r(v67, mul_r(splat(4u32 as u32), v65)), R([vdupq_n_u32(0); 1]))), v5);
				v76 = lda_u32_o(add64(a1, cat_w(add_r(v72, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v5);
				v77 = fla((fp as u64).wrapping_add(37888), 280);
				v78 = orr_r(v44, v53);
				v79 = orr_r(v78, v48);
				v80 = any(&v79);
				if v80 {
					v86 = (fp as u64).wrapping_add(37888);
					v87 = (fp as u64).wrapping_add(75264);
					i3cb4146fa937f6fa(cx, fp.wrapping_add(56320), v5, a0, a1, a2, a4, a3, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32), v86.wrapping_sub(v87));
					break 'b6;
				} else {
					v91 = (fp as u64).wrapping_add(37888);
					v92 = (fp as u64).wrapping_add(75264);
					i9ddd44dcc2d9f68c(cx, fp.wrapping_add(56320), v5, v31, v35, v40, v50, v45, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v91.wrapping_sub(v92));
					break 'b6;
				}
			}
			v96 = fla((fp as u64).wrapping_add(8960), 280);
			cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(37888), &v5, 280);
			(v99, v100, v101, v102, v103) = (v5, 0u32, v12, splat64(v30 as u64), splat64((0i64 as i64) as u64));
			'l7: loop {
				'b12: {
					v104 = any(&v99);
					if v104 {
						v110 = clt_r(splat(v100 as u32), v76);
						v111 = and_r(v99, v110);
						v112 = any(&v111);
						if v112 {
							'b17: {
								v115 = i9ebdac11ab98114c(cx, fp.wrapping_add(29696), v111, a1, v65, splat(v100 as u32));
								v117 = add64(a1, cat_w(v115, R([vdupq_n_u32(0); 1])));
								v118 = lda_u32(v117, v111);
								v119 = ceq_r(v118, splat(6u32 as u32));
								v122 = orr_r(v119, ceq_r(v118, splat(8u32 as u32)));
								v123 = and_r(v111, v122);
								v124 = orr_r(v101, v123);
								v125 = bic_r(v111, v124);
								v126 = any(&v125);
								if v126 {
									'b18: {
										v131 = add64(a1, cat_w(add_r(v115, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
										v132 = lda_u32(v131, v125);
										v133 = ceq_r(v132, splat(4294967295u32 as u32));
										v134 = v133;
										v135 = bic_r(v125, v134);
										v136 = any(&v135);
										if v136 {
											v145 = lda_u32(add64(a1, cat_w(add_r(v115, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v135);
											v148 = bsl_r(v135, cne_r(and_r(v145, splat(255u32 as u32)), splat(255u32 as u32)), v133);
											v151 = v148;
											break 'b18;
										} else {
											v151 = v133;
											break 'b18;
										}
									}
									'b23: {
										v152 = v151;
										v153 = bic_r(v125, v152);
										v154 = any(&v153);
										if v154 {
											v156 = lda_u32(v117, v153);
											v158 = bsl_r(v153, ceq_r(v156, splat(7u32 as u32)), v151);
											v161 = v158;
											break 'b23;
										} else {
											v161 = v151;
											break 'b23;
										}
									}
									v162 = v161;
									v163 = and_r(v125, v162);
									v164 = bic_r(v125, v163);
									v165 = any(&v164);
									if v165 {
										'b28: {
											v170 = lda_u32(add64(a1, cat_w(add_r(v115, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v164);
											v171 = i85726ac7d9e6a363(cx, fp.wrapping_add(29696), v164, a2, v170);
											v172 = ceq_r(v171, splat(4294967295u32 as u32));
											v173 = v172;
											v174 = bic_r(v164, v173);
											v175 = any(&v174);
											if v175 {
												v184 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v171), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v174);
												v186 = bsl_r(v174, ceq_r(v184, splat(4294967295u32 as u32)), v172);
												v189 = v186;
												break 'b28;
											} else {
												v189 = v172;
												break 'b28;
											}
										}
										'b31: {
											v190 = v189;
											v191 = bic_r(v164, v190);
											v192 = any(&v191);
											if v192 {
												v200 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v171), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v191);
												v202 = lda_u32(add64(a2, splat64(324u64 as u64)), v191);
												v208 = lda_u32(add64(a2, cat_w(add_r(add_r(v202, mul_r(splat(128u32 as u32), v200)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v191);
												v211 = bsl_r(v191, ceq_r(cne_r(v208, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v189);
												v214 = v211;
												break 'b31;
											} else {
												v214 = v189;
												break 'b31;
											}
										}
										v215 = v214;
										v216 = and_r(v164, v215);
										v217 = orr_r(v163, v216);
										v218 = bic_r(v164, v124);
										v219 = bic_r(v218, v217);
										v220 = any(&v219);
										if v220 {
											'b36: {
												v222 = lda_u32(v131, v219);
												v223 = add_r(splat(4u32 as u32), v222);
												v224 = lda_u32(v57, v219);
												v231 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v224, a5), v223))), R([vdupq_n_u32(0); 1]))), v219);
												v234 = add64(a1, cat_w(add_r(v115, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
												v235 = lda_u32(v234, v219);
												v239 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v235.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
												v240 = and_r(v219, v239);
												v241 = bic_r(v219, v239);
												v242 = any(&v240);
												if v242 {
													v245 = ic90a20b75212083c(cx, fp.wrapping_add(29696), v240, a2, a3, v171);
													v248 = v245;
													break 'b36;
												} else {
													v248 = splat(v18 as u32);
													break 'b36;
												}
											}
											'b39: {
												v249 = bsl_r(v241, splat(4294967295u32 as u32), v248);
												v250 = ceq_r(v249, splat(4294967295u32 as u32));
												v253 = and_r(v250, cne_r(and_r(v231, splat(2147483648u32 as u32)), splat(0u32 as u32)));
												v254 = v253;
												v255 = and_r(v219, v254);
												v256 = any(&v255);
												if v256 {
													v258 = i7f92ef7d32c74d8d(cx, fp.wrapping_add(29696), v255, a2, a3, v171);
													v260 = bsl_r(v255, cne_r(v258, splat(4294967295u32 as u32)), v253);
													v263 = v260;
													break 'b39;
												} else {
													v263 = v253;
													break 'b39;
												}
											}
											'b42: {
												v264 = v263;
												v265 = and_r(v219, v264);
												v266 = bic_r(v219, v264);
												v267 = any(&v265);
												if v267 {
													v269 = i7f92ef7d32c74d8d(cx, fp.wrapping_add(29696), v265, a2, a3, v171);
													v270 = i7f92ef7d32c74d8d(cx, fp.wrapping_add(29696), v265, a2, a3, v171);
													v271 = lda_u64(a3, v265);
													v273 = lda_u32(add64(a3, splat64(32u64 as u64)), v265);
													v278 = lda_u32(add64(v271, mul64(cat_w(add_r(v273, v270), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v265);
													v279 = i21b852d3c51def55(cx, fp.wrapping_add(37888), v265, a0, v278);
													v281 = lda_u32(add64(v279, splat64(344u64 as u64)), v265);
													v283 = icccee2cc5f453907(cx, fp.wrapping_add(29696), v265, a0, a3, v269, v231, sub_r(v281, splat(1u32 as u32)));
													v284 = bsl_w(v265, v283, v102);
													v287 = v284;
													break 'b42;
												} else {
													v287 = v102;
													break 'b42;
												}
											}
											'b47: {
												v288 = any(&v266);
												if v288 {
													'b48: {
														v291 = cne_r(v249, splat(4294967295u32 as u32));
														v292 = and_r(v266, v291);
														v293 = bic_r(v266, v291);
														v294 = any(&v292);
														if v294 {
															v303 = lda_u64(a3, v292);
															v305 = lda_u32(add64(a3, splat64(32u64 as u64)), v292);
															v310 = lda_u32(add64(v303, mul64(cat_w(add_r(v305, v249), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v292);
															v311 = i21b852d3c51def55(cx, fp.wrapping_add(37888), v292, a0, v310);
															v313 = lda_u32(add64(v311, splat64(344u64 as u64)), v292);
															v315 = i4a615e132ca90605(cx, fp.wrapping_add(29696), v292, v311, v231, sub_r(v313, splat(1u32 as u32)));
															v316 = bsl_w(v292, v315, v287);
															v319 = v316;
															break 'b48;
														} else {
															v319 = v287;
															break 'b48;
														}
													}
													v320 = any(&v293);
													if v320 {
														v322 = lda_u32(v234, v293);
														v324 = and_r(R([{ let r = 0usize; vshlq_u32(v322.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
														v325 = lda_u32(v57, v293);
														v332 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v325, a5), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v293);
														v334 = id870863a4a9f93e6(cx, fp.wrapping_add(29696), v293, v96, a5, v171, v324, v332);
														v341 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v171), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v293);
														v343 = id9ebca369a132131(cx, fp.wrapping_add(29696), v293, a0, v334, v231, sub_r(v341, splat(1u32 as u32)));
														v344 = bsl_w(v293, v343, v319);
														v297 = v344;
														break 'b47;
													} else {
														v297 = v319;
														break 'b47;
													}
												} else {
													v297 = v287;
													break 'b47;
												}
											}
											v299 = lt64s(v103, v297);
											v300 = and_r(v219, v299);
											v301 = bsl_w(v300, v297, v103);
											(v139, v140) = (v297, v301);
											break 'b17;
										} else {
											(v139, v140) = (v102, v103);
											break 'b17;
										}
									} else {
										(v139, v140) = (v102, v103);
										break 'b17;
									}
								} else {
									(v139, v140) = (v102, v103);
									break 'b17;
								}
							}
							if v126 {
								v347 = v100.wrapping_add(1u32);
								(v99, v100, v101, v102, v103) = (v125, v347, v124, v139, v140);
								continue 'l7;
							} else {
								v106 = v140;
								break 'b12;
							}
						} else {
							v106 = v103;
							break 'b12;
						}
					} else {
						v106 = v103;
						break 'b12;
					}
				}
				v107 = add64(v106, splat64((1i64 as i64) as u64));
				v84 = v107;
				break 'b5;
			}
		} else {
			v82 = ie264fe11158d581d(cx, fp.wrapping_add(0), v5, v31, v35, v40, v45, v50, a5);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `names_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f734699924020af(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64) {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v62: R<1>;
	'b3: {
		v0 = k;
		v9 = ib4554ef6cddd0f9f(cx, fp.wrapping_add(6656), v0, a0, a1);
		v10 = and_r(v9, splat(65535u32 as u32));
		v11 = fla((fp as u64).wrapping_add(768), 56);
		v12 = fla((fp as u64).wrapping_add(2560), 24);
		v13 = (l64(a0)[first(&v0) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			v19 = (fp as u64).wrapping_add(2560);
			v20 = (fp as u64).wrapping_add(7168);
			i1d8a3defbf98007f(cx, fp.wrapping_add(5632), v0, a0, a1, v19.wrapping_sub(v20));
			break 'b3;
		} else {
			v24 = (fp as u64).wrapping_add(2560);
			v25 = (fp as u64).wrapping_add(7168);
			iefbf107c6d4409a1(cx, fp.wrapping_add(5632), v0, v13, a1, v24.wrapping_sub(v25));
			break 'b3;
		}
	}
	'b8: {
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v30 = fla((fp as u64).wrapping_add(817), 56);
		v31 = ceq_r(v10, splat(41u32 as u32));
		stj_u8(v0, and_r(orr_r(v31, ceq_r(v10, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(816), 56);
		v36 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v37 = v36;
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = cge_r(v10, splat(51u32 as u32));
				v42 = v41;
				v43 = and_r(v38, v42);
				v44 = any(&v43);
				if v44 {
					v57 = i190605ad70b38f19(cx, fp.wrapping_add(5632), v43, a0, a1);
					v58 = bsl_r(v43, v57, v41);
					v61 = v58;
					break 'b9;
				} else {
					v61 = v41;
					break 'b9;
				}
			}
			v62 = bsl_r(v38, v61, v36);
			v47 = v62;
			break 'b8;
		} else {
			v47 = v36;
			break 'b8;
		}
	}
	stj_u8(v0, and_r(v47, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v49 = fla((fp as u64).wrapping_add(818), 56);
	v51 = ia89c108c4840815a(cx, fp.wrapping_add(5632), v0, a0, a1, add64(v11, splat64(24u64 as u64)));
	stj_u8(v0, and_r(v51, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v53 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `clif_f17_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fe8e3c705d20c53(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v16: u32;
	let mut v20: R<1>;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v34: u32;
	v2 = k;
	v11 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = lo::<1, 2>(shr64(mul64(v11, splat64(((v16 as u64)) as u64)), (35u64 as u32) % 64));
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = shl64(cat_w(add_r(splat(v25 as u32), mul_r(v20, splat(64u32 as u32))), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return orr_r(v29, cat_w(sub_r(a3, mul_r(v20, splat(v34 as u32))), R([vdupq_n_u32(0); 1])));
}

/// `merge_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i301f56e31503fb9f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i44e46f7e16c34917(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_own_set_chain`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3043b9414e4fc43a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	'b5: {
		v3 = k;
		v21 = (l64(a0)[first(&v3) & 15] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = add64(a0, splat64(192u64 as u64));
				v28 = lda_u64(v27, v3);
				v29 = lda_u64(v27, v3);
				v31 = lda_u32_o(add64(v29, splat64(324u64 as u64)), v3);
				v38 = lda_u32_o(add64(v28, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v31, a1), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v3);
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v3);
				v41 = lda_u64(v39, v3);
				v42 = lda_u64(v39, v3);
				v44 = lda_u32_o(add64(v42, splat64(488u64 as u64)), v3);
				v49 = lda_u32_o(add64(v42, cat_w(add_r(v44, mul_r(splat(4u32 as u32), v38)), R([vdupq_n_u32(0); 1]))), v3);
				v53 = lda_u32_o(add64(v41, cat_w(add_r(v49, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
				v54 = i9ebdac11ab98114c(cx, fp.wrapping_add(10752), v3, v40, v38, v53);
				v55 = lda_u64(v39, v3);
				v58 = lda_u32_o(add64(v55, cat_w(v54, R([vdupq_n_u32(0); 1]))), v3);
				v59 = cne_r(v58, splat(6u32 as u32));
				v60 = v59;
				v61 = bic_r(v3, v60);
				v62 = any(&v61);
				if v62 {
					v68 = lda_u64(v39, v61);
					v72 = lda_u32_o(add64(v68, cat_w(add_r(v54, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v61);
					v75 = bsl_r(v61, cne_r(and_r(v72, splat(16777216u32 as u32)), splat(0u32 as u32)), v59);
					v78 = v75;
					break 'b6;
				} else {
					v78 = v59;
					break 'b6;
				}
			}
			v79 = v78;
			v80 = and_r(v3, v79);
			v81 = bic_r(v3, v80);
			v82 = any(&v81);
			if v82 {
				'b11: {
					v84 = add64(a0, splat64(184u64 as u64));
					v85 = lda_u64(v84, v81);
					v86 = lda_u64(v39, v81);
					v90 = lda_u32_o(add64(v86, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v81);
					v91 = i85726ac7d9e6a363(cx, fp.wrapping_add(10752), v81, v85, v90);
					v93 = ceq_r(v91, splat(4294967295u32 as u32));
					v94 = bic_r(v81, v93);
					v95 = any(&v94);
					if v95 {
						v98 = lda_u64(v84, v94);
						v100 = ic90a20b75212083c(cx, fp.wrapping_add(10752), v94, v98, add64(a0, splat64(200u64 as u64)), v91);
						v101 = bsl_r(v94, v100, splat(4294967295u32 as u32));
						v104 = v101;
						break 'b11;
					} else {
						v104 = splat(4294967295u32 as u32);
						break 'b11;
					}
				}
				'b14: {
					v105 = cne_r(v104, splat(4294967295u32 as u32));
					v106 = v105;
					v107 = and_r(v81, v106);
					v108 = any(&v107);
					if v108 {
						v110 = lda_u64(v84, v107);
						v112 = lda_u32(add64(a0, splat64(236u64 as u64)), v107);
						v114 = add_r(mul_r(v112, splat(8u32 as u32)), v104);
						v116 = lda_u32_o(add64(v110, splat64(324u64 as u64)), v107);
						v122 = lda_u32_o(add64(v110, cat_w(add_r(add_r(v116, mul_r(splat(128u32 as u32), v114)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v107);
						v124 = bsl_r(v107, cne_r(v122, splat(0u32 as u32)), v105);
						v127 = v124;
						break 'b14;
					} else {
						v127 = v105;
						break 'b14;
					}
				}
				v128 = bsl_r(v81, v127, splat(if false { u32::MAX } else { 0 }));
				v66 = v128;
				break 'b5;
			} else {
				v66 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v64 = i0083b90d5ceedd4c(cx, fp.wrapping_add(0), v3, v21, a1);
			v66 = v64;
			break 'b5;
		}
	}
	return v66;
}

