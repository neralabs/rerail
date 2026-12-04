//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_retract_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5a3c6d254cd4565(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iab5889ed5bddec01(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iab5889ed5bddec01(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `fr_stride`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5adf496533b22be(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	res = lda_u32(t0, live);
	return res;
}

/// `wv_step`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5c1a8d9aa4812fb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i8b008846a4031683(l, lid0, live, x0, x1);
	let t0 = splat(24u32);
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	x4 = lda_u32(t3, live);
	let t4 = splat(48u32);
	x5 = R([vaddq_u32(x3[0], t4[0])]);
	x6 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = bits(&t5);
		if t6.count_ones() <= 2 {
			let mut t7 = t6;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut x0_j: *const u8 = ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8;
				let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t9[j];
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t10[j];
				let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut x5_j: u32 = t11[j];
				let mut x6_j: u32 = x6;
				loop {
					let mut t12: bool = x6_j < x2_j;
					if t12 {
						t12 = x6_j < x4_j;
					}
					if !t12 { break; }
					x5_j = x5_j.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0_j.wrapping_add((x5_j.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
					let t13 = x6_j;
					x6_j = x6_j.wrapping_add(1u32);
				}
				let mut t14 = words1(x5);
				t14[j] = x5_j as u32;
				x5 = regs1(t14);
			}
			break;
		}
		let t15 = splat(x6);
		let t16: R<1> = R([vcltq_u32(t15[0], x2[0])]);
		let t17 = splat(x6);
		let t18: R<1> = R([vcltq_u32(t17[0], x4[0])]);
		let t19: R<1> = R([vandq_u32(t16[0], t18[0])]);
		t5 = R([vandq_u32(t5[0], t19[0])]);
		if !any(&t5) { break; }
		let t20 = splat(8u32);
		let t21: R<1> = R([vaddq_u32(x5[0], t20[0])]);
		let t22: R<1> = R([t21[0]]);
		let t23 = x0 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, t5);
		let t25 = splat(4u32);
		let t26: R<1> = R([vmulq_u32(t25[0], t24[0])]);
		let t27: R<1> = R([vaddq_u32(t20[0], t26[0])]);
		let t28: R<1> = R([vmulq_u32(t25[0], t27[0])]);
		let t29: R<1> = R([vaddq_u32(x5[0], t28[0])]);
		x5 = R([vbslq_u32(t5[0], t29[0], x5[0])]);
		let t30: R<1> = R([vandq_u32(t5[0], live[0])]);
		let t31 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `po_cols`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5c4db86578ea5b5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>, x4: &mut R<1>) -> R<1> {
	let mut x9: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x12] = [Z1; 6];
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x5 = t0;
	x6 = t0;
	x7 = t0;
	x8 = ibfa241751286abf6(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(1u32);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t1[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(x9);
		let t4: R<1> = R([vcltq_u32(t3[0], x8[0])]);
		let t5 = splat(if x9 < 16u32 { u32::MAX } else { 0 });
		let t6: R<1> = R([vandq_u32(t4[0], t5[0])]);
		t2 = R([vandq_u32(t2[0], t6[0])]);
		if !any(&t2) { break; }
		x11 = ica8b1a407e15d27a(l, lid0, t2, x0, x1b, x1i, x2, x9, &mut x10);
		let t7 = splat(4u32);
		let t8: R<1> = R([vceqq_u32(x11[0], t7[0])]);
		let t9 = splat(5u32);
		let t10: R<1> = R([vceqq_u32(x11[0], t9[0])]);
		let t11: R<1> = R([vorrq_u32(t8[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(t2[0], t11[0])]);
		{
			let t13 = splat(1u32.wrapping_shl(x9 as u32));
			let t14: R<1> = R([vorrq_u32(x5[0], t13[0])]);
			x5 = R([vbslq_u32(t12[0], t14[0], x5[0])]);
		}
		let t15: R<1> = R([vbicq_u32(t2[0], t11[0])]);
		if any(&t15) {
			let t16: R<1> = R([vceqq_u32(x11[0], t1[0])]);
			let t17: R<1> = R([vandq_u32(t15[0], t16[0])]);
			let mut t18: R<1> = t16;
			if any(&t17) {
				let t19 = i071039b511fbb8d7(l, lid0, t17, x0, x1b, x1i, x10, x3);
				t18 = R([vbslq_u32(t17[0], t19[0], t18[0])]);
			}
			let t20: R<1> = R([vandq_u32(t15[0], t18[0])]);
			{
				let t21 = splat(1u32.wrapping_shl(x9 as u32));
				let t22: R<1> = R([vorrq_u32(x5[0], t21[0])]);
				x5 = R([vbslq_u32(t20[0], t22[0], x5[0])]);
			}
			let t23: R<1> = R([vbicq_u32(t15[0], t18[0])]);
			{
				let t24: R<1> = R([vceqq_u32(x11[0], t1[0])]);
				let t25: R<1> = R([vandq_u32(t23[0], t24[0])]);
				{
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t25[0], t0[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
				}
				let t26: R<1> = R([vbicq_u32(t23[0], t24[0])]);
				{
					let t27 = splat(6u32);
					let t28: R<1> = R([vceqq_u32(x11[0], t27[0])]);
					let t29: R<1> = R([vandq_u32(t26[0], t28[0])]);
					{
						let t30 = splat(1u32.wrapping_shl(x9 as u32));
						let t31: R<1> = R([vorrq_u32(x6[0], t30[0])]);
						x6 = R([vbslq_u32(t29[0], t31[0], x6[0])]);
					}
					let t32: R<1> = R([vbicq_u32(t26[0], t28[0])]);
					{
						let t33: R<1> = R([vceqq_u32(x11[0], t0[0])]);
						let t34 = splat(x9.wrapping_add(1u32));
						let t35: R<1> = R([vcltq_u32(t34[0], x8[0])]);
						let t36: R<1> = R([vandq_u32(t33[0], t35[0])]);
						let t37: R<1> = R([vandq_u32(t32[0], t36[0])]);
						{
							x7 = R([vbslq_u32(t37[0], t1[0], x7[0])]);
						}
					}
				}
			}
		}
		let t38: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t39 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t40 = ia6d6a997a6cc13bb(l, lid0, live, x0, x1b, x1i, x2);
	let t41 = iota(x1i);
	let t42 = ix_on(live, t41);
	let t43 = ld_u64(x1b as *const u8, t42, 64);
	let t44 = i3101405974d17494(l, lid0, live, t43, 27u32);
	let t45 = eq64(t40, t44);
	let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
	if any(&t46) {
		let t47: R<1> = R([vceqq_u32(x7[0], t0[0])]);
		let t48: R<1> = R([vandq_u32(t46[0], t47[0])]);
		let mut t49: R<1> = t47;
		if any(&t48) {
			let t50 = ix_on(t48, t41);
			let t51 = ld_u64(x1b as *const u8, t50, 64);
			let t52 = ic4745c4765cd7223(l, lid0, t48, x0, x1b, x1i, x2);
			let t53 = i536ff8918a7fb07d(l, lid0, t48, t51, t52, x8, x5, x6, &mut x12);
			let t54 = splat(4294967295u32);
			let t55: R<1> = R([vcneq_u32(t53[0], t54[0])]);
			t49 = R([vbslq_u32(t48[0], t55[0], t49[0])]);
		}
		let mut t56 = Z1;
		let t57: R<1> = R([vandq_u32(t46[0], t49[0])]);
		let t58: R<1> = R([vbicq_u32(t46[0], t49[0])]);
		{
			t56 = R([vbslq_u32(t57[0], t1[0], t56[0])]);
		}
		{
			t56 = R([vbslq_u32(t58[0], t0[0], t56[0])]);
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t46[0], t56[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
	}
	res = x5;
	return res;
}

/// `i128_lt`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if634d5080aaf3d46(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 16);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 88);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 16);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 88);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 16);
	let t16 = lt64(t13, t15);
	let t17: R<1> = R([vandq_u32(t11[0], t16[0])]);
	res = R([vorrq_u32(t6[0], t17[0])]);
	return res;
}

/// `ch_first2`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if643d69d80e6d29a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>, x3: R<2>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((x1) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = i0bb36eb2c6e11139(l, lid0, live, x0, x1, 0u32, x2, 1u32, x3);
	res = iefd3aa7c79041492(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	return res;
}

/// `wv_run_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if66b0e80e72c1c57(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i2d2e0f5a1e97a046(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(268435455u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	res = ida10d64194e4ab8c(l, lid0, live, t0, t2, x4);
	return res;
}

/// `ch_head`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6753cef51633a2d(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (18446744073709551615u64)) {
		t0 = 4294967295u32;
	} else {
		t0 = x0 as u32;
	}
	res = t0;
	return res;
}

/// `pl_fold`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if69c0983f0b2b702(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x30: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x15, mut x21, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29, mut x36] = [Z1; 16];
	let [mut x13, mut x14, mut x17, mut x18, mut x19, mut x20, mut x31, mut x32, mut x33, mut x34, mut x35, mut x38, mut x39] = [Z2; 13];
	let mut live = k;
	if !any(&live) { return; }
	x5 = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(1704u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(1704u32))]);
	let t0: R<1>;
	if (4u32) == 4u32 && ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned()) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(8 * r))));
	} else {
		let mut t2 = Z1;
		if ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned()) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	x6 = t0;
	let t7 = splat(416u32);
	let t8: R<1> = R([vaddq_u32(x5[0], t7[0])]);
	let t9 = Z1;
	let t10 = words1(t8);
	stj_u32(live, t9, |j| (x3 as *mut u8).add(t10[j] as usize * 1));
	let t11 = splat(16u32);
	let t12: R<1> = R([vaddq_u32(x6[0], t11[0])]);
	let t13 = ix_on(live, t12);
	x7 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(20u32);
	let t15: R<1> = R([vaddq_u32(x6[0], t14[0])]);
	let t16 = ix_on(live, t15);
	x8 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(36u32);
	let t18: R<1> = R([vaddq_u32(x6[0], t17[0])]);
	let t19 = ix_on(live, t18);
	x9 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(24u32);
	let t21: R<1> = R([vaddq_u32(x6[0], t20[0])]);
	let t22 = ix_on(live, t21);
	x10 = ld_u32(x1 as *const u8, t22, 1);
	let t23: R<1> = R([vceqq_u32(x8[0], t9[0])]);
	let t24: R<1> = R([vmulq_u32(t11[0], x9[0])]);
	let t25 = splat(2528u32);
	let t26: R<1> = R([vaddq_u32(t25[0], t24[0])]);
	let t27 = splat(12u32);
	let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
	let t29 = ix_on(live, t28);
	let t30 = ld_u32(x1 as *const u8, t29, 1);
	let t31: R<1> = R([vcneq_u32(t30[0], t9[0])]);
	let t32: R<1> = R([vorrq_u32(t23[0], t31[0])]);
	let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
	{
		live = R([vbicq_u32(live[0], t33[0])]);
	}
	if any(&live) {
		let t34 = iota(x4);
		let t35 = ibad02196e56388ff(l, lid0, live, x0, x1, x2, x3, t34, x6);
		let t36 = i7891e1f8175390e0(l, lid0, live, x3, x5, 0u32);
		x12 = ne64(t36, splat64(0u64));
		x13 = i7891e1f8175390e0(l, lid0, live, x3, x5, 1u32);
		x14 = splat64(0u64);
		let t37 = splat(48u32);
		x15 = R([vaddq_u32(x6[0], t37[0])]);
		x16 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = splat(x16);
			let t40: R<1> = R([vcltq_u32(t39[0], x10[0])]);
			let t41 = splat(if x16 < 64u32 { u32::MAX } else { 0 });
			let t42: R<1> = R([vandq_u32(t40[0], t41[0])]);
			t38 = R([vandq_u32(t38[0], t42[0])]);
			if !any(&t38) { break; }
			let t43: R<2>;
			let t44 = bits(&t38);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t46 = [0u32; 16];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t45[j], x16);
					let t49: u64 = t48;
					t46[j] = t49 as u32;
					t46[8 + j] = (t49 >> 32) as u32;
				}
				t43 = core::mem::transmute::<[u32; 16], R<2>>(t46);
			} else {
				t43 = i7891e1f8175390e0(l, lid0, t38, x3, x5, x16);
			}
			x17 = t43;
			let t50 = splat(680u32);
			let t51: R<1> = R([vaddq_u32(x5[0], t50[0])]);
			let t52 = splat(4u32.wrapping_mul(x16));
			let t53: R<1> = R([vaddq_u32(t51[0], t52[0])]);
			let t54 = ix_on(t38, t53);
			let t55 = ld_u32(x3 as *const u8, t54, 1);
			x18 = cat_w(lo(t55), Z1);
			let t56 = lt64(splat64(0u64), x17);
			let t57: R<1> = R([vandq_u32(t38[0], t56[0])]);
			if any(&t57) {
				let t58 = x17 + x18;
				let t59: R<2>;
				let t60 = bits(&t57);
				if t60.count_ones() <= 2 {
					let t61 = core::mem::transmute::<R<2>, [u32; 16]>(x14);
					let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t58);
					let mut t63 = [0u32; 16];
					let mut t64 = t60;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t61[8 + j] as u64) << 32 | t61[j] as u64, (t62[8 + j] as u64) << 32 | t62[j] as u64);
						let t66: u64 = t65;
						t63[j] = t66 as u32;
						t63[8 + j] = (t66 >> 32) as u32;
					}
					t59 = core::mem::transmute::<[u32; 16], R<2>>(t63);
				} else {
					t59 = ifb0ed58d024ed8fa(l, lid0, t57, x14, t58);
				}
				x14 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t59[r], x14[r])));
				let t67: R<1> = R([vaddq_u32(x15[0], t11[0])]);
				let t68 = ix_on(t57, t67);
				let t69 = ld_u32(x1 as *const u8, t68, 1);
				x19 = sx64(t69);
				let t70: R<1> = R([vaddq_u32(x15[0], t14[0])]);
				let t71 = ix_on(t57, t70);
				let t72 = ld_u32(x1 as *const u8, t71, 1);
				x20 = sx64(t72);
				let t73 = splat(4294967295u32);
				x21 = t73;
				x22 = 0u32;
				let mut t74 = t57;
				loop {
					let t75 = iota(0u32);
					let t76 = ix_on(t74, t75);
					let t77 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t76, 64);
					let t78 = splat(x22);
					let t79: R<1> = R([vcltq_u32(t78[0], t77[0])]);
					let t80: R<1> = R([vceqq_u32(x21[0], t73[0])]);
					let t81: R<1> = R([vandq_u32(t79[0], t80[0])]);
					t74 = R([vandq_u32(t74[0], t81[0])]);
					if !any(&t74) { break; }
					let t82 = ix_on(t74, t75);
					let t83 = ld_u64((t35.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t82, 64);
					let t84 = ix_on(t74, t75);
					let t85 = ld_u64((t35.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t84, 64);
					let t86 = splat(x22);
					x23 = i26b403a8f3a1de7b(l, lid0, t74, x0, t83, t85, t86);
					let t87 = i28f2cc2fe7408237(l, lid0, t74, x0, x23);
					let t88 = eq64(t87, x19);
					let t89: R<1> = R([vandq_u32(t74[0], t88[0])]);
					let mut t90: R<1> = t88;
					if any(&t89) {
						let t91 = ia88efc4e3f2d8073(l, lid0, t89, x0, x23);
						let t92 = eq64(t91, x20);
						t90 = R([vbslq_u32(t89[0], t92[0], t90[0])]);
					}
					let t93: R<1> = R([vandq_u32(t74[0], t90[0])]);
					{
						let t94 = splat(x22);
						x21 = R([vbslq_u32(t93[0], t94[0], x21[0])]);
					}
					let t95: R<1> = R([vandq_u32(t74[0], live[0])]);
					let t96 = x22;
					x22 = x22.wrapping_add(1u32);
				}
				let t97: R<1> = R([vcneq_u32(x21[0], t73[0])]);
				let t98: R<1> = R([vandq_u32(t57[0], t97[0])]);
				if any(&t98) {
					let t99: R<2>;
					let t100 = bits(&t98);
					if t100.count_ones() <= 2 {
						let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t102 = [0u32; 16];
						let mut t103 = t100;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t101[j], x16.wrapping_add(1u32));
							let t105: u64 = t104;
							t102[j] = t105 as u32;
							t102[8 + j] = (t105 >> 32) as u32;
						}
						t99 = core::mem::transmute::<[u32; 16], R<2>>(t102);
					} else {
						t99 = i7891e1f8175390e0(l, lid0, t98, x3, x5, x16.wrapping_add(1u32));
					}
					let t106: R<2>;
					let t107 = bits(&t98);
					if t107.count_ones() <= 2 {
						let t108 = core::mem::transmute::<R<2>, [u32; 16]>(t99);
						let mut t109 = [0u32; 16];
						let mut t110 = t107;
						while t110 != 0 {
							let j = t110.trailing_zeros() as usize;
							t110 &= t110 - 1;
							let t111 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t108[8 + j] as u64) << 32 | t108[j] as u64, 65536u64);
							let t112: u64 = t111;
							t109[j] = t112 as u32;
							t109[8 + j] = (t112 >> 32) as u32;
						}
						t106 = core::mem::transmute::<[u32; 16], R<2>>(t109);
					} else {
						let t113 = splat64(65536u64);
						t106 = i10d091c8a05d7d02(l, lid0, t98, t99, t113);
					}
					let (mut t114xl, mut t114xh, mut t114yl, mut t114yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
					vst1q_u32(t114xl.as_mut_ptr().add(0), t106[0]); vst1q_u32(t114xh.as_mut_ptr().add(0), t106[1]); vst1q_u32(t114yl.as_mut_ptr().add(0), x17[0]); vst1q_u32(t114yh.as_mut_ptr().add(0), x17[1]);
					for j in 0..8 { let q = (((t114xh[j] as u64) << 32 | t114xl[j] as u64) as u64).checked_div(((t114yh[j] as u64) << 32 | t114yl[j] as u64) as u64).unwrap_or(0) as u64; t114xl[j] = q as u32; t114xh[j] = (q >> 32) as u32; }
					let t115: R<1> = R([vld1q_u32(t114xl.as_ptr().add(0))]);
					let t116: R<1> = R([vld1q_u32(t114xh.as_ptr().add(0))]);
					let t117 = cat_w(t115, t116);
					let t118 = splat(936u32);
					let t119: R<1> = R([vaddq_u32(x5[0], t118[0])]);
					let t120 = splat(8u32);
					let t121: R<1> = R([vmulq_u32(t120[0], x21[0])]);
					let t122: R<1> = R([vaddq_u32(t119[0], t121[0])]);
					let t123 = words1(t122);
					stj_u64(t98, t117, |j| (x3 as *mut u8).add(t123[j] as usize * 1));
					let t124 = splat(28u32);
					let t125: R<1> = R([vaddq_u32(x15[0], t124[0])]);
					let t126 = ix_on(t98, t125);
					let t127 = ld_u32(x1 as *const u8, t126, 1);
					let t128 = splat(1448u32);
					let t129: R<1> = R([vaddq_u32(x5[0], t128[0])]);
					let t130 = splat(4u32);
					let t131: R<1> = R([vmulq_u32(t130[0], x21[0])]);
					let t132: R<1> = R([vaddq_u32(t129[0], t131[0])]);
					let t133 = words1(t132);
					stj_u32(t98, t127, |j| (x3 as *mut u8).add(t133[j] as usize * 1));
				}
			}
			let t134 = splat(8u32);
			let t135: R<1> = R([vaddq_u32(x15[0], t134[0])]);
			let t136 = ix_on(t38, t135);
			let t137 = ld_u32(x1 as *const u8, t136, 1);
			let t138 = splat(4u32);
			let t139: R<1> = R([vmulq_u32(t138[0], t137[0])]);
			let t140: R<1> = R([vaddq_u32(t134[0], t139[0])]);
			let t141: R<1> = R([vmulq_u32(t138[0], t140[0])]);
			x15 = R([vaddq_u32(x15[0], t141[0])]);
			let t142: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t143 = x16;
			x16 = x16.wrapping_add(1u32);
		}
		x24 = 0u32;
		let mut t144 = live;
		loop {
			let t145 = splat(1u32);
			let t146: R<1> = R([vaddq_u32(x10[0], t145[0])]);
			let t147 = splat(x24);
			let t148: R<1> = R([vcltq_u32(t147[0], t146[0])]);
			let t149 = splat(if x24 < 64u32 { u32::MAX } else { 0 });
			let t150: R<1> = R([vandq_u32(t148[0], t149[0])]);
			t144 = R([vandq_u32(t144[0], t150[0])]);
			if !any(&t144) { break; }
			let t151 = splat(424u32);
			let t152: R<1> = R([vaddq_u32(x5[0], t151[0])]);
			let t153 = splat(4u32.wrapping_mul(x24));
			let t154: R<1> = R([vaddq_u32(t152[0], t153[0])]);
			let t155 = words1(t154);
			stj_u32(t144, t9, |j| (x3 as *mut u8).add(t155[j] as usize * 1));
			let t156 = splat(680u32);
			let t157: R<1> = R([vaddq_u32(x5[0], t156[0])]);
			let t158 = splat(4u32.wrapping_mul(x24));
			let t159: R<1> = R([vaddq_u32(t157[0], t158[0])]);
			let t160 = words1(t159);
			stj_u32(t144, t9, |j| (x3 as *mut u8).add(t160[j] as usize * 1));
			let t161: R<1> = R([vandq_u32(t144[0], live[0])]);
			let t162 = x24;
			x24 = x24.wrapping_add(1u32);
		}
		let t163: R<1> = R([vandq_u32(live[0], x12[0])]);
		{
			let t164: R<1> = R([x13[0]]);
			let t165 = splat(420u32);
			let t166: R<1> = R([vaddq_u32(x5[0], t165[0])]);
			let t167 = words1(t166);
			stj_u32(t163, t164, |j| (x3 as *mut u8).add(t167[j] as usize * 1));
			let t168 = splat(408u32);
			let t169: R<1> = R([vaddq_u32(x5[0], t168[0])]);
			let t170 = words1(t169);
			stj_u64(t163, x14, |j| (x3 as *mut u8).add(t170[j] as usize * 1));
		}
		let t171: R<1> = R([vaddq_u32(x5[0], t11[0])]);
		let t172 = ix_on(live, t171);
		x25 = ld_u32(x3 as *const u8, t172, 1);
		x26 = t9;
		let t173: R<1> = R([vceqq_u32(x25[0], t9[0])]);
		let t174: R<1> = R([vandq_u32(live[0], t173[0])]);
		if any(&t174) {
			x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			let t175 = splat(4294967295u32);
			let t176: R<1> = R([vcneq_u32(x7[0], t175[0])]);
			let t177: R<1> = R([vandq_u32(t174[0], t176[0])]);
			if any(&t177) {
				let t178 = t35.as_ptr() as *const u8;
				let t179 = i91e58d59fda22b63(l, lid0, t177, x0, t178, 0u32, x7, &mut x28, &mut x29);
				let t180: R<1> = R([vcneq_u32(t179[0], t175[0])]);
				let t181: R<1> = R([vcneq_u32(x29[0], t175[0])]);
				let t182: R<1> = R([vandq_u32(t180[0], t181[0])]);
				let t183: R<1> = R([vcneq_u32(x29[0], x28[0])]);
				let t184: R<1> = R([vandq_u32(t182[0], t183[0])]);
				x27 = R([vbslq_u32(t177[0], t184[0], x27[0])]);
			}
			x30 = 0u32;
			let mut t185 = t174;
			loop {
				let t186 = iota(0u32);
				let t187 = ix_on(t185, t186);
				let t188 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t187, 64);
				let t189 = splat(x30);
				let t190: R<1> = R([vcltq_u32(t189[0], t188[0])]);
				let t191: R<1> = R([vmvnq_u32(x27[0])]);
				let t192: R<1> = R([vandq_u32(t190[0], t191[0])]);
				t185 = R([vandq_u32(t185[0], t192[0])]);
				if !any(&t185) { break; }
				let t193 = splat(x30);
				let t194: R<1> = R([vcneq_u32(t193[0], x7[0])]);
				let t195: R<1> = R([vandq_u32(t185[0], t194[0])]);
				let mut t196: R<1> = t194;
				if any(&t195) {
					let t197 = splat(x30);
					let t198 = i323c31ee5b6f0cc1(l, lid0, t195, x0, t35.as_ptr() as *const u8, 0u32, t197);
					t196 = R([vbslq_u32(t195[0], t198[0], t196[0])]);
				}
				let t199: R<1> = R([vandq_u32(t185[0], t196[0])]);
				let mut t200: R<1> = t196;
				if any(&t199) {
					let t201 = idfad0a824ddd3310(l, lid0, t199, x0, t35.as_ptr() as *const u8, 0u32, x30);
					let t202 = lt64(splat64(0u64), t201);
					t200 = R([vbslq_u32(t199[0], t202[0], t200[0])]);
				}
				x27 = R([vbslq_u32(t185[0], t200[0], x27[0])]);
				let t203: R<1> = R([vandq_u32(t185[0], live[0])]);
				let t204 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			let t205: R<1> = R([vandq_u32(t174[0], x27[0])]);
			{
				let t206 = splat(1u32);
				x26 = R([vbslq_u32(t205[0], t206[0], x26[0])]);
			}
		}
		let t207: R<1> = R([vbicq_u32(live[0], t173[0])]);
		if any(&t207) {
			let t208 = splat(4u32);
			let t209: R<1> = R([vcneq_u32(x25[0], t208[0])]);
			let t210: R<1> = R([vandq_u32(t207[0], t209[0])]);
			if any(&t210) {
				let t211 = splat(408u32);
				let t212: R<1> = R([vaddq_u32(x5[0], t211[0])]);
				let t213 = ix_on(t210, t212);
				x31 = ld_u64(x3 as *const u8, t213, 1);
				let t214: R<1> = R([vaddq_u32(x5[0], t9[0])]);
				let t215 = ix_on(t210, t214);
				x32 = ld_u64(x3 as *const u8, t215, 1);
				let t216 = splat(420u32);
				let t217: R<1> = R([vaddq_u32(x5[0], t216[0])]);
				let t218 = ix_on(t210, t217);
				let t219 = ld_u32(x3 as *const u8, t218, 1);
				x33 = cat_w(lo(t219), Z1);
				let t220 = lt64(splat64(1u64), x33);
				let mut t221 = Z2;
				let t222: R<1> = R([vandq_u32(t210[0], t220[0])]);
				let t223: R<1> = R([vbicq_u32(t210[0], t220[0])]);
				{
					t221 = R(core::array::from_fn(|r| vbslq_u32(t222[0], x33[r], t221[r])));
				}
				{
					let t224 = splat64(1u64);
					t221 = R(core::array::from_fn(|r| vbslq_u32(t223[0], t224[r], t221[r])));
				}
				let t225: R<2>;
				let t226 = bits(&t210);
				if t226.count_ones() <= 2 {
					let t227 = core::mem::transmute::<R<2>, [u32; 16]>(x32);
					let t228 = core::mem::transmute::<R<2>, [u32; 16]>(t221);
					let mut t229 = [0u32; 16];
					let mut t230 = t226;
					while t230 != 0 {
						let j = t230.trailing_zeros() as usize;
						t230 &= t230 - 1;
						let t231 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t227[8 + j] as u64) << 32 | t227[j] as u64, (t228[8 + j] as u64) << 32 | t228[j] as u64);
						let t232: u64 = t231;
						t229[j] = t232 as u32;
						t229[8 + j] = (t232 >> 32) as u32;
					}
					t225 = core::mem::transmute::<[u32; 16], R<2>>(t229);
				} else {
					t225 = i10d091c8a05d7d02(l, lid0, t210, x32, t221);
				}
				x34 = t225;
				let t233 = lt64(splat64(1u64), x31);
				let mut t234 = Z2;
				let t235: R<1> = R([vandq_u32(t210[0], t233[0])]);
				let t236: R<1> = R([vbicq_u32(t210[0], t233[0])]);
				{
					t234 = R(core::array::from_fn(|r| vbslq_u32(t235[0], x31[r], t234[r])));
				}
				{
					let t237 = splat64(1u64);
					t234 = R(core::array::from_fn(|r| vbslq_u32(t236[0], t237[r], t234[r])));
				}
				x35 = t234;
				x36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x37 = 0u32;
				let mut t238 = t210;
				loop {
					let t239 = iota(0u32);
					let t240 = ix_on(t238, t239);
					let t241 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t240, 64);
					let t242 = splat(x37);
					let t243: R<1> = R([vcltq_u32(t242[0], t241[0])]);
					t238 = R([vandq_u32(t238[0], t243[0])]);
					if !any(&t238) { break; }
					let mut t244 = Z1;
					let t245 = splat(x37);
					let t246 = i323c31ee5b6f0cc1(l, lid0, t238, x0, t35.as_ptr() as *const u8, 0u32, t245);
					let t247: R<1> = R([vmvnq_u32(t246[0])]);
					let t248: R<1> = R([vandq_u32(t238[0], t247[0])]);
					if any(&t248) {
						t244 = R([vorrq_u32(t244[0], t248[0])]);
					}
					let t249: R<1> = R([vbicq_u32(vandq_u32(t238[0], live[0]), t244[0])]);
					if any(&t249) {
						let t250 = splat(152u32);
						let t251: R<1> = R([vaddq_u32(x5[0], t250[0])]);
						let t252 = splat(4u32.wrapping_mul(x37));
						let t253: R<1> = R([vaddq_u32(t251[0], t252[0])]);
						let t254 = ix_on(t249, t253);
						let t255 = ld_u32(x3 as *const u8, t254, 1);
						x38 = cat_w(lo(t255), Z1);
						x39 = idfad0a824ddd3310(l, lid0, t249, x0, t35.as_ptr() as *const u8, 0u32, x37);
						let t256 = lt64(splat64(0u64), x38);
						let t257 = lt64(x38, x39);
						let t258: R<1> = R([vandq_u32(t256[0], t257[0])]);
						let t259: R<1> = R([vandq_u32(t249[0], t258[0])]);
						{
							let t260: R<2>;
							let t261 = bits(&t259);
							if t261.count_ones() <= 2 {
								let t262 = core::mem::transmute::<R<2>, [u32; 16]>(x35);
								let t263 = core::mem::transmute::<R<2>, [u32; 16]>(x39);
								let mut t264 = [0u32; 16];
								let mut t265 = t261;
								while t265 != 0 {
									let j = t265.trailing_zeros() as usize;
									t265 &= t265 - 1;
									let t266 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t262[8 + j] as u64) << 32 | t262[j] as u64, (t263[8 + j] as u64) << 32 | t263[j] as u64);
									let t267: u64 = t266;
									t264[j] = t267 as u32;
									t264[8 + j] = (t267 >> 32) as u32;
								}
								t260 = core::mem::transmute::<[u32; 16], R<2>>(t264);
							} else {
								t260 = i10d091c8a05d7d02(l, lid0, t259, x35, x39);
							}
							let (mut t268xl, mut t268xh, mut t268yl, mut t268yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
							vst1q_u32(t268xl.as_mut_ptr().add(0), t260[0]); vst1q_u32(t268xh.as_mut_ptr().add(0), t260[1]); vst1q_u32(t268yl.as_mut_ptr().add(0), x38[0]); vst1q_u32(t268yh.as_mut_ptr().add(0), x38[1]);
							for j in 0..8 { let q = (((t268xh[j] as u64) << 32 | t268xl[j] as u64) as u64).checked_div(((t268yh[j] as u64) << 32 | t268yl[j] as u64) as u64).unwrap_or(0) as u64; t268xl[j] = q as u32; t268xh[j] = (q >> 32) as u32; }
							let t269: R<1> = R([vld1q_u32(t268xl.as_ptr().add(0))]);
							let t270: R<1> = R([vld1q_u32(t268xh.as_ptr().add(0))]);
							let t271 = cat_w(t269, t270);
							x35 = R(core::array::from_fn(|r| vbslq_u32(t259[0], t271[r], x35[r])));
						}
						let t272 = eq64(x31, splat64(0u64));
						let t273 = splat(88u32);
						let t274: R<1> = R([vaddq_u32(x5[0], t273[0])]);
						let t275 = splat(x37);
						let t276: R<1> = R([vaddq_u32(t274[0], t275[0])]);
						let t277 = ix_on(t249, t276);
						let t278 = ld_u8(x3 as *const u8, t277, 1);
						let t279: R<1> = R([vcneq_u32(t278[0], t9[0])]);
						let t280: R<1> = R([vandq_u32(t272[0], t279[0])]);
						let t281 = lt64(splat64(1u64), x38);
						let mut t282 = Z2;
						let t283: R<1> = R([vandq_u32(t249[0], t281[0])]);
						let t284: R<1> = R([vbicq_u32(t249[0], t281[0])]);
						{
							t282 = R(core::array::from_fn(|r| vbslq_u32(t283[0], x38[r], t282[r])));
						}
						{
							let t285 = splat64(1u64);
							t282 = R(core::array::from_fn(|r| vbslq_u32(t284[0], t285[r], t282[r])));
						}
						let t286 = splat64(2u64) * t282;
						let t287 = ge64(x39, t286);
						let t288: R<1> = R([vandq_u32(t280[0], t287[0])]);
						let t289: R<1> = R([vandq_u32(t249[0], t288[0])]);
						{
							let t290 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x36 = R([vbslq_u32(t289[0], t290[0], x36[0])]);
						}
					}
					let t291: R<1> = R([vandq_u32(t238[0], live[0])]);
					let t292 = x37;
					x37 = x37.wrapping_add(1u32);
				}
				let t293: R<1> = R([vandq_u32(t210[0], x12[0])]);
				let mut t294: R<1> = x12;
				if any(&t293) {
					let t295 = lt64(x34, splat64(250u64));
					let t296 = ge64(x31, splat64(250u64));
					let t297: R<1> = R([vandq_u32(t295[0], t296[0])]);
					let t298: R<1> = R([vbicq_u32(t293[0], t297[0])]);
					let mut t299: R<1> = t297;
					if any(&t298) {
						let t300: R<2>;
						let t301 = bits(&t298);
						if t301.count_ones() <= 2 {
							let t302 = core::mem::transmute::<R<2>, [u32; 16]>(x34);
							let mut t303 = [0u32; 16];
							let mut t304 = t301;
							while t304 != 0 {
								let j = t304.trailing_zeros() as usize;
								t304 &= t304 - 1;
								let t305 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), 8u64, (t302[8 + j] as u64) << 32 | t302[j] as u64);
								let t306: u64 = t305;
								t303[j] = t306 as u32;
								t303[8 + j] = (t306 >> 32) as u32;
							}
							t300 = core::mem::transmute::<[u32; 16], R<2>>(t303);
						} else {
							let t307 = splat64(8u64);
							t300 = i10d091c8a05d7d02(l, lid0, t298, t307, x34);
						}
						let t308 = lt64(t300, x31);
						t299 = R([vbslq_u32(t298[0], t308[0], t299[0])]);
					}
					t294 = R([vbslq_u32(t293[0], t299[0], t294[0])]);
				}
				let t309: R<1> = R([vandq_u32(t210[0], t294[0])]);
				{
					let t310 = splat(2u32);
					x26 = R([vbslq_u32(t309[0], t310[0], x26[0])]);
				}
				let t311: R<1> = R([vbicq_u32(t210[0], t294[0])]);
				{
					let t312 = ge64(x35, splat64(250u64));
					let t313: R<1> = R([vorrq_u32(t312[0], x36[0])]);
					let t314: R<1> = R([vandq_u32(t311[0], t313[0])]);
					{
						let t315 = splat(1u32);
						x26 = R([vbslq_u32(t314[0], t315[0], x26[0])]);
					}
				}
			}
		}
		let t316: R<1> = R([vaddq_u32(x5[0], t7[0])]);
		let t317 = words1(t316);
		stj_u32(live, x26, |j| (x3 as *mut u8).add(t317[j] as usize * 1));
	}
}

