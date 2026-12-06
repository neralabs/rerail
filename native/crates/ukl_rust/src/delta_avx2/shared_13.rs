//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_ranges_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ab3422b6012dd92(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i54ce8d1602b191d5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t21 = splat(8u32);
		let t22: R<1> = R([vaddq_u32(t20[0], t21[0])]);
		let t23: R<1> = R([vcltq_u32(t0[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ic38f217fa0734f66(l, lid0, t24, t11.as_ptr() as *const u8, 0u32, x13);
			let t26 = bits(&t24);
			if t26.count_ones() <= 2 {
				let mut t27 = t26;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t29: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120));
					if06b8ef10f4b7d90(l, lid0, x13, t28, t29, x10.wrapping_add(j as u32));
				}
			} else {
				i62b18ab8fea6f35a(l, lid0, t24, x13, t19.as_ptr() as *const u8, 0u32, t25.as_ptr() as *const u8, 0u32, x10);
			}
		}
		let t30 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t13);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 216);
		let t33 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t34 = ix_on(live, t13);
		let t35 = ld_u32((t33.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t34, 216);
		let t36: R<1> = R([vaddq_u32(t32[0], t35[0])]);
		let t37 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t38: R<1> = R([vmulq_u32(t36[0], t37[0])]);
		let t39: R<1> = R([vcltq_u32(t0[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
		if any(&t40) {
			let t41 = id5ea74a56baa53b1(l, lid0, t40, t11.as_ptr() as *const u8, 0u32, x13);
			let t42 = ix_on(t40, t13);
			let t43 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t42, 64);
			let t44 = ix_on(t40, t13);
			let t45 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t44, 104);
			let t46 = ix_on(t40, t13);
			let t47 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t46, 104);
			let t48: R<1>;
			let t49 = bits(&t40);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
				let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
				let mut t53 = [0u32; 8];
				let mut t54 = t49;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, 32u32, t51[j], t52[j]);
					t53[j] = t55;
				}
				t48 = core::mem::transmute::<[u32; 8], R<1>>(t53);
			} else {
				t48 = i869658fcd4733343(l, lid0, t40, t43, 32u32, t45, t47);
			}
			iff6d9472492c11ee(l, lid0, t40, x13, t19.as_ptr() as *const u8, 0u32, t41.as_ptr() as *const u8, 0u32, t48, x10);
		}
	}
}

/// `ix_ordered`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3af3ceb5f3563f73(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ia5efe7b374f5c47b(l, lid0, live, x0, x1, x2);
	res = (x0.wrapping_add((t0.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `shape_ix_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b4fe6801cb6dab9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	x4 = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = 0u32;
	loop {
		if !(x5 < x4) { break; }
		(x2.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x3.wrapping_add(8u32).wrapping_add(x5) as u64) as usize) as *const u8).read_unaligned() as u32);
		let t0 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `wv_claimant`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ba1f9af36165026(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: u32, x10: u32) -> R<1> {
	let [mut x11, mut x12] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = iota(x8);
	let t2 = splat(3u32);
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x6 as *const u8, t4, 1);
	let t6: R<1> = R([vshlq_u32(t5[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
	let t7 = splat(6u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ia86fc9e79bc454af(l, lid0, splat(u32::MAX), x1, x4, x6, x8.wrapping_add(j as u32), x9);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t11 = i1dfa2587f22159a6(l, lid0, t9, x1, x4, x6, t1, x9);
		}
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vceqq_u32(t11[0], t16[0])]);
		t10 = R([vbslq_u32(t9[0], t17[0], t10[0])]);
	}
	let t18: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		let t19 = splat(4294967295u32);
		res = R([vbslq_u32(t18[0], t19[0], res[0])]);
		live = R([vbicq_u32(live[0], t18[0])]);
	}
	if any(&live) {
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, x8.wrapping_add(j as u32), 0u32);
				t22[j] = t24;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t22);
		} else {
			let t25 = splat64(x6 as usize as u64);
			let t26 = Z1;
			t20 = i5eb6b67aede8ef98(l, lid0, live, t25, t1, t26);
		}
		let t27 = ix_on(live, t20);
		let t28 = ld_u32(x6 as *const u8, t27, 1);
		let t29: R<1>;
		let t30 = bits(&live);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = iefafc038501827ae(l, lid0, splat(u32::MAX), x1, t31[j], x9);
				t32[j] = t34;
			}
			t29 = core::mem::transmute::<[u32; 8], R<1>>(t32);
		} else {
			let t35 = splat64(x1 as usize as u64);
			let t36 = splat(x9);
			t29 = if5c1a8d9aa4812fb(l, lid0, live, t35, t28, t36);
		}
		x11 = t29;
		let t37: R<1>;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let mut t39 = [0u32; 8];
			let mut t40 = t38;
			while t40 != 0 {
				let j = t40.trailing_zeros() as usize;
				t40 &= t40 - 1;
				let t41 = i50321490c9300ff2(l, lid0, splat(u32::MAX), x1, x4, x6, x8.wrapping_add(j as u32), x9, x10);
				t39[j] = vgetq_lane_u32::<0>(t41[0]);
			}
			t37 = core::mem::transmute::<[u32; 8], R<1>>(t39);
		} else {
			t37 = i3c9670dfa41a49a7(l, lid0, live, x1, x4, x6, t1, x9, x10);
		}
		x12 = i7ab512c7377aa9a8(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, t1, x11, t37, x9, x10);
		let t42 = splat(4294967295u32);
		let t43: R<1> = R([vcneq_u32(x12[0], t42[0])]);
		let t44 = splat(4u32);
		let t45: R<1> = R([vmulq_u32(t44[0], x12[0])]);
		let t46 = Z1;
		let t47: R<1> = R([vaddq_u32(t45[0], t46[0])]);
		let t48: R<1> = R([vmulq_u32(t44[0], t47[0])]);
		let t49 = splat(384u32);
		let t50: R<1> = R([vaddq_u32(t49[0], t48[0])]);
		let t51 = ix_on(live, t50);
		let t52 = ld_u32(x7 as *const u8, t51, 1);
		let t53 = iota(x8.wrapping_add(1u32));
		let t54: R<1> = R([vceqq_u32(t52[0], t53[0])]);
		let t55: R<1> = R([vandq_u32(t43[0], t54[0])]);
		let mut t56 = Z1;
		let t57: R<1> = R([vandq_u32(live[0], t55[0])]);
		let t58: R<1> = R([vbicq_u32(live[0], t55[0])]);
		{
			t56 = R([vbslq_u32(t57[0], x12[0], t56[0])]);
		}
		{
			t56 = R([vbslq_u32(t58[0], t42[0], t56[0])]);
		}
		res = R([vbslq_u32(live[0], t56[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_reg`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3baf8410a39a5cfd(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(56u64 as u32) as u32;
	return res;
}

/// `ord_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3bc1f18c01000776(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4 = splat(x1);
	let t5: R<1> = R([vcltq_u32(t3[0], t4[0])]);
	let mut t6 = Z1;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
	}
	{
		let t10 = splat(x1);
		t6 = R([vbslq_u32(t8[0], t10[0], t6[0])]);
	}
	x4 = t6;
	x5 = x3;
	x6 = x3;
	let mut t11 = live;
	loop {
		let t12: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t11 = R([vandq_u32(t11[0], t12[0])]);
		if !any(&t11) { break; }
		let t13: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t14: R<1> = R([vandq_u32(t11[0], t13[0])]);
		let mut t15: R<1> = t13;
		if any(&t14) {
			let t16 = ia09bbbf3a58217a3(l, lid0, t14, x0, x6, x2);
			t15 = R([vbslq_u32(t14[0], t16[0], t15[0])]);
		}
		let mut t17 = Z1;
		let t18: R<1> = R([vandq_u32(t11[0], t15[0])]);
		let t19: R<1> = R([vbicq_u32(t11[0], t15[0])]);
		{
			let t20 = splat(1u32);
			t17 = R([vbslq_u32(t18[0], t20[0], t17[0])]);
		}
		{
			let t21 = Z1;
			t17 = R([vbslq_u32(t19[0], t21[0], t17[0])]);
		}
		let t22: R<1> = R([vaddq_u32(x5[0], t17[0])]);
		x5 = R([vbslq_u32(t11[0], t22[0], x5[0])]);
		let t23: R<1> = R([vandq_u32(t11[0], live[0])]);
		let t24 = splat(1u32);
		let t25: R<1> = R([vaddq_u32(x6[0], t24[0])]);
		let t26 = x6;
		x6 = t25;
	}
	res = x5;
	return res;
}

/// `k0_is_shape`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3beb5c014bc79acd(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = eq64((*x0)[28], splat64(0i64 as u64));
	let t1: R<1> = R([vbicq_u32(live[0], t0[0])]);
	let mut t2: R<1> = t0;
	if any(&t1) {
		let t3 = ie45fceed5208af2e(l, lid0, t1, &mut (*x0), x1);
		let t4 = splat(18u32);
		let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
		t2 = R([vbslq_u32(t1[0], t5[0], t2[0])]);
	}
	let t6: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		x2 = i6eb5371ad02ea953(l, lid0, live, &mut (*x0), x1, 2u32);
		let t8 = splat(4294967295u32);
		let t9: R<1> = R([vcneq_u32(x2[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
		let mut t11: R<1> = t9;
		if any(&t10) {
			let t12 = i38555f512d713716(l, lid0, t10, &mut (*x0), x2);
			let t13 = eq64(t12, (*x0)[28]);
			t11 = R([vbslq_u32(t10[0], t13[0], t11[0])]);
		}
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_nodes`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c46e1469933f40d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(40usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_port`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c9670dfa41a49a7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32, x5: u32) -> R<1> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i59f27088b8cc8d38(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = splat64(x2 as usize as u64);
	let t1 = splat(2u32);
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x2 as *const u8, t3, 1);
	let t5 = splat(0i32 as u32);
	let t6: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t4[0]), vreinterpretq_s32_u32(t5[0]))]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	let mut t8: R<1> = t6;
	if any(&t7) {
		let t9: R<1>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ia86fc9e79bc454af(l, lid0, splat(u32::MAX), x0, x1, x2, t11[j], x4);
				t12[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			t9 = i1dfa2587f22159a6(l, lid0, t7, x0, x1, x2, x3, x4);
		}
		let t15 = splat(4294967295u32);
		let t16: R<1> = R([vceqq_u32(t9[0], t15[0])]);
		t8 = R([vbslq_u32(t7[0], t16[0], t8[0])]);
	}
	x7 = t8;
	let mut t17 = Z1;
	let t18: R<1> = R([vandq_u32(live[0], x7[0])]);
	let t19: R<1> = R([vbicq_u32(live[0], x7[0])]);
	{
		let t20 = splat(2147483648u32);
		t17 = R([vbslq_u32(t18[0], t20[0], t17[0])]);
	}
	{
		let t21 = Z1;
		t17 = R([vbslq_u32(t19[0], t21[0], t17[0])]);
	}
	res = R([vorrq_u32(x6[0], t17[0])]);
	return res;
}

