//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_rhead`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if887195a38fa21e0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 144);
	let t3 = i5fc9e3d704c246fd(l, lid0, live, t2, x1, 4u32);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 144);
		let t9: R<1>;
		let t10 = bits(&t6);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], 2u32);
				t13[j] = t15;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t9 = i5fc9e3d704c246fd(l, lid0, t6, t8, x1, 2u32);
		}
		res = R([vbslq_u32(t6[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
				let t21 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), t20);
				t18[j] = if t21 { u32::MAX } else { 0 };
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
		} else {
			t16 = i880963914f6e299e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
		}
		let t22: R<1> = R([vmvnq_u32(t16[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let t24 = ix_on(t23, t0);
			let t25 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t24, 144);
			let t26: R<1>;
			let t27 = bits(&t23);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t30 = [0u32; 8];
				let mut t31 = t27;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
					t30[j] = t32;
				}
				t26 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			} else {
				t26 = i5fc9e3d704c246fd(l, lid0, t23, t25, x1, 3u32);
			}
			res = R([vbslq_u32(t23[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t23[0])]);
		}
		if any(&live) {
			let t33 = ix_on(live, t0);
			let t34 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 144);
			let t35: R<1>;
			let t36 = bits(&live);
			if t36.count_ones() <= 2 {
				let t37 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
				let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t39 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t41 = [0u32; 8];
				let mut t42 = t36;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i470b51067f3ebedb(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j], t39[j], t40[j] as i32);
					t41[j] = t43;
				}
				t35 = core::mem::transmute::<[u32; 8], R<1>>(t41);
			} else {
				t35 = i6f8c143ff36b8025(l, lid0, live, t34, x1, x2, x3);
			}
			res = R([vbslq_u32(live[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if887fe876c04e6f6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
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
		let t21 = icfec5b3b731b37b1(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `wv_group_work`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if899a0d6fe78e987(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8, x6: *const u8, x7: u32, x8: R<1>) -> R<1> {
	let [mut x9, mut x10, mut x11] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x1 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x8);
	let t2 = splat(2u32);
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t9 = [0u32; 8];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i3676fc6df2705439(l, lid0, x1, x6, x7.wrapping_add(j as u32), t8[j]);
				t9[j] = if t11 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			t6 = i3219960a3ffaeac8(l, lid0, t4, x1, x6, x7, x8);
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	let t12: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t13 = Z1;
		res = R([vbslq_u32(t12[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		let t14 = Z1;
		x9 = t14;
		x10 = t14;
		let t15 = iota(x7);
		let t16 = id85e75270821c834(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, t15);
		let t17 = t16.as_ptr() as *const u8;
		x11 = i728dbc0f2bb15a9a(l, lid0, live, t17, 0u32, x8, &mut x9, &mut x10);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x11[0], t18[0])]);
		let mut t20 = Z1;
		let t21: R<1> = R([vandq_u32(live[0], t19[0])]);
		let t22: R<1> = R([vbicq_u32(live[0], t19[0])]);
		{
			t20 = R([vbslq_u32(t21[0], x9[0], t20[0])]);
		}
		{
			t20 = R([vbslq_u32(t22[0], t14[0], t20[0])]);
		}
		let t23: R<1> = R([vaddq_u32(x10[0], t20[0])]);
		res = R([vbslq_u32(live[0], t23[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_source_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if89b4ec6fe758b15(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z1; 2];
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = icb19918e014521c0(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 1u32, (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
		let t12 = splat(4294967295u32);
		let t13: R<1> = R([vceqq_u32(x13[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = ie9b6294900e29a40(l, lid0, live, arg1, t15, t16, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t17);
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = ib5abc2fe73186d81(l, lid0, live, arg0, x11, t19, t20, t21, t22, t18.as_ptr(), x12, x10, x13, 1u32);
			let t23 = splat(268435456u32);
			let t24: R<1> = R([vorrq_u32(t23[0], x15[0])]);
			let t25 = splat64(x12 as usize as u64);
			let t26 = splat(3u32);
			let t27 = i5eb6b67aede8ef98(l, lid0, live, t25, t0, t26);
			let t28 = words1(t27);
			stj_u32(live, t24, |j| (x12 as *mut u8).add(t28[j] as usize * 1));
		}
	}
}

/// `enc_for_reads`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8aece492cbed11c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_4: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut x4_16: u32 = 0;
	let mut x4_20: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x4_56: u32 = 0;
	let mut x4_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = i99ba57168d0dc66d(l, lid0, live, x0, 32u32);
	x3 = i0ad452a6699a07a1(l, lid0, live, t0.as_ptr());
	let mut t1: bool = x3 >= 2u64;
	if t1 {
		t1 = (x1 as u64) <= x3;
	}
	if t1 {
		let t2 = if0995d2b912835fc(l, lid0, live, t0.as_ptr(), x1);
		x4_0 = (t2.as_ptr() as *const u32).read_unaligned();
		x4_4 = (t2.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
		x4_8 = (t2.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
		x4_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
		x4_16 = (t2.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
		x4_20 = (t2.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
		x4_24 = (t2.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
		x4_28 = (t2.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
		x4_32 = (t2.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
		x4_36 = (t2.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
		x4_40 = (t2.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
		x4_44 = (t2.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t2.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t2.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		x4_56 = (t2.as_ptr().wrapping_add(56) as *const u32).read_unaligned();
		x4_60 = (t2.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
		if ((x4_0) == (5u32)) {
			let mut t3 = [0u8; 64];
			(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x4_0);
			(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x4_4);
			(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8);
			(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12);
			(t3.as_mut_ptr().add(16) as *mut u32).write_unaligned(x4_16);
			(t3.as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20);
			(t3.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
			(t3.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
			(t3.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
			(t3.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
			(t3.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
			(t3.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
			(t3.as_mut_ptr().add(48) as *mut u32).write_unaligned(x4_48);
			(t3.as_mut_ptr().add(52) as *mut u32).write_unaligned(x4_52);
			(t3.as_mut_ptr().add(56) as *mut u32).write_unaligned(x4_56);
			(t3.as_mut_ptr().add(60) as *mut u32).write_unaligned(x4_60);
			res = (t3.as_ptr() as *const [u8; 64]).read_unaligned();
			return res;
		}
	}
	let t4 = i6a3b36628f030456(l, lid0, live, t0.as_ptr());
	res = (t4.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `merge_pscan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8dd5adce0bfac78(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4a0d388e267783c3(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4a0d388e267783c3(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `xt_full`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if92ae3d0e5135d19(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8, x4: R<1>, x5b: *const u8, x5i: u32, x6: u32, x7: u32, x8: u32, x9: u32, x10: u32, x11: u32) -> [[u8; 144]; 8] {
	let mut x12 = [[0u8; 144]; 8];
	let mut live = k;
	let mut res: [[u8; 144]; 8] = [[0u8; 144]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 144));
	let t3 = splat64(x1 as usize as u64);
	let t4 = words1(t1);
	stj_u64(live, t3, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 144));
	let t5 = words1(t1);
	stj_u64(live, x2, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 144));
	let t6 = splat64(x3 as usize as u64);
	let t7 = words1(t1);
	stj_u64(live, t6, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t7[j] as usize * 144));
	let t8 = words1(t1);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t8[j] as usize * 144));
	let t9 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t9[j] != 0 { core::ptr::copy((x5b as *const u8).wrapping_add((x5i.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x12.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(144)) as *mut u8, 56); } }
	let t10 = splat(x6);
	let t11 = words1(t1);
	stj_u32(live, t10, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t11[j] as usize * 144));
	let t12 = splat(x7);
	let t13 = words1(t1);
	stj_u32(live, t12, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t13[j] as usize * 144));
	let t14 = splat(x8);
	let t15 = words1(t1);
	stj_u32(live, t14, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t15[j] as usize * 144));
	let t16 = splat(x9);
	let t17 = words1(t1);
	stj_u32(live, t16, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t17[j] as usize * 144));
	let t18 = splat(x10);
	let t19 = words1(t1);
	stj_u32(live, t18, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t19[j] as usize * 144));
	let t20 = splat(x11);
	let t21 = words1(t1);
	stj_u32(live, t20, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t21[j] as usize * 144));
	let t22 = splat64(0u64);
	let t23 = words1(t1);
	stj_u64(live, t22, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t23[j] as usize * 144));
	let t24 = words1(t1);
	stj_u64(live, t22, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t24[j] as usize * 144));
	let t25 = splat(4294967295u32);
	let t26 = words1(t1);
	stj_u32(live, t25, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t26[j] as usize * 144));
	for j in 0..8 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(144)) as *const [u8; 144]).read_unaligned(); } }
	return res;
}

/// `enc_field_bits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if92f26b78b5905cb(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32, x2: u64, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = (x3 as u64).wrapping_mul(64u64);
	let mut t0: bool = x0 >= x4.wrapping_add(64u64);
	if !t0 {
		t0 = x0.wrapping_add(x1 as u64) <= x4;
	}
	if t0 {
		res = 0u64;
		return res;
	}
	let t1: u64;
	if ((x0) >= (x4)) {
		t1 = x2.wrapping_shl(((x0.wrapping_sub(x4) as u32) as u64) as u32);
	} else {
		t1 = x2.wrapping_shr(((x4.wrapping_sub(x0) as u32) as u64) as u32);
	}
	res = t1;
	return res;
}

/// `sk_atomic_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if95734dc60f87a8b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>) {
	let [mut x2, mut x3] = [Z1; 2];
	let mut x1 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	x1 = cat_w(lo(t3), hi(t3));
	x2 = lda_u32(x1, live);
	let mut t4 = live;
	loop {
		let t5 = Z1;
		let t6: R<1> = R([vcneq_u32(x2[0], t5[0])]);
		t4 = R([vandq_u32(t4[0], t6[0])]);
		if !any(&t4) { break; }
		let t7 = splat(1u32);
		let t8: R<1> = R([vsubq_u32(x2[0], t7[0])]);
		x3 = ifa235788f3a6c942(l, lid0, t4, x1, x2, t8);
		let t9: R<1> = R([vceqq_u32(x3[0], x2[0])]);
		let t10: R<1> = R([vandq_u32(t4[0], t9[0])]);
		{
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t11: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t11) {
			x2 = x3;
		}
		let t12: R<1> = R([vandq_u32(t4[0], live[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
}

/// `po_added`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if970ca69a8884664(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) -> u64 {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x0.wrapping_add(16usize) as *const u64).read_unaligned();
    let a2: u64 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0 = i656208bb0ca58c3e(l, lid0, live, a0, 65536u64);
	let t1 = ic48619a771d6bc6f(l, lid0, live, t0, a1);
	let t2 = ib808d7228f9513aa(l, lid0, live, x2, t1);
	let t3 = ic48619a771d6bc6f(l, lid0, live, x1, t2);
	let t4 = i656208bb0ca58c3e(l, lid0, live, a2, 65536u64);
	res = ic48619a771d6bc6f(l, lid0, live, t3, t4);
	return res;
}

/// `wave_head_count_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if97b19c99a907041(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `named_blocks_named_blocks_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if984483fd4c3f8d9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `fx_wants`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9baf0ef4d8a2ea8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i32, x2: bool) -> bool {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((a0) == (0u32)) {
		res = 1i32 != 0;
		return res;
	}
	if ((a0) == (1u32)) {
		let mut t0: bool = !x2;
		if !t0 {
			t0 = a1 != 1u32;
		}
		let mut t1: bool = t0;
		if !t1 {
			t1 = x1 < 0i32;
		}
		res = t1;
		return res;
	}
	let mut t2: bool = x2;
	if t2 {
		t2 = a1 == 2u32;
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = x1 > 0i32;
	}
	res = t3;
	return res;
}

/// `refused`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9cb0dc09e4ef856(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `pcol_whole`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9fc53d59e91c29f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x2 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = i2cab3e7538638aa3(l, lid0, live, t1, x1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], x3[r], t4[r])));
	}
	if any(&t6) {
		let t7: R<1> = R([x2[0]]);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t14);
		} else {
			t10 = i2cab3e7538638aa3(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t18[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `probe_of_cols`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa06e5dbf74fe25b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<2>, x5: R<1>) -> [[u8; 208]; 8] {
	let mut x6 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = i759d10f533d75784(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t3[j] as usize * 208));
	let t4 = words1(t2);
	stj_u64(live, x2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 208));
	let t5 = words1(t2);
	stj_u32(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t5[j] as usize * 208));
	let t6 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 208));
	let t7 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t7[j] as usize * 208));
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `ukl_atomic_cas`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa235788f3a6c942(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
	let mut t3 = [0u32; 8];
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t3.as_ptr().add(0))]);
	return res;
}

/// `made_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa4348aa083c0079(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = 384u32.wrapping_add(16u32.wrapping_mul(x2));
	x5 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = (x0.wrapping_add((x4.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
	if ((x5) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t0 = i6e79adbd32c800ab(l, lid0, live, x1, 328u32.wrapping_add(x5), 328u32.wrapping_add(x5).wrapping_add(x6));
	if any(&live) { core::ptr::copy(t0.as_ptr(), x3 as *mut u8, 24); }
	res = 1i32 != 0;
	return res;
}

/// `wv_chain_part`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa5503f0c537b9ed(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = if14f6669d904bb9c(l, lid0, live, x0, x1);
	let mut t0: bool = x2 == 3u32;
	if !t0 {
		t0 = x2 == 5u32;
	}
	if t0 {
		res = 1u32;
		return res;
	}
	let mut t1: bool = x2 == 9u32;
	if !t1 {
		t1 = x2 == 11u32;
	}
	if t1 {
		res = 3u32;
		return res;
	}
	let mut t2: bool = x2 == 4u32;
	if !t2 {
		t2 = x2 == 7u32;
	}
	let mut t3: bool = t2;
	if !t3 {
		t3 = x2 == 6u32;
	}
	let mut t4: bool = t3;
	if !t4 {
		t4 = x2 == 8u32;
	}
	let mut t5: bool = t4;
	if !t5 {
		t5 = x2 == 10u32;
	}
	let t6: u32;
	if t5 {
		t6 = 2u32;
	} else {
		t6 = 0u32;
	}
	res = t6;
	return res;
}

/// `change_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa758b5c08dc570e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `px_hash_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa8853ba4c459586(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = 2654435769u32 ^ (x2 | x3.wrapping_shl(8u32 as u32));
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		if (((((x3).wrapping_shr((x5) as u32)) & (1u32))) != (0u32)) {
			let t0 = i4f183bad7316eb74(l, lid0, live, x0, x1, x5);
			x4 = i2051413a3e6cf3cc(l, lid0, live, x4, t0);
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4 ^ x4.wrapping_shr(15u32 as u32);
	return res;
}

/// `po_joins`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa96581282ccd82c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = i680e3cc58a4fda2e(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 128);
	let t3 = i3101405974d17494(l, lid0, live, t2, 26u32);
	let t4 = ne64(x3, t3);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x1b as *const u8, t7, 128);
		let t9: R<2>;
		let t10 = bits(&t5);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 25u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t9 = i3101405974d17494(l, lid0, t5, t8, 25u32);
		}
		let t16 = ne64(x3, t9);
		t6 = R([vbslq_u32(t5[0], t16[0], t6[0])]);
	}
	let t17: R<1> = R([vandq_u32(live[0], t6[0])]);
	let mut t18: R<1> = t6;
	if any(&t17) {
		let t19 = ix_on(t17, t0);
		let t20 = ld_u64(x1b as *const u8, t19, 128);
		let t21: R<2>;
		let t22 = bits(&t17);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 16]>(t20);
			let mut t24 = [0u32; 16];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, 27u32);
				let t27: u64 = t26 as u64;
				t24[j] = t27 as u32;
				t24[8 + j] = (t27 >> 32) as u32;
			}
			t21 = core::mem::transmute::<[u32; 16], R<2>>(t24);
		} else {
			t21 = i3101405974d17494(l, lid0, t17, t20, 27u32);
		}
		let t28 = ne64(x3, t21);
		t18 = R([vbslq_u32(t17[0], t28[0], t18[0])]);
	}
	res = t18;
	return res;
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifafffa1b7f841489(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ia15e57508cc34329(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `sk_sat_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb0ed58d024ed8fa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + x1;
	let t1 = lt64(t0, x0);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat64(18446744073709551615u64);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t5[r], t2[r])));
	}
	{
		let t6 = x0 + x1;
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t6[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `plan_order_patterns_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb337cb0dc3335fc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id5fcf8ed9112f9b0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id5fcf8ed9112f9b0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_agg_rel`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb675e8bacc06e11(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (2147483648u32 | x0.wrapping_shl(8u32 as u32)) | 4u32.wrapping_mul(x1).wrapping_add(x2);
	return res;
}

/// `st_key_ar`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbdf1c5eaa55e07d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x0 as usize as u64);
	let t1 = i6b371e870e33c626(l, lid0, live, t0, x1);
	let t2 = i4abf703d0837b218(l, lid0, live, x0, x1);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(1u32);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = Z1;
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = R([vsubq_u32(t1[0], t3[0])]);
	return res;
}

/// `claim`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbf29e6a87ce9f48(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: u32, x3: u32) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(x3);
		let t3: R<1> = R([vaddq_u32(x5[0], t2[0])]);
		let t4 = splat(1u32);
		let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
		let t6 = splat(!x3.wrapping_sub(1u32));
		x6 = R([vandq_u32(t5[0], t6[0])]);
		let t7: R<1> = R([x6[0]]);
		let t8 = splat64(((x2 as u64) as usize as *const u8) as usize as u64) + cat_w(t7, Z1);
		let t9 = cat_w(lo(t8), hi(t8));
		let t10 = i33e515bd44c9eac0(l, lid0, t0, arg5, x1, t9);
		let t11: R<1> = R([vmvnq_u32(t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(4294967295u32);
			res = R([vbslq_u32(t12[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15 = splat(x2);
			let t16: R<1> = R([vaddq_u32(x6[0], t15[0])]);
			let t17 = splat64(x4 as usize as u64);
			x7 = ifa235788f3a6c942(l, lid0, t14, t17, x5, t16);
			let t18: R<1> = R([vceqq_u32(x7[0], x5[0])]);
			let t19: R<1> = R([vandq_u32(t14[0], t18[0])]);
			{
				res = R([vbslq_u32(t19[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t20: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t20) {
				x5 = x7;
			}
		}
		let t21: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `tr_key_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc0f394f048a7536(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = x1;
	x5 = 0u32;
	't0: loop {
		if !(x5.wrapping_add(x2) < x3) { break; }
		't1: {
			if (((((x0).wrapping_shr(((8u32).wrapping_add(x5)) as u32)) & (1u32))) == (0u32)) {
				break 't1;
			}
			if ((x4) == (0u32)) {
				res = x5;
				return res;
			}
			let t2 = x4;
			x4 = x4.wrapping_sub(1u32);
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	if ((((x0) & (255u32))) != (0u32)) {
		if ((x4) == (0u32)) {
			res = (x0 & 255u32).wrapping_sub(1u32);
			return res;
		}
		let t4 = x4;
		x4 = x4.wrapping_sub(1u32);
	}
	res = x3.wrapping_sub(1u32);
	return res;
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc18ab832c9fc59e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ie73f551d53e0ac68(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `sk_page_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc23fee657993e91(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = x1 - splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64);
	let t0 = ge64s(x1, splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64));
	let t1 = ge64s(x2, splat64(0i64 as u64));
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = lt64s(x2, splat64(4096i64 as u64));
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([x2[0]]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		let t9 = splat(4294967295u32);
		t5 = R([vbslq_u32(t7[0], t9[0], t5[0])]);
	}
	res = t5;
	return res;
}

/// `st_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc74e0efb45e3bd0(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x1))));
	return res;
}

/// `ch_measure`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc8ed448ce65da04(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x7: bool = false;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x3, mut x6, mut x8, mut x9, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x42, mut x43] = [Z1; 33];
	let [mut x4, mut x5, mut x10, mut x11, mut x14] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	x3 = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(24u32).wrapping_add(2560u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(24u32))]);
	let t0 = Z1;
	let t1 = words1(x3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t1[j] as usize * 1));
	let t2 = splat(4u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4 = words1(t3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t4[j] as usize * 1));
	let t5 = splat(8u32);
	let t6: R<1> = R([vaddq_u32(x3[0], t5[0])]);
	let t7 = words1(t6);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(12u32);
	let t9: R<1> = R([vaddq_u32(x3[0], t8[0])]);
	let t10 = words1(t9);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t10[j] as usize * 1));
	let t11 = iota(x2);
	let t12 = ibf5e303eb96b96e9(l, lid0, live, x0, t11);
	let t13 = splat(4294967295u32);
	let t14: R<1> = R([vceqq_u32(t12[0], t13[0])]);
	let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
	{
		live = R([vbicq_u32(live[0], t15[0])]);
	}
	if any(&live) {
		let t16 = splat64(a0 as usize as u64);
		let t17 = splat(a1);
		x4 = ie66e47c31f67939d(l, lid0, live, t16, t17, t11, t0);
		let t18 = splat(1u32);
		x5 = ie66e47c31f67939d(l, lid0, live, t16, t17, t11, t18);
		x6 = ic3c7275db1ca9f10(l, lid0, live, x0, x1, x4, x5);
		x7 = 1i32 != 0;
		x8 = t0;
		x9 = t0;
		let t19 = splat64(0i64 as u64);
		x10 = t19;
		x11 = t19;
		x12 = ifcf376b0e11d9b4f(l, lid0, live, x0, x4, x5, 1i32 != 0, t19, t19);
		let mut t20 = live;
		loop {
			let t21: R<1> = R([vcneq_u32(x12[0], t13[0])]);
			t20 = R([vandq_u32(t20[0], t21[0])]);
			if !any(&t20) { break; }
			let mut t22 = Z1;
			x10 = i28f2cc2fe7408237(l, lid0, t20, x0, x12);
			x11 = ia88efc4e3f2d8073(l, lid0, t20, x0, x12);
			x7 = 0i32 != 0;
			x13 = ie8e949bf2fc88d66(l, lid0, t20, x0, x4, x5, x10, x11);
			let t23 = splat(a2);
			x14 = ie66e47c31f67939d(l, lid0, t20, t16, t23, x12, t2);
			let t24 = x8;
			x8 = R([vsubq_u32(x8[0], t20[0])]);
			let t25 = splat(16u32);
			let t26: R<1> = R([vcgtq_u32(x13[0], t25[0])]);
			let t27: R<1> = R([vceqq_u32(x9[0], t0[0])]);
			let t28: R<1> = R([vandq_u32(t26[0], t27[0])]);
			let t29: R<1> = R([vandq_u32(t20[0], t28[0])]);
			{
				let t30 = splat(2u32);
				x9 = R([vbslq_u32(t29[0], t30[0], x9[0])]);
			}
			let t31: R<2>;
			let t32 = bits(&t20);
			if t32.count_ones() <= 2 {
				let mut t33 = [0u32; 16];
				let mut t34 = t32;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 27u32);
					let t36: u64 = t35 as u64;
					t33[j] = t36 as u32;
					t33[8 + j] = (t36 >> 32) as u32;
				}
				t31 = core::mem::transmute::<[u32; 16], R<2>>(t33);
			} else {
				let t37 = i33c18fc931fb820f(l, lid0, t20, x1, 27u32);
				t31 = splat64(t37 as u64);
			}
			let t38 = eq64(x14, t31);
			let t39: R<1> = R([vandq_u32(t20[0], t38[0])]);
			if any(&t39) {
				let t40 = splat(5u32);
				let t41 = ie66e47c31f67939d(l, lid0, t39, t16, t23, x12, t40);
				let t42: R<1> = R([vceqq_u32(x13[0], t0[0])]);
				let mut t43 = Z1;
				let t44: R<1> = R([vandq_u32(t39[0], t42[0])]);
				let t45: R<1> = R([vbicq_u32(t39[0], t42[0])]);
				{
					t43 = R([vbslq_u32(t44[0], t0[0], t43[0])]);
				}
				{
					let t46: R<1> = R([vsubq_u32(x13[0], t18[0])]);
					t43 = R([vbslq_u32(t45[0], t46[0], t43[0])]);
				}
				let t47: R<1>;
				let t48 = bits(&t39);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 16]>(t41);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
					let mut t51 = [0u32; 8];
					let mut t52 = t48;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i5b15aa6af28abf99(l, lid0, splat(u32::MAX), x1, ((t49[8 + j] as u64) << 32 | t49[j] as u64) as i64, t50[j]);
						t51[j] = t53;
					}
					t47 = core::mem::transmute::<[u32; 8], R<1>>(t51);
				} else {
					let t54 = splat64(x1 as usize as u64);
					t47 = ib78d51f9eb30ea9d(l, lid0, t39, t54, t41, t43);
				}
				let t55: R<1> = R([vceqq_u32(t47[0], t13[0])]);
				let t56: R<1> = R([vceqq_u32(x9[0], t0[0])]);
				let t57: R<1> = R([vandq_u32(t55[0], t56[0])]);
				let t58: R<1> = R([vandq_u32(t39[0], t57[0])]);
				{
					let t59 = splat(10u32);
					x9 = R([vbslq_u32(t58[0], t59[0], x9[0])]);
				}
				t22 = R([vorrq_u32(t22[0], t39[0])]);
			}
			let t60: R<1> = R([vbicq_u32(vandq_u32(t20[0], live[0]), t22[0])]);
			if any(&t60) {
				let t61: R<2>;
				let t62 = bits(&t60);
				if t62.count_ones() <= 2 {
					let mut t63 = [0u32; 16];
					let mut t64 = t62;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 26u32);
						let t66: u64 = t65 as u64;
						t63[j] = t66 as u32;
						t63[8 + j] = (t66 >> 32) as u32;
					}
					t61 = core::mem::transmute::<[u32; 16], R<2>>(t63);
				} else {
					let t67 = i33c18fc931fb820f(l, lid0, t60, x1, 26u32);
					t61 = splat64(t67 as u64);
				}
				let t68 = eq64(x14, t61);
				let t69: R<1> = R([vbicq_u32(t60[0], t68[0])]);
				let mut t70: R<1> = t68;
				if any(&t69) {
					let t71: R<2>;
					let t72 = bits(&t69);
					if t72.count_ones() <= 2 {
						let mut t73 = [0u32; 16];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 28u32);
							let t76: u64 = t75 as u64;
							t73[j] = t76 as u32;
							t73[8 + j] = (t76 >> 32) as u32;
						}
						t71 = core::mem::transmute::<[u32; 16], R<2>>(t73);
					} else {
						let t77 = i33c18fc931fb820f(l, lid0, t69, x1, 28u32);
						t71 = splat64(t77 as u64);
					}
					let t78 = eq64(x14, t71);
					t70 = R([vbslq_u32(t69[0], t78[0], t70[0])]);
				}
				let t79: R<1> = R([vandq_u32(t60[0], t70[0])]);
				if any(&t79) {
					t22 = R([vorrq_u32(t22[0], t79[0])]);
				}
				let t80: R<1> = R([vbicq_u32(vandq_u32(t60[0], live[0]), t22[0])]);
				if any(&t80) {
					let t81 = splat(5u32);
					let t82 = ie66e47c31f67939d(l, lid0, t80, t16, t23, x12, t81);
					let t83: R<1>;
					let t84 = bits(&t80);
					if t84.count_ones() <= 2 {
						let t85 = core::mem::transmute::<R<2>, [u32; 16]>(t82);
						let t86 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
						let mut t87 = [0u32; 8];
						let mut t88 = t84;
						while t88 != 0 {
							let j = t88.trailing_zeros() as usize;
							t88 &= t88 - 1;
							let t89 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t85[8 + j] as u64) << 32 | t85[j] as u64) as i64, t86[j]);
							t87[j] = t89;
						}
						t83 = core::mem::transmute::<[u32; 8], R<1>>(t87);
					} else {
						let t90 = splat64(x1 as usize as u64);
						t83 = if1a36b5535dd44a3(l, lid0, t80, t90, t82, x13);
					}
					x15 = t83;
					let t91: R<1> = R([vcneq_u32(x15[0], t13[0])]);
					let t92: R<1> = R([vmvnq_u32(x6[0])]);
					let t93: R<1> = R([vandq_u32(t91[0], t92[0])]);
					let t94 = splat(6u32);
					let t95: R<1> = R([vcneq_u32(x15[0], t94[0])]);
					let t96: R<1> = R([vandq_u32(t93[0], t95[0])]);
					let t97: R<1> = R([vceqq_u32(x9[0], t0[0])]);
					let t98: R<1> = R([vandq_u32(t96[0], t97[0])]);
					let t99: R<1> = R([vandq_u32(t80[0], t98[0])]);
					{
						let t100 = splat(3u32);
						x9 = R([vbslq_u32(t99[0], t100[0], x9[0])]);
					}
				}
			}
			let t101: R<1> = R([vandq_u32(t20[0], live[0])]);
			let t102 = ifcf376b0e11d9b4f(l, lid0, t101, x0, x4, x5, x7, x10, x11);
			x12 = R([vbslq_u32(t101[0], t102[0], x12[0])]);
		}
		let t103 = splat64(((-1i32) as i64) as u64);
		let t104 = splat64(((-1i32) as i64) as u64);
		x16 = ie8e949bf2fc88d66(l, lid0, live, x0, x4, x5, t103, t104);
		let t105 = splat(16u32);
		let t106: R<1> = R([vaddq_u32(x3[0], t105[0])]);
		let t107 = ix_on(live, t106);
		x17 = ld_u32(x1 as *const u8, t107, 1);
		let t108 = splat(20u32);
		let t109: R<1> = R([vaddq_u32(x3[0], t108[0])]);
		let t110 = ix_on(live, t109);
		let t111 = ld_u32(x1 as *const u8, t110, 1);
		let t112 = splat(184u32);
		let t113: R<1> = R([vmulq_u32(t112[0], t111[0])]);
		let t114 = splat((x1.wrapping_add(584usize) as *const u32).read_unaligned());
		x18 = R([vaddq_u32(t114[0], t113[0])]);
		let t115 = splat(64u32);
		let t116: R<1> = R([vcgtq_u32(x8[0], t115[0])]);
		let t117: R<1> = R([vandq_u32(live[0], t116[0])]);
		{
			x9 = R([vbslq_u32(t117[0], t18[0], x9[0])]);
		}
		let t118: R<1> = R([vbicq_u32(live[0], t116[0])]);
		{
			let t119: R<1> = R([vcgtq_u32(x16[0], t105[0])]);
			let t120: R<1> = R([vceqq_u32(x9[0], t0[0])]);
			let t121: R<1> = R([vandq_u32(t119[0], t120[0])]);
			let t122: R<1> = R([vandq_u32(t118[0], t121[0])]);
			{
				let t123 = splat(2u32);
				x9 = R([vbslq_u32(t122[0], t123[0], x9[0])]);
			}
		}
		let t124: R<1> = R([vceqq_u32(x9[0], t0[0])]);
		let t125: R<1> = R([vcgtq_u32(x17[0], t0[0])]);
		let t126: R<1> = R([vandq_u32(t124[0], t125[0])]);
		let t127: R<1> = R([vandq_u32(live[0], t126[0])]);
		if any(&t127) {
			let t128 = i4c69c6a8b0be4640(l, lid0, t127, x0, x1, x18, x17, x4, x5, x6);
			x9 = R([vbslq_u32(t127[0], t128[0], x9[0])]);
		}
		let t129: R<1> = R([vcneq_u32(x9[0], t0[0])]);
		let t130: R<1> = R([vandq_u32(live[0], t129[0])]);
		if any(&t130) {
			let t131: R<1> = R([vaddq_u32(x3[0], t8[0])]);
			let t132 = words1(t131);
			stj_u32(t130, x9, |j| (x1 as *mut u8).add(t132[j] as usize * 1));
			live = R([vbicq_u32(live[0], t130[0])]);
		}
		if any(&live) {
			x22 = i233a4ac9bf621054(l, lid0, live, x0, x1, x4, x5, 0u32, t0, x18, x17, &mut x19, &mut x20, &mut x21);
			let mut t133 = Z1;
			let t134: R<1> = R([vandq_u32(live[0], x6[0])]);
			let t135: R<1> = R([vbicq_u32(live[0], x6[0])]);
			{
				t133 = R([vbslq_u32(t134[0], t0[0], t133[0])]);
			}
			{
				t133 = R([vbslq_u32(t135[0], t18[0], t133[0])]);
			}
			x23 = t133;
			let t136: R<1> = R([vaddq_u32(x22[0], x23[0])]);
			x24 = i3b1cda586e8d6a5b(l, lid0, live, t136, x19, x16);
			let mut t137 = Z1;
			let t138: R<1> = R([vandq_u32(live[0], x6[0])]);
			let t139: R<1> = R([vbicq_u32(live[0], x6[0])]);
			{
				t137 = R([vbslq_u32(t138[0], t18[0], t137[0])]);
			}
			{
				let t140 = splat(2u32);
				let t141: R<1> = R([vaddq_u32(t140[0], x21[0])]);
				t137 = R([vbslq_u32(t139[0], t141[0], t137[0])]);
			}
			x25 = t137;
			x26 = R([vaddq_u32(x22[0], x23[0])]);
			x27 = x20;
			x28 = 0u32;
			let mut t142 = live;
			loop {
				let t143 = splat(x28);
				let t144: R<1> = R([vcltq_u32(t143[0], x17[0])]);
				t142 = R([vandq_u32(t142[0], t144[0])]);
				if !any(&t142) { break; }
				let mut t145 = Z1;
				let t146 = splat(184u32.wrapping_mul(x28));
				x29 = R([vaddq_u32(x18[0], t146[0])]);
				x30 = 1u32;
				loop {
					if !(x30 <= 2u32) { break; }
					let mut t147 = Z1;
					let t148: R<1>;
					if ((x30) == (1u32)) {
						let t149: R<1>;
						let t150 = bits(&t142);
						if t150.count_ones() <= 2 {
							let t151 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
							let mut t152 = [0u32; 8];
							let mut t153 = t150;
							while t153 != 0 {
								let j = t153.trailing_zeros() as usize;
								t153 &= t153 - 1;
								let t154 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t151[j], 32u32);
								t152[j] = t154;
							}
							t149 = core::mem::transmute::<[u32; 8], R<1>>(t152);
						} else {
							let t155 = splat64(x1 as usize as u64);
							t149 = ie9dee7158312ecf0(l, lid0, t142, t155, x29, 32u32);
						}
						t148 = t149;
					} else {
						let t156: R<1>;
						let t157 = bits(&t142);
						if t157.count_ones() <= 2 {
							let t158 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
							let mut t159 = [0u32; 8];
							let mut t160 = t157;
							while t160 != 0 {
								let j = t160.trailing_zeros() as usize;
								t160 &= t160 - 1;
								let t161 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t158[j], 36u32);
								t159[j] = t161;
							}
							t156 = core::mem::transmute::<[u32; 8], R<1>>(t159);
						} else {
							let t162 = splat64(x1 as usize as u64);
							t156 = ie9dee7158312ecf0(l, lid0, t142, t162, x29, 36u32);
						}
						t148 = t156;
					}
					x31 = t148;
					let t163: R<1>;
					if ((x30) == (1u32)) {
						let t164: R<1>;
						let t165 = bits(&t142);
						if t165.count_ones() <= 2 {
							let t166 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
							let mut t167 = [0u32; 8];
							let mut t168 = t165;
							while t168 != 0 {
								let j = t168.trailing_zeros() as usize;
								t168 &= t168 - 1;
								let t169 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t166[j], 16u32);
								t167[j] = t169;
							}
							t164 = core::mem::transmute::<[u32; 8], R<1>>(t167);
						} else {
							let t170 = splat64(x1 as usize as u64);
							t164 = ie9dee7158312ecf0(l, lid0, t142, t170, x29, 16u32);
						}
						let t171: R<1>;
						let t172 = bits(&t142);
						if t172.count_ones() <= 2 {
							let t173 = core::mem::transmute::<R<1>, [u32; 8]>(t164);
							let mut t174 = [0u32; 8];
							let mut t175 = t172;
							while t175 != 0 {
								let j = t175.trailing_zeros() as usize;
								t175 &= t175 - 1;
								let t176 = idcf82539536700f9(l, lid0, splat(u32::MAX), t173[j]);
								t174[j] = t176;
							}
							t171 = core::mem::transmute::<[u32; 8], R<1>>(t174);
						} else {
							t171 = i2b891e2335a1efd6(l, lid0, t142, t164);
						}
						t163 = t171;
					} else {
						let t177: R<1>;
						let t178 = bits(&t142);
						if t178.count_ones() <= 2 {
							let t179 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
							let mut t180 = [0u32; 8];
							let mut t181 = t178;
							while t181 != 0 {
								let j = t181.trailing_zeros() as usize;
								t181 &= t181 - 1;
								let t182 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t179[j], 12u32);
								t180[j] = t182;
							}
							t177 = core::mem::transmute::<[u32; 8], R<1>>(t180);
						} else {
							let t183 = splat64(x1 as usize as u64);
							t177 = ie9dee7158312ecf0(l, lid0, t142, t183, x29, 12u32);
						}
						t163 = R([vaddq_u32(t177[0], t18[0])]);
					}
					x32 = t163;
					let t184: R<1> = R([vceqq_u32(x31[0], t0[0])]);
					let t185: R<1> = R([vandq_u32(t142[0], t184[0])]);
					if any(&t185) {
						t147 = R([vorrq_u32(t147[0], t185[0])]);
					}
					let t186: R<1> = R([vbicq_u32(vandq_u32(t142[0], live[0]), t147[0])]);
					if any(&t186) {
						x36 = i233a4ac9bf621054(l, lid0, t186, x0, x1, x4, x5, x30, x29, x18, x17, &mut x33, &mut x34, &mut x35);
						let t187: R<1>;
						let t188 = bits(&t186);
						if t188.count_ones() <= 2 {
							let t189 = core::mem::transmute::<R<1>, [u32; 8]>(x36);
							let t190 = core::mem::transmute::<R<1>, [u32; 8]>(x33);
							let t191 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
							let mut t192 = [0u32; 8];
							let mut t193 = t188;
							while t193 != 0 {
								let j = t193.trailing_zeros() as usize;
								t193 &= t193 - 1;
								let t194 = i9e6586e8d9e5d107(l, lid0, splat(u32::MAX), t189[j], t190[j], t191[j]);
								t192[j] = t194;
							}
							t187 = core::mem::transmute::<[u32; 8], R<1>>(t192);
						} else {
							t187 = i3b1cda586e8d6a5b(l, lid0, t186, x36, x33, x32);
						}
						x37 = t187;
						let t195: R<1> = R([vcgtq_u32(x37[0], x24[0])]);
						let t196: R<1> = R([vandq_u32(t186[0], t195[0])]);
						{
							x24 = R([vbslq_u32(t196[0], x37[0], x24[0])]);
						}
						let t197: R<1> = R([vcgtq_u32(x36[0], x26[0])]);
						let t198: R<1> = R([vandq_u32(t186[0], t197[0])]);
						{
							x26 = R([vbslq_u32(t198[0], x36[0], x26[0])]);
						}
						let t199: R<1>;
						let t200 = bits(&t186);
						if t200.count_ones() <= 2 {
							let t201 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
							let mut t202 = [0u32; 8];
							let mut t203 = t200;
							while t203 != 0 {
								let j = t203.trailing_zeros() as usize;
								t203 &= t203 - 1;
								let t204 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t201[j], 4u32);
								t202[j] = t204;
							}
							t199 = core::mem::transmute::<[u32; 8], R<1>>(t202);
						} else {
							let t205 = splat64(x1 as usize as u64);
							t199 = ie9dee7158312ecf0(l, lid0, t186, t205, x29, 4u32);
						}
						x38 = t199;
						let t206: R<1> = R([vmvnq_u32(x6[0])]);
						let t207: R<1> = R([vandq_u32(vdupq_n_u32(if x30 == 2u32 { u32::MAX } else { 0 }), t206[0])]);
						let t208 = splat(3u32);
						let t209: R<1> = R([vceqq_u32(x38[0], t208[0])]);
						let t210: R<1> = R([vceqq_u32(x38[0], t2[0])]);
						let t211: R<1> = R([vorrq_u32(t209[0], t210[0])]);
						let t212: R<1> = R([vandq_u32(t207[0], t211[0])]);
						let t213: R<1> = R([vandq_u32(t186[0], t212[0])]);
						{
							let t214: R<1> = R([vaddq_u32(x36[0], t18[0])]);
							let t215: R<1>;
							let t216 = bits(&t213);
							if t216.count_ones() <= 2 {
								let t217 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
								let mut t218 = [0u32; 8];
								let mut t219 = t216;
								while t219 != 0 {
									let j = t219.trailing_zeros() as usize;
									t219 &= t219 - 1;
									let t220 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t217[j], 12u32);
									t218[j] = t220;
								}
								t215 = core::mem::transmute::<[u32; 8], R<1>>(t218);
							} else {
								let t221 = splat64(x1 as usize as u64);
								t215 = ie9dee7158312ecf0(l, lid0, t213, t221, x29, 12u32);
							}
							let t222: R<1> = R([vaddq_u32(x33[0], t215[0])]);
							let t223: R<1> = R([vaddq_u32(t222[0], t18[0])]);
							let t224: R<1>;
							let t225 = bits(&t213);
							if t225.count_ones() <= 2 {
								let t226 = core::mem::transmute::<R<1>, [u32; 8]>(t214);
								let t227 = core::mem::transmute::<R<1>, [u32; 8]>(t223);
								let t228 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
								let mut t229 = [0u32; 8];
								let mut t230 = t225;
								while t230 != 0 {
									let j = t230.trailing_zeros() as usize;
									t230 &= t230 - 1;
									let t231 = i9e6586e8d9e5d107(l, lid0, splat(u32::MAX), t226[j], t227[j], t228[j]);
									t229[j] = t231;
								}
								t224 = core::mem::transmute::<[u32; 8], R<1>>(t229);
							} else {
								t224 = i3b1cda586e8d6a5b(l, lid0, t213, t214, t223, x32);
							}
							x39 = t224;
							let t232: R<1> = R([vcgtq_u32(x39[0], x24[0])]);
							let t233: R<1> = R([vandq_u32(t213[0], t232[0])]);
							{
								x24 = R([vbslq_u32(t233[0], x39[0], x24[0])]);
							}
							let t234: R<1> = R([vaddq_u32(x36[0], t18[0])]);
							let t235: R<1> = R([vcgtq_u32(t234[0], x26[0])]);
							let t236: R<1> = R([vandq_u32(t213[0], t235[0])]);
							{
								let t237: R<1> = R([vaddq_u32(x36[0], t18[0])]);
								x26 = R([vbslq_u32(t236[0], t237[0], x26[0])]);
							}
						}
						let t238: R<1>;
						let t239 = bits(&t186);
						if t239.count_ones() <= 2 {
							let t240 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
							let mut t241 = [0u32; 8];
							let mut t242 = t239;
							while t242 != 0 {
								let j = t242.trailing_zeros() as usize;
								t242 &= t242 - 1;
								let t243 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t240[j], 44u32);
								t241[j] = t243;
							}
							t238 = core::mem::transmute::<[u32; 8], R<1>>(t241);
						} else {
							let t244 = splat64(x1 as usize as u64);
							t238 = ie9dee7158312ecf0(l, lid0, t186, t244, x29, 44u32);
						}
						x40 = t238;
						let t245 = splat(7u32);
						let t246: R<1> = R([vandq_u32(x40[0], t245[0])]);
						let t247: R<1> = R([vcneq_u32(t246[0], t0[0])]);
						let t248: R<1> = R([vandq_u32(vdupq_n_u32(if x30 == 2u32 { u32::MAX } else { 0 }), t247[0])]);
						let t249: R<1> = R([vandq_u32(t186[0], t248[0])]);
						{
							let t250: R<1>;
							let t251 = bits(&t249);
							if t251.count_ones() <= 2 {
								let t252 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
								let mut t253 = [0u32; 8];
								let mut t254 = t251;
								while t254 != 0 {
									let j = t254.trailing_zeros() as usize;
									t254 &= t254 - 1;
									let t255 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t252[j], 12u32);
									t253[j] = t255;
								}
								t250 = core::mem::transmute::<[u32; 8], R<1>>(t253);
							} else {
								let t256 = splat64(x1 as usize as u64);
								t250 = ie9dee7158312ecf0(l, lid0, t249, t256, x29, 12u32);
							}
							x41 = t250;
							let t257 = splat(16711680u32);
							let t258: R<1> = R([vandq_u32(x40[0], t257[0])]);
							let t259: R<1> = R([vshlq_u32(t258[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
							let t260: R<1>;
							let t261 = bits(&t249);
							if t261.count_ones() <= 2 {
								let t262 = core::mem::transmute::<R<1>, [u32; 8]>(x36);
								let t263 = core::mem::transmute::<R<1>, [u32; 8]>(x33);
								let t264 = core::mem::transmute::<R<1>, [u32; 8]>(t259);
								let mut t265 = [0u32; 8];
								let mut t266 = t261;
								while t266 != 0 {
									let j = t266.trailing_zeros() as usize;
									t266 &= t266 - 1;
									let t267 = i9e6586e8d9e5d107(l, lid0, splat(u32::MAX), t262[j], t263[j], t264[j]);
									t265[j] = t267;
								}
								t260 = core::mem::transmute::<[u32; 8], R<1>>(t265);
							} else {
								t260 = i3b1cda586e8d6a5b(l, lid0, t249, x36, x33, t259);
							}
							x42 = t260;
							let t268 = splat(2u32);
							let t269: R<1> = R([vmulq_u32(t268[0], x41[0])]);
							let t270: R<1> = R([vaddq_u32(x41[0], t18[0])]);
							let t271: R<1>;
							let t272 = bits(&t249);
							if t272.count_ones() <= 2 {
								let t273 = core::mem::transmute::<R<1>, [u32; 8]>(t269);
								let t274 = core::mem::transmute::<R<1>, [u32; 8]>(t270);
								let mut t275 = [0u32; 8];
								let mut t276 = t272;
								while t276 != 0 {
									let j = t276.trailing_zeros() as usize;
									t276 &= t276 - 1;
									let t277 = i9e6586e8d9e5d107(l, lid0, splat(u32::MAX), 2u32, t273[j], t274[j]);
									t275[j] = t277;
								}
								t271 = core::mem::transmute::<[u32; 8], R<1>>(t275);
							} else {
								t271 = i3b1cda586e8d6a5b(l, lid0, t249, t268, t269, t270);
							}
							x43 = t271;
							let t278: R<1> = R([vcgtq_u32(x42[0], x24[0])]);
							let t279: R<1> = R([vandq_u32(t249[0], t278[0])]);
							{
								x24 = R([vbslq_u32(t279[0], x42[0], x24[0])]);
							}
							let t280: R<1> = R([vcgtq_u32(x43[0], x24[0])]);
							let t281: R<1> = R([vandq_u32(t249[0], t280[0])]);
							{
								x24 = R([vbslq_u32(t281[0], x43[0], x24[0])]);
							}
							let t282: R<1> = R([vcgtq_u32(t268[0], x26[0])]);
							let t283: R<1> = R([vandq_u32(t249[0], t282[0])]);
							{
								x26 = R([vbslq_u32(t283[0], t268[0], x26[0])]);
							}
						}
						let t284: R<1> = R([vcgtq_u32(x34[0], x27[0])]);
						let t285: R<1> = R([vandq_u32(t186[0], t284[0])]);
						{
							x27 = R([vbslq_u32(t285[0], x34[0], x27[0])]);
						}
						let t286: R<1> = R([vaddq_u32(x25[0], x31[0])]);
						x25 = R([vbslq_u32(t186[0], t286[0], x25[0])]);
					}
					let t287 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				let t288: R<1> = R([vandq_u32(t142[0], live[0])]);
				let t289 = x28;
				x28 = x28.wrapping_add(1u32);
			}
			let t290 = words1(x3);
			stj_u32(live, x24, |j| (x1 as *mut u8).add(t290[j] as usize * 1));
			let t291: R<1> = R([vaddq_u32(x3[0], t2[0])]);
			let t292 = words1(t291);
			stj_u32(live, x25, |j| (x1 as *mut u8).add(t292[j] as usize * 1));
			let t293: R<1> = R([vshlq_u32(x27[0], vdupq_n_s32((16u32 & 31) as i32))]);
			let t294: R<1> = R([vorrq_u32(x26[0], t293[0])]);
			let t295: R<1> = R([vaddq_u32(x3[0], t5[0])]);
			let t296 = words1(t295);
			stj_u32(live, t294, |j| (x1 as *mut u8).add(t296[j] as usize * 1));
		}
	}
}

