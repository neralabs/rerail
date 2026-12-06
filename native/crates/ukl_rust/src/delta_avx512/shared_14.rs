//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2916a8746e4c6ca6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v38 = idadf84a92e250d3b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0, a1);
		v39 = i9735e93a7e73f567(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = id2e370200034aac8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((cx.fp as u64).wrapping_add(8704), 80);
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v76, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v62, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v71, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v61, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v73, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v75, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v39, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = ia450ecf87a0a08cd(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((cx.fp as u64).wrapping_add(8704), 80);
		{ let i = words1(iota(0)); stj_u64(v107, v113, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v117, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v121, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v155, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v139, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v125, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v123, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v140, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v150, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v152, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v154, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v39, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2932aa1b10ad420b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v17: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b7: {
		v0 = k;
		v14 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 17u32)) {
			v17 = if2b366d342bdbda5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			v22 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v17 < v22)) {
				v35 = v17;
				break 'b7;
			} else {
				v35 = v22;
				break 'b7;
			}
		} else {
			v25 = i15f836eccb39a3f1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			v30 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 < v30)) {
				v35 = v25;
				break 'b7;
			} else {
				v35 = v30;
				break 'b7;
			}
		}
	}
	return v35;
}

/// `layer_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i294048041b3ca803(cx: Cx, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v24: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v25: bool;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v41: u64;
	let mut v43: bool;
	let mut v46: bool;
	let mut v34: bool;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v10 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((v10.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v10);
		if ((v12 < v13)) {
			(v16, v17) = (v12, v13);
			'l3: loop {
				'b9: {
					v19 = v16.wrapping_add(v17).checked_div(2u32).unwrap_or(0);
					v20 = ic094bbbdf5b3922d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, v10, 0u32, v19, 0u32, 0u64);
					if ((((v20 as i64)) < a1)) {
						v29 = v19.wrapping_add(1u32);
						(v32, v33) = (v29, v17);
						break 'b9;
					} else {
						(v32, v33) = (v16, v19);
						break 'b9;
					}
				}
				v34 = any(&v1);
				if v34 {
					if ((v32 < v33)) {
						(v16, v17) = (v32, v33);
						continue 'l3;
					} else {
						v24 = v32;
						break 'b4;
					}
				} else {
					v24 = v32;
					break 'b4;
				}
			}
		} else {
			v24 = v12;
			break 'b4;
		}
	}
	'b10: {
		v25 = (v24 < v13);
		if v25 {
			v41 = ic094bbbdf5b3922d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, v10, 0u32, v24, 0u32, 0u64);
			v43 = (((v41 as i64)) == a1);
			v46 = v43;
			break 'b10;
		} else {
			v46 = v25;
			break 'b10;
		}
	}
	'b17: {
		if v46 {
			v50 = v24;
			break 'b17;
		} else {
			v50 = 4294967295u32;
			break 'b17;
		}
	}
	return v50;
}

/// `merge_place_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i297118403ce864c7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v38: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14336);
		ie5aef0c15d16c696(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (cx.fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v19, v15);
		v22 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v26 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v38 = 0u32;
			break 'b3;
		} else {
			v38 = v26;
			break 'b3;
		}
	}
	return v38;
}

/// `order_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i297a71b4ad80359f(cx: Cx) {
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
	i1ca85f4ab4a8a0f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29cf67d113c571c1(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> u64 {
	let mut v14: u64;
	let mut v21: u64;
	let mut v28: u64;
	let mut v35: u64;
	v14 = (0u64 | 1u64.wrapping_shl(((((((((a2.wrapping_shr(0u64 as u32) as u32)) & 63u32)) & 63u32)) as u64)) as u32));
	v21 = (v14 | 1u64.wrapping_shl(((((((((a2.wrapping_shr(6u64 as u32) as u32)) & 63u32)) & 63u32)) as u64)) as u32));
	v28 = (v21 | 1u64.wrapping_shl(((((((((a2.wrapping_shr(12u64 as u32) as u32)) & 63u32)) & 63u32)) as u64)) as u32));
	v35 = (v28 | 1u64.wrapping_shl(((((((((a2.wrapping_shr(18u64 as u32) as u32)) & 63u32)) & 63u32)) as u64)) as u32));
	return ((v35 | 1u64.wrapping_shl(((((((((a2.wrapping_shr(24u64 as u32) as u32)) & 63u32)) & 63u32)) as u64)) as u32)));
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29cff510b943bc21(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v20: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, a1, splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((cx.fp as u64).wrapping_add(8960), 80);
					i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v25, a0, v12);
					v31 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v25, 80);
					v34 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v36 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v38 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v39 = bsl_r(v25, v34, v13);
					v40 = bsl_r(v25, v36, v14);
					v41 = bsl_r(v25, v38, v15);
					v43 = cge_r(splat(a2 as u32), v39);
					v44 = and_r(v25, v43);
					v46 = clt_r(splat(a2 as u32), v40);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat(4294967295u32 as u32), v12), v16);
					v50 = orr_r(v17, v44);
					v51 = bic_r(v25, v50);
					v52 = bsl_r(v51, v41, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v51, v52, v39, v40, v41, v49, v50);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

/// `sk_estimate`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a22520c3af79eb6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v8: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	'b5: {
		v8 = k;
		v17 = eq64(a2, splat64(0u64 as u64));
		v18 = and_r(v8, v17);
		v19 = bic_r(v8, v18);
		v20 = any(&v19);
		if v20 {
			'b8: {
				v23 = eq64(a0, splat64(0u64 as u64));
				v24 = bic_r(v19, v23);
				v25 = any(&v24);
				if v25 {
					'b9: {
						v30 = cgt_r(a1, splat(0u32 as u32));
						v31 = 2u64.wrapping_mul(51756994932945512u64);
						v35 = and_r(v30, ge64(mul64(splat64(1280u64 as u64), a0), splat64(v31 as u64)));
						v36 = and_r(v24, v35);
						v37 = bic_r(v24, v35);
						v38 = any(&v36);
						if v38 {
							v54 = (((256u64 & 0u64.wrapping_sub(256u64))).leading_zeros() as u64);
							v58 = ((63u32.wrapping_sub(((v54 as u32))) as u64)).wrapping_shl(30u64 as u32);
							v60 = i5de6eadad5c850a4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v36, cat_w(a1, R([vdupq_n_u32(0); 1])));
							v62 = mul64(sub64(splat64(v58 as u64), v60), splat64(11629080u64 as u64));
							v66 = bsl_w(v36, shr64(add64(v62, splat64(1u64.wrapping_shl(45u64 as u32) as u64)), (46u64 as u32) % 64), a2);
							v69 = v66;
							break 'b9;
						} else {
							v69 = a2;
							break 'b9;
						}
					}
					v70 = any(&v37);
					if v70 {
						v73 = add64(splat64(51756994932945512u64 as u64), shr64(a0, 1));
						v75 = bsl_w(v37, bsl_w(v37, { let w0 = l64(v73); let w1 = l64(a0); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v69);
						v41 = v75;
						break 'b8;
					} else {
						v41 = v69;
						break 'b8;
					}
				} else {
					v41 = a2;
					break 'b8;
				}
			}
			v43 = lt64(v41, splat64(1u64 as u64));
			v44 = bic_r(v19, v43);
			v46 = lt64(a2, v41);
			v47 = bic_r(v44, v46);
			v50 = bsl_w(v19, bsl_w(v44, bsl_w(v47, v41, a2), splat64(1u64 as u64)), splat64(0u64 as u64));
			v28 = v50;
			break 'b5;
		} else {
			v28 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v28;
}