/// `probe_price`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cb689788e56046e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8] = [Z1; 3];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x5[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = i8606449c724b172b(l, lid0, t0, t3, x5);
		let t5: R<1> = R([x2[0]]);
		let t6 = splat(15u32);
		x7 = R([vandq_u32(t5[0], t6[0])]);
		let t7 = iota(0u32);
		let t8 = ix_on(t0, t7);
		let t9 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t8, 80);
		let t10: R<1> = R([vtstq_u32(t9[0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(t0[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(t0[0], t10[0])]);
		if any(&t12) {
			let t14 = Z1;
			let t15: R<1> = R([vcgtq_u32(x3[0], t14[0])]);
			let t16 = ix_on(t12, t7);
			let t17 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t16, 80);
			let t18 = splat(8u32);
			let t19: R<1> = R([vmulq_u32(t18[0], x7[0])]);
			let t20 = splat(648u32);
			let t21: R<1> = R([vaddq_u32(t20[0], t19[0])]);
			let t22: R<1> = R([t21[0]]);
			let t23 = t17 + cat_w(t22, Z1);
			let t24 = lda_u64(t23, t12);
			let t25 = ne64(t24, splat64(0u64));
			let t26: R<1> = R([vandq_u32(t15[0], t25[0])]);
			let t27: R<1> = R([vshrq_n_u32::<31>(t26[0])]);
			t11 = R([vbslq_u32(t12[0], t27[0], t11[0])]);
		}
		if any(&t13) {
			let t28: R<1>;
			let t29 = bits(&t13);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t32 = [0u32; 8];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34: *const u8 = ((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t35 = i1b7af77037dc3ee4(l, lid0, splat(u32::MAX), t34, (t30[8 + j] as u64) << 32 | t30[j] as u64, t31[j]);
					t32[j] = if t35 { u32::MAX } else { 0 };
				}
				t28 = core::mem::transmute::<[u32; 8], R<1>>(t32);
			} else {
				t28 = i44c7eb0feb761f61(l, lid0, t13, t4.as_ptr() as *const u8, 0u32, x2, x3);
			}
			let t36: R<1> = R([vshrq_n_u32::<31>(t28[0])]);
			t11 = R([vbslq_u32(t13[0], t36[0], t11[0])]);
		}
		x8 = R([vtstq_u32(t11[0], t11[0])]);
		let mut t37 = Z2;
		let t38: R<1> = R([vandq_u32(t0[0], x8[0])]);
		let t39: R<1> = R([vbicq_u32(t0[0], x8[0])]);
		{
			let t40 = splat64(1u64);
			t37 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t40[r], t37[r])));
		}
		if any(&t39) {
			let t41 = ix_on(t39, t7);
			let t42 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t41, 80);
			let t43 = ix_on(t39, t7);
			let t44 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t43, 80);
			let t45: R<1> = R([vsubq_u32(t42[0], t44[0])]);
			let t46 = cat_w(lo(t45), Z1);
			t37 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t46[r], t37[r])));
		}
		let t47 = x4 + t37;
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t47[r], x4[r])));
		let t48 = ix_on(t0, t7);
		x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t48, 80);
		let t49: R<1> = R([vandq_u32(t0[0], live[0])]);
	}
	res = x4;
	return res;
}

/// `wave_head_size_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cc019015879edae(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `probe_below`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ceeef90e12ee1bb(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: i64) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(184usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(192usize) as *mut i64).write_unaligned(x2);
}