/// `wave_head_claim_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcabd3cbbe54c1b7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x33 = [[0u8; 24]; 8];
	let mut x37 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x32: u32 = 0;
	let [mut x19, mut x20, mut x23, mut x24, mut x25, mut x26, mut x27, mut x30, mut x31, mut x34, mut x35, mut x36, mut x38, mut x39] = [Z1; 14];
	let mut x29 = Z2;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32(x15 as *const u8, t14, 1);
		let t16: R<1> = R([vshlq_u32(t15[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(6u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			x17 = (arg2 as *const u32).read_unaligned();
			x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x19 = i5d4b6f6fcc7c03a8(l, lid0, live, x11, x14, x15, t0, x17);
			let t20 = splat64(x15 as usize as u64);
			let t21 = Z1;
			let t22 = i5eb6b67aede8ef98(l, lid0, live, t20, t0, t21);
			let t23 = ix_on(live, t22);
			let t24 = ld_u32(x15 as *const u8, t23, 1);
			let t25 = splat64(x11 as usize as u64);
			let t26 = splat(x17);
			x20 = ibc0c30cbf3bd0e8e(l, lid0, live, t25, t24, t26);
			x21 = (x16.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t30 = ie9b6294900e29a40(l, lid0, live, arg1, t27, t28, 5u32, x18, 2u32, t29);
			let t31 = splat64(x15 as usize as u64);
			let t32 = splat(2u32);
			let t33 = i5eb6b67aede8ef98(l, lid0, live, t31, t0, t32);
			let t34 = ix_on(live, t33);
			x23 = ld_u32(x15 as *const u8, t34, 1);
			let t35 = i0b88f9fb77be5704(l, lid0, live, x11, x14, x15, t0, x17);
			let t36 = splat(4294967295u32);
			x24 = R([vcneq_u32(t35[0], t36[0])]);
			x25 = ie54cba443f92a52b(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t37 = i190495b5100a0eac(l, lid0, live, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x25);
			let t38 = splat(x21);
			x26 = R([vandq_u32(t37[0], t38[0])]);
			x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x28 = 0u32;
			let mut t39 = live;
			let mut t40 = Z1;
			loop {
				let t41 = splat(if x28 <= x21 { u32::MAX } else { 0 });
				t39 = R([vandq_u32(vbicq_u32(t39[0], t40[0]), t41[0])]);
				if !any(&t39) { break; }
				let t42 = splat(16u32);
				let t43: R<1> = R([vmulq_u32(t42[0], x26[0])]);
				let t44: R<1> = R([t43[0]]);
				let t45 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t44, Z1);
				x29 = cat_w(lo(t45), hi(t45));
				let t46 = addrs_w(x29, t39);
				let t47: R<1>;
				let t48 = bits(&t39);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
					let mut t50 = [0u32; 8];
					let mut t51 = t48;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8);
						t50[j] = t52;
					}
					t47 = core::mem::transmute::<[u32; 8], R<1>>(t50);
				} else {
					t47 = i37864869d0862691(l, lid0, t39, x29);
				}
				x30 = t47;
				let t53: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t54: R<1> = R([vandq_u32(t39[0], t53[0])]);
				{
					let t55 = iota(x10.wrapping_add(1u32));
					let t56 = ifa235788f3a6c942(l, lid0, t54, x29, t21, t55);
					x30 = R([vbslq_u32(t54[0], t56[0], x30[0])]);
				}
				let t57: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t58: R<1> = R([vandq_u32(t39[0], t57[0])]);
				if any(&t58) {
					let t59 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x27 = R([vbslq_u32(t58[0], t59[0], x27[0])]);
					let t60: R<1>;
					let t61 = bits(&t58);
					if t61.count_ones() <= 2 {
						let t62 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
						let mut t63 = [0u32; 8];
						let mut t64 = t61;
						while t64 != 0 {
							let j = t64.trailing_zeros() as usize;
							t64 &= t64 - 1;
							let t65 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x16, t62[j]);
							t63[j] = t65;
						}
						t60 = core::mem::transmute::<[u32; 8], R<1>>(t63);
					} else {
						t60 = ibd061457d81b382a(l, lid0, t58, x16, x26);
					}
					x31 = t60;
					x32 = 0u32;
					let mut t66 = t58;
					loop {
						let t67: R<1>;
						let t68 = bits(&t66);
						if t68.count_ones() <= 2 {
							let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
							let mut t70 = [0u32; 8];
							let mut t71 = t68;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x11, t69[j]);
								t70[j] = t72;
							}
							t67 = core::mem::transmute::<[u32; 8], R<1>>(t70);
						} else {
							t67 = ifbdf1c5eaa55e07d(l, lid0, t66, x11, x20);
						}
						let t73 = splat(x32);
						let t74: R<1> = R([vcltq_u32(t73[0], t67[0])]);
						t66 = R([vandq_u32(t66[0], t74[0])]);
						if !any(&t66) { break; }
						let t75 = splat(x32);
						let t76 = i1a185f4cbea31686(l, lid0, t66, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, t75);
						let t77 = splat(8u32.wrapping_mul(x32));
						let t78: R<1> = R([vaddq_u32(x31[0], t77[0])]);
						let t79 = words1(t78);
						stj_u64(t66, t76, |j| (x16 as *mut u8).add(t79[j] as usize * 1));
						let t80: R<1> = R([vandq_u32(t66[0], live[0])]);
						let t81 = x32;
						x32 = x32.wrapping_add(1u32);
					}
					t40 = R([vorrq_u32(t40[0], t58[0])]);
				}
				let t82: R<1> = R([vbicq_u32(vandq_u32(t39[0], live[0]), t40[0])]);
				if any(&t82) {
					let t83 = splat(1u32);
					let t84: R<1> = R([vsubq_u32(x30[0], t83[0])]);
					let t85 = i1948a35ed2e93ab9(l, lid0, t82, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x25, t84, x17, x18);
					let t86: R<1> = R([vandq_u32(t82[0], t85[0])]);
					if any(&t86) {
						t40 = R([vorrq_u32(t40[0], t86[0])]);
					}
					let t87: R<1> = R([vbicq_u32(vandq_u32(t82[0], live[0]), t40[0])]);
					if any(&t87) {
						let t88: R<1> = R([vaddq_u32(x26[0], t83[0])]);
						let t89 = splat(x21);
						let t90: R<1> = R([vandq_u32(t88[0], t89[0])]);
						x26 = R([vbslq_u32(t87[0], t90[0], x26[0])]);
					}
				}
				let t91: R<1> = R([vbicq_u32(vandq_u32(t39[0], live[0]), t40[0])]);
				let t92 = x28;
				x28 = x28.wrapping_add(1u32);
			}
			let t93 = iac87cdc9431d7c79(l, lid0, live, x11, x14, x15, t0, x17, x18, x33.as_mut_ptr() as *const u8, 0u32);
			let t94: R<1> = R([vandq_u32(live[0], t93[0])]);
			if any(&t94) {
				i31b062cb30251107(l, lid0, t94, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, x16, t0, x20, x33.as_mut_ptr() as *const u8, 0u32, x17, x18);
			}
			let t95 = i4abf703d0837b218(l, lid0, live, x11, x20);
			let t96: R<1> = R([vandq_u32(live[0], t95[0])]);
			if any(&t96) {
				let t97 = splat(4u32);
				let t98: R<1> = R([vmulq_u32(t97[0], x26[0])]);
				let t99 = splat(1u32);
				let t100: R<1> = R([vaddq_u32(t98[0], t99[0])]);
				let t101: R<1> = R([vmulq_u32(t97[0], t100[0])]);
				let t102 = splat(384u32);
				let t103: R<1> = R([vaddq_u32(t102[0], t101[0])]);
				let t104 = sx64(x23);
				let t105: R<1>;
				let t106 = bits(&t96);
				if t106.count_ones() <= 2 {
					let t107 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
					let mut t108 = [0u32; 8];
					let mut t109 = t106;
					while t109 != 0 {
						let j = t109.trailing_zeros() as usize;
						t109 &= t109 - 1;
						let t110 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x11, t107[j]);
						t108[j] = t110;
					}
					t105 = core::mem::transmute::<[u32; 8], R<1>>(t108);
				} else {
					t105 = ifbdf1c5eaa55e07d(l, lid0, t96, x11, x20);
				}
				let t111 = i1a185f4cbea31686(l, lid0, t96, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, t105);
				let t112 = t104 * t111;
				ib84087362c1ad2cb(l, lid0, t96, x16, t103, t112);
				x34 = R([vbslq_u32(t96[0], x27[0], x34[0])]);
			}
			let t113: R<1> = R([vbicq_u32(live[0], t95[0])]);
			if any(&t113) {
				let t114: R<1> = R([vbicq_u32(t113[0], x24[0])]);
				let mut t115: R<1> = x24;
				if any(&t114) {
					let t116: R<1>;
					let t117 = bits(&t114);
					if t117.count_ones() <= 2 {
						let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
						let mut t119 = [0u32; 8];
						let mut t120 = t117;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121 = ibd14fec1350702d3(l, lid0, splat(u32::MAX), x11, t118[j]);
							t119[j] = if t121 { u32::MAX } else { 0 };
						}
						t116 = core::mem::transmute::<[u32; 8], R<1>>(t119);
					} else {
						t116 = id37f2151bf82602a(l, lid0, t114, x11, x20);
					}
					t115 = R([vbslq_u32(t114[0], t116[0], t115[0])]);
				}
				let t122: R<1> = R([vandq_u32(t113[0], t115[0])]);
				{
					let t123 = splat(4u32);
					let t124: R<1> = R([vmulq_u32(t123[0], x26[0])]);
					let t125 = splat(1u32);
					let t126: R<1> = R([vaddq_u32(t124[0], t125[0])]);
					let t127: R<1> = R([vmulq_u32(t123[0], t126[0])]);
					let t128: R<1> = R([t127[0]]);
					let t129 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t128, Z1);
					let t130 = cat_w(lo(t129), hi(t129));
					let t131 = i71bb1b75f391f696(l, lid0, t122, t130, x23);
					x34 = R([vbslq_u32(t122[0], x27[0], x34[0])]);
				}
				let t132: R<1> = R([vbicq_u32(t113[0], t115[0])]);
				if any(&t132) {
					let t133 = splat(2147483647u32);
					x35 = R([vandq_u32(x25[0], t133[0])]);
					let t134 = splat(x18.wrapping_mul(8u32));
					let t135: R<1> = R([vaddq_u32(t134[0], x35[0])]);
					let t136: R<1>;
					let t137 = bits(&t132);
					if t137.count_ones() <= 2 {
						let t138 = core::mem::transmute::<R<1>, [u32; 8]>(t135);
						let mut t139 = [0u32; 8];
						let mut t140 = t137;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t138[j]);
							t139[j] = if t141 { u32::MAX } else { 0 };
						}
						t136 = core::mem::transmute::<[u32; 8], R<1>>(t139);
					} else {
						let t142 = splat64(x14 as usize as u64);
						t136 = i34384edc517d1117(l, lid0, t132, t142, t135);
					}
					x36 = t136;
					let t143: R<1> = R([vandq_u32(t132[0], x36[0])]);
					if any(&t143) {
						let t144 = splat(4u32);
						let t145: R<1> = R([vmulq_u32(t144[0], x26[0])]);
						let t146: R<1> = R([vaddq_u32(t145[0], t32[0])]);
						let t147: R<1> = R([vmulq_u32(t144[0], t146[0])]);
						let t148 = ib76d89f6ac97fa1f(l, lid0, t143, arg0, x11, x14, t30.as_ptr(), x15, x10);
						let t149: R<1> = R([t148[0]]);
						let t150: R<1> = R([vsubq_u32(t36[0], t149[0])]);
						let t151: R<1> = R([t147[0]]);
						let t152 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t151, Z1);
						let t153 = cat_w(lo(t152), hi(t152));
						let t154 = i44b6f6fa60418a4c(l, lid0, t143, t153, t150);
					}
					let t155: R<1> = R([vmvnq_u32(x27[0])]);
					let t156: R<1> = R([vandq_u32(t132[0], t155[0])]);
					{
						let t157 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x34 = R([vbslq_u32(t156[0], t157[0], x34[0])]);
					}
					let t158: R<1> = R([vbicq_u32(t132[0], t155[0])]);
					if any(&t158) {
						let t159 = splat(if (t30.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
						let t160: R<1> = R([vandq_u32(x36[0], t159[0])]);
						let t161: R<1> = R([vandq_u32(t158[0], t160[0])]);
						if any(&t161) {
							x38 = i64b10ac302130d84(l, lid0, t161, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x37.as_mut_ptr() as *const u8, 0u32);
							let t162 = splat64(arg0 as usize as u64);
							let t163 = splat64(x14 as usize as u64);
							x39 = i9c1b9a6d21541162(l, lid0, t161, t162, t163, t30.as_ptr(), x35, x37.as_mut_ptr() as *const u8, 0u32, x38);
							let t164 = splat(0i32 as u32);
							let t165: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t164[0]))]);
							let t166: R<1> = R([vandq_u32(t161[0], t165[0])]);
							{
								let t167: R<1> = R([vceqq_u32(x39[0], t21[0])]);
								x34 = R([vbslq_u32(t166[0], t167[0], x34[0])]);
							}
							let t168: R<1> = R([vbicq_u32(t161[0], t165[0])]);
							if any(&t168) {
								let t169: R<1> = R([vceqq_u32(x39[0], t21[0])]);
								let t170: R<1> = R([vandq_u32(t168[0], t169[0])]);
								if any(&t170) {
									let t171: R<1> = R([vceqq_u32(x19[0], t36[0])]);
									let t172: R<1> = R([vbicq_u32(t170[0], t171[0])]);
									let mut t173: R<1> = t171;
									if any(&t172) {
										let t174 = ic0e10576fc7afa4b(l, lid0, t172, arg0, x14, x16, x26, x38, x19);
										let t175: R<1> = R([vceqq_u32(t174[0], t36[0])]);
										t173 = R([vbslq_u32(t172[0], t175[0], t173[0])]);
									}
									x34 = R([vbslq_u32(t170[0], t173[0], x34[0])]);
								}
								let t176: R<1> = R([vbicq_u32(t168[0], t169[0])]);
								if any(&t176) {
									let t177 = splat(2147483648u32);
									let t178: R<1> = R([vandq_u32(x39[0], t177[0])]);
									let t179: R<1> = R([vceqq_u32(t178[0], t21[0])]);
									let t180: R<1> = R([vandq_u32(t176[0], t179[0])]);
									let mut t181: R<1> = t179;
									if any(&t180) {
										let t182: R<2>;
										let t183 = bits(&t180);
										if t183.count_ones() <= 2 {
											let t184 = core::mem::transmute::<R<1>, [u32; 8]>(x35);
											let mut t185 = [0u32; 16];
											let mut t186 = t183;
											while t186 != 0 {
												let j = t186.trailing_zeros() as usize;
												t186 &= t186 - 1;
												let t187 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), arg0, t30.as_ptr(), t184[j]);
												let t188: u64 = t187 as usize as u64;
												t185[j] = t188 as u32;
												t185[8 + j] = (t188 >> 32) as u32;
											}
											t182 = core::mem::transmute::<[u32; 16], R<2>>(t185);
										} else {
											let t189 = splat64(arg0 as usize as u64);
											t182 = id0e6af1afcc94e57(l, lid0, t180, t189, t30.as_ptr(), x35);
										}
										let t190 = splat(268435455u32);
										let t191: R<1> = R([vandq_u32(x39[0], t190[0])]);
										let t192 = splat(1u32);
										let t193: R<1> = R([vsubq_u32(t191[0], t192[0])]);
										let t194: R<1>;
										let t195 = bits(&t180);
										if t195.count_ones() <= 2 {
											let t196 = core::mem::transmute::<R<2>, [u32; 16]>(t182);
											let t197 = core::mem::transmute::<R<1>, [u32; 8]>(t193);
											let mut t198 = [0u32; 8];
											let mut t199 = t195;
											while t199 != 0 {
												let j = t199.trailing_zeros() as usize;
												t199 &= t199 - 1;
												let t200 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t196[8 + j] as u64) << 32 | t196[j] as u64) as usize as *const u8, t197[j]);
												t198[j] = t200 as u32;
											}
											t194 = core::mem::transmute::<[u32; 8], R<1>>(t198);
										} else {
											t194 = i1c16358baa90b734(l, lid0, t180, t182, t193);
										}
										let t201: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t194[0]), vreinterpretq_s32_u32(t164[0]))]);
										t181 = R([vbslq_u32(t180[0], t201[0], t181[0])]);
									}
									x34 = R([vbslq_u32(t176[0], t181[0], x34[0])]);
								}
							}
						}
						let t202: R<1> = R([vbicq_u32(t158[0], t160[0])]);
						if any(&t202) {
							let t203: R<1> = R([vceqq_u32(x19[0], t36[0])]);
							let t204: R<1> = R([vbicq_u32(t202[0], t203[0])]);
							let mut t205: R<1> = t203;
							if any(&t204) {
								let t206: R<1>;
								let t207 = bits(&t204);
								if t207.count_ones() <= 2 {
									let t208 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
									let mut t209 = [0u32; 8];
									let mut t210 = t207;
									while t210 != 0 {
										let j = t210.trailing_zeros() as usize;
										t210 &= t210 - 1;
										let t211 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t208[j]);
										t209[j] = t211;
									}
									t206 = core::mem::transmute::<[u32; 8], R<1>>(t209);
								} else {
									let t212 = splat64(x11 as usize as u64);
									t206 = i6b371e870e33c626(l, lid0, t204, t212, x20);
								}
								let t213 = ic0e10576fc7afa4b(l, lid0, t204, arg0, x14, x16, x26, t206, x19);
								let t214: R<1> = R([vcneq_u32(t213[0], t36[0])]);
								let t215 = splat(0i32 as u32);
								let t216: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t215[0]))]);
								let t217: R<1> = R([vshrq_n_u32::<31>(t214[0])]);
								let t218: R<1> = R([vshrq_n_u32::<31>(t216[0])]);
								let t219: R<1> = R([vceqq_u32(t217[0], t218[0])]);
								t205 = R([vbslq_u32(t204[0], t219[0], t205[0])]);
							}
							x34 = R([vbslq_u32(t202[0], t205[0], x34[0])]);
						}
					}
				}
			}
			let t220: R<1> = R([vmvnq_u32(x34[0])]);
			let t221: R<1> = R([vandq_u32(live[0], t220[0])]);
			{
				let t222: R<1>;
				let t223 = bits(&t221);
				if t223.count_ones() <= 2 {
					let mut t224 = [0u32; 8];
					let mut t225 = t223;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
						t224[j] = t226;
					}
					t222 = core::mem::transmute::<[u32; 8], R<1>>(t224);
				} else {
					let t227 = splat64(x15 as usize as u64);
					t222 = i5eb6b67aede8ef98(l, lid0, t221, t227, t0, t12);
				}
				let t228 = splat(1879048191u32);
				let t229 = words1(t222);
				stj_u32(t221, t228, |j| (x15 as *mut u8).add(t229[j] as usize * 1));
			}
		}
	}
}

