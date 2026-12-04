//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `atom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62db8b2130be2607(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 32);
	let t3 = Z1;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i76bfe2cf3a42919c(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6: R<1> = R([vcneq_u32(t5[0], t3[0])]);
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vcneq_u32(x5[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		t4 = R([vandq_u32(t4[0], t9[0])]);
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12: R<1> = R([vcltq_u32(t11[0], x5[0])]);
			t10 = R([vandq_u32(t10[0], t12[0])]);
			if !any(&t10) { break; }
			let t13: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t14 = splat(255u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t17 = splat(8u32);
			let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
			let t19: R<1> = R([t15[0]]);
			let t20: R<1> = R([t18[0]]);
			let t21 = shlv64(cat_w(t19, Z1), t20);
			let t22 = x2 | t21;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t22[r], x2[r])));
			let t23: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t24 = splat(7u32);
			let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t10[0], t25[0])]);
			{
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let mut t31 = [0u32; 32];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i4703b455ac207b8e(l, lid0, splat(u32::MAX), (t29[16 + j] as u64) << 32 | t29[j] as u64, (t30[16 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[16 + j] = (t34 >> 32) as u32;
					}
					t27 = core::mem::transmute::<[u32; 32], R<2>>(t31);
				} else {
					t27 = i0aed128a874a8ba1(l, lid0, t26, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t27[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t0[r], x2[r])));
			}
			let t35: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = R([vsubq_u32(x6[0], t35[0])]);
		}
	}
	let t38: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
	let t39: R<1> = R([vcneq_u32(t38[0], t3[0])]);
	let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t41: R<2>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t44 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t45 = [0u32; 32];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = i4703b455ac207b8e(l, lid0, splat(u32::MAX), (t43[16 + j] as u64) << 32 | t43[j] as u64, (t44[16 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[16 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 32], R<2>>(t45);
		} else {
			t41 = i0aed128a874a8ba1(l, lid0, t40, x1, x2);
		}
		x1 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t41[r], x1[r])));
	}
	let t49 = cat_w(lo(x6), Z1);
	res = i0aed128a874a8ba1(l, lid0, live, x1, t49);
	return res;
}

/// `wv_refuse`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62f18beddb83bb58(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x0.wrapping_add(324usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x2))));
	(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x2);
}

/// `px_insert`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i630d44daaa41e026(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	x5 = 0u32;
	let t0 = i6014be497089977a(l, lid0, live, x1);
	let t1: R<1> = R([t0[0]]);
	let t2 = x0 + cat_w(t1, Z1);
	x6 = lda_u32(t2, live);
	let mut t3 = live;
	loop {
		let t4 = splat(x5);
		let t5: R<1> = R([vcltq_u32(t4[0], x6[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7: R<1>;
		let t8 = bits(&t3);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], x5, 0u32);
				t11[j] = t13;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			let t14 = splat(x5);
			t7 = i7eaadaf05cc83777(l, lid0, t3, x0, x1, t14, 0u32);
		}
		let t15: R<1> = R([vcneq_u32(t7[0], x2[0])]);
		let t16: R<1> = R([vandq_u32(t3[0], t15[0])]);
		if any(&t16) {
			t6 = R([vorrq_u32(t6[0], t16[0])]);
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t17) {
			let t18: R<1>;
			let t19 = bits(&t17);
			if t19.count_ones() <= 2 {
				let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t22 = [0u32; 16];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], x5, 1u32);
					t22[j] = t24;
				}
				t18 = core::mem::transmute::<[u32; 16], R<1>>(t22);
			} else {
				let t25 = splat(x5);
				t18 = i7eaadaf05cc83777(l, lid0, t17, x0, x1, t25, 1u32);
			}
			x7 = t18;
			let t26: R<1>;
			let t27 = bits(&t17);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t30 = [0u32; 16];
				let mut t31 = t27;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], x5, 2u32);
					t30[j] = t32;
				}
				t26 = core::mem::transmute::<[u32; 16], R<1>>(t30);
			} else {
				let t33 = splat(x5);
				t26 = i7eaadaf05cc83777(l, lid0, t17, x0, x1, t33, 2u32);
			}
			x8 = t26;
			let t34: R<1>;
			let t35 = bits(&t17);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t38 = [0u32; 16];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t36[16 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8, t37[j], x5, 3u32);
					t38[j] = t40;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				let t41 = splat(x5);
				t34 = i7eaadaf05cc83777(l, lid0, t17, x0, x1, t41, 3u32);
			}
			let t42: R<1>;
			let t43 = bits(&t17);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t48 = [0u32; 16];
				let mut t49 = t43;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ifa8853ba4c459586(l, lid0, splat(u32::MAX), ((t44[16 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], t46[j], t47[j]);
					t48[j] = t50;
				}
				t42 = core::mem::transmute::<[u32; 16], R<1>>(t48);
			} else {
				t42 = ie8b47a3bef3a520f(l, lid0, t17, x3, x4, x2, x7);
			}
			let t51 = splat(1u32);
			let t52: R<1> = R([vsubq_u32(x8[0], t51[0])]);
			let t53: R<1> = R([vandq_u32(t42[0], t52[0])]);
			let t54 = splat(536870911u32);
			let t55: R<1> = R([vandq_u32(t53[0], t54[0])]);
			let t56 = splat(4u32);
			let t57: R<1> = R([vmulq_u32(t56[0], t55[0])]);
			x9 = R([vaddq_u32(t34[0], t57[0])]);
			let t58: R<1> = R([x9[0]]);
			let t59 = x0 + cat_w(t58, Z1);
			let t60: R<1> = R([vaddq_u32(x4[0], t51[0])]);
			x10 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_exchange(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t17)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t59)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t60)))));
			let t61: R<1>;
			let t62 = bits(&t17);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t65 = [0u32; 16];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t63[16 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], x5, 4u32);
					t65[j] = t67;
				}
				t61 = core::mem::transmute::<[u32; 16], R<1>>(t65);
			} else {
				let t68 = splat(x5);
				t61 = i7eaadaf05cc83777(l, lid0, t17, x0, x1, t68, 4u32);
			}
			let t69: R<1> = R([vmulq_u32(t56[0], x4[0])]);
			let t70: R<1> = R([vaddq_u32(t61[0], t69[0])]);
			let t71: R<1> = R([t70[0]]);
			let t72 = x0 + cat_w(t71, Z1);
			sta_u32(t72, t17, x10);
		}
		let t73: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t74 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `i128_lt`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i632fa587bfd85610(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32) -> R<1> {
    let a0: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a1: u64 = (x0 as *const u64).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = lt64s(splat64(a0 as u64), t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 16);
	let t6 = eq64(splat64(a0 as u64), t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x1b as *const u8, t7, 16);
	let t9 = lt64(splat64(a1), t8);
	let t10: R<1> = R([vandq_u32(t6[0], t9[0])]);
	res = R([vorrq_u32(t3[0], t10[0])]);
	return res;
}

/// `wv_key_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6348d916d6f0de3b(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x3 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(2654435769u32);
	x3 = R([veorq_u32(t0[0], x0[0])]);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3: R<1> = R([vcltq_u32(t2[0], x2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = bits(&t1);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut x2_j: u32 = t6[j];
				let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut x3_j: u32 = t7[j];
				let mut x4_j: u32 = x4;
				let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let mut x5_j: u64 = (t8[16 + j] as u64) << 32 | t8[j] as u64;
				loop {
					if !(x4_j < x2_j) { break; }
					x5_j = ((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(128)).wrapping_add((x4_j as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					x3_j = (x3_j ^ (x5_j as u32)).wrapping_mul(2246822519u32);
					x3_j = (x3_j ^ (x5_j.wrapping_shr(32u64 as u32) as u32)).wrapping_mul(3266489917u32);
					let t9 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t10 = words1(x3);
				t10[j] = x3_j as u32;
				x3 = regs1(t10);
				let mut t11 = words2(x5);
				t11[j] = x5_j as u32;
				t11[16 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs2(t11);
			}
			break;
		}
		let t12 = iota(x1i);
		let t13 = ix_on(t1, t12);
		x5 = ld_u64(x1b.wrapping_add((x4 as u64).wrapping_mul(8u64) as usize) as *const u8, t13, 128);
		let t14: R<1> = R([x5[0]]);
		let t15: R<1> = R([veorq_u32(x3[0], t14[0])]);
		let t16 = splat(2246822519u32);
		let t17: R<1> = R([vmulq_u32(t15[0], t16[0])]);
		x3 = R([vbslq_u32(t1[0], t17[0], x3[0])]);
		let t18 = shr64(x5, 32u64 as u32);
		let t19: R<1> = R([t18[0]]);
		let t20: R<1> = R([veorq_u32(x3[0], t19[0])]);
		let t21 = splat(3266489917u32);
		let t22: R<1> = R([vmulq_u32(t20[0], t21[0])]);
		x3 = R([vbslq_u32(t1[0], t22[0], x3[0])]);
		let t23: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t24 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t25: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x3[0], t25[0])]);
	return res;
}

/// `phase_ixoffs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63a84d8afbe4f447(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z1; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t1, 472);
	let t3 = splat(1u32);
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5 = iota(x4);
	let mut t6x = [0u32; 16];
	let mut t6y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(16 * r), t5[r]); vst1q_u32(t6y.as_mut_ptr().add(16 * r), t4[r]); }
	for j in 0..16 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t7, 472);
	let t9: R<1> = R([vaddq_u32(t8[0], t3[0])]);
	let mut t10x = [0u32; 16];
	let mut t10y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t10x.as_mut_ptr().add(16 * r), t5[r]); vst1q_u32(t10y.as_mut_ptr().add(16 * r), t9[r]); }
	for j in 0..16 { t10x[j] = (t10x[j] as u32).checked_rem(t10y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t10x.as_ptr().add(0))]);
	x7 = i7bd9da8edf13e8ee(l, lid0, live, x0, x2b, x2i, x5);
	let t11 = i762c3d951776a804(l, lid0, live, x0, x2b, x2i, x5);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		x8 = Z1;
		let t13 = ix_on(live, t0);
		x9 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t13, 472);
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
					let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut x3_j: u32 = t18[j];
					let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut x5_j: u32 = t19[j];
					let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut x6_j: u32 = t20[j];
					let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let mut x8_j: u32 = t21[j];
					let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut x9_j: u32 = t22[j];
					let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
					let mut x10_j: u32 = t23[j];
					let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
					let mut x11_j: u32 = t24[j];
					loop {
						if !(x8_j < x9_j) { break; }
						x10_j = x8_j.wrapping_add(x9_j).checked_div(2u32).unwrap_or(0);
						x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x5_j.wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(472)) as usize as u64) as u64).wrapping_add(220u64) as *const u32).read_unaligned()).wrapping_add(x10_j))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(104))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(104))) as usize as u64)) as u64)).wrapping_add(20u64) as *const u32).read_unaligned()).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(472))) as usize as u64)) as u64)).wrapping_add(228u64) as *const u32).read_unaligned()).wrapping_sub(1u32)))) < (x6_j)) {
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
			let t32 = ld_u64(x1b as *const u8, t31, 104);
			let t33 = ix_on(t14, t0);
			let t34 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t33, 472);
			let t35: R<1> = R([vmulq_u32(x5[0], t34[0])]);
			let t36: R<1> = R([vaddq_u32(t35[0], x10[0])]);
			let t37 = splat(4u32);
			let t38: R<1> = R([vmulq_u32(t37[0], t36[0])]);
			let t39: R<1> = R([vaddq_u32(x3[0], t38[0])]);
			let t40: R<1> = R([t39[0]]);
			let t41 = t32 + cat_w(t40, Z1);
			x11 = lda_u32(t41, t14);
			let t42 = ix_on(t14, t30);
			let t43 = ld_u64(x1b as *const u8, t42, 104);
			let t44 = ix_on(t14, t30);
			let t45 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t44, 104);
			let t46 = splat(8u32);
			let t47: R<1> = R([vmulq_u32(t46[0], x11[0])]);
			let t48: R<1> = R([vaddq_u32(t45[0], t47[0])]);
			let t49: R<1> = R([t48[0]]);
			let t50 = t43 + cat_w(t49, Z1);
			let t51 = lda_u64(t50, t14);
			let t52: R<1> = R([t51[0]]);
			let t53 = ix_on(t14, t0);
			let t54 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t53, 472);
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

