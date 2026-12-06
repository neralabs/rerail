//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_enckeys_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a3d8a2070828d12(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i56621dd61f351bb8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i56621dd61f351bb8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_group_add_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a52a6466509979c(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x12: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x11 = Z1;
	let [mut x10, mut x13] = [Z2; 2];
	let mut live = splat(u32::MAX);
	x6 = i089732c819d78a5d(l, lid0, splat(u32::MAX), x1);
	x7 = 0u32;
	loop {
		if !(x7 < x6) { break; }
		x8 = x3.wrapping_add(x7);
		x9 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
		let t0 = iota(x8);
		let t1 = splat(x6);
		let t2: R<1> = R([vcltq_u32(t0[0], t1[0])]);
		let mut t3 = Z2;
		let t4: R<1> = R([vmvnq_u32(t2[0])]);
		if any(&t2) {
			let t5 = splat(x2);
			let t6 = i53a66157b2824fb0(l, lid0, t2, x1, t0, t5);
			t3 = R(core::array::from_fn(|r| vbslq_u32(t2[0], t6[r], t3[r])));
		}
		{
			let t7 = splat64(0i64 as u64);
			t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], t3[r])));
		}
		x10 = t3;
		let mut t8 = splat(if x9 == 3u32 { u32::MAX } else { 0 });
		if !(((x9) == (3u32))) {
			let mut t9 = splat(if x9 == 1u32 { u32::MAX } else { 0 });
			if (((x9) == (1u32))) {
				let t10 = splat(x6);
				let t11: R<1> = R([vcgeq_u32(t0[0], t10[0])]);
				let t12: R<1> = R([vmvnq_u32(t11[0])]);
				let mut t13: R<1> = t11;
				if any(&t12) {
					let t14: R<1>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
						let mut t17 = [0u32; 16];
						let mut t18 = t15;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19 = i59dd0bb06de017a5(l, lid0, splat(u32::MAX), x0, ((t16[16 + j] as u64) << 32 | t16[j] as u64) as i64);
							t17[j] = t19;
						}
						t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					} else {
						t14 = ifc23fee657993e91(l, lid0, t12, x0, x10);
					}
					let t20 = splat(4294967295u32);
					let t21: R<1> = R([vcneq_u32(t14[0], t20[0])]);
					t13 = R([vbslq_u32(t12[0], t21[0], t13[0])]);
				}
				t9 = t13;
			}
			t8 = t9;
		}
		x11 = t8;
		let mut t22 = Z1;
		let t23: R<1> = R([vmvnq_u32(x11[0])]);
		{
			let t24 = splat(1u32);
			t22 = R([vbslq_u32(x11[0], t24[0], t22[0])]);
		}
		{
			let t25 = Z1;
			t22 = R([vbslq_u32(t23[0], t25[0], t22[0])]);
		}
		let t26 = i84c8f47fe652d41b(l, lid0, splat(u32::MAX), t22, x3, x4, arg8);
		let t27 = splat(t26);
		let t28 = i1f7bb67239c20698(l, lid0, splat(u32::MAX), t27, x3, arg8);
		x12 = t28 != 0u32;
		if x12 {
			let t29 = splat(x6);
			let t30: R<1> = R([vcltq_u32(t0[0], t29[0])]);
			let mut t31 = Z2;
			let t32: R<1> = R([vmvnq_u32(t30[0])]);
			if any(&t30) {
				let t33 = i67a33d1755c73771(l, lid0, t30, x0, x10);
				t31 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t33[r], t31[r])));
			}
			{
				let t34 = splat64(0u64);
				t31 = R(core::array::from_fn(|r| vbslq_u32(t32[0], t34[r], t31[r])));
			}
			x13 = t31;
			let t35 = splat(65535u32);
			let t36: R<1> = R([vandq_u32(x13[0], t35[0])]);
			x14 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t36, x3, x4, arg8);
			let t37 = shr64(x13, 16u64 as u32);
			let t38: R<1> = R([t37[0]]);
			x15 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t38, x3, x4, arg8);
			let t39 = eq64(x13, splat64(1u64));
			let mut t40 = Z1;
			let t41: R<1> = R([vmvnq_u32(t39[0])]);
			{
				let t42 = splat(1u32);
				t40 = R([vbslq_u32(t39[0], t42[0], t40[0])]);
			}
			{
				let t43 = Z1;
				t40 = R([vbslq_u32(t41[0], t43[0], t40[0])]);
			}
			x16 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t40, x3, x4, arg8);
			if (((x3) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x3) as u64) || ((0u32) as u64) > ((x3) as u64 + 15))) {
			} else {
				let t44 = iota(x3);
				let t45 = Z1;
				let t46: R<1> = R([vceqq_u32(t44[0], t45[0])]);
				let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
				{
					let t48: u32;
					if (((x6).wrapping_sub(x7)) < (x4)) {
						t48 = x6.wrapping_sub(x7);
					} else {
						t48 = x4;
					}
					if any(&t47) { (x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(t48 as u64)); }
					if ((x9) == (1u32)) {
						if any(&t47) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add((x14 as u64).wrapping_add((x15 as u64).wrapping_shl(16u64 as u32)))); }
						if any(&t47) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(x16 as u64)); }
					}
				}
			}
		} else {
			let t49 = iota(x3);
			let t50 = Z1;
			let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
			if any(&t51) {
				let t52: u32;
				if (((x6).wrapping_sub(x7)) < (x4)) {
					t52 = x6;
				} else {
					t52 = x7.wrapping_add(x4);
				}
				i4c61aa3c7d0f9cf3(l, lid0, t51, x0, x1, x2, x7, t52);
			}
		}
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x7 = x7.wrapping_add(x4);
	}
}