/// `k0_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcde96c37288530d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = i96e62f9ad7b0f2c5(l, lid0, live, x0, x1);
	let mut t0: bool = x2 != 4294967295u32;
	if t0 {
		t0 = (x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned() == 9u32;
	}
	let t1: u32;
	if t0 {
		t1 = x2;
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `ch_next_step`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcf376b0e11d9b4f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: bool, x4: R<2>, x5: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9 = [[0u8; 208]; 8];
	let [mut x6, mut x10] = [Z1; 2];
	let [mut x7, mut x8, mut x11, mut x12] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = splat(4294967295u32);
	x6 = t0;
	let t1 = splat64(0i64 as u64);
	x7 = t1;
	x8 = t1;
	let t2 = i6b67aabcebb81da9(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x10 = idbb6018b887d2e5d(l, lid0, live, x9.as_mut_ptr() as *const u8, 0u32);
	let mut t4 = live;
	loop {
		let t5: R<1> = R([vcneq_u32(x10[0], t0[0])]);
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let mut t6 = Z1;
		let t7 = splat64(a1 as usize as u64);
		let t8 = splat(a0);
		let t9 = splat(2u32);
		x11 = ie66e47c31f67939d(l, lid0, t4, t7, t8, x10, t9);
		let t10 = splat(3u32);
		x12 = ie66e47c31f67939d(l, lid0, t4, t7, t8, x10, t10);
		let mut t11 = splat(if !x3 { u32::MAX } else { 0 });
		if (!(x3)) {
			let t12: R<1>;
			let t13 = bits(&t4);
			if t13.count_ones() <= 2 {
				let t14 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let t15 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
				let mut t18 = [0u32; 8];
				let mut t19 = t13;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = id7d7f69100d8cba3(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as i64, ((t15[8 + j] as u64) << 32 | t15[j] as u64) as i64, ((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64, ((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64);
					t18[j] = if t20 { u32::MAX } else { 0 };
				}
				t12 = core::mem::transmute::<[u32; 8], R<1>>(t18);
			} else {
				t12 = i5a57ff17ddeab67d(l, lid0, t4, x4, x5, x11, x12);
			}
			t11 = R([vmvnq_u32(t12[0])]);
		}
		let t21: R<1> = R([vandq_u32(t4[0], t11[0])]);
		if any(&t21) {
			t6 = R([vorrq_u32(t6[0], t21[0])]);
		}
		let t22: R<1> = R([vbicq_u32(vandq_u32(t4[0], live[0]), t6[0])]);
		if any(&t22) {
			let t23: R<1> = R([vceqq_u32(x6[0], t0[0])]);
			let t24: R<1> = R([vbicq_u32(t22[0], t23[0])]);
			let mut t25: R<1> = t23;
			if any(&t24) {
				let t26: R<1>;
				let t27 = bits(&t24);
				if t27.count_ones() <= 2 {
					let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
					let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
					let t31 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
					let mut t32 = [0u32; 8];
					let mut t33 = t27;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = id7d7f69100d8cba3(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as i64, ((t29[8 + j] as u64) << 32 | t29[j] as u64) as i64, ((t30[8 + j] as u64) << 32 | t30[j] as u64) as i64, ((t31[8 + j] as u64) << 32 | t31[j] as u64) as i64);
						t32[j] = if t34 { u32::MAX } else { 0 };
					}
					t26 = core::mem::transmute::<[u32; 8], R<1>>(t32);
				} else {
					t26 = i5a57ff17ddeab67d(l, lid0, t24, x11, x12, x7, x8);
				}
				t25 = R([vbslq_u32(t24[0], t26[0], t25[0])]);
			}
			let t35: R<1> = R([vandq_u32(t22[0], t25[0])]);
			{
				x6 = R([vbslq_u32(t35[0], x10[0], x6[0])]);
				x7 = R(core::array::from_fn(|r| vbslq_u32(t35[0], x11[r], x7[r])));
				x8 = R(core::array::from_fn(|r| vbslq_u32(t35[0], x12[r], x8[r])));
			}
		}
		let t36: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t37 = idbb6018b887d2e5d(l, lid0, t36, x9.as_mut_ptr() as *const u8, 0u32);
		x10 = R([vbslq_u32(t36[0], t37[0], x10[0])]);
	}
	res = x6;
	return res;
}

/// `ord_place_pass`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcff0feaf7c64376(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ied48224a11c59d7f(l, lid0, live, x1, x2, x4, x5);
	x9 = icbb71b0266e4bfc8(l, lid0, live, x1, x2, x4, x5);
	let t0: R<1>;
	if (4u32) == 4u32 && ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(8 * r))));
	} else {
		let mut t2 = Z1;
		if ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32).wrapping_add(x8)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x3 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	let t7 = ifd9441cdfaf2e2de(l, lid0, live, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10 = splat(x9);
	let t11: R<1> = R([vaddq_u32(t10[0], t9[0])]);
	let t12 = words1(t11);
	stj_u32(live, t0, |j| (x3 as *mut u8).add(t12[j] as usize * 1));
}