/// `src_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i642df3e7497744d1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vcltq_u32(t3[0], x1[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x1[0], t5[0])]);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t9 = R([vandq_u32(t9[0], t10[0])]);
		if !any(&t9) { break; }
		let t11: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14 = i5a27073de2c7ebdf(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t15 = Z1;
		let t16: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t17: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t18 = splat(1u32);
			t15 = R([vbslq_u32(t16[0], t18[0], t15[0])]);
		}
		{
			let t19 = Z1;
			t15 = R([vbslq_u32(t17[0], t19[0], t15[0])]);
		}
		let t20: R<1> = R([vaddq_u32(x5[0], t15[0])]);
		x5 = R([vbslq_u32(t9[0], t20[0], x5[0])]);
		let t21: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vaddq_u32(x6[0], t22[0])]);
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `wv_value`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6430c0d8ecfe5b9e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = x5 & 255u32;
	x7 = x5.wrapping_shr(8u32 as u32) & 255u32;
	x8 = x5.wrapping_shr(16u32 as u32) & 255u32;
	if ((x7) == (255u32)) {
		res = splat64(x2 as u64);
		return res;
	}
	let mut t0: bool = x7 == 6u32;
	if !t0 {
		t0 = x6 == 255u32;
	}
	let t1: u32;
	if t0 {
		t1 = 0u32;
	} else {
		let t2 = ida1ddee9d697f8f3(l, lid0, live, x3, x4, 4u32.wrapping_add(x6));
		t1 = (x3.wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned();
	}
	x9 = t1;
	res = i149883c9def63ffe(l, lid0, live, x0, x1, x2, x7, x9, x8);
	return res;
}

/// `ch_reaches`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64636761eb6ea6c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x5 = 0u32;
	loop {
		if !(x5 < x1) { break; }
		let t0 = i25f768ffde258994(l, lid0, live, x0, x5);
		(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t0 & (!4u32));
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	x6 = 1i32 != 0;
	't2: loop {
		if !x6 { break; }
		x6 = 0i32 != 0;
		x7 = 0u32;
		't3: loop {
			if !(x7 < x1) { break; }
			't4: {
				let t5 = i7bf2f0baf37b246f(l, lid0, live, x0, x7);
				let mut t6: bool = !t5;
				if !t6 {
					let t7 = i25f768ffde258994(l, lid0, live, x0, x7);
					t6 = (t7 & 4u32) != 0u32;
				}
				if t6 {
					break 't4;
				}
				x8 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x7);
				x9 = 0u32;
				't8: loop {
					if !(x9 < x1) { break; }
					't9: {
						let t10 = i7bf2f0baf37b246f(l, lid0, live, x0, x9);
						let mut t11: bool = !t10;
						if !t11 {
							let t12 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x9);
							let mut t13: bool = t12 != x3;
							if t13 {
								let t14 = i25f768ffde258994(l, lid0, live, x0, x9);
								t13 = (t14 & 4u32) == 0u32;
							}
							t11 = t13;
						}
						let mut t15: bool = t11;
						if !t15 {
							let t16 = ibe35eb0c1eeabde3(l, lid0, live, x0, x2, x9, x8);
							t15 = !t16;
						}
						if t15 {
							break 't9;
						}
						let t17 = i25f768ffde258994(l, lid0, live, x0, x7);
						(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x7)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t17 | 4u32);
						x6 = 1i32 != 0;
						break 't8;
					}
					let t18 = x9;
					x9 = x9.wrapping_add(1u32);
				}
			}
			let t19 = x7;
			x7 = x7.wrapping_add(1u32);
		}
	}
	x10 = 0i32 != 0;
	x11 = 0u32;
	loop {
		if !(x11 < x1) { break; }
		let t20 = i25f768ffde258994(l, lid0, live, x0, x11);
		let mut t21: bool = (t20 & 4u32) != 0u32;
		if t21 {
			let t22 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x11);
			t21 = t22 == x4;
		}
		if t21 {
			x10 = 1i32 != 0;
		}
		let t23 = i25f768ffde258994(l, lid0, live, x0, x11);
		(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x11)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t23 & (!4u32));
		let t24 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `k0_pass_stmts_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6466d2629b707ec4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = id0760d95519e7ff2(l, lid0, live, x0, x2);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	x10 = 0u32;
	x11 = 0u32;
	loop {
		if !(x11 < x9) { break; }
		x10 = x10.wrapping_add((x6.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x11)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	(x6.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(x10);
	res = x9;
	return res;
}

/// `enc_min`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64966da535ac2d9c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vcltq_u32(x0[0], x1[0])]);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		t1 = R([vbslq_u32(t2[0], x0[0], t1[0])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x1[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `rr_first`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64e62b13433a9fb9(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = (*x0)[1];
	res = i827bce35cf15586f(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), t1, x1);
	return res;
}

/// `k0_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64e9456529433c2c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: i64, x6: R<2>, x7: R<2>) {
	let mut x8 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(128u64 as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let t8: R<1> = R([vandq_u32(t7[0], t6[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t9) {
		let t10: R<1>;
		let t11 = bits(&t9);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 16];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i0e2f8fc94ddb5f59(l, lid0, splat(u32::MAX), x1);
				t12[j] = t14;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			let t15 = i0e2f8fc94ddb5f59(l, lid0, t9, x1);
			t10 = splat(t15);
		}
		x8 = t10;
		let t16 = ix_on(t9, t0);
		let t17 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t16, 136);
		let t18 = ix_on(t9, t0);
		let t19 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 136);
		let t20 = bits(&t9);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<2>, [u32; 32]>(t17);
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(t19);
			let t23 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t21[16 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j], 0u32, ((t23[16 + j] as u64) << 32 | t23[j] as u64) as i64);
			}
		} else {
			let t25 = Z1;
			ieada0311f9031904(l, lid0, t9, t17, t19, t25, x2);
		}
		let t26 = ix_on(t9, t0);
		let t27 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t26, 136);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 136);
		let t30 = bits(&t9);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 32]>(t27);
			let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t29);
			let t33 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t31[16 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j], 1u32, ((t33[16 + j] as u64) << 32 | t33[j] as u64) as i64);
			}
		} else {
			let t35 = splat(1u32);
			ieada0311f9031904(l, lid0, t9, t27, t29, t35, x3);
		}
		let t36 = splat(2u32);
		let t37: R<1> = R([vcgtq_u32(x8[0], t36[0])]);
		let t38: R<1> = R([vandq_u32(t37[0], t9[0])]);
		if any(&t38) {
			let t39 = ix_on(t9, t0);
			let t40 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t39, 136);
			let t41 = ix_on(t9, t0);
			let t42 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t41, 136);
			let t43 = bits(&t9);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 32]>(t40);
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t42);
				let t46 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t44[16 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 2u32, ((t46[16 + j] as u64) << 32 | t46[j] as u64) as i64);
				}
			} else {
				ieada0311f9031904(l, lid0, t9, t40, t42, t36, x4);
			}
		}
		let t48 = splat(3u32);
		let t49: R<1> = R([vcgtq_u32(x8[0], t48[0])]);
		let t50: R<1> = R([vandq_u32(t49[0], t9[0])]);
		if any(&t50) {
			let t51 = ix_on(t9, t0);
			let t52 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t51, 136);
			let t53 = ix_on(t9, t0);
			let t54 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t53, 136);
			let t55 = bits(&t9);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 32]>(t52);
				let t57 = core::mem::transmute::<R<1>, [u32; 16]>(t54);
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t56[16 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 3u32, x5);
				}
			} else {
				let t59 = splat64(x5 as u64);
				ieada0311f9031904(l, lid0, t9, t52, t54, t48, t59);
			}
			let t60 = ix_on(t9, t0);
			let t61 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t60, 136);
			let t62 = ix_on(t9, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t62, 136);
			let t64 = bits(&t9);
			if t64.count_ones() <= 2 {
				let t65 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
				let t66 = core::mem::transmute::<R<1>, [u32; 16]>(t63);
				let t67 = core::mem::transmute::<R<2>, [u32; 32]>(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t65[16 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 4u32, ((t67[16 + j] as u64) << 32 | t67[j] as u64) as i64);
				}
			} else {
				let t69 = splat(4u32);
				ieada0311f9031904(l, lid0, t9, t61, t63, t69, x6);
			}
			let t70 = ix_on(t9, t0);
			let t71 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t70, 136);
			let t72 = ix_on(t9, t0);
			let t73 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t72, 136);
			let t74 = bits(&t9);
			if t74.count_ones() <= 2 {
				let t75 = core::mem::transmute::<R<2>, [u32; 32]>(t71);
				let t76 = core::mem::transmute::<R<1>, [u32; 16]>(t73);
				let t77 = core::mem::transmute::<R<2>, [u32; 32]>(x7);
				let mut t78 = t74;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t75[16 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], 5u32, ((t77[16 + j] as u64) << 32 | t77[j] as u64) as i64);
				}
			} else {
				let t79 = splat(5u32);
				ieada0311f9031904(l, lid0, t9, t71, t73, t79, x7);
			}
		}
		let t80 = ix_on(t9, t0);
		let t81 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t80, 136);
		let t82 = ix_on(t9, t0);
		let t83 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t82, 136);
		let t84 = ix_on(t9, t0);
		let t85 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t84, 136);
		i53c3321317412bad(l, lid0, t9, t81, t83, t85);
		let t86 = ix_on(t9, t0);
		let t87 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t86, 136);
		let t88 = t87;
		let t89 = splat(1u32);
		let t90: R<1> = R([vaddq_u32(t87[0], t89[0])]);
		let t91 = words1(t0);
		stj_u32(t9, t90, |j| (x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t91[j] as usize * 136));
	}
	let t92 = ix_on(live, t0);
	let t93 = ld_u32(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t92, 136);
	let t94 = t93;
	let t95 = splat(1u32);
	let t96: R<1> = R([vaddq_u32(t93[0], t95[0])]);
	let t97 = words1(t0);
	stj_u32(live, t96, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t97[j] as usize * 136));
}