/// `rr_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d0fc5d036c0fbdf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i8b8f2f81eb506d91(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i36459058a5d01fbd(l, lid0, splat(u32::MAX), x0, t5[j]);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = splat64(x0 as usize as u64);
			t3 = ifafffa1b7f841489(l, lid0, t0, t9, x3);
		}
		let t10 = splat(x2);
		let t11: R<1> = R([vceqq_u32(t3[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			res = R([vbslq_u32(t12[0], x3[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t13: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t14: R<1>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i12baef0a07bfcedf(l, lid0, splat(u32::MAX), x0, x1, t16[j]);
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			let t21 = splat(x1);
			t14 = iaac5add01b2a5aa3(l, lid0, t13, t20, t21, x3);
		}
		x3 = t14;
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t22[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `text_byte`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d2e7eeda0beb197(l: &Launch, lid0: u32, x0: *const u8) -> i32 {
	let mut live = splat(u32::MAX);
	let mut res: i32 = 0;
	if (((x0.wrapping_add(36usize) as *const u32).read_unaligned()) == ((x0.wrapping_add(32usize) as *const u32).read_unaligned())) {
		let t0 = i20314e11e3ac2a15(l, lid0, x0, x0.wrapping_add(24usize), x0.wrapping_add(28usize));
		(x0.wrapping_add(32usize) as *mut u32).write_unaligned(t0);
		(x0.wrapping_add(36usize) as *mut u32).write_unaligned(0u32);
		if (((x0.wrapping_add(32usize) as *const u32).read_unaligned()) == (0u32)) {
			res = -1i32;
			return res;
		}
		if (((x0.wrapping_add(32usize) as *const u32).read_unaligned()) == (4294967295u32)) {
			res = -2i32;
			return res;
		}
	}
	let t1 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	(x0.wrapping_add(36usize) as *mut u32).write_unaligned((x0.wrapping_add(36usize) as *const u32).read_unaligned().wrapping_add(1u32));
	res = ((x0.wrapping_add(28usize) as *const u32).read_unaligned().wrapping_shr(8u32.wrapping_mul(t1) as u32) & 255u32) as i32;
	return res;
}

/// `semi_change_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d5e504d33c391a9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ib6dea6191f6242a9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib6dea6191f6242a9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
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

/// `sk_group_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d6761e015c14399(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let mut x13 = Z2;
	let mut live = splat(u32::MAX);
	x9 = iae1f517d99912b43(l, lid0, splat(u32::MAX), x3, x4);
	if ((x9) == (0u32)) {
		return;
	}
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) != (3u64)) {
		if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
		} else {
			let t0 = iota(x6);
			let t1 = Z1;
			let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
			let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
			if any(&t3) {
				icffaeb12d5cf539c(l, lid0, t3, x0, x1, x2, x3, x4, x5, 0u32, x9);
			}
		}
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		return;
	}
	x10 = (x0 as *const u64).read_unaligned();
	let t4: u32;
	if ((x10) < (((x9) as u64))) {
		t4 = x10 as u32;
	} else {
		t4 = x9;
	}
	x11 = t4;
	x12 = x6;
	loop {
		let t5 = iota(x12);
		let t6 = splat(x11);
		let t7: R<1> = R([vcltq_u32(t5[0], t6[0])]);
		if !all(&t7) { break; }
		let t8 = splat64(x3 as usize as u64);
		let t9 = splat(x4);
		let t10 = splat(1u32);
		let t11 = i5d27fc58b0be2896(l, lid0, splat(u32::MAX), t8, t9, t5, t10);
		let t12: R<1> = R([t11[0]]);
		let t13 = splat64(x1 as usize as u64);
		let t14 = splat(x2);
		let t15 = splat(x5);
		let t16 = i4804dd4dc680e9c6(l, lid0, splat(u32::MAX), t13, t14, t12, t15);
		x13 = i2359ab7ea0ed9f54(l, lid0, splat(u32::MAX), t16);
		let t17 = ie2ce9d5c0b08a4d6(l, lid0, splat(u32::MAX), x13);
		let t18 = i8fa391c66739d81b(l, lid0, splat(u32::MAX), x13);
		let t19: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t18[0])))]);
		i53125de833df590d(l, lid0, splat(u32::MAX), x0.wrapping_add(336usize), t17, t19);
		let t20 = i5aa00a19c3fbfef0(l, lid0, splat(u32::MAX), x13);
		let t21 = i29557fe04999b2a7(l, lid0, splat(u32::MAX), x13);
		let t22 = if322c36acae7367f(l, lid0, splat(u32::MAX), t20, t21);
		if95734dc60f87a8b(l, lid0, splat(u32::MAX), x0.wrapping_add(51536usize), t22);
		x12 = x12.wrapping_add(x7);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x12);
		let t25 = splat(x11);
		let t26: R<1> = R([vcltq_u32(t24[0], t25[0])]);
		t23 = R([vandq_u32(t23[0], t26[0])]);
		if !any(&t23) { break; }
		let t27: R<2>;
		let t28 = bits(&t23);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 16];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i7a883994139c7412(l, lid0, splat(u32::MAX), x3, x4, x12.wrapping_add(j as u32), 1u32);
				t29[j] = vgetq_lane_u32::<0>(t31[0]);
				t29[8 + j] = vgetq_lane_u32::<0>(t31[1]);
			}
			t27 = core::mem::transmute::<[u32; 16], R<2>>(t29);
		} else {
			let t32 = splat64(x3 as usize as u64);
			let t33 = splat(x4);
			let t34 = splat(1u32);
			t27 = i5d27fc58b0be2896(l, lid0, t23, t32, t33, t24, t34);
		}
		let t35: R<1> = R([t27[0]]);
		let t36 = splat64(x1 as usize as u64);
		let t37 = splat(x2);
		let t38 = splat(x5);
		let t39 = i4804dd4dc680e9c6(l, lid0, t23, t36, t37, t35, t38);
		let t40: R<2>;
		let t41 = bits(&t23);
		if t41.count_ones() <= 2 {
			let t42 = core::mem::transmute::<R<2>, [u32; 16]>(t39);
			let mut t43 = [0u32; 16];
			let mut t44 = t41;
			while t44 != 0 {
				let j = t44.trailing_zeros() as usize;
				t44 &= t44 - 1;
				let t45 = i39a4a961c3a90a2e(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64);
				let t46: u64 = t45;
				t43[j] = t46 as u32;
				t43[8 + j] = (t46 >> 32) as u32;
			}
			t40 = core::mem::transmute::<[u32; 16], R<2>>(t43);
		} else {
			t40 = i2359ab7ea0ed9f54(l, lid0, t23, t39);
		}
		x13 = t40;
		let t47: R<1>;
		let t48 = bits(&t23);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t50 = [0u32; 8];
			let mut t51 = t48;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = i55fab4fe745dd830(l, lid0, splat(u32::MAX), (t49[8 + j] as u64) << 32 | t49[j] as u64);
				t50[j] = t52;
			}
			t47 = core::mem::transmute::<[u32; 8], R<1>>(t50);
		} else {
			t47 = ie2ce9d5c0b08a4d6(l, lid0, t23, x13);
		}
		let t53: R<1>;
		let t54 = bits(&t23);
		if t54.count_ones() <= 2 {
			let t55 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t56 = [0u32; 8];
			let mut t57 = t54;
			while t57 != 0 {
				let j = t57.trailing_zeros() as usize;
				t57 &= t57 - 1;
				let t58 = i9ef947b75eb11bf3(l, lid0, splat(u32::MAX), (t55[8 + j] as u64) << 32 | t55[j] as u64);
				t56[j] = t58 as u32;
			}
			t53 = core::mem::transmute::<[u32; 8], R<1>>(t56);
		} else {
			t53 = i8fa391c66739d81b(l, lid0, t23, x13);
		}
		let t59: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t53[0])))]);
		i53125de833df590d(l, lid0, t23, x0.wrapping_add(336usize), t47, t59);
		let t60: R<1>;
		let t61 = bits(&t23);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i3baf8410a39a5cfd(l, lid0, splat(u32::MAX), (t62[8 + j] as u64) << 32 | t62[j] as u64);
				t63[j] = t65;
			}
			t60 = core::mem::transmute::<[u32; 8], R<1>>(t63);
		} else {
			t60 = i5aa00a19c3fbfef0(l, lid0, t23, x13);
		}
		let t66: R<1>;
		let t67 = bits(&t23);
		if t67.count_ones() <= 2 {
			let t68 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t69 = [0u32; 8];
			let mut t70 = t67;
			while t70 != 0 {
				let j = t70.trailing_zeros() as usize;
				t70 &= t70 - 1;
				let t71 = i1b82f67f19904546(l, lid0, splat(u32::MAX), (t68[8 + j] as u64) << 32 | t68[j] as u64);
				t69[j] = t71;
			}
			t66 = core::mem::transmute::<[u32; 8], R<1>>(t69);
		} else {
			t66 = i29557fe04999b2a7(l, lid0, t23, x13);
		}
		let t72: R<1>;
		let t73 = bits(&t23);
		if t73.count_ones() <= 2 {
			let t74 = core::mem::transmute::<R<1>, [u32; 8]>(t60);
			let t75 = core::mem::transmute::<R<1>, [u32; 8]>(t66);
			let mut t76 = [0u32; 8];
			let mut t77 = t73;
			while t77 != 0 {
				let j = t77.trailing_zeros() as usize;
				t77 &= t77 - 1;
				let t78 = i02c133942fbd0384(l, lid0, splat(u32::MAX), t74[j], t75[j]);
				t76[j] = t78;
			}
			t72 = core::mem::transmute::<[u32; 8], R<1>>(t76);
		} else {
			t72 = if322c36acae7367f(l, lid0, t23, t60, t66);
		}
		if95734dc60f87a8b(l, lid0, t23, x0.wrapping_add(51536usize), t72);
		let t79: R<1> = R([vandq_u32(t23[0], live[0])]);
		x12 = x12.wrapping_add(x7);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
	} else {
		let t80 = iota(x6);
		let t81 = Z1;
		let t82: R<1> = R([vceqq_u32(t80[0], t81[0])]);
		let t83: R<1> = R([vandq_u32(live[0], t82[0])]);
		{
			if any(&t83) { (x0 as *mut u64).write_unaligned(x10.wrapping_sub(x11 as u64)); }
		}
	}
	if ((x11) != (0u32)) {
		x14 = x6;
		loop {
			let t84 = iota(x14);
			let t85 = splat(256u32);
			let t86: R<1> = R([vcltq_u32(t84[0], t85[0])]);
			if !all(&t86) { break; }
			let t87 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let t88: R<1> = R(core::array::from_fn(|r| vldw_u8((t87 as *const u8).add(8 * r))));
			let t89 = splat(32u32);
			let t90: R<1> = R([vcleq_u32(t88[0], t89[0])]);
			if any(&t90) {
				let t91 = i4fcc8480e509d425(l, lid0, t90, x0, t84);
				let t92 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t90) {
					stjf_u8(t91, |j| (t92 as *mut u8).add(j));
				} else {
					stj_u8(t90, t91, |j| (t92 as *mut u8).add(j) as *mut u8);
				}
			}
			x14 = x14.wrapping_add(x7);
		}
		let mut t93 = live;
		loop {
			let t94 = iota(x14);
			let t95 = splat(256u32);
			let t96: R<1> = R([vcltq_u32(t94[0], t95[0])]);
			t93 = R([vandq_u32(t93[0], t96[0])]);
			if !any(&t93) { break; }
			let t97 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let mut t98: R<1>;
			if all(&t93) {
				t98 = R(core::array::from_fn(|r| vldw_u8((t97 as *const u8).add(8 * r))));
			} else {
				let t99 = ix_on(t93, t94);
				t98 = ld_u8(x0.wrapping_add(80usize) as *const u8, t99, 1);
			}
			let t100 = splat(32u32);
			let t101: R<1> = R([vcleq_u32(t98[0], t100[0])]);
			let t102: R<1> = R([vandq_u32(t93[0], t101[0])]);
			if any(&t102) {
				let t103 = i4fcc8480e509d425(l, lid0, t102, x0, t94);
				let t104 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t102) {
					stjf_u8(t103, |j| (t104 as *mut u8).add(j));
				} else {
					stj_u8(t102, t103, |j| (t104 as *mut u8).add(j) as *mut u8);
				}
			}
			let t105: R<1> = R([vandq_u32(t93[0], live[0])]);
			x14 = x14.wrapping_add(x7);
		}
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
}