/// `ix_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd59169baeccdfb9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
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
			let t14 = i4946f0cb5c58bb96(l, lid0, t12, x0b, x0i, x6, t0);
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

/// `ukl_atomic_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd5f964c25f260ff(l: &Launch, lid0: u32, k: R<1>, arg5_x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(8 * r), live[r]); }
	let mut t1 = [0u32; 8];
	for j in 0..8 { if t0[j] != 0 { t1[j] = AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(x1, Relaxed); } }
	res = R([vld1q_u32(t1.as_ptr().add(0))]);
	return res;
}

/// `ord_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd9441cdfaf2e2de(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = x4.wrapping_mul(16u32);
	let t0 = iota(x5);
	let t1 = splat(x6);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(8 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<1> = R([vld1q_u32(t2x.as_ptr().add(0))]);
	let t4 = splat(x6);
	x7 = R([vmulq_u32(t3[0], t4[0])]);
	let t5 = splat(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t6y.as_mut_ptr().add(8 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	let t7: R<1> = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t8 = splat(x4);
	x8 = R([vmulq_u32(t7[0], t8[0])]);
	let t9: R<1>;
	if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t10 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
		t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(8 * r))));
	} else {
		let mut t11 = Z1;
		if ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
			let t13 = (4u32 as usize) * 1;
			t11 = ldj_u32(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x2)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t15 = ix_on(live, t14);
			t11 = ld_u32(x1 as *const u8, t15, 1);
		}
		t9 = t11;
	}
	x9 = t9;
	let t16: R<1> = R([vsubq_u32(t0[0], x8[0])]);
	x10 = R([vaddq_u32(x7[0], t16[0])]);
	let t17 = splat(x3);
	let t18: R<1> = R([vsubq_u32(t17[0], x7[0])]);
	let t19 = splat(x6);
	let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
	let mut t21 = Z1;
	let t22: R<1> = R([vandq_u32(live[0], t20[0])]);
	let t23: R<1> = R([vbicq_u32(live[0], t20[0])]);
	{
		let t24 = splat(x3);
		t21 = R([vbslq_u32(t22[0], t24[0], t21[0])]);
	}
	{
		let t25 = splat(x6);
		let t26: R<1> = R([vaddq_u32(x7[0], t25[0])]);
		t21 = R([vbslq_u32(t23[0], t26[0], t21[0])]);
	}
	x11 = t21;
	x12 = x7;
	let mut t27 = live;
	loop {
		let t28: R<1> = R([vcltq_u32(x12[0], x11[0])]);
		t27 = R([vandq_u32(t27[0], t28[0])]);
		if !any(&t27) { break; }
		let mut t29 = Z1;
		let t30: R<1> = R([vceqq_u32(x12[0], x8[0])]);
		let t31: R<1> = R([vandq_u32(t27[0], t30[0])]);
		if any(&t31) {
			t29 = R([vorrq_u32(t29[0], t31[0])]);
		}
		let t32: R<1> = R([vbicq_u32(vandq_u32(t27[0], live[0]), t29[0])]);
		if any(&t32) {
			x13 = x12;
			let t33: R<1> = R([vsubq_u32(x11[0], x12[0])]);
			let t34 = splat(x4);
			let t35: R<1> = R([vcltq_u32(t33[0], t34[0])]);
			let mut t36 = Z1;
			let t37: R<1> = R([vandq_u32(t32[0], t35[0])]);
			let t38: R<1> = R([vbicq_u32(t32[0], t35[0])]);
			{
				t36 = R([vbslq_u32(t37[0], x11[0], t36[0])]);
			}
			{
				let t39 = splat(x4);
				let t40: R<1> = R([vaddq_u32(x12[0], t39[0])]);
				t36 = R([vbslq_u32(t38[0], t40[0], t36[0])]);
			}
			x14 = t36;
			let mut t41 = t32;
			loop {
				let t42: R<1> = R([vcltq_u32(x13[0], x14[0])]);
				t41 = R([vandq_u32(t41[0], t42[0])]);
				if !any(&t41) { break; }
				let t43: R<1> = R([vaddq_u32(x13[0], x14[0])]);
				x15 = R([vshlq_u32(t43[0], vdupq_n_s32(-1))]);
				let t44 = splat(4u32);
				let t45: R<1> = R([vmulq_u32(t44[0], x15[0])]);
				let t46 = splat(x2);
				let t47: R<1> = R([vaddq_u32(t46[0], t45[0])]);
				let t48 = ix_on(t41, t47);
				let t49 = ld_u32(x1 as *const u8, t48, 1);
				let t50 = i19643f5bde274112(l, lid0, t41, x0, t49, x9);
				let t51: R<1> = R([vandq_u32(t41[0], t50[0])]);
				{
					let t52 = splat(1u32);
					let t53: R<1> = R([vaddq_u32(x15[0], t52[0])]);
					x13 = R([vbslq_u32(t51[0], t53[0], x13[0])]);
				}
				let t54: R<1> = R([vbicq_u32(t41[0], t50[0])]);
				{
					x14 = R([vbslq_u32(t54[0], x15[0], x14[0])]);
				}
			}
			let t55: R<1> = R([vsubq_u32(x13[0], x12[0])]);
			let t56: R<1> = R([vaddq_u32(x10[0], t55[0])]);
			x10 = R([vbslq_u32(t32[0], t56[0], x10[0])]);
		}
		let t57: R<1> = R([vandq_u32(t27[0], live[0])]);
		let t58 = splat(x4);
		let t59: R<1> = R([vaddq_u32(x12[0], t58[0])]);
		x12 = R([vbslq_u32(t57[0], t59[0], x12[0])]);
	}
	res = x10;
	return res;
}