/// `i128_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i651cdee9560b1fbb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 16] {
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	let t0 = i372f517e2ef7337d(l, lid0, live, x0b, x0i, x1b, x1i);
	let t1 = ibd10874c239b7478(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `fx_lo`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i652e6620f433241a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((384u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_sort_items`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6531413071c4047c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1 as u64);
	let t1 = lda_u32(t0, live);
	let t2: R<1> = R([vcltq_u32(t1[0], x2[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], x2[0], t3[0])]);
	}
	{
		let t6 = Z1;
		t3 = R([vbslq_u32(t5[0], t6[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `delta_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6561659770e00fcd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	x2 = 0u32;
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		x4 = i3263a9b19f7c8ac8(l, lid0, live, x0, x3);
		let t1 = i9d717b69ec7f538a(l, lid0, live, x4);
		if !(t1) {
			let t2 = i5d1a84841b8001f0(l, lid0, live, x4);
			res = x2.wrapping_add(t2);
			return res;
		}
		let t3 = idb16c44b2d552bb4(l, lid0, live, x4);
		x2 = x2.wrapping_add(t3);
		x3 = i62d8bbccd25488cd(l, lid0, live, x4);
	}
	res = x2;
	return res;
}

/// `sk_group_emit`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6565f9f0661797b2(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, shared: *const u8) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: bool = false;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x7, mut x16, mut x19, mut x23, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [Z1; 10];
	let mut x11 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x6 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let t0 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (x0 as *const u64).read_unaligned());
	x7 = splat(2u32.wrapping_add(t0));
	let t1 = iota(x3);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t3[0])]);
	{
		if any(&t4) { (x1.wrapping_add((x2 as u64) as usize) as *mut u8).write_unaligned(1u8); }
		if any(&t4) { (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *mut u8).write_unaligned(x6 as u8); }
		let t5: R<1>;
		let t6 = bits(&t4);
		let mut t7 = [0u32; 16];
		let mut t8 = t6;
		while t8 != 0 {
			let j = t8.trailing_zeros() as usize;
			t8 &= t8 - 1;
			let t9 = ic5de1b2bef998174(l, lid0, x1, x2.wrapping_add(2u32), (x0 as *const u64).read_unaligned());
			t7[j] = t9;
		}
		t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
	}
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		x8 = x3;
		loop {
			let t10 = iota(x8);
			let t11 = splat(256u32);
			let t12: R<1> = R([vcltq_u32(t10[0], t11[0])]);
			if !all(&t12) { break; }
			let t13 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let t14: R<1> = R(core::array::from_fn(|r| vldw_u8((t13 as *const u8).add(16 * r))));
			let t15 = splat(x2);
			let t16: R<1> = R([vaddq_u32(t15[0], x7[0])]);
			let t17: R<1> = R([vaddq_u32(t16[0], t10[0])]);
			let t18 = words1(t17);
			stjf_u8(t14, |j| (x1 as *mut u8).add(t18[j] as usize * 1));
			x8 = x8.wrapping_add(x4);
		}
		let mut t19 = live;
		loop {
			let t20 = iota(x8);
			let t21 = splat(256u32);
			let t22: R<1> = R([vcltq_u32(t20[0], t21[0])]);
			t19 = R([vandq_u32(t19[0], t22[0])]);
			if !any(&t19) { break; }
			let t23 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let mut t24: R<1>;
			if all(&t19) {
				t24 = R(core::array::from_fn(|r| vldw_u8((t23 as *const u8).add(16 * r))));
			} else {
				let t25 = ix_on(t19, t20);
				t24 = ld_u8(x0.wrapping_add(80usize) as *const u8, t25, 1);
			}
			let t26 = splat(x2);
			let t27: R<1> = R([vaddq_u32(t26[0], x7[0])]);
			let t28: R<1> = R([vaddq_u32(t27[0], t20[0])]);
			let t29 = words1(t28);
			stj_u8(t19, t24, |j| (x1 as *mut u8).add(t29[j] as usize * 1));
			let t30: R<1> = R([vandq_u32(t19[0], live[0])]);
			x8 = x8.wrapping_add(x4);
		}
	}
	let t31 = splat(256u32);
	x7 = R([vaddq_u32(x7[0], t31[0])]);
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t32 = iota(x10);
		let t33: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let mut t34 = Z2;
		let t35: R<1> = R([vmvnq_u32(t33[0])]);
		if any(&t33) {
			let mut t36: R<1>;
			if all(&t33) {
				let t37 = (x0.wrapping_add(336usize) as *const u32).add(x10 as usize);
				t36 = R([vld1q_u32(t37.add(0))]);
			} else {
				let t38 = ix_on(t33, t32);
				let t39 = x0.wrapping_add(336usize) as *const u32;
				let mut t40 = Z1;
				let t41 = words1(t38);
				t40 = ldj_u32(|j| t39.add(t41[j] as usize) as *const u8);
				t36 = t40;
			}
			let t42 = sx64(t36);
			let t43: R<2>;
			let t44 = bits(&t33);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<2>, [u32; 32]>(t42);
				let mut t46 = [0u32; 32];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i421b93e78ad0d1d4(l, lid0, ((t45[16 + j] as u64) << 32 | t45[j] as u64) as i64);
					let t49: u64 = t48;
					t46[j] = t49 as u32;
					t46[16 + j] = (t49 >> 32) as u32;
				}
				t43 = core::mem::transmute::<[u32; 32], R<2>>(t46);
			} else {
				t43 = i6754608daadf64a0(l, lid0, t33, t42);
			}
			t34 = R(core::array::from_fn(|r| vbslq_u32(t33[0], t43[r], t34[r])));
		}
		{
			let t50 = splat64(0u64);
			t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t50[r], t34[r])));
		}
		x11 = t34;
		let t51: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let mut t52 = Z1;
		let t53: R<1> = R([vmvnq_u32(t51[0])]);
		if any(&t51) {
			let t54: R<1>;
			let t55 = bits(&t51);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let mut t57 = [0u32; 16];
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t56[16 + j] as u64) << 32 | t56[j] as u64);
					t57[j] = t59;
				}
				t54 = core::mem::transmute::<[u32; 16], R<1>>(t57);
			} else {
				t54 = i07739acc0aec3440(l, lid0, t51, x11);
			}
			t52 = R([vbslq_u32(t51[0], t54[0], t52[0])]);
		}
		{
			t52 = R([vbslq_u32(t53[0], t2[0], t52[0])]);
		}
		let t60 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), t52, x3, x4, shared);
		let t61 = iota(0u32);
		x12_0 = ld_u32((t60.as_ptr() as *const u8) as *const u8, t61, 8);
		x12_4 = ld_u32((t60.as_ptr() as *const u8).wrapping_add(4) as *const u8, t61, 8);
		let t62: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let t63: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t62[0])]);
		{
			let t64 = splat(x2);
			let t65: R<1> = R([vaddq_u32(t64[0], x7[0])]);
			let t66: R<1> = R([vaddq_u32(t65[0], x12_0[0])]);
			let t67: R<1>;
			let t68 = bits(&t63);
			if t68.count_ones() <= 2 {
				let t69 = core::mem::transmute::<R<1>, [u32; 16]>(t66);
				let t70 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let mut t71 = [0u32; 16];
				let mut t72 = t68;
				while t72 != 0 {
					let j = t72.trailing_zeros() as usize;
					t72 &= t72 - 1;
					let t73 = ic5de1b2bef998174(l, lid0, x1, t69[j], (t70[16 + j] as u64) << 32 | t70[j] as u64);
					t71[j] = t73;
				}
				t67 = core::mem::transmute::<[u32; 16], R<1>>(t71);
			} else {
				t67 = iea1ff49f07fdfdc2(l, lid0, t63, x1, t66, x11);
			}
		}
		x7 = R([vaddq_u32(x7[0], x12_4[0])]);
		x9 = x9.wrapping_add(x4);
	}
	if ((x6) == (0u32)) {
		x13 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
		x14 = ib74f182592f6f703(l, lid0, splat(u32::MAX), x13 as u64);
		x15 = 0u32;
		loop {
			if !(x15 < x13) { break; }
			let t74: i64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			let t75 = i421b93e78ad0d1d4(l, lid0, t74);
			let t76 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t75);
			let t77: u64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
			let t78 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t77);
			x14 = x14.wrapping_add(t76.wrapping_add(t78));
			let t79 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t80: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t81: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t80[0])]);
		{
			let t82 = splat(x2);
			let t83: R<1> = R([vaddq_u32(t82[0], x7[0])]);
			let t84: R<1>;
			let t85 = bits(&t81);
			let t86 = core::mem::transmute::<R<1>, [u32; 16]>(t83);
			let mut t87 = [0u32; 16];
			let mut t88 = t85;
			while t88 != 0 {
				let j = t88.trailing_zeros() as usize;
				t88 &= t88 - 1;
				let t89 = ic5de1b2bef998174(l, lid0, x1, t86[j], x13 as u64);
				t87[j] = t89;
			}
			t84 = core::mem::transmute::<[u32; 16], R<1>>(t87);
			x16 = t84;
			x17 = 0u32;
			loop {
				if !(x17 < x13) { break; }
				let t90: R<2>;
				let t91 = bits(&t81);
				let mut t92 = [0u32; 32];
				let mut t93 = t91;
				while t93 != 0 {
					let j = t93.trailing_zeros() as usize;
					t93 &= t93 - 1;
					let t94: i64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t95 = i421b93e78ad0d1d4(l, lid0, t94);
					let t96: u64 = t95;
					t92[j] = t96 as u32;
					t92[16 + j] = (t96 >> 32) as u32;
				}
				t90 = core::mem::transmute::<[u32; 32], R<2>>(t92);
				let t97: R<1>;
				let t98 = bits(&t81);
				let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
				let t100 = core::mem::transmute::<R<2>, [u32; 32]>(t90);
				let mut t101 = [0u32; 16];
				let mut t102 = t98;
				while t102 != 0 {
					let j = t102.trailing_zeros() as usize;
					t102 &= t102 - 1;
					let t103 = ic5de1b2bef998174(l, lid0, x1, t99[j], (t100[16 + j] as u64) << 32 | t100[j] as u64);
					t101[j] = t103;
				}
				t97 = core::mem::transmute::<[u32; 16], R<1>>(t101);
				let t104: R<1>;
				let t105 = bits(&t81);
				let t106 = core::mem::transmute::<R<1>, [u32; 16]>(t97);
				let mut t107 = [0u32; 16];
				let mut t108 = t105;
				while t108 != 0 {
					let j = t108.trailing_zeros() as usize;
					t108 &= t108 - 1;
					let t109: u64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					let t110 = ic5de1b2bef998174(l, lid0, x1, t106[j], t109);
					t107[j] = t110;
				}
				t104 = core::mem::transmute::<[u32; 16], R<1>>(t107);
				x16 = t104;
				let t111 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t112 = splat(x14);
		res = R([vaddq_u32(x7[0], t112[0])]);
		return res;
	}
	if ((x6) == (2u32)) {
		x18 = (x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32;
		x19 = t2;
		x20 = x3;
		loop {
			let t113 = iota(x20);
			let t114 = splat(x18);
			let t115: R<1> = R([vcltq_u32(t113[0], t114[0])]);
			if !all(&t115) { break; }
			let t116 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t113, 16);
			let t117 = ne64(t116, splat64((-1i64) as u64));
			let t118 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t113, 16);
			let t119 = lt64s(splat64(0i64 as u64), t118);
			let t120: R<1> = R([vandq_u32(t117[0], t119[0])]);
			let mut t121 = Z1;
			let t122: R<1> = R([vmvnq_u32(t120[0])]);
			{
				let t123 = splat(1u32);
				t121 = R([vbslq_u32(t120[0], t123[0], t121[0])]);
			}
			{
				t121 = R([vbslq_u32(t122[0], t2[0], t121[0])]);
			}
			x19 = R([vaddq_u32(x19[0], t121[0])]);
			x20 = x20.wrapping_add(x4);
		}
		let mut t124 = live;
		loop {
			let t125 = iota(x20);
			let t126 = splat(x18);
			let t127: R<1> = R([vcltq_u32(t125[0], t126[0])]);
			t124 = R([vandq_u32(t124[0], t127[0])]);
			if !any(&t124) { break; }
			let t128 = bits(&t124);
			if t128.count_ones() <= 2 {
				let mut t129 = t128;
				while t129 != 0 {
					let j = t129.trailing_zeros() as usize;
					t129 &= t129 - 1;
					let t130 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let mut x19_j: u32 = t130[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18) { break; }
						let mut t131: bool = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t131 {
							t131 = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t132: u32;
						if t131 {
							t132 = 1u32;
						} else {
							t132 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t132);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t133 = words1(x19);
					t133[j] = x19_j as u32;
					x19 = regs1(t133);
				}
				break;
			}
			let t134 = ix_on(t124, t125);
			let t135 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t134, 16);
			let t136 = ne64(t135, splat64((-1i64) as u64));
			let t137 = ix_on(t124, t125);
			let t138 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t137, 16);
			let t139 = lt64s(splat64(0i64 as u64), t138);
			let t140: R<1> = R([vandq_u32(t136[0], t139[0])]);
			let mut t141 = Z1;
			let t142: R<1> = R([vandq_u32(t124[0], t140[0])]);
			let t143: R<1> = R([vbicq_u32(t124[0], t140[0])]);
			{
				let t144 = splat(1u32);
				t141 = R([vbslq_u32(t142[0], t144[0], t141[0])]);
			}
			{
				t141 = R([vbslq_u32(t143[0], t2[0], t141[0])]);
			}
			let t145: R<1> = R([vaddq_u32(x19[0], t141[0])]);
			x19 = R([vbslq_u32(t124[0], t145[0], x19[0])]);
			let t146: R<1> = R([vandq_u32(t124[0], live[0])]);
			x20 = x20.wrapping_add(x4);
		}
		let t147 = i7c10261a91c95018(l, lid0, splat(u32::MAX), x19, x3, x4, shared);
		x19 = splat(t147);
		let t148: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t149: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t148[0])]);
		{
			let t150 = splat(x2);
			let t151: R<1> = R([vaddq_u32(t150[0], x7[0])]);
			let t152: R<1>;
			let t153 = bits(&t149);
			let t154 = core::mem::transmute::<R<1>, [u32; 16]>(t151);
			let t155 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
			let mut t156 = [0u32; 16];
			let mut t157 = t153;
			while t157 != 0 {
				let j = t157.trailing_zeros() as usize;
				t157 &= t157 - 1;
				let t158 = ic5de1b2bef998174(l, lid0, x1, t154[j], (t155[j] as usize).wrapping_mul(1) as u64);
				t156[j] = t158;
			}
			t152 = core::mem::transmute::<[u32; 16], R<1>>(t156);
		}
		let t159 = cat_w(lo(x19), Z1);
		let t160 = i07739acc0aec3440(l, lid0, splat(u32::MAX), t159);
		x7 = R([vaddq_u32(x7[0], t160[0])]);
		x21 = 0u32;
		loop {
			if !(x21 < x18) { break; }
			x22 = x3.wrapping_add(x21);
			let t161 = iota(x22);
			let t162 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t161, 16);
			let t163 = ne64(t162, splat64((-1i64) as u64));
			let t164 = splat(x18);
			let t165: R<1> = R([vcltq_u32(t161[0], t164[0])]);
			let t166: R<1> = R([vandq_u32(t165[0], t163[0])]);
			let t167 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t161, 16);
			let t168 = lt64s(splat64(0i64 as u64), t167);
			x23 = R([vandq_u32(t166[0], t168[0])]);
			let mut t169 = Z1;
			let t170: R<1> = R([vmvnq_u32(x23[0])]);
			if any(&x23) {
				let t171 = ix_on(x23, t161);
				let t172 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t171, 16);
				let t173: R<1>;
				let t174 = bits(&x23);
				if t174.count_ones() <= 2 {
					let t175 = core::mem::transmute::<R<2>, [u32; 32]>(t172);
					let mut t176 = [0u32; 16];
					let mut t177 = t174;
					while t177 != 0 {
						let j = t177.trailing_zeros() as usize;
						t177 &= t177 - 1;
						let t178 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t175[16 + j] as u64) << 32 | t175[j] as u64);
						t176[j] = t178;
					}
					t173 = core::mem::transmute::<[u32; 16], R<1>>(t176);
				} else {
					t173 = i07739acc0aec3440(l, lid0, x23, t172);
				}
				let t179 = ix_on(x23, t161);
				let t180 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t179, 16);
				let t181: R<1>;
				let t182 = bits(&x23);
				if t182.count_ones() <= 2 {
					let t183 = core::mem::transmute::<R<2>, [u32; 32]>(t180);
					let mut t184 = [0u32; 16];
					let mut t185 = t182;
					while t185 != 0 {
						let j = t185.trailing_zeros() as usize;
						t185 &= t185 - 1;
						let t186 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t183[16 + j] as u64) << 32 | t183[j] as u64);
						t184[j] = t186;
					}
					t181 = core::mem::transmute::<[u32; 16], R<1>>(t184);
				} else {
					t181 = i07739acc0aec3440(l, lid0, x23, t180);
				}
				let t187: R<1> = R([vaddq_u32(t173[0], t181[0])]);
				t169 = R([vbslq_u32(x23[0], t187[0], t169[0])]);
			}
			{
				t169 = R([vbslq_u32(t170[0], t2[0], t169[0])]);
			}
			let t188 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), t169, x3, x4, shared);
			let t189 = iota(0u32);
			x24_0 = ld_u32((t188.as_ptr() as *const u8) as *const u8, t189, 8);
			x24_4 = ld_u32((t188.as_ptr() as *const u8).wrapping_add(4) as *const u8, t189, 8);
			let t190: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), x23[0])]);
			if any(&t190) {
				let t191 = splat(x2);
				let t192: R<1> = R([vaddq_u32(t191[0], x7[0])]);
				let t193: R<1> = R([vaddq_u32(t192[0], x24_0[0])]);
				let t194 = ix_on(t190, t161);
				let t195 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t194, 16);
				let t196: R<1>;
				let t197 = bits(&t190);
				if t197.count_ones() <= 2 {
					let t198 = core::mem::transmute::<R<1>, [u32; 16]>(t193);
					let t199 = core::mem::transmute::<R<2>, [u32; 32]>(t195);
					let mut t200 = [0u32; 16];
					let mut t201 = t197;
					while t201 != 0 {
						let j = t201.trailing_zeros() as usize;
						t201 &= t201 - 1;
						let t202 = ic5de1b2bef998174(l, lid0, x1, t198[j], (t199[16 + j] as u64) << 32 | t199[j] as u64);
						t200[j] = t202;
					}
					t196 = core::mem::transmute::<[u32; 16], R<1>>(t200);
				} else {
					t196 = iea1ff49f07fdfdc2(l, lid0, t190, x1, t193, t195);
				}
				let t203 = ix_on(t190, t161);
				let t204 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t203, 16);
				let t205: R<1>;
				let t206 = bits(&t190);
				if t206.count_ones() <= 2 {
					let t207 = core::mem::transmute::<R<1>, [u32; 16]>(t196);
					let t208 = core::mem::transmute::<R<2>, [u32; 32]>(t204);
					let mut t209 = [0u32; 16];
					let mut t210 = t206;
					while t210 != 0 {
						let j = t210.trailing_zeros() as usize;
						t210 &= t210 - 1;
						let t211 = ic5de1b2bef998174(l, lid0, x1, t207[j], (t208[16 + j] as u64) << 32 | t208[j] as u64);
						t209[j] = t211;
					}
					t205 = core::mem::transmute::<[u32; 16], R<1>>(t209);
				} else {
					t205 = iea1ff49f07fdfdc2(l, lid0, t190, x1, t196, t204);
				}
			}
			x7 = R([vaddq_u32(x7[0], x24_4[0])]);
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	x25 = x6 == 1u32;
	let t212: *const u8;
	if x25 {
		t212 = x0.wrapping_add(2384usize);
	} else {
		t212 = x0.wrapping_add(51536usize);
	}
	x26 = t212;
	let t213: u32;
	if x25 {
		t213 = 4096u32;
	} else {
		t213 = 8192u32;
	}
	x27 = t213;
	x28 = t2;
	x29 = x3;
	loop {
		let t214 = iota(x29);
		let t215 = splat(x27);
		let t216: R<1> = R([vcltq_u32(t214[0], t215[0])]);
		if !all(&t216) { break; }
		let t217 = (x26 as *const u32).add(x29 as usize);
		let t218: R<1> = R([vld1q_u32(t217.add(0))]);
		let t219: R<1> = R([vcneq_u32(t218[0], t2[0])]);
		let mut t220 = Z1;
		let t221: R<1> = R([vmvnq_u32(t219[0])]);
		{
			let t222 = splat(1u32);
			t220 = R([vbslq_u32(t219[0], t222[0], t220[0])]);
		}
		{
			t220 = R([vbslq_u32(t221[0], t2[0], t220[0])]);
		}
		x28 = R([vaddq_u32(x28[0], t220[0])]);
		x29 = x29.wrapping_add(x4);
	}
	let mut t223 = live;
	loop {
		let t224 = iota(x29);
		let t225 = splat(x27);
		let t226: R<1> = R([vcltq_u32(t224[0], t225[0])]);
		t223 = R([vandq_u32(t223[0], t226[0])]);
		if !any(&t223) { break; }
		let t227 = bits(&t223);
		if t227.count_ones() <= 2 {
			let mut t228 = t227;
			while t228 != 0 {
				let j = t228.trailing_zeros() as usize;
				t228 &= t228 - 1;
				let t229 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
				let mut x28_j: u32 = t229[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27) { break; }
					let t230: u32;
					if (((x26.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t230 = 1u32;
					} else {
						t230 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t230);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t231 = words1(x28);
				t231[j] = x28_j as u32;
				x28 = regs1(t231);
			}
			break;
		}
		let mut t232: R<1>;
		if all(&t223) {
			let t233 = (x26 as *const u32).add(x29 as usize);
			t232 = R([vld1q_u32(t233.add(0))]);
		} else {
			let t234 = ix_on(t223, t224);
			let t235 = x26 as *const u32;
			let mut t236 = Z1;
			let t237 = words1(t234);
			t236 = ldj_u32(|j| t235.add(t237[j] as usize) as *const u8);
			t232 = t236;
		}
		let t238: R<1> = R([vcneq_u32(t232[0], t2[0])]);
		let mut t239 = Z1;
		let t240: R<1> = R([vandq_u32(t223[0], t238[0])]);
		let t241: R<1> = R([vbicq_u32(t223[0], t238[0])]);
		{
			let t242 = splat(1u32);
			t239 = R([vbslq_u32(t240[0], t242[0], t239[0])]);
		}
		{
			t239 = R([vbslq_u32(t241[0], t2[0], t239[0])]);
		}
		let t243: R<1> = R([vaddq_u32(x28[0], t239[0])]);
		x28 = R([vbslq_u32(t223[0], t243[0], x28[0])]);
		let t244: R<1> = R([vandq_u32(t223[0], live[0])]);
		x29 = x29.wrapping_add(x4);
	}
	let t245 = i7c10261a91c95018(l, lid0, splat(u32::MAX), x28, x3, x4, shared);
	x28 = splat(t245);
	let t246: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t247: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t246[0])]);
	{
		let t248 = splat(x2);
		let t249: R<1> = R([vaddq_u32(t248[0], x7[0])]);
		let t250: R<1>;
		let t251 = bits(&t247);
		let t252 = core::mem::transmute::<R<1>, [u32; 16]>(t249);
		let t253 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
		let mut t254 = [0u32; 16];
		let mut t255 = t251;
		while t255 != 0 {
			let j = t255.trailing_zeros() as usize;
			t255 &= t255 - 1;
			let t256 = ic5de1b2bef998174(l, lid0, x1, t252[j], (t253[j] as usize).wrapping_mul(1) as u64);
			t254[j] = t256;
		}
		t250 = core::mem::transmute::<[u32; 16], R<1>>(t254);
		x30 = t250;
		if x25 {
			let t257: R<2>;
			let t258 = bits(&t247);
			let mut t259 = [0u32; 32];
			let mut t260 = t258;
			while t260 != 0 {
				let j = t260.trailing_zeros() as usize;
				t260 &= t260 - 1;
				let t261 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
				let t262: u64 = t261;
				t259[j] = t262 as u32;
				t259[16 + j] = (t262 >> 32) as u32;
			}
			t257 = core::mem::transmute::<[u32; 32], R<2>>(t259);
			let t263: R<1>;
			let t264 = bits(&t247);
			let t265 = core::mem::transmute::<R<1>, [u32; 16]>(x30);
			let t266 = core::mem::transmute::<R<2>, [u32; 32]>(t257);
			let mut t267 = [0u32; 16];
			let mut t268 = t264;
			while t268 != 0 {
				let j = t268.trailing_zeros() as usize;
				t268 &= t268 - 1;
				let t269 = ic5de1b2bef998174(l, lid0, x1, t265[j], (t266[16 + j] as u64) << 32 | t266[j] as u64);
				t267[j] = t269;
			}
			t263 = core::mem::transmute::<[u32; 16], R<1>>(t267);
		}
	}
	let t270 = cat_w(lo(x28), Z1);
	let t271 = i07739acc0aec3440(l, lid0, splat(u32::MAX), t270);
	let t272: u32;
	if x25 {
		let t273 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
		t272 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t273);
	} else {
		t272 = 0u32;
	}
	let t274 = splat(t272);
	let t275: R<1> = R([vaddq_u32(t271[0], t274[0])]);
	x7 = R([vaddq_u32(x7[0], t275[0])]);
	res = i8e9ee63293ff2cc3(l, lid0, x26, x27, x1, x2, x7, x3, x4, shared);
	return res;
}