/// `ch_view_node_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d6e11819a6812e6(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (2u32)) {
		t0 = 3u32;
	} else {
		let t1: u32;
		if ((x0) == (3u32)) {
			t1 = 2u32;
		} else {
			let t2: u32;
			if ((x0) == (6u32)) {
				t2 = 4294967295u32;
			} else {
				t2 = 1u32;
			}
			t1 = t2;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `pl_init`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d7f4ce18a0168fa(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1f: u32, x1s: u32) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(0u64);
	let t1: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(0u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| (x0 as *mut u8).add(t2[j] as usize * 1));
	let t3: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(8u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t4 = words1(t3);
	stj_u64(live, t0, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
	let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(408u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t6 = words1(t5);
	stj_u64(live, t0, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
	let t7 = Z1;
	let t8: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(16u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t9 = words1(t8);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t9[j] as usize * 1));
	let t10: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(20u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t11 = words1(t10);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(416u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t13 = words1(t12);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
	let t14: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(420u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t15 = words1(t14);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	x2 = 0u32;
	loop {
		if !(x2 < 64u32) { break; }
		let t16 = splat((x2 as u8) as u32);
		let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(24u32).wrapping_add(x2)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t18 = words1(t17);
		stj_u8(live, t16, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
		let t19 = splat(0u8 as u32);
		let t20: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(88u32).wrapping_add(x2)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t21 = words1(t20);
		stj_u8(live, t19, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(152u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t23 = words1(t22);
		stj_u32(live, t7, |j| (x0 as *mut u8).add(t23[j] as usize * 1));
		let t24: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(424u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t25 = words1(t24);
		stj_u32(live, t7, |j| (x0 as *mut u8).add(t25[j] as usize * 1));
		let t26: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(680u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t27 = words1(t26);
		stj_u32(live, t7, |j| (x0 as *mut u8).add(t27[j] as usize * 1));
		let t28: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(936u32).wrapping_add(8u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t29 = words1(t28);
		stj_u64(live, t0, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
		let t30 = splat(4294967295u32);
		let t31: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(1448u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t32 = words1(t31);
		stj_u32(live, t30, |j| (x0 as *mut u8).add(t32[j] as usize * 1));
		let t33 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `order_fences_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d873504005ab2af(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i8d88ab761830e461(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8d88ab761830e461(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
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

/// `clif_rel_group`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d892b08e7df27b8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u64) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u64 = 0;
	let mut x19: u8 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u64 = 0;
	let mut x36: u64 = 0;
	let mut x37: u64 = 0;
	let mut x38: u64 = 0;
	let mut x39: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u64;
	x4 = x1;
	x5 = x2;
	x6 = x3 as u32;
	x9 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x10 = (x9 as i32) as u32;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	x13 = x10.wrapping_mul(8u32);
	x14 = x12.wrapping_add(x13);
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	x7 = x14.wrapping_add(x16);
	x17 = (x0.wrapping_add((x7.wrapping_add(36u32) as u64) as usize) as *const u32).read_unaligned();
	x18 = x17 as u64;
	x19 = (x18 == 0u64) as u8;
	if ((((x19) as i32)) != (0i32)) {
		x20 = 0u64;
		x21 = x20;
		x8 = x21;
	} else {
		x22 = (x0.wrapping_add((x7.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
		x23 = x6 & x22;
		x24 = (x0.wrapping_add((x7.wrapping_add(32u32) as u64) as usize) as *const u32).read_unaligned();
		x25 = (x24 as i32) as u32;
		x26 = x7.wrapping_add(32u32);
		x27 = x26 & (18446744073709551612u64 as u32);
		x28 = x25.wrapping_mul(4u32);
		x29 = x27.wrapping_add(x28);
		let t0: u32;
		if ((2u32) < (32u32)) {
			t0 = x23.wrapping_shl(2u32 as u32);
		} else {
			t0 = 0u32;
		}
		x30 = t0;
		x31 = x29.wrapping_add(x30);
		x32 = (x0.wrapping_add((x31 as u64) as usize) as *const u32).read_unaligned();
		x33 = (x0.wrapping_add((x31.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x34 = x33.wrapping_sub(x32);
		x35 = x32 as u64;
		x36 = x35.wrapping_shl(32u64 as u32);
		x37 = x34 as u64;
		x38 = x36 | x37;
		x39 = x38;
		x8 = x39;
	}
	res = x8;
	return res;
}

/// `k0_pass_stmts_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3dbfe988373f4a81(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x20, mut x26, mut x27_0, mut x27_4] = [Z1; 4];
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
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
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
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x16);
	x19 = i6fb247a44eee1e74(l, lid0, splat(u32::MAX), x15, x18);
	let t15 = iabd999a9a86e77a5(l, lid0, splat(u32::MAX), x18);
	let t16: u32;
	if ((x19) > (0u32)) {
		t16 = x19;
	} else {
		t16 = 1u32;
	}
	let t17 = ia847df80af381a4b(l, lid0, splat(u32::MAX), arg5, 2u32, t15.wrapping_add(44u32.wrapping_mul(t16)) as u64);
	if !(t17) {
		return;
	}
	let t18 = Z1;
	x20 = t18;
	x21 = 0u32;
	loop {
		if !(x21 < x13) { break; }
		let t19 = splat((x15.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as usize) as *const u32).read_unaligned());
		x20 = R([vaddq_u32(x20[0], t19[0])]);
		let t20 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t21 = i6ff23ecfa78ca21a(l, lid0, arg0, x16, x17, x13);
	x23 = i8c2e34f872a36041(l, lid0, arg0, x16, x13);
	x24 = 0u32;
	loop {
		if !(x24 < x23) { break; }
		x25 = x9.wrapping_add(x24);
		let t22 = iota(x25);
		let t23 = splat(x23);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		let mut t25: R<1> = t24;
		if any(&t24) {
			let t26: R<1>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let mut t28 = [0u32; 8];
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = id9b4969f93a71fd3(l, lid0, t21.as_ptr(), x25.wrapping_add(j as u32));
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t26 = core::mem::transmute::<[u32; 8], R<1>>(t28);
			} else {
				t26 = i7eaf2568c14935ad(l, lid0, t24, t21.as_ptr(), x25);
			}
			t25 = R([vbslq_u32(t24[0], t26[0], t25[0])]);
		}
		x26 = t25;
		let mut t31 = Z1;
		let t32: R<1> = R([vmvnq_u32(x26[0])]);
		{
			let t33 = splat(1u32);
			t31 = R([vbslq_u32(x26[0], t33[0], t31[0])]);
		}
		{
			t31 = R([vbslq_u32(t32[0], t18[0], t31[0])]);
		}
		let t34 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t35 = iota(0u32);
		x27_0 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t35, 8);
		x27_4 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(4) as *const u8, t35, 8);
		{
			let t36: R<1>;
			let t37 = bits(&x26);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = iabd999a9a86e77a5(l, lid0, splat(u32::MAX), x18);
					t38[j] = t40;
				}
				t36 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				let t41 = iabd999a9a86e77a5(l, lid0, x26, x18);
				t36 = splat(t41);
			}
			let t42: R<1>;
			let t43 = bits(&x26);
			if t43.count_ones() <= 2 {
				let mut t44 = [0u32; 8];
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i6fb247a44eee1e74(l, lid0, splat(u32::MAX), x15, x18);
					t44[j] = t46;
				}
				t42 = core::mem::transmute::<[u32; 8], R<1>>(t44);
			} else {
				let t47 = i6fb247a44eee1e74(l, lid0, x26, x15, x18);
				t42 = splat(t47);
			}
			let t48 = splat(36u32);
			let t49: R<1> = R([vmulq_u32(t48[0], t42[0])]);
			let t50: R<1> = R([vaddq_u32(t36[0], t49[0])]);
			let t51: R<1> = R([vaddq_u32(x20[0], x27_0[0])]);
			let t52 = splat(2u32);
			let t53: R<1> = R([vmulq_u32(t52[0], t51[0])]);
			let t54: R<1> = R([vaddq_u32(t53[0], t18[0])]);
			let t55 = splat(4u32);
			let t56: R<1> = R([vmulq_u32(t55[0], t54[0])]);
			let t57: R<1> = R([vaddq_u32(t50[0], t56[0])]);
			let t58 = splat(x13);
			let t59 = words1(t57);
			stj_u32(x26, t58, |j| (x15 as *mut u8).add(t59[j] as usize * 1));
			let t60: R<1>;
			let t61 = bits(&x26);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 8];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = iabd999a9a86e77a5(l, lid0, splat(u32::MAX), x18);
					t62[j] = t64;
				}
				t60 = core::mem::transmute::<[u32; 8], R<1>>(t62);
			} else {
				let t65 = iabd999a9a86e77a5(l, lid0, x26, x18);
				t60 = splat(t65);
			}
			let t66: R<1>;
			let t67 = bits(&x26);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 8];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = i6fb247a44eee1e74(l, lid0, splat(u32::MAX), x15, x18);
					t68[j] = t70;
				}
				t66 = core::mem::transmute::<[u32; 8], R<1>>(t68);
			} else {
				let t71 = i6fb247a44eee1e74(l, lid0, x26, x15, x18);
				t66 = splat(t71);
			}
			let t72: R<1> = R([vmulq_u32(t48[0], t66[0])]);
			let t73: R<1> = R([vaddq_u32(t60[0], t72[0])]);
			let t74: R<1> = R([vaddq_u32(x20[0], x27_0[0])]);
			let t75: R<1> = R([vmulq_u32(t52[0], t74[0])]);
			let t76 = splat(1u32);
			let t77: R<1> = R([vaddq_u32(t75[0], t76[0])]);
			let t78: R<1> = R([vmulq_u32(t55[0], t77[0])]);
			let t79: R<1> = R([vaddq_u32(t73[0], t78[0])]);
			let t80 = words1(t79);
			stj_u32(x26, t22, |j| (x15 as *mut u8).add(t80[j] as usize * 1));
		}
		x20 = R([vaddq_u32(x20[0], x27_4[0])]);
		x24 = x24.wrapping_add(x10);
	}
}

/// `fx_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e0b48153e3edc2e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((384u32.wrapping_add(8u32.wrapping_mul(x1)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `named_blocks_named_blocks_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e0ee2e8c4207afe(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24 = [[0u8; 12]; 8];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
	let mut x15_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let [mut x19, mut x20, mut x25, mut x26, mut x27, mut x28, mut x32, mut x29_0, mut x30_0, mut x29_4, mut x30_4] = [Z1; 11];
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
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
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
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	x15_32 = (arg2.wrapping_add(32) as *const u32).read_unaligned();
	x15_36 = (arg2.wrapping_add(36) as *const u32).read_unaligned();
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = x15_0 as u32;
	let t15 = Z1;
	x19 = t15;
	x20 = t15;
	x21 = 0u32;
	x22 = iccbc2e91b7e306fc(l, lid0, splat(u32::MAX), arg0, x18);
	loop {
		if !(x21 < x22) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..8 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t16 = iota(0u32);
		let t17 = words1(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t17[j] as usize * 12));
		let t18 = words1(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t18[j] as usize * 12));
		let t19 = words1(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t19[j] as usize * 12));
		x25 = t15;
		let t20 = iota(x23);
		let t21 = splat(x22);
		let t22: R<1> = R([vcltq_u32(t20[0], t21[0])]);
		let mut t23: R<1> = t22;
		if any(&t22) {
			let t24 = splat64(arg0 as usize as u64);
			let t25 = splat(x18);
			let t26 = i528d0ba5eb22eeb9(l, lid0, t22, t24, t25, t20);
			t23 = R([vbslq_u32(t22[0], t26[0], t23[0])]);
		}
		x26 = t23;
		if any(&x26) {
			let mut t27 = [0u8; 40];
			(t27.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t27.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t27.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t27.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t27.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t27.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t27.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t27.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t27.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t28 = i101032a05b3877dc(l, lid0, x26, arg0, t27.as_ptr(), t20, x24.as_mut_ptr() as *const u8, 0u32);
			x25 = R([vbslq_u32(x26[0], t28[0], x25[0])]);
		}
		let t29 = splat(1u32);
		let t30: R<1> = R([vandq_u32(x25[0], t29[0])]);
		let t31: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))]);
		let t32: R<1> = R([vandq_u32(t31[0], t29[0])]);
		let t33: R<1> = R([vaddq_u32(t30[0], t32[0])]);
		let t34: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32)))]);
		let t35: R<1> = R([vandq_u32(t34[0], t29[0])]);
		x27 = R([vaddq_u32(t33[0], t35[0])]);
		let t36 = splat(3u32);
		let t37: R<1> = R([vandq_u32(x25[0], t36[0])]);
		let t38: R<1> = R([vcneq_u32(t37[0], t36[0])]);
		x28 = R([vandq_u32(x26[0], t38[0])]);
		let t39 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t16, 8);
		x29_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		let mut t40 = Z1;
		let t41: R<1> = R([vmvnq_u32(x28[0])]);
		{
			t40 = R([vbslq_u32(x28[0], t29[0], t40[0])]);
		}
		{
			t40 = R([vbslq_u32(t41[0], t15[0], t40[0])]);
		}
		let t42 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t40, x9, x10, arg8);
		x30_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t16, 8);
		x30_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		x31 = 0u32;
		x32 = t15;
		loop {
			if !(x31 < 3u32) { break; }
			let t43: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((x31 & 31) as i32)))]);
			let t44: R<1> = R([vandq_u32(t43[0], t29[0])]);
			let t45: R<1> = R([vcneq_u32(t44[0], t15[0])]);
			if any(&t45) {
				let t46: R<1> = R([vaddq_u32(x19[0], x29_0[0])]);
				let t47 = x32;
				x32 = R([vsubq_u32(x32[0], t45[0])]);
				let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
				let t49 = ix_on(t45, t16);
				let t50 = ld_u32((x24.as_mut_ptr() as *const u8).wrapping_add((x31 as u64).wrapping_mul(4u64) as usize) as *const u8, t49, 12);
				let t51 = bits(&t45);
				if t51.count_ones() <= 2 {
					let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
					let t53 = core::mem::transmute::<R<1>, [u32; 8]>(t50);
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x16, t52[j], ((t53[j] as usize).wrapping_mul(1) as u64) as i64);
					}
				} else {
					let t55 = cat_w(lo(t50), Z1);
					idd78f41517331159(l, lid0, t45, x16, t48, t55);
				}
			}
			let t56 = x31;
			x31 = x31.wrapping_add(1u32);
		}
		if any(&x28) {
			let t57: R<1> = R([vaddq_u32(x20[0], x30_0[0])]);
			let t58 = splat64(arg0 as usize as u64);
			let t59 = splat(x18);
			let t60 = splat(x15_20);
			let t61 = ie66e47c31f67939d(l, lid0, x28, t58, t59, t20, t60);
			let t62 = bits(&x28);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<1>, [u32; 8]>(t57);
				let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let mut t65 = t62;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					i80ebbc824f838156(l, lid0, splat(u32::MAX), x17, t63[j], ((t64[8 + j] as u64) << 32 | t64[j] as u64) as i64);
				}
			} else {
				idd78f41517331159(l, lid0, x28, x17, t57, t61);
			}
		}
		x19 = R([vaddq_u32(x19[0], x29_4[0])]);
		x20 = R([vaddq_u32(x20[0], x30_4[0])]);
		x21 = x21.wrapping_add(x10);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	let t66 = i946ddbd1dfdfe129(l, lid0, x16, x19, x9, x10, arg8);
	let t67 = i946ddbd1dfdfe129(l, lid0, x17, x20, x9, x10, arg8);
}