/// `probe_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6b13a3521e8319a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = i35defc4da4cbaf50(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t10 = ib450a0b110bca58b(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_kernel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6b32ef2b360713a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat(3u32);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		let t6 = splat(7u32);
		let t7: R<1> = R([vceqq_u32(x0[0], t6[0])]);
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(t4[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(t4[0], t7[0])]);
		{
			let t11 = splat(1u32);
			t8 = R([vbslq_u32(t9[0], t11[0], t8[0])]);
		}
		{
			let t12 = splat(8u32);
			let t13: R<1> = R([vceqq_u32(x0[0], t12[0])]);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t10[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t10[0], t13[0])]);
			{
				let t17 = splat(6u32);
				t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
			}
			{
				t14 = R([vbslq_u32(t16[0], x0[0], t14[0])]);
			}
			t8 = R([vbslq_u32(t10[0], t14[0], t8[0])]);
		}
		t2 = R([vbslq_u32(t4[0], t8[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `cache_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6c95a7c3fe7bfbf(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		x3 = x3 | ((x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4) as u64) as u32);
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x5 = ((x0 as u64) ^ (x1 as u64).wrapping_shl(40u64 as u32)).wrapping_mul(11400714819323198485u64);
	x5 = x5 ^ x3.wrapping_mul(14029467366897019727u64);
	x5 = x5 ^ x5.wrapping_shr(29u64 as u32);
	res = x5.wrapping_shr(32u64 as u32) as u32;
	return res;
}

/// `ic_words`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6dd6dcdac8c3b8a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 * cat_w(t0, Z1);
	let t2 = t1 + splat64(63u64);
	let t3 = splat(64u32);
	let (mut t4xl, mut t4xh, mut t4yl, mut t4yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t4xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t4xh.as_mut_ptr().add(0), t2[1]); vst1q_u32(t4yl.as_mut_ptr().add(0), t3[0]); vst1q_u32(t4yh.as_mut_ptr().add(0), Z);
	for j in 0..8 { let q = (((t4xh[j] as u64) << 32 | t4xl[j] as u64) as u64).checked_div(((t4yh[j] as u64) << 32 | t4yl[j] as u64) as u64).unwrap_or(0) as u64; t4xl[j] = q as u32; t4xh[j] = (q >> 32) as u32; }
	let t5: R<1> = R([vld1q_u32(t4xl.as_ptr().add(0))]);
	let t6: R<1> = R([vld1q_u32(t4xh.as_ptr().add(0))]);
	let t7 = cat_w(t5, t6);
	res = t7 + splat64(1u64);
	return res;
}

/// `enc_dict`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if701eb9e5f1a40d5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 8] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a3: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a4: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12] = [Z1; 3];
	let [mut x4, mut x5, mut x2_48, mut x2_56] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = id5b56aa1e377c4f9(l, lid0, live, a0, a1);
	x2_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x2_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x2_8 = splat((t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
	x2_12 = splat((t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
	x2_16 = (t0.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
	x2_20 = (t0.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
	x2_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x2_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x2_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x2_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x2_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x2_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x2_48 = splat64((t0.as_ptr().wrapping_add(48) as *const u64).read_unaligned());
	x2_56 = splat64((t0.as_ptr().wrapping_add(56) as *const u64).read_unaligned());
	let t1 = splat(2u32);
	let t2: R<1> = R([vcltq_u32(x1[0], t1[0])]);
	let t3: R<1> = R([vorrq_u32(vdupq_n_u32(if a2 { u32::MAX } else { 0 }), t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		let mut t5 = [[0u8; 64]; 8];
		let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
		let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
		let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x2_48);
		let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x2_56);
		for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t5[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t6[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t5[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t5[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t5[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t5[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t5[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t5[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t5[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t8[8 + j] as u64) << 32 | t8[j] as u64); (t5[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t9[8 + j] as u64) << 32 | t9[j] as u64); }
		for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
		return res;
	}
	let t10 = splat(1u32);
	let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
	let t12 = cat_w(lo(t11), Z1);
	x3 = i36ce1f07c91d220a(l, lid0, live, t12);
	let t13 = splat64(a0 as u64);
	x4 = if6dd6dcdac8c3b8a(l, lid0, live, t13, x3);
	let t14 = cat_w(lo(x1), Z1);
	let t15 = splat(a3);
	x5 = if6dd6dcdac8c3b8a(l, lid0, live, t14, t15);
	let t16 = x4 + x5;
	let t17 = ge64(t16, splat64(a4));
	let t18: R<1> = R([vandq_u32(t17[0], live[0])]);
	if any(&t18) {
		let mut t19 = [[0u8; 64]; 8];
		let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
		let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
		let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x2_48);
		let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x2_56);
		for j in 0..8 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t19[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t19[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t19[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t19[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t19[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t19[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t22[8 + j] as u64) << 32 | t22[j] as u64); (t19[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t23[8 + j] as u64) << 32 | t23[j] as u64); }
		for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
		return res;
	}
	x2_0 = 5u32;
	x2_4 = a3;
	x2_8 = x3;
	x2_12 = x1;
	x2_48 = x4;
	x2_56 = x5;
	let mut t24 = [[0u8; 64]; 8];
	let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	let t27 = core::mem::transmute::<R<2>, [u32; 16]>(x2_48);
	let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x2_56);
	for j in 0..8 { (t24[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t24[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t24[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t25[j]); (t24[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t26[j]); (t24[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t24[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t24[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t24[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t24[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t24[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t24[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t24[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t24[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t27[8 + j] as u64) << 32 | t27[j] as u64); (t24[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t28[8 + j] as u64) << 32 | t28[j] as u64); }
	for j in 0..8 { { res[j] = (((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `clif_f16_length`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if70886651ce998a8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 29], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i5a8c6a36946a59ce(l, lid0, live, x0, &mut (*x1), 2u32, x2);
	res = R([t0[0]]);
	return res;
}

/// `st_side`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7097213ed0d2a53(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `merge_ranks_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if75c70fdfb518d91(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6: u32 = ((t2.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t7 = i3587e9efd9ca59e9(l, lid0, live, t6, t5);
		let t8 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t9 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t10 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t11: u32 = (t8.as_ptr() as *const u32).read_unaligned().wrapping_add((t9.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t10);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t7, t11);
	}
	res = t4;
	return res;
}

/// `ukl_sg_inclusive_sum_total`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7de10d30ee36032(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: &mut R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = idcc264b50ac979e0(l, lid0, live, x0, x1);
	let t0 = splat(7u32);
	let t1 = idb2b372f05ad580c(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t1[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
	res = x3;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7e9bece56f26c96(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat(x1);
		let t3 = i71bb1b75f391f696(l, lid0, t1, x0, t2);
	}
}

/// `enc_put`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8019d6e66fbc845(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: *const u8, x4: R<1>, x5: u32, x6: R<1>, x7: u32, arg5: *const u8) -> R<1> {
    let a0: u32 = (x3 as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a3: u32 = (x3.wrapping_add(8usize) as *const u32).read_unaligned();
    let a4: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a5: i64 = (x3.wrapping_add(24usize) as *const i64).read_unaligned();
    let a6: i64 = (x3.wrapping_add(32usize) as *const i64).read_unaligned();
    let a7: i64 = (x3.wrapping_add(40usize) as *const i64).read_unaligned();
    let a8: u64 = (x3.wrapping_add(48usize) as *const u64).read_unaligned();
    let a9: u64 = (x3.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vaddq_u32(x2[0], t0[0])]);
	let t2 = splat(a0);
	let t3 = words1(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(4u32);
	let t5: R<1> = R([vaddq_u32(x2[0], t4[0])]);
	let t6 = splat(a1);
	let t7 = words1(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(8u32);
	let t9: R<1> = R([vaddq_u32(x2[0], t8[0])]);
	let t10 = splat(a2);
	let t11 = words1(t9);
	stj_u32(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(12u32);
	let t13: R<1> = R([vaddq_u32(x2[0], t12[0])]);
	let t14 = splat(a3);
	let t15 = words1(t13);
	stj_u32(live, t14, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	let t16 = splat(16u32);
	let t17: R<1> = R([vaddq_u32(x2[0], t16[0])]);
	let t18 = splat(a4);
	let t19 = words1(t17);
	stj_u32(live, t18, |j| (x0 as *mut u8).add(t19[j] as usize * 1));
	let t20: R<1> = R([vaddq_u32(x2[0], t16[0])]);
	let t21: R<1> = R([vaddq_u32(t20[0], t4[0])]);
	let t22 = words1(t21);
	stj_u32(live, t0, |j| (x0 as *mut u8).add(t22[j] as usize * 1));
	let t23 = splat(24u32);
	let t24: R<1> = R([vaddq_u32(x2[0], t23[0])]);
	let t25 = splat64(a5 as u64);
	let t26 = words1(t24);
	stj_u64(live, t25, |j| (x0 as *mut u8).add(t26[j] as usize * 1));
	let t27 = splat(32u32);
	let t28: R<1> = R([vaddq_u32(x2[0], t27[0])]);
	let t29 = splat64(a6 as u64);
	let t30 = words1(t28);
	stj_u64(live, t29, |j| (x0 as *mut u8).add(t30[j] as usize * 1));
	let t31 = splat(40u32);
	let t32: R<1> = R([vaddq_u32(x2[0], t31[0])]);
	let t33 = splat64(a7 as u64);
	let t34 = words1(t32);
	stj_u64(live, t33, |j| (x0 as *mut u8).add(t34[j] as usize * 1));
	let t35 = splat(48u32);
	let t36: R<1> = R([vaddq_u32(x2[0], t35[0])]);
	i2fda202160dbcb07(l, lid0, live, x0, t36, t0, t0, 8u32);
	let t37 = splat(56u32);
	let t38: R<1> = R([vaddq_u32(x2[0], t37[0])]);
	i2fda202160dbcb07(l, lid0, live, x0, t38, t0, t0, 8u32);
	if ((a0) == (0u32)) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x9 = a8 as u32;
	x10 = a9 as u32;
	x11 = ifbf29e6a87ce9f48(l, lid0, live, arg5, 1u32, 8u32.wrapping_mul(x9.wrapping_add(x10)), 8u32);
	let t39 = splat(4294967295u32);
	let t40: R<1> = R([vceqq_u32(x11[0], t39[0])]);
	let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
	{
		let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t41[0], t42[0], res[0])]);
		live = R([vbicq_u32(live[0], t41[0])]);
	}
	if any(&live) {
		let t43: R<1> = R([vaddq_u32(x2[0], t35[0])]);
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t45[j], t46[j], x9, 8u32);
			}
		} else {
			let t48 = splat(x9);
			i2fda202160dbcb07(l, lid0, live, x0, t43, x11, t48, 8u32);
		}
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let t52 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				icd6fecdc31029bc9(l, lid0, splat(u32::MAX), x1, t50[j], x9, 0u32, t51[j], x5, t52[j], x7);
			}
		} else {
			let t54 = splat(x9);
			i91c9cea29e1987fd(l, lid0, live, x1, x2, t54, 0u32, x4, x5, x6, x7);
		}
		if ((x10) == (0u32)) {
			let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t55[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
		if any(&live) {
			let t56: R<1> = R([vaddq_u32(x2[0], t37[0])]);
			let t57 = splat(8u32.wrapping_mul(x9));
			let t58: R<1> = R([vaddq_u32(x11[0], t57[0])]);
			let t59 = bits(&live);
			if t59.count_ones() <= 2 {
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
				let t61 = core::mem::transmute::<R<1>, [u32; 8]>(t58);
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t60[j], t61[j], x10, 8u32);
				}
			} else {
				let t63 = splat(x10);
				i2fda202160dbcb07(l, lid0, live, x0, t56, t58, t63, 8u32);
			}
			let t64 = bits(&live);
			if t64.count_ones() <= 2 {
				let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					icd6fecdc31029bc9(l, lid0, splat(u32::MAX), x1, t65[j], x10, 1u32, t66[j], x5, t67[j], x7);
				}
			} else {
				let t69 = splat(x10);
				i91c9cea29e1987fd(l, lid0, live, x1, x2, t69, 1u32, x4, x5, x6, x7);
			}
			let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if80f86ec183260c0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 120);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i4bbae0682ccf7f5b(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 120);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 120);
			let t24 = ie66e47c31f67939d(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = ie6dfbb56dc12d7be(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `seq_line`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if80fce03cd422c47(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> [[u8; 32]; 8] {
	let mut x4_28: u32 = 0;
	let [mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24] = [Z1; 7];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t1, 192);
	let t3: R<1> = R([vcltq_u32(x1[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = Z1;
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t8, 192);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t10, 192);
		let t12: R<1> = R([vaddq_u32(t9[0], t11[0])]);
		let t13: R<1> = R([vcltq_u32(x1[0], t12[0])]);
		let mut t14 = Z1;
		let t15: R<1> = R([vandq_u32(t6[0], t13[0])]);
		let t16: R<1> = R([vbicq_u32(t6[0], t13[0])]);
		{
			let t17 = splat(1u32);
			t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
		}
		{
			let t18 = splat(2u32);
			t14 = R([vbslq_u32(t16[0], t18[0], t14[0])]);
		}
		t4 = R([vbslq_u32(t6[0], t14[0], t4[0])]);
	}
	x4_0 = t4;
	x4_4 = x1;
	x4_8 = x2;
	let t19 = ix_on(live, t0);
	let t20 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t19, 192);
	let t21: R<1> = R([vcltq_u32(x1[0], t20[0])]);
	let mut t22 = Z1;
	let t23: R<1> = R([vandq_u32(live[0], t21[0])]);
	let t24: R<1> = R([vbicq_u32(live[0], t21[0])]);
	{
		let t25 = Z1;
		t22 = R([vbslq_u32(t23[0], t25[0], t22[0])]);
	}
	if any(&t24) {
		let t26 = ix_on(t24, t0);
		let t27 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t26, 192);
		let t28 = ix_on(t24, t0);
		let t29 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t28, 192);
		let t30: R<1> = R([vaddq_u32(t27[0], t29[0])]);
		let t31: R<1> = R([vcltq_u32(x1[0], t30[0])]);
		let mut t32 = Z1;
		let t33: R<1> = R([vandq_u32(t24[0], t31[0])]);
		let t34: R<1> = R([vbicq_u32(t24[0], t31[0])]);
		if any(&t33) {
			let t35 = ix_on(t33, t0);
			let t36 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t35, 192);
			let t37: R<1> = R([vsubq_u32(x1[0], t36[0])]);
			t32 = R([vbslq_u32(t33[0], t37[0], t32[0])]);
		}
		if any(&t34) {
			let t38 = ix_on(t34, t0);
			let t39 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t38, 192);
			let t40: R<1> = R([vsubq_u32(x1[0], t39[0])]);
			let t41 = ix_on(t34, t0);
			let t42 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t41, 192);
			let t43: R<1> = R([vsubq_u32(t40[0], t42[0])]);
			t32 = R([vbslq_u32(t34[0], t43[0], t32[0])]);
		}
		t22 = R([vbslq_u32(t24[0], t32[0], t22[0])]);
	}
	x4_12 = t22;
	let t44 = ix_on(live, t0);
	let t45 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t44, 192);
	let t46 = splat(2u32);
	let t47: R<1> = R([vceqq_u32(t45[0], t46[0])]);
	let mut t48 = Z1;
	let t49: R<1> = R([vandq_u32(live[0], t47[0])]);
	let t50: R<1> = R([vbicq_u32(live[0], t47[0])]);
	{
		let t51: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32((12u32 & 31) as i32))]);
		t48 = R([vbslq_u32(t49[0], t51[0], t48[0])]);
	}
	{
		let t52 = Z1;
		t48 = R([vbslq_u32(t50[0], t52[0], t48[0])]);
	}
	x4_16 = t48;
	let t53 = ix_on(live, t0);
	let t54 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t53, 192);
	let t55: R<1> = R([vceqq_u32(t54[0], t46[0])]);
	let mut t56 = Z1;
	let t57: R<1> = R([vandq_u32(live[0], t55[0])]);
	let t58: R<1> = R([vbicq_u32(live[0], t55[0])]);
	if any(&t57) {
		let t59 = ix_on(t57, t0);
		let t60 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t59, 192);
		let t61: R<1> = R([vsubq_u32(t60[0], x4_16[0])]);
		let t62: R<1>;
		let t63 = bits(&t57);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t61);
			let mut t65 = [0u32; 8];
			let mut t66 = t63;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), 4096u32, t64[j]);
				t65[j] = t67;
			}
			t62 = core::mem::transmute::<[u32; 8], R<1>>(t65);
		} else {
			let t68 = splat(4096u32);
			t62 = i64966da535ac2d9c(l, lid0, t57, t68, t61);
		}
		t56 = R([vbslq_u32(t57[0], t62[0], t56[0])]);
	}
	if any(&t58) {
		let t69 = ix_on(t58, t0);
		let t70 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t69, 192);
		t56 = R([vbslq_u32(t58[0], t70[0], t56[0])]);
	}
	x4_20 = t56;
	let t71: R<1> = R([vshlq_u32(x4_16[0], vdupq_n_s32(-7))]);
	x4_24 = i10f917c933bdc701(l, lid0, live, x0b, x0i, x1, t71, x2);
	x4_28 = 384u32;
	let mut t72 = [[0u8; 32]; 8];
	let t73 = core::mem::transmute::<R<1>, [u32; 8]>(x4_0);
	let t74 = core::mem::transmute::<R<1>, [u32; 8]>(x4_4);
	let t75 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
	let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
	let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x4_16);
	let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x4_20);
	let t79 = core::mem::transmute::<R<1>, [u32; 8]>(x4_24);
	for j in 0..8 { (t72[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t73[j]); (t72[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t74[j]); (t72[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t75[j]); (t72[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t76[j]); (t72[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t77[j]); (t72[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t78[j]); (t72[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t79[j]); (t72[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); }
	for j in 0..8 { { res[j] = (((t72.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
	return res;
}

/// `ch_fn_swap`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8216ae3a36ffdfc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(1u32);
	let t1 = ifd3afb788f5e3f41(l, lid0, live, x0, x1, t0);
	let t2: R<1> = R([vshlq_u32(t1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	let t3: R<1> = R([vandq_u32(t2[0], t0[0])]);
	let t4 = Z1;
	res = R([vcneq_u32(t3[0], t4[0])]);
	return res;
}

/// `sk_label_slot`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if83b8e17a12650f2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i39a4a961c3a90a2e(l, lid0, live, x1);
	x3 = (t0 as u32) & x2;
	loop {
		let mut t1: bool = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
		if t1 {
			t1 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1;
		}
		if !t1 { break; }
		x3 = x3.wrapping_add(1u32) & x2;
	}
	res = x3;
	return res;
}

/// `uglycl_gate_run_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if83c95d3af24c3f6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ic9d4602055362e9e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic9d4602055362e9e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_set_grid`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if86a1b14a932516f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add((0u32.wrapping_add((x1 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	let t0: u32;
	if (((x1.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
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

/// `fx_hi`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8f43676eb316925(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i3e0b48153e3edc2e(l, lid0, live, x0, x1);
	let t1 = i7f5df7cfa7757c6e(l, lid0, live, x0);
	let t2: u32;
	if t1 {
		t2 = (a0.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	} else {
		t2 = 0u32;
	}
	res = t0.wrapping_sub(t2);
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

/// `one_level`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if94f82fef8cb9c18(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) -> R<1> {
	let mut x9: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8, mut x10, mut x12, mut x13] = [Z1; 8];
	let [mut x7, mut x11] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i54ce8d1602b191d5(l, lid0, live, x0b, x0i);
	let t1 = splat(1u32);
	x3 = R([vsubq_u32(t0[0], t1[0])]);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t2);
	let t6 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t5, 64);
	let t7: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([t8[0]]);
	let t10 = t4 + cat_w(t9, Z1);
	x4 = lda_u32(t10, live);
	let t11 = iota(x2);
	x5 = t11;
	x6 = iota(x2.wrapping_add(1u32));
	let t12 = iota(x0i);
	let t13 = ix_on(live, t12);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 48);
	x7 = i996b45b1f757e0a0(l, lid0, live, t14, x3);
	let mut t15 = live;
	loop {
		let t16 = Z1;
		let t17: R<1> = R([vcgtq_u32(x5[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(t15[0], t17[0])]);
		let mut t19: R<1> = t17;
		if any(&t18) {
			let t20 = ix_on(t18, t2);
			let t21 = ld_u64(x1b as *const u8, t20, 64);
			let t22 = ix_on(t18, t2);
			let t23 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t22, 64);
			let t24: R<1> = R([vsubq_u32(x5[0], t1[0])]);
			let t25 = splat(4u32);
			let t26: R<1> = R([vmulq_u32(t25[0], t24[0])]);
			let t27: R<1> = R([vaddq_u32(t23[0], t26[0])]);
			let t28: R<1> = R([t27[0]]);
			let t29 = t21 + cat_w(t28, Z1);
			let t30 = lda_u32(t29, t18);
			let t31 = i7dbcf08c2bed2758(l, lid0, t18, x0b, x0i, x7, x3, t30, x4);
			t19 = R([vbslq_u32(t18[0], t31[0], t19[0])]);
		}
		t15 = R([vandq_u32(t15[0], t19[0])]);
		if !any(&t15) { break; }
		let t32 = x5;
		x5 = R([vaddq_u32(x5[0], t15[0])]);
	}
	let mut t33 = live;
	loop {
		let t34: R<1>;
		let t35 = bits(&t33);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 8];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i31094903b6b44f74(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(64)));
				t36[j] = t38;
			}
			t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
		} else {
			t34 = iafa774092d0910a3(l, lid0, t33, x1b, x1i);
		}
		let t39: R<1> = R([vcltq_u32(x6[0], t34[0])]);
		let t40: R<1> = R([vandq_u32(t33[0], t39[0])]);
		let mut t41: R<1> = t39;
		if any(&t40) {
			let t42 = ix_on(t40, t2);
			let t43 = ld_u64(x1b as *const u8, t42, 64);
			let t44 = ix_on(t40, t2);
			let t45 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t44, 64);
			let t46 = splat(4u32);
			let t47: R<1> = R([vmulq_u32(t46[0], x6[0])]);
			let t48: R<1> = R([vaddq_u32(t45[0], t47[0])]);
			let t49: R<1> = R([t48[0]]);
			let t50 = t43 + cat_w(t49, Z1);
			let t51 = lda_u32(t50, t40);
			let t52 = i7dbcf08c2bed2758(l, lid0, t40, x0b, x0i, x7, x3, t51, x4);
			t41 = R([vbslq_u32(t40[0], t52[0], t41[0])]);
		}
		t33 = R([vandq_u32(t33[0], t41[0])]);
		if !any(&t33) { break; }
		let t53 = x6;
		x6 = R([vsubq_u32(x6[0], t33[0])]);
	}
	x8 = x5;
	let mut t54 = live;
	loop {
		let t55: R<1> = R([vcltq_u32(x8[0], x6[0])]);
		t54 = R([vandq_u32(t54[0], t55[0])]);
		if !any(&t54) { break; }
		let t56: R<1> = R([vcneq_u32(x8[0], t11[0])]);
		let t57 = ix_on(t54, t2);
		let t58 = ld_u64(x1b as *const u8, t57, 64);
		let t59 = ix_on(t54, t2);
		let t60 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t59, 64);
		let t61 = splat(4u32);
		let t62: R<1> = R([vmulq_u32(t61[0], x8[0])]);
		let t63: R<1> = R([vaddq_u32(t60[0], t62[0])]);
		let t64: R<1> = R([t63[0]]);
		let t65 = t58 + cat_w(t64, Z1);
		let t66 = lda_u32(t65, t54);
		let t67: R<1> = R([vceqq_u32(t66[0], t1[0])]);
		let t68: R<1> = R([vandq_u32(t56[0], t67[0])]);
		let t69: R<1> = R([vandq_u32(t54[0], t68[0])]);
		{
			let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t69[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], t69[0])]);
		}
		let t71: R<1> = R([vandq_u32(t54[0], live[0])]);
		let t72: R<1> = R([vaddq_u32(x8[0], t1[0])]);
		let t73 = x8;
		x8 = t72;
		t54 = R([vandq_u32(t54[0], live[0])]);
	}
	if any(&live) {
		let t74 = ix_on(live, t12);
		let t75 = ld_u64(x0b as *const u8, t74, 48);
		let t76 = ix_on(live, t12);
		let t77 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t76, 48);
		let t78 = ix_on(live, t12);
		let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 48);
		let t80 = i932533ff3e22ccb9(l, lid0, live, t75, t77, t79, x4, x7, x3);
		x10 = iefd3aa7c79041492(l, lid0, live, t80.as_ptr() as *const u8, 0u32);
		let mut t81 = live;
		loop {
			let t82 = splat(4294967295u32);
			let t83: R<1> = R([vcneq_u32(x10[0], t82[0])]);
			t81 = R([vandq_u32(t81[0], t83[0])]);
			if !any(&t81) { break; }
			let t84 = ix_on(t81, t12);
			let t85 = ld_u64(x0b as *const u8, t84, 48);
			let t86 = ix_on(t81, t12);
			let t87 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t86, 48);
			x11 = ie66e47c31f67939d(l, lid0, t81, t85, t87, x10, x3);
			x12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x13 = x5;
			let mut t88 = t81;
			loop {
				let t89: R<1> = R([vcltq_u32(x13[0], x6[0])]);
				let t90: R<1> = R([vmvnq_u32(x12[0])]);
				let t91: R<1> = R([vandq_u32(t89[0], t90[0])]);
				t88 = R([vandq_u32(t88[0], t91[0])]);
				if !any(&t88) { break; }
				let t92 = ix_on(t88, t2);
				let t93 = ld_u64(x1b as *const u8, t92, 64);
				let t94 = ix_on(t88, t2);
				let t95 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t94, 64);
				let t96 = splat(4u32);
				let t97: R<1> = R([vmulq_u32(t96[0], x13[0])]);
				let t98: R<1> = R([vaddq_u32(t95[0], t97[0])]);
				let t99: R<1> = R([t98[0]]);
				let t100 = t93 + cat_w(t99, Z1);
				let t101 = lda_u32(t100, t88);
				let t102: R<1> = R([vcneq_u32(t101[0], t1[0])]);
				let t103: R<1> = R([vandq_u32(t88[0], t102[0])]);
				let mut t104: R<1> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t2);
					let t106 = ld_u64(x1b as *const u8, t105, 64);
					let t107 = ix_on(t103, t2);
					let t108 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t107, 64);
					let t109: R<1> = R([vmulq_u32(t96[0], x13[0])]);
					let t110: R<1> = R([vaddq_u32(t108[0], t109[0])]);
					let t111: R<1> = R([t110[0]]);
					let t112 = t106 + cat_w(t111, Z1);
					let t113 = lda_u32(t112, t103);
					let t114 = ie9973d9df5f86198(l, lid0, t103, x0b, x0i, t113, x3);
					let t115 = eq64(t114, x11);
					t104 = R([vbslq_u32(t103[0], t115[0], t104[0])]);
				}
				x12 = R([vbslq_u32(t88[0], t104[0], x12[0])]);
				let t116: R<1> = R([vandq_u32(t88[0], live[0])]);
				let t117 = x13;
				x13 = R([vsubq_u32(x13[0], t116[0])]);
			}
			let t118: R<1> = R([vmvnq_u32(x12[0])]);
			let t119: R<1> = R([vandq_u32(t81[0], t118[0])]);
			{
				let t120 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t119[0], t120[0], res[0])]);
				live = R([vbicq_u32(live[0], t119[0])]);
			}
			let t121: R<1> = R([vandq_u32(t81[0], live[0])]);
			x10 = iefd3aa7c79041492(l, lid0, t121, t80.as_ptr() as *const u8, 0u32);
			t81 = R([vandq_u32(t81[0], live[0])]);
		}
		if any(&live) {
			let t122 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t122[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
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

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9974456b211fede(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i65225fd7f82dc69b(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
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

/// `house_adds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa1725fd8a7c1981(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x7, mut x10, mut x13, mut x14] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x6);
		let t3: R<1> = R([vcgtq_u32(t1[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t3[0])]);
		if !any(&t0) { break; }
		x7 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4: R<1> = R([vandq_u32(t0[0], x7[0])]);
			let mut t5: R<1> = x7;
			if any(&t4) {
				let t6: R<2>;
				let t7 = bits(&t4);
				if t7.count_ones() <= 2 {
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x6, x8);
						let t11: u64 = t10 as u64;
						t8[j] = t11 as u32;
						t8[8 + j] = (t11 >> 32) as u32;
					}
					t6 = core::mem::transmute::<[u32; 16], R<2>>(t8);
				} else {
					let t12 = i9289edb44abadcb5(l, lid0, t4, x1, x6, x8);
					t6 = splat64(t12 as u64);
				}
				let t13: R<2>;
				let t14 = bits(&t4);
				if t14.count_ones() <= 2 {
					let mut t15 = [0u32; 16];
					let mut t16 = t14;
					while t16 != 0 {
						let j = t16.trailing_zeros() as usize;
						t16 &= t16 - 1;
						let t17 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x8);
						let t18: u64 = t17 as u64;
						t15[j] = t18 as u32;
						t15[8 + j] = (t18 >> 32) as u32;
					}
					t13 = core::mem::transmute::<[u32; 16], R<2>>(t15);
				} else {
					t13 = i762bee3b00dd7ed0(l, lid0, t4, x1, x5, x8);
				}
				let t19 = eq64(t6, t13);
				t5 = R([vbslq_u32(t4[0], t19[0], t5[0])]);
			}
			x7 = t5;
			let t20 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t21: R<1> = R([vandq_u32(t0[0], x7[0])]);
		{
			let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t21[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], t21[0])]);
		}
		let t23: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t24 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		x9 = 0u32;
		let mut t25 = live;
		loop {
			let t26 = splat(if x9 < x3 { u32::MAX } else { 0 });
			t25 = R([vandq_u32(t25[0], t26[0])]);
			if !any(&t25) { break; }
			let t27: R<1>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let mut t29 = [0u32; 8];
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x2, x9);
					t29[j] = t31 as u32;
				}
				t27 = core::mem::transmute::<[u32; 8], R<1>>(t29);
			} else {
				let t32 = i831f1dd950df02ec(l, lid0, t25, x2, x9);
				t27 = splat(t32 as u32);
			}
			let t33 = splat(0i32 as u32);
			x10 = R([vcgtq_s32(vreinterpretq_s32_u32(t27[0]), vreinterpretq_s32_u32(t33[0]))]);
			x11 = 0u32;
			loop {
				if !(x11 < 4u32) { break; }
				let t34: R<1> = R([vandq_u32(t25[0], x10[0])]);
				let mut t35: R<1> = x10;
				if any(&t34) {
					let t36: R<2>;
					let t37 = bits(&t34);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 16];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x9, x11);
							let t41: u64 = t40 as u64;
							t38[j] = t41 as u32;
							t38[8 + j] = (t41 >> 32) as u32;
						}
						t36 = core::mem::transmute::<[u32; 16], R<2>>(t38);
					} else {
						let t42 = i4f183bad7316eb74(l, lid0, t34, x2, x9, x11);
						t36 = splat64(t42 as u64);
					}
					let t43: R<2>;
					let t44 = bits(&t34);
					if t44.count_ones() <= 2 {
						let mut t45 = [0u32; 16];
						let mut t46 = t44;
						while t46 != 0 {
							let j = t46.trailing_zeros() as usize;
							t46 &= t46 - 1;
							let t47 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x11);
							let t48: u64 = t47 as u64;
							t45[j] = t48 as u32;
							t45[8 + j] = (t48 >> 32) as u32;
						}
						t43 = core::mem::transmute::<[u32; 16], R<2>>(t45);
					} else {
						t43 = i762bee3b00dd7ed0(l, lid0, t34, x1, x5, x11);
					}
					let t49 = eq64(t36, t43);
					t35 = R([vbslq_u32(t34[0], t49[0], t35[0])]);
				}
				x10 = t35;
				let t50 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t51: R<1> = R([vandq_u32(t25[0], x10[0])]);
			{
				let t52 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t51[0], t52[0], res[0])]);
				live = R([vbicq_u32(live[0], t51[0])]);
			}
			let t53: R<1> = R([vandq_u32(t25[0], live[0])]);
			let t54 = x9;
			x9 = x9.wrapping_add(1u32);
			t25 = R([vandq_u32(t25[0], live[0])]);
		}
		if any(&live) {
			if ((x4) == (4294967295u32)) {
				let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t55[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				let t56: R<2>;
				let t57 = bits(&live);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 16];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), 0u32);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t56 = core::mem::transmute::<[u32; 16], R<2>>(t58);
				} else {
					t56 = i762bee3b00dd7ed0(l, lid0, live, x1, x5, 0u32);
				}
				let t62 = splat64(arg0 as usize as u64);
				let t63 = splat(x4);
				let t64 = i1b10311cb0d47a03(l, lid0, live, t62, t63, 0u32, t56);
				x13 = i740320eb72c95b90(l, lid0, live, t64.as_ptr() as *const u8, 0u32);
				let mut t65 = live;
				loop {
					let t66 = splat(4294967295u32);
					let t67: R<1> = R([vcneq_u32(x13[0], t66[0])]);
					t65 = R([vandq_u32(t65[0], t67[0])]);
					if !any(&t65) { break; }
					x14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x15 = 1u32;
					loop {
						if !(x15 < 4u32) { break; }
						let t68: R<1> = R([vandq_u32(t65[0], x14[0])]);
						let mut t69: R<1> = x14;
						if any(&t68) {
							let t70 = splat64(arg0 as usize as u64);
							let t71 = splat(x4);
							let t72 = splat(x15);
							let t73 = i726eb9c947aab882(l, lid0, t68, t70, t71, x13, t72);
							let t74: R<2>;
							let t75 = bits(&t68);
							if t75.count_ones() <= 2 {
								let mut t76 = [0u32; 16];
								let mut t77 = t75;
								while t77 != 0 {
									let j = t77.trailing_zeros() as usize;
									t77 &= t77 - 1;
									let t78 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x15);
									let t79: u64 = t78 as u64;
									t76[j] = t79 as u32;
									t76[8 + j] = (t79 >> 32) as u32;
								}
								t74 = core::mem::transmute::<[u32; 16], R<2>>(t76);
							} else {
								t74 = i762bee3b00dd7ed0(l, lid0, t68, x1, x5, x15);
							}
							let t80 = eq64(t73, t74);
							t69 = R([vbslq_u32(t68[0], t80[0], t69[0])]);
						}
						x14 = t69;
						let t81 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t82: R<1> = R([vandq_u32(t65[0], x14[0])]);
					{
						let t83 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t82[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t82[0])]);
					}
					let t84: R<1> = R([vandq_u32(t65[0], live[0])]);
					x13 = i740320eb72c95b90(l, lid0, t84, t64.as_ptr() as *const u8, 0u32);
					t65 = R([vandq_u32(t65[0], live[0])]);
				}
				if any(&live) {
					let t85 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t85[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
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

/// `wv_step`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb6c60ab3e8634f3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i8b008846a4031683(l, lid0, live, x0, x1);
	let t0 = splat(24u32);
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	x4 = lda_u32(t3, live);
	let t4 = splat(48u32);
	x5 = R([vaddq_u32(x3[0], t4[0])]);
	x6 = 0u32;
	loop {
		let t5 = splat(x6);
		let t6: R<1> = R([vcltq_u32(t5[0], x2[0])]);
		let t7 = splat(x6);
		let t8: R<1> = R([vcltq_u32(t7[0], x4[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
		if !any(&t10) { break; }
		let t11 = splat(8u32);
		let t12: R<1> = R([vaddq_u32(x5[0], t11[0])]);
		let t13: R<1> = R([t12[0]]);
		let t14 = x0 + cat_w(t13, Z1);
		let t15 = lda_u32(t14, live);
		let t16 = splat(4u32);
		let t17: R<1> = R([vmulq_u32(t16[0], t15[0])]);
		let t18: R<1> = R([vaddq_u32(t11[0], t17[0])]);
		let t19: R<1> = R([vmulq_u32(t16[0], t18[0])]);
		x5 = R([vaddq_u32(x5[0], t19[0])]);
		let t20 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `rr_view`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbc44c644352c743(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>) {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(36u64);
	x3 = lda_u8(t0, live);
	let t1 = x0 + splat64(37u64);
	x4 = lda_u8(t1, live);
	let t2 = x0 + splat64(38u64);
	x5 = lda_u8(t2, live);
	let t3: R<1> = R([vshlq_u32(x4[0], vdupq_n_s32((4u32 & 31) as i32))]);
	let t4: R<1> = R([vorrq_u32(x3[0], t3[0])]);
	let t5: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t6: R<1> = R([vorrq_u32(t4[0], t5[0])]);
	let t7 = x0 + splat64(10u64);
	let t8 = lda_u8(t7, live);
	let t9: R<1> = R([vshlq_u32(t8[0], vdupq_n_s32((12u32 & 31) as i32))]);
	x6 = R([vorrq_u32(t6[0], t9[0])]);
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t10 = x0 + splat64(32u32.wrapping_add(x7) as u64);
		let t11 = lda_u8(t10, live);
		let t12: R<1> = R([vshlq_u32(t11[0], vdupq_n_s32((16u32.wrapping_add(4u32.wrapping_mul(x7)) & 31) as i32))]);
		x6 = R([vorrq_u32(x6[0], t12[0])]);
		let t13 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = i0802e85d949ee57f(l, lid0, live, x0, 84u64);
	x9 = 0u32;
	loop {
		if !(x9 < 34u32) { break; }
		let t14 = x2 + splat64((x9 as u64).wrapping_mul(4u64));
		let t15 = Z1;
		sta_u32(t14, live, t15);
		let t16 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t17 = i0802e85d949ee57f(l, lid0, live, x0, 24u64);
	let t18 = x2 + splat64(1u64.wrapping_mul(4u64));
	sta_u32(t18, live, t17);
	let t19 = x2 + splat64(3u64.wrapping_mul(4u64));
	let t20 = splat(16u32);
	sta_u32(t19, live, t20);
	let t21 = x2 + splat64(4u64.wrapping_mul(4u64));
	sta_u32(t21, live, x6);
	let t22 = i0802e85d949ee57f(l, lid0, live, x0, 44u64);
	let t23 = x2 + splat64(5u64.wrapping_mul(4u64));
	sta_u32(t23, live, t22);
	let t24 = x2 + splat64(6u64.wrapping_mul(4u64));
	let t25 = splat(1u32);
	sta_u32(t24, live, t25);
	let t26: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t27 = x2 + splat64(7u64.wrapping_mul(4u64));
	sta_u32(t27, live, t26);
	let t28: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t29: R<1> = R([vaddq_u32(t28[0], x4[0])]);
	let t30 = x2 + splat64(8u64.wrapping_mul(4u64));
	sta_u32(t30, live, t29);
	let t31: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t32: R<1> = R([vaddq_u32(t31[0], x4[0])]);
	let t33: R<1> = R([vaddq_u32(t32[0], x5[0])]);
	let t34 = x2 + splat64(9u64.wrapping_mul(4u64));
	sta_u32(t34, live, t33);
	let t35 = i0802e85d949ee57f(l, lid0, live, x0, 40u64);
	let t36 = x2 + splat64(10u64.wrapping_mul(4u64));
	sta_u32(t36, live, t35);
	x10 = 0u32;
	loop {
		if !(x10 < 8u32) { break; }
		let t37 = i0802e85d949ee57f(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x10)) as u64);
		let t38 = x2 + splat64((11u32.wrapping_add(x10) as u64).wrapping_mul(4u64));
		sta_u32(t38, live, t37);
		let t39 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	let t40 = x2 + splat64(19u64.wrapping_mul(4u64));
	let t41 = splat(255u32);
	sta_u32(t40, live, t41);
	let t42 = x2 + splat64(20u64.wrapping_mul(4u64));
	let t43 = splat(14641u32);
	sta_u32(t42, live, t43);
	let t44 = i0802e85d949ee57f(l, lid0, live, x0, 16u64);
	let t45 = x2 + splat64(23u64.wrapping_mul(4u64));
	sta_u32(t45, live, t44);
	let t46 = i0802e85d949ee57f(l, lid0, live, x0, 80u64);
	let t47 = x2 + splat64(24u64.wrapping_mul(4u64));
	sta_u32(t47, live, t46);
	let t48 = i0802e85d949ee57f(l, lid0, live, x0, 12u64);
	let t49: R<1> = R([vaddq_u32(t48[0], t25[0])]);
	let t50 = x2 + splat64(25u64.wrapping_mul(4u64));
	sta_u32(t50, live, t49);
	let t51: R<1> = R([x8[0]]);
	let t52 = lt64(cat_w(t51, Z1), x1);
	let mut t53 = Z1;
	let t54: R<1> = R([vandq_u32(live[0], t52[0])]);
	let t55: R<1> = R([vbicq_u32(live[0], t52[0])]);
	{
		let t56 = splat(7u32);
		let t57: R<1> = R([vaddq_u32(x8[0], t56[0])]);
		let t58: R<1> = R([vshlq_u32(t57[0], vdupq_n_s32(-3))]);
		let t59 = splat(8u32);
		let t60: R<1> = R([vmulq_u32(t58[0], t59[0])]);
		t53 = R([vbslq_u32(t54[0], t60[0], t53[0])]);
	}
	{
		let t61 = Z1;
		t53 = R([vbslq_u32(t55[0], t61[0], t53[0])]);
	}
	let t62 = x2 + splat64(30u64.wrapping_mul(4u64));
	sta_u32(t62, live, t53);
}