/// `delta_wide_grid`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a5db54fa690bdfb(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	x2 = i17446045e25d06db(l, lid0, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < (x1.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add((arg5.wrapping_add((x4.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(137u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add((x1.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `wv_mode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a647a08e195b331(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x9, mut x10] = [Z1; 2];
	let [mut x11, mut x12] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x6 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), x0, x5);
	x7 = i3c46e1469933f40d(l, lid0, splat(u32::MAX), x1);
	x8 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), x5, 0u32);
	let t0 = id042711a209e12bd(l, lid0, splat(u32::MAX), x0, x8);
	let mut t1 = splat(if t0 { u32::MAX } else { 0 });
	if (t0) {
		let t2 = id7b4707d6e466f21(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, x8);
		t1 = ne64(t2, splat64(x2 as u64));
	}
	{
		let t3 = splat64(0u64.wrapping_shl(32u64 as u32));
		res = R(core::array::from_fn(|r| vbslq_u32(t1[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		if ((x6) == (6u32)) {
			let t4 = splat64(1u64.wrapping_shl(32u64 as u32));
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t4[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
		if any(&live) {
			let t5: u32;
			if ((x6) == (2u32)) {
				t5 = 3u32;
			} else {
				let t6: u32;
				if ((x6) == (3u32)) {
					t6 = 2u32;
				} else {
					t6 = 1u32;
				}
				t5 = t6;
			}
			let t7: R<1>;
			let t8 = bits(&live);
			if t8.count_ones() <= 2 {
				let mut t9 = [0u32; 16];
				let mut t10 = t8;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), x5, t5);
					t9[j] = t11;
				}
				t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
			} else {
				let t12 = ifc74e0efb45e3bd0(l, lid0, live, x5, t5);
				t7 = splat(t12);
			}
			x9 = t7;
			let t13: R<1>;
			let t14 = bits(&live);
			if t14.count_ones() <= 2 {
				let mut t15 = [0u32; 16];
				let mut t16 = t14;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), x5, 1u32);
					t15[j] = t17;
				}
				t13 = core::mem::transmute::<[u32; 16], R<1>>(t15);
			} else {
				let t18 = ifc74e0efb45e3bd0(l, lid0, live, x5, 1u32);
				t13 = splat(t18);
			}
			x10 = t13;
			let t19: R<1>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let mut t22 = [0u32; 16];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = id042711a209e12bd(l, lid0, splat(u32::MAX), x0, t21[j]);
					t22[j] = if t24 { u32::MAX } else { 0 };
				}
				t19 = core::mem::transmute::<[u32; 16], R<1>>(t22);
			} else {
				let t25 = splat64(x0 as usize as u64);
				t19 = i8923314ba697ade8(l, lid0, live, t25, x9);
			}
			let t26: R<1> = R([vandq_u32(live[0], t19[0])]);
			if any(&t26) {
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t30 = [0u32; 32];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32 = id7b4707d6e466f21(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t29[j]);
						t30[j] = vgetq_lane_u32::<0>(t32[0]);
						t30[16 + j] = vgetq_lane_u32::<0>(t32[1]);
					}
					t27 = core::mem::transmute::<[u32; 32], R<2>>(t30);
				} else {
					let t33 = splat64(x1 as usize as u64);
					let t34 = splat64(x2 as u64);
					let t35 = splat(x4);
					t27 = ief1e9cfecdeff0d7(l, lid0, t26, x0, t33, t34, x3, t35, x9);
				}
				x11 = t27;
				let t36 = lt64s(x11, splat64(0i64 as u64));
				let t37 = ge64s(x11, splat64((x7 as i64) as u64));
				let t38: R<1> = R([vorrq_u32(t36[0], t37[0])]);
				let t39: R<1> = R([vandq_u32(t26[0], t38[0])]);
				{
					let t40 = splat64(0u64.wrapping_shl(32u64 as u32));
					res = R(core::array::from_fn(|r| vbslq_u32(t39[0], t40[r], res[r])));
					live = R([vbicq_u32(live[0], t39[0])]);
				}
				let t41: R<1> = R([vandq_u32(t26[0], live[0])]);
				if any(&t41) {
					let t42 = splat64(1u64.wrapping_shl(32u64 as u32)) | x11;
					res = R(core::array::from_fn(|r| vbslq_u32(t41[0], t42[r], res[r])));
					live = R([vbicq_u32(live[0], t41[0])]);
				}
			}
			if any(&live) {
				let mut t43: bool = x6 == 2u32;
				if !t43 {
					t43 = x6 == 3u32;
				}
				let mut t44 = splat(if t43 { u32::MAX } else { 0 });
				if (t43) {
					let t45: R<1>;
					let t46 = bits(&live);
					if t46.count_ones() <= 2 {
						let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
						let mut t48 = [0u32; 16];
						let mut t49 = t46;
						while t49 != 0 {
							let j = t49.trailing_zeros() as usize;
							t49 &= t49 - 1;
							let t50 = id042711a209e12bd(l, lid0, splat(u32::MAX), x0, t47[j]);
							t48[j] = if t50 { u32::MAX } else { 0 };
						}
						t45 = core::mem::transmute::<[u32; 16], R<1>>(t48);
					} else {
						let t51 = splat64(x0 as usize as u64);
						t45 = i8923314ba697ade8(l, lid0, live, t51, x10);
					}
					t44 = t45;
				}
				let t52: R<1> = R([vandq_u32(live[0], t44[0])]);
				if any(&t52) {
					let t53: R<2>;
					let t54 = bits(&t52);
					if t54.count_ones() <= 2 {
						let t55 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
						let mut t56 = [0u32; 32];
						let mut t57 = t54;
						while t57 != 0 {
							let j = t57.trailing_zeros() as usize;
							t57 &= t57 - 1;
							let t58 = id7b4707d6e466f21(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t55[j]);
							t56[j] = vgetq_lane_u32::<0>(t58[0]);
							t56[16 + j] = vgetq_lane_u32::<0>(t58[1]);
						}
						t53 = core::mem::transmute::<[u32; 32], R<2>>(t56);
					} else {
						let t59 = splat64(x1 as usize as u64);
						let t60 = splat64(x2 as u64);
						let t61 = splat(x4);
						t53 = ief1e9cfecdeff0d7(l, lid0, t52, x0, t59, t60, x3, t61, x10);
					}
					x12 = t53;
					let t62 = lt64s(x12, splat64(0i64 as u64));
					let t63 = ge64s(x12, splat64((x7 as i64) as u64));
					let t64: R<1> = R([vorrq_u32(t62[0], t63[0])]);
					let t65: R<1> = R([vandq_u32(t52[0], t64[0])]);
					{
						let t66 = splat64(0u64.wrapping_shl(32u64 as u32));
						res = R(core::array::from_fn(|r| vbslq_u32(t65[0], t66[r], res[r])));
						live = R([vbicq_u32(live[0], t65[0])]);
					}
					let t67: R<1> = R([vandq_u32(t52[0], live[0])]);
					if any(&t67) {
						let t68 = splat64(2u64.wrapping_shl(32u64 as u32)) | x12;
						res = R(core::array::from_fn(|r| vbslq_u32(t67[0], t68[r], res[r])));
						live = R([vbicq_u32(live[0], t67[0])]);
					}
				}
				if any(&live) {
					let t69: u32;
					if ((x7) == (0u32)) {
						t69 = 0u32;
					} else {
						t69 = 3u32;
					}
					let t70 = splat64((t69 as u64).wrapping_shl(32u64 as u32));
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t70[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `ch_record_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a6b70fdfd1d45aa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<2>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x2[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(168u32.wrapping_mul(x4));
		let t4: R<1> = R([vaddq_u32(x1[0], t3[0])]);
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t8 = core::mem::transmute::<R<1>, [u32; 16]>(t4);
			let mut t9 = [0u32; 32];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ic749f2aafec7a6e5(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j]);
				let t12: u64 = t11 as u64;
				t9[j] = t12 as u32;
				t9[16 + j] = (t12 >> 32) as u32;
			}
			t5 = core::mem::transmute::<[u32; 32], R<2>>(t9);
		} else {
			t5 = i8349fdfae9a40bd4(l, lid0, t0, x0, t4);
		}
		let t13 = eq64(t5, x3);
		let t14: R<1> = R([vandq_u32(t0[0], t13[0])]);
		{
			let t15 = splat(168u32.wrapping_mul(x4));
			let t16: R<1> = R([vaddq_u32(x1[0], t15[0])]);
			res = R([vbslq_u32(t14[0], t16[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t19 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t19[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a6b9dccd7edd325(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 80);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = i81ec57fa4bfb0930(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
			let mut t12 = [0u32; 32];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[16 + j] as u64) << 32 | t10[j] as u64, (t11[16 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t8 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = i9746db4fcee249a6(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t8[r], x3[r])));
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t28[0], x6[0])]);
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let t31: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t32: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<1>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
			let mut t38 = [0u32; 16];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t37[16 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
		} else {
			t35 = i37864869d0862691(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z1;
		let t42: R<1> = R([vceqq_u32(x8[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(t29[0], t42[0])]);
		{
			let t44 = splat(0i32 as u32);
			res = R([vbslq_u32(t43[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		let t45: R<1> = R([vandq_u32(t29[0], live[0])]);
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 80);
				let t50 = splat(x10);
				let t51: R<1> = R([vcltq_u32(t50[0], t49[0])]);
				let t52: R<1> = R([vandq_u32(t51[0], x9[0])]);
				t46 = R([vandq_u32(t46[0], t52[0])]);
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56: R<1> = R([vsubq_u32(x8[0], t55[0])]);
				let t57: R<2>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t54);
					let t60 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
					let mut t61 = [0u32; 32];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[16 + j] = (t64 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 32], R<2>>(t61);
				} else {
					let t65 = splat(x10);
					t57 = ida10d64194e4ab8c(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = i81ec57fa4bfb0930(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = R([vbslq_u32(t46[0], t68[0], x9[0])]);
				let t69: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71: R<1> = R([vandq_u32(t45[0], x9[0])]);
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<1>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<2>, [u32; 32]>(t73);
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t78 = [0u32; 16];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t76[16 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = core::mem::transmute::<[u32; 16], R<1>>(t78);
				} else {
					t74 = icf1759c879d72208(l, lid0, t71, t73, x7);
				}
				res = R([vbslq_u32(t71[0], t74[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
		}
		let t81: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t82 = splat(1u32);
		let t83: R<1> = R([vaddq_u32(x7[0], t82[0])]);
		x7 = R([vandq_u32(t83[0], x6[0])]);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	res
}

/// `consolidate_open_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a736af0189a1ff8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sk_counter_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a9a5e70d8177ca8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: i64) {
	let mut x3 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ie2ce9d5c0b08a4d6(l, lid0, live, x1);
	let t0 = ix_on(live, x3);
	let t1 = x0.wrapping_add(336usize) as *const u32;
	let mut t2 = Z1;
	let t3 = words1(t0);
	t2 = ldj_u32(|j| t1.add(t3[j] as usize) as *const u8);
	let t4 = i8fa391c66739d81b(l, lid0, live, x1);
	let t5 = splat(x2 as u32);
	let t6: R<1> = R([vmulq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vaddq_u32(t2[0], t6[0])]);
	let t8 = words1(x3);
	stj_u32(live, t7, |j| (x0.wrapping_add(336usize) as *mut u32).add(t8[j] as usize) as *mut u8);
}

/// `xt_full`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8aac5f208faec6ea(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<1>, x5: *const u8, x6: R<1>, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: R<1>) -> [[u8; 120]; 16] {
	let mut x12 = [[0u8; 120]; 16];
	let mut live = k;
	let mut res: [[u8; 120]; 16] = [[0u8; 120]; 16];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 120));
	let t2 = words1(t0);
	stj_u64(live, x1, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 120));
	let t3 = words1(t0);
	stj_u64(live, x2, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t3[j] as usize * 120));
	let t4 = words1(t0);
	stj_u64(live, x3, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t4[j] as usize * 120));
	let t5 = words1(t0);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t5[j] as usize * 120));
	let t6 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t6[j] != 0 { core::ptr::copy(x5, ((x12.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 56); } }
	let t7 = words1(t0);
	stj_u32(live, x6, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 120));
	let t8 = words1(t0);
	stj_u32(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t8[j] as usize * 120));
	let t9 = words1(t0);
	stj_u32(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t9[j] as usize * 120));
	let t10 = words1(t0);
	stj_u32(live, x9, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t10[j] as usize * 120));
	let t11 = words1(t0);
	stj_u32(live, x10, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t11[j] as usize * 120));
	let t12 = words1(t0);
	stj_u32(live, x11, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t12[j] as usize * 120));
	for j in 0..16 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `k0_pass_keep_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b254ecccd4abdc5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i00917cfcebd31fd7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i00917cfcebd31fd7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b2711e692edbda9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t0, 80);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = splat64(0i64 as u64);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t7[r], t4[r])));
	}
	if any(&t6) {
		let t8 = ix_on(t6, x0i);
		let t9 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t8, 80);
		let t10 = id81b0da1aaf04284(l, lid0, t6, x0b, x0i, x1, t9);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t10[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b3596c4c8a22e92(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ice2c97a2e3df69ac(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = id1e6d6f514178b21(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i134db8613b1ab0de(l, lid0, t4, x0, x6);
			let t7 = ic04b0776209e4a54(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `chains_names_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b535e00c622cc29(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib8ff27fd109c0e5d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib8ff27fd109c0e5d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `refuse`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b95d107efad8ea8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let t0 = ic79e5f9823173c29(l, lid0, live, a0.wrapping_add(8usize), 0u32, x1);
}

