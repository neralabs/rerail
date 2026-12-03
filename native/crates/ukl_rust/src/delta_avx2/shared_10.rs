//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `phase_ixoffs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65a9296d3f61e39f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z1; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t1, 200);
	let t3 = splat(1u32);
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5 = iota(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(8 * r), t5[r]); vst1q_u32(t6y.as_mut_ptr().add(8 * r), t4[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t7, 200);
	let t9: R<1> = R([vaddq_u32(t8[0], t3[0])]);
	let mut t10x = [0u32; 8];
	let mut t10y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t10x.as_mut_ptr().add(8 * r), t5[r]); vst1q_u32(t10y.as_mut_ptr().add(8 * r), t9[r]); }
	for j in 0..8 { t10x[j] = (t10x[j] as u32).checked_rem(t10y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t10x.as_ptr().add(0))]);
	x7 = i6aab2ab80d93d53f(l, lid0, live, x0, x2b, x2i, x5);
	let t11 = i1b936b3c7a41a160(l, lid0, live, x0, x2b, x2i, x5);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		x8 = Z1;
		let t13 = ix_on(live, t0);
		x9 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t13, 200);
		let mut t14 = live;
		loop {
			let t15: R<1> = R([vcltq_u32(x8[0], x9[0])]);
			t14 = R([vandq_u32(t14[0], t15[0])]);
			if !any(&t14) { break; }
			let t16 = bits(&t14);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut x3_j: u32 = t18[j];
					let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut x5_j: u32 = t19[j];
					let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut x6_j: u32 = t20[j];
					let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let mut x8_j: u32 = t21[j];
					let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut x9_j: u32 = t22[j];
					let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
					let mut x10_j: u32 = t23[j];
					let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut x11_j: u32 = t24[j];
					loop {
						if !(x8_j < x9_j) { break; }
						x10_j = x8_j.wrapping_add(x9_j).checked_div(2u32).unwrap_or(0);
						x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x5_j.wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as usize as u64) as u64).wrapping_add(188u64) as *const u32).read_unaligned()).wrapping_add(x10_j))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64)) as u64)).wrapping_add(20u64) as *const u32).read_unaligned()).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(200))) as usize as u64)) as u64)).wrapping_add(196u64) as *const u32).read_unaligned()).wrapping_sub(1u32)))) < (x6_j)) {
							x8_j = x10_j.wrapping_add(1u32);
						} else {
							x9_j = x10_j;
						}
					}
					let mut t25 = words1(x8);
					t25[j] = x8_j as u32;
					x8 = regs1(t25);
					let mut t26 = words1(x9);
					t26[j] = x9_j as u32;
					x9 = regs1(t26);
					let mut t27 = words1(x10);
					t27[j] = x10_j as u32;
					x10 = regs1(t27);
					let mut t28 = words1(x11);
					t28[j] = x11_j as u32;
					x11 = regs1(t28);
				}
				break;
			}
			let t29: R<1> = R([vaddq_u32(x8[0], x9[0])]);
			x10 = R([vshlq_u32(t29[0], vdupq_n_s32(-1))]);
			let t30 = iota(x1i);
			let t31 = ix_on(t14, t30);
			let t32 = ld_u64(x1b as *const u8, t31, 40);
			let t33 = ix_on(t14, t0);
			let t34 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t33, 200);
			let t35: R<1> = R([vmulq_u32(x5[0], t34[0])]);
			let t36: R<1> = R([vaddq_u32(t35[0], x10[0])]);
			let t37 = splat(4u32);
			let t38: R<1> = R([vmulq_u32(t37[0], t36[0])]);
			let t39: R<1> = R([vaddq_u32(x3[0], t38[0])]);
			let t40: R<1> = R([t39[0]]);
			let t41 = t32 + cat_w(t40, Z1);
			x11 = lda_u32(t41, t14);
			let t42 = ix_on(t14, t30);
			let t43 = ld_u64(x1b as *const u8, t42, 40);
			let t44 = ix_on(t14, t30);
			let t45 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t44, 40);
			let t46 = splat(8u32);
			let t47: R<1> = R([vmulq_u32(t46[0], x11[0])]);
			let t48: R<1> = R([vaddq_u32(t45[0], t47[0])]);
			let t49: R<1> = R([t48[0]]);
			let t50 = t43 + cat_w(t49, Z1);
			let t51 = lda_u64(t50, t14);
			let t52: R<1> = R([t51[0]]);
			let t53 = ix_on(t14, t0);
			let t54 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t53, 200);
			let t55: R<1> = R([vsubq_u32(t54[0], t3[0])]);
			let t56: R<1> = R([vandq_u32(t52[0], t55[0])]);
			let t57: R<1> = R([vcltq_u32(t56[0], x6[0])]);
			let t58: R<1> = R([vandq_u32(t14[0], t57[0])]);
			{
				let t59: R<1> = R([vaddq_u32(x10[0], t3[0])]);
				x8 = R([vbslq_u32(t58[0], t59[0], x8[0])]);
			}
			let t60: R<1> = R([vbicq_u32(t14[0], t57[0])]);
			{
				x9 = R([vbslq_u32(t60[0], x10[0], x9[0])]);
			}
		}
		let t61 = splat(32u32);
		let t62: R<1> = R([vaddq_u32(x7[0], t61[0])]);
		let t63 = splat64(x0 as usize as u64);
		let t64 = i9b1c3f4b861184ea(l, lid0, live, t63, t62, 4u32);
		let t65 = splat(4u32);
		let t66: R<1> = R([vmulq_u32(t65[0], x6[0])]);
		let t67: R<1> = R([vaddq_u32(t64[0], t66[0])]);
		let t68 = words1(t67);
		stj_u32(live, x8, |j| (x0 as *mut u8).add(t68[j] as usize * 1));
	}
}

/// `src_written`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65c1e27605a5ff7c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0.wrapping_add(184usize) as *const *const u8).read_unaligned();
	let mut x1: bool = false;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x1 = 1i32 != 0;
	x2 = 0u32;
	loop {
		if !(x2 < (a0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let mut t0: bool = x1;
		if t0 {
			let t1 = i369924d78e255c9f(l, lid0, live, a0, x2);
			t0 = t1 == 8u32;
		}
		x1 = t0;
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let mut t3: bool = x1;
	if t3 {
		t3 = (a0.wrapping_add(12usize) as *const u32).read_unaligned() == 0u32;
	}
	let mut t4: bool = t3;
	if t4 {
		t4 = (a0.wrapping_add(8usize) as *const u32).read_unaligned() == 0u32;
	}
	let mut t5: bool = t4;
	if t5 {
		let t6 = if564251c6af5ebfb(l, lid0, live, x0);
		t5 = t6 <= 16u32;
	}
	res = t5;
	return res;
}

/// `clif_f16_parent`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65e59ea511bad784(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut x4: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x4 = i94f02addf85f9deb(l, lid0, splat(u32::MAX), x0, x1, x2, x3);
	loop {
		if !((x4 & 1u64.wrapping_shl(32u64 as u32)) != 0u64) { break; }
		x4 = i94f02addf85f9deb(l, lid0, splat(u32::MAX), x0, x1, x2, x4 as u32);
	}
	res = x4 as u32;
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66463c1f418d7d72(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: u32, x4: R<1>) -> R<2> {
	let [mut x5, mut x6] = [Z1; 2];
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	x5 = i2768344955b9b038(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t0: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = 1u32.wrapping_add(x3);
	x6 = i6a3b185cb4f89f60(l, lid0, live, x0, &mut (*x1), x2, t1, t0);
	x7 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)))));
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x4[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t3[0], x5[0])]);
	let t5 = i0dfe37f9850f1cc0(l, lid0, live, x0, &mut (*x1), x2, x6, t4, 8u32);
	x8 = t5 & x7;
	let t6 = eq64(x8, x7);
	let mut t7 = Z2;
	let t8: R<1> = R([vandq_u32(live[0], t6[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t6[0])]);
	if any(&t8) {
		let t10 = x3.wrapping_add(1u32);
		let t11 = ia033c228e032c932(l, lid0, t8, x0, &mut (*x1), x2, t10, x4);
		t7 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t11[r], t7[r])));
	}
	{
		t7 = R(core::array::from_fn(|r| vbslq_u32(t9[0], x8[r], t7[r])));
	}
	res = t7;
	return res;
}