/// `consolidate_sort_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e18cb46573c3566(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i4be8b3c344c51e9f(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i86f4558e6ca85366(l, lid0, live, (t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t3, (x2.wrapping_add(8usize) as *const u32).read_unaligned(), x8.wrapping_add(432usize));
	res = x9;
	return res;
}

/// `delta_guard_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e4fc62858577472(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a5: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a6: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a7: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
    let a8: u32 = (x1.wrapping_add(44usize) as *const u32).read_unaligned();
    let a9: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a10: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a11: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x5 = [0u8; 32];
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z1;
	let mut x4 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
			let t4: R<2>;
			let t5 = bits(&live);
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, a0);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[8 + j] = (t9 >> 32) as u32;
			}
			t4 = core::mem::transmute::<[u32; 16], R<2>>(t6);
			x4 = t4;
			let t10 = addrs_w(x4, live);
			if any(&live) { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 32); }
			((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(a1);
			((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(a2);
			((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(a3);
			((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(a4);
			((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(a5);
			((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(a6);
			((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(a7);
			((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(a8);
			x6 = 1i32 != 0;
			x7 = 0u32;
			loop {
				let mut t11: bool = x7 < a9;
				if t11 {
					t11 = x7 < 8u32;
				}
				if !t11 { break; }
				let t12 = x4 + splat64(320u64);
				let t13: [usize; 8] = core::array::from_fn(|j| t10[j].wrapping_add(320u64 as u64 as usize));
				let t14 = t12 + splat64(4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64);
				let t15: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add((4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64) as u64 as usize));
				let t16 = ldj_u32(|j| (t15[j] as *const u8) as *const u8);
				x8 = R([vcneq_u32(t16[0], t1[0])]);
				let t17: R<1> = R([vshrq_n_u32::<31>(x8[0])]);
				let t18 = splat(if (a10.wrapping_shr(x7 as u32) & 1u32) != 0u32 { 1 } else { 0 });
				let t19: R<1> = R([vceqq_u32(t17[0], t18[0])]);
				let t20: R<1> = R([vandq_u32(t19[0], live[0])]);
				if any(&t20) {
					x6 = 0i32 != 0;
				}
				let t21 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			if x6 {
				return;
			}
			x9 = 0u32;
			loop {
				if !(x9 < a11) { break; }
				x10 = 0u32;
				loop {
					if !(x10 < 32u32) { break; }
					(arg2.wrapping_add((x9.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(32u32).wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t22 = x10;
					x10 = x10.wrapping_add(1u32);
				}
				let t23 = x9;
				x9 = x9.wrapping_add(1u32);
			}
		}
	}
}

/// `delta_key_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e5aa0d5c66006d2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = x0 * splat64(11400714819323198485u64);
	let t1 = shr64(t0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	res = R([vandq_u32(t2[0], x1[0])]);
	return res;
}

/// `sha_rotr`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e781e8730a8d263(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((x1 & 31) as i32)))]);
	let t1: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32((32u32.wrapping_sub(x1) & 31) as i32))]);
	res = R([vorrq_u32(t0[0], t1[0])]);
	return res;
}

/// `wv_mode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e9191229262ee9b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: *const u8, x4: u32, x5: R<1>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 5];
	let [mut x11, mut x12] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x0 as usize as u64);
	x6 = i1501218a68f73c85(l, lid0, live, t0, x5);
	x7 = i603cbd761f180792(l, lid0, live, x1);
	let t1 = Z1;
	x8 = i76407ef7fb0397e1(l, lid0, live, x5, t1);
	let t2 = splat64(x0 as usize as u64);
	let t3 = i8923314ba697ade8(l, lid0, live, t2, x8);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t11 = [0u32; 16];
			let mut t12 = t7;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ie871e589ee495fe7(l, lid0, splat(u32::MAX), x0, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
				t11[8 + j] = vgetq_lane_u32::<0>(t13[1]);
			}
			t6 = core::mem::transmute::<[u32; 16], R<2>>(t11);
		} else {
			let t14 = iota(x4);
			t6 = i0962ea17252101d3(l, lid0, t4, x0, x1, x2, x3, t14, x8);
		}
		let t15 = ne64(t6, x2);
		t5 = R([vbslq_u32(t4[0], t15[0], t5[0])]);
	}
	let t16: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t17 = splat64(0u64.wrapping_shl(32u64 as u32));
		res = R(core::array::from_fn(|r| vbslq_u32(t16[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], t16[0])]);
	}
	if any(&live) {
		let t18 = splat(6u32);
		let t19: R<1> = R([vceqq_u32(x6[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		{
			let t21 = splat64(1u64.wrapping_shl(32u64 as u32));
			res = R(core::array::from_fn(|r| vbslq_u32(t20[0], t21[r], res[r])));
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		if any(&live) {
			let t22 = splat(2u32);
			let t23: R<1> = R([vceqq_u32(x6[0], t22[0])]);
			let mut t24 = Z1;
			let t25: R<1> = R([vandq_u32(live[0], t23[0])]);
			let t26: R<1> = R([vbicq_u32(live[0], t23[0])]);
			{
				let t27 = splat(3u32);
				t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
			}
			{
				let t28 = splat(3u32);
				let t29: R<1> = R([vceqq_u32(x6[0], t28[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t26[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t26[0], t29[0])]);
				{
					t30 = R([vbslq_u32(t31[0], t22[0], t30[0])]);
				}
				{
					let t33 = splat(1u32);
					t30 = R([vbslq_u32(t32[0], t33[0], t30[0])]);
				}
				t24 = R([vbslq_u32(t26[0], t30[0], t24[0])]);
			}
			let t34: R<1>;
			let t35 = bits(&live);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let t37 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
				let mut t38 = [0u32; 8];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t36[j], t37[j]);
					t38[j] = t40;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				t34 = i76407ef7fb0397e1(l, lid0, live, x5, t24);
			}
			x9 = t34;
			let t41: R<1>;
			let t42 = bits(&live);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t44 = [0u32; 8];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t43[j], 1u32);
					t44[j] = t46;
				}
				t41 = core::mem::transmute::<[u32; 8], R<1>>(t44);
			} else {
				let t47 = splat(1u32);
				t41 = i76407ef7fb0397e1(l, lid0, live, x5, t47);
			}
			x10 = t41;
			let t48: R<1>;
			let t49 = bits(&live);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
				let mut t51 = [0u32; 8];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = id042711a209e12bd(l, lid0, splat(u32::MAX), x0, t50[j]);
					t51[j] = if t53 { u32::MAX } else { 0 };
				}
				t48 = core::mem::transmute::<[u32; 8], R<1>>(t51);
			} else {
				let t54 = splat64(x0 as usize as u64);
				t48 = i8923314ba697ade8(l, lid0, live, t54, x9);
			}
			let t55: R<1> = R([vandq_u32(live[0], t48[0])]);
			if any(&t55) {
				let t56: R<2>;
				let t57 = bits(&t55);
				if t57.count_ones() <= 2 {
					let t58 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let t60 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t61 = [0u32; 16];
					let mut t62 = t57;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = ie871e589ee495fe7(l, lid0, splat(u32::MAX), x0, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t60[j]);
						t61[j] = vgetq_lane_u32::<0>(t63[0]);
						t61[8 + j] = vgetq_lane_u32::<0>(t63[1]);
					}
					t56 = core::mem::transmute::<[u32; 16], R<2>>(t61);
				} else {
					let t64 = iota(x4);
					t56 = i0962ea17252101d3(l, lid0, t55, x0, x1, x2, x3, t64, x9);
				}
				x11 = t56;
				let t65 = lt64s(x11, splat64(0i64 as u64));
				let t66: R<1> = R([x7[0]]);
				let t67 = ge64s(x11, cat_w(t66, Z1));
				let t68: R<1> = R([vorrq_u32(t65[0], t67[0])]);
				let t69: R<1> = R([vandq_u32(t55[0], t68[0])]);
				{
					let t70 = splat64(0u64.wrapping_shl(32u64 as u32));
					res = R(core::array::from_fn(|r| vbslq_u32(t69[0], t70[r], res[r])));
					live = R([vbicq_u32(live[0], t69[0])]);
				}
				let t71: R<1> = R([vandq_u32(t55[0], live[0])]);
				if any(&t71) {
					let t72 = splat64(1u64.wrapping_shl(32u64 as u32)) | x11;
					res = R(core::array::from_fn(|r| vbslq_u32(t71[0], t72[r], res[r])));
					live = R([vbicq_u32(live[0], t71[0])]);
				}
			}
			if any(&live) {
				let t73: R<1> = R([vceqq_u32(x6[0], t22[0])]);
				let t74 = splat(3u32);
				let t75: R<1> = R([vceqq_u32(x6[0], t74[0])]);
				let t76: R<1> = R([vorrq_u32(t73[0], t75[0])]);
				let t77: R<1> = R([vandq_u32(live[0], t76[0])]);
				let mut t78: R<1> = t76;
				if any(&t77) {
					let t79: R<1>;
					let t80 = bits(&t77);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = id042711a209e12bd(l, lid0, splat(u32::MAX), x0, t81[j]);
							t82[j] = if t84 { u32::MAX } else { 0 };
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t82);
					} else {
						let t85 = splat64(x0 as usize as u64);
						t79 = i8923314ba697ade8(l, lid0, t77, t85, x10);
					}
					t78 = R([vbslq_u32(t77[0], t79[0], t78[0])]);
				}
				let t86: R<1> = R([vandq_u32(live[0], t78[0])]);
				if any(&t86) {
					let t87: R<2>;
					let t88 = bits(&t86);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
						let t90 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
						let t91 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
						let mut t92 = [0u32; 16];
						let mut t93 = t88;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = ie871e589ee495fe7(l, lid0, splat(u32::MAX), x0, ((t89[8 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8, ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t91[j]);
							t92[j] = vgetq_lane_u32::<0>(t94[0]);
							t92[8 + j] = vgetq_lane_u32::<0>(t94[1]);
						}
						t87 = core::mem::transmute::<[u32; 16], R<2>>(t92);
					} else {
						let t95 = iota(x4);
						t87 = i0962ea17252101d3(l, lid0, t86, x0, x1, x2, x3, t95, x10);
					}
					x12 = t87;
					let t96 = lt64s(x12, splat64(0i64 as u64));
					let t97: R<1> = R([x7[0]]);
					let t98 = ge64s(x12, cat_w(t97, Z1));
					let t99: R<1> = R([vorrq_u32(t96[0], t98[0])]);
					let t100: R<1> = R([vandq_u32(t86[0], t99[0])]);
					{
						let t101 = splat64(0u64.wrapping_shl(32u64 as u32));
						res = R(core::array::from_fn(|r| vbslq_u32(t100[0], t101[r], res[r])));
						live = R([vbicq_u32(live[0], t100[0])]);
					}
					let t102: R<1> = R([vandq_u32(t86[0], live[0])]);
					if any(&t102) {
						let t103 = splat64(2u64.wrapping_shl(32u64 as u32)) | x12;
						res = R(core::array::from_fn(|r| vbslq_u32(t102[0], t103[r], res[r])));
						live = R([vbicq_u32(live[0], t102[0])]);
					}
				}
				if any(&live) {
					let t104: R<1> = R([vceqq_u32(x7[0], t1[0])]);
					let mut t105 = Z1;
					let t106: R<1> = R([vandq_u32(live[0], t104[0])]);
					let t107: R<1> = R([vbicq_u32(live[0], t104[0])]);
					{
						t105 = R([vbslq_u32(t106[0], t1[0], t105[0])]);
					}
					{
						t105 = R([vbslq_u32(t107[0], t74[0], t105[0])]);
					}
					let t108: R<1> = R([t105[0]]);
					let t109 = shl64(cat_w(t108, Z1), 32u64 as u32);
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t109[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `rel_own_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f17f166ad8bc938(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = Z1;
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	res = lda_u32(t5, live);
	return res;
}

/// `rel_create`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f2c94b75e068d8d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = 256u32.wrapping_add(x4.wrapping_add(1u32).wrapping_mul(776u32));
	x8 = ifbf29e6a87ce9f48(l, lid0, live, arg5, x2, x7, 64u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x8[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			if !(x9 < x7) { break; }
			let t3 = splat(x9);
			let t4: R<1> = R([vaddq_u32(x8[0], t3[0])]);
			let t5 = splat64(0u64);
			let t6 = words1(t4);
			stj_u64(live, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
			x9 = x9.wrapping_add(8u32);
		}
		let t7 = Z1;
		let t8: R<1> = R([vaddq_u32(x8[0], t7[0])]);
		let t9 = splat(x4);
		let t10 = words1(t8);
		stj_u32(live, t9, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
		let t11 = splat(208u32);
		let t12: R<1> = R([vaddq_u32(x8[0], t11[0])]);
		let t13 = words1(t12);
		stj_u32(live, t0, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
		let t14: u32;
		if ((x5) == (4294967295u32)) {
			t14 = 0u32;
		} else {
			t14 = x5;
		}
		let t15 = splat((t14 as u16) as u32);
		let t16 = words1(x8);
		stj_u16(live, t15, |j| (x0.wrapping_add(16u64 as usize) as *mut u8).add(t16[j] as usize * 1));
		let t17: u32;
		if ((x5) == (4294967295u32)) {
			t17 = 0u32;
		} else {
			t17 = 1u32;
		}
		let t18 = splat(32u32);
		let t19: R<1> = R([vaddq_u32(x8[0], t18[0])]);
		let t20 = splat(t17);
		let t21 = words1(t19);
		stj_u32(live, t20, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22 = splat(40u32);
		let t23: R<1> = R([vaddq_u32(x8[0], t22[0])]);
		let t24 = splat(256u32);
		let t25: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 8];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i9e8c38cba9212e07(l, lid0, splat(u32::MAX), x6);
				t28[j] = t30;
			}
			t26 = core::mem::transmute::<[u32; 8], R<1>>(t28);
		} else {
			let t31 = i9e8c38cba9212e07(l, lid0, live, x6);
			t26 = splat(t31);
		}
		let t32 = bits(&live);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<1>, [u32; 8]>(t23);
			let t34 = core::mem::transmute::<R<1>, [u32; 8]>(t25);
			let t35 = core::mem::transmute::<R<1>, [u32; 8]>(t26);
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				i1f036dd376d92b34(l, lid0, splat(u32::MAX), x0, t33[j], t34[j], x3, x4, t35[j]);
			}
		} else {
			ib352bf18e54ac6a3(l, lid0, live, x0, t23, t25, x3, x4, t26);
		}
		x10 = t7;
		x10 = splat(4u32);
		let t37 = splat(72u32);
		let t38: R<1> = R([vaddq_u32(x8[0], t37[0])]);
		let t39: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t40 = splat(x4.wrapping_mul(776u32));
		let t41: R<1> = R([vaddq_u32(t39[0], t40[0])]);
		let t42 = splat(6u32);
		i6a6172a756aa72c7(l, lid0, live, x0, t38, t41, &mut x10, 1u32, t42);
		res = R([vbslq_u32(live[0], x8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `po_subset`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f46e71fc505f031(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<2>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = Z1;
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut x1_j: u32 = t3[j];
				let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t4[j];
				let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
				let mut x3_j: u64 = (t5[8 + j] as u64) << 32 | t5[j] as u64;
				let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t6[j];
				let mut x5_j: u32 = x5;
				loop {
					if !(x5_j < x2_j) { break; }
					if (((((x3_j).wrapping_shr(((((((x0.wrapping_add(((((x1_j).wrapping_add(114688u32)).wrapping_add(x5_j)) as u64) as usize) as *const u8).read_unaligned()) as u32)) as u64)) as u32)) & (1u64))) != (0u64)) {
						x4_j = x4_j | 1u32.wrapping_shl(x5_j as u32);
					}
					let t7 = x5_j;
					x5_j = x5_j.wrapping_add(1u32);
				}
				let mut t8 = words1(x4);
				t8[j] = x4_j as u32;
				x4 = regs1(t8);
			}
			break;
		}
		let t9 = splat(x5);
		let t10: R<1> = R([vcltq_u32(t9[0], x2[0])]);
		t0 = R([vandq_u32(t0[0], t10[0])]);
		if !any(&t0) { break; }
		let t11 = splat(114688u32);
		let t12: R<1> = R([vaddq_u32(x1[0], t11[0])]);
		let t13 = splat(x5);
		let t14: R<1> = R([vaddq_u32(t12[0], t13[0])]);
		let t15 = ix_on(t0, t14);
		let t16 = ld_u8(x0 as *const u8, t15, 1);
		let t17: R<1> = R([t16[0]]);
		let t18 = shrv64(x3, t17);
		let t19 = splat(1u32);
		let t20: R<1> = R([vandq_u32(t18[0], t19[0])]);
		let t21 = ne64(cat_w(t20, Z1), splat64(0u64));
		let t22: R<1> = R([vandq_u32(t0[0], t21[0])]);
		{
			let t23 = splat(1u32.wrapping_shl(x5 as u32));
			let t24: R<1> = R([vorrq_u32(x4[0], t23[0])]);
			x4 = R([vbslq_u32(t22[0], t24[0], x4[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `wv_head_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f8efa97005c035f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9b: *const u8, x9i: u32) -> R<1> {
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
		let t4 = ibcb6c675dcf544cc(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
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

/// `packed_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fc027e268e943d9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(32u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 8u32);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = splat(136u32);
	let t5: R<1> = R([vmulq_u32(x1[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	res = t3 + cat_w(t6, Z1);
	return res;
}

/// `wv_row_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40161d37cb73aa39(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2654435769u32);
	x10 = R([veorq_u32(t0[0], x9[0])]);
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2: R<1>;
		let t3 = bits(&t1);
		if t3.count_ones() <= 2 {
			let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t5 = [0u32; 8];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t4[j]);
				t5[j] = t7;
			}
			t2 = core::mem::transmute::<[u32; 8], R<1>>(t5);
		} else {
			let t8 = splat64(x1 as usize as u64);
			t2 = i6b371e870e33c626(l, lid0, t1, t8, x8);
		}
		let t9 = splat(x11);
		let t10: R<1> = R([vcltq_u32(t9[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t10[0])]);
		if !any(&t1) { break; }
		x12 = i449dd83c512f0217(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t11: R<1> = R([x12[0]]);
		let t12: R<1> = R([veorq_u32(x10[0], t11[0])]);
		let t13 = splat(2246822519u32);
		let t14: R<1> = R([vmulq_u32(t12[0], t13[0])]);
		x10 = R([vbslq_u32(t1[0], t14[0], x10[0])]);
		let t15 = shr64(x12, 32u64 as u32);
		let t16: R<1> = R([t15[0]]);
		let t17: R<1> = R([veorq_u32(x10[0], t16[0])]);
		let t18 = splat(3266489917u32);
		let t19: R<1> = R([vmulq_u32(t17[0], t18[0])]);
		x10 = R([vbslq_u32(t1[0], t19[0], x10[0])]);
		let t20: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t21 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t22: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x10[0], t22[0])]);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40203ab05b57a920(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 80);
	if7e9bece56f26c96(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 80);
	let t5: R<1> = R([vtstq_u32(t4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 16], R<2>>(t17);
		} else {
			t12 = ida10d64194e4ab8c(l, lid0, t6, t8, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 80);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 80);
			let t27: R<2>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 16]>(t26);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[8 + j] = vgetq_lane_u32::<0>(t34[1]);
				}
				t27 = core::mem::transmute::<[u32; 16], R<2>>(t32);
			} else {
				t27 = i8662c43f4e55a1aa(l, lid0, t24, t26, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t27[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 80);
			let t37 = splat(2u32);
			let t38: R<1> = R([vceqq_u32(t36[0], t37[0])]);
			let mut t39 = Z2;
			let t40: R<1> = R([vandq_u32(live[0], t38[0])]);
			let t41: R<1> = R([vbicq_u32(live[0], t38[0])]);
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 80);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 80);
				let t46: R<1> = R([vsubq_u32(x1[0], t45[0])]);
				let t47: R<2>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
					let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t52 = [0u32; 16];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t47 = core::mem::transmute::<[u32; 16], R<2>>(t52);
				} else {
					t47 = i22e1dc45614ecf98(l, lid0, t40, t43, t46, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t47[r], t39[r])));
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 80);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 80);
				let t60: R<1> = R([vsubq_u32(x1[0], t59[0])]);
				let t61: R<2>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<2>, [u32; 16]>(t57);
					let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t60);
					let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t66 = [0u32; 16];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[8 + j] = (t69 >> 32) as u32;
					}
					t61 = core::mem::transmute::<[u32; 16], R<2>>(t66);
				} else {
					t61 = i87ee83fcd475e0d9(l, lid0, t41, t57, t60, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t61[r], t39[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i402a1030c9ca4786(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>) -> [[u8; 24]; 8] {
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
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	x2_8 = i9f93da9f1af5cff7(l, lid0, live, t3, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<2>; 31])), x1);
	let t4 = (*x0)[1];
	x2_12 = i06968576fa2030a9(l, lid0, live, t4, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<2>; 31])), x1);
	x2_16 = 0i32 != 0;
	let mut t5 = [[0u8; 24]; 8];
	let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); (t5[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t5[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `wv_cout`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40475e6f4363a50f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ia86fc9e79bc454af(l, lid0, live, x0, x1, x2, x3, x4);
	let t1 = splat64(x1 as usize as u64);
	let t2 = i5fc9e3d704c246fd(l, lid0, live, t1, t0, 4u32);
	res = R([vandq_u32(t2[0], vdupq_n_u32(7u32))]);
	return res;
}

/// `ch_w64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i408024fafb680a6c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2: R<1> = R([vaddq_u32(x1[0], t1[0])]);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
	let t7: R<1> = R([vaddq_u32(t6[0], t0[0])]);
	let t8 = ix_on(live, t7);
	let t9 = ld_u32(x0 as *const u8, t8, 1);
	let t10: R<1> = R([t9[0]]);
	let t11 = shl64(cat_w(t10, Z1), 32u64 as u32);
	let t12: R<1> = R([t4[0]]);
	res = cat_w(t12, Z1) | t11;
	return res;
}

/// `semi_flipped`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i408b277429380095(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: u32, x3: bool, x4: R<1>, x5: &mut R<2>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: u32;
	if x3 {
		t0 = a0;
	} else {
		t0 = a1;
	}
	x6 = t0;
	let t1: u32;
	if x3 {
		t1 = a1;
	} else {
		t1 = a0;
	}
	x7 = t1;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x6);
	let t4 = iaa6bad32afffe77b(l, lid0, live, t2, t3, x4);
	let t5: R<1> = R([vmvnq_u32(t4[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t5[0])]);
	let mut t7: R<1> = t5;
	if any(&t6) {
		let t8 = splat64(arg0 as usize as u64);
		let t9 = splat(x7);
		let t10 = iaa6bad32afffe77b(l, lid0, t6, t8, t9, x4);
		t7 = R([vbslq_u32(t6[0], t10[0], t7[0])]);
	}
	let t11: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t11[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		let t13 = splat64(arg0 as usize as u64);
		let t14 = splat(x6);
		let t15 = splat(x2);
		let t16 = iec7d8b25d6ee4b51(l, lid0, live, t13, t14, x4, t15);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t16[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
		let t17 = i0a53fe572ca817a1(l, lid0, live, arg0, x7, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
		let t18: R<1> = R([vmvnq_u32(t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		let mut t20: R<1> = t18;
		if any(&t19) {
			let t21 = ia1a2a0cc8a6a7896(l, lid0, t19, arg0, x6, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
			let t22: R<1> = R([vceqq_u32(t21[0], x4[0])]);
			t20 = R([vbslq_u32(t19[0], t22[0], t20[0])]);
		}
		res = R([vbslq_u32(live[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_wave`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40d7fc972253f69e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ib46858e26e0899ab(l, lid0, live, x0, x1);
	res = (x0.wrapping_add((t0.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40fa696889852631(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = Z1;
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t5 = splat(1u32);
		let t6: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t6[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t7 = ix_on(live, t4);
		x3 = ld_u8(a1 as *const u8, t7, 1);
		let t8 = splat(92u32);
		let t9: R<1> = R([vcneq_u32(x3[0], t8[0])]);
		let t10: R<1> = R([vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t9[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		if any(&t11) {
			let t12 = splat(128u32);
			let t13: R<1> = R([vcltq_u32(x3[0], t12[0])]);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t11[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t11[0], t13[0])]);
			{
				t14 = R([vbslq_u32(t15[0], t5[0], t14[0])]);
			}
			{
				let t17 = splat(224u32);
				let t18: R<1> = R([vcltq_u32(x3[0], t17[0])]);
				let mut t19 = Z1;
				let t20: R<1> = R([vandq_u32(t16[0], t18[0])]);
				let t21: R<1> = R([vbicq_u32(t16[0], t18[0])]);
				{
					let t22 = splat(2u32);
					t19 = R([vbslq_u32(t20[0], t22[0], t19[0])]);
				}
				{
					let t23 = splat(240u32);
					let t24: R<1> = R([vcltq_u32(x3[0], t23[0])]);
					let mut t25 = Z1;
					let t26: R<1> = R([vandq_u32(t21[0], t24[0])]);
					let t27: R<1> = R([vbicq_u32(t21[0], t24[0])]);
					{
						let t28 = splat(3u32);
						t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
					}
					{
						let t29 = splat(4u32);
						t25 = R([vbslq_u32(t27[0], t29[0], t25[0])]);
					}
					t19 = R([vbslq_u32(t21[0], t25[0], t19[0])]);
				}
				t14 = R([vbslq_u32(t16[0], t19[0], t14[0])]);
			}
			x4 = t14;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t11[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				let t31 = splat(x5);
				let t32: R<1> = R([vcltq_u32(t31[0], x4[0])]);
				let t33: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
				let t34: R<1> = R([vandq_u32(t32[0], t33[0])]);
				t30 = R([vandq_u32(t30[0], t34[0])]);
				if !any(&t30) { break; }
				let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t36: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], t36[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t37 = ix_on(t30, t35);
				let t38 = ld_u8(a1 as *const u8, t37, 1);
				let t39: R<1> = R([vshlq_u32(t38[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t40: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t39[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], t40[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t41: R<1> = R([vandq_u32(t30[0], live[0])]);
				let t42 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t11[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			let t43: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
			let t44: R<1> = R([vandq_u32(live[0], t43[0])]);
			if any(&t44) {
				let t45 = i7d881ea48724f194(l, lid0, t44, t8, &mut (*x2));
				res = R([vbslq_u32(t44[0], t45[0], res[0])]);
				live = R([vbicq_u32(live[0], t44[0])]);
			}
			if any(&live) {
				let t46 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t47: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t47[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t48 = ix_on(live, t46);
				x6 = ld_u8(a1 as *const u8, t48, 1);
				let t49 = R([vdupq_n_u32(6)]);
				let t50: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[0])]);
				let t51: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[0])]);
				let t52: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[0])]);
				let t53: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[0])]);
				let t54: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[0])]);
				let t55: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t54[0])]);
				let t56 = t55;
				't57: {
					let t58: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], Z))]);
					if any(&t58) {
						let t59 = splat(34u32);
						let t60 = i7d881ea48724f194(l, lid0, t58, t59, &mut (*x2));
						res = R([vbslq_u32(t58[0], t60[0], res[0])]);
						live = R([vbicq_u32(live[0], t58[0])]);
					}
					let t61: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(1)))]);
					if any(&t61) {
						let t62 = i7d881ea48724f194(l, lid0, t61, t8, &mut (*x2));
						res = R([vbslq_u32(t61[0], t62[0], res[0])]);
						live = R([vbicq_u32(live[0], t61[0])]);
					}
					let t63: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(2)))]);
					if any(&t63) {
						let t64 = splat(10u32);
						let t65 = i7d881ea48724f194(l, lid0, t63, t64, &mut (*x2));
						res = R([vbslq_u32(t63[0], t65[0], res[0])]);
						live = R([vbicq_u32(live[0], t63[0])]);
					}
					let t66: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(3)))]);
					if any(&t66) {
						let t67 = splat(9u32);
						let t68 = i7d881ea48724f194(l, lid0, t66, t67, &mut (*x2));
						res = R([vbslq_u32(t66[0], t68[0], res[0])]);
						live = R([vbicq_u32(live[0], t66[0])]);
					}
					let t69: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(4)))]);
					if any(&t69) {
						let t70 = splat(13u32);
						let t71 = i7d881ea48724f194(l, lid0, t69, t70, &mut (*x2));
						res = R([vbslq_u32(t69[0], t71[0], res[0])]);
						live = R([vbicq_u32(live[0], t69[0])]);
					}
					let t72: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(5)))]);
					if any(&t72) {
						let t73 = idd72bf3c478e7af9(l, lid0, t72, x0, &mut (*x1));
						x7 = R([vbslq_u32(t72[0], t73[0], x7[0])]);
						let t74 = splat(4294967295u32);
						let t75: R<1> = R([vceqq_u32(x7[0], t74[0])]);
						let mut t76 = Z1;
						let t77: R<1> = R([vandq_u32(t72[0], t75[0])]);
						let t78: R<1> = R([vbicq_u32(t72[0], t75[0])]);
						{
							t76 = R([vbslq_u32(t77[0], t74[0], t76[0])]);
						}
						if any(&t78) {
							let t79 = i7d881ea48724f194(l, lid0, t78, x7, &mut (*x2));
							t76 = R([vbslq_u32(t78[0], t79[0], t76[0])]);
						}
						res = R([vbslq_u32(t72[0], t76[0], res[0])]);
						live = R([vbicq_u32(live[0], t72[0])]);
					}
					let t80: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(6)))]);
					if any(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t82: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t80[0], t82[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t83 = i7d881ea48724f194(l, lid0, t80, t8, &mut (*x2));
						res = R([vbslq_u32(t80[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t80[0])]);
					}
				}
			}
		}
	}
	res
}

/// `merge_encsum_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4106665346b0c9c6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafca8c0ebc765a3d(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i87ce024d2df104bb(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

