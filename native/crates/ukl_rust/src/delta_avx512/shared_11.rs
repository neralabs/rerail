//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35065b9d82c59373(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t12 + cat_w(t18, Z1);
		let t20 = lda_u32(t19, t8);
		let t21 = i3c2fd6a4e63a2fcc(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `wave_source_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3519a57ac2d796ab(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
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
	let mut x23: *const u8 = core::ptr::null();
	let mut x24: *const u8 = core::ptr::null();
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i6c8e98bfafafbb28(l, lid0, live, x12);
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = ibdb7485fa58ac7c8(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = ida1ddee9d697f8f3(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (1u32)) {
					break 't12;
				}
				let t14 = i72c8acca3779576b(l, lid0, live, x11, x12, x19, x18);
				if t14 {
					x15 = x15.wrapping_add(x20 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x20 & 268435455u32);
					let t15 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			let t16 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t17: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t17 = 0u32;
		} else {
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t17 = i6c8e98bfafafbb28(l, lid0, live, t18);
		}
		x21 = t17;
		let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x22 = i6c8e98bfafafbb28(l, lid0, live, t19);
		let t20: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x21.wrapping_add(x14))) as u64;
		let t21 = i13d2d51d43a9d28e(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = i13d2d51d43a9d28e(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		x23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't24: loop {
			if !(x28 < x13) { break; }
			't25: {
				let t26 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t26 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (1u32)) {
					break 't25;
				}
				let t27 = i72c8acca3779576b(l, lid0, live, x11, x12, x28, x18);
				if t27 {
					let t28 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t28 as u64) as usize) as *mut u32).write_unaligned(268435456u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t29 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(268435456u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t30 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t31: bool = 1u32 == 1u32;
		if !t31 {
			t31 = 1u32 == 2u32;
		}
		let mut t32: bool = t31;
		if !t32 {
			t32 = 1u32 == 3u32;
		}
		if t32 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
}

/// `ch_view_node_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i353605ab1b6da8e1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat(3u32);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		let t6 = splat(3u32);
		let t7: R<1> = R([vceqq_u32(x0[0], t6[0])]);
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(t4[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(t4[0], t7[0])]);
		{
			t8 = R([vbslq_u32(t9[0], t0[0], t8[0])]);
		}
		{
			let t11 = splat(6u32);
			let t12: R<1> = R([vceqq_u32(x0[0], t11[0])]);
			let mut t13 = Z1;
			let t14: R<1> = R([vandq_u32(t10[0], t12[0])]);
			let t15: R<1> = R([vbicq_u32(t10[0], t12[0])]);
			{
				let t16 = splat(4294967295u32);
				t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
			}
			{
				let t17 = splat(1u32);
				t13 = R([vbslq_u32(t15[0], t17[0], t13[0])]);
			}
			t8 = R([vbslq_u32(t10[0], t13[0], t8[0])]);
		}
		t2 = R([vbslq_u32(t4[0], t8[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `wv_map_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3537ed7bc29a6d45(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: *const u8, x3: R<1>, x4: R<1>, x5b: *const u8, x5i: u32, x6: R<1>) -> R<1> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1: R<1> = R([vandq_u32(x4[0], t0[0])]);
	let t2 = splat(1u32);
	x7 = R([vsubq_u32(t1[0], t2[0])]);
	let t3 = splat(2147483648u32);
	let t4: R<1> = R([vandq_u32(x4[0], t3[0])]);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat(8u32);
		let t9: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t10: R<1> = R([vaddq_u32(t9[0], t5[0])]);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], t10[0])]);
		let t13 = splat(480u32);
		let t14: R<1> = R([vaddq_u32(t13[0], t12[0])]);
		let t15 = ix_on(t7, t14);
		x8 = ld_u32(a0 as *const u8, t15, 1);
		let t16: R<1>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t16 = i5fc9e3d704c246fd(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t16;
		let t23: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t24: R<1> = R([vaddq_u32(t23[0], t2[0])]);
		let t25: R<1> = R([vmulq_u32(t11[0], t24[0])]);
		let t26: R<1> = R([vaddq_u32(t13[0], t25[0])]);
		let t27 = ix_on(t7, t26);
		x10 = ld_u32(a0 as *const u8, t27, 1);
		x11 = 0u32;
		let mut t28 = t7;
		loop {
			let t29 = splat(x11);
			let t30: R<1> = R([vcltq_u32(t29[0], x6[0])]);
			t28 = R([vandq_u32(t28[0], t30[0])]);
			if !any(&t28) { break; }
			let t31 = splat(x11);
			let t32 = ic6e3d9144be532e0(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = iota(x5i);
			let t34 = ix_on(t28, t33);
			let t35 = ld_u64(x5b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *const u8, t34, 128);
			let t36 = ne64(t32, t35);
			let t37: R<1> = R([vandq_u32(t28[0], t36[0])]);
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t37[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t37[0])]);
			}
			let t39: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t40 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = R([vandq_u32(t28[0], live[0])]);
		}
		let t41: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t41) {
			let t42 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t41[0], t42[0], res[0])]);
			live = R([vbicq_u32(live[0], t41[0])]);
		}
	}
	if any(&live) {
		let t43: R<2>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t47 = [0u32; 32];
			let mut t48 = t44;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t45[16 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8, x2, t46[j]);
				let t50: u64 = t49 as usize as u64;
				t47[j] = t50 as u32;
				t47[16 + j] = (t50 >> 32) as u32;
			}
			t43 = core::mem::transmute::<[u32; 32], R<2>>(t47);
		} else {
			t43 = i60db4647eb154cc9(l, lid0, live, x0, x2, x3);
		}
		x12 = t43;
		let t51 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t52 = live;
		loop {
			let t53 = splat(x13);
			let t54: R<1> = R([vcltq_u32(t53[0], x6[0])]);
			t52 = R([vandq_u32(t52[0], t54[0])]);
			if !any(&t52) { break; }
			let t55: R<2>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
				let t58 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t59 = [0u32; 32];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t57[16 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j], x13);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[16 + j] = (t62 >> 32) as u32;
				}
				t55 = core::mem::transmute::<[u32; 32], R<2>>(t59);
			} else {
				let t63 = splat(x13);
				t55 = ida10d64194e4ab8c(l, lid0, t52, x12, x7, t63);
			}
			let t64 = iota(x5i);
			let t65 = ix_on(t52, t64);
			let t66 = ld_u64(x5b.wrapping_add((x13 as u64).wrapping_mul(8u64) as usize) as *const u8, t65, 128);
			let t67 = ne64(t55, t66);
			let t68: R<1> = R([vandq_u32(t52[0], t67[0])]);
			{
				let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t68[0], t69[0], res[0])]);
				live = R([vbicq_u32(live[0], t68[0])]);
			}
			let t70: R<1> = R([vandq_u32(t52[0], live[0])]);
			let t71 = x13;
			x13 = x13.wrapping_add(1u32);
			t52 = R([vandq_u32(t52[0], live[0])]);
		}
		if any(&live) {
			let t72 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t72[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `consolidate_sort_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i353b322b5b7aa349(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x12_16 = Z1;
	let mut x12_0 = Z2;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t20 = ix_on(live, t13);
		let t21 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
		let t22 = ib23f82b674b10e68(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t21, x10);
		let t23 = splat(4u32);
		let t24: R<1> = R([vmulq_u32(t23[0], t22[0])]);
		let t25: R<1> = R([vaddq_u32(x12_16[0], t24[0])]);
		let t26: R<1> = R([t25[0]]);
		let t27 = x12_0 + cat_w(t26, Z1);
		sta_u32(t27, live, t0);
	}
}

/// `wv_same`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i355a7bdbc4162e14(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = iec8b658c75863f83(l, lid0, live, t5, t4, t6);
	let t7 = i89467fc391a1afe0(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8: R<1> = R([vceqq_u32(t7[0], x9[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			let t17 = splat64(x1 as usize as u64);
			t11 = i6b371e870e33c626(l, lid0, t9, t17, x13);
		}
		let t18: R<1>;
		let t19 = bits(&t9);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t21 = [0u32; 16];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t20[j]);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t21);
		} else {
			let t24 = splat64(x1 as usize as u64);
			t18 = i6b371e870e33c626(l, lid0, t9, t24, x8);
		}
		let t25: R<1> = R([vceqq_u32(t11[0], t18[0])]);
		t10 = R([vbslq_u32(t9[0], t25[0], t10[0])]);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t26 = live;
	loop {
		let t27: R<1>;
		let t28 = bits(&t26);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t30 = [0u32; 16];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t29[j]);
				t30[j] = t32;
			}
			t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
		} else {
			let t33 = splat64(x1 as usize as u64);
			t27 = i6b371e870e33c626(l, lid0, t26, t33, x8);
		}
		let t34 = splat(x15);
		let t35: R<1> = R([vcltq_u32(t34[0], t27[0])]);
		let t36: R<1> = R([vandq_u32(t35[0], x14[0])]);
		t26 = R([vandq_u32(t26[0], t36[0])]);
		if !any(&t26) { break; }
		let t37 = iacd0be03f57b3ae6(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x15);
		let t38 = iacd0be03f57b3ae6(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x10, x13, x15);
		let t39 = eq64(t37, t38);
		x14 = R([vbslq_u32(t26[0], t39[0], x14[0])]);
		let t40: R<1> = R([vandq_u32(t26[0], live[0])]);
		let t41 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `delta_first`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3582eea3a10c77e6(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i17446045e25d06db(l, lid0, arg5, x1);
	res = (t0.wrapping_add(3u64.wrapping_mul(4u64) as usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `umax`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3587e9efd9ca59e9(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) > (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `intern_hash_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i359b593ba5af7f05(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i5e0ae8cd6d6e8ce2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5e0ae8cd6d6e8ce2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `sk_label_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35b2ba8b658743f1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	ia24cedc4624d8b5a(l, lid0, live, x0);
	x3 = if83b8e17a12650f2(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		let t0 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x2 as i64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(x2.wrapping_mul(x2)));
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35c2d45e0abb7129(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i44227a70812e0d62(l, lid0, live, x0, x1, x2);
	let t1 = i134db8613b1ab0de(l, lid0, live, x0, t0);
	res = i034dcc8d62770ea2(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `wv_run_bucket`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35c3ff093206d383(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z1; 5];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(4294967295u32);
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 88);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 88);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i019732591ee018c1(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t12 = i79be5bd5b616780b(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t20 = i6014be497089977a(l, lid0, live, x4);
		}
		let t26: R<1> = R([t20[0]]);
		let t27 = x5 + cat_w(t26, Z1);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30: R<1> = R([vcltq_u32(t29[0], x9[0])]);
			let t31: R<1> = R([vceqq_u32(x7[0], t19[0])]);
			let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
			t28 = R([vandq_u32(t28[0], t32[0])]);
			if !any(&t28) { break; }
			let t33: R<1>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t37 = [0u32; 16];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t35[16 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				let t40 = splat(x8);
				t33 = i7eaadaf05cc83777(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41: R<1> = R([vceqq_u32(t33[0], x2[0])]);
			let t42: R<1> = R([vandq_u32(t28[0], t41[0])]);
			let mut t43: R<1> = t41;
			if any(&t42) {
				let t44: R<1>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
					let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = core::mem::transmute::<[u32; 16], R<1>>(t48);
				} else {
					let t51 = splat(x8);
					t44 = i7eaadaf05cc83777(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52: R<1> = R([vceqq_u32(t44[0], x6[0])]);
				t43 = R([vbslq_u32(t42[0], t52[0], t43[0])]);
			}
			let t53: R<1> = R([vandq_u32(t28[0], t43[0])]);
			{
				let t54 = splat(x8);
				x7 = R([vbslq_u32(t53[0], t54[0], x7[0])]);
			}
			let t55: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57: R<1> = R([vceqq_u32(x7[0], t19[0])]);
		let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
		{
			res = R([vbslq_u32(t58[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
		if any(&live) {
			let t59: R<1> = R([vshlq_u32(x6[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t60: R<1> = R([vorrq_u32(x2[0], t59[0])]);
			let t61 = splat(2654435769u32);
			x10 = R([veorq_u32(t61[0], t60[0])]);
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 88);
				let t65: R<1>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<2>, [u32; 32]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t69 = [0u32; 16];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t67[16 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = core::mem::transmute::<[u32; 16], R<1>>(t69);
				} else {
					t65 = i6b371e870e33c626(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73: R<1> = R([vcltq_u32(t72[0], t65[0])]);
				t62 = R([vandq_u32(t62[0], t73[0])]);
				if !any(&t62) { break; }
				let t74: R<1> = R([vshlq_u32(x6[0], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))]);
				let t75 = splat(1u32);
				let t76: R<1> = R([vandq_u32(t74[0], t75[0])]);
				let t77: R<1> = R([vcneq_u32(t76[0], t4[0])]);
				let t78: R<1> = R([vandq_u32(t62[0], t77[0])]);
				if any(&t78) {
					let t79: R<1>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t82 = [0u32; 16];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t82);
					} else {
						let t85 = splat(x11);
						t79 = i76407ef7fb0397e1(l, lid0, t78, x1, t85);
					}
					let t86 = i160fb45735a3f738(l, lid0, t78, x0b, x0i, t79);
					let t87: R<1>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
						let t90 = core::mem::transmute::<R<2>, [u32; 32]>(t86);
						let mut t91 = [0u32; 16];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t89[j], ((t90[16 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 16], R<1>>(t91);
					} else {
						t87 = i6a7b18f3f38f0fb7(l, lid0, t78, x10, t86);
					}
					x10 = R([vbslq_u32(t78[0], t87[0], x10[0])]);
				}
				let t94: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
			x10 = R([veorq_u32(x10[0], t96[0])]);
			let t97: R<1>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t102 = [0u32; 16];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t99[16 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = core::mem::transmute::<[u32; 16], R<1>>(t102);
			} else {
				t97 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t97[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t105: R<1>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t108 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t109 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t110 = [0u32; 16];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t107[16 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = core::mem::transmute::<[u32; 16], R<1>>(t110);
			} else {
				t105 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<1>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t118 = [0u32; 16];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = core::mem::transmute::<[u32; 16], R<1>>(t118);
			} else {
				t113 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122: R<1> = R([vsubq_u32(t113[0], t121[0])]);
			let t123: R<1> = R([vandq_u32(x10[0], t122[0])]);
			let t124 = splat(4u32);
			let t125: R<1> = R([vmulq_u32(t124[0], t123[0])]);
			let t126: R<1> = R([vaddq_u32(t105[0], t125[0])]);
			res = R([vbslq_u32(live[0], t126[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `k0_pass_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35c5a4224c895e8b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ib9ef19a143871f0d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib9ef19a143871f0d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `ch_lower`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36009b794072ef30(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: u32, x4: R<1>, x5b: *const u8, x5i: u32, x6: bool) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x17: bool = false;
	let mut x28: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x41: u32 = 0;
	let mut x54: u32 = 0;
	let mut x63: u32 = 0;
	let mut x74: u32 = 0;
	let mut x82: u32 = 0;
	let [mut x10, mut x13, mut x14, mut x15, mut x16, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x36, mut x37, mut x42, mut x44, mut x49, mut x50, mut x51, mut x52, mut x53, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x64, mut x65, mut x66, mut x67, mut x68, mut x69, mut x71, mut x72, mut x73, mut x75, mut x77, mut x78, mut x79, mut x80, mut x81, mut x83, mut x85, mut x86, mut x87, mut x88] = [Z1; 53];
	let [mut x7, mut x8, mut x9, mut x11, mut x12, mut x18, mut x19, mut x26, mut x30, mut x40, mut x43, mut x45, mut x46, mut x47, mut x48, mut x56, mut x70, mut x76, mut x84] = [Z2; 19];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i2808d25ae45363b9(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = Z1;
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = Z1;
		x7 = i35c2d45e0abb7129(l, lid0, live, t5, t6, x2, t7);
		let t8 = splat(1u32);
		x8 = i35c2d45e0abb7129(l, lid0, live, t5, t6, x2, t8);
		let t9 = splat(2u32);
		x9 = i35c2d45e0abb7129(l, lid0, live, t5, t6, x2, t9);
		x10 = ic4b4f0612767244a(l, lid0, live, x0, x1, x7, x8);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 32];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 23u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			let t16 = i33c18fc931fb820f(l, lid0, live, x1, 23u32);
			t10 = splat64(t16 as u64);
		}
		x11 = t10;
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 32];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 22u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[16 + j] = (t22 >> 32) as u32;
			}
			t17 = core::mem::transmute::<[u32; 32], R<2>>(t19);
		} else {
			let t23 = i33c18fc931fb820f(l, lid0, live, x1, 22u32);
			t17 = splat64(t23 as u64);
		}
		x12 = t17;
		x13 = t1;
		x14 = t1;
		x15 = t7;
		x16 = t7;
		x17 = 1i32 != 0;
		let t24 = splat64(0i64 as u64);
		x18 = t24;
		x19 = t24;
		x20 = if4652bc4cf01f9f1(l, lid0, live, x0, x7, x8, 1i32 != 0, t24, t24);
		let mut t25 = live;
		loop {
			let t26: R<1> = R([vcneq_u32(x20[0], t1[0])]);
			t25 = R([vandq_u32(t25[0], t26[0])]);
			if !any(&t25) { break; }
			x18 = i7d19448374910ed6(l, lid0, t25, x0, x20);
			x19 = i4482cd6f36c0d1a2(l, lid0, t25, x0, x20);
			x17 = 0i32 != 0;
			let t27 = splat(a2);
			let t28 = splat(4u32);
			let t29 = i35c2d45e0abb7129(l, lid0, t25, t5, t27, x20, t28);
			let t30 = ne64(t29, x11);
			let t31: R<1> = R([vandq_u32(t25[0], t30[0])]);
			{
				let t32 = x16;
				x16 = R([vsubq_u32(x16[0], t31[0])]);
				let t33 = splat(x3);
				let t34: R<1> = R([vceqq_u32(x16[0], t33[0])]);
				let t35: R<1> = R([vandq_u32(vdupq_n_u32(if x3 > 0u32 { u32::MAX } else { 0 }), t34[0])]);
				let t36: R<1> = R([vandq_u32(t31[0], t35[0])]);
				{
					x13 = R([vbslq_u32(t36[0], x20[0], x13[0])]);
					x14 = R([vbslq_u32(t36[0], x15[0], x14[0])]);
				}
			}
			let t37 = x15;
			x15 = R([vsubq_u32(x15[0], t25[0])]);
			let t38: R<1> = R([vandq_u32(t25[0], live[0])]);
			x20 = if4652bc4cf01f9f1(l, lid0, t38, x0, x7, x8, x17, x18, x19);
		}
		let t39: R<1> = R([vmvnq_u32(x10[0])]);
		let t40: R<1> = R([vaddq_u32(x16[0], t8[0])]);
		let t41 = splat(x3);
		let t42: R<1> = R([vceqq_u32(t41[0], t40[0])]);
		x21 = R([vandq_u32(t39[0], t42[0])]);
		let t43 = splat64(((-1i32) as i64) as u64);
		let t44 = splat64(((-1i32) as i64) as u64);
		x22 = i99e731213a8d11a0(l, lid0, live, x0, x7, x8, t43, t44);
		let t45: R<1> = R([x7[0]]);
		let t46: R<1> = R([vaddq_u32(x4[0], t7[0])]);
		let t47 = words1(t46);
		stj_u32(live, t45, |j| (x1 as *mut u8).add(t47[j] as usize * 1));
		let t48: R<1> = R([x8[0]]);
		let t49 = splat(4u32);
		let t50: R<1> = R([vaddq_u32(x4[0], t49[0])]);
		let t51 = words1(t50);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t51[j] as usize * 1));
		let t52: R<1> = R([x9[0]]);
		let t53 = splat(8u32);
		let t54: R<1> = R([vaddq_u32(x4[0], t53[0])]);
		let t55 = words1(t54);
		stj_u32(live, t52, |j| (x1 as *mut u8).add(t55[j] as usize * 1));
		let t56 = i3018b6c792a7354a(l, lid0, live, x0, x7);
		let t57 = splat(12u32);
		let t58: R<1> = R([vaddq_u32(x4[0], t57[0])]);
		let t59 = words1(t58);
		stj_u32(live, t56, |j| (x1 as *mut u8).add(t59[j] as usize * 1));
		let t60 = splat(16u32);
		let t61: R<1> = R([vaddq_u32(x4[0], t60[0])]);
		let t62 = words1(t61);
		stj_u32(live, x14, |j| (x1 as *mut u8).add(t62[j] as usize * 1));
		let mut t63 = Z1;
		let t64: R<1> = R([vandq_u32(live[0], x10[0])]);
		let t65: R<1> = R([vbicq_u32(live[0], x10[0])]);
		{
			t63 = R([vbslq_u32(t64[0], t7[0], t63[0])]);
		}
		{
			let mut t66 = Z1;
			let t67: R<1> = R([vandq_u32(t65[0], x21[0])]);
			let t68: R<1> = R([vbicq_u32(t65[0], x21[0])]);
			{
				t66 = R([vbslq_u32(t67[0], t9[0], t66[0])]);
			}
			{
				t66 = R([vbslq_u32(t68[0], t8[0], t66[0])]);
			}
			t63 = R([vbslq_u32(t65[0], t66[0], t63[0])]);
		}
		let t69 = splat(20u32);
		let t70: R<1> = R([vaddq_u32(x4[0], t69[0])]);
		let t71 = words1(t70);
		stj_u32(live, t63, |j| (x1 as *mut u8).add(t71[j] as usize * 1));
		let mut t72 = Z1;
		let t73: R<1> = R([vandq_u32(live[0], x21[0])]);
		let t74: R<1> = R([vbicq_u32(live[0], x21[0])]);
		{
			t72 = R([vbslq_u32(t73[0], t8[0], t72[0])]);
		}
		{
			t72 = R([vbslq_u32(t74[0], t7[0], t72[0])]);
		}
		let t75: R<1> = R([vaddq_u32(x15[0], t72[0])]);
		let t76 = splat(24u32);
		let t77: R<1> = R([vaddq_u32(x4[0], t76[0])]);
		let t78 = words1(t77);
		stj_u32(live, t75, |j| (x1 as *mut u8).add(t78[j] as usize * 1));
		let t79 = splat(28u32);
		let t80: R<1> = R([vaddq_u32(x4[0], t79[0])]);
		let t81 = words1(t80);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t81[j] as usize * 1));
		let t82 = splat(32u32);
		let t83: R<1> = R([vaddq_u32(x4[0], t82[0])]);
		let t84 = words1(t83);
		stj_u32(live, x22, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85 = splat(36u32);
		let t86: R<1> = R([vaddq_u32(x4[0], t85[0])]);
		let t87 = words1(t86);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t87[j] as usize * 1));
		let t88 = splat(40u32);
		let t89: R<1> = R([vaddq_u32(x4[0], t88[0])]);
		let t90 = splat(x3);
		let t91 = words1(t89);
		stj_u32(live, t90, |j| (x1 as *mut u8).add(t91[j] as usize * 1));
		let t92 = splat(44u32);
		let t93: R<1> = R([vaddq_u32(x4[0], t92[0])]);
		let t94 = words1(t93);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		x23 = t57;
		x24 = t7;
		x25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x26 = splat64(0u64);
		let t95: R<1> = R([vandq_u32(live[0], x21[0])]);
		if any(&t95) {
			let t96: R<1> = R([vmulq_u32(t49[0], x23[0])]);
			let t97: R<1> = R([vaddq_u32(x4[0], t96[0])]);
			let t98 = splat(7u32);
			let t99 = words1(t97);
			stj_u32(t95, t98, |j| (x1 as *mut u8).add(t99[j] as usize * 1));
			let t100: R<1> = R([x9[0]]);
			let t101: R<1> = R([vaddq_u32(x23[0], t8[0])]);
			let t102: R<1> = R([vmulq_u32(t49[0], t101[0])]);
			let t103: R<1> = R([vaddq_u32(x4[0], t102[0])]);
			let t104 = words1(t103);
			stj_u32(t95, t100, |j| (x1 as *mut u8).add(t104[j] as usize * 1));
			let t105: R<1> = R([vaddq_u32(x23[0], t9[0])]);
			let t106: R<1> = R([vmulq_u32(t49[0], t105[0])]);
			let t107: R<1> = R([vaddq_u32(x4[0], t106[0])]);
			let t108 = words1(t107);
			stj_u32(t95, x22, |j| (x1 as *mut u8).add(t108[j] as usize * 1));
			let t109 = splat(3u32);
			let t110: R<1> = R([vaddq_u32(x23[0], t109[0])]);
			let t111: R<1> = R([vmulq_u32(t49[0], t110[0])]);
			let t112: R<1> = R([vaddq_u32(x4[0], t111[0])]);
			let t113 = splat(511u32);
			let t114 = words1(t112);
			stj_u32(t95, t113, |j| (x1 as *mut u8).add(t114[j] as usize * 1));
			let t115: R<1> = R([vaddq_u32(x23[0], t49[0])]);
			let t116: R<1> = R([vmulq_u32(t49[0], t115[0])]);
			let t117: R<1> = R([vaddq_u32(x4[0], t116[0])]);
			let t118 = words1(t117);
			stj_u32(t95, t1, |j| (x1 as *mut u8).add(t118[j] as usize * 1));
			let t119 = splat(5u32);
			let t120: R<1> = R([vaddq_u32(x23[0], t119[0])]);
			let t121: R<1> = R([vmulq_u32(t49[0], t120[0])]);
			let t122: R<1> = R([vaddq_u32(x4[0], t121[0])]);
			let t123 = words1(t122);
			stj_u32(t95, t1, |j| (x1 as *mut u8).add(t123[j] as usize * 1));
			let t124 = splat(6u32);
			let t125: R<1> = R([vaddq_u32(x23[0], t124[0])]);
			let t126: R<1> = R([vmulq_u32(t49[0], t125[0])]);
			let t127: R<1> = R([vaddq_u32(x4[0], t126[0])]);
			let t128 = words1(t127);
			stj_u32(t95, t7, |j| (x1 as *mut u8).add(t128[j] as usize * 1));
			x27 = t7;
			x28 = 0u32;
			let mut t129 = t95;
			loop {
				let t130 = splat(x28);
				let t131: R<1> = R([vcltq_u32(t130[0], x22[0])]);
				t129 = R([vandq_u32(t129[0], t131[0])]);
				if !any(&t129) { break; }
				let t132 = splat64(((-1i32) as i64) as u64);
				let t133 = splat64(((-1i32) as i64) as u64);
				let t134 = splat(x28);
				x29 = i1ac46c522e7e2786(l, lid0, t129, x0, x7, x8, t132, t133, t134);
				let t135: R<1> = R([vceqq_u32(x29[0], t1[0])]);
				let t136: R<1> = R([vandq_u32(t129[0], t135[0])]);
				{
					res = R([vbslq_u32(t136[0], t53[0], res[0])]);
					live = R([vbicq_u32(live[0], t136[0])]);
				}
				let t137: R<1> = R([vandq_u32(t129[0], live[0])]);
				if any(&t137) {
					let t138 = cat_w(lo(x29), Z1);
					x31 = i8fd512b52c413f74(l, lid0, t137, x0, x7, t138, &mut x30);
					x32 = t7;
					let t139: R<1> = R([vaddq_u32(x23[0], t53[0])]);
					let t140 = splat(4u32.wrapping_mul(x28));
					x33 = R([vaddq_u32(t139[0], t140[0])]);
					let t141: R<1> = R([vmulq_u32(t49[0], x33[0])]);
					let t142: R<1> = R([vaddq_u32(x4[0], t141[0])]);
					let t143 = words1(t142);
					stj_u32(t137, t7, |j| (x1 as *mut u8).add(t143[j] as usize * 1));
					let t144: R<1> = R([vceqq_u32(x31[0], t8[0])]);
					let t145: R<1> = R([vandq_u32(t137[0], t144[0])]);
					if any(&t145) {
						let t146: R<1>;
						let t147 = bits(&t145);
						if t147.count_ones() <= 2 {
							let t148 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let t149 = core::mem::transmute::<R<1>, [u32; 16]>(x33);
							let t150 = core::mem::transmute::<R<2>, [u32; 32]>(x30);
							let mut t151 = [0u32; 16];
							let mut t152 = t147;
							while t152 != 0 {
								let j = t152.trailing_zeros() as usize;
								t152 &= t152 - 1;
								let t153 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t148[j], t149[j], ((t150[16 + j] as u64) << 32 | t150[j] as u64) as i64);
								t151[j] = t153;
							}
							t146 = core::mem::transmute::<[u32; 16], R<1>>(t151);
						} else {
							t146 = ib4ba6d4e10d9f135(l, lid0, t145, x1, x4, x33, x30);
						}
						x34 = t146;
						let t154: R<1> = R([vcneq_u32(x34[0], t1[0])]);
						let t155: R<1> = R([vandq_u32(t145[0], t154[0])]);
						if any(&t155) {
							x31 = R([vbslq_u32(t155[0], t109[0], x31[0])]);
							let t156: R<1> = R([vaddq_u32(x34[0], t8[0])]);
							let t157: R<1> = R([vmulq_u32(t49[0], t156[0])]);
							let t158: R<1> = R([vaddq_u32(x4[0], t157[0])]);
							let t159 = ix_on(t155, t158);
							let t160 = ld_u32(x1 as *const u8, t159, 1);
							x32 = R([vbslq_u32(t155[0], t160[0], x32[0])]);
						}
						let t161: R<1> = R([vbicq_u32(t145[0], t154[0])]);
						{
							let t162: R<1>;
							let t163 = bits(&t161);
							if t163.count_ones() <= 2 {
								let mut t164 = [0u32; 16];
								let mut t165 = t163;
								while t165 != 0 {
									let j = t165.trailing_zeros() as usize;
									t165 &= t165 - 1;
									let t166 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x28);
									t164[j] = t166;
								}
								t162 = core::mem::transmute::<[u32; 16], R<1>>(t164);
							} else {
								let t167 = ia74b283322bfa4b0(l, lid0, t161, 0u32, 254u32, x28);
								t162 = splat(t167);
							}
							x32 = R([vbslq_u32(t161[0], t162[0], x32[0])]);
						}
					}
					let t168: R<1> = R([vbicq_u32(t137[0], t144[0])]);
					if any(&t168) {
						let t169: R<1> = R([vceqq_u32(x31[0], t124[0])]);
						let t170: R<1> = R([vandq_u32(t168[0], t169[0])]);
						{
							res = R([vbslq_u32(t170[0], t124[0], res[0])]);
							live = R([vbicq_u32(live[0], t170[0])]);
						}
						let t171: R<1> = R([vbicq_u32(t168[0], t169[0])]);
						if any(&t171) {
							let t172: R<1> = R([vceqq_u32(x31[0], t7[0])]);
							let t173: R<1> = R([vandq_u32(t171[0], t172[0])]);
							{
								res = R([vbslq_u32(t173[0], t53[0], res[0])]);
								live = R([vbicq_u32(live[0], t173[0])]);
							}
						}
					}
					let t174: R<1> = R([vandq_u32(t137[0], live[0])]);
					if any(&t174) {
						let t175: R<1> = R([vceqq_u32(x31[0], t49[0])]);
						let t176: R<1> = R([vceqq_u32(x31[0], t119[0])]);
						let t177: R<1> = R([vorrq_u32(t175[0], t176[0])]);
						let t178: R<1> = R([vandq_u32(t174[0], t177[0])]);
						{
							let t179 = splat(1u32.wrapping_shl(x28 as u32));
							let t180: R<1> = R([vorrq_u32(x27[0], t179[0])]);
							x27 = R([vbslq_u32(t178[0], t180[0], x27[0])]);
						}
						let t181: R<1> = R([vmulq_u32(t49[0], x33[0])]);
						let t182: R<1> = R([vaddq_u32(x4[0], t181[0])]);
						let t183 = words1(t182);
						stj_u32(t174, x31, |j| (x1 as *mut u8).add(t183[j] as usize * 1));
						let t184: R<1> = R([vaddq_u32(x33[0], t8[0])]);
						let t185: R<1> = R([vmulq_u32(t49[0], t184[0])]);
						let t186: R<1> = R([vaddq_u32(x4[0], t185[0])]);
						let t187 = words1(t186);
						stj_u32(t174, x32, |j| (x1 as *mut u8).add(t187[j] as usize * 1));
						let t188: R<1> = R([x30[0]]);
						let t189: R<1> = R([vaddq_u32(x33[0], t9[0])]);
						let t190: R<1> = R([vmulq_u32(t49[0], t189[0])]);
						let t191: R<1> = R([vaddq_u32(x4[0], t190[0])]);
						let t192 = words1(t191);
						stj_u32(t174, t188, |j| (x1 as *mut u8).add(t192[j] as usize * 1));
						let t193 = shr64(x30, 32u64 as u32);
						let t194: R<1> = R([t193[0]]);
						let t195: R<1> = R([vaddq_u32(x33[0], t109[0])]);
						let t196: R<1> = R([vmulq_u32(t49[0], t195[0])]);
						let t197: R<1> = R([vaddq_u32(x4[0], t196[0])]);
						let t198 = words1(t197);
						stj_u32(t174, t194, |j| (x1 as *mut u8).add(t198[j] as usize * 1));
					}
				}
				let t199: R<1> = R([vandq_u32(t129[0], live[0])]);
				let t200 = x28;
				x28 = x28.wrapping_add(1u32);
				t129 = R([vandq_u32(t129[0], live[0])]);
			}
			let t201: R<1> = R([vandq_u32(t95[0], live[0])]);
			if any(&t201) {
				let t202: R<1> = R([vaddq_u32(x23[0], t98[0])]);
				let t203: R<1> = R([vmulq_u32(t49[0], t202[0])]);
				let t204: R<1> = R([vaddq_u32(x4[0], t203[0])]);
				let t205 = words1(t204);
				stj_u32(t201, x27, |j| (x1 as *mut u8).add(t205[j] as usize * 1));
				let t206: R<1> = R([vmulq_u32(t49[0], x22[0])]);
				let t207: R<1> = R([vaddq_u32(t53[0], t206[0])]);
				let t208: R<1> = R([vaddq_u32(x23[0], t207[0])]);
				x23 = R([vbslq_u32(t201[0], t208[0], x23[0])]);
				x24 = R([vbslq_u32(t201[0], t8[0], x24[0])]);
				let t209 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x25 = R([vbslq_u32(t201[0], t209[0], x25[0])]);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t210 = live;
			loop {
				let t211 = splat(x35);
				let t212: R<1> = R([vcltq_u32(t211[0], x15[0])]);
				t210 = R([vandq_u32(t210[0], t212[0])]);
				if !any(&t210) { break; }
				x36 = t1;
				let t213: R<1> = R([vcneq_u32(x13[0], t1[0])]);
				let t214: R<1> = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t213[0])]);
				let t215: R<1> = R([vandq_u32(t210[0], t214[0])]);
				{
					x36 = R([vbslq_u32(t215[0], x14[0], x36[0])]);
				}
				let t216: R<1> = R([vbicq_u32(t210[0], t214[0])]);
				if any(&t216) {
					let t217: R<1> = R([vcneq_u32(x13[0], t1[0])]);
					let t218: R<1> = R([vorrq_u32(vdupq_n_u32(if x35 > 0u32 { u32::MAX } else { 0 }), t217[0])]);
					x37 = R([vorrq_u32(t218[0], x21[0])]);
					x38 = 0u32;
					let mut t219 = t216;
					loop {
						let t220 = splat(x38);
						let t221: R<1> = R([vcltq_u32(t220[0], x15[0])]);
						let t222: R<1> = R([vceqq_u32(x36[0], t1[0])]);
						let t223: R<1> = R([vandq_u32(t221[0], t222[0])]);
						let t224: R<1> = R([vandq_u32(t223[0], x37[0])]);
						t219 = R([vandq_u32(t219[0], t224[0])]);
						if !any(&t219) { break; }
						let t225 = shr64(x26, (x38 as u64) as u32);
						let t226: R<1> = R([vandq_u32(t225[0], t8[0])]);
						let t227 = eq64(cat_w(t226, Z1), splat64(0u64));
						let t228: R<1> = R([vandq_u32(t219[0], t227[0])]);
						let mut t229: R<1> = t227;
						if any(&t228) {
							let t230 = splat(x38);
							let t231 = i1f6f9faa6080ea1b(l, lid0, t228, x0, x7, x8, t230);
							let t232 = i4259a783b47c1210(l, lid0, t228, x0, x1, x4, x23, x7, x8, t231, x10, x21, x9);
							t229 = R([vbslq_u32(t228[0], t232[0], t229[0])]);
						}
						let t233: R<1> = R([vandq_u32(t219[0], t229[0])]);
						{
							let t234 = splat(x38);
							x36 = R([vbslq_u32(t233[0], t234[0], x36[0])]);
						}
						let t235: R<1> = R([vandq_u32(t219[0], live[0])]);
						let t236 = x38;
						x38 = x38.wrapping_add(1u32);
					}
					x39 = 0u32;
					let mut t237 = t216;
					loop {
						let t238 = bits(&t237);
						if t238.count_ones() <= 2 {
							let mut t239 = t238;
							while t239 != 0 {
								let j = t239.trailing_zeros() as usize;
								t239 &= t239 - 1;
								let t240 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
								let mut x15_j: u32 = t240[j];
								let t241 = core::mem::transmute::<R<2>, [u32; 32]>(x26);
								let mut x26_j: u64 = (t241[16 + j] as u64) << 32 | t241[j] as u64;
								let t242 = core::mem::transmute::<R<1>, [u32; 16]>(x36);
								let mut x36_j: u32 = t242[j];
								let mut x39_j: u32 = x39;
								loop {
									let mut t243: bool = x39_j < x15_j;
									if t243 {
										t243 = x36_j == 4294967295u32;
									}
									if !t243 { break; }
									if (((((x26_j).wrapping_shr((((x39_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x36_j = x39_j;
									}
									let t244 = x39_j;
									x39_j = x39_j.wrapping_add(1u32);
								}
								let mut t245 = words1(x36);
								t245[j] = x36_j as u32;
								x36 = regs1(t245);
							}
							break;
						}
						let t246 = splat(x39);
						let t247: R<1> = R([vcltq_u32(t246[0], x15[0])]);
						let t248: R<1> = R([vceqq_u32(x36[0], t1[0])]);
						let t249: R<1> = R([vandq_u32(t247[0], t248[0])]);
						t237 = R([vandq_u32(t237[0], t249[0])]);
						if !any(&t237) { break; }
						let t250 = shr64(x26, (x39 as u64) as u32);
						let t251: R<1> = R([vandq_u32(t250[0], t8[0])]);
						let t252 = eq64(cat_w(t251, Z1), splat64(0u64));
						let t253: R<1> = R([vandq_u32(t237[0], t252[0])]);
						{
							let t254 = splat(x39);
							x36 = R([vbslq_u32(t253[0], t254[0], x36[0])]);
						}
						let t255: R<1> = R([vandq_u32(t237[0], live[0])]);
						let t256 = x39;
						x39 = x39.wrapping_add(1u32);
					}
					let t257: R<1> = R([vcneq_u32(x36[0], t1[0])]);
					let t258 = splat(if x6 { u32::MAX } else { 0 });
					let t259: R<1> = R([vandq_u32(t257[0], t258[0])]);
					let t260: R<1> = R([vandq_u32(t216[0], t259[0])]);
					if any(&t260) {
						let t261 = i1f6f9faa6080ea1b(l, lid0, t260, x0, x7, x8, x36);
						let t262 = splat(a2);
						x40 = i35c2d45e0abb7129(l, lid0, t260, t5, t262, t261, t49);
						let t263 = ne64(x40, x11);
						let t264 = ne64(x40, x12);
						let t265: R<1> = R([vandq_u32(t263[0], t264[0])]);
						let t266: R<1> = R([vandq_u32(t260[0], t265[0])]);
						if any(&t266) {
							x36 = R([vbslq_u32(t266[0], t1[0], x36[0])]);
							x41 = 0u32;
							let mut t267 = t266;
							loop {
								let t268: R<1> = R([vceqq_u32(x36[0], t1[0])]);
								let t269: R<1> = R([vandq_u32(vdupq_n_u32(if x41 < 64u32 { u32::MAX } else { 0 }), t268[0])]);
								t267 = R([vandq_u32(t267[0], t269[0])]);
								if !any(&t267) { break; }
								let t270 = iota(x5i);
								let t271 = ix_on(t267, t270);
								x42 = ld_u8(x5b.wrapping_add((x41 as u64) as usize) as *const u8, t271, 64);
								let t272: R<1> = R([vcltq_u32(x42[0], x15[0])]);
								let mut t273 = Z2;
								let t274: R<1> = R([vandq_u32(t267[0], t272[0])]);
								let t275: R<1> = R([vbicq_u32(t267[0], t272[0])]);
								if any(&t274) {
									let t276 = i1f6f9faa6080ea1b(l, lid0, t274, x0, x7, x8, x42);
									let t277 = i35c2d45e0abb7129(l, lid0, t274, t5, t262, t276, t49);
									t273 = R(core::array::from_fn(|r| vbslq_u32(t274[0], t277[r], t273[r])));
								}
								{
									t273 = R(core::array::from_fn(|r| vbslq_u32(t275[0], x11[r], t273[r])));
								}
								x43 = t273;
								let t278: R<1> = R([vcltq_u32(x42[0], x15[0])]);
								let t279: R<1> = R([x42[0]]);
								let t280 = shrv64(x26, t279);
								let t281: R<1> = R([vandq_u32(t280[0], t8[0])]);
								let t282 = eq64(cat_w(t281, Z1), splat64(0u64));
								let t283: R<1> = R([vandq_u32(t278[0], t282[0])]);
								let t284 = ne64(x43, x11);
								let t285: R<1> = R([vandq_u32(t283[0], t284[0])]);
								let t286 = ne64(x43, x12);
								let t287: R<1> = R([vandq_u32(t285[0], t286[0])]);
								let t288: R<1> = R([vandq_u32(t267[0], t287[0])]);
								{
									x36 = R([vbslq_u32(t288[0], x42[0], x36[0])]);
								}
								let t289: R<1> = R([vandq_u32(t267[0], live[0])]);
								let t290 = x41;
								x41 = x41.wrapping_add(1u32);
							}
						}
					}
				}
				let t291: R<1> = R([x36[0]]);
				let t292 = shlv64(splat64(1u64), t291);
				x26 = x26 | t292;
				x44 = i1f6f9faa6080ea1b(l, lid0, t210, x0, x7, x8, x36);
				x45 = i7d19448374910ed6(l, lid0, t210, x0, x44);
				x46 = i4482cd6f36c0d1a2(l, lid0, t210, x0, x44);
				let t293 = splat(a2);
				x47 = i35c2d45e0abb7129(l, lid0, t210, t5, t293, x44, t49);
				let t294 = splat(5u32);
				x48 = i35c2d45e0abb7129(l, lid0, t210, t5, t293, x44, t294);
				x49 = i99e731213a8d11a0(l, lid0, t210, x0, x7, x8, x45, x46);
				let t295: R<1> = R([vcneq_u32(x13[0], t1[0])]);
				x50 = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t295[0])]);
				let t296: R<1> = R([vceqq_u32(x13[0], t1[0])]);
				let t297 = eq64(x47, x11);
				let t298: R<1> = R([vorrq_u32(t296[0], t297[0])]);
				let mut t299 = Z1;
				let t300: R<1> = R([vandq_u32(t210[0], t298[0])]);
				let t301: R<1> = R([vbicq_u32(t210[0], t298[0])]);
				{
					t299 = R([vbslq_u32(t300[0], t7[0], t299[0])]);
				}
				{
					let mut t302 = Z1;
					let t303: R<1> = R([vandq_u32(t301[0], x50[0])]);
					let t304: R<1> = R([vbicq_u32(t301[0], x50[0])]);
					{
						t302 = R([vbslq_u32(t303[0], t9[0], t302[0])]);
					}
					{
						let t305: R<1> = R([vcltq_u32(x36[0], x14[0])]);
						let mut t306 = Z1;
						let t307: R<1> = R([vandq_u32(t304[0], t305[0])]);
						let t308: R<1> = R([vbicq_u32(t304[0], t305[0])]);
						{
							t306 = R([vbslq_u32(t307[0], t49[0], t306[0])]);
						}
						{
							let t309 = splat(3u32);
							t306 = R([vbslq_u32(t308[0], t309[0], t306[0])]);
						}
						t302 = R([vbslq_u32(t304[0], t306[0], t302[0])]);
					}
					t299 = R([vbslq_u32(t301[0], t302[0], t299[0])]);
				}
				x51 = t299;
				x52 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x54 = 0u32;
				let mut t310 = t210;
				loop {
					let t311 = splat(x54);
					let t312: R<1> = R([vcltq_u32(t311[0], x49[0])]);
					t310 = R([vandq_u32(t310[0], t312[0])]);
					if !any(&t310) { break; }
					let t313 = splat(x54);
					x55 = i1ac46c522e7e2786(l, lid0, t310, x0, x7, x8, x45, x46, t313);
					let t314: R<1> = R([vceqq_u32(x55[0], t1[0])]);
					let t315: R<1> = R([vandq_u32(t310[0], t314[0])]);
					{
						res = R([vbslq_u32(t315[0], t53[0], res[0])]);
						live = R([vbicq_u32(live[0], t315[0])]);
					}
					let t316: R<1> = R([vandq_u32(t310[0], live[0])]);
					if any(&t316) {
						let t317 = cat_w(lo(x55), Z1);
						x57 = i8fd512b52c413f74(l, lid0, t316, x0, x7, t317, &mut x56);
						let t318: R<1> = R([vceqq_u32(x57[0], t7[0])]);
						let t319: R<1> = R([vandq_u32(t316[0], t318[0])]);
						{
							res = R([vbslq_u32(t319[0], t53[0], res[0])]);
							live = R([vbicq_u32(live[0], t319[0])]);
						}
						let t320: R<1> = R([vandq_u32(t316[0], live[0])]);
						if any(&t320) {
							let t321: R<1> = R([vceqq_u32(x57[0], t8[0])]);
							let t322: R<1> = R([vandq_u32(t320[0], t321[0])]);
							let mut t323: R<1> = t321;
							if any(&t322) {
								let t324: R<1>;
								let t325 = bits(&t322);
								if t325.count_ones() <= 2 {
									let t326 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t327 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
									let t328 = core::mem::transmute::<R<2>, [u32; 32]>(x56);
									let mut t329 = [0u32; 16];
									let mut t330 = t325;
									while t330 != 0 {
										let j = t330.trailing_zeros() as usize;
										t330 &= t330 - 1;
										let t331 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t326[j], t327[j], ((t328[16 + j] as u64) << 32 | t328[j] as u64) as i64);
										t329[j] = t331;
									}
									t324 = core::mem::transmute::<[u32; 16], R<1>>(t329);
								} else {
									t324 = ib4ba6d4e10d9f135(l, lid0, t322, x1, x4, x23, x56);
								}
								let t332: R<1> = R([vceqq_u32(t324[0], t1[0])]);
								t323 = R([vbslq_u32(t322[0], t332[0], t323[0])]);
							}
							let t333: R<1> = R([vandq_u32(t320[0], t323[0])]);
							{
								let t334 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x52 = R([vbslq_u32(t333[0], t334[0], x52[0])]);
							}
							let t335 = splat(6u32);
							let t336: R<1> = R([vceqq_u32(x57[0], t335[0])]);
							let t337: R<1> = R([vandq_u32(t320[0], t336[0])]);
							{
								let t338 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x53 = R([vbslq_u32(t337[0], t338[0], x53[0])]);
							}
						}
					}
					let t339: R<1> = R([vandq_u32(t310[0], live[0])]);
					let t340 = x54;
					x54 = x54.wrapping_add(1u32);
					t310 = R([vandq_u32(t310[0], live[0])]);
				}
				let t341: R<1> = R([vandq_u32(t210[0], live[0])]);
				if any(&t341) {
					let t342 = eq64(x47, x11);
					let mut t343 = Z1;
					let t344: R<1> = R([vandq_u32(t341[0], t342[0])]);
					let t345: R<1> = R([vbicq_u32(t341[0], t342[0])]);
					{
						t343 = R([vbslq_u32(t344[0], t1[0], t343[0])]);
					}
					if any(&t345) {
						let t346: R<1>;
						let t347 = bits(&t345);
						if t347.count_ones() <= 2 {
							let t348 = core::mem::transmute::<R<2>, [u32; 32]>(x48);
							let t349 = core::mem::transmute::<R<1>, [u32; 16]>(x49);
							let mut t350 = [0u32; 16];
							let mut t351 = t347;
							while t351 != 0 {
								let j = t351.trailing_zeros() as usize;
								t351 &= t351 - 1;
								let t352 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t348[16 + j] as u64) << 32 | t348[j] as u64) as i64, t349[j]);
								t350[j] = t352;
							}
							t346 = core::mem::transmute::<[u32; 16], R<1>>(t350);
						} else {
							t346 = i7804de745f772c98(l, lid0, t345, x1, x48, x49);
						}
						t343 = R([vbslq_u32(t345[0], t346[0], t343[0])]);
					}
					x58 = t343;
					x61 = t7;
					let t353 = eq64(x47, x11);
					let t354: R<1> = R([vandq_u32(t341[0], t353[0])]);
					if any(&t354) {
						x62 = t1;
						x63 = 0u32;
						let mut t355 = t354;
						loop {
							let t356: R<1> = R([vceqq_u32(x62[0], t1[0])]);
							let t357: R<1> = R([vandq_u32(vdupq_n_u32(if x63 < 6u32 { u32::MAX } else { 0 }), t356[0])]);
							t355 = R([vandq_u32(t355[0], t357[0])]);
							if !any(&t355) { break; }
							let t358: R<2>;
							let t359 = bits(&t355);
							if t359.count_ones() <= 2 {
								let mut t360 = [0u32; 32];
								let mut t361 = t359;
								while t361 != 0 {
									let j = t361.trailing_zeros() as usize;
									t361 &= t361 - 1;
									let t362 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x63));
									let t363: u64 = t362 as u64;
									t360[j] = t363 as u32;
									t360[16 + j] = (t363 >> 32) as u32;
								}
								t358 = core::mem::transmute::<[u32; 32], R<2>>(t360);
							} else {
								let t364 = i33c18fc931fb820f(l, lid0, t355, x1, 7u32.wrapping_add(x63));
								t358 = splat64(t364 as u64);
							}
							let t365 = ne64(t358, splat64(0i64 as u64));
							let t366: R<1> = R([vandq_u32(t355[0], t365[0])]);
							let mut t367: R<1> = t365;
							if any(&t366) {
								let t368: R<2>;
								let t369 = bits(&t366);
								if t369.count_ones() <= 2 {
									let mut t370 = [0u32; 32];
									let mut t371 = t369;
									while t371 != 0 {
										let j = t371.trailing_zeros() as usize;
										t371 &= t371 - 1;
										let t372 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x63));
										let t373: u64 = t372 as u64;
										t370[j] = t373 as u32;
										t370[16 + j] = (t373 >> 32) as u32;
									}
									t368 = core::mem::transmute::<[u32; 32], R<2>>(t370);
								} else {
									let t374 = i33c18fc931fb820f(l, lid0, t366, x1, 7u32.wrapping_add(x63));
									t368 = splat64(t374 as u64);
								}
								let t375 = eq64(t368, x48);
								t367 = R([vbslq_u32(t366[0], t375[0], t367[0])]);
							}
							let t376: R<1> = R([vandq_u32(t355[0], t367[0])]);
							{
								let t377 = splat(x63);
								x62 = R([vbslq_u32(t376[0], t377[0], x62[0])]);
							}
							let t378: R<1> = R([vandq_u32(t355[0], live[0])]);
							let t379 = x63;
							x63 = x63.wrapping_add(1u32);
						}
						let t380: R<1> = R([vceqq_u32(x62[0], t1[0])]);
						let t381: R<1> = R([vandq_u32(t354[0], t380[0])]);
						{
							let t382 = splat(7u32);
							res = R([vbslq_u32(t381[0], t382[0], res[0])]);
							live = R([vbicq_u32(live[0], t381[0])]);
						}
						let t383: R<1> = R([vandq_u32(t354[0], live[0])]);
						if any(&t383) {
							let t384: R<1> = R([vorrq_u32(x52[0], x53[0])]);
							let t385: R<1> = R([vandq_u32(t383[0], t384[0])]);
							{
								res = R([vbslq_u32(t385[0], t294[0], res[0])]);
								live = R([vbicq_u32(live[0], t385[0])]);
							}
							let t386: R<1> = R([vandq_u32(t383[0], live[0])]);
							if any(&t386) {
								x59 = R([vbslq_u32(t386[0], t294[0], x59[0])]);
								x60 = R([vbslq_u32(t386[0], x62[0], x60[0])]);
							}
						}
					}
					let t387: R<1> = R([vbicq_u32(t341[0], t353[0])]);
					if any(&t387) {
						let t388 = eq64(x47, x12);
						let t389: R<1> = R([vandq_u32(t387[0], t388[0])]);
						if any(&t389) {
							let t390: R<1> = R([vmvnq_u32(x50[0])]);
							let t391: R<1> = R([vandq_u32(t390[0], x52[0])]);
							let t392: R<1> = R([vandq_u32(t389[0], t391[0])]);
							{
								res = R([vbslq_u32(t392[0], t49[0], res[0])]);
								live = R([vbicq_u32(live[0], t392[0])]);
							}
							let t393: R<1> = R([vandq_u32(t389[0], live[0])]);
							if any(&t393) {
								let mut t394 = Z1;
								let t395: R<1> = R([vandq_u32(t393[0], x50[0])]);
								let t396: R<1> = R([vbicq_u32(t393[0], x50[0])]);
								{
									t394 = R([vbslq_u32(t395[0], t8[0], t394[0])]);
								}
								{
									t394 = R([vbslq_u32(t396[0], t49[0], t394[0])]);
								}
								x59 = R([vbslq_u32(t393[0], t394[0], x59[0])]);
								let t397: R<1> = R([vceqq_u32(x58[0], t1[0])]);
								let mut t398 = Z1;
								let t399: R<1> = R([vandq_u32(t393[0], t397[0])]);
								let t400: R<1> = R([vbicq_u32(t393[0], t397[0])]);
								{
									let t401 = splat(255u32);
									t398 = R([vbslq_u32(t399[0], t401[0], t398[0])]);
								}
								{
									t398 = R([vbslq_u32(t400[0], x58[0], t398[0])]);
								}
								x60 = R([vbslq_u32(t393[0], t398[0], x60[0])]);
								x61 = R([vbslq_u32(t393[0], t8[0], x61[0])]);
							}
						}
						let t402: R<1> = R([vbicq_u32(t387[0], t388[0])]);
						if any(&t402) {
							let t403: R<1> = R([vmvnq_u32(x10[0])]);
							let t404: R<1> = R([vandq_u32(x53[0], t403[0])]);
							let t405: R<1> = R([vmvnq_u32(x21[0])]);
							let t406: R<1> = R([vandq_u32(t404[0], t405[0])]);
							let t407: R<1> = R([vorrq_u32(x52[0], t406[0])]);
							let t408: R<1> = R([vbicq_u32(t402[0], t407[0])]);
							let mut t409: R<1> = t407;
							if any(&t408) {
								let t410: R<1> = R([vmvnq_u32(x10[0])]);
								let t411: R<1> = R([vandq_u32(t408[0], t410[0])]);
								let mut t412: R<1> = t410;
								if any(&t411) {
									let t413 = eq64(x48, x9);
									let t414: R<1> = R([vbicq_u32(t411[0], t413[0])]);
									let mut t415: R<1> = t413;
									if any(&t414) {
										let t416 = ia1123f684fd932c7(l, lid0, t414, x0, x48);
										t415 = R([vbslq_u32(t414[0], t416[0], t415[0])]);
									}
									t412 = R([vbslq_u32(t411[0], t415[0], t412[0])]);
								}
								t409 = R([vbslq_u32(t408[0], t412[0], t409[0])]);
							}
							x64 = t409;
							let t417: R<1> = R([vandq_u32(x64[0], x25[0])]);
							let t418: R<1> = R([vorrq_u32(x50[0], t417[0])]);
							let mut t419 = Z1;
							let t420: R<1> = R([vandq_u32(t402[0], t418[0])]);
							let t421: R<1> = R([vbicq_u32(t402[0], t418[0])]);
							{
								t419 = R([vbslq_u32(t420[0], t8[0], t419[0])]);
							}
							{
								let mut t422 = Z1;
								let t423: R<1> = R([vandq_u32(t421[0], x64[0])]);
								let t424: R<1> = R([vbicq_u32(t421[0], x64[0])]);
								{
									t422 = R([vbslq_u32(t423[0], t9[0], t422[0])]);
								}
								{
									let t425 = splat(3u32);
									t422 = R([vbslq_u32(t424[0], t425[0], t422[0])]);
								}
								t419 = R([vbslq_u32(t421[0], t422[0], t419[0])]);
							}
							x59 = R([vbslq_u32(t402[0], t419[0], x59[0])]);
							let t426: R<1> = R([vceqq_u32(x58[0], t1[0])]);
							let mut t427 = Z1;
							let t428: R<1> = R([vandq_u32(t402[0], t426[0])]);
							let t429: R<1> = R([vbicq_u32(t402[0], t426[0])]);
							{
								let t430 = splat(255u32);
								t427 = R([vbslq_u32(t428[0], t430[0], t427[0])]);
							}
							{
								t427 = R([vbslq_u32(t429[0], x58[0], t427[0])]);
							}
							x60 = R([vbslq_u32(t402[0], t427[0], x60[0])]);
						}
					}
					let t431: R<1> = R([vandq_u32(t341[0], live[0])]);
					if any(&t431) {
						x65 = t1;
						x66 = splat(255u32);
						let t432: R<1> = R([vceqq_u32(x59[0], t8[0])]);
						let t433: R<1> = R([vceqq_u32(x59[0], t9[0])]);
						let t434: R<1> = R([vorrq_u32(t432[0], t433[0])]);
						let t435: R<1> = R([vandq_u32(t431[0], t434[0])]);
						if any(&t435) {
							let t436: R<1> = R([vceqq_u32(x58[0], t1[0])]);
							let mut t437 = Z1;
							let t438: R<1> = R([vandq_u32(t435[0], t436[0])]);
							let t439: R<1> = R([vbicq_u32(t435[0], t436[0])]);
							{
								t437 = R([vbslq_u32(t438[0], t1[0], t437[0])]);
							}
							if any(&t439) {
								let t440: R<1>;
								let t441 = bits(&t439);
								if t441.count_ones() <= 2 {
									let t442 = core::mem::transmute::<R<1>, [u32; 16]>(x58);
									let mut t443 = [0u32; 16];
									let mut t444 = t441;
									while t444 != 0 {
										let j = t444.trailing_zeros() as usize;
										t444 &= t444 - 1;
										let t445 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t442[j]);
										t443[j] = t445;
									}
									t440 = core::mem::transmute::<[u32; 16], R<1>>(t443);
								} else {
									t440 = i353605ab1b6da8e1(l, lid0, t439, x58);
								}
								t437 = R([vbslq_u32(t439[0], t440[0], t437[0])]);
							}
							x67 = t437;
							x68 = t1;
							let t446: R<1> = R([vcneq_u32(x67[0], t1[0])]);
							let t447: R<1> = R([vandq_u32(t435[0], t446[0])]);
							if any(&t447) {
								x69 = i1ac46c522e7e2786(l, lid0, t447, x0, x7, x8, x45, x46, x67);
								let t448: R<1> = R([vcneq_u32(x69[0], t1[0])]);
								let t449: R<1> = R([vandq_u32(t447[0], t448[0])]);
								let mut t450: R<1> = t448;
								if any(&t449) {
									let t451 = cat_w(lo(x69), Z1);
									let t452 = i8fd512b52c413f74(l, lid0, t449, x0, x7, t451, &mut x70);
									let t453: R<1> = R([vceqq_u32(t452[0], t8[0])]);
									t450 = R([vbslq_u32(t449[0], t453[0], t450[0])]);
								}
								let t454: R<1> = R([vandq_u32(t447[0], t450[0])]);
								if any(&t454) {
									let t455: R<1>;
									let t456 = bits(&t454);
									if t456.count_ones() <= 2 {
										let t457 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t458 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
										let t459 = core::mem::transmute::<R<2>, [u32; 32]>(x70);
										let mut t460 = [0u32; 16];
										let mut t461 = t456;
										while t461 != 0 {
											let j = t461.trailing_zeros() as usize;
											t461 &= t461 - 1;
											let t462 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t457[j], t458[j], ((t459[16 + j] as u64) << 32 | t459[j] as u64) as i64);
											t460[j] = t462;
										}
										t455 = core::mem::transmute::<[u32; 16], R<1>>(t460);
									} else {
										t455 = ib4ba6d4e10d9f135(l, lid0, t454, x1, x4, x23, x70);
									}
									x71 = t455;
									let t463: R<1> = R([vcneq_u32(x71[0], t1[0])]);
									let t464: R<1> = R([vandq_u32(t454[0], t463[0])]);
									if any(&t464) {
										let t465: R<1> = R([vaddq_u32(x71[0], t8[0])]);
										let t466: R<1> = R([vmulq_u32(t49[0], t465[0])]);
										let t467: R<1> = R([vaddq_u32(x4[0], t466[0])]);
										let t468 = ix_on(t464, t467);
										x72 = ld_u32(x1 as *const u8, t468, 1);
										let t469: R<1>;
										let t470 = bits(&t464);
										if t470.count_ones() <= 2 {
											let t471 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
											let mut t472 = [0u32; 16];
											let mut t473 = t470;
											while t473 != 0 {
												let j = t473.trailing_zeros() as usize;
												t473 &= t473 - 1;
												let t474 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t471[j]);
												t472[j] = t474;
											}
											t469 = core::mem::transmute::<[u32; 16], R<1>>(t472);
										} else {
											t469 = i417e6678c131dda1(l, lid0, t464, x72);
										}
										let t475 = splat(6u32);
										let t476: R<1> = R([vcltq_u32(t469[0], t475[0])]);
										let t477: R<1> = R([vandq_u32(t464[0], t476[0])]);
										let mut t478: R<1> = t476;
										if any(&t477) {
											let t479: R<1>;
											let t480 = bits(&t477);
											if t480.count_ones() <= 2 {
												let t481 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
												let mut t482 = [0u32; 16];
												let mut t483 = t480;
												while t483 != 0 {
													let j = t483.trailing_zeros() as usize;
													t483 &= t483 - 1;
													let t484 = iacc2235152d60125(l, lid0, splat(u32::MAX), t481[j]);
													t482[j] = t484;
												}
												t479 = core::mem::transmute::<[u32; 16], R<1>>(t482);
											} else {
												t479 = i8befe95a94bef25a(l, lid0, t477, x72);
											}
											let t485: R<1>;
											let t486 = bits(&t477);
											if t486.count_ones() <= 2 {
												let t487 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
												let mut t488 = [0u32; 16];
												let mut t489 = t486;
												while t489 != 0 {
													let j = t489.trailing_zeros() as usize;
													t489 &= t489 - 1;
													let t490 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t487[j]);
													t488[j] = t490;
												}
												t485 = core::mem::transmute::<[u32; 16], R<1>>(t488);
											} else {
												t485 = i417e6678c131dda1(l, lid0, t477, x72);
											}
											let t491: R<1>;
											let t492 = bits(&t477);
											if t492.count_ones() <= 2 {
												let t493 = core::mem::transmute::<R<1>, [u32; 16]>(t485);
												let mut t494 = [0u32; 16];
												let mut t495 = t492;
												while t495 != 0 {
													let j = t495.trailing_zeros() as usize;
													t495 &= t495 - 1;
													let t496 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t493[j]);
													t494[j] = t496;
												}
												t491 = core::mem::transmute::<[u32; 16], R<1>>(t494);
											} else {
												t491 = i353605ab1b6da8e1(l, lid0, t477, t485);
											}
											let t497: R<1> = R([vceqq_u32(t479[0], t491[0])]);
											t478 = R([vbslq_u32(t477[0], t497[0], t478[0])]);
										}
										let t498: R<1> = R([vandq_u32(t464[0], t478[0])]);
										{
											x68 = R([vbslq_u32(t498[0], x72[0], x68[0])]);
										}
									}
								}
							}
							let t499: R<1> = R([vcneq_u32(x68[0], t1[0])]);
							let t500: R<1> = R([vandq_u32(t435[0], t499[0])]);
							{
								let t501: R<1>;
								let t502 = bits(&t500);
								if t502.count_ones() <= 2 {
									let t503 = core::mem::transmute::<R<1>, [u32; 16]>(x68);
									let mut t504 = [0u32; 16];
									let mut t505 = t502;
									while t505 != 0 {
										let j = t505.trailing_zeros() as usize;
										t505 &= t505 - 1;
										let t506 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t503[j]);
										t504[j] = t506;
									}
									t501 = core::mem::transmute::<[u32; 16], R<1>>(t504);
								} else {
									t501 = iede3aa064b7dd162(l, lid0, t500, x68);
								}
								x66 = R([vbslq_u32(t500[0], t501[0], x66[0])]);
							}
							let t507: R<1> = R([vbicq_u32(t435[0], t499[0])]);
							{
								let t508 = splat(6u32);
								let t509: R<1> = R([vceqq_u32(x58[0], t508[0])]);
								let t510: R<1> = R([vandq_u32(x10[0], t509[0])]);
								let t511: R<1> = R([vmvnq_u32(t510[0])]);
								let t512: R<1> = R([vorrq_u32(t511[0], x50[0])]);
								let t513: R<1> = R([vandq_u32(t507[0], t512[0])]);
								{
									x65 = R([vbslq_u32(t513[0], x24[0], x65[0])]);
									x66 = R([vbslq_u32(t513[0], x24[0], x66[0])]);
									let t514 = x24;
									x24 = R([vsubq_u32(x24[0], t513[0])]);
								}
							}
						}
						let t515: R<1> = R([vmulq_u32(t49[0], x23[0])]);
						let t516: R<1> = R([vaddq_u32(x4[0], t515[0])]);
						let t517 = words1(t516);
						stj_u32(t431, x59, |j| (x1 as *mut u8).add(t517[j] as usize * 1));
						let t518: R<1> = R([x48[0]]);
						let t519: R<1> = R([vaddq_u32(x23[0], t8[0])]);
						let t520: R<1> = R([vmulq_u32(t49[0], t519[0])]);
						let t521: R<1> = R([vaddq_u32(x4[0], t520[0])]);
						let t522 = words1(t521);
						stj_u32(t431, t518, |j| (x1 as *mut u8).add(t522[j] as usize * 1));
						let t523: R<1> = R([vaddq_u32(x23[0], t9[0])]);
						let t524: R<1> = R([vmulq_u32(t49[0], t523[0])]);
						let t525: R<1> = R([vaddq_u32(x4[0], t524[0])]);
						let t526 = words1(t525);
						stj_u32(t431, x49, |j| (x1 as *mut u8).add(t526[j] as usize * 1));
						let t527: R<1> = R([vshlq_u32(x51[0], vdupq_n_s32((8u32 & 31) as i32))]);
						let t528: R<1> = R([vorrq_u32(x60[0], t527[0])]);
						let t529: R<1> = R([vshlq_u32(x61[0], vdupq_n_s32((16u32 & 31) as i32))]);
						let t530: R<1> = R([vorrq_u32(t528[0], t529[0])]);
						let t531 = splat(3u32);
						let t532: R<1> = R([vaddq_u32(x23[0], t531[0])]);
						let t533: R<1> = R([vmulq_u32(t49[0], t532[0])]);
						let t534: R<1> = R([vaddq_u32(x4[0], t533[0])]);
						let t535 = words1(t534);
						stj_u32(t431, t530, |j| (x1 as *mut u8).add(t535[j] as usize * 1));
						let t536: R<1> = R([x45[0]]);
						let t537: R<1> = R([vaddq_u32(x23[0], t49[0])]);
						let t538: R<1> = R([vmulq_u32(t49[0], t537[0])]);
						let t539: R<1> = R([vaddq_u32(x4[0], t538[0])]);
						let t540 = words1(t539);
						stj_u32(t431, t536, |j| (x1 as *mut u8).add(t540[j] as usize * 1));
						let t541: R<1> = R([x46[0]]);
						let t542: R<1> = R([vaddq_u32(x23[0], t294[0])]);
						let t543: R<1> = R([vmulq_u32(t49[0], t542[0])]);
						let t544: R<1> = R([vaddq_u32(x4[0], t543[0])]);
						let t545 = words1(t544);
						stj_u32(t431, t541, |j| (x1 as *mut u8).add(t545[j] as usize * 1));
						let t546 = splat(6u32);
						let t547: R<1> = R([vaddq_u32(x23[0], t546[0])]);
						let t548: R<1> = R([vmulq_u32(t49[0], t547[0])]);
						let t549: R<1> = R([vaddq_u32(x4[0], t548[0])]);
						let t550 = words1(t549);
						stj_u32(t431, x65, |j| (x1 as *mut u8).add(t550[j] as usize * 1));
						x73 = t7;
						x74 = 0u32;
						let mut t551 = t431;
						loop {
							let t552 = splat(x74);
							let t553: R<1> = R([vcltq_u32(t552[0], x49[0])]);
							t551 = R([vandq_u32(t551[0], t553[0])]);
							if !any(&t551) { break; }
							let t554 = splat(x74);
							x75 = i1ac46c522e7e2786(l, lid0, t551, x0, x7, x8, x45, x46, t554);
							let t555 = cat_w(lo(x75), Z1);
							x77 = i8fd512b52c413f74(l, lid0, t551, x0, x7, t555, &mut x76);
							x78 = t7;
							let t556: R<1> = R([vaddq_u32(x23[0], t53[0])]);
							let t557 = splat(4u32.wrapping_mul(x74));
							x79 = R([vaddq_u32(t556[0], t557[0])]);
							let t558: R<1> = R([vmulq_u32(t49[0], x79[0])]);
							let t559: R<1> = R([vaddq_u32(x4[0], t558[0])]);
							let t560 = words1(t559);
							stj_u32(t551, t7, |j| (x1 as *mut u8).add(t560[j] as usize * 1));
							let t561: R<1> = R([vceqq_u32(x77[0], t8[0])]);
							let t562: R<1> = R([vandq_u32(t551[0], t561[0])]);
							if any(&t562) {
								let t563: R<1>;
								let t564 = bits(&t562);
								if t564.count_ones() <= 2 {
									let t565 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t566 = core::mem::transmute::<R<1>, [u32; 16]>(x79);
									let t567 = core::mem::transmute::<R<2>, [u32; 32]>(x76);
									let mut t568 = [0u32; 16];
									let mut t569 = t564;
									while t569 != 0 {
										let j = t569.trailing_zeros() as usize;
										t569 &= t569 - 1;
										let t570 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t565[j], t566[j], ((t567[16 + j] as u64) << 32 | t567[j] as u64) as i64);
										t568[j] = t570;
									}
									t563 = core::mem::transmute::<[u32; 16], R<1>>(t568);
								} else {
									t563 = ib4ba6d4e10d9f135(l, lid0, t562, x1, x4, x79, x76);
								}
								x80 = t563;
								let t571: R<1> = R([vcneq_u32(x80[0], t1[0])]);
								let t572: R<1> = R([vcgeq_u32(x80[0], x23[0])]);
								let t573: R<1> = R([vandq_u32(t571[0], t572[0])]);
								let t574: R<1> = R([vandq_u32(t562[0], t573[0])]);
								if any(&t574) {
									x77 = R([vbslq_u32(t574[0], t531[0], x77[0])]);
									let t575: R<1> = R([vaddq_u32(x80[0], t8[0])]);
									let t576: R<1> = R([vmulq_u32(t49[0], t575[0])]);
									let t577: R<1> = R([vaddq_u32(x4[0], t576[0])]);
									let t578 = ix_on(t574, t577);
									let t579 = ld_u32(x1 as *const u8, t578, 1);
									x78 = R([vbslq_u32(t574[0], t579[0], x78[0])]);
								}
								let t580: R<1> = R([vbicq_u32(t562[0], t573[0])]);
								if any(&t580) {
									let t581: R<1> = R([vcneq_u32(x80[0], t1[0])]);
									let t582: R<1> = R([vandq_u32(t580[0], t581[0])]);
									if any(&t582) {
										x77 = R([vbslq_u32(t582[0], t9[0], x77[0])]);
										let t583: R<1> = R([vaddq_u32(x80[0], t8[0])]);
										let t584: R<1> = R([vmulq_u32(t49[0], t583[0])]);
										let t585: R<1> = R([vaddq_u32(x4[0], t584[0])]);
										let t586 = ix_on(t582, t585);
										let t587 = ld_u32(x1 as *const u8, t586, 1);
										x78 = R([vbslq_u32(t582[0], t587[0], x78[0])]);
									}
									let t588: R<1> = R([vbicq_u32(t580[0], t581[0])]);
									{
										let t589: R<1> = R([vcneq_u32(x58[0], t1[0])]);
										let t590: R<1> = R([vandq_u32(x10[0], t589[0])]);
										let t591 = splat(if x74 == 0u32 { u32::MAX } else { 0 });
										let t592: R<1> = R([vandq_u32(t590[0], t591[0])]);
										let t593: R<1> = R([vandq_u32(t588[0], t592[0])]);
										{
											let t594: R<1>;
											let t595 = bits(&t593);
											if t595.count_ones() <= 2 {
												let mut t596 = [0u32; 16];
												let mut t597 = t595;
												while t597 != 0 {
													let j = t597.trailing_zeros() as usize;
													t597 &= t597 - 1;
													let t598 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t596[j] = t598;
												}
												t594 = core::mem::transmute::<[u32; 16], R<1>>(t596);
											} else {
												let t599 = ia74b283322bfa4b0(l, lid0, t593, 255u32, 255u32, 0u32);
												t594 = splat(t599);
											}
											x78 = R([vbslq_u32(t593[0], t594[0], x78[0])]);
										}
										let t600: R<1> = R([vbicq_u32(t588[0], t592[0])]);
										{
											let t601: R<1> = R([vceqq_u32(x58[0], t1[0])]);
											let mut t602 = Z1;
											let t603: R<1> = R([vandq_u32(t600[0], t601[0])]);
											let t604: R<1> = R([vbicq_u32(t600[0], t601[0])]);
											{
												let t605 = splat(254u32);
												t602 = R([vbslq_u32(t603[0], t605[0], t602[0])]);
											}
											{
												t602 = R([vbslq_u32(t604[0], x58[0], t602[0])]);
											}
											let t606: R<1>;
											let t607 = bits(&t600);
											if t607.count_ones() <= 2 {
												let t608 = core::mem::transmute::<R<1>, [u32; 16]>(x66);
												let t609 = core::mem::transmute::<R<1>, [u32; 16]>(t602);
												let mut t610 = [0u32; 16];
												let mut t611 = t607;
												while t611 != 0 {
													let j = t611.trailing_zeros() as usize;
													t611 &= t611 - 1;
													let t612 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t608[j], t609[j], x74);
													t610[j] = t612;
												}
												t606 = core::mem::transmute::<[u32; 16], R<1>>(t610);
											} else {
												t606 = i0ccbb6aa19eaf48c(l, lid0, t600, x66, t602, x74);
											}
											x78 = R([vbslq_u32(t600[0], t606[0], x78[0])]);
										}
									}
								}
							}
							let t613: R<1> = R([vceqq_u32(x77[0], t9[0])]);
							let t614: R<1> = R([vceqq_u32(x77[0], t49[0])]);
							let t615: R<1> = R([vorrq_u32(t613[0], t614[0])]);
							let t616: R<1> = R([vceqq_u32(x77[0], t294[0])]);
							let t617: R<1> = R([vorrq_u32(t615[0], t616[0])]);
							let t618: R<1> = R([vandq_u32(t551[0], t617[0])]);
							{
								let t619 = splat(1u32.wrapping_shl(x74 as u32));
								let t620: R<1> = R([vorrq_u32(x73[0], t619[0])]);
								x73 = R([vbslq_u32(t618[0], t620[0], x73[0])]);
							}
							let t621: R<1> = R([vmulq_u32(t49[0], x79[0])]);
							let t622: R<1> = R([vaddq_u32(x4[0], t621[0])]);
							let t623 = words1(t622);
							stj_u32(t551, x77, |j| (x1 as *mut u8).add(t623[j] as usize * 1));
							let t624: R<1> = R([vaddq_u32(x79[0], t8[0])]);
							let t625: R<1> = R([vmulq_u32(t49[0], t624[0])]);
							let t626: R<1> = R([vaddq_u32(x4[0], t625[0])]);
							let t627 = words1(t626);
							stj_u32(t551, x78, |j| (x1 as *mut u8).add(t627[j] as usize * 1));
							let t628: R<1> = R([x76[0]]);
							let t629: R<1> = R([vaddq_u32(x79[0], t9[0])]);
							let t630: R<1> = R([vmulq_u32(t49[0], t629[0])]);
							let t631: R<1> = R([vaddq_u32(x4[0], t630[0])]);
							let t632 = words1(t631);
							stj_u32(t551, t628, |j| (x1 as *mut u8).add(t632[j] as usize * 1));
							let t633 = shr64(x76, 32u64 as u32);
							let t634: R<1> = R([t633[0]]);
							let t635: R<1> = R([vaddq_u32(x79[0], t531[0])]);
							let t636: R<1> = R([vmulq_u32(t49[0], t635[0])]);
							let t637: R<1> = R([vaddq_u32(x4[0], t636[0])]);
							let t638 = words1(t637);
							stj_u32(t551, t634, |j| (x1 as *mut u8).add(t638[j] as usize * 1));
							let t639: R<1> = R([vandq_u32(t551[0], live[0])]);
							let t640 = x74;
							x74 = x74.wrapping_add(1u32);
						}
						let t641 = splat(7u32);
						let t642: R<1> = R([vaddq_u32(x23[0], t641[0])]);
						let t643: R<1> = R([vmulq_u32(t49[0], t642[0])]);
						let t644: R<1> = R([vaddq_u32(x4[0], t643[0])]);
						let t645 = words1(t644);
						stj_u32(t431, x73, |j| (x1 as *mut u8).add(t645[j] as usize * 1));
						let t646: R<1> = R([vmulq_u32(t49[0], x49[0])]);
						let t647: R<1> = R([vaddq_u32(t53[0], t646[0])]);
						let t648: R<1> = R([vaddq_u32(x23[0], t647[0])]);
						x23 = R([vbslq_u32(t431[0], t648[0], x23[0])]);
						let t649 = ne64(x47, x11);
						let t650: R<1> = R([vandq_u32(t431[0], t649[0])]);
						{
							let t651 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x25 = R([vbslq_u32(t650[0], t651[0], x25[0])]);
						}
					}
				}
				let t652: R<1> = R([vandq_u32(t210[0], live[0])]);
				let t653 = x35;
				x35 = x35.wrapping_add(1u32);
				t210 = R([vandq_u32(t210[0], live[0])]);
			}
			if any(&live) {
				let t654: R<1> = R([vandq_u32(live[0], x21[0])]);
				if any(&t654) {
					let t655: R<1> = R([vmulq_u32(t49[0], x23[0])]);
					let t656: R<1> = R([vaddq_u32(x4[0], t655[0])]);
					let t657 = words1(t656);
					stj_u32(t654, t53, |j| (x1 as *mut u8).add(t657[j] as usize * 1));
					let t658: R<1> = R([x9[0]]);
					let t659: R<1> = R([vaddq_u32(x23[0], t8[0])]);
					let t660: R<1> = R([vmulq_u32(t49[0], t659[0])]);
					let t661: R<1> = R([vaddq_u32(x4[0], t660[0])]);
					let t662 = words1(t661);
					stj_u32(t654, t658, |j| (x1 as *mut u8).add(t662[j] as usize * 1));
					let t663: R<1> = R([vaddq_u32(x23[0], t9[0])]);
					let t664: R<1> = R([vmulq_u32(t49[0], t663[0])]);
					let t665: R<1> = R([vaddq_u32(x4[0], t664[0])]);
					let t666 = words1(t665);
					stj_u32(t654, t7, |j| (x1 as *mut u8).add(t666[j] as usize * 1));
					let t667 = splat(3u32);
					let t668: R<1> = R([vaddq_u32(x23[0], t667[0])]);
					let t669: R<1> = R([vmulq_u32(t49[0], t668[0])]);
					let t670: R<1> = R([vaddq_u32(x4[0], t669[0])]);
					let t671 = splat(255u32);
					let t672 = words1(t670);
					stj_u32(t654, t671, |j| (x1 as *mut u8).add(t672[j] as usize * 1));
					let t673: R<1> = R([vaddq_u32(x23[0], t49[0])]);
					let t674: R<1> = R([vmulq_u32(t49[0], t673[0])]);
					let t675: R<1> = R([vaddq_u32(x4[0], t674[0])]);
					let t676 = words1(t675);
					stj_u32(t654, t1, |j| (x1 as *mut u8).add(t676[j] as usize * 1));
					let t677 = splat(5u32);
					let t678: R<1> = R([vaddq_u32(x23[0], t677[0])]);
					let t679: R<1> = R([vmulq_u32(t49[0], t678[0])]);
					let t680: R<1> = R([vaddq_u32(x4[0], t679[0])]);
					let t681 = words1(t680);
					stj_u32(t654, t1, |j| (x1 as *mut u8).add(t681[j] as usize * 1));
					let t682 = splat(6u32);
					let t683: R<1> = R([vaddq_u32(x23[0], t682[0])]);
					let t684: R<1> = R([vmulq_u32(t49[0], t683[0])]);
					let t685: R<1> = R([vaddq_u32(x4[0], t684[0])]);
					let t686 = words1(t685);
					stj_u32(t654, t1, |j| (x1 as *mut u8).add(t686[j] as usize * 1));
					let t687 = splat(7u32);
					let t688: R<1> = R([vaddq_u32(x23[0], t687[0])]);
					let t689: R<1> = R([vmulq_u32(t49[0], t688[0])]);
					let t690: R<1> = R([vaddq_u32(x4[0], t689[0])]);
					let t691 = words1(t690);
					stj_u32(t654, t7, |j| (x1 as *mut u8).add(t691[j] as usize * 1));
					let t692: R<1> = R([vaddq_u32(x4[0], t79[0])]);
					let t693 = words1(t692);
					stj_u32(t654, x24, |j| (x1 as *mut u8).add(t693[j] as usize * 1));
					res = R([vbslq_u32(t654[0], t7[0], res[0])]);
					live = R([vbicq_u32(live[0], t654[0])]);
				}
				if any(&live) {
					let t694: R<1> = R([vmulq_u32(t49[0], x23[0])]);
					let t695: R<1> = R([vaddq_u32(x4[0], t694[0])]);
					let t696 = splat(6u32);
					let t697 = words1(t695);
					stj_u32(live, t696, |j| (x1 as *mut u8).add(t697[j] as usize * 1));
					let t698: R<1> = R([x9[0]]);
					let t699: R<1> = R([vaddq_u32(x23[0], t8[0])]);
					let t700: R<1> = R([vmulq_u32(t49[0], t699[0])]);
					let t701: R<1> = R([vaddq_u32(x4[0], t700[0])]);
					let t702 = words1(t701);
					stj_u32(live, t698, |j| (x1 as *mut u8).add(t702[j] as usize * 1));
					let t703: R<1> = R([vaddq_u32(x23[0], t9[0])]);
					let t704: R<1> = R([vmulq_u32(t49[0], t703[0])]);
					let t705: R<1> = R([vaddq_u32(x4[0], t704[0])]);
					let t706 = words1(t705);
					stj_u32(live, x22, |j| (x1 as *mut u8).add(t706[j] as usize * 1));
					let t707 = splat(3u32);
					let t708: R<1> = R([vaddq_u32(x23[0], t707[0])]);
					let t709: R<1> = R([vmulq_u32(t49[0], t708[0])]);
					let t710: R<1> = R([vaddq_u32(x4[0], t709[0])]);
					let t711 = splat(255u32);
					let t712 = words1(t710);
					stj_u32(live, t711, |j| (x1 as *mut u8).add(t712[j] as usize * 1));
					let t713: R<1> = R([vaddq_u32(x23[0], t49[0])]);
					let t714: R<1> = R([vmulq_u32(t49[0], t713[0])]);
					let t715: R<1> = R([vaddq_u32(x4[0], t714[0])]);
					let t716 = words1(t715);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t716[j] as usize * 1));
					let t717 = splat(5u32);
					let t718: R<1> = R([vaddq_u32(x23[0], t717[0])]);
					let t719: R<1> = R([vmulq_u32(t49[0], t718[0])]);
					let t720: R<1> = R([vaddq_u32(x4[0], t719[0])]);
					let t721 = words1(t720);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t721[j] as usize * 1));
					let t722: R<1> = R([vaddq_u32(x23[0], t696[0])]);
					let t723: R<1> = R([vmulq_u32(t49[0], t722[0])]);
					let t724: R<1> = R([vaddq_u32(x4[0], t723[0])]);
					let t725 = words1(t724);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t725[j] as usize * 1));
					x81 = t7;
					x82 = 0u32;
					let mut t726 = live;
					loop {
						let t727 = splat(x82);
						let t728: R<1> = R([vcltq_u32(t727[0], x22[0])]);
						t726 = R([vandq_u32(t726[0], t728[0])]);
						if !any(&t726) { break; }
						let t729 = splat64(((-1i32) as i64) as u64);
						let t730 = splat64(((-1i32) as i64) as u64);
						let t731 = splat(x82);
						x83 = i1ac46c522e7e2786(l, lid0, t726, x0, x7, x8, t729, t730, t731);
						let t732: R<1> = R([vceqq_u32(x83[0], t1[0])]);
						let t733: R<1> = R([vandq_u32(t726[0], t732[0])]);
						{
							res = R([vbslq_u32(t733[0], t53[0], res[0])]);
							live = R([vbicq_u32(live[0], t733[0])]);
						}
						let t734: R<1> = R([vandq_u32(t726[0], live[0])]);
						if any(&t734) {
							let t735 = cat_w(lo(x83), Z1);
							x85 = i8fd512b52c413f74(l, lid0, t734, x0, x7, t735, &mut x84);
							x86 = t7;
							let t736: R<1> = R([vaddq_u32(x23[0], t53[0])]);
							let t737 = splat(4u32.wrapping_mul(x82));
							x87 = R([vaddq_u32(t736[0], t737[0])]);
							let t738: R<1> = R([vceqq_u32(x85[0], t8[0])]);
							let t739: R<1> = R([vandq_u32(t734[0], t738[0])]);
							if any(&t739) {
								let t740: R<1>;
								let t741 = bits(&t739);
								if t741.count_ones() <= 2 {
									let t742 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t743 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
									let t744 = core::mem::transmute::<R<2>, [u32; 32]>(x84);
									let mut t745 = [0u32; 16];
									let mut t746 = t741;
									while t746 != 0 {
										let j = t746.trailing_zeros() as usize;
										t746 &= t746 - 1;
										let t747 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t742[j], t743[j], ((t744[16 + j] as u64) << 32 | t744[j] as u64) as i64);
										t745[j] = t747;
									}
									t740 = core::mem::transmute::<[u32; 16], R<1>>(t745);
								} else {
									t740 = ib4ba6d4e10d9f135(l, lid0, t739, x1, x4, x23, x84);
								}
								x88 = t740;
								let t748: R<1> = R([vceqq_u32(x88[0], t1[0])]);
								let t749: R<1> = R([vandq_u32(t739[0], t748[0])]);
								{
									res = R([vbslq_u32(t749[0], t696[0], res[0])]);
									live = R([vbicq_u32(live[0], t749[0])]);
								}
								let t750: R<1> = R([vandq_u32(t739[0], live[0])]);
								if any(&t750) {
									x85 = R([vbslq_u32(t750[0], t9[0], x85[0])]);
									let t751: R<1> = R([vaddq_u32(x88[0], t8[0])]);
									let t752: R<1> = R([vmulq_u32(t49[0], t751[0])]);
									let t753: R<1> = R([vaddq_u32(x4[0], t752[0])]);
									let t754 = ix_on(t750, t753);
									let t755 = ld_u32(x1 as *const u8, t754, 1);
									x86 = R([vbslq_u32(t750[0], t755[0], x86[0])]);
								}
							}
							let t756: R<1> = R([vbicq_u32(t734[0], t738[0])]);
							if any(&t756) {
								let t757: R<1> = R([vceqq_u32(x85[0], t696[0])]);
								let t758: R<1> = R([vandq_u32(t756[0], t757[0])]);
								{
									res = R([vbslq_u32(t758[0], t696[0], res[0])]);
									live = R([vbicq_u32(live[0], t758[0])]);
								}
								let t759: R<1> = R([vbicq_u32(t756[0], t757[0])]);
								if any(&t759) {
									let t760: R<1> = R([vceqq_u32(x85[0], t7[0])]);
									let t761: R<1> = R([vandq_u32(t759[0], t760[0])]);
									{
										res = R([vbslq_u32(t761[0], t53[0], res[0])]);
										live = R([vbicq_u32(live[0], t761[0])]);
									}
								}
							}
							let t762: R<1> = R([vandq_u32(t734[0], live[0])]);
							if any(&t762) {
								let t763 = splat(1u32.wrapping_shl(x82 as u32));
								let t764: R<1> = R([vorrq_u32(x81[0], t763[0])]);
								x81 = R([vbslq_u32(t762[0], t764[0], x81[0])]);
								let t765: R<1> = R([vmulq_u32(t49[0], x87[0])]);
								let t766: R<1> = R([vaddq_u32(x4[0], t765[0])]);
								let t767 = words1(t766);
								stj_u32(t762, x85, |j| (x1 as *mut u8).add(t767[j] as usize * 1));
								let t768: R<1> = R([vaddq_u32(x87[0], t8[0])]);
								let t769: R<1> = R([vmulq_u32(t49[0], t768[0])]);
								let t770: R<1> = R([vaddq_u32(x4[0], t769[0])]);
								let t771 = words1(t770);
								stj_u32(t762, x86, |j| (x1 as *mut u8).add(t771[j] as usize * 1));
								let t772: R<1> = R([x84[0]]);
								let t773: R<1> = R([vaddq_u32(x87[0], t9[0])]);
								let t774: R<1> = R([vmulq_u32(t49[0], t773[0])]);
								let t775: R<1> = R([vaddq_u32(x4[0], t774[0])]);
								let t776 = words1(t775);
								stj_u32(t762, t772, |j| (x1 as *mut u8).add(t776[j] as usize * 1));
								let t777 = shr64(x84, 32u64 as u32);
								let t778: R<1> = R([t777[0]]);
								let t779: R<1> = R([vaddq_u32(x87[0], t707[0])]);
								let t780: R<1> = R([vmulq_u32(t49[0], t779[0])]);
								let t781: R<1> = R([vaddq_u32(x4[0], t780[0])]);
								let t782 = words1(t781);
								stj_u32(t762, t778, |j| (x1 as *mut u8).add(t782[j] as usize * 1));
							}
						}
						let t783: R<1> = R([vandq_u32(t726[0], live[0])]);
						let t784 = x82;
						x82 = x82.wrapping_add(1u32);
						t726 = R([vandq_u32(t726[0], live[0])]);
					}
					if any(&live) {
						let t785 = splat(7u32);
						let t786: R<1> = R([vaddq_u32(x23[0], t785[0])]);
						let t787: R<1> = R([vmulq_u32(t49[0], t786[0])]);
						let t788: R<1> = R([vaddq_u32(x4[0], t787[0])]);
						let t789 = words1(t788);
						stj_u32(live, x81, |j| (x1 as *mut u8).add(t789[j] as usize * 1));
						let t790: R<1> = R([vaddq_u32(x4[0], t79[0])]);
						let t791 = words1(t790);
						stj_u32(live, x24, |j| (x1 as *mut u8).add(t791[j] as usize * 1));
						res = R([vbslq_u32(live[0], t7[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `anti_rows_anti_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i361983a813197899(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3634710536d86c54(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(24u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(8u64);
	let t3 = lda_u64(t2, live);
	let t4 = x0 + splat64(32u64);
	let t5 = ia1c8b69b0997968e(l, lid0, live, t3, t4, x1);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(336u32);
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([t9[0]]);
	let t11 = t1 + cat_w(t10, Z1);
	res = lda_u32(t11, live);
	return res;
}

/// `text_same`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36820b1b0a56eeda(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i20edf5d9b3b76f07(l, lid0, live, x0b, x0i);
	let t1 = i20edf5d9b3b76f07(l, lid0, live, x1b, x1i);
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t9 = i2f52beb2f64fcf7d(l, lid0, splat(u32::MAX), t8);
				t6[j] = t9 as u32;
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			t4 = ibf68f923947205a2(l, lid0, t2, t0.as_ptr() as *const u8, 0u32);
		}
		x4 = t4;
		let t10: R<1>;
		let t11 = bits(&t2);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 16];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14: *const u8 = ((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t15 = i2f52beb2f64fcf7d(l, lid0, splat(u32::MAX), t14);
				t12[j] = t15 as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			t10 = ibf68f923947205a2(l, lid0, t2, t1.as_ptr() as *const u8, 0u32);
		}
		x5 = t10;
		let t16: R<1> = R([vcneq_u32(x4[0], x5[0])]);
		let t17: R<1> = R([vandq_u32(t2[0], t16[0])]);
		{
			let t18 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t17[0], t18[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t19: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t19) {
			let t20 = splat(0i32 as u32);
			let t21: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x4[0]), vreinterpretq_s32_u32(t20[0]))]);
			let t22: R<1> = R([vandq_u32(t19[0], t21[0])]);
			{
				let t23 = splat((-1i32) as u32);
				let t24: R<1> = R([vceqq_u32(x4[0], t23[0])]);
				res = R([vbslq_u32(t22[0], t24[0], res[0])]);
				live = R([vbicq_u32(live[0], t22[0])]);
			}
		}
		let t25: R<1> = R([vandq_u32(t2[0], live[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	res
}

/// `shape_ix_kind`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i369924d78e255c9f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `state_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36cda4196f0d0a2c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = Z1;
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	if any(&t4) {
		let t6 = ie8835a0165756e3e(l, lid0, t4, x0, x1);
		let t7 = iota(0u32);
		let t8 = ix_on(t4, t7);
		let t9 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		t2 = R([vbslq_u32(t4[0], t9[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `enc_bits`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36ce1f07c91d220a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i61797481f6227663(l, lid0, live, x0);
	let t1 = splat(64u32);
	res = R([vsubq_u32(t1[0], t0[0])]);
	return res;
}