/// `rel_end`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i668d16a14ac304b0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i802454d4e888592b(l, lid0, live, x0);
	let t1 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_reads::lanes::clif_rel_len(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32))));
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `sk_zigzag`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6754608daadf64a0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `rr_first`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6781c27d460af23d(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = (*x0)[1];
	res = i6ce36a5e134b84ef(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), t1, x1);
	return res;
}

/// `k0_args`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i681067ed9ae83567(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	x7 = i6781c27d460af23d(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x7[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let mut t3 = Z1;
		let t4 = i47e9c1c09a6b8389(l, lid0, t0, &mut (*x0), x7);
		let t5: R<1> = R([vmvnq_u32(t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		if any(&t6) {
			t3 = R([vorrq_u32(t3[0], t6[0])]);
		}
		let t7: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t3[0])]);
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = x6;
			x6 = R([vsubq_u32(x6[0], t7[0])]);
			let t10 = sx64(t9);
			let t11 = bits(&t7);
			if t11.count_ones() <= 2 {
				let t12 = core::mem::transmute::<R<2>, [u32; 16]>((*x0)[21]);
				let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
				let t15 = core::mem::transmute::<R<2>, [u32; 16]>(t10);
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t17 = t11;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 2u32, ((t12[8 + j] as u64) << 32 | t12[j] as u64) as i64, ((t13[j] as usize).wrapping_mul(1) as u64) as i64, ((t14[8 + j] as u64) << 32 | t14[j] as u64) as i64, (-1i32) as i64, ((t15[8 + j] as u64) << 32 | t15[j] as u64) as i64, ((t16[j] as usize).wrapping_mul(1) as u64) as i64);
				}
			} else {
				let t18 = cat_w(lo(x2), Z1);
				let t19 = cat_w(lo(x7), Z1);
				i0e6e5d808e3990d6(l, lid0, t7, x1b, x1i, 2u32, (*x0)[21], t18, t8, (-1i32) as i64, t10, t19);
			}
			let mut t20 = t7;
			loop {
				x8 = i627a4aa81517adad(l, lid0, t20, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t21: R<1> = R([vcneq_u32(x8[0], t1[0])]);
				let t22: R<1> = R([vandq_u32(t20[0], t21[0])]);
				{
					res = R([vbslq_u32(t22[0], x8[0], res[0])]);
					live = R([vbicq_u32(live[0], t22[0])]);
				}
				t20 = R([vandq_u32(t20[0], live[0])]);
				if any(&t20) {
					let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t20 = R([vandq_u32(t20[0], t23[0])]);
				}
				if !any(&t20) { break; }
			}
		}
		let t24: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t25 = ie391e5a30b19159d(l, lid0, t24, &mut (*x0), x4, x7);
		x7 = R([vbslq_u32(t24[0], t25[0], x7[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t26 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t26[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_total`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6874341529fc457a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_rel_group_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68a7b422a8f795be(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = (x7 as i32) as u32;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	x11 = x8.wrapping_mul(8u32);
	x12 = x10.wrapping_add(x11);
	x13 = x5;
	x14 = x13.wrapping_mul(120u32);
	x15 = x12.wrapping_add(x14);
	x16 = (x0.wrapping_add((x15.wrapping_add(40u32) as u64) as usize) as *const u32).read_unaligned();
	x17 = (x16 as i32) as u32;
	x18 = x15.wrapping_add(40u32);
	x19 = x18 & (18446744073709551612u64 as u32);
	x20 = x17.wrapping_mul(4u32);
	x21 = x19.wrapping_add(x20);
	x22 = x6;
	x23 = x22.wrapping_mul(4u32);
	x24 = x21.wrapping_add(x23);
	x25 = (x0.wrapping_add((x24 as u64) as usize) as *const u32).read_unaligned();
	res = x25;
	return res;
}

/// `k0_pass_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69be82c1ec9672ce(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t21: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i6ef80d248257e65d(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, ph, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					} else {
						let t24: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t26: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i6ef80d248257e65d(l, lid0, t13, t0.as_ptr(), t24, t25, ph, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i490d8598aff55b18(l, lid0, meter, ph);
			}
		}
	}
}

/// `layer_part`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69c307633b7a805b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ie713fe6cb41d6eb5(l, lid0, live, a0);
	x2 = splat(t0);
	let t1 = ie017ed5be37861dc(l, lid0, live, a0);
	x3 = splat(t1);
	x4 = x3;
	let mut t2 = live;
	loop {
		let t3: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x5 = R([vshlq_u32(t4[0], vdupq_n_s32(-1))]);
		let t5: R<2>;
		let t6 = bits(&t2);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), a0, t7[j], 0u32);
				let t11: u64 = t10 as u64;
				t8[j] = t11 as u32;
				t8[8 + j] = (t11 >> 32) as u32;
			}
			t5 = core::mem::transmute::<[u32; 16], R<2>>(t8);
		} else {
			let t12 = splat64(a0 as usize as u64);
			let t13 = Z1;
			t5 = i5f3bdfadb926e537(l, lid0, t2, t12, x5, t13);
		}
		let t14 = lt64s(t5, x1);
		let t15: R<1> = R([vandq_u32(t2[0], t14[0])]);
		{
			let t16 = splat(1u32);
			let t17: R<1> = R([vaddq_u32(x5[0], t16[0])]);
			x2 = R([vbslq_u32(t15[0], t17[0], x2[0])]);
		}
		let t18: R<1> = R([vbicq_u32(t2[0], t14[0])]);
		{
			x3 = R([vbslq_u32(t18[0], x5[0], x3[0])]);
		}
	}
	let t19: R<1> = R([vcltq_u32(x2[0], x4[0])]);
	let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
	let mut t21: R<1> = t19;
	if any(&t20) {
		let t22: R<2>;
		let t23 = bits(&t20);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t25 = [0u32; 16];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), a0, t24[j], 0u32);
				let t28: u64 = t27 as u64;
				t25[j] = t28 as u32;
				t25[8 + j] = (t28 >> 32) as u32;
			}
			t22 = core::mem::transmute::<[u32; 16], R<2>>(t25);
		} else {
			let t29 = splat64(a0 as usize as u64);
			let t30 = Z1;
			t22 = i5f3bdfadb926e537(l, lid0, t20, t29, x2, t30);
		}
		let t31 = eq64(t22, x1);
		t21 = R([vbslq_u32(t20[0], t31[0], t21[0])]);
	}
	let mut t32 = Z1;
	let t33: R<1> = R([vandq_u32(live[0], t21[0])]);
	let t34: R<1> = R([vbicq_u32(live[0], t21[0])]);
	{
		t32 = R([vbslq_u32(t33[0], x2[0], t32[0])]);
	}
	{
		let t35 = splat(4294967295u32);
		t32 = R([vbslq_u32(t34[0], t35[0], t32[0])]);
	}
	res = t32;
	return res;
}