/// `rr_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a45bca514d8a0ec(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v156: R<2>;
	let mut v160: R<1>;
	'b5: {
		v5 = k;
		v25 = lda_u64(add64(a0, splat64(24u64 as u64)), v5);
		v26 = add64(a0, splat64(8u64 as u64));
		v27 = lda_u64(v26, v5);
		v28 = add64(a0, splat64(40u64 as u64));
		v29 = lda_u64(v26, v5);
		v30 = i4c7e7695d96a9aec(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v5, v27, v28, v29, a1);
		v35 = lda_u32(add64(v25, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v30)), R([vdupq_n_u32(0); 1]))), v5);
		v38 = cne_r(and_r(v35, splat(65535u32 as u32)), splat(44u32 as u32));
		v39 = and_r(v5, v38);
		v40 = bic_r(v5, v39);
		v41 = any(&v40);
		if v41 {
			v43 = fla((cx.fp as u64).wrapping_add(4608), 24);
			zrob((cx.fp as u64).wrapping_add(4608), &v40, 24);
			v45 = lda_u64(a0, v40);
			{ let i = words1(iota(0)); stj_u64(v40, v45, |j| (((cx.fp as u64).wrapping_add(4608)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v47 = fla((cx.fp as u64).wrapping_add(4616), 24);
			v48 = lda_u64(v26, v40);
			v49 = lda_u64(v26, v40);
			v50 = ibd9f5255b3ae14e1(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v40, v48, v28, v49, a1);
			{ let i = words1(iota(0)); stj_u32(v40, v50, |j| (((cx.fp as u64).wrapping_add(4616)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v52 = fla((cx.fp as u64).wrapping_add(4620), 24);
			v53 = lda_u64(v26, v40);
			v54 = lda_u64(v26, v40);
			v55 = i8259c147aea45c79(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v40, v53, v28, v54, a1);
			{ let i = words1(iota(0)); stj_u32(v40, v55, |j| (((cx.fp as u64).wrapping_add(4620)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v57 = fla((cx.fp as u64).wrapping_add(4624), 24);
			{ let i = words1(iota(0)); stj_u8(v40, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(4624)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v59 = fla((cx.fp as u64).wrapping_add(5632), 24);
			cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(4608), &v40, 24);
			v61 = fla((cx.fp as u64).wrapping_add(1536), 24);
			cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v40, 24);
			v64 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 24);
			v66 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 24);
			v68 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(12u64)) as *const u8, iota(0), 24);
			v69 = clt_r(v66, v68);
			v70 = v69;
			v71 = and_r(v40, v70);
			v73 = add64(v64, cat_w(v66, R([vdupq_n_u32(0); 1])));
			v74 = lda_u8(v73, v71);
			v77 = and_r(v69, ceq_r(v74, splat((45i64 as i32) as u32)));
			v78 = lda_u8(v73, v71);
			v80 = ceq_r(v78, splat((45i64 as i32) as u32));
			v81 = v80;
			v82 = bic_r(v71, v81);
			v83 = lda_u8(v73, v82);
			v88 = and_r(v69, orr_r(v80, ceq_r(v83, splat((43i64 as i32) as u32))));
			v89 = and_r(v40, v88);
			v91 = bsl_r(v89, add_r(v66, splat(1u32 as u32)), v66);
			v93 = ceq_r(v91, v68);
			v94 = and_r(v40, v93);
			v95 = orr_r(v39, v94);
			v96 = bic_r(v40, v95);
			v97 = any(&v96);
			if v97 {
				v102 = v77;
				v103 = bic_r(v96, v102);
				v104 = bsl_w(v103, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v107, v108, v109, v110, v111) = (v96, v91, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v95);
				'l6: loop {
					'b11: {
						v112 = any(&v107);
						if v112 {
							v121 = clt_r(v108, v68);
							v122 = and_r(v107, v121);
							v123 = any(&v122);
							if v123 {
								v128 = lda_u8(add64(v64, cat_w(v108, R([vdupq_n_u32(0); 1]))), v122);
								v130 = sub_r(v128, splat(48u32 as u32));
								v131 = cgt_r(v130, splat(9u32 as u32));
								v132 = v131;
								v133 = bic_r(v122, v132);
								v134 = cat_w(v130, R([vdupq_n_u32(0); 1]));
								v135 = sub64(v104, v134);
								v139 = orr_r(v131, lt64(({ let w0 = l64(v135); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v109));
								v140 = and_r(v122, v139);
								v141 = bsl_r(v140, splat(if false { u32::MAX } else { 0 }), v110);
								v142 = orr_r(v111, v140);
								v143 = bic_r(v122, v142);
								v146 = bsl_w(v143, add64(mul64(v109, splat64(10u64 as u64)), v134), v109);
								v147 = any(&v143);
								if v147 {
									v151 = bsl_r(v143, add_r(v108, splat(1u32 as u32)), v108);
									(v107, v108, v109, v110, v111) = (v143, v151, v146, v141, v142);
									continue 'l6;
								} else {
									(v114, v115, v116) = (v142, v146, v141);
									break 'b11;
								}
							} else {
								(v114, v115, v116) = (v111, v109, v110);
								break 'b11;
							}
						} else {
							(v114, v115, v116) = (v111, v109, v110);
							break 'b11;
						}
					}
					v117 = bic_r(v96, v114);
					v118 = any(&v117);
					if v118 {
						v154 = bic_r(v117, v102);
						v156 = sub64(splat64(0u64 as u64), v115);
						sta_u64(a2, v117, bsl_w(v154, v115, v156));
						v160 = bsl_r(v117, splat(if true { u32::MAX } else { 0 }), v116);
						v100 = v160;
						break 'b5;
					} else {
						v100 = v116;
						break 'b5;
					}
				}
			} else {
				v100 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v100 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v100;
}

/// `consolidate_enckeys_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b53ce8d94239877(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: u64;
	let mut v68: u64;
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
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i9203dbfee4168b19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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

/// `rel_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b8b5ca8e39c3831(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: bool;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2) & 15] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v2, v6);
		v8 = any(&v7);
		if v8 {
			v11 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v13 = lda_u32(add64(a0, splat64(40u64 as u64)), v2);
			v14 = add_r(v11, v13);
			v18 = v14;
			break 'b3;
		} else {
			v16 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `own_len`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b9bde1ca668e064(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	'b3: {
		v1 = k;
		v9 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v10 = v9;
		v11 = and_r(v1, v10);
		v12 = bic_r(v1, v10);
		v14 = lda_u64(add64(a0, splat64(8u64 as u64)), v11);
		v16 = lda_u32(add64(v14, splat64(4u64 as u64)), v11);
		v17 = any(&v12);
		if v17 {
			v19 = lda_u64(a0, v12);
			v21 = lda_u32(add64(a0, splat64(16u64 as u64)), v12);
			v26 = lda_u32(add64(v19, cat_w(add_r(add_r(v21, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v12);
			v27 = bsl_r(v12, v26, v16);
			v30 = v27;
			break 'b3;
		} else {
			v30 = v16;
			break 'b3;
		}
	}
	return v30;
}

/// `phase_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bb4c3ddbc5b9e5b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	'b3: {
		v2 = k;
		v18 = lda_u64(a1, v2);
		v20 = lda_u32(add64(a1, splat64(36u64 as u64)), v2);
		v21 = mul_r(splat(4u32 as u32), a2);
		v25 = lda_u32(add64(v18, cat_w(add_r(v20, v21), R([vdupq_n_u32(0); 1]))), v2);
		v27 = lda_u32(add64(a0, splat64(208u64 as u64)), v2);
		v28 = (words1(v27)[first(&v2) & 15] as u32);
		v29 = ia9aaa4acf4011e09(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a0, v28, v25);
		v30 = lda_u64(a1, v2);
		v32 = lda_u32(add64(a1, splat64(40u64 as u64)), v2);
		v36 = lda_u32(add64(v30, cat_w(add_r(v32, v21), R([vdupq_n_u32(0); 1]))), v2);
		v37 = cne_r(v36, splat(1u32 as u32));
		v40 = and_r(v37, ceq_r(v29, splat(4294967295u32 as u32)));
		v41 = and_r(v2, v40);
		v42 = any(&v41);
		if v42 {
			v44 = lda_u64(a1, v41);
			{ let a = l64(add64(v44, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); let b = bits(&v41); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v49 = ceq_r(v37, R([vdupq_n_u32(0); 1]));
		v52 = and_r(v49, cne_r(v29, splat(4294967295u32 as u32)));
		v53 = and_r(v2, v52);
		v54 = any(&v53);
		if v54 {
			v56 = lda_u64(a1, v53);
			{ let a = l64(add64(v56, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v53); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v61 = v49;
		v62 = and_r(v2, v61);
		v64 = lda_u64(add64(a0, splat64(176u64 as u64)), v62);
		v66 = and_r(v49, ne64(v64, splat64(0u64 as u64)));
		v67 = v66;
		v68 = and_r(v2, v67);
		v70 = lda_u64(add64(a0, splat64(184u64 as u64)), v68);
		v72 = lda_u32(add64(v70, splat64(8u64 as u64)), v68);
		v74 = and_r(v66, cne_r(v72, splat(0u32 as u32)));
		v75 = v74;
		v76 = and_r(v2, v75);
		v77 = any(&v76);
		if v77 {
			v79 = i04f949c37fb6fa34(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v76, a0, a1, a2);
			v81 = bsl_r(v76, ceq_r(v79, R([vdupq_n_u32(0); 1])), v74);
			v84 = v81;
			break 'b9;
		} else {
			v84 = v74;
			break 'b9;
		}
	}
	'b12: {
		v85 = v84;
		v86 = and_r(v2, v85);
		v87 = any(&v86);
		if v87 {
			v89 = lda_u64(a1, v86);
			{ let a = l64(add64(v89, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v86); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b12;
		} else {
			break 'b12;
		}
	}
	v94 = lda_u64(a1, v2);
	v96 = lda_u32(add64(a1, splat64(44u64 as u64)), v2);
	v99 = add64(v94, cat_w(add_r(v96, v21), R([vdupq_n_u32(0); 1])));
	v100 = v37;
	v101 = bic_r(v2, v100);
	sta_u32(v99, v2, bsl_r(v101, splat(4294967295u32 as u32), v29));
	return ;
}

/// `sk_reading`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bbf8767d51f5ad9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64) -> R<1> {
	let mut v8: R<1>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v71: u32;
	let mut v79: R<2>;
	let mut v80: u32;
	let mut v103: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v115: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v145: R<1>;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v141: bool;
	let mut v149: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v197: R<2>;
	let mut v206: R<1>;
	let mut v207: u64;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v212: bool;
	let mut v204: bool;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v180: u64;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v426: u64;
	let mut v431: R<1>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v277: R<1>;
	let mut v278: u64;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v283: bool;
	let mut v275: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v346: R<1>;
	let mut v347: u64;
	let mut v348: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v327: u64;
	let mut v351: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v259: u64;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v407: R<2>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v388: R<2>;
	let mut v392: u64;
	'b5: {
		v8 = k;
		v24 = fla((cx.fp as u64).wrapping_add(1024), 24);
		{ let i = words1(iota(0)); stj_u64(v8, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(1024)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(1032), 24);
		{ let i = words1(iota(0)); stj_u32(v8, a1, |j| (((cx.fp as u64).wrapping_add(1032)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v28 = fla((cx.fp as u64).wrapping_add(1036), 24);
		{ let i = words1(iota(0)); stj_u32(v8, a2, |j| (((cx.fp as u64).wrapping_add(1036)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v30 = fla((cx.fp as u64).wrapping_add(1040), 24);
		{ let i = words1(iota(0)); stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1040)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v32 = ifb657d32b531bdb1(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v8, v24);
		v35 = cne_r(v32, splat(1u32 as u32));
		v36 = and_r(v8, v35);
		v37 = bic_r(v8, v36);
		v38 = any(&v37);
		if v38 {
			'b7: {
				v40 = ifb657d32b531bdb1(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
				v41 = v40;
				v42 = i400ba02235a70f56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
				if v38 {
					(v47, v48, v49) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
					'l6: loop {
						v50 = ifb657d32b531bdb1(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
						v51 = v50;
						v53 = cgt_r(v51, splat(40u32 as u32));
						v54 = bic_r(v37, v53);
						v59 = add64(v47, bsl_w(v54, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(splat(40u32 as u32), v51), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64)));
						v61 = ceq_r(v51, splat(0u32 as u32));
						v62 = bic_r(v37, v61);
						v64 = add_r(v48, bsl_r(v62, splat(0u32 as u32), splat(1u32 as u32)));
						if v38 {
							v71 = v49.wrapping_add(1u32);
							if v38 {
								if ((v71 < 256u32)) {
									(v47, v48, v49) = (v59, v64, v71);
									continue 'l6;
								} else {
									(v66, v67) = (v59, v64);
									break 'b7;
								}
							} else {
								(v66, v67) = (v59, v64);
								break 'b7;
							}
						} else {
							(v66, v67) = (v59, v64);
							break 'b7;
						}
					}
				} else {
					(v66, v67) = (splat64(0u64 as u64), splat(0u32 as u32));
					break 'b7;
				}
			}
			'b15: {
				if v38 {
					(v79, v80) = (splat64(0u64 as u64), 0u32);
					'l14: loop {
						v81 = i400ba02235a70f56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
						v83 = shr64(v81, (1u64 as u32) % 64);
						v89 = sx64((lo::<1, 2>(eor_r(v83, sub64(R([vdupq_n_u32(0); 2]), and_r(v81, splat64(1u64 as u64)))))));
						v91 = lt64s(v89, splat64((0i64 as i64) as u64));
						v92 = bic_r(v37, v91);
						v95 = bsl_w(v92, v89, sub64(R([vdupq_n_u32(0); 2]), v89));
						v97 = add64(v79, mul64(v95, v95));
						v99 = lt64(v97, v79);
						v100 = bic_r(v37, v99);
						v101 = bsl_w(v100, v97, splat64(18446744073709551615u64 as u64));
						if v38 {
							v115 = v80.wrapping_add(1u32);
							if v38 {
								if ((v115 < 256u32)) {
									(v79, v80) = (v101, v115);
									continue 'l14;
								} else {
									v103 = v101;
									break 'b15;
								}
							} else {
								v103 = v101;
								break 'b15;
							}
						} else {
							v103 = v101;
							break 'b15;
						}
					}
				} else {
					v103 = splat64(0u64 as u64);
					break 'b15;
				}
			}
			v104 = i400ba02235a70f56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
			v105 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v107 = ceq_r(v105, R([vdupq_n_u32(0); 1]));
			v108 = and_r(v37, v107);
			v109 = orr_r(v36, v108);
			v110 = bic_r(v37, v109);
			v111 = any(&v110);
			if v111 {
				'b30: {
					v124 = ceq_r(v41, splat(0u32 as u32));
					v125 = and_r(v110, v124);
					v126 = bic_r(v110, v124);
					v127 = any(&v125);
					if v127 {
						v131 = lt64(splat64(64u64 as u64), v104);
						v132 = and_r(v125, v131);
						v133 = orr_r(v109, v132);
						v134 = bic_r(v125, v133);
						v135 = any(&v134);
						if v135 {
							(v145, v146, v147, v148) = (v134, 0u64, splat64((0i64 as i64) as u64), splat64(0u64 as u64));
							'l31: loop {
								v149 = any(&v145);
								if v149 {
									v151 = lt64(splat64(v146 as u64), v104);
									v152 = v151;
									v153 = and_r(v145, v152);
									v154 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
									v156 = and_r(v151, v154);
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										v161 = i400ba02235a70f56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v157, v24);
										v162 = i400ba02235a70f56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v157, v24);
										v165 = lt64s(splat64((0i64 as i64) as u64), v162);
										v166 = bic_r(v157, v165);
										v168 = cat_w(bsl_r(v166, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
										v172 = bsl_w(v157, add64(v147, v168), v147);
										v175 = bsl_w(v157, add64(v148, mul64(v162, v162)), v148);
										v176 = bic_r(v157, v133);
										v177 = any(&v176);
										if v177 {
											v180 = v146.wrapping_add(1u64);
											(v145, v146, v147, v148) = (v176, v180, v172, v175);
											continue 'l31;
										} else {
											(v138, v139, v140) = (v133, v175, v172);
											break 'b30;
										}
									} else {
										(v138, v139, v140) = (v133, v148, v147);
										break 'b30;
									}
								} else {
									(v138, v139, v140) = (v133, v148, v147);
									break 'b30;
								}
							}
						} else {
							(v138, v139, v140) = (v133, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b30;
						}
					} else {
						(v138, v139, v140) = (v109, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
						break 'b30;
					}
				}
				'b38: {
					v141 = any(&v126);
					if v141 {
						'b42: {
							v184 = ceq_r(v41, splat(1u32 as u32));
							v185 = and_r(v126, v184);
							v186 = bic_r(v126, v184);
							v187 = any(&v185);
							if v187 {
								v197 = i400ba02235a70f56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v185, v24);
								(v206, v207, v208, v209, v210, v211) = (v185, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v138, v139);
								'l41: loop {
									'b55: {
										v212 = any(&v206);
										if v212 {
											v221 = lt64(splat64(v207 as u64), v104);
											v222 = v221;
											v223 = and_r(v206, v222);
											v224 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v226 = and_r(v221, v224);
											v227 = and_r(v206, v226);
											v228 = any(&v227);
											if v228 {
												'b62: {
													v231 = i400ba02235a70f56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v227, v24);
													v233 = bsl_w(v227, add64(v208, v231), v208);
													v234 = (v207 > 0u64);
													if v234 {
														v238 = bsl_r(v227, eq64(v231, splat64(0u64 as u64)), splat(if v234 { u32::MAX } else { 0 }));
														v241 = v238;
														break 'b62;
													} else {
														v241 = splat(if v234 { u32::MAX } else { 0 });
														break 'b62;
													}
												}
												'b74: {
													v244 = orr_r(v241, ge64(v233, splat64(4096u64 as u64)));
													v245 = and_r(v227, v244);
													v246 = bsl_r(v245, splat(if false { u32::MAX } else { 0 }), v209);
													v247 = orr_r(v210, v245);
													v248 = bic_r(v227, v247);
													v249 = any(&v248);
													if v249 {
														v251 = i400ba02235a70f56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v248, v24);
														v254 = bsl_w(v248, add64(v211, mul64(v251, v251)), v211);
														v257 = v254;
														break 'b74;
													} else {
														v257 = v211;
														break 'b74;
													}
												}
												if v249 {
													v259 = v207.wrapping_add(1u64);
													(v206, v207, v208, v209, v210, v211) = (v248, v259, v233, v246, v247, v257);
													continue 'l41;
												} else {
													(v214, v215, v216) = (v247, v246, v257);
													break 'b55;
												}
											} else {
												(v214, v215, v216) = (v210, v209, v211);
												break 'b55;
											}
										} else {
											(v214, v215, v216) = (v210, v209, v211);
											break 'b55;
										}
									}
									v217 = bic_r(v185, v214);
									v219 = bsl_w(v217, v104, v140);
									(v200, v201, v202, v203) = (v215, v214, v219, v216);
									break 'b42;
								}
							} else {
								(v200, v201, v202, v203) = (splat(if false { u32::MAX } else { 0 }), v138, v140, v139);
								break 'b42;
							}
						}
						v204 = any(&v186);
						if v204 {
							'b61: {
								v263 = ceq_r(v41, splat(2u32 as u32));
								v264 = and_r(v186, v263);
								v265 = bic_r(v186, v263);
								v266 = any(&v264);
								if v266 {
									(v277, v278, v279, v280, v281, v282) = (v264, 0u64, v200, v201, v202, v203);
									'l60: loop {
										'b71: {
											v283 = any(&v277);
											if v283 {
												v296 = lt64(splat64(v278 as u64), v104);
												v297 = v296;
												v298 = and_r(v277, v297);
												v299 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
												v301 = and_r(v296, v299);
												v302 = and_r(v277, v301);
												v303 = any(&v302);
												if v303 {
													v306 = i400ba02235a70f56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v302, v24);
													v307 = i400ba02235a70f56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v302, v24);
													v309 = ge64(v306, splat64(4294967296u64 as u64));
													v310 = and_r(v302, v309);
													v311 = bsl_r(v310, splat(if false { u32::MAX } else { 0 }), v279);
													v312 = orr_r(v280, v310);
													v313 = bic_r(v302, v312);
													v315 = lt64(splat64(0u64 as u64), v307);
													v316 = and_r(v313, v315);
													v320 = bsl_w(v316, add64(v281, splat64(1u64 as u64)), v281);
													v323 = bsl_w(v316, add64(v282, mul64(v307, v307)), v282);
													v324 = any(&v313);
													if v324 {
														v327 = v278.wrapping_add(1u64);
														(v277, v278, v279, v280, v281, v282) = (v313, v327, v311, v312, v320, v323);
														continue 'l60;
													} else {
														(v285, v286, v287, v288) = (v312, v311, v320, v323);
														break 'b71;
													}
												} else {
													(v285, v286, v287, v288) = (v280, v279, v281, v282);
													break 'b71;
												}
											} else {
												(v285, v286, v287, v288) = (v280, v279, v281, v282);
												break 'b71;
											}
										}
										v289 = bic_r(v264, v285);
										v291 = lt64(splat64(1024u64 as u64), v104);
										v292 = and_r(v289, v291);
										v293 = bsl_r(v292, splat(if false { u32::MAX } else { 0 }), v286);
										v294 = orr_r(v285, v292);
										(v271, v272, v273, v274) = (v293, v294, v287, v288);
										break 'b61;
									}
								} else {
									(v271, v272, v273, v274) = (v200, v201, v202, v203);
									break 'b61;
								}
							}
							v275 = any(&v265);
							if v275 {
								'b78: {
									v331 = ceq_r(v41, splat(3u32 as u32));
									v332 = and_r(v265, v331);
									v333 = bic_r(v265, v331);
									v334 = any(&v332);
									if v334 {
										(v346, v347, v348, v349, v350) = (v332, 0u64, splat64(0u64 as u64), v271, v272);
										'l77: loop {
											'b85: {
												v351 = any(&v346);
												if v351 {
													v358 = lt64(splat64(v347 as u64), v104);
													v359 = v358;
													v360 = and_r(v346, v359);
													v361 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
													v363 = and_r(v358, v361);
													v364 = and_r(v346, v363);
													v365 = any(&v364);
													if v365 {
														'b90: {
															v368 = i400ba02235a70f56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v364, v24);
															v370 = bsl_w(v364, add64(v348, v368), v348);
															v371 = (v347 > 0u64);
															if v371 {
																v375 = bsl_r(v364, eq64(v368, splat64(0u64 as u64)), splat(if v371 { u32::MAX } else { 0 }));
																v378 = v375;
																break 'b90;
															} else {
																v378 = splat(if v371 { u32::MAX } else { 0 });
																break 'b90;
															}
														}
														'b93: {
															v381 = orr_r(v378, ge64(v370, splat64(8192u64 as u64)));
															v382 = and_r(v364, v381);
															v383 = bsl_r(v382, splat(if false { u32::MAX } else { 0 }), v349);
															v384 = orr_r(v350, v382);
															v385 = bic_r(v364, v384);
															v386 = any(&v385);
															if v386 {
																v388 = i400ba02235a70f56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v385, v24);
																break 'b93;
															} else {
																break 'b93;
															}
														}
														if v386 {
															v392 = v347.wrapping_add(1u64);
															(v346, v347, v348, v349, v350) = (v385, v392, v370, v383, v384);
															continue 'l77;
														} else {
															(v353, v354) = (v384, v383);
															break 'b85;
														}
													} else {
														(v353, v354) = (v350, v349);
														break 'b85;
													}
												} else {
													(v353, v354) = (v350, v349);
													break 'b85;
												}
											}
											v355 = bic_r(v332, v353);
											v356 = any(&v355);
											if v356 {
												v395 = i2a22520c3af79eb6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v355, v66, v67, v42);
												v397 = bsl_w(v355, v395, v273);
												v398 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v355, v42, v42);
												v400 = lt64(v103, v42);
												v401 = bic_r(v355, v400);
												v403 = lt64(v398, v103);
												v404 = bic_r(v401, v403);
												v407 = bsl_w(v355, bsl_w(v401, bsl_w(v404, v103, v398), v42), v274);
												(v339, v340, v341, v342) = (v354, v353, v397, v407);
												break 'b78;
											} else {
												(v339, v340, v341, v342) = (v354, v353, v273, v274);
												break 'b78;
											}
										}
									} else {
										(v339, v340, v341, v342) = (v271, v272, v273, v274);
										break 'b78;
									}
								}
								v343 = bsl_r(v333, splat(if false { u32::MAX } else { 0 }), v339);
								v344 = orr_r(v340, v333);
								(v190, v191, v192, v193) = (v344, v343, v341, v342);
								break 'b38;
							} else {
								(v190, v191, v192, v193) = (v272, v271, v273, v274);
								break 'b38;
							}
						} else {
							(v190, v191, v192, v193) = (v201, v200, v202, v203);
							break 'b38;
						}
					} else {
						(v190, v191, v192, v193) = (v138, splat(if false { u32::MAX } else { 0 }), v140, v139);
						break 'b38;
					}
				}
				v194 = bic_r(v110, v190);
				v195 = any(&v194);
				if v195 {
					v410 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v411 = ceq_r(v410, R([vdupq_n_u32(0); 1]));
					v412 = v411;
					v413 = bic_r(v194, v412);
					v414 = ld_u32(((cx.fp as u64).wrapping_add(1032)) as *const u8, iota(0), 24);
					v417 = orr_r(v411, cne_r(v414, a2));
					v418 = and_r(v194, v417);
					v419 = bsl_r(v418, splat(if false { u32::MAX } else { 0 }), v191);
					v420 = orr_r(v190, v418);
					v421 = bic_r(v194, v420);
					v422 = any(&v421);
					if v422 {
						(((a3 as u64)) as *mut u64).write_unaligned((l64(v42)[last(&v421)] as u64));
						v426 = a3.wrapping_add(8u64);
						(((v426 as u64)) as *mut u64).write_unaligned((l64(v192)[last(&v421)] as u64));
						(((a3.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned((l64(v193)[last(&v421)] as u64));
						v431 = bsl_r(v421, splat(if true { u32::MAX } else { 0 }), v419);
						v45 = v431;
						break 'b5;
					} else {
						v45 = v419;
						break 'b5;
					}
				} else {
					v45 = v191;
					break 'b5;
				}
			} else {
				v45 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v45 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v45;
}

/// `xt_full`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c1f2f0a4e1b95fd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	v0 = k;
	v14 = (cx.fp as u64).wrapping_add(9984);
	core::ptr::copy((a0 as u64) as *const u8, (v14 as u64) as *mut u8, 176);
	v16 = (cx.fp as u64).wrapping_add(10160);
	(((v16 as u64)) as *mut u64).write_unaligned(a1);
	v18 = (cx.fp as u64).wrapping_add(10168);
	(((v18 as u64)) as *mut u64).write_unaligned(a2);
	v20 = (cx.fp as u64).wrapping_add(10176);
	(((v20 as u64)) as *mut u64).write_unaligned(a3);
	v22 = (cx.fp as u64).wrapping_add(10184);
	(((v22 as u64)) as *mut u32).write_unaligned(a4);
	v24 = v14.wrapping_add(208u64);
	core::ptr::copy((a5 as u64) as *const u8, (v24 as u64) as *mut u8, 56);
	v26 = (cx.fp as u64).wrapping_add(10248);
	(((v26 as u64)) as *mut u32).write_unaligned(a6);
	v28 = (cx.fp as u64).wrapping_add(10252);
	(((v28 as u64)) as *mut u32).write_unaligned(a7);
	v30 = (cx.fp as u64).wrapping_add(10256);
	(((v30 as u64)) as *mut u32).write_unaligned(a8);
	v32 = (cx.fp as u64).wrapping_add(10260);
	(((v32 as u64)) as *mut u32).write_unaligned(a9);
	v34 = (cx.fp as u64).wrapping_add(10264);
	(((v34 as u64)) as *mut u32).write_unaligned(a10);
	v36 = (cx.fp as u64).wrapping_add(10268);
	(((v36 as u64)) as *mut u32).write_unaligned(a11);
	v38 = (cx.fp as u64).wrapping_add(19456);
	core::ptr::copy((v14 as u64) as *const u8, (v38 as u64) as *mut u8, 288);
	return ;
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c5c08007d417465(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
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
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v142: u32;
	let mut v144: u32;
	let mut v145: bool;
	let mut v149: u32;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v162: bool;
	let mut v159: u32;
	let mut v160: bool;
	let mut v155: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: u32;
	let mut v172: u32;
	let mut v175: R<1>;
	let mut v176: u32;
	let mut v262: R<1>;
	let mut v263: u32;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v177: bool;
	let mut v272: R<1>;
	let mut v273: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v276: bool;
	let mut v483: u64;
	let mut v484: u64;
	let mut v185: u32;
	let mut v190: u64;
	let mut v191: u32;
	let mut v197: u32;
	let mut v198: bool;
	let mut v199: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v289: u32;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v214: u32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v304: u32;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v333: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v230: u32;
	let mut v232: u32;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v236: bool;
	let mut v328: u32;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v475: u32;
	let mut v238: bool;
	let mut v353: u32;
	let mut v354: u64;
	let mut v355: u32;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v363: u32;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v257: u32;
	let mut v369: R<1>;
	let mut v370: u32;
	let mut v371: R<1>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v384: u32;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v393: u32;
	let mut v399: u32;
	let mut v400: bool;
	let mut v401: bool;
	let mut v403: bool;
	let mut v404: bool;
	let mut v407: R<1>;
	let mut v408: R<2>;
	let mut v467: u32;
	let mut v413: i32;
	let mut v418: i32;
	let mut v416: i32;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v464: u32;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v446: bool;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v460: R<1>;
	let mut v462: R<2>;
	v10 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	v67 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(16u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v10, v101);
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
		v112 = and_r(v10, v111);
		v113 = bic_r(v10, v112);
		v114 = any(&v113);
		if v114 {
			v126 = cne_r(v94, splat(0u32 as u32));
			v127 = and_r(v113, v126);
			v128 = orr_r(v112, v127);
			v129 = bic_r(v113, v128);
			v130 = any(&v129);
			if v130 {
				'b17: {
					v134 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v135 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v66, v134);
					v137 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v138 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v66, v137);
					v140 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v142 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v144 = (((v138.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v145 = (v142 == 4u32);
					if v145 {
						'b18: {
							v149 = (((v138.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v150 = (v149 == 0u32);
							if v150 {
								v162 = v150;
								break 'b18;
							} else {
								v159 = (((v138.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
								v160 = (v159 != 0u32);
								v162 = v160;
								break 'b18;
							}
						}
						v163 = splat(if v162 { u32::MAX } else { 0 });
						v164 = and_r(v129, v163);
						v165 = orr_r(v128, v164);
						v166 = bic_r(v129, v165);
						v167 = any(&v166);
						if v167 {
							v170 = (((v138.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v172 = (((v138.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
							(v175, v176) = (v166, 0u32);
							'l25: loop {
								v177 = any(&v175);
								if v177 {
									v180 = splat(if ((v176 < v144)) { u32::MAX } else { 0 });
									v181 = and_r(v175, v180);
									v182 = any(&v181);
									if v182 {
										'b42: {
											v185 = 8u32.wrapping_mul(v176);
											v190 = v138.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(5u32))) as u64)));
											v191 = (((v190 as u64)) as *const u32).read_unaligned();
											v197 = (((v138.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
											v198 = (v197 != 0u32);
											v199 = (v170 == 1u32);
											if v199 {
												v203 = bsl_r(v181, splat(if ((v191 == 1u32)) { u32::MAX } else { 0 }), splat(if v199 { u32::MAX } else { 0 }));
												v206 = v203;
												break 'b42;
											} else {
												v206 = splat(if v199 { u32::MAX } else { 0 });
												break 'b42;
											}
										}
										'b53: {
											v207 = v206;
											v208 = and_r(v181, v207);
											v214 = (((base_on(&v208, (v138.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(4u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v217 = and_r(v206, splat(if ((v214 == v172)) { u32::MAX } else { 0 }));
											v218 = and_r(v181, v217);
											v219 = bic_r(v181, v217);
											v220 = any(&v218);
											if v220 {
												v223 = splat(if ((!v198)) { u32::MAX } else { 0 });
												v224 = bic_r(v218, v223);
												v227 = splat(if ((4294967295u32.wrapping_sub(v197) <= v172)) { u32::MAX } else { 0 });
												v228 = bic_r(v224, v227);
												v230 = (words1(bsl_r(v228, splat(7u32 as u32), splat(2u32 as u32)))[first(&v224) & 15] as u32);
												v232 = (words1(bsl_r(v224, splat(v230 as u32), splat(5u32 as u32)))[first(&v218) & 15] as u32);
												(((v190 as u64)) as *mut u32).write_unaligned(v232);
												break 'b53;
											} else {
												break 'b53;
											}
										}
										'b67: {
											v236 = any(&v219);
											if v236 {
												'b72: {
													v238 = (v170 == 2u32);
													if v238 {
														v245 = bsl_r(v219, splat(if ((v191 == 3u32)) { u32::MAX } else { 0 }), splat(if v238 { u32::MAX } else { 0 }));
														v248 = v245;
														break 'b72;
													} else {
														v248 = splat(if v238 { u32::MAX } else { 0 });
														break 'b72;
													}
												}
												v250 = and_r(v248, splat(if v198 { u32::MAX } else { 0 }));
												v251 = and_r(v219, v250);
												v252 = any(&v251);
												if v252 {
													(((v190 as u64)) as *mut u32).write_unaligned(6u32);
													break 'b67;
												} else {
													break 'b67;
												}
											} else {
												break 'b67;
											}
										}
										v241 = bic_r(v181, v165);
										v242 = any(&v241);
										if v242 {
											v257 = v176.wrapping_add(1u32);
											(v175, v176) = (v241, v257);
											continue 'l25;
										} else {
											(v153, v154) = (v166, v165);
											break 'b17;
										}
									} else {
										(v153, v154) = (v166, v165);
										break 'b17;
									}
								} else {
									(v153, v154) = (v166, v165);
									break 'b17;
								}
							}
						} else {
							(v153, v154) = (v166, v165);
							break 'b17;
						}
					} else {
						(v153, v154) = (v129, v128);
						break 'b17;
					}
				}
				v155 = any(&v153);
				if v155 {
					'b27: {
						if v155 {
							(v262, v263, v264) = (v153, 0u32, splat64(0u64 as u64));
							'l26: loop {
								(v272, v273, v274, v275) = (v262, 0u32, splat(0u32 as u32), splat(0u32 as u32));
								'l30: loop {
									'b41: {
										v276 = any(&v272);
										if v276 {
											v284 = splat(if ((v273 < v144)) { u32::MAX } else { 0 });
											v285 = and_r(v272, v284);
											v286 = any(&v285);
											if v286 {
												'b49: {
													v289 = i09ec9fffa5d2d06a(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v285, v135, v138, v273, v140, v142);
													v291 = splat(if ((v289 != v263)) { u32::MAX } else { 0 });
													v292 = and_r(v285, v291);
													v293 = bic_r(v285, v292);
													v294 = bic_r(v293, v154);
													v295 = any(&v294);
													if v295 {
														v304 = (((v138.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v273).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v306 = splat(if ((v304 != 6u32)) { u32::MAX } else { 0 });
														v307 = bic_r(v294, v306);
														v308 = bsl_r(v307, splat(0u32 as u32), splat(1u32 as u32));
														v309 = (v304 == 6u32);
														v312 = splat(if ((v309 | ((v304 == 7u32)))) { u32::MAX } else { 0 });
														v313 = bic_r(v294, v312);
														v317 = bsl_r(v294, add_r(v274, add_r(v308, bsl_r(v313, splat(0u32 as u32), splat(1u32 as u32)))), v274);
														v318 = and_r(v294, v312);
														v320 = bsl_r(v318, add_r(v275, splat(1u32 as u32)), v275);
														(v323, v324) = (v317, v320);
														break 'b49;
													} else {
														(v323, v324) = (v274, v275);
														break 'b49;
													}
												}
												v325 = bic_r(v285, v154);
												v326 = any(&v325);
												if v326 {
													v328 = v273.wrapping_add(1u32);
													(v272, v273, v274, v275) = (v325, v328, v323, v324);
													continue 'l30;
												} else {
													(v278, v279) = (v324, v323);
													break 'b41;
												}
											} else {
												(v278, v279) = (v275, v274);
												break 'b41;
											}
										} else {
											(v278, v279) = (v275, v274);
											break 'b41;
										}
									}
									'b52: {
										v280 = bic_r(v262, v154);
										v281 = any(&v280);
										if v281 {
											'b56: {
												if v145 {
													(((v138.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v263)) as u64))) as u64)) as *mut u32).write_unaligned((words1(v278)[last(&v280)] as u32));
													break 'b56;
												} else {
													break 'b56;
												}
											}
											v343 = ceq_r(v279, splat(0u32 as u32));
											v344 = and_r(v280, v343);
											v345 = bic_r(v280, v344);
											v346 = bic_r(v345, v154);
											v347 = any(&v346);
											if v347 {
												v353 = (((v80.wrapping_add((((2u32.wrapping_add(v263) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v354 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v346, v66, v353);
												v355 = (words1(v279)[first(&v346) & 15] as u32);
												v356 = iee9044bbf773ab57(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v346, v354, v355);
												v358 = ceq_r(v356, splat(4294967295u32 as u32));
												v359 = bic_r(v346, v358);
												v360 = bsl_r(v359, v356, splat(268435455u32 as u32));
												if v347 {
													(v363, v364, v365) = (0u32, v360, v264);
													'l75: loop {
														(v369, v370, v371, v372) = (v346, 0u32, v364, v365);
														'l78: loop {
															'b83: {
																v373 = any(&v369);
																if v373 {
																	v379 = splat(if ((v370 < v144)) { u32::MAX } else { 0 });
																	v380 = and_r(v369, v379);
																	v381 = any(&v380);
																	if v381 {
																		'b90: {
																			v384 = i09ec9fffa5d2d06a(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v380, v135, v138, v370, v140, v142);
																			v386 = splat(if ((v384 != v263)) { u32::MAX } else { 0 });
																			v387 = and_r(v380, v386);
																			v388 = bic_r(v380, v387);
																			v389 = bic_r(v388, v154);
																			v390 = any(&v389);
																			if v390 {
																				'b93: {
																					v393 = 8u32.wrapping_mul(v370);
																					v399 = (((v138.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v393.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																					v400 = (v399 != 6u32);
																					v401 = (v399 == 6u32);
																					v403 = (v401 | ((v399 == 7u32)));
																					v404 = (v363 != 0u32);
																					if v404 {
																						v413 = (((!v403)) as i32);
																						v418 = v413;
																						break 'b93;
																					} else {
																						v416 = (((!v400)) as i32);
																						v418 = v416;
																						break 'b93;
																					}
																				}
																				v420 = splat(if ((v418 != 0)) { u32::MAX } else { 0 });
																				v421 = and_r(v389, v420);
																				v422 = orr_r(v387, v421);
																				v423 = bic_r(v389, v422);
																				v424 = bic_r(v423, v154);
																				v425 = any(&v424);
																				if v425 {
																					'b102: {
																						if v404 {
																							v429 = bsl_r(v424, splat(if v400 { u32::MAX } else { 0 }), splat(if v404 { u32::MAX } else { 0 }));
																							v432 = v429;
																							break 'b102;
																						} else {
																							v432 = splat(if v404 { u32::MAX } else { 0 });
																							break 'b102;
																						}
																					}
																					'b105: {
																						v433 = v432;
																						v434 = and_r(v424, v433);
																						v435 = bic_r(v424, v433);
																						v436 = any(&v434);
																						if v436 {
																							(((v138.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v393.wrapping_add(6u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v371)[last(&v434)] as u32));
																							break 'b105;
																						} else {
																							break 'b105;
																						}
																					}
																					'b108: {
																						v446 = any(&v435);
																						if v446 {
																							(((v138.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v393.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v371)[last(&v435)] as u32));
																							break 'b108;
																						} else {
																							break 'b108;
																						}
																					}
																					v457 = cne_r(v371, splat(268435455u32 as u32));
																					v458 = and_r(v424, v457);
																					v460 = bsl_r(v458, add_r(v371, splat(1u32 as u32)), v371);
																					v462 = bsl_w(v458, add64(v372, splat64(1u64 as u64)), v372);
																					(v407, v408) = (v460, v462);
																					break 'b90;
																				} else {
																					(v407, v408) = (v371, v372);
																					break 'b90;
																				}
																			} else {
																				(v407, v408) = (v371, v372);
																				break 'b90;
																			}
																		}
																		v409 = bic_r(v380, v154);
																		v410 = any(&v409);
																		if v410 {
																			v464 = v370.wrapping_add(1u32);
																			(v369, v370, v371, v372) = (v409, v464, v407, v408);
																			continue 'l78;
																		} else {
																			(v375, v376) = (v407, v408);
																			break 'b83;
																		}
																	} else {
																		(v375, v376) = (v371, v372);
																		break 'b83;
																	}
																} else {
																	(v375, v376) = (v371, v372);
																	break 'b83;
																}
															}
															if v347 {
																v467 = v363.wrapping_add(1u32);
																if v347 {
																	if ((v467 < 2u32)) {
																		(v363, v364, v365) = (v467, v375, v376);
																		continue 'l75;
																	} else {
																		v333 = v376;
																		break 'b52;
																	}
																} else {
																	v333 = v376;
																	break 'b52;
																}
															} else {
																v333 = v376;
																break 'b52;
															}
														}
													}
												} else {
													v333 = v264;
													break 'b52;
												}
											} else {
												v333 = v264;
												break 'b52;
											}
										} else {
											v333 = v264;
											break 'b52;
										}
									}
									if v281 {
										v475 = v263.wrapping_add(1u32);
										if v281 {
											if ((v475 < 8u32)) {
												(v262, v263, v264) = (v280, v475, v333);
												continue 'l26;
											} else {
												v266 = v333;
												break 'b27;
											}
										} else {
											v266 = v333;
											break 'b27;
										}
									} else {
										v266 = v333;
										break 'b27;
									}
								}
							}
						} else {
							v266 = splat64(0u64 as u64);
							break 'b27;
						}
					}
					v267 = bic_r(v153, v154);
					v268 = any(&v267);
					if v268 {
						v483 = v138.wrapping_add(344u64);
						v484 = (((v483 as u64)) as *const u64).read_unaligned();
						(((v483 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v484 as u64), v266))[last(&v267)] as u64));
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

/// `po_admitted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c87ab78f3810da9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v20: i32;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v144: bool;
	let mut v163: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	'b3: {
		v5 = k;
		v20 = 0i32;
		v21 = add64(a0, splat64(208u64 as u64));
		v22 = lda_u32(v21, v5);
		v23 = ceq_r(v22, splat(4294967295u32 as u32));
		v24 = v23;
		v25 = bic_r(v5, v24);
		v26 = any(&v25);
		if v26 {
			v28 = iacae88a599bb93e8(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v25, a0, a1, a2);
			v30 = bsl_r(v25, ceq_r(v28, R([vdupq_n_u32(0); 1])), v23);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v23;
			break 'b3;
		}
	}
	'b8: {
		v34 = v33;
		v35 = and_r(v5, v34);
		v36 = bic_r(v5, v35);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v40 = lda_u32(add64(a0, splat64(180u64 as u64)), v36);
				v41 = add64(a1, splat64(24u64 as u64));
				v42 = lda_u64(v41, v36);
				v44 = lda_u64(add64(a1, splat64(32u64 as u64)), v36);
				v45 = i3062d5e6fc5ef634(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v36, a0, v42, v44, a2);
				v46 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v36, a0, v40, v45, splat(5u32 as u32));
				v47 = lda_u64(a1, v36);
				v49 = lda_u32(add64(v47, splat64(408u64 as u64)), v36);
				v50 = cat_w(v49, R([vdupq_n_u32(0); 1]));
				v51 = lda_u64(a1, v36);
				v53 = lda_u32(add64(v51, splat64(412u64 as u64)), v36);
				v54 = cat_w(v53, R([vdupq_n_u32(0); 1]));
				v55 = fla((cx.fp as u64).wrapping_add(10240), 368);
				v56 = lda_u32(v21, v36);
				v57 = lda_u64(v41, v36);
				v59 = lda_u64(add64(a1, splat64(40u64 as u64)), v36);
				v60 = fla((cx.fp as u64).wrapping_add(42752), 368);
				v61 = fla((cx.fp as u64).wrapping_add(54528), 368);
				v62 = (l64(a0)[first(&v36) & 15] as u64);
				v64 = eq64(a0, splat64(v62 as u64));
				v65 = bic_r(v36, v64);
				v66 = any(&v65);
				if v66 {
					ic4804b76b7f99a98(Cx { fp: cx.fp.wrapping_add(78336), ..cx }, v36, a0, v56);
					v72 = fla((cx.fp as u64).wrapping_add(96256), 368);
					cpyb((cx.fp as u64).wrapping_add(54528), (cx.fp as u64).wrapping_add(96256), &v36, 368);
					break 'b9;
				} else {
					ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(78336), ..cx }, v36, v62, v56);
					v76 = fla((cx.fp as u64).wrapping_add(96256), 368);
					cpyb((cx.fp as u64).wrapping_add(54528), (cx.fp as u64).wrapping_add(96256), &v36, 368);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(42752), (cx.fp as u64).wrapping_add(54528), &v36, 368);
			v80 = fla((cx.fp as u64).wrapping_add(43056), 368);
			{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(43056)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v82 = fla((cx.fp as u64).wrapping_add(43032), 368);
			{ let i = words1(iota(0)); stj_u64(v36, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(43032)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v84 = fla((cx.fp as u64).wrapping_add(43016), 368);
			{ let i = words1(iota(0)); stj_u64(v36, v57, |j| (((cx.fp as u64).wrapping_add(43016)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v86 = fla((cx.fp as u64).wrapping_add(43024), 368);
			{ let i = words1(iota(0)); stj_u64(v36, v59, |j| (((cx.fp as u64).wrapping_add(43024)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v88 = fla((cx.fp as u64).wrapping_add(66560), 368);
			cpyb((cx.fp as u64).wrapping_add(66560), (cx.fp as u64).wrapping_add(42752), &v36, 368);
			v90 = fla((cx.fp as u64).wrapping_add(22016), 368);
			cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(66560), &v36, 368);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22016), &v36, 368);
			v93 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v36, v55);
			(v95, v96, v97, v98) = (v36, v93, v35, splat(if true { u32::MAX } else { 0 }));
			'l10: loop {
				'b15: {
					v99 = any(&v95);
					if v99 {
						v107 = cne_r(v96, splat(4294967295u32 as u32));
						v108 = and_r(v95, v107);
						v109 = any(&v108);
						if v109 {
							'b20: {
								v112 = lda_u32(v21, v108);
								v113 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v108, a0, v112, v96, splat(2u32 as u32));
								v115 = ne64(v113, v46);
								v116 = and_r(v108, v115);
								v117 = bic_r(v108, v116);
								v118 = bic_r(v117, v97);
								v119 = any(&v118);
								if v119 {
									'b21: {
										v122 = lda_u32(v21, v118);
										v123 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v118, a0, v122, v96, splat(3u32 as u32));
										v124 = lda_u32(v21, v118);
										v125 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v118, a0, v124, v96, splat(4u32 as u32));
										v126 = eq64(v123, v50);
										v127 = eq64(v123, v54);
										v128 = v127;
										v129 = and_r(v118, v128);
										v130 = bic_r(v118, v128);
										v131 = any(&v129);
										if v131 {
											v139 = i719d609cefc76159(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v129, a0, a1, v125, a3);
											v140 = and_r(v139, splat(1));
											v143 = v140;
											break 'b21;
										} else {
											v143 = splat(v20 as u32);
											break 'b21;
										}
									}
									'b26: {
										v144 = any(&v130);
										if v144 {
											v146 = i48578d554d9540fe(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v130, a0, a1, a2, a3, true, v126, v125);
											v148 = bsl_r(v130, and_r(v146, splat(1)), v143);
											v151 = v148;
											break 'b26;
										} else {
											v151 = v143;
											break 'b26;
										}
									}
									v152 = cne_r(v151, R([vdupq_n_u32(0); 1]));
									v153 = i48578d554d9540fe(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v118, a0, a1, a2, a3, false, v126, v125);
									v155 = orr_r(v153, and_r(v127, v152));
									v158 = and_r(ceq_r(v152, R([vdupq_n_u32(0); 1])), v155);
									v159 = and_r(v118, v158);
									v160 = bsl_r(v159, splat(if false { u32::MAX } else { 0 }), v98);
									v161 = orr_r(v97, v159);
									(v134, v135) = (v161, v160);
									break 'b20;
								} else {
									(v134, v135) = (v97, v98);
									break 'b20;
								}
							}
							v136 = bic_r(v108, v134);
							v137 = any(&v136);
							if v137 {
								v163 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v136, v55);
								(v95, v96, v97, v98) = (v136, v163, v134, v135);
								continue 'l10;
							} else {
								(v101, v102) = (v134, v135);
								break 'b15;
							}
						} else {
							(v101, v102) = (v97, v98);
							break 'b15;
						}
					} else {
						(v101, v102) = (v97, v98);
						break 'b15;
					}
				}
				v103 = bic_r(v36, v101);
				v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v102);
				v69 = v104;
				break 'b8;
			}
		} else {
			v69 = splat(if true { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v69;
}

/// `house_hash_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c93609944a89a41(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: u64;
	let mut v68: u64;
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
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = ic246e38948154f20(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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

/// `merge_digests`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cdab94b74cbbac1(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i8d0be69c0656aa5f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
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

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cde4464c86ad286(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: i64;
	let mut v36: i64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, a1.wrapping_sub(v20), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = ic094bbbdf5b3922d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = (v38 as i64);
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = id9f114768ea574d7(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i36a7b3883057d69e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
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

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d176dd9025c028b(cx: Cx) {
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
	ife307b3495f8a8b9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