/// `i128_top`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i657546445d0f8f16(l: &Launch, lid0: u32, k: R<1>) -> [u8; 16] {
	let mut x0_0: u64 = 0;
	let mut x0_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x0_0 = !0u64;
	x0_8 = 9223372036854775807i64;
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x0_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x0_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `order_passes_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65854785e3a4ccd2(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ibf321438d8f67df0(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ibf321438d8f67df0(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `wv_ours`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i658c08ff96545426(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = iota(x3);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2 as *const u8, t4, 1);
	let t6 = splat64(x0 as usize as u64);
	let t7 = splat(x4);
	x6 = ib2368cf0b08a1b61(l, lid0, live, t6, t5, t7);
	let mut t8 = splat(if x5 == 6u32 { u32::MAX } else { 0 });
	if !(((x5) == (6u32))) {
		let t9 = ic4560c54a33318fc(l, lid0, live, x0, x6);
		let t10 = splat(x5);
		t8 = R([vcneq_u32(t9[0], t10[0])]);
	}
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	let mut t12: R<1> = t8;
	if any(&t11) {
		let t13: R<1>;
		let t14 = bits(&t11);
		if t14.count_ones() <= 2 {
			let mut t15 = [0u32; 16];
			let mut t16 = t14;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), 0u32);
				t15[j] = t17;
			}
			t13 = core::mem::transmute::<[u32; 16], R<1>>(t15);
		} else {
			let t18 = splat64(x2 as usize as u64);
			t13 = i5eb6b67aede8ef98(l, lid0, t11, t18, t1, t2);
		}
		let t19 = ix_on(t11, t13);
		let t20 = ld_u32(x2 as *const u8, t19, 1);
		let t21: R<1>;
		let t22 = bits(&t11);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(t20);
			let mut t24 = [0u32; 16];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i797dc91b32de96ef(l, lid0, splat(u32::MAX), x0, x1, t23[j]);
				t24[j] = if t26 { u32::MAX } else { 0 };
			}
			t21 = core::mem::transmute::<[u32; 16], R<1>>(t24);
		} else {
			t21 = i0a1c084d47459951(l, lid0, t11, x0, x1, t20);
		}
		let t27: R<1> = R([vmvnq_u32(t21[0])]);
		t12 = R([vbslq_u32(t11[0], t27[0], t12[0])]);
	}
	let t28: R<1> = R([vandq_u32(live[0], t12[0])]);
	{
		let t29 = splat(4294967295u32);
		res = R([vbslq_u32(t28[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], t28[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_derived`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65b13f04abb2b295(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(176usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x2 = 0u32;
	x3 = ia61882040312d92d(l, lid0, live, x0, a0);
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 < x3 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = i0bca76fc1f5b149a(l, lid0, t0, x0, a0, x2);
		let t3: R<1> = R([vandq_u32(t0[0], t2[0])]);
		let mut t4: R<1> = t2;
		if any(&t3) {
			let t5 = i7e6f9aeedd67cef9(l, lid0, t3, x0, a0, x2, 2u32);
			let t6 = eq64(t5, x1);
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		let t7: R<1> = R([vandq_u32(t0[0], t4[0])]);
		{
			let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t7[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t7[0])]);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t10 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `fx_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65c44fa4aefaaf28(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5fc9e3d704c246fd(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-3))]);
	let t3 = splat(a0);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(t1[0], t4[0])]);
	let mut t6 = Z1;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(7u32))]);
		t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
	}
	{
		t6 = R([vbslq_u32(t8[0], t0[0], t6[0])]);
	}
	res = t6;
	return res;
}

/// `merge_xpasses_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65d1e6e242159f66(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i04413c2151f27d1a(l, lid0, splat(u32::MAX), x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = idd89a2e4db34e5d8(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = idd89a2e4db34e5d8(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t7 = ibb398414e703c345(l, lid0, splat(u32::MAX), t2.as_ptr());
	let t8: u32 = (t5.as_ptr() as *const u32).read_unaligned().wrapping_add((t6.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t7);
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t8);
	let mut t9: bool = x9;
	if !t9 {
		t9 = x10;
	}
	res = t9;
	return res;
}

/// `by_cols`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65f01237e77b6446(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t3 = splat(t2);
		x4 = idf1aaa5d8dc05065(l, lid0, t0, x0, x1, t3);
		let t4: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t5 = splat(t4);
		x5 = idf1aaa5d8dc05065(l, lid0, t0, x0, x2, t5);
		let t6 = ne64(x4, x5);
		let t7: R<1> = R([vandq_u32(t0[0], t6[0])]);
		{
			let t8 = lt64s(x4, x5);
			res = R([vbslq_u32(t7[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t7[0])]);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t10 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t11: R<1> = R([vcltq_u32(x1[0], x2[0])]);
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i660dda3e40a87544(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> [[u8; 80]; 16] {
	let mut x3 = [[0u8; 80]; 16];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	x2 = idab979f5ca3f61f0(l, lid0, live, x0b, x0i, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i2a19a9552349ffe3(l, lid0, live, x0b, x0i);
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t7 = words1(t2);
		stj_u8(t5, t6, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t7[j] as usize * 80));
		let t8 = words1(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = words1(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t9[j] as usize * 80));
		let t10 = words1(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11: R<1>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t11 = i096028717b329210(l, lid0, t5, x2);
		}
		let t17 = words1(t2);
		stj_u32(t5, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t17[j] as usize * 80));
		let t18 = ix_on(t5, t2);
		let t19 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		let t20: R<1>;
		let t21 = bits(&t5);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(t19);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i6561659770e00fcd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(472)), t22[j]);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t20 = i85cf2430551f83ad(l, lid0, t5, x0b, x0i, t19);
		}
		let t26 = words1(t2);
		stj_u32(t5, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t26[j] as usize * 80));
		let t27 = ix_on(t5, t2);
		let t28 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t27, 80);
		let t29: R<1>;
		let t30 = bits(&t5);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t32 = [0u32; 16];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t31[16 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8);
				t32[j] = t34;
			}
			t29 = core::mem::transmute::<[u32; 16], R<1>>(t32);
		} else {
			t29 = ifffd04008e69d207(l, lid0, t5, x2);
		}
		let t35: R<1> = R([vaddq_u32(t28[0], t29[0])]);
		let t36 = words1(t2);
		stj_u32(t5, t35, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t36[j] as usize * 80));
		let t37 = x2 + splat64(344u64);
		let t38: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t39 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
		let t40 = words1(t2);
		stj_u32(t5, t39, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t40[j] as usize * 80));
		let t41 = x2 + splat64(348u64);
		let t42: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
		let t44 = words1(t2);
		stj_u32(t5, t43, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t44[j] as usize * 80));
		let t45 = x2 + splat64(344u64);
		let t46: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t47 = t45 + splat64(48u64);
		let t48: [usize; 16] = core::array::from_fn(|j| t46[j].wrapping_add(48u64 as u64 as usize));
		let t49 = words1(t2);
		stj_u64(t5, t47, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t49[j] as usize * 80));
		let t50 = splat64(0u64);
		let t51 = words1(t2);
		stj_u64(t5, t50, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t51[j] as usize * 80));
		let t52 = Z1;
		let t53 = words1(t2);
		stj_u32(t5, t52, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t53[j] as usize * 80));
		let t54 = core::mem::transmute::<R<1>, [u32; 16]>(t5);
		for j in 0..16 { if t54[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t55 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t56 = words1(t2);
		stj_u8(live, t55, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t56[j] as usize * 80));
		let t57 = x2 + splat64(336u64);
		let t58: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
		let t60 = x2 + t59;
		let t61 = words1(t2);
		stj_u64(live, t60, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t61[j] as usize * 80));
		let t62 = x2 + splat64(344u64);
		let t63: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t64 = ldj_u64(|j| (t63[j] as *const u8) as *const u8);
		let t65 = x2 + t64;
		let t66 = words1(t2);
		stj_u64(live, t65, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t66[j] as usize * 80));
		let t67 = x2 + splat64(352u64);
		let t68: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
		let t70 = x2 + t69;
		let t71 = words1(t2);
		stj_u64(live, t70, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t71[j] as usize * 80));
		let t72 = ix_on(live, t2);
		let t73 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t72, 80);
		let t74: R<1>;
		let t75 = bits(&live);
		if t75.count_ones() <= 2 {
			let t76 = core::mem::transmute::<R<2>, [u32; 32]>(t73);
			let mut t77 = [0u32; 16];
			let mut t78 = t75;
			while t78 != 0 {
				let j = t78.trailing_zeros() as usize;
				t78 &= t78 - 1;
				let t79 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t76[16 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8);
				t77[j] = t79;
			}
			t74 = core::mem::transmute::<[u32; 16], R<1>>(t77);
		} else {
			t74 = i802454d4e888592b(l, lid0, live, t73);
		}
		let t80 = words1(t2);
		stj_u32(live, t74, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t80[j] as usize * 80));
		let t81 = x2 + splat64(444u64);
		let t82: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t83 = ldj_u32(|j| (t82[j] as *const u8) as *const u8);
		let t84 = words1(t2);
		stj_u32(live, t83, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t84[j] as usize * 80));
		let t85 = ix_on(live, t2);
		let t86 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t85, 80);
		let t87 = Z1;
		let t88: R<1> = R([vcneq_u32(t86[0], t87[0])]);
		let t89 = x2 + splat64(392u64);
		let t90: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t91 = ldj_u64(|j| (t90[j] as *const u8) as *const u8);
		let t92 = ne64(t91, splat64(0u64));
		let t93: R<1> = R([vandq_u32(t88[0], t92[0])]);
		let mut t94 = Z2;
		let t95: R<1> = R([vandq_u32(live[0], t93[0])]);
		let t96: R<1> = R([vbicq_u32(live[0], t93[0])]);
		{
			let t97 = x2 + splat64(392u64);
			let t98: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
			let t100 = x2 + t99;
			t94 = R(core::array::from_fn(|r| vbslq_u32(t95[0], t100[r], t94[r])));
		}
		{
			let t101 = splat64(0u64);
			t94 = R(core::array::from_fn(|r| vbslq_u32(t96[0], t101[r], t94[r])));
		}
		let t102 = words1(t2);
		stj_u64(live, t94, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t102[j] as usize * 80));
		let t103: R<1>;
		let t104 = bits(&live);
		if t104.count_ones() <= 2 {
			let t105 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t106 = [0u32; 16];
			let mut t107 = t104;
			while t107 != 0 {
				let j = t107.trailing_zeros() as usize;
				t107 &= t107 - 1;
				let t108 = i5d1a84841b8001f0(l, lid0, splat(u32::MAX), ((t105[16 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8);
				t106[j] = t108;
			}
			t103 = core::mem::transmute::<[u32; 16], R<1>>(t106);
		} else {
			t103 = i4bc8ee0a7dc30743(l, lid0, live, x2);
		}
		let t109 = words1(t2);
		stj_u32(live, t103, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t109[j] as usize * 80));
		let t110 = ix_on(live, t2);
		let t111 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t110, 80);
		let t112 = t111 + splat64(4u64);
		let t113 = lda_u32(t112, live);
		let t114 = splat(64u32);
		let t115: R<1> = R([vandq_u32(t113[0], t114[0])]);
		let t116: R<1> = R([vcneq_u32(t115[0], t87[0])]);
		let mut t117 = Z1;
		let t118: R<1> = R([vandq_u32(live[0], t116[0])]);
		let t119: R<1> = R([vbicq_u32(live[0], t116[0])]);
		if any(&t118) {
			let t120 = ix_on(t118, t2);
			let t121 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t120, 80);
			let t122 = t121 + splat64(208u64);
			let t123 = lda_u32(t122, t118);
			t117 = R([vbslq_u32(t118[0], t123[0], t117[0])]);
		}
		{
			let t124 = splat(4294967295u32);
			t117 = R([vbslq_u32(t119[0], t124[0], t117[0])]);
		}
		let t125 = words1(t2);
		stj_u32(live, t117, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t125[j] as usize * 80));
		let t126 = x2 + splat64(432u64);
		let t127: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t128 = ldj_u32(|j| (t127[j] as *const u8) as *const u8);
		let t129 = words1(t2);
		stj_u32(live, t128, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t129[j] as usize * 80));
		let t130 = x2 + splat64(436u64);
		let t131: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t132 = ldj_u32(|j| (t131[j] as *const u8) as *const u8);
		let t133 = words1(t2);
		stj_u32(live, t132, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t133[j] as usize * 80));
		let t134 = x2 + splat64(432u64);
		let t135: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t136 = t134 + splat64(48u64);
		let t137: [usize; 16] = core::array::from_fn(|j| t135[j].wrapping_add(48u64 as u64 as usize));
		let t138 = words1(t2);
		stj_u64(live, t136, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t138[j] as usize * 80));
		let t139 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t139[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_sg_shuffle_xor_u64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i662b0223043f9759(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0: R<1> = R([x0[0]]);
	x2 = ic75f83983a7ac625(l, lid0, t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	x3 = ic75f83983a7ac625(l, lid0, t2, x1);
	let t3: R<1> = R([x3[0]]);
	let t4 = shl64(cat_w(t3, Z1), 32u64 as u32);
	let t5: R<1> = R([x2[0]]);
	res = t4 | cat_w(t5, Z1);
	return res;
}

/// `wv_claimant`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i663808a723efaf04(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: u32, x10: u32) -> R<1> {
	let [mut x11, mut x12] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x6, x8, 3u32);
	let mut t1 = splat(if (x6.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned().wrapping_shr(28u32 as u32) != 6u32 { u32::MAX } else { 0 });
	if !(((((x6.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()).wrapping_shr((28u32) as u32)) != (6u32))) {
		let t2 = id333a434b2aa0040(l, lid0, live, x1, x4, x6, x8, x9);
		let t3 = splat(4294967295u32);
		t1 = R([vceqq_u32(t2[0], t3[0])]);
	}
	let t4: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t5 = splat(4294967295u32);
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6: R<1>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, x8, 0u32);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = ida1ddee9d697f8f3(l, lid0, live, x6, x8, 0u32);
			t6 = splat(t11);
		}
		let t12 = ix_on(live, t6);
		let t13 = ld_u32(x6 as *const u8, t12, 1);
		let t14: R<1>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
			let mut t17 = [0u32; 16];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = iefafc038501827ae(l, lid0, splat(u32::MAX), x1, t16[j], x9);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
		} else {
			let t20 = splat64(x1 as usize as u64);
			let t21 = splat(x9);
			t14 = ib2368cf0b08a1b61(l, lid0, live, t20, t13, t21);
		}
		x11 = t14;
		let t22: R<1>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let mut t24 = [0u32; 16];
			let mut t25 = t23;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i555a9be04285c0b4(l, lid0, splat(u32::MAX), x1, x4, x6, x8, x9, x10);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t22 = core::mem::transmute::<[u32; 16], R<1>>(t24);
		} else {
			t22 = i555a9be04285c0b4(l, lid0, live, x1, x4, x6, x8, x9, x10);
		}
		let t27 = splat(x8);
		x12 = if61663bf41c816c9(l, lid0, live, x0, x1, x2, x3, x4, x5, x6, x7, t27, x11, t22, x9, x10);
		let t28 = splat(4294967295u32);
		let t29: R<1> = R([vcneq_u32(x12[0], t28[0])]);
		let t30 = splat(4u32);
		let t31: R<1> = R([vmulq_u32(t30[0], x12[0])]);
		let t32 = Z1;
		let t33: R<1> = R([vaddq_u32(t31[0], t32[0])]);
		let t34: R<1> = R([vmulq_u32(t30[0], t33[0])]);
		let t35 = splat(384u32);
		let t36: R<1> = R([vaddq_u32(t35[0], t34[0])]);
		let t37 = ix_on(live, t36);
		let t38 = ld_u32(x7 as *const u8, t37, 1);
		let t39 = splat(x8.wrapping_add(1u32));
		let t40: R<1> = R([vceqq_u32(t38[0], t39[0])]);
		let t41: R<1> = R([vandq_u32(t29[0], t40[0])]);
		let mut t42 = Z1;
		let t43: R<1> = R([vandq_u32(live[0], t41[0])]);
		let t44: R<1> = R([vbicq_u32(live[0], t41[0])]);
		{
			t42 = R([vbslq_u32(t43[0], x12[0], t42[0])]);
		}
		{
			t42 = R([vbslq_u32(t44[0], t28[0], t42[0])]);
		}
		res = R([vbslq_u32(live[0], t42[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_passes_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i666092ff9af49289(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i04413c2151f27d1a(l, lid0, splat(u32::MAX), x0, x1, x2, 0i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, x6_204);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_204);
	return res;
}

/// `wave_head_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66703fb1aa557e6c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wave_retract_write_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66a8158e98fc1b1f(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i5e4957f743529e37(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i5e4957f743529e37(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `chains_finish_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66d1ef6bc7c61d74(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `replace_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i670d2e83003fb452(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32, x5: u32, shared: *const u8, shared_x7: *const u8) {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x10, mut x15, mut x18, mut x22, mut x19_0, mut x23_0, mut x19_4, mut x23_4] = [Z1; 8];
	let mut live = splat(u32::MAX);
	x8 = a0 as u32;
	let t0: u32;
	if ((a1) != (0u32)) {
		t0 = 0u32;
	} else {
		t0 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x2);
	}
	x9 = t0;
	let t1 = Z1;
	x10 = t1;
	let mut t2: bool = a2 != 0u32;
	if !t2 {
		t2 = a1 != 0u32;
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = x8 != 4294967295u32;
	}
	let t4: u32;
	if t3 {
		t4 = ia61882040312d92d(l, lid0, splat(u32::MAX), x0, x8);
	} else {
		t4 = 0u32;
	}
	x11 = t4;
	x12 = x4;
	loop {
		let t5 = iota(x12);
		let t6 = splat(x11);
		let t7: R<1> = R([vcltq_u32(t5[0], t6[0])]);
		if !all(&t7) { break; }
		let t8 = ide9c24d103965271(l, lid0, splat(u32::MAX), x0, x8, x12, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
		x10 = R([vaddq_u32(x10[0], t8[0])]);
		x12 = x12.wrapping_add(x5);
	}
	let mut t9 = live;
	loop {
		let t10 = iota(x12);
		let t11 = splat(x11);
		let t12: R<1> = R([vcltq_u32(t10[0], t11[0])]);
		t9 = R([vandq_u32(t9[0], t12[0])]);
		if !any(&t9) { break; }
		let t13 = ide9c24d103965271(l, lid0, t9, x0, x8, x12, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
		let t14: R<1> = R([vaddq_u32(x10[0], t13[0])]);
		x10 = R([vbslq_u32(t9[0], t14[0], x10[0])]);
		let t15: R<1> = R([vandq_u32(t9[0], live[0])]);
		x12 = x12.wrapping_add(x5);
	}
	x13 = x4;
	loop {
		let t16 = iota(x13);
		let t17 = splat(x9);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = i85c998d50ff33861(l, lid0, splat(u32::MAX), x0, x8, x2, x13, a3, a4, 0u64 as u64 as usize as *const u8, t1);
		x10 = R([vaddq_u32(x10[0], t19[0])]);
		x13 = x13.wrapping_add(x5);
	}
	let mut t20 = live;
	loop {
		let t21 = iota(x13);
		let t22 = splat(x9);
		let t23: R<1> = R([vcltq_u32(t21[0], t22[0])]);
		t20 = R([vandq_u32(t20[0], t23[0])]);
		if !any(&t20) { break; }
		let t24 = i85c998d50ff33861(l, lid0, t20, x0, x8, x2, x13, a3, a4, 0u64 as u64 as usize as *const u8, t1);
		let t25: R<1> = R([vaddq_u32(x10[0], t24[0])]);
		x10 = R([vbslq_u32(t20[0], t25[0], x10[0])]);
		let t26: R<1> = R([vandq_u32(t20[0], live[0])]);
		x13 = x13.wrapping_add(x5);
	}
	let t27 = i7c10261a91c95018(l, lid0, splat(u32::MAX), x10, x4, x5, shared);
	x10 = splat(t27);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t28 = iota(x4);
		let t29: R<1> = R([vceqq_u32(t28[0], t1[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		{
			let t31 = splat64(x3 as usize as u64);
			let t32 = i315b9df1566aeb43(l, lid0, t30, t31, x10);
			let t33 = bits(&t30);
			if t33 != 0 {
			    let j = 31 - t33.leading_zeros() as usize;
			    (shared_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t32)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (shared_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x15 = t1;
	x16 = 0u32;
	loop {
		if !(x16 < x11) { break; }
		x17 = x4.wrapping_add(x16);
		let t34 = iota(x17);
		let t35 = splat(x11);
		let t36: R<1> = R([vcltq_u32(t34[0], t35[0])]);
		let mut t37 = Z1;
		let t38: R<1> = R([vmvnq_u32(t36[0])]);
		if any(&t36) {
			let t39 = ide9c24d103965271(l, lid0, t36, x0, x8, x17, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
			t37 = R([vbslq_u32(t36[0], t39[0], t37[0])]);
		}
		{
			t37 = R([vbslq_u32(t38[0], t1[0], t37[0])]);
		}
		x18 = t37;
		let t40 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), x18, x4, x5, shared);
		let t41 = iota(0u32);
		x19_0 = ld_u32((t40.as_ptr() as *const u8) as *const u8, t41, 8);
		x19_4 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(4) as *const u8, t41, 8);
		let t42: R<1> = R([vcneq_u32(x18[0], t1[0])]);
		let t43 = splat(if x14 != 4294967295u32 { u32::MAX } else { 0 });
		let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
		if any(&t44) {
			let t45 = splat(x14);
			let t46: R<1> = R([vaddq_u32(t45[0], x15[0])]);
			let t47: R<1> = R([vaddq_u32(t46[0], x19_0[0])]);
			let t48 = ide9c24d103965271(l, lid0, t44, x0, x8, x17, x2, a3, a1, x3, t47);
		}
		x15 = R([vaddq_u32(x15[0], x19_4[0])]);
		x16 = x16.wrapping_add(x5);
	}
	x20 = 0u32;
	loop {
		if !(x20 < x9) { break; }
		x21 = x4.wrapping_add(x20);
		let t49 = iota(x21);
		let t50 = splat(x9);
		let t51: R<1> = R([vcltq_u32(t49[0], t50[0])]);
		let mut t52 = Z1;
		let t53: R<1> = R([vmvnq_u32(t51[0])]);
		if any(&t51) {
			let t54 = i85c998d50ff33861(l, lid0, t51, x0, x8, x2, x21, a3, a4, 0u64 as u64 as usize as *const u8, t1);
			t52 = R([vbslq_u32(t51[0], t54[0], t52[0])]);
		}
		{
			t52 = R([vbslq_u32(t53[0], t1[0], t52[0])]);
		}
		x22 = t52;
		let t55 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), x22, x4, x5, shared);
		let t56 = iota(0u32);
		x23_0 = ld_u32((t55.as_ptr() as *const u8) as *const u8, t56, 8);
		x23_4 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(4) as *const u8, t56, 8);
		let t57: R<1> = R([vcneq_u32(x22[0], t1[0])]);
		let t58 = splat(if x14 != 4294967295u32 { u32::MAX } else { 0 });
		let t59: R<1> = R([vandq_u32(t57[0], t58[0])]);
		if any(&t59) {
			let t60 = splat(x14);
			let t61: R<1> = R([vaddq_u32(t60[0], x15[0])]);
			let t62: R<1> = R([vaddq_u32(t61[0], x23_0[0])]);
			let t63 = i85c998d50ff33861(l, lid0, t59, x0, x8, x2, x21, a3, a4, x3, t62);
		}
		x15 = R([vaddq_u32(x15[0], x23_4[0])]);
		x20 = x20.wrapping_add(x5);
	}
}

/// `docs_of_docs_of_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6718b70da285287d(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x47: [R<1>; 3] = [Z1; 3];
	let mut x48: [R<1>; 3] = [Z1; 3];
	let mut x49: [R<1>; 3] = [Z1; 3];
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x53: u32 = 0;
	let mut x37_0: u64 = 0;
	let mut x37_8: u32 = 0;
	let mut x37_12: u32 = 0;
	let mut x37_16: u32 = 0;
	let mut x37_20: u32 = 0;
	let [mut x41, mut x50, mut x51, mut x54, mut x52_0, mut x52_4] = [Z1; 6];
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37_0 = (arg2 as *const u64).read_unaligned();
	x37_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x37_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x37_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x37_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x38 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = x37_0 as u32;
	let t16 = Z1;
	x41 = t16;
	x42 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x38);
	x43 = 4294967295u32;
	x44 = 0u32;
	x45 = 0u32;
	loop {
		if !(x45 < x42) { break; }
		x46 = x30.wrapping_add(x45);
		let t17 = iota(x46);
		let t18 = splat(x42);
		let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
		let mut t20: R<1> = t19;
		if any(&t19) {
			let t21: R<1>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let mut t23 = [0u32; 16];
				let mut t24 = t22;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x38, x46.wrapping_add(j as u32));
					t23[j] = t25 as u32;
				}
				t21 = core::mem::transmute::<[u32; 16], R<1>>(t23);
			} else {
				let t26 = splat64(x38 as usize as u64);
				t21 = i1c16358baa90b734(l, lid0, t19, t26, t17);
			}
			let t27 = splat(0i32 as u32);
			let t28: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t21[0]), vreinterpretq_s32_u32(t27[0]))]);
			t20 = R([vbslq_u32(t19[0], t28[0], t20[0])]);
		}
		x50 = t20;
		x51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		if any(&x50) {
			let t29 = t0.as_ptr();
			let t30 = i33f4c0debf566982(l, lid0, x50, t29, x40, x38, t17, x37_12, &mut x47);
			x51 = R([vbslq_u32(x50[0], t30[0], x51[0])]);
			let t31 = t0.as_ptr();
			let t32 = i33f4c0debf566982(l, lid0, x50, t31, x40, x38, t17, x37_16, &mut x48);
			let t33: R<1> = R([vandq_u32(t32[0], x51[0])]);
			x51 = R([vbslq_u32(x50[0], t33[0], x51[0])]);
			let t34 = t0.as_ptr();
			let t35 = i33f4c0debf566982(l, lid0, x50, t34, x40, x38, t17, x37_20, &mut x49);
			let t36: R<1> = R([vandq_u32(t35[0], x51[0])]);
			x51 = R([vbslq_u32(x50[0], t36[0], x51[0])]);
		}
		let mut t37 = Z1;
		let t38: R<1> = R([vmvnq_u32(x51[0])]);
		{
			let t39 = splat(1u32);
			t37 = R([vbslq_u32(x51[0], t39[0], t37[0])]);
		}
		{
			t37 = R([vbslq_u32(t38[0], t16[0], t37[0])]);
		}
		let t40 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), t37, x30, x31, shared);
		let t41 = iota(0u32);
		x52_0 = ld_u32((t40.as_ptr() as *const u8) as *const u8, t41, 8);
		x52_4 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(4) as *const u8, t41, 8);
		let t42: R<1> = R([vmvnq_u32(x51[0])]);
		let t43: R<1> = R([vandq_u32(x50[0], t42[0])]);
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(t43[0])]);
		{
			t44 = R([vbslq_u32(t43[0], t17[0], t44[0])]);
		}
		{
			let t46 = splat(4294967295u32);
			t44 = R([vbslq_u32(t45[0], t46[0], t44[0])]);
		}
		x53 = i546f9f6ad91caeb2(l, lid0, splat(u32::MAX), t44, x30, x31, shared);
		let t47: u32;
		if ((x53) < (x43)) {
			t47 = x53;
		} else {
			t47 = x43;
		}
		x43 = t47;
		let mut t48 = Z1;
		let t49: R<1> = R([vmvnq_u32(x51[0])]);
		{
			let t50: R<1> = R([vshlq_u32(x49[2][0], vdupq_n_s32(-3))]);
			t48 = R([vbslq_u32(x51[0], t50[0], t48[0])]);
		}
		{
			t48 = R([vbslq_u32(t49[0], t16[0], t48[0])]);
		}
		let t51 = i7c10261a91c95018(l, lid0, splat(u32::MAX), t48, x30, x31, shared);
		x44 = x44.wrapping_add(t51);
		{
			x54 = R([vaddq_u32(x41[0], x52_0[0])]);
			let t52: R<2>;
			let t53 = bits(&x51);
			if t53.count_ones() <= 2 {
				let mut t54 = [0u32; 32];
				let mut t55 = t53;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x38, x46.wrapping_add(j as u32), x37_8);
					let t57: u64 = t56 as u64;
					t54[j] = t57 as u32;
					t54[16 + j] = (t57 >> 32) as u32;
				}
				t52 = core::mem::transmute::<[u32; 32], R<2>>(t54);
			} else {
				let t58 = splat64(x38 as usize as u64);
				let t59 = splat(x37_8);
				t52 = ida10d64194e4ab8c(l, lid0, x51, t58, t17, t59);
			}
			let t60 = splat(8u32);
			let t61: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t62: R<1> = R([vaddq_u32(t61[0], t16[0])]);
			let t63: R<1> = R([vmulq_u32(t60[0], t62[0])]);
			let t64 = splat(352u32);
			let t65: R<1> = R([vaddq_u32(t64[0], t63[0])]);
			let t66 = words1(t65);
			stj_u64(x51, t52, |j| (x39 as *mut u8).add(t66[j] as usize * 1));
			let t67: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t68 = splat(1u32);
			let t69: R<1> = R([vaddq_u32(t67[0], t68[0])]);
			let t70: R<1> = R([vmulq_u32(t60[0], t69[0])]);
			let t71: R<1> = R([vaddq_u32(t64[0], t70[0])]);
			let t72: R<1> = R([x47[0][0]]);
			let t73 = cat_w(t72, Z1);
			let t74 = words1(t71);
			stj_u64(x51, t73, |j| (x39 as *mut u8).add(t74[j] as usize * 1));
			let t75: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t76 = splat(2u32);
			let t77: R<1> = R([vaddq_u32(t75[0], t76[0])]);
			let t78: R<1> = R([vmulq_u32(t60[0], t77[0])]);
			let t79: R<1> = R([vaddq_u32(t64[0], t78[0])]);
			let t80: R<1> = R([x48[0][0]]);
			let t81 = cat_w(t80, Z1);
			let t82 = words1(t79);
			stj_u64(x51, t81, |j| (x39 as *mut u8).add(t82[j] as usize * 1));
			let t83: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t84 = splat(3u32);
			let t85: R<1> = R([vaddq_u32(t83[0], t84[0])]);
			let t86: R<1> = R([vmulq_u32(t60[0], t85[0])]);
			let t87: R<1> = R([vaddq_u32(t64[0], t86[0])]);
			let t88: R<1> = R([x49[0][0]]);
			let t89 = cat_w(t88, Z1);
			let t90 = words1(t87);
			stj_u64(x51, t89, |j| (x39 as *mut u8).add(t90[j] as usize * 1));
			let t91: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t92 = splat(4u32);
			let t93: R<1> = R([vaddq_u32(t91[0], t92[0])]);
			let t94: R<1> = R([vmulq_u32(t60[0], t93[0])]);
			let t95: R<1> = R([vaddq_u32(t64[0], t94[0])]);
			let t96: R<1> = R([x47[1][0]]);
			let t97 = cat_w(t96, Z1);
			let t98 = words1(t95);
			stj_u64(x51, t97, |j| (x39 as *mut u8).add(t98[j] as usize * 1));
			let t99: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t100 = splat(5u32);
			let t101: R<1> = R([vaddq_u32(t99[0], t100[0])]);
			let t102: R<1> = R([vmulq_u32(t60[0], t101[0])]);
			let t103: R<1> = R([vaddq_u32(t64[0], t102[0])]);
			let t104: R<1> = R([x47[2][0]]);
			let t105 = cat_w(t104, Z1);
			let t106 = words1(t103);
			stj_u64(x51, t105, |j| (x39 as *mut u8).add(t106[j] as usize * 1));
			let t107: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t108 = splat(6u32);
			let t109: R<1> = R([vaddq_u32(t107[0], t108[0])]);
			let t110: R<1> = R([vmulq_u32(t60[0], t109[0])]);
			let t111: R<1> = R([vaddq_u32(t64[0], t110[0])]);
			let t112: R<1> = R([x48[1][0]]);
			let t113 = cat_w(t112, Z1);
			let t114 = words1(t111);
			stj_u64(x51, t113, |j| (x39 as *mut u8).add(t114[j] as usize * 1));
			let t115: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t116 = splat(7u32);
			let t117: R<1> = R([vaddq_u32(t115[0], t116[0])]);
			let t118: R<1> = R([vmulq_u32(t60[0], t117[0])]);
			let t119: R<1> = R([vaddq_u32(t64[0], t118[0])]);
			let t120: R<1> = R([x48[2][0]]);
			let t121 = cat_w(t120, Z1);
			let t122 = words1(t119);
			stj_u64(x51, t121, |j| (x39 as *mut u8).add(t122[j] as usize * 1));
		}
		x41 = R([vaddq_u32(x41[0], x52_4[0])]);
		x45 = x45.wrapping_add(x31);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
		return;
	} else {
		let t123 = iota(x30);
		let t124: R<1> = R([vcneq_u32(t123[0], t16[0])]);
		let t125: R<1> = R([vandq_u32(live[0], t124[0])]);
		{
			live = R([vbicq_u32(live[0], t125[0])]);
		}
		if any(&live) {
			let t126: R<2>;
			if ((x43) != (4294967295u32)) {
				let t127: R<2>;
				let t128 = bits(&live);
				let mut t129 = [0u32; 32];
				let mut t130 = t128;
				while t130 != 0 {
					let j = t130.trailing_zeros() as usize;
					t130 &= t130 - 1;
					let t131 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x38, x43, x37_8);
					let t132: u64 = t131 as u64;
					t129[j] = t132 as u32;
					t129[16 + j] = (t132 >> 32) as u32;
				}
				t127 = core::mem::transmute::<[u32; 32], R<2>>(t129);
				t126 = t127;
			} else {
				t126 = splat64((9223372036854775808u64 as i64) as u64);
			}
			let t133 = core::mem::transmute::<R<2>, [u32; 32]>(t126);
			let t134 = bits(&live);
			if t134 != 0 { let j = 31 - t134.leading_zeros() as usize; (x39.wrapping_add(336usize) as *mut i64).write_unaligned(((t133[16 + j] as u64) << 32 | t133[j] as u64) as i64); }
			let t135 = bits(&live);
			let t136 = core::mem::transmute::<R<1>, [u32; 16]>(x41);
			let mut t137 = t135;
			while t137 != 0 {
				let j = t137.trailing_zeros() as usize;
				t137 &= t137 - 1;
				ie0bf86c1849e04e2(l, lid0, x39, t136[j]);
			}
			(x39.wrapping_add(344usize) as *mut u64).write_unaligned(x44 as u64);
			let t138 = splat(64u32);
			let t139: R<1> = R([vmulq_u32(t138[0], x41[0])]);
			let t140 = splat(32u32);
			let t141: R<1> = R([vaddq_u32(t140[0], t139[0])]);
			let t142 = bits(&live);
			if t142 != 0 {
			    let j = 31 - t142.leading_zeros() as usize;
			    (arg5.wrapping_add(94u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t141)[j]);
			}
		}
	}
}