/// `merge_passes_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69de01d629f7896e(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			't5: loop {
				if !(x29 < ph.w) { break; }
				't6: {
					x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t8: R<1>;
						let t9 = bits(&live);
						let mut t10 = [0u32; 8];
						let mut t11 = t9;
						while t11 != 0 {
							let j = t11.trailing_zeros() as usize;
							t11 &= t11 - 1;
							let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
							t10[j] = if t12 { u32::MAX } else { 0 };
						}
						t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
						t7 = t8;
					}
					let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
					if any(&t13) {
						let t14 = bits(&live);
						let mut t15 = t14;
						while t15 != 0 {
							let j = t15.trailing_zeros() as usize;
							t15 &= t15 - 1;
							i1f8468974e8540cf(l, lid0, x30, ph, 0u32);
						}
						break 't6;
					}
					let t16: R<1>;
					let t17 = bits(&live);
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t21: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t22: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t24 = ic56e8596ed8a56ad(l, lid0, t0.as_ptr(), t20, t21, ph, t22, t23);
						t18[j] = if t24 { u32::MAX } else { 0 };
					}
					t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					x32 = t16;
					let mut t25 = Z1;
					let t26: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t27: R<1> = R([vbicq_u32(live[0], x32[0])]);
					{
						let t28 = splat(1u32);
						t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
					}
					{
						t25 = R([vbslq_u32(t27[0], t2[0], t25[0])]);
					}
					let t29 = bits(&live);
					if t29 != 0 {
					    let j = 31 - t29.leading_zeros() as usize;
					    (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t25)[j]);
					}
					let t30: R<1> = R([vandq_u32(x32[0], live[0])]);
					if any(&t30) {
						(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t31 = Z1;
					let t32: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t33: R<1> = R([vbicq_u32(live[0], x32[0])]);
					if any(&t32) {
						let t34: R<1>;
						let t35 = bits(&t32);
						if t35.count_ones() <= 2 {
							let mut t36 = [0u32; 8];
							let mut t37 = t35;
							while t37 != 0 {
								let j = t37.trailing_zeros() as usize;
								t37 &= t37 - 1;
								let t38: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
								let t39: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
								let t40: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t42 = i2c6f66916bebae79(l, lid0, splat(u32::MAX), t0.as_ptr(), t38, t39, ph, t40, t41);
								t36[j] = t42;
							}
							t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
						} else {
							let t43: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t44: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t45: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t47 = i2c6f66916bebae79(l, lid0, t32, t0.as_ptr(), t43, t44, ph, t45, t46);
							t34 = splat(t47);
						}
						t31 = R([vbslq_u32(t32[0], t34[0], t31[0])]);
					}
					{
						t31 = R([vbslq_u32(t33[0], t2[0], t31[0])]);
					}
					let t48 = bits(&live);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t31);
					let mut t50 = t48;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						i1f8468974e8540cf(l, lid0, x30, ph, t49[j]);
					}
				}
				let t51 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t52 = bits(&live);
			let mut t53 = t52;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				i490d8598aff55b18(l, lid0, meter, ph);
			}
		}
	}
}

/// `k0_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a103a4328dcae84(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = i5f4830cc04e63d03(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x2[0], t0[0])]);
	let t2 = splat(24u32);
	let t3: R<1> = R([vaddq_u32(x2[0], t2[0])]);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0 as *const u8, t4, 1);
	let t6 = splat(8u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(t1[0], t7[0])]);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		t9 = R([vbslq_u32(t10[0], x2[0], t9[0])]);
	}
	{
		t9 = R([vbslq_u32(t11[0], t0[0], t9[0])]);
	}
	res = t9;
	return res;
}

/// `rr_sym_value`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a1a6e08d864c1ea(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 200);
	let t3: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t4: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = splat64(x0b as usize as u64) + t5;
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = iadd55a9bdecd8be8(l, lid0, live, t7, x1);
	let t9 = t8 + splat64(4u64);
	let t10 = t2 + t9;
	res = lda_u32(t10, live);
	return res;
}

/// `cache_slots_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a300a9cb5326aca(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32).wrapping_add(32u32);
	return res;
}

/// `clif_f16_column`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a3b185cb4f89f60(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: u32, x4: R<1>) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = ie875493852b66e2b(l, lid0, live, x0, &mut (*x1), x2, 40u32);
	let t1: R<1> = R([vmulq_u32(x4[0], t0[0])]);
	let t2 = ifb3e1ed0040b7a70(l, lid0, live, x0, &mut (*x1), x2, 0u32);
	x5 = R([vaddq_u32(t1[0], t2[0])]);
	if ((x3) == (0u32)) {
		res = x5;
		return res;
	}
	let t3 = ie875493852b66e2b(l, lid0, live, x0, &mut (*x1), x2, 4u32);
	let t4: R<1> = R([vshlq_u32(x4[0], vdupq_n_s32((10u32 & 31) as i32))]);
	let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
	x6 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1024u32))));
	let t6 = ifb3e1ed0040b7a70(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t7: R<1> = R([vmulq_u32(x6[0], t6[0])]);
	res = R([vaddq_u32(x5[0], t7[0])]);
	return res;
}

/// `state_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a4ad24cffd25c1c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut x4: i64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = i541a155198e2066f(l, lid0, live, x0, x1, x2);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t0 = ia179ce5acfc5ed58(l, lid0, live, x0, x3);
	x4 = i991af8f4b85fc759(l, lid0, live, t0.as_ptr(), x2);
	x5 = x1;
	't1: loop {
		if !(x5 != x3) { break; }
		let t2 = ia179ce5acfc5ed58(l, lid0, live, x0, x5);
		let t3 = i2d22ad0b424a52f5(l, lid0, live, t2.as_ptr(), x4, x2);
		if t3 {
			res = 0i32 != 0;
			return res;
		}
		x5 = (t2.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
	}
	res = 1i32 != 0;
	return res;
}