/// `ch_loc_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8befe95a94bef25a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `kept_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c15dc3bea737a66(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>, x5: R<1>, x6: *const u8, x7: R<1>, x8: *const u8, x9: R<1>, x10: u32) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11 = [[0u8; 208]; 16];
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = i41ff470613f9dc09(l, lid0, live, t0, t1, x2, x4);
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x12 = Z1;
	x13 = i73db4e1a9f328985(l, lid0, live, x11.as_mut_ptr() as *const u8, 0u32);
	let mut t4 = live;
	loop {
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x13[0], t5[0])]);
		t4 = R([vandq_u32(t4[0], t6[0])]);
		if !any(&t4) { break; }
		let mut t7 = Z1;
		let t8 = if813f80f60be7217(l, lid0, t4, arg0, x1, x13);
		let t9: R<1> = R([vmvnq_u32(t8[0])]);
		let t10: R<1> = R([vandq_u32(t4[0], t9[0])]);
		if any(&t10) {
			t7 = R([vorrq_u32(t7[0], t10[0])]);
		}
		let t11: R<1> = R([vbicq_u32(vandq_u32(t4[0], live[0]), t7[0])]);
		if any(&t11) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t12: R<1> = R([vaddq_u32(x7[0], x12[0])]);
					let t13 = splat64(arg0 as usize as u64);
					let t14 = splat(x14);
					let t15 = i694e1522b53c85dd(l, lid0, t11, t13, t1, x13, t14);
					let t16 = bits(&t11);
					if t16.count_ones() <= 2 {
						let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t12);
						let t18 = core::mem::transmute::<R<2>, [u32; 32]>(t15);
						let mut t19 = t16;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t17[j], x14, ((t18[16 + j] as u64) << 32 | t18[j] as u64) as i64);
						}
					} else {
						let t20 = splat64(x6 as usize as u64);
						let t21 = splat(x14);
						ib268247b768f5e80(l, lid0, t11, t20, t12, t21, t15);
					}
					let t22 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t23: R<1> = R([vaddq_u32(x7[0], x12[0])]);
				let t24 = splat64(x6 as usize as u64);
				i84f4132c5a021e4d(l, lid0, t11, t24, t23, x5);
			}
			let t25 = splat(x10);
			let t26: R<1> = R([vceqq_u32(x5[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t26[0])]);
			let t28: R<1> = R([vandq_u32(t27[0], t11[0])]);
			if any(&t28) {
				let t29: R<1> = R([vaddq_u32(x9[0], x12[0])]);
				let t30 = bits(&t11);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t29);
					let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x8, t31[j], ((t32[16 + j] as u64) << 32 | t32[j] as u64) as i64);
					}
				} else {
					idd78f41517331159(l, lid0, t11, x8, t29, x4);
				}
			}
			let t34 = x12;
			x12 = R([vsubq_u32(x12[0], t11[0])]);
		}
		let t35: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t36 = i73db4e1a9f328985(l, lid0, t35, x11.as_mut_ptr() as *const u8, 0u32);
		x13 = R([vbslq_u32(t35[0], t36[0], x13[0])]);
	}
	res = x12;
	return res;
}

/// `k0_nodes`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c2e34f872a36041(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: *const u8 = t1.wrapping_add((x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned() as usize);
	res = i0d692dfd4793cfb8(l, lid0, splat(u32::MAX), t2, 24u64);
	return res;
}

/// `ic_bits`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c3f977d400ef2df(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = x1.wrapping_shr(6u64 as u32) as u32;
	x4 = (x1 & 63u64) as u32;
	x5 = (x0.wrapping_add((8u32.wrapping_mul(x3) as u64) as usize) as *const u64).read_unaligned();
	x6 = (x0.wrapping_add((8u32.wrapping_mul(x3).wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
	res = (x5.wrapping_shr((x4 as u64) as u32) | x6.wrapping_shl(1u64 as u32).wrapping_shl((63u32.wrapping_sub(x4) as u64) as u32)) & x2;
	return res;
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c49cbfa30d021d6(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibb1ab5256856a476(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `probe_within`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c62707096ea8a73(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: i64, x3: i64) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(184usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(192usize) as *mut i64).write_unaligned(x2);
	(x0.wrapping_add(200usize) as *mut i64).write_unaligned(x3);
}

/// `layer_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c672693af5a6bcf(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 80);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 80);
	let t5 = splat(112u32);
	let t6 = i9b1c3f4b861184ea(l, lid0, live, t4, t5, 8u32);
	let t7: R<1> = R([t6[0]]);
	let t8 = t2 + cat_w(t7, Z1);
	res = t8 + splat64(x1.wrapping_mul(120u32) as u64);
	return res;
}

/// `house_hash_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cb10c5fd6dfe133(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x15 = [[0u8; 32]; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x13, mut x14, mut x16] = [Z1; 3];
	let mut x12 = Z2;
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
		x11 = id6cb6480bc2e3961(l, lid0, live, arg1, arg0, arg2);
		let t11 = idb16c44b2d552bb4(l, lid0, live, x11);
		let t12 = splat(t11);
		let t13: R<1> = R([vcgeq_u32(t0[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = splat64(x11 as usize as u64);
			let t16 = Z1;
			let t17 = ida10d64194e4ab8c(l, lid0, live, t15, t0, t16);
			let t18: R<1> = R([t17[0]]);
			let t19 = splat64(arg0 as usize as u64);
			x12 = i24e21c856eda1733(l, lid0, live, t19, t18);
			let t20 = addrs_w(x12, live);
			let t21 = splat64(x11 as usize as u64);
			let t22 = splat(1u32);
			let t23 = ida10d64194e4ab8c(l, lid0, live, t21, t0, t22);
			x13 = R([t23[0]]);
			let t24 = splat64(x11 as usize as u64);
			let t25 = splat(2u32);
			let t26 = ida10d64194e4ab8c(l, lid0, live, t24, t0, t25);
			x14 = R([t26[0]]);
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(live);
			for j in 0..16 { if t27[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
			let t28 = splat(1779033703u32);
			let t29 = iota(0u32);
			let t30 = words1(t29);
			stj_u32(live, t28, |j| ((x15.as_mut_ptr() as *const u8) as *mut u8).add(t30[j] as usize * 32));
			let t31 = splat(3144134277u32);
			let t32 = words1(t29);
			stj_u32(live, t31, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t32[j] as usize * 32));
			let t33 = splat(1013904242u32);
			let t34 = words1(t29);
			stj_u32(live, t33, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t34[j] as usize * 32));
			let t35 = splat(2773480762u32);
			let t36 = words1(t29);
			stj_u32(live, t35, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t36[j] as usize * 32));
			let t37 = splat(1359893119u32);
			let t38 = words1(t29);
			stj_u32(live, t37, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t38[j] as usize * 32));
			let t39 = splat(2600822924u32);
			let t40 = words1(t29);
			stj_u32(live, t39, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t40[j] as usize * 32));
			let t41 = splat(528734635u32);
			let t42 = words1(t29);
			stj_u32(live, t41, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t42[j] as usize * 32));
			let t43 = splat(1541459225u32);
			let t44 = words1(t29);
			stj_u32(live, t43, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t44[j] as usize * 32));
			let t45 = splat(9u32);
			let t46: R<1> = R([vaddq_u32(x14[0], t45[0])]);
			let t47 = splat(63u32);
			let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
			x16 = R([vshlq_u32(t48[0], vdupq_n_s32(-6))]);
			x17 = 0u32;
			let mut t49 = live;
			loop {
				let t50 = splat(x17);
				let t51: R<1> = R([vcltq_u32(t50[0], x16[0])]);
				t49 = R([vandq_u32(t49[0], t51[0])]);
				if !any(&t49) { break; }
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
					let t54 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
					let t55 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57: *const u8 = ((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						if797aa93273647d8(l, lid0, t57, ((t53[16 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], t55[j], x17);
					}
				} else {
					ieac529df256aa0ed(l, lid0, t49, x15.as_mut_ptr() as *const u8, 0u32, x12, x13, x14, x17);
				}
				let t58: R<1> = R([vandq_u32(t49[0], live[0])]);
				let t59 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			x18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = 0u32;
			loop {
				if !(x19 < 8u32) { break; }
				x20 = 0u32;
				loop {
					if !(x20 < 4u32) { break; }
					let t60 = ix_on(live, t29);
					let t61 = ld_u32((x15.as_mut_ptr() as *const u8).wrapping_add((x19 as u64).wrapping_mul(4u64) as usize) as *const u8, t60, 32);
					let t62: R<1> = R([vshlq_u32(t61[0], vnegq_s32(vdupq_n_s32((24u32.wrapping_sub(8u32.wrapping_mul(x20)) & 31) as i32)))]);
					let t63: R<1> = R([vandq_u32(t62[0], vdupq_n_u32(255))]);
					let t64: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(4u32.wrapping_mul(x19)).wrapping_add(x20)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
					let t65 = words1(t64);
					stj_u8(live, t63, |j| (x18 as *mut u8).add(t65[j] as usize * 1));
					let t66 = x20;
					x20 = x20.wrapping_add(1u32);
				}
				let t67 = x19;
				x19 = x19.wrapping_add(1u32);
			}
		}
	}
}

/// `wv_run_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cf5a5808511f26c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = id493316f453e935e(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(268435455u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	res = ida10d64194e4ab8c(l, lid0, live, t0, t2, x4);
	return res;
}

/// `wave_head_write_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d5590145dd2545c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i68c5bfd9c0ca28a9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i68c5bfd9c0ca28a9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `order_fences_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d88ab761830e461(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_112: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic2162f4df4cdfd21(l, lid0, live, arg0, x1, x2);
	x6_112 = (t0.as_ptr().wrapping_add(112) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = x6_112;
	}
	res = t1;
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8da124ecc0d6ebc5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i64eda2be7e4e2e2d(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = ibc61fadce402ebef(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: i64;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		let t8 = i6ad52e982079a00c(l, lid0, live, t7, t6, x2);
		let t9 = (bits(&live).trailing_zeros() as usize).min(15);
		let t10 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
		t4 = { let j = t9; (((t10[16 + j] as u64) << 32 | t10[j] as u64) as i64) };
	} else {
		let t11 = splat(a3);
		let t12: R<1> = R([vsubq_u32(x1[0], t11[0])]);
		let t13 = splat64(a4 as usize as u64);
		let t14 = i1cdefd69e402f11b(l, lid0, live, t13, t12, x2);
		let t15 = (bits(&live).trailing_zeros() as usize).min(15);
		let t16 = core::mem::transmute::<R<2>, [u32; 32]>(t14);
		t4 = { let j = t15; (((t16[16 + j] as u64) << 32 | t16[j] as u64) as i64) };
	}
	res = splat64(t4 as u64);
	return res;
}

/// `consolidate_enc_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8dafd72f739916c0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ifea3ba90162081d4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ifea3ba90162081d4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_refuse`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8dc886d8eb193ee0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = ic79e5f9823173c29(l, lid0, live, x0.wrapping_add(324usize), 0u32, x2);
	(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x2);
}