/// `rows_init`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a6172a756aa72c7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: &mut R<1>, x4: u32, x5: R<1>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t1 = splat(255u32);
		let t2: R<1> = R([vandq_u32((*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[t0].0[0], t1[0])]);
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4: R<1> = R([vaddq_u32(x2[0], t3[0])]);
		let t5 = Z1;
		let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
		let t7 = words1(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = splat(65540u32);
		let t10: R<1> = R([vceqq_u32((*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[t8].0[0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = R([vbslq_u32(t13[0], t15[0], t11[0])]);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17: R<1> = R([vaddq_u32(x2[0], t16[0])]);
		let t18 = splat(4u32);
		let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
		let t20 = words1(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23: R<1> = R([vaddq_u32(x1[0], t22[0])]);
	let t24 = words1(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26: R<1> = R([vaddq_u32(x1[0], t25[0])]);
	let t27 = splat(x4);
	let t28 = words1(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30: R<1> = R([vaddq_u32(x1[0], t29[0])]);
	let t31 = splat(x4);
	i2fda202160dbcb07(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `ix_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6aab2ab80d93d53f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t1, 200);
	let t3 = splat(112u32);
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5 = splat64(x0 as usize as u64);
	let t6 = i9b1c3f4b861184ea(l, lid0, live, t5, t4, 8u32);
	let t7 = splat(120u32);
	let t8: R<1> = R([vmulq_u32(x2[0], t7[0])]);
	res = R([vaddq_u32(t6[0], t8[0])]);
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ad1d8a807715514(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iea9c47a944950ae5(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t1 = ia16fee0302e3da13(l, lid0, live, x0, &mut (*x1), x2, x3);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `merge_xpasses_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b7a15d57c7a75c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie465fe82713dc185(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = idf15d465efeb3803(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t7.as_ptr() as *const u32).read_unaligned().wrapping_mul(t8));
		t4 = t6.wrapping_add(t9);
	}
	res = t4;
	return res;
}

/// `order_fences_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bc4418376a4a580(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = ica1e3f42a1079222(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i7784ea28afd5fd48(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i0eadce6676216277(l, lid0, live, t0.as_ptr(), arg1, arg2);
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13: R<1>;
		if (4u32.wrapping_mul(64u32)) == 4u32 && ((x32.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t12.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t14 = (x34 as *const u8).add((x32.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t12.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned()) as usize) * 1);
			t13 = R(core::array::from_fn(|r| vld1q_u32((t14 as *const u32).add(8 * r))));
		} else {
			let mut t15 = Z1;
			if ((x32.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t12.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t16 = (x34 as *const u8).add((x32.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t12.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned()) as usize) * 1);
				let t17 = (4u32.wrapping_mul(64u32) as usize) * 1;
				t15 = ldj_u32(|j| t16.add(j * t17) as *const u8);
			} else {
				let t18: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t12.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32.wrapping_mul(64u32)))]);
				let t19 = ix_on(live, t18);
				t15 = ld_u32(x34 as *const u8, t19, 1);
			}
			t13 = t15;
		}
		let t20: u32 = (t12.as_ptr().wrapping_add(64usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t21 = splat(t20);
		let t22 = i0ac1c16c467821a2(l, lid0, live, t12.as_ptr(), t13, t21);
		let t23: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add((t12.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
		let t24 = words1(t23);
		stj_u64(live, t22, |j| (x34 as *mut u8).add(t24[j] as usize * 1));
	}
}

/// `rr_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cb25a3f2e983bcf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = iaabef0ef0c82fc75(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x2);
	let t0 = iaabef0ef0c82fc75(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1);
	let t1: R<1> = R([vcltq_u32(x3[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], x3[0], t2[0])]);
	}
	{
		let t5 = splat(4294967295u32);
		t2 = R([vbslq_u32(t4[0], t5[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `sk_add_shared`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cb4d3eee4aa49d9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let [mut x2, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i2dcb77793f8ac41e(l, lid0, live, x1);
	x3 = i5aa00a19c3fbfef0(l, lid0, live, x2);
	x4 = i083ccc2c865f2306(l, lid0, live, x2);
	i630049af1f97ec51(l, lid0, live, x0, x3, x4);
	let t0 = ie2ce9d5c0b08a4d6(l, lid0, live, x2);
	let t1 = i8fa391c66739d81b(l, lid0, live, x2);
	i8de5fe32e8261378(l, lid0, live, x0.wrapping_add(336usize), t0, t1);
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t2 = if322c36acae7367f(l, lid0, live, x3, x4);
		let t3 = splat(1u32);
		i8de5fe32e8261378(l, lid0, live, x0.wrapping_add(51536usize), t2, t3);
		res = splat64(0u64);
		return res;
	}
	let t4 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t5 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 4, false, 8>(x0.wrapping_add(2384usize) as usize, ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t4))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
	x5 = cat_w(lo(t5), Z1);
	let t6 = splat64(2u64) * x5;
	res = t6 + splat64(1u64);
	return res;
}

/// `consolidate_rowsout_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cc45572f39ed1ef(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = ica1e3f42a1079222(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i7784ea28afd5fd48(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i592c5441f08fd6bd(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i4bbbd254190fb5fd(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = ix_on(live, t14);
		let t20 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t19, 208);
		let t21 = i288db778a902f0cd(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t22 = ix_on(live, t14);
		let t23 = ld_u32((t21.as_ptr() as *const u8) as *const u8, t22, 184);
		let t24 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t25: R<1> = R([vmulq_u32(t23[0], t24[0])]);
		let t26 = if16c463968d46e80(l, lid0, live, t18, t20, t25);
		let t27 = iafa774092d0910a3(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t28: R<1> = R([vcltq_u32(t1[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
		if any(&t29) {
			i120bef59ebdc753c(l, lid0, t29, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x32);
			i1049038b3c3c9776(l, lid0, t29, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x32);
		}
		let t30 = i288db778a902f0cd(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t14);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 184);
		let t33 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t34: R<1> = R([vmulq_u32(t32[0], t33[0])]);
		let t35: R<1> = R([vcltq_u32(t1[0], t34[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		if any(&t36) {
			let t37 = i36d9dc4226ff27b6(l, lid0, t36, t12.as_ptr() as *const u8, 0u32, x35);
			let t38 = bits(&t36);
			if t38.count_ones() <= 2 {
				let mut t39 = t38;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t41: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i9daea7948b747db0(l, lid0, x35, t40, t41, x32.wrapping_add(j as u32));
				}
			} else {
				i207e503b418ed446(l, lid0, t36, x35, t26.as_ptr() as *const u8, 0u32, t37.as_ptr() as *const u8, 0u32, x32);
			}
		}
	}
}

/// `clif_tape_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ce36a5e134b84ef(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1 = splat(17u32);
	let t2: R<1> = R([vceqq_u32((*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut R<1>)).0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = ia73fd4b962e7c638(l, lid0, t3, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i344e75501d836db0(l, lid0, live, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(live[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d53afe4c539851c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> [[u8; 64]; 8] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [Z1; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	x2 = ic8a761be0b1cde06(l, lid0, live, x0b, x0i, x1);
	let t0 = addrs_w(x2, live);
	let t1 = x2 + splat64(336u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = x2 + t3;
	let t4 = addrs_w(x3_0, live);
	let t5 = x2 + splat64(344u64);
	let t6: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = x2 + t7;
	let t8 = addrs_w(x3_8, live);
	let t9 = x2 + splat64(352u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = x2 + t11;
	let t12 = addrs_w(x3_16, live);
	x3_32 = i802454d4e888592b(l, lid0, live, x3_0);
	x3_36 = i668d16a14ac304b0(l, lid0, live, x3_0);
	let t13 = x3_0 + splat64(4u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(4u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(64u32);
	let t17: R<1> = R([vandq_u32(t15[0], t16[0])]);
	let t18 = Z1;
	let t19: R<1> = R([vcneq_u32(t17[0], t18[0])]);
	let mut t20 = Z1;
	let t21: R<1> = R([vandq_u32(live[0], t19[0])]);
	let t22: R<1> = R([vbicq_u32(live[0], t19[0])]);
	{
		let t23 = x3_0 + splat64(208u64);
		let t24: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(208u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t20 = R([vbslq_u32(t21[0], t25[0], t20[0])]);
	}
	{
		let t26 = splat(4294967295u32);
		t20 = R([vbslq_u32(t22[0], t26[0], t20[0])]);
	}
	x3_40 = t20;
	let t27 = x2 + splat64(424u64);
	let t28: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	x3_44 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t29 = x2 + splat64(428u64);
	let t30: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(428u64 as u64 as usize));
	x3_48 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t31 = x2 + splat64(424u64);
	let t32: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	let t33 = t31 + splat64(48u64);
	let t34: [usize; 8] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w(x3_24, live);
	x3_56 = i1015ce79a5c9f648(l, lid0, live, x0b, x0i);
	let t36 = addrs_w(x3_56, live);
	let mut t37 = [[0u8; 64]; 8];
	let t38 = core::mem::transmute::<R<2>, [u32; 16]>(x3_0);
	let t39 = core::mem::transmute::<R<2>, [u32; 16]>(x3_8);
	let t40 = core::mem::transmute::<R<2>, [u32; 16]>(x3_16);
	let t41 = core::mem::transmute::<R<2>, [u32; 16]>(x3_24);
	let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x3_32);
	let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x3_36);
	let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x3_40);
	let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x3_44);
	let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x3_48);
	let t47 = core::mem::transmute::<R<2>, [u32; 16]>(x3_56);
	for j in 0..8 { (t37[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t42[j]); (t37[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t43[j]); (t37[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t44[j]); (t37[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t45[j]); (t37[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t46[j]); (t37[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t37[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8); }
	for j in 0..8 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `text_in`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e79adbd32c800ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> [u8; 24] {
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	x3_0 = 0usize as *const u8;
	x3_8 = 0u32;
	x3_12 = 0u32;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = 0i32 != 0;
	let mut t0 = [0u8; 24];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t0.as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16);
	(t0.as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17);
	(t0.as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	res = (t0.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `k0_pass_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ef80d248257e65d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f6040f9a594d8a5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	let t0 = i541a155198e2066f(l, lid0, live, x0, x1, x2);
	let t1 = ia179ce5acfc5ed58(l, lid0, live, x0, t0);
	res = i3a91ed1c843cc5ef(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `clif_f17_size`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fc0ee0da136267b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res = Z1;
	x4 = i766c683189b45e5c(l, lid0, live, x0, x1, x2, x3);
	let t0 = ib33c62801bdb0a78(l, lid0, live, x0, x1, x2, x4.wrapping_shr(32u64 as u32) as u32, x4 as u32, 0u32, 1u32, x3);
	res = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t0)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
	return res;
}

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i700097f23cc70065(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z1; 2];
	let mut x2_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z1;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(32u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x2_8 = i494622a4101fef55(l, lid0, live, t6, t7, t11, x1);
	let t12 = x0 + splat64(8u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t14 = ldj_u64(|j| (t13[j] as *const u8) as *const u8);
	let t15 = x0 + splat64(32u64);
	let t16: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	let t17 = x0 + splat64(8u64);
	let t18: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t19 = ldj_u64(|j| (t18[j] as *const u8) as *const u8);
	x2_12 = i0dc7dbfee6a0f132(l, lid0, live, t14, t15, t19, x1);
	x2_16 = 0i32 != 0;
	let mut t20 = [[0u8; 24]; 8];
	let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t20[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8); (t20[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t20[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t20[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t20[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t20[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t20[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `consolidate_rowsout_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7105f609c947477c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie465fe82713dc185(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = idf15d465efeb3803(l, lid0, live, t0.as_ptr());
		let t7 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t5, (t6.as_ptr() as *const u32).read_unaligned().wrapping_mul(t7));
	}
	res = t4;
	return res;
}

/// `sk_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71712b068ea690a0(l: &Launch, lid0: u32, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut live = splat(u32::MAX);
	if ((x2) == (0u64)) {
		return;
	}
	x3 = ib94d53bb5415aa26(l, lid0, splat(u32::MAX), x1);
	x4 = i3baf8410a39a5cfd(l, lid0, splat(u32::MAX), x3);
	x5 = i1b82f67f19904546(l, lid0, splat(u32::MAX), x3);
	if ((x5) > ((((x0.wrapping_add(80usize).wrapping_add(((x4) as u64) as usize) as *const u8).read_unaligned()) as u32))) {
		(x0.wrapping_add(80usize).wrapping_add((x4 as u64) as usize) as *mut u8).write_unaligned(x5 as u8);
	}
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t0 = i02c133942fbd0384(l, lid0, splat(u32::MAX), x4, x5);
		(x0.wrapping_add(51536usize).wrapping_add((t0 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(51536usize).wrapping_add((t0 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	}
	ied10bbafa3f7d27b(l, lid0, splat(u32::MAX), x0, x3, x2 as i64);
	(x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(x2));
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (2u64)) {
		let t1 = iea030be38f6b2880(l, lid0, x0, x1, x2);
		if t1 {
			return;
		}
		i7dbe1676cdd622c1(l, lid0, x0);
		x6 = 0u32;
		loop {
			if !((x6 as u64) < (x0.wrapping_add(48usize) as *const u64).read_unaligned()) { break; }
			let mut t2: bool = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
			if t2 {
				t2 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
			}
			if t2 {
				let t3: i64 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t4: u64 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i7be5813227b8b639(l, lid0, x0, t3, t4);
			}
			let t5 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		i7be5813227b8b639(l, lid0, x0, x1, x2);
		i863946c55545de61(l, lid0, x0);
	} else {
		if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (1u64)) {
			let t6 = i777848ea7a34f962(l, lid0, x0, x1, x2);
			if t6 {
				return;
			}
			let t7 = i0811a12302195364(l, lid0, splat(u32::MAX), x1);
			let mut t8: bool = t7;
			if t8 {
				t8 = (x0.wrapping_add(32usize) as *const u64).read_unaligned() < 1024u64;
			}
			x7 = t8;
			if x7 {
				i778dd23b3dfd986a(l, lid0, x0);
			} else {
				i7dbe1676cdd622c1(l, lid0, x0);
			}
			x8 = 0u32;
			't9: loop {
				if !(x8 < 4096u32) { break; }
				't10: {
					x9 = (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
					if ((x9) == (0u64)) {
						break 't10;
					}
					if x7 {
						idfd0d714f7409c53(l, lid0, x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
					} else {
						i7be5813227b8b639(l, lid0, x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
					}
				}
				let t11 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			if x7 {
				let t12 = iea030be38f6b2880(l, lid0, x0, x1, x2);
			} else {
				i7be5813227b8b639(l, lid0, x0, x1, x2);
				i863946c55545de61(l, lid0, x0);
			}
		} else {
			if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (0u64)) {
				let t13 = ic5306290487b759d(l, lid0, x0, x1, x2 as i64);
				if !(t13) {
					ib4050086b04b0e4d(l, lid0, x0, x1, x2);
				}
			}
		}
	}
}

/// `order_passes_more`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71b6fe99579f4b08(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> bool {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_92: u32 = 0;
	let mut x6_112: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i0eadce6676216277(l, lid0, splat(u32::MAX), x0, x1, x2);
	x6_92 = (t0.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	x6_112 = (t0.as_ptr().wrapping_add(112) as *const u32).read_unaligned();
	x7 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7, x6_112, x6_92);
	return res;
}

/// `sk_page_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7206a541deb7d958(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, mut x2: u64) {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i59dd0bb06de017a5(l, lid0, live, x0, x1);
	if ((x3) == (4294967295u32)) {
		return;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	let t0: u64;
	if ((x2) < (x4)) {
		t0 = x2;
	} else {
		t0 = x4;
	}
	x2 = t0;
	if ((x2) == (0u64)) {
		return;
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_sub(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_sub(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_sub(x2 as u32));
	if (((x0.wrapping_add(2384usize).wrapping_add((((x3) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
		let t1 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_sub(1u64));
	}
}

/// `kill_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i722995c195125eb2(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = x2 & (!63u32);
	let t0: u32;
	if (((x3).wrapping_add(64u32)) < (x1)) {
		t0 = x3.wrapping_add(64u32);
	} else {
		t0 = x1;
	}
	x4 = t0;
	x5 = x3;
	x6 = x3;
	loop {
		if !(x6 < x4) { break; }
		let mut t1: bool = x6 != x2;
		if t1 {
			t1 = i77a8abf871356497(l, lid0, splat(u32::MAX), x0, x6, x2);
		}
		let t2: u32;
		if t1 {
			t2 = 1u32;
		} else {
			t2 = 0u32;
		}
		x5 = x5.wrapping_add(t2);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `rr_sym_text`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i725ecab5b6fcc449(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i05c981a15f51404a(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `state_has`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73627e8f6d9ffec1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i0652ef88819bdebe(l, lid0, live, x0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = R([vcneq_u32(t0[0], t1[0])]);
	return res;
}

/// `rel_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73cdc622fdc31cfc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: R<2>) {
	let mut live = k;
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_reads::lanes::clif_rows_put(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x2)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x3), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x4)))));
}

/// `clif_f17_end_of`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74395be421973333(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = idf1cb3eb5e3a0c9c(l, lid0, live, x0, &mut (*x1), x2, x3);
	res = i3470b919bfc2d5be(l, lid0, live, x0, &mut (*x1), x2, x3, t0);
	return res;
}

/// `atoms_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74700ff58cdf3b2c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = R([t1[0]]);
	let t2: R<1> = R([x2[0]]);
	let t3 = splat(x5);
	x8 = R([vandq_u32(t2[0], t3[0])]);
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x8[0])]);
		let t8 = splat(x6);
		let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z1;
		let t12: R<1> = R([vceqq_u32(x9[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t4[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = R([vsubq_u32(x9[0], t16[0])]);
			let t17: R<1> = R([vmulq_u32(t6[0], x8[0])]);
			let t18 = splat(x6);
			let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
			let t20 = splat(4u32);
			let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24: R<1> = R([vceqq_u32(t23[0], x7[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vcgeq_u32(x10[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			let t28 = splat(x4);
			let t29: R<1> = R([vcltq_u32(x10[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t15[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34: R<1> = R([vsubq_u32(x10[0], t33[0])]);
				let t35: R<1>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = i0484dc2ad4c07e0f(l, lid0, splat(u32::MAX), x0, t37[j], x1);
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
				} else {
					t35 = i1829aaefa0eaeacb(l, lid0, t31, x0, t34, x1);
				}
				t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
			}
			let t41: R<1> = R([vandq_u32(t15[0], t32[0])]);
			{
				res = R([vbslq_u32(t41[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
		}
		let t42: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t43 = splat(1u32);
		let t44: R<1> = R([vaddq_u32(x8[0], t43[0])]);
		let t45 = splat(x5);
		x8 = R([vandq_u32(t44[0], t45[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	res
}

/// `square_map_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74c453f23da0e8d2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `chunk_rows`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75b98f2d17020c08(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32(-2))]);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = splat(2u32);
	let t3: R<1> = R([vsubq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	res = shlv64(splat64(1u64), t4);
	return res;
}

/// `clif_f16_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75c3f153d08aacdd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = ibd97e34dbff8a734(l, lid0, live, x0, x1, x2, x3);
	let t0 = i4bb65e38f4504c28(l, lid0, live, x0, x1, x2, x3);
	let t1 = ::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t0), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x4)).0;
	res = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t1), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>((x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())).0;
	return res;
}

/// `ukl_max`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75e679689e8c1031(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(x1);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat(x1);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		t2 = R([vbslq_u32(t4[0], x0[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `k0_pass_place_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i760530b12395fe95(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = id0760d95519e7ff2(l, lid0, live, x0, x2);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0: u32;
	if (((x6.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		t0 = 0u32;
	} else {
		t0 = i6874341529fc457a(l, lid0, live, x6, x9);
	}
	res = t0;
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76104f6044fb612f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t1[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9: R<1> = R([vaddq_u32(x2[0], t8[0])]);
		x3 = R([vbslq_u32(t7[0], t9[0], x3[0])]);
		x4 = R([vbslq_u32(t7[0], x3[0], x4[0])]);
		let mut t10 = t7;
		loop {
			let t11: R<1> = R([vcltq_u32(x4[0], t0[0])]);
			let t12 = ix_on(t10, x4);
			let t13 = ld_u8(a1 as *const u8, t12, 1);
			let t14 = splat(125i32 as u32);
			let t15: R<1> = R([vcneq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(t11[0], t15[0])]);
			t10 = R([vandq_u32(t10[0], t16[0])]);
			if !any(&t10) { break; }
			let t17 = bits(&t10);
			if t17.count_ones() <= 2 {
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut x4_j: u32 = t19[j];
					loop {
						let mut t20: bool = x4_j < a0;
						if t20 {
							t20 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t20 { break; }
						let t21 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t22 = words1(x4);
					t22[j] = x4_j as u32;
					x4 = regs1(t22);
				}
				break;
			}
			let t23: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t24 = x4;
			x4 = R([vsubq_u32(x4[0], t23[0])]);
		}
		let t25: R<1> = R([vcltq_u32(x4[0], t0[0])]);
		let mut t26 = Z1;
		let t27: R<1> = R([vandq_u32(t7[0], t25[0])]);
		let t28: R<1> = R([vbicq_u32(t7[0], t25[0])]);
		{
			let t29: R<1> = R([vaddq_u32(x4[0], t8[0])]);
			t26 = R([vbslq_u32(t27[0], t29[0], t26[0])]);
		}
		{
			t26 = R([vbslq_u32(t28[0], x4[0], t26[0])]);
		}
		x5 = R([vbslq_u32(t7[0], t26[0], x5[0])]);
	}
	let t30: R<1> = R([vbicq_u32(live[0], t6[0])]);
	if any(&t30) {
		x3 = R([vbslq_u32(t30[0], x2[0], x3[0])]);
		let t31: R<1>;
		let t32 = bits(&t30);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i46bc823a217b297b(l, lid0, splat(u32::MAX), a1, t33[j], a0, 4u32);
				t34[j] = t36;
			}
			t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
		} else {
			let t37 = splat64(a1 as usize as u64);
			t31 = i9ceaed5414d43d49(l, lid0, t30, t37, x2, t0, 4u32);
		}
		x5 = R([vbslq_u32(t30[0], t31[0], x5[0])]);
		x4 = R([vbslq_u32(t30[0], t31[0], x4[0])]);
		let t38 = splat(4294967295u32);
		let t39: R<1> = R([vceqq_u32(x4[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(t30[0], t39[0])]);
		{
			res = R([vbslq_u32(t40[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t40[0])]);
		}
	}
	if any(&live) {
		let t41: R<1>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t43[j], t44[j]);
				t45[j] = t47;
			}
			t41 = core::mem::transmute::<[u32; 8], R<1>>(t45);
		} else {
			let t48 = splat64(a1 as usize as u64);
			t41 = i44b6451f94dd9343(l, lid0, live, t48, x3, x4);
		}
		x6 = t41;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t49 = splat(4294967295u32);
		let t50: R<1> = R([vceqq_u32(x6[0], t49[0])]);
		let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
		{
			res = R([vbslq_u32(t51[0], t49[0], res[0])]);
			live = R([vbicq_u32(live[0], t51[0])]);
		}
		if any(&live) {
			let t52 = splat(55296u32);
			let t53: R<1> = R([vcgeq_u32(x6[0], t52[0])]);
			let t54 = splat(56320u32);
			let t55: R<1> = R([vcltq_u32(x6[0], t54[0])]);
			let t56: R<1> = R([vandq_u32(t53[0], t55[0])]);
			let t57 = splat(1u32);
			let t58: R<1> = R([vaddq_u32(x5[0], t57[0])]);
			let t59: R<1> = R([vcltq_u32(t58[0], t0[0])]);
			let t60: R<1> = R([vandq_u32(t56[0], t59[0])]);
			let t61 = ix_on(live, x5);
			let t62 = ld_u8(a1 as *const u8, t61, 1);
			let t63 = splat(92i32 as u32);
			let t64: R<1> = R([vceqq_u32(t62[0], t63[0])]);
			let t65: R<1> = R([vandq_u32(t60[0], t64[0])]);
			let t66: R<1> = R([vaddq_u32(x5[0], t57[0])]);
			let t67 = ix_on(live, t66);
			let t68 = ld_u8(a1 as *const u8, t67, 1);
			let t69 = splat(117i32 as u32);
			let t70: R<1> = R([vceqq_u32(t68[0], t69[0])]);
			let t71: R<1> = R([vandq_u32(t65[0], t70[0])]);
			let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
			if any(&t72) {
				let t73 = splat(2u32);
				let t74: R<1> = R([vaddq_u32(x5[0], t73[0])]);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(t74);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i46bc823a217b297b(l, lid0, splat(u32::MAX), a1, t77[j], a0, 4u32);
						t78[j] = t80;
					}
					t75 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					let t81 = splat64(a1 as usize as u64);
					t75 = i9ceaed5414d43d49(l, lid0, t72, t81, t74, t0, 4u32);
				}
				x7 = t75;
				let t82: R<1> = R([vceqq_u32(x7[0], t49[0])]);
				let mut t83 = Z1;
				let t84: R<1> = R([vandq_u32(t72[0], t82[0])]);
				let t85: R<1> = R([vbicq_u32(t72[0], t82[0])]);
				{
					t83 = R([vbslq_u32(t84[0], t49[0], t83[0])]);
				}
				if any(&t85) {
					let t86: R<1> = R([vaddq_u32(x5[0], t73[0])]);
					let t87: R<1>;
					let t88 = bits(&t85);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(t86);
						let t90 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t89[j], t90[j]);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t91);
					} else {
						let t94 = splat64(a1 as usize as u64);
						t87 = i44b6451f94dd9343(l, lid0, t85, t94, t86, x7);
					}
					t83 = R([vbslq_u32(t85[0], t87[0], t83[0])]);
				}
				x8 = t83;
				let t95: R<1> = R([vcgeq_u32(x8[0], t54[0])]);
				let t96 = splat(57344u32);
				let t97: R<1> = R([vcltq_u32(x8[0], t96[0])]);
				let t98: R<1> = R([vandq_u32(t95[0], t97[0])]);
				let t99: R<1> = R([vandq_u32(t72[0], t98[0])]);
				if any(&t99) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t99[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t100: R<1> = R([vsubq_u32(x6[0], t52[0])]);
					let t101: R<1> = R([vshlq_u32(t100[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t102 = splat(65536u32);
					let t103: R<1> = R([vaddq_u32(t102[0], t101[0])]);
					let t104: R<1> = R([vsubq_u32(x8[0], t54[0])]);
					let t105: R<1> = R([vaddq_u32(t103[0], t104[0])]);
					res = R([vbslq_u32(t99[0], t105[0], res[0])]);
					live = R([vbicq_u32(live[0], t99[0])]);
				}
			}
			if any(&live) {
				let t106: R<1>;
				let t107 = bits(&live);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t109 = [0u32; 8];
					let mut t110 = t107;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t108[j]);
						t109[j] = if t111 { u32::MAX } else { 0 };
					}
					t106 = core::mem::transmute::<[u32; 8], R<1>>(t109);
				} else {
					t106 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t112 = Z1;
				let t113: R<1> = R([vandq_u32(live[0], t106[0])]);
				let t114: R<1> = R([vbicq_u32(live[0], t106[0])]);
				{
					t112 = R([vbslq_u32(t113[0], x6[0], t112[0])]);
				}
				{
					t112 = R([vbslq_u32(t114[0], t49[0], t112[0])]);
				}
				res = R([vbslq_u32(live[0], t112[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `clif_f17_group`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i766c683189b45e5c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x4 = (x3 as u64).wrapping_mul((x1.wrapping_add((44u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shr(35u64 as u32) as u32;
	x5 = (x1.wrapping_add((20u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x4.wrapping_mul(64u32));
	res = (x5 as u64).wrapping_shl(32u64 as u32) | (x3.wrapping_sub(x4.wrapping_mul((x1.wrapping_add((40u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) as u64);
	return res;
}

/// `ukl_blocks`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7691027acab70083(l: &Launch, lid0: u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) -> [u8; 168] {
	let mut x21 = [0u8; 168];
	let mut live = splat(u32::MAX);
	let mut res: [u8; 168] = [0u8; 168];
	((x21.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned((blk0 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned((blk1 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned((blk2 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned((blk3 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned((blk4 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut *const u8).write_unaligned((blk5 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut *const u8).write_unaligned((blk6 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut *const u8).write_unaligned((blk7 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut *const u8).write_unaligned((blk8 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned((blk9 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut *const u8).write_unaligned((blk10 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut *const u8).write_unaligned((blk11 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut *const u8).write_unaligned((blk12 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut *const u8).write_unaligned((blk13 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut *const u8).write_unaligned((blk14 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut *const u8).write_unaligned((blk15 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut *const u8).write_unaligned((blk16 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut *const u8).write_unaligned((blk17 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut *const u8).write_unaligned((blk18 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut *const u8).write_unaligned((blk19 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut *const u8).write_unaligned((blkd as *const u8));
	res = ((x21.as_mut_ptr() as *const u8) as *const [u8; 168]).read_unaligned();
	return res;
}

/// `consolidate_place_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i769624f5ed01865c(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t21: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = iced142d23ebc369a(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, ph, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					} else {
						let t24: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t26: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = iced142d23ebc369a(l, lid0, t13, t0.as_ptr(), t24, t25, ph, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i490d8598aff55b18(l, lid0, meter, ph);
			}
		}
	}
}

/// `cache_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76a13cc84f2dae8f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	res = ld_u16(x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u8, t0, 1);
	return res;
}

/// `clif_f17_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76a79bcc63c89a48(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i6fc0ee0da136267b(l, lid0, live, x0, x1, x2, x3);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(x3.wrapping_add(1u32));
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `sk_page_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i777848ea7a34f962(l: &Launch, lid0: u32, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = i59dd0bb06de017a5(l, lid0, splat(u32::MAX), x0, x1);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	if ((x4) == (0u64)) {
		let t0 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	res = 1i32 != 0;
	return res;
}

/// `delta_first`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7784ea28afd5fd48(l: &Launch, lid0: u32, arg5: *const u8, ph: &PhaseP, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = ic4a2dc13010eeef9(l, lid0, arg5, ph);
	res = (t0.wrapping_add(3u64.wrapping_mul(4u64) as usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_labels_begin`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i778dd23b3dfd986a(l: &Launch, lid0: u32, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(128u64);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(2u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `kill_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77a8abf871356497(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x4 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x3) != (x4)) {
		res = x3 < x4;
		return res;
	}
	x5 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x6 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x5) != (x6)) {
		res = x5 < x6;
		return res;
	}
	res = x1 < x2;
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i782917b05b756ba2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = ib4f2580f5bb77d30(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8: R<1> = R([vcgeq_u32(x2[0], x4_32[0])]);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10: R<1> = R([vcltq_u32(x2[0], x4_36[0])]);
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t9[0], t10[0])]);
			let t13: R<1> = R([vbicq_u32(t9[0], t10[0])]);
			{
				t11 = R([vbslq_u32(t12[0], x3[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
			}
			res = R([vbslq_u32(t9[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			x3 = x4_40;
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7951f63b382b448e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 16u32);
	let t1: R<1> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x3) & 31) as i32)))]);
	let t2 = splat(15u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `phase_sketch`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79cd6bd6538f0396(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, shared: *const u8, shared_x7: *const u8, arg5: *const u8) {
    let a0: u32 = (x0.wrapping_add(200usize) as *const u32).read_unaligned();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x17 = Z1;
	let mut live = splat(u32::MAX);
	x9 = x2.wrapping_add(((383u32 & (!63u32)) as u64) as usize).wrapping_add((x3.wrapping_mul(84352u32) as u64) as usize);
	x10 = 0u64 as u64 as usize as *const u8;
	x11 = 4294967295u32;
	x12 = 0u32;
	if ((a0) != (4294967295u32)) {
		x10 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, a0);
		x13 = (x10.wrapping_add(336usize) as *const u64).read_unaligned() as u32;
		x14 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32), 1u32);
		let t0 = i8e57f017c4174f5f(l, lid0, x10, x13.wrapping_add(216u32));
		let mut t1: bool = t0 > 8u32.wrapping_mul(x3);
		if t1 {
			let t2 = i8e57f017c4174f5f(l, lid0, x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			t1 = t2 > 0u32;
		}
		if t1 {
			x11 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)), 1u32);
			let t3 = i8e57f017c4174f5f(l, lid0, x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			x12 = x11.wrapping_add(t3);
		}
	}
	if ((x11) != (4294967295u32)) {
		ic51006b3beebfbb2(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x15 = i5d1e6755a9f85b05(l, lid0, splat(u32::MAX), x1);
	x16 = i5f24ed675e925d7d(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t4 = iota(x4);
		let t5 = Z1;
		let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
		{
			let t8 = bits(&t7);
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				iea1a89895a6ffe6b(l, lid0, x9);
			}
			let mut t10 = splat(if x11 != 4294967295u32 { u32::MAX } else { 0 });
			if (((x11) != (4294967295u32))) {
				let t11: R<1>;
				let t12 = bits(&t7);
				let mut t13 = [0u32; 8];
				let mut t14 = t12;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i383efe0b4d1564e0(l, lid0, x9, x10, x11, x12);
					t13[j] = if t15 { u32::MAX } else { 0 };
				}
				t11 = core::mem::transmute::<[u32; 8], R<1>>(t13);
				t10 = R([vmvnq_u32(t11[0])]);
			}
			let t16: R<1> = R([vandq_u32(t10[0], t7[0])]);
			if any(&t16) {
				let t17 = bits(&t7);
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					iea1a89895a6ffe6b(l, lid0, x9);
				}
			}
		}
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	ia13b9feff7410eee(l, lid0, x9, x1, x15, x3, x4, x5, shared);
	i00345e7e782f7ee7(l, lid0, x9, x0, a0, x1, x16, x3, x4, x5, shared);
	x17 = i26d9e7ada845adae(l, lid0, x9, 0u64 as u64 as usize as *const u8, 0u32, x4, x5, shared);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t19 = iota(x4);
		let t20 = Z1;
		let t21: R<1> = R([vceqq_u32(t19[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		{
			let t23 = splat(8u32);
			let t24 = i259066cdadf2315b(l, lid0, t22, arg5, 1u32, x17, t23);
			let t25 = bits(&t22);
			if t25 != 0 {
			    let j = 31 - t25.leading_zeros() as usize;
			    (shared_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t24)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x18 = (shared_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x18) == (4294967295u32)) {
		return;
	}
	let t26 = i26d9e7ada845adae(l, lid0, x9, x1, x18, x4, x5, shared);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t27 = iota(x4);
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(t27[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		{
			let t31: R<1>;
			let t32 = bits(&t30);
			let mut t33 = [0u32; 8];
			let mut t34 = t32;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x1, x15.wrapping_add(216u32), 1u32);
				t33[j] = t35;
			}
			t31 = core::mem::transmute::<[u32; 8], R<1>>(t33);
			let t36 = splat(8u32.wrapping_mul(x3));
			let t37: R<1> = R([vaddq_u32(t31[0], t36[0])]);
			let t38 = bits(&t30);
			let t39 = core::mem::transmute::<R<1>, [u32; 8]>(t37);
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
			let mut t41 = t38;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t39[j], x18, t40[j], 1u32);
			}
		}
	}
}

/// `text_char`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79dee5d0bcb56b80(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < 55296u32;
	if !t0 {
		let mut t1: bool = x0 >= 57344u32;
		if t1 {
			t1 = x0 <= 1114111u32;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `ukl_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a2757b57baefce5(l: &Launch, lid0: u32, x0: u32, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x1;
	} else {
		t0 = x0;
	}
	res = t0;
	return res;
}

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a4bc596f7206bcc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z1; 2];
	let mut x2_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z1;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(32u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x2_8 = i405b042d48b2ccda(l, lid0, live, t6, t7, t11, x1);
	let t12 = x0 + splat64(8u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t14 = ldj_u64(|j| (t13[j] as *const u8) as *const u8);
	let t15 = x0 + splat64(32u64);
	let t16: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	let t17 = x0 + splat64(8u64);
	let t18: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t19 = ldj_u64(|j| (t18[j] as *const u8) as *const u8);
	x2_12 = i51a4ff1fc7990920(l, lid0, live, t14, t15, t19, x1);
	x2_16 = 0i32 != 0;
	let mut t20 = [[0u8; 24]; 8];
	let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t20[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8); (t20[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t20[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t20[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t20[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t20[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t20[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `rr_lang_name`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a65648a5ac5d0ec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 24] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: u32 = 0;
	let mut x6_12: u32 = 0;
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	x6_8 = 0u32;
	x6_12 = 0u32;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t0: u32;
	if ((x1) > (0u32)) {
		t0 = (x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
	} else {
		t0 = 0u32;
	}
	x6_8 = x5.wrapping_add(t0);
	x6_12 = x5.wrapping_add((x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned());
	x6_16 = 0i32 != 0;
	let mut t1 = [0u8; 24];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x6_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x6_12);
	(t1.as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16);
	(t1.as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17);
	(t1.as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20);
	res = (t1.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `consolidate_pscan_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a95c3f5af34170c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie465fe82713dc185(l, lid0, live, x0, x1, x2, 1i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, x6_204);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `layer_part`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ab6389fce5706d2(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 64);
	x2 = i802454d4e888592b(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 64);
	x3 = i668d16a14ac304b0(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t5 = R([vandq_u32(t5[0], t6[0])]);
		if !any(&t5) { break; }
		let t7: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x5 = R([vshlq_u32(t7[0], vdupq_n_s32(-1))]);
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10: R<2>;
		let t11 = bits(&t5);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], 0u32);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t14);
		} else {
			let t18 = Z1;
			t10 = i5f3bdfadb926e537(l, lid0, t5, t9, x5, t18);
		}
		let t19 = lt64s(t10, x1);
		let t20: R<1> = R([vandq_u32(t5[0], t19[0])]);
		{
			let t21 = splat(1u32);
			let t22: R<1> = R([vaddq_u32(x5[0], t21[0])]);
			x2 = R([vbslq_u32(t20[0], t22[0], x2[0])]);
		}
		let t23: R<1> = R([vbicq_u32(t5[0], t19[0])]);
		{
			x3 = R([vbslq_u32(t23[0], x5[0], x3[0])]);
		}
	}
	let t24: R<1> = R([vcltq_u32(x2[0], x4[0])]);
	let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
	let mut t26: R<1> = t24;
	if any(&t25) {
		let t27 = ix_on(t25, t0);
		let t28 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t27, 64);
		let t29: R<2>;
		let t30 = bits(&t25);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 16]>(t28);
			let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t33 = [0u32; 16];
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j], 0u32);
				let t36: u64 = t35 as u64;
				t33[j] = t36 as u32;
				t33[8 + j] = (t36 >> 32) as u32;
			}
			t29 = core::mem::transmute::<[u32; 16], R<2>>(t33);
		} else {
			let t37 = Z1;
			t29 = i5f3bdfadb926e537(l, lid0, t25, t28, x2, t37);
		}
		let t38 = eq64(t29, x1);
		t26 = R([vbslq_u32(t25[0], t38[0], t26[0])]);
	}
	let mut t39 = Z1;
	let t40: R<1> = R([vandq_u32(live[0], t26[0])]);
	let t41: R<1> = R([vbicq_u32(live[0], t26[0])]);
	{
		t39 = R([vbslq_u32(t40[0], x2[0], t39[0])]);
	}
	{
		let t42 = splat(4294967295u32);
		t39 = R([vbslq_u32(t41[0], t42[0], t39[0])]);
	}
	res = t39;
	return res;
}

/// `sk_rank_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7be5813227b8b639(l: &Launch, lid0: u32, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u64 = 0;
	let mut live = splat(u32::MAX);
	x3 = ib94d53bb5415aa26(l, lid0, splat(u32::MAX), x1);
	let t0 = i3baf8410a39a5cfd(l, lid0, splat(u32::MAX), x3);
	let t1 = i1b82f67f19904546(l, lid0, splat(u32::MAX), x3);
	let t2 = i02c133942fbd0384(l, lid0, splat(u32::MAX), t0, t1);
	(x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
}