/// `enc_word`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8de4c1a7d614f228(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>, x5: R<1>, x6: R<1>) -> R<2> {
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x25, mut x27, mut x28, mut x29, mut x30, mut x31, mut x34, mut x35, mut x36, mut x37, mut x38, mut x40, mut x41, mut x44, mut x45, mut x46, mut x47, mut x48, mut x51, mut x52, mut x53, mut x54, mut x56, mut x57, mut x58] = [Z1; 36];
	let [mut x12, mut x13, mut x14, mut x15, mut x18, mut x23, mut x24, mut x26, mut x32, mut x33, mut x39, mut x42, mut x43, mut x49, mut x50, mut x55] = [Z2; 16];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vaddq_u32(x2[0], t0[0])]);
	let t2 = ix_on(live, t1);
	x7 = ld_u32(x1 as *const u8, t2, 1);
	let t3 = splat(4u32);
	let t4: R<1> = R([vaddq_u32(x2[0], t3[0])]);
	let t5 = ix_on(live, t4);
	x8 = ld_u32(x1 as *const u8, t5, 1);
	let t6 = splat(8u32);
	let t7: R<1> = R([vaddq_u32(x2[0], t6[0])]);
	let t8 = ix_on(live, t7);
	x9 = ld_u32(x1 as *const u8, t8, 1);
	let t9 = splat(12u32);
	let t10: R<1> = R([vaddq_u32(x2[0], t9[0])]);
	let t11 = ix_on(live, t10);
	x10 = ld_u32(x1 as *const u8, t11, 1);
	let t12 = splat(16u32);
	let t13: R<1> = R([vaddq_u32(x2[0], t12[0])]);
	let t14 = ix_on(live, t13);
	x11 = ld_u32(x1 as *const u8, t14, 1);
	let t15 = splat(24u32);
	let t16: R<1> = R([vaddq_u32(x2[0], t15[0])]);
	let t17 = ix_on(live, t16);
	x12 = ld_u64(x1 as *const u8, t17, 1);
	let t18 = splat(32u32);
	let t19: R<1> = R([vaddq_u32(x2[0], t18[0])]);
	let t20 = ix_on(live, t19);
	x13 = ld_u64(x1 as *const u8, t20, 1);
	let t21 = splat(40u32);
	let t22: R<1> = R([vaddq_u32(x2[0], t21[0])]);
	let t23 = ix_on(live, t22);
	x14 = ld_u64(x1 as *const u8, t23, 1);
	let t24 = splat64(0u64);
	x15 = t24;
	let t25 = splat(1u32);
	let t26: R<1> = R([vceqq_u32(x7[0], t25[0])]);
	let t27 = splat(3u32);
	let t28: R<1> = R([vceqq_u32(x7[0], t27[0])]);
	let t29: R<1> = R([vorrq_u32(t26[0], t28[0])]);
	let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
	if any(&t30) {
		let t31: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
		{
			res = R(core::array::from_fn(|r| vbslq_u32(t32[0], t24[r], res[r])));
			live = R([vbicq_u32(live[0], t32[0])]);
		}
		let t33: R<1> = R([vandq_u32(t30[0], live[0])]);
		if any(&t33) {
			let t34: R<1>;
			let t35 = bits(&t33);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t38 = [0u32; 16];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = icbc7c08dd4988d52(l, lid0, splat(u32::MAX), t36[j], t37[j]);
					t38[j] = t40;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				t34 = iececff687b497605(l, lid0, t33, x6, x8);
			}
			x16 = t34;
			let t41: R<1>;
			let t42 = bits(&t33);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let mut t46 = [0u32; 16];
				let mut t47 = t42;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i9aadf7d144cc37b5(l, lid0, splat(u32::MAX), t43[j], t44[j], t45[j]);
					t46[j] = t48;
				}
				t41 = core::mem::transmute::<[u32; 16], R<1>>(t46);
			} else {
				t41 = i1c9ed8de3e5281ed(l, lid0, t33, x6, x8, x9);
			}
			x17 = t41;
			let mut t49 = t33;
			loop {
				let t50: R<1> = R([vcltq_u32(x16[0], x17[0])]);
				t49 = R([vandq_u32(t49[0], t50[0])]);
				if !any(&t49) { break; }
				let t51 = i0a463f535510b744(l, lid0, t49, x0b, x0i, x3b, x3i, x16);
				x18 = t51 - x12;
				let t52: R<1> = R([vceqq_u32(x7[0], t27[0])]);
				let t53: R<1> = R([vandq_u32(t49[0], t52[0])]);
				{
					let t54: R<2>;
					let t55 = bits(&t53);
					if t55.count_ones() <= 2 {
						let t56 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
						let t57 = core::mem::transmute::<R<2>, [u32; 32]>(x13);
						let mut t58 = [0u32; 32];
						let mut t59 = t55;
						while t59 != 0 {
							let j = t59.trailing_zeros() as usize;
							t59 &= t59 - 1;
							let t60 = ib8e16e74bc527b71(l, lid0, splat(u32::MAX), t56[j], ((t57[16 + j] as u64) << 32 | t57[j] as u64) as i64);
							let t61: u64 = t60 as u64;
							t58[j] = t61 as u32;
							t58[16 + j] = (t61 >> 32) as u32;
						}
						t54 = core::mem::transmute::<[u32; 32], R<2>>(t58);
					} else {
						t54 = ic6522407b9f492f1(l, lid0, t53, x16, x13);
					}
					let t62 = x18 - t54;
					let t63 = t62 - x14;
					x18 = R(core::array::from_fn(|r| vbslq_u32(t53[0], t63[r], x18[r])));
				}
				let t64: R<1> = R([x16[0]]);
				let t65: R<1> = R([x8[0]]);
				let t66 = cat_w(t64, Z1) * cat_w(t65, Z1);
				let t67: R<2>;
				let t68 = bits(&t49);
				if t68.count_ones() <= 2 {
					let t69 = core::mem::transmute::<R<2>, [u32; 32]>(t66);
					let t70 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let t71 = core::mem::transmute::<R<2>, [u32; 32]>(x18);
					let t72 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t73 = [0u32; 32];
					let mut t74 = t68;
					while t74 != 0 {
						let j = t74.trailing_zeros() as usize;
						t74 &= t74 - 1;
						let t75 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t69[16 + j] as u64) << 32 | t69[j] as u64, t70[j], (t71[16 + j] as u64) << 32 | t71[j] as u64, t72[j]);
						let t76: u64 = t75;
						t73[j] = t76 as u32;
						t73[16 + j] = (t76 >> 32) as u32;
					}
					t67 = core::mem::transmute::<[u32; 32], R<2>>(t73);
				} else {
					t67 = i23cab893f6e9a37b(l, lid0, t49, t66, x8, x18, x6);
				}
				let t77 = x15 | t67;
				x15 = R(core::array::from_fn(|r| vbslq_u32(t49[0], t77[r], x15[r])));
				let t78: R<1> = R([vandq_u32(t49[0], live[0])]);
				let t79: R<1> = R([vaddq_u32(x16[0], t25[0])]);
				let t80 = x16;
				x16 = t79;
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t33[0], x15[r], res[r])));
			live = R([vbicq_u32(live[0], t33[0])]);
		}
	}
	if any(&live) {
		let t81 = splat(2u32);
		let t82: R<1> = R([vceqq_u32(x7[0], t81[0])]);
		let t83: R<1> = R([vandq_u32(live[0], t82[0])]);
		if any(&t83) {
			let t84: R<1> = R([vceqq_u32(x4[0], t0[0])]);
			let mut t85 = Z1;
			let t86: R<1> = R([vandq_u32(t83[0], t84[0])]);
			let t87: R<1> = R([vbicq_u32(t83[0], t84[0])]);
			{
				t85 = R([vbslq_u32(t86[0], x8[0], t85[0])]);
			}
			{
				t85 = R([vbslq_u32(t87[0], x10[0], t85[0])]);
			}
			x19 = t85;
			let t88: R<1>;
			let t89 = bits(&t83);
			if t89.count_ones() <= 2 {
				let t90 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let t91 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
				let mut t92 = [0u32; 16];
				let mut t93 = t89;
				while t93 != 0 {
					let j = t93.trailing_zeros() as usize;
					t93 &= t93 - 1;
					let t94 = icbc7c08dd4988d52(l, lid0, splat(u32::MAX), t90[j], t91[j]);
					t92[j] = t94;
				}
				t88 = core::mem::transmute::<[u32; 16], R<1>>(t92);
			} else {
				t88 = iececff687b497605(l, lid0, t83, x6, x19);
			}
			x20 = t88;
			let t95: R<1>;
			let t96 = bits(&t83);
			if t96.count_ones() <= 2 {
				let t97 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
				let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t100 = [0u32; 16];
				let mut t101 = t96;
				while t101 != 0 {
					let j = t101.trailing_zeros() as usize;
					t101 &= t101 - 1;
					let t102 = i9aadf7d144cc37b5(l, lid0, splat(u32::MAX), t97[j], t98[j], t99[j]);
					t100[j] = t102;
				}
				t95 = core::mem::transmute::<[u32; 16], R<1>>(t100);
			} else {
				t95 = i1c9ed8de3e5281ed(l, lid0, t83, x6, x19, x11);
			}
			x21 = t95;
			let mut t103 = t83;
			loop {
				let t104: R<1> = R([vcltq_u32(x20[0], x21[0])]);
				t103 = R([vandq_u32(t103[0], t104[0])]);
				if !any(&t103) { break; }
				x22 = i8fe92937a36f8e97(l, lid0, t103, x0b, x0i, x3b, x3i, x20);
				let t105: R<1> = R([vceqq_u32(x4[0], t0[0])]);
				let mut t106 = Z2;
				let t107: R<1> = R([vandq_u32(t103[0], t105[0])]);
				let t108: R<1> = R([vbicq_u32(t103[0], t105[0])]);
				if any(&t107) {
					let t109 = i0a463f535510b744(l, lid0, t107, x0b, x0i, x3b, x3i, x22);
					let t110 = t109 - x12;
					t106 = R(core::array::from_fn(|r| vbslq_u32(t107[0], t110[r], t106[r])));
				}
				{
					let t111 = cat_w(lo(x22), Z1);
					t106 = R(core::array::from_fn(|r| vbslq_u32(t108[0], t111[r], t106[r])));
				}
				x23 = t106;
				let t112: R<1> = R([x20[0]]);
				let t113: R<1> = R([x19[0]]);
				let t114 = cat_w(t112, Z1) * cat_w(t113, Z1);
				let t115: R<2>;
				let t116 = bits(&t103);
				if t116.count_ones() <= 2 {
					let t117 = core::mem::transmute::<R<2>, [u32; 32]>(t114);
					let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let t119 = core::mem::transmute::<R<2>, [u32; 32]>(x23);
					let t120 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t121 = [0u32; 32];
					let mut t122 = t116;
					while t122 != 0 {
						let j = t122.trailing_zeros() as usize;
						t122 &= t122 - 1;
						let t123 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t117[16 + j] as u64) << 32 | t117[j] as u64, t118[j], (t119[16 + j] as u64) << 32 | t119[j] as u64, t120[j]);
						let t124: u64 = t123;
						t121[j] = t124 as u32;
						t121[16 + j] = (t124 >> 32) as u32;
					}
					t115 = core::mem::transmute::<[u32; 32], R<2>>(t121);
				} else {
					t115 = i23cab893f6e9a37b(l, lid0, t103, t114, x19, x23, x6);
				}
				let t125 = x15 | t115;
				x15 = R(core::array::from_fn(|r| vbslq_u32(t103[0], t125[r], x15[r])));
				let t126: R<1> = R([vandq_u32(t103[0], live[0])]);
				let t127: R<1> = R([vaddq_u32(x20[0], t25[0])]);
				let t128 = x20;
				x20 = t127;
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t83[0], x15[r], res[r])));
			live = R([vbicq_u32(live[0], t83[0])]);
		}
		if any(&live) {
			let t129: R<1> = R([vceqq_u32(x7[0], t3[0])]);
			let t130: R<1> = R([vandq_u32(live[0], t129[0])]);
			if any(&t130) {
				let t131 = iota(x0i);
				let t132 = ix_on(t130, t131);
				x24 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t132, 192);
				let t133 = addrs_w(x24, t130);
				x25 = x11;
				let t134: R<1> = R([vceqq_u32(x4[0], t0[0])]);
				let t135: R<1> = R([vandq_u32(t130[0], t134[0])]);
				if any(&t135) {
					let t136: R<1> = R([vshlq_n_u32::<6>(x6[0])]);
					let t137: R<1> = R([vshrq_n_u32::<26>(x6[0])]);
					x26 = cat_w(t136, t137);
					x27 = t0;
					x28 = x25;
					let mut t138 = t135;
					loop {
						let t139 = bits(&t138);
						if t139.count_ones() <= 2 {
							let mut t140 = t139;
							while t140 != 0 {
								let j = t140.trailing_zeros() as usize;
								t140 &= t140 - 1;
								let t141 = core::mem::transmute::<R<2>, [u32; 32]>(x24);
								let mut x24_j: *const u8 = ((t141[16 + j] as u64) << 32 | t141[j] as u64) as usize as *const u8;
								let t142 = core::mem::transmute::<R<2>, [u32; 32]>(x26);
								let mut x26_j: u64 = (t142[16 + j] as u64) << 32 | t142[j] as u64;
								let t143 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
								let mut x27_j: u32 = t143[j];
								let t144 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
								let mut x28_j: u32 = t144[j];
								let t145 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
								let mut x29_j: u32 = t145[j];
								loop {
									if !(x28_j.wrapping_sub(x27_j) > 1u32) { break; }
									x29_j = x27_j.wrapping_add(x28_j).checked_div(2u32).unwrap_or(0);
									if (((x24_j.wrapping_add((((((((((((x3b as *const u8).wrapping_add((((x3i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(24u64) as *const u32).read_unaligned()).wrapping_add((x29_j).wrapping_mul((((((((x3b as *const u8).wrapping_add((((x3i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(28u64) as *const u32).read_unaligned()))).wrapping_add(48u32)) as u64) as usize) as *const u64).read_unaligned()) <= (x26_j)) {
										x27_j = x29_j;
									} else {
										x28_j = x29_j;
									}
								}
								let mut t146 = words1(x27);
								t146[j] = x27_j as u32;
								x27 = regs1(t146);
								let mut t147 = words1(x28);
								t147[j] = x28_j as u32;
								x28 = regs1(t147);
								let mut t148 = words1(x29);
								t148[j] = x29_j as u32;
								x29 = regs1(t148);
							}
							break;
						}
						let t149: R<1> = R([vsubq_u32(x28[0], x27[0])]);
						let t150: R<1> = R([vcgtq_u32(t149[0], t25[0])]);
						t138 = R([vandq_u32(t138[0], t150[0])]);
						if !any(&t138) { break; }
						let t151: R<1> = R([vaddq_u32(x27[0], x28[0])]);
						x29 = R([vshlq_u32(t151[0], vdupq_n_s32(-1))]);
						let t152 = iota(x3i);
						let t153 = ix_on(t138, t152);
						let t154 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t153, 32);
						let t155 = ix_on(t138, t152);
						let t156 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t155, 32);
						let t157: R<1> = R([vmulq_u32(x29[0], t156[0])]);
						let t158: R<1> = R([vaddq_u32(t154[0], t157[0])]);
						let t159 = splat(48u32);
						let t160: R<1> = R([vaddq_u32(t158[0], t159[0])]);
						let t161: R<1> = R([t160[0]]);
						let t162 = x24 + cat_w(t161, Z1);
						let t163 = lda_u64(t162, t138);
						let t164 = ge64(x26, t163);
						let t165: R<1> = R([vandq_u32(t138[0], t164[0])]);
						{
							x27 = R([vbslq_u32(t165[0], x29[0], x27[0])]);
						}
						let t166: R<1> = R([vbicq_u32(t138[0], t164[0])]);
						{
							x28 = R([vbslq_u32(t166[0], x29[0], x28[0])]);
						}
					}
					x30 = x27;
					let mut t167 = t135;
					let mut t168 = Z1;
					loop {
						let t169: R<1> = R([vcltq_u32(x30[0], x25[0])]);
						t167 = R([vandq_u32(vbicq_u32(t167[0], t168[0]), t169[0])]);
						if !any(&t167) { break; }
						let mut t170 = Z1;
						let t171 = iota(x3i);
						let t172 = ix_on(t167, t171);
						let t173 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t172, 32);
						let t174 = ix_on(t167, t171);
						let t175 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t174, 32);
						let t176: R<1> = R([vmulq_u32(x30[0], t175[0])]);
						x31 = R([vaddq_u32(t173[0], t176[0])]);
						let t177 = splat(48u32);
						let t178: R<1> = R([vaddq_u32(x31[0], t177[0])]);
						let t179: R<1> = R([t178[0]]);
						let t180 = x24 + cat_w(t179, Z1);
						x32 = lda_u64(t180, t167);
						let t181 = x26 + splat64(64u64);
						let t182 = ge64(x32, t181);
						let t183: R<1> = R([vandq_u32(t167[0], t182[0])]);
						if any(&t183) {
							t168 = R([vorrq_u32(t168[0], t183[0])]);
						}
						let t184: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t167[0], live[0]), t168[0]), t170[0])]);
						if any(&t184) {
							let t185: R<1> = R([x31[0]]);
							let t186 = x24 + cat_w(t185, Z1);
							x33 = lda_u64(t186, t184);
							let t187: R<1> = R([vaddq_u32(x31[0], t6[0])]);
							let t188: R<1> = R([t187[0]]);
							let t189 = x24 + cat_w(t188, Z1);
							let t190 = lda_u64(t189, t184);
							let t191 = t190 - x33;
							let t192: R<1>;
							let t193 = bits(&t184);
							if t193.count_ones() <= 2 {
								let t194 = core::mem::transmute::<R<2>, [u32; 32]>(t191);
								let mut t195 = [0u32; 16];
								let mut t196 = t193;
								while t196 != 0 {
									let j = t196.trailing_zeros() as usize;
									t196 &= t196 - 1;
									let t197 = i8e8c8f05a0dfba13(l, lid0, splat(u32::MAX), (t194[16 + j] as u64) << 32 | t194[j] as u64);
									t195[j] = t197;
								}
								t192 = core::mem::transmute::<[u32; 16], R<1>>(t195);
							} else {
								t192 = i36ce1f07c91d220a(l, lid0, t184, t191);
							}
							x34 = t192;
							let t198 = splat(128u32);
							let t199: R<1> = R([vmulq_u32(x30[0], t198[0])]);
							let t200: R<1> = R([vsubq_u32(x9[0], t199[0])]);
							let t201: R<1>;
							let t202 = bits(&t184);
							if t202.count_ones() <= 2 {
								let t203 = core::mem::transmute::<R<1>, [u32; 16]>(t200);
								let mut t204 = [0u32; 16];
								let mut t205 = t202;
								while t205 != 0 {
									let j = t205.trailing_zeros() as usize;
									t205 &= t205 - 1;
									let t206 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), 128u32, t203[j]);
									t204[j] = t206;
								}
								t201 = core::mem::transmute::<[u32; 16], R<1>>(t204);
							} else {
								t201 = i64966da535ac2d9c(l, lid0, t184, t198, t200);
							}
							x35 = t201;
							let t207: R<1> = R([vceqq_u32(x34[0], t0[0])]);
							let t208: R<1> = R([vandq_u32(t184[0], t207[0])]);
							if any(&t208) {
								t170 = R([vorrq_u32(t170[0], t208[0])]);
							}
							let t209: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t184[0], live[0]), t168[0]), t170[0])]);
							if any(&t209) {
								let t210 = ge64(x32, x26);
								let mut t211 = Z1;
								let t212: R<1> = R([vandq_u32(t209[0], t210[0])]);
								let t213: R<1> = R([vbicq_u32(t209[0], t210[0])]);
								{
									t211 = R([vbslq_u32(t212[0], t0[0], t211[0])]);
								}
								{
									let t214 = x26 - x32;
									let (mut t215xl, mut t215xh, mut t215yl, mut t215yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
									vst1q_u32(t215xl.as_mut_ptr().add(0), t214[0]); vst1q_u32(t215xh.as_mut_ptr().add(0), t214[1]); vst1q_u32(t215yl.as_mut_ptr().add(0), x34[0]); vst1q_u32(t215yh.as_mut_ptr().add(0), Z);
									for j in 0..16 { let q = (((t215xh[j] as u64) << 32 | t215xl[j] as u64) as u64).checked_div(((t215yh[j] as u64) << 32 | t215yl[j] as u64) as u64).unwrap_or(0) as u64; t215xl[j] = q as u32; t215xh[j] = (q >> 32) as u32; }
									let t216: R<1> = R([vld1q_u32(t215xl.as_ptr().add(0))]);
									let t217: R<1> = R([vld1q_u32(t215xh.as_ptr().add(0))]);
									let t218 = cat_w(t216, t217);
									let t219: R<1> = R([t218[0]]);
									t211 = R([vbslq_u32(t213[0], t219[0], t211[0])]);
								}
								x36 = t211;
								let t220 = x26 + splat64(63u64);
								let t221 = t220 - x32;
								let (mut t222xl, mut t222xh, mut t222yl, mut t222yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
								vst1q_u32(t222xl.as_mut_ptr().add(0), t221[0]); vst1q_u32(t222xh.as_mut_ptr().add(0), t221[1]); vst1q_u32(t222yl.as_mut_ptr().add(0), x34[0]); vst1q_u32(t222yh.as_mut_ptr().add(0), Z);
								for j in 0..16 { let q = (((t222xh[j] as u64) << 32 | t222xl[j] as u64) as u64).checked_div(((t222yh[j] as u64) << 32 | t222yl[j] as u64) as u64).unwrap_or(0) as u64; t222xl[j] = q as u32; t222xh[j] = (q >> 32) as u32; }
								let t223: R<1> = R([vld1q_u32(t222xl.as_ptr().add(0))]);
								let t224: R<1> = R([vld1q_u32(t222xh.as_ptr().add(0))]);
								let t225 = cat_w(t223, t224);
								let t226: R<1> = R([t225[0]]);
								let t227: R<1> = R([vaddq_u32(t226[0], t25[0])]);
								let t228: R<1>;
								let t229 = bits(&t209);
								if t229.count_ones() <= 2 {
									let t230 = core::mem::transmute::<R<1>, [u32; 16]>(x35);
									let t231 = core::mem::transmute::<R<1>, [u32; 16]>(t227);
									let mut t232 = [0u32; 16];
									let mut t233 = t229;
									while t233 != 0 {
										let j = t233.trailing_zeros() as usize;
										t233 &= t233 - 1;
										let t234 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), t230[j], t231[j]);
										t232[j] = t234;
									}
									t228 = core::mem::transmute::<[u32; 16], R<1>>(t232);
								} else {
									t228 = i64966da535ac2d9c(l, lid0, t209, x35, t227);
								}
								x37 = t228;
								let t235 = x26 + splat64(63u64);
								let t236 = lt64(t235, x32);
								let t237: R<1> = R([vandq_u32(t209[0], t236[0])]);
								{
									x37 = R([vbslq_u32(t237[0], t0[0], x37[0])]);
								}
								x38 = x36;
								let mut t238 = t209;
								loop {
									let t239: R<1> = R([vcltq_u32(x38[0], x37[0])]);
									t238 = R([vandq_u32(t238[0], t239[0])]);
									if !any(&t238) { break; }
									let t240: R<1> = R([vmulq_u32(x30[0], t198[0])]);
									let t241: R<1> = R([vaddq_u32(t240[0], x38[0])]);
									let t242 = i0a463f535510b744(l, lid0, t238, x0b, x0i, x3b, x3i, t241);
									x39 = t242 - x33;
									let t243: R<1> = R([x38[0]]);
									let t244: R<1> = R([x34[0]]);
									let t245 = cat_w(t243, Z1) * cat_w(t244, Z1);
									let t246 = x32 + t245;
									let t247: R<2>;
									let t248 = bits(&t238);
									if t248.count_ones() <= 2 {
										let t249 = core::mem::transmute::<R<2>, [u32; 32]>(t246);
										let t250 = core::mem::transmute::<R<1>, [u32; 16]>(x34);
										let t251 = core::mem::transmute::<R<2>, [u32; 32]>(x39);
										let t252 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t253 = [0u32; 32];
										let mut t254 = t248;
										while t254 != 0 {
											let j = t254.trailing_zeros() as usize;
											t254 &= t254 - 1;
											let t255 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t249[16 + j] as u64) << 32 | t249[j] as u64, t250[j], (t251[16 + j] as u64) << 32 | t251[j] as u64, t252[j]);
											let t256: u64 = t255;
											t253[j] = t256 as u32;
											t253[16 + j] = (t256 >> 32) as u32;
										}
										t247 = core::mem::transmute::<[u32; 32], R<2>>(t253);
									} else {
										t247 = i23cab893f6e9a37b(l, lid0, t238, t246, x34, x39, x6);
									}
									let t257 = x15 | t247;
									x15 = R(core::array::from_fn(|r| vbslq_u32(t238[0], t257[r], x15[r])));
									let t258: R<1> = R([vandq_u32(t238[0], live[0])]);
									let t259 = x38;
									x38 = R([vsubq_u32(x38[0], t258[0])]);
								}
							}
						}
						let t260: R<1> = R([vbicq_u32(vandq_u32(t167[0], live[0]), t168[0])]);
						let t261 = x30;
						x30 = R([vsubq_u32(x30[0], t260[0])]);
					}
					res = R(core::array::from_fn(|r| vbslq_u32(t135[0], x15[r], res[r])));
					live = R([vbicq_u32(live[0], t135[0])]);
				}
				let t262: R<1> = R([vandq_u32(t130[0], live[0])]);
				if any(&t262) {
					let t263: R<1> = R([vcgtq_u32(x8[0], t0[0])]);
					let t264: R<1> = R([vandq_u32(t262[0], t263[0])]);
					if any(&t264) {
						let t265: R<1>;
						let t266 = bits(&t264);
						if t266.count_ones() <= 2 {
							let t267 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let t268 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
							let mut t269 = [0u32; 16];
							let mut t270 = t266;
							while t270 != 0 {
								let j = t270.trailing_zeros() as usize;
								t270 &= t270 - 1;
								let t271 = icbc7c08dd4988d52(l, lid0, splat(u32::MAX), t267[j], t268[j]);
								t269[j] = t271;
							}
							t265 = core::mem::transmute::<[u32; 16], R<1>>(t269);
						} else {
							t265 = iececff687b497605(l, lid0, t264, x6, x8);
						}
						x40 = t265;
						let t272: R<1>;
						let t273 = bits(&t264);
						if t273.count_ones() <= 2 {
							let t274 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let t275 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
							let t276 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let mut t277 = [0u32; 16];
							let mut t278 = t273;
							while t278 != 0 {
								let j = t278.trailing_zeros() as usize;
								t278 &= t278 - 1;
								let t279 = i9aadf7d144cc37b5(l, lid0, splat(u32::MAX), t274[j], t275[j], t276[j]);
								t277[j] = t279;
							}
							t272 = core::mem::transmute::<[u32; 16], R<1>>(t277);
						} else {
							t272 = i1c9ed8de3e5281ed(l, lid0, t264, x6, x8, x25);
						}
						x41 = t272;
						let mut t280 = t264;
						loop {
							let t281: R<1> = R([vcltq_u32(x40[0], x41[0])]);
							t280 = R([vandq_u32(t280[0], t281[0])]);
							if !any(&t280) { break; }
							let t282: R<1> = R([x40[0]]);
							let t283: R<1> = R([x8[0]]);
							let t284 = cat_w(t282, Z1) * cat_w(t283, Z1);
							let t285 = iota(x3i);
							let t286 = ix_on(t280, t285);
							let t287 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t286, 32);
							let t288 = ix_on(t280, t285);
							let t289 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t288, 32);
							let t290: R<1> = R([vmulq_u32(x40[0], t289[0])]);
							let t291: R<1> = R([vaddq_u32(t287[0], t290[0])]);
							let t292: R<1> = R([t291[0]]);
							let t293 = x24 + cat_w(t292, Z1);
							let t294 = lda_u64(t293, t280);
							let t295 = t294 - x12;
							let t296: R<2>;
							let t297 = bits(&t280);
							if t297.count_ones() <= 2 {
								let t298 = core::mem::transmute::<R<2>, [u32; 32]>(t284);
								let t299 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
								let t300 = core::mem::transmute::<R<2>, [u32; 32]>(t295);
								let t301 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t302 = [0u32; 32];
								let mut t303 = t297;
								while t303 != 0 {
									let j = t303.trailing_zeros() as usize;
									t303 &= t303 - 1;
									let t304 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t298[16 + j] as u64) << 32 | t298[j] as u64, t299[j], (t300[16 + j] as u64) << 32 | t300[j] as u64, t301[j]);
									let t305: u64 = t304;
									t302[j] = t305 as u32;
									t302[16 + j] = (t305 >> 32) as u32;
								}
								t296 = core::mem::transmute::<[u32; 32], R<2>>(t302);
							} else {
								t296 = i23cab893f6e9a37b(l, lid0, t280, t284, x8, t295, x6);
							}
							let t306 = x15 | t296;
							x15 = R(core::array::from_fn(|r| vbslq_u32(t280[0], t306[r], x15[r])));
							let t307: R<1> = R([vandq_u32(t280[0], live[0])]);
							let t308: R<1> = R([vaddq_u32(x40[0], t25[0])]);
							let t309 = x40;
							x40 = t308;
						}
					}
					let t310: R<2>;
					let t311 = bits(&t262);
					if t311.count_ones() <= 2 {
						let t312 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let t313 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
						let mut t314 = [0u32; 32];
						let mut t315 = t311;
						while t315 != 0 {
							let j = t315.trailing_zeros() as usize;
							t315 &= t315 - 1;
							let t316 = i0923fb02808295b1(l, lid0, splat(u32::MAX), (t312[j] as usize).wrapping_mul(1) as u64, t313[j]);
							let t317: u64 = t316;
							t314[j] = t317 as u32;
							t314[16 + j] = (t317 >> 32) as u32;
						}
						t310 = core::mem::transmute::<[u32; 32], R<2>>(t314);
					} else {
						let t318 = cat_w(lo(x25), Z1);
						t310 = i2ce8e3cd9b29000f(l, lid0, t262, t318, x8);
					}
					x42 = t310 * splat64(64u64);
					let t319: R<1> = R([vshlq_n_u32::<6>(x6[0])]);
					let t320: R<1> = R([vshrq_n_u32::<26>(x6[0])]);
					x43 = cat_w(t319, t320);
					let t321 = x43 + splat64(64u64);
					let t322 = ge64(x42, t321);
					let t323: R<1> = R([vandq_u32(t262[0], t322[0])]);
					{
						res = R(core::array::from_fn(|r| vbslq_u32(t323[0], x15[r], res[r])));
						live = R([vbicq_u32(live[0], t323[0])]);
					}
					let t324: R<1> = R([vandq_u32(t262[0], live[0])]);
					if any(&t324) {
						let t325 = lt64(x42, x43);
						let mut t326 = Z1;
						let t327: R<1> = R([vandq_u32(t324[0], t325[0])]);
						let t328: R<1> = R([vbicq_u32(t324[0], t325[0])]);
						{
							let t329 = x43 - x42;
							let (mut t330xl, mut t330xh, mut t330yl, mut t330yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
							vst1q_u32(t330xl.as_mut_ptr().add(0), t329[0]); vst1q_u32(t330xh.as_mut_ptr().add(0), t329[1]); vst1q_u32(t330yl.as_mut_ptr().add(0), x10[0]); vst1q_u32(t330yh.as_mut_ptr().add(0), Z);
							for j in 0..16 { let q = (((t330xh[j] as u64) << 32 | t330xl[j] as u64) as u64).checked_div(((t330yh[j] as u64) << 32 | t330yl[j] as u64) as u64).unwrap_or(0) as u64; t330xl[j] = q as u32; t330xh[j] = (q >> 32) as u32; }
							let t331: R<1> = R([vld1q_u32(t330xl.as_ptr().add(0))]);
							let t332: R<1> = R([vld1q_u32(t330xh.as_ptr().add(0))]);
							let t333 = cat_w(t331, t332);
							let t334: R<1> = R([t333[0]]);
							t326 = R([vbslq_u32(t327[0], t334[0], t326[0])]);
						}
						{
							t326 = R([vbslq_u32(t328[0], t0[0], t326[0])]);
						}
						x44 = t326;
						let t335 = x43 + splat64(63u64);
						let t336 = t335 - x42;
						let (mut t337xl, mut t337xh, mut t337yl, mut t337yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
						vst1q_u32(t337xl.as_mut_ptr().add(0), t336[0]); vst1q_u32(t337xh.as_mut_ptr().add(0), t336[1]); vst1q_u32(t337yl.as_mut_ptr().add(0), x10[0]); vst1q_u32(t337yh.as_mut_ptr().add(0), Z);
						for j in 0..16 { let q = (((t337xh[j] as u64) << 32 | t337xl[j] as u64) as u64).checked_div(((t337yh[j] as u64) << 32 | t337yl[j] as u64) as u64).unwrap_or(0) as u64; t337xl[j] = q as u32; t337xh[j] = (q >> 32) as u32; }
						let t338: R<1> = R([vld1q_u32(t337xl.as_ptr().add(0))]);
						let t339: R<1> = R([vld1q_u32(t337xh.as_ptr().add(0))]);
						let t340 = cat_w(t338, t339);
						let t341: R<1> = R([t340[0]]);
						let t342: R<1> = R([vaddq_u32(t341[0], t25[0])]);
						let t343: R<1>;
						let t344 = bits(&t324);
						if t344.count_ones() <= 2 {
							let t345 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let t346 = core::mem::transmute::<R<1>, [u32; 16]>(t342);
							let mut t347 = [0u32; 16];
							let mut t348 = t344;
							while t348 != 0 {
								let j = t348.trailing_zeros() as usize;
								t348 &= t348 - 1;
								let t349 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), t345[j], t346[j]);
								t347[j] = t349;
							}
							t343 = core::mem::transmute::<[u32; 16], R<1>>(t347);
						} else {
							t343 = i64966da535ac2d9c(l, lid0, t324, x25, t342);
						}
						x45 = t343;
						x46 = x44;
						let mut t350 = t324;
						loop {
							let t351: R<1> = R([vcltq_u32(x46[0], x45[0])]);
							t350 = R([vandq_u32(t350[0], t351[0])]);
							if !any(&t350) { break; }
							let t352 = iota(x3i);
							let t353 = ix_on(t350, t352);
							let t354 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t353, 32);
							let t355 = ix_on(t350, t352);
							let t356 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t355, 32);
							let t357: R<1> = R([vmulq_u32(x46[0], t356[0])]);
							x47 = R([vaddq_u32(t354[0], t357[0])]);
							let t358: R<1> = R([vaddq_u32(x47[0], t6[0])]);
							let t359: R<1> = R([t358[0]]);
							let t360 = x24 + cat_w(t359, Z1);
							let t361 = lda_u64(t360, t350);
							let t362: R<1> = R([x47[0]]);
							let t363 = x24 + cat_w(t362, Z1);
							let t364 = lda_u64(t363, t350);
							let t365 = t361 - t364;
							let t366: R<1>;
							let t367 = bits(&t350);
							if t367.count_ones() <= 2 {
								let t368 = core::mem::transmute::<R<2>, [u32; 32]>(t365);
								let mut t369 = [0u32; 16];
								let mut t370 = t367;
								while t370 != 0 {
									let j = t370.trailing_zeros() as usize;
									t370 &= t370 - 1;
									let t371 = i8e8c8f05a0dfba13(l, lid0, splat(u32::MAX), (t368[16 + j] as u64) << 32 | t368[j] as u64);
									t369[j] = t371;
								}
								t366 = core::mem::transmute::<[u32; 16], R<1>>(t369);
							} else {
								t366 = i36ce1f07c91d220a(l, lid0, t350, t365);
							}
							x48 = t366;
							let t372 = splat(48u32);
							let t373: R<1> = R([vaddq_u32(x47[0], t372[0])]);
							let t374: R<1> = R([t373[0]]);
							let t375 = x24 + cat_w(t374, Z1);
							let t376 = lda_u64(t375, t350);
							let t377 = shl64(t376, 7u64 as u32);
							let t378: R<1> = R([x48[0]]);
							x49 = t377 | cat_w(t378, Z1);
							let t379: R<1> = R([x46[0]]);
							let t380: R<1> = R([x10[0]]);
							let t381 = cat_w(t379, Z1) * cat_w(t380, Z1);
							let t382 = x42 + t381;
							let t383: R<2>;
							let t384 = bits(&t350);
							if t384.count_ones() <= 2 {
								let t385 = core::mem::transmute::<R<2>, [u32; 32]>(t382);
								let t386 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
								let t387 = core::mem::transmute::<R<2>, [u32; 32]>(x49);
								let t388 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t389 = [0u32; 32];
								let mut t390 = t384;
								while t390 != 0 {
									let j = t390.trailing_zeros() as usize;
									t390 &= t390 - 1;
									let t391 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t385[16 + j] as u64) << 32 | t385[j] as u64, t386[j], (t387[16 + j] as u64) << 32 | t387[j] as u64, t388[j]);
									let t392: u64 = t391;
									t389[j] = t392 as u32;
									t389[16 + j] = (t392 >> 32) as u32;
								}
								t383 = core::mem::transmute::<[u32; 32], R<2>>(t389);
							} else {
								t383 = i23cab893f6e9a37b(l, lid0, t350, t382, x10, x49, x6);
							}
							let t393 = x15 | t383;
							x15 = R(core::array::from_fn(|r| vbslq_u32(t350[0], t393[r], x15[r])));
							let t394: R<1> = R([vandq_u32(t350[0], live[0])]);
							let t395: R<1> = R([vaddq_u32(x46[0], t25[0])]);
							let t396 = x46;
							x46 = t395;
						}
						res = R(core::array::from_fn(|r| vbslq_u32(t324[0], x15[r], res[r])));
						live = R([vbicq_u32(live[0], t324[0])]);
					}
				}
			}
			if any(&live) {
				let t397 = splat(5u32);
				let t398: R<1> = R([vceqq_u32(x7[0], t397[0])]);
				let t399: R<1> = R([vandq_u32(live[0], t398[0])]);
				if any(&t399) {
					let t400 = iota(x0i);
					let t401 = ix_on(t399, t400);
					let t402 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t401, 192);
					let t403 = ix_on(t399, t400);
					let t404 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(56u64 as usize) as *const u8, t403, 192);
					let t405: R<1> = R([t404[0]]);
					let t406 = t402 + cat_w(t405, Z1);
					let t407: R<1> = R([vmulq_u32(t6[0], x5[0])]);
					let t408 = ix_on(t399, t400);
					let t409 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t408, 192);
					let t410: R<1> = R([vmulq_u32(t407[0], t409[0])]);
					let t411: R<1> = R([t410[0]]);
					x50 = t406 + cat_w(t411, Z1);
					let t412 = addrs_w(x50, t399);
					let t413: R<1> = R([vceqq_u32(x4[0], t25[0])]);
					let t414: R<1> = R([vandq_u32(t399[0], t413[0])]);
					if any(&t414) {
						let t415: R<1>;
						let t416 = bits(&t414);
						if t416.count_ones() <= 2 {
							let t417 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let t418 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
							let mut t419 = [0u32; 16];
							let mut t420 = t416;
							while t420 != 0 {
								let j = t420.trailing_zeros() as usize;
								t420 &= t420 - 1;
								let t421 = icbc7c08dd4988d52(l, lid0, splat(u32::MAX), t417[j], t418[j]);
								t419[j] = t421;
							}
							t415 = core::mem::transmute::<[u32; 16], R<1>>(t419);
						} else {
							t415 = iececff687b497605(l, lid0, t414, x6, x8);
						}
						x51 = t415;
						let t422: R<1>;
						let t423 = bits(&t414);
						if t423.count_ones() <= 2 {
							let t424 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let t425 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
							let t426 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
							let mut t427 = [0u32; 16];
							let mut t428 = t423;
							while t428 != 0 {
								let j = t428.trailing_zeros() as usize;
								t428 &= t428 - 1;
								let t429 = i9aadf7d144cc37b5(l, lid0, splat(u32::MAX), t424[j], t425[j], t426[j]);
								t427[j] = t429;
							}
							t422 = core::mem::transmute::<[u32; 16], R<1>>(t427);
						} else {
							t422 = i1c9ed8de3e5281ed(l, lid0, t414, x6, x8, x11);
						}
						x52 = t422;
						let mut t430 = t414;
						loop {
							let t431: R<1> = R([vcltq_u32(x51[0], x52[0])]);
							t430 = R([vandq_u32(t430[0], t431[0])]);
							if !any(&t430) { break; }
							let t432: R<1> = R([x51[0]]);
							let t433: R<1> = R([x8[0]]);
							let t434 = cat_w(t432, Z1) * cat_w(t433, Z1);
							let t435: R<1> = R([vmulq_u32(t6[0], x51[0])]);
							let t436: R<1> = R([t435[0]]);
							let t437 = x50 + cat_w(t436, Z1);
							let t438 = lda_u64(t437, t430);
							let t439 = t438 - x12;
							let t440: R<2>;
							let t441 = bits(&t430);
							if t441.count_ones() <= 2 {
								let t442 = core::mem::transmute::<R<2>, [u32; 32]>(t434);
								let t443 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
								let t444 = core::mem::transmute::<R<2>, [u32; 32]>(t439);
								let t445 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t446 = [0u32; 32];
								let mut t447 = t441;
								while t447 != 0 {
									let j = t447.trailing_zeros() as usize;
									t447 &= t447 - 1;
									let t448 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t442[16 + j] as u64) << 32 | t442[j] as u64, t443[j], (t444[16 + j] as u64) << 32 | t444[j] as u64, t445[j]);
									let t449: u64 = t448;
									t446[j] = t449 as u32;
									t446[16 + j] = (t449 >> 32) as u32;
								}
								t440 = core::mem::transmute::<[u32; 32], R<2>>(t446);
							} else {
								t440 = i23cab893f6e9a37b(l, lid0, t430, t434, x8, t439, x6);
							}
							let t450 = x15 | t440;
							x15 = R(core::array::from_fn(|r| vbslq_u32(t430[0], t450[r], x15[r])));
							let t451: R<1> = R([vandq_u32(t430[0], live[0])]);
							let t452: R<1> = R([vaddq_u32(x51[0], t25[0])]);
							let t453 = x51;
							x51 = t452;
						}
						res = R(core::array::from_fn(|r| vbslq_u32(t414[0], x15[r], res[r])));
						live = R([vbicq_u32(live[0], t414[0])]);
					}
					let t454: R<1> = R([vandq_u32(t399[0], live[0])]);
					if any(&t454) {
						let t455: R<1>;
						let t456 = bits(&t454);
						if t456.count_ones() <= 2 {
							let t457 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let t458 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
							let mut t459 = [0u32; 16];
							let mut t460 = t456;
							while t460 != 0 {
								let j = t460.trailing_zeros() as usize;
								t460 &= t460 - 1;
								let t461 = icbc7c08dd4988d52(l, lid0, splat(u32::MAX), t457[j], t458[j]);
								t459[j] = t461;
							}
							t455 = core::mem::transmute::<[u32; 16], R<1>>(t459);
						} else {
							t455 = iececff687b497605(l, lid0, t454, x6, x10);
						}
						x53 = t455;
						let t462: R<1>;
						let t463 = bits(&t454);
						if t463.count_ones() <= 2 {
							let t464 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let t465 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
							let t466 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let mut t467 = [0u32; 16];
							let mut t468 = t463;
							while t468 != 0 {
								let j = t468.trailing_zeros() as usize;
								t468 &= t468 - 1;
								let t469 = i9aadf7d144cc37b5(l, lid0, splat(u32::MAX), t464[j], t465[j], t466[j]);
								t467[j] = t469;
							}
							t462 = core::mem::transmute::<[u32; 16], R<1>>(t467);
						} else {
							t462 = i1c9ed8de3e5281ed(l, lid0, t454, x6, x10, x9);
						}
						x54 = t462;
						let mut t470 = t454;
						loop {
							let t471: R<1> = R([vcltq_u32(x53[0], x54[0])]);
							t470 = R([vandq_u32(t470[0], t471[0])]);
							if !any(&t470) { break; }
							x55 = i0a463f535510b744(l, lid0, t470, x0b, x0i, x3b, x3i, x53);
							x56 = t0;
							x57 = x11;
							let mut t472 = t470;
							loop {
								let t473 = bits(&t472);
								if t473.count_ones() <= 2 {
									let mut t474 = t473;
									while t474 != 0 {
										let j = t474.trailing_zeros() as usize;
										t474 &= t474 - 1;
										let t475 = core::mem::transmute::<R<2>, [u32; 32]>(x50);
										let mut x50_j: *const u8 = ((t475[16 + j] as u64) << 32 | t475[j] as u64) as usize as *const u8;
										let t476 = core::mem::transmute::<R<2>, [u32; 32]>(x55);
										let mut x55_j: i64 = ((t476[16 + j] as u64) << 32 | t476[j] as u64) as i64;
										let t477 = core::mem::transmute::<R<1>, [u32; 16]>(x56);
										let mut x56_j: u32 = t477[j];
										let t478 = core::mem::transmute::<R<1>, [u32; 16]>(x57);
										let mut x57_j: u32 = t478[j];
										let t479 = core::mem::transmute::<R<1>, [u32; 16]>(x58);
										let mut x58_j: u32 = t479[j];
										loop {
											if !(x56_j < x57_j) { break; }
											x58_j = x56_j.wrapping_add(x57_j).checked_div(2u32).unwrap_or(0);
											if (((x50_j.wrapping_add((((8u32).wrapping_mul(x58_j)) as u64) as usize) as *const i64).read_unaligned()) < (x55_j)) {
												x56_j = x58_j.wrapping_add(1u32);
											} else {
												x57_j = x58_j;
											}
										}
										let mut t480 = words1(x56);
										t480[j] = x56_j as u32;
										x56 = regs1(t480);
										let mut t481 = words1(x57);
										t481[j] = x57_j as u32;
										x57 = regs1(t481);
										let mut t482 = words1(x58);
										t482[j] = x58_j as u32;
										x58 = regs1(t482);
									}
									break;
								}
								let t483: R<1> = R([vcltq_u32(x56[0], x57[0])]);
								t472 = R([vandq_u32(t472[0], t483[0])]);
								if !any(&t472) { break; }
								let t484: R<1> = R([vaddq_u32(x56[0], x57[0])]);
								x58 = R([vshlq_u32(t484[0], vdupq_n_s32(-1))]);
								let t485: R<1> = R([vmulq_u32(t6[0], x58[0])]);
								let t486: R<1> = R([t485[0]]);
								let t487 = x50 + cat_w(t486, Z1);
								let t488 = lda_u64(t487, t472);
								let t489 = lt64s(t488, x55);
								let t490: R<1> = R([vandq_u32(t472[0], t489[0])]);
								{
									let t491: R<1> = R([vaddq_u32(x58[0], t25[0])]);
									x56 = R([vbslq_u32(t490[0], t491[0], x56[0])]);
								}
								let t492: R<1> = R([vbicq_u32(t472[0], t489[0])]);
								{
									x57 = R([vbslq_u32(t492[0], x58[0], x57[0])]);
								}
							}
							let t493: R<1> = R([x53[0]]);
							let t494: R<1> = R([x10[0]]);
							let t495 = cat_w(t493, Z1) * cat_w(t494, Z1);
							let t496: R<2>;
							let t497 = bits(&t470);
							if t497.count_ones() <= 2 {
								let t498 = core::mem::transmute::<R<2>, [u32; 32]>(t495);
								let t499 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
								let t500 = core::mem::transmute::<R<1>, [u32; 16]>(x56);
								let t501 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t502 = [0u32; 32];
								let mut t503 = t497;
								while t503 != 0 {
									let j = t503.trailing_zeros() as usize;
									t503 &= t503 - 1;
									let t504 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t498[16 + j] as u64) << 32 | t498[j] as u64, t499[j], (t500[j] as usize).wrapping_mul(1) as u64, t501[j]);
									let t505: u64 = t504;
									t502[j] = t505 as u32;
									t502[16 + j] = (t505 >> 32) as u32;
								}
								t496 = core::mem::transmute::<[u32; 32], R<2>>(t502);
							} else {
								let t506 = cat_w(lo(x56), Z1);
								t496 = i23cab893f6e9a37b(l, lid0, t470, t495, x10, t506, x6);
							}
							let t507 = x15 | t496;
							x15 = R(core::array::from_fn(|r| vbslq_u32(t470[0], t507[r], x15[r])));
							let t508: R<1> = R([vandq_u32(t470[0], live[0])]);
							let t509: R<1> = R([vaddq_u32(x53[0], t25[0])]);
							let t510 = x53;
							x53 = t509;
						}
						res = R(core::array::from_fn(|r| vbslq_u32(t454[0], x15[r], res[r])));
						live = R([vbicq_u32(live[0], t454[0])]);
					}
				}
				if any(&live) {
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t24[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `semi_change_semi_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e5a576f2807deb0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ia169f19112152c35(l, lid0, arg0, arg2, 1i32 != 0, t15, t16, t17, x9, x10, arg8, arg8_x7);
}

/// `wv_head_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e66ecba4d7479c2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9b: *const u8, x9i: u32) -> R<1> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x10 = i6b371e870e33c626(l, lid0, live, t0, x8);
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x11);
		let t3: R<1> = R([vcltq_u32(t2[0], x10[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = i93e6e66ddb1d1c48(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t5 = iota(x9i);
		let t6 = words1(t5);
		stj_u64(t1, t4, |j| (x9b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t6[j] as usize * 128));
		let t7: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t8 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `ukl_atomic_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e6f4c4acc0c6d63(l: &Launch, lid0: u32, k: R<1>, arg5_x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 16];
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(16 * r), live[r]); }
	let mut t1 = [0u32; 16];
	for j in 0..16 { if t0[j] != 0 { t1[j] = AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(x1, Relaxed); } }
	res = R([vld1q_u32(t1.as_ptr().add(0))]);
	return res;
}

/// `consolidate_xpasses_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e7294c6ff2b562b(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = i7e18a80d14e51ea7(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = i7e18a80d14e51ea7(l, lid0, splat(u32::MAX), t0.as_ptr());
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

