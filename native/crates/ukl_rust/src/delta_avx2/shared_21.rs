//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `rl`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fc9e3d704c246fd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(x2);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vmulq_u32(t4[0], t3[0])]);
	let t6 = splat(384u32);
	let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	res = lda_u32(t9, live);
	return res;
}

/// `anti_rows_clear_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fceef3b69656ce9(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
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
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ib0c423e073c4f885(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ib0c423e073c4f885(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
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

/// `cache_is_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fdcc3a4e723e22d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: *const u8) -> R<1> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2: R<1> = R([vcneq_u32(t1[0], x2[0])]);
	let t3 = splat(4u32);
	let t4: R<1> = R([vaddq_u32(x1[0], t3[0])]);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(x0 as *const u8, t5, 1);
	let t7 = splat(x3);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vorrq_u32(t2[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		x5 = 0u32;
		let mut t12 = live;
		loop {
			let t13 = splat(if x5 < x3 { u32::MAX } else { 0 });
			t12 = R([vandq_u32(t12[0], t13[0])]);
			if !any(&t12) { break; }
			let t14: R<1>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t17 = [0u32; 8];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = iedeb92724043aa38(l, lid0, splat(u32::MAX), x0, t16[j], x5);
					t17[j] = t19;
				}
				t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
			} else {
				t14 = i76a13cc84f2dae8f(l, lid0, t12, x0, x1, x5);
			}
			let t20 = splat((x4.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21: R<1> = R([vcneq_u32(t14[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(t12[0], t21[0])]);
			{
				let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t22[0], t23[0], res[0])]);
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			let t24: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t25 = x5;
			x5 = x5.wrapping_add(1u32);
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
		if any(&live) {
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `k0_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fdf03a2f2800d07(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: R<1>, x4: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat((x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned());
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x1);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = ifaeaa7447b81b56f(l, lid0, t4, x1);
			t6 = splat(t11);
		}
		let t12 = splat(8u32);
		let t13: R<1> = R([vmulq_u32(t12[0], x3[0])]);
		let t14 = splat(x4);
		let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
		let t16 = splat(4u32);
		let t17: R<1> = R([vmulq_u32(t16[0], t15[0])]);
		let t18: R<1> = R([vaddq_u32(t6[0], t17[0])]);
		let t19 = ix_on(t4, t18);
		let t20 = ld_u32(x0 as *const u8, t19, 1);
		t2 = R([vbslq_u32(t4[0], t20[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `px_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6014be497089977a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x0[0])]);
	let t2 = splat(328u32);
	res = R([vaddq_u32(t2[0], t1[0])]);
	return res;
}

/// `consolidate_enc_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i605853e17fe3b67e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = if9ee2fac816f33cf(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60bff3937953838b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
		let t15: R<1> = R([vceqzq_u32(t14[0])]);
		let t16 = splat(92u32);
		let t17: R<1> = R([vcneq_u32(x3[0], t16[0])]);
		let t18: R<1> = R([vorrq_u32(t15[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21: R<1> = R([vcltq_u32(x3[0], t20[0])]);
			let mut t22 = Z1;
			let t23: R<1> = R([vandq_u32(t19[0], t21[0])]);
			let t24: R<1> = R([vbicq_u32(t19[0], t21[0])]);
			{
				t22 = R([vbslq_u32(t23[0], t9[0], t22[0])]);
			}
			{
				let t25 = splat(224u32);
				let t26: R<1> = R([vcltq_u32(x3[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(t24[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(t24[0], t26[0])]);
				{
					let t30 = splat(2u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					let t31 = splat(240u32);
					let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						let t36 = splat(3u32);
						t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
					}
					{
						let t37 = splat(4u32);
						t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
					}
					t27 = R([vbslq_u32(t29[0], t33[0], t27[0])]);
				}
				t22 = R([vbslq_u32(t24[0], t27[0], t22[0])]);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40: R<1> = R([vcltq_u32(t39[0], x4[0])]);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t48: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t48[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t49: R<1> = R([t47[0]]);
				let t50 = t46 + cat_w(t49, Z1);
				let t51 = lda_u8(t50, t38);
				let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t53: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t52[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t53[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t54: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t64: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t64[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t65: R<1> = R([t63[0]]);
				let t66 = t62 + cat_w(t65, Z1);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6)]);
				let t68: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[0])]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t72[0])]);
				let t74 = t73;
				't75: {
					let t76: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], Z))]);
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i7d881ea48724f194(l, lid0, t76, t77, &mut (*x2));
						res = R([vbslq_u32(t76[0], t78[0], res[0])]);
						live = R([vbicq_u32(live[0], t76[0])]);
					}
					let t79: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(1)))]);
					if any(&t79) {
						let t80 = i7d881ea48724f194(l, lid0, t79, t16, &mut (*x2));
						res = R([vbslq_u32(t79[0], t80[0], res[0])]);
						live = R([vbicq_u32(live[0], t79[0])]);
					}
					let t81: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(2)))]);
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i7d881ea48724f194(l, lid0, t81, t82, &mut (*x2));
						res = R([vbslq_u32(t81[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t81[0])]);
					}
					let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(3)))]);
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i7d881ea48724f194(l, lid0, t84, t85, &mut (*x2));
						res = R([vbslq_u32(t84[0], t86[0], res[0])]);
						live = R([vbicq_u32(live[0], t84[0])]);
					}
					let t87: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(4)))]);
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i7d881ea48724f194(l, lid0, t87, t88, &mut (*x2));
						res = R([vbslq_u32(t87[0], t89[0], res[0])]);
						live = R([vbicq_u32(live[0], t87[0])]);
					}
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(5)))]);
					if any(&t90) {
						let t91 = iac49cdf20c3b26c1(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t90[0], t91[0], x7[0])]);
						let t92 = splat(4294967295u32);
						let t93: R<1> = R([vceqq_u32(x7[0], t92[0])]);
						let mut t94 = Z1;
						let t95: R<1> = R([vandq_u32(t90[0], t93[0])]);
						let t96: R<1> = R([vbicq_u32(t90[0], t93[0])]);
						{
							t94 = R([vbslq_u32(t95[0], t92[0], t94[0])]);
						}
						if any(&t96) {
							let t97 = i7d881ea48724f194(l, lid0, t96, x7, &mut (*x2));
							t94 = R([vbslq_u32(t96[0], t97[0], t94[0])]);
						}
						res = R([vbslq_u32(t90[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(6)))]);
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t100: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t98[0], t100[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t101 = i7d881ea48724f194(l, lid0, t98, t16, &mut (*x2));
						res = R([vbslq_u32(t98[0], t101[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
				}
			}
		}
	}
	res
}

/// `clif_f17_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60e5e1b0d9ba1423(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i0e18922925723a21(l, lid0, live, x0, x1, x2, x3);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t2)))));
	return res;
}

/// `enc_bits`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60fc57ab1b385695(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ::rerail_ukl_lanes::lib_ukl::ukl_clz64(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(x0)).0;
	res = 64u32.wrapping_sub(t0);
	return res;
}

/// `wave_source_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i611d638b6fb106f6(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x35, mut x37] = [Z1; 2];
	let mut x39 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(x34 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i5eb6b67aede8ef98(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		x35 = ld_u32(x34 as *const u8, t15, 1);
		x36 = (arg2 as *const u32).read_unaligned();
		let t16: R<1> = R([vshlq_u32(x35[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(1u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x37 = idaeb36ce825586b0(l, lid0, live, x33, t20, x34, x32, x36, 1u32);
			let t21 = splat(4294967295u32);
			let t22: R<1> = R([vceqq_u32(x37[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
			{
				live = R([vbicq_u32(live[0], t23[0])]);
			}
			if any(&live) {
				let t24 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = i556270d6317fc0ac(l, lid0, live, arg1, t24, t25, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
				let t27 = ic0ad279904dc9dec(l, lid0, live, x33, x34, x32, x36);
				let mut t28 = Z2;
				let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
				if any(&t29) {
					let t31: R<2>;
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 16];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t36: u64 = t35 as usize as u64;
							t33[j] = t36 as u32;
							t33[8 + j] = (t36 >> 32) as u32;
						}
						t31 = core::mem::transmute::<[u32; 16], R<2>>(t33);
					} else {
						let t37 = i3263a9b19f7c8ac8(l, lid0, t29, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t31 = splat64(t37 as usize as u64);
					}
					t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t31[r], t28[r])));
				}
				if any(&t30) {
					let t38: R<2>;
					let t39 = bits(&t30);
					if t39.count_ones() <= 2 {
						let mut t40 = [0u32; 16];
						let mut t41 = t39;
						while t41 != 0 {
							let j = t41.trailing_zeros() as usize;
							t41 &= t41 - 1;
							let t42 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t43: u64 = t42 as usize as u64;
							t40[j] = t43 as u32;
							t40[8 + j] = (t43 >> 32) as u32;
						}
						t38 = core::mem::transmute::<[u32; 16], R<2>>(t40);
					} else {
						let t44 = i3263a9b19f7c8ac8(l, lid0, t30, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t38 = splat64(t44 as usize as u64);
					}
					t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t38[r], t28[r])));
				}
				x39 = t28;
				let t45 = addrs_w(x39, live);
				let t46 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = splat(268435455u32);
				let t51: R<1> = R([vandq_u32(x35[0], t50[0])]);
				let t52 = id324458d034641ef(l, lid0, live, t0.as_ptr(), x33, t46, t47, t48, t49, t26.as_ptr(), x34, x32, x37, 1u32, x39, t51);
			}
		}
	}
}

/// `enc_form`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i612bc30ef97ed4f9(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res = Z2;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], x1[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3 = splat(1u32);
		let t4: R<1> = R([vceqq_u32(x0[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			let t6 = sar64(x1, 18i64 as u32);
			res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t6[r], res[r])));
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		if any(&live) {
			let t7 = splat(2u32);
			let t8: R<1> = R([vceqq_u32(x0[0], t7[0])]);
			let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
			{
				let t10 = x1 & splat64(x3 as u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t9[0], t10[r], res[r])));
				live = R([vbicq_u32(live[0], t9[0])]);
			}
			if any(&live) {
				let t11 = splat(3u32);
				let t12: R<1> = R([vceqq_u32(x0[0], t11[0])]);
				let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
				{
					let t14 = x1 - x2;
					res = R(core::array::from_fn(|r| vbslq_u32(t13[0], t14[r], res[r])));
					live = R([vbicq_u32(live[0], t13[0])]);
				}
				if any(&live) {
					let t15 = splat(4u32);
					let t16: R<1> = R([vceqq_u32(x0[0], t15[0])]);
					let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
					{
						let t18 = sar64(x1, 18i64 as u32);
						let t19 = sar64(x2, 18i64 as u32);
						let t20 = t18 - t19;
						res = R(core::array::from_fn(|r| vbslq_u32(t17[0], t20[r], res[r])));
						live = R([vbicq_u32(live[0], t17[0])]);
					}
					if any(&live) {
						let t21 = x1 & splat64(x3 as u64);
						let t22 = x2 & splat64(x3 as u64);
						let t23 = t21 - t22;
						res = R(core::array::from_fn(|r| vbslq_u32(live[0], t23[r], res[r])));
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `merge_segments_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61744e7a75c1d0ca(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = iaa81c77728185438(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia88c326129157283(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1b93effd49a87901(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x32);
	}
}

/// `chains_finish_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61c5caa68fd9bf55(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: i32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let mut x55: u32 = 0;
	let mut x56: bool = false;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u32 = 0;
	let mut x62: u32 = 0;
	let mut x63: u32 = 0;
	let mut x64: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: bool = false;
	let mut x69: u32 = 0;
	let mut x70: u32 = 0;
	let mut x71: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let mut x75: u32 = 0;
	let mut x76: u32 = 0;
	let mut x77: u32 = 0;
	let mut x78: u32 = 0;
	let mut x79: u32 = 0;
	let mut x80: u32 = 0;
	let mut x81: u32 = 0;
	let mut x82: u32 = 0;
	let mut x83: u32 = 0;
	let mut x84: u32 = 0;
	let mut x85: u32 = 0;
	let mut x86: i32 = 0;
	let mut x87: u32 = 0;
	let mut x88: bool = false;
	let mut x89: u32 = 0;
	let mut x90: u32 = 0;
	let mut x91: u32 = 0;
	let mut x92: u32 = 0;
	let mut x93: u32 = 0;
	let mut x94: u32 = 0;
	let mut x95: u32 = 0;
	let mut x96: u32 = 0;
	let mut x97: u32 = 0;
	let mut x98: u32 = 0;
	let mut x99: u32 = 0;
	let mut x100: u32 = 0;
	let mut x101: u32 = 0;
	let mut x102: u32 = 0;
	let mut x33_176: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = i83ecb9c5bea80814(l, lid0, live, t0.as_ptr(), arg2);
		x33_176 = (t12.as_ptr().wrapping_add(176) as *const u32).read_unaligned();
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i0f32427bb84fad64(l, lid0, live, t0.as_ptr(), arg2);
		x36 = (x34.wrapping_add(484usize) as *const u32).read_unaligned();
		x37 = (x34.wrapping_add(480usize) as *const u32).read_unaligned();
		x38 = (x34.wrapping_add(488usize) as *const u32).read_unaligned();
		x39 = (x34.wrapping_add(504usize) as *const u32).read_unaligned();
		x40 = 0u32;
		x41 = 0u32;
		x42 = 0u32;
		x43 = 0u32;
		x44 = 0u32;
		x45 = 0u32;
		x46 = 0i32;
		x47 = 0u32;
		x48 = 0u32;
		x49 = 0u32;
		x50 = 0u32;
		x51 = 0u32;
		x52 = 0u32;
		loop {
			if !(x52 < x35) { break; }
			x53 = 1200u32.wrapping_add(16u32.wrapping_mul(x52));
			x54 = (x34.wrapping_add((x53 as u64) as usize) as *const u32).read_unaligned();
			x55 = (x34.wrapping_add((x53.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x56 = 0i32 != 0;
			let mut t13: bool = (x34.wrapping_add((x53.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == 0u32;
			if t13 {
				t13 = x55 > 0u32;
			}
			if t13 {
				x57 = (x34.wrapping_add((x38.wrapping_add(4u32.wrapping_mul(x54)) as u64) as usize) as *const u32).read_unaligned();
				let mut t14: bool = (x34.wrapping_add((x57.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t14 {
					t14 = ib9796940e721c271(l, lid0, live, x34, x57);
				}
				x56 = t14;
			}
			let t15: u32;
			if x56 {
				t15 = 1u32;
			} else {
				t15 = 0u32;
			}
			(x34.wrapping_add((x53.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t15);
			let t16 = x52;
			x52 = x52.wrapping_add(1u32);
		}
		x58 = 0u32;
		loop {
			if !(x58 < x35) { break; }
			x59 = 1200u32.wrapping_add(16u32.wrapping_mul(x58));
			let mut t17: bool = ((x34.wrapping_add((x59.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() & 1u32) != 0u32;
			if t17 {
				t17 = id96bed067b0d0a27(l, lid0, live, x34, x35, x38, x58);
			}
			if t17 {
				(x34.wrapping_add((x59.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x34.wrapping_add((x59.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 2u32);
			}
			let t18 = x58;
			x58 = x58.wrapping_add(1u32);
		}
		x60 = 0u32;
		loop {
			if !(x60 < x35) { break; }
			x61 = 1200u32.wrapping_add(16u32.wrapping_mul(x60));
			let t19 = i7bf2f0baf37b246f(l, lid0, live, x34, x60);
			let mut t20: bool = t19;
			if t20 {
				t20 = i5964bd03f8a12d12(l, lid0, live, x34, x35, x38, x60);
			}
			if t20 {
				(x34.wrapping_add((x61.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x34.wrapping_add((x61.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 8u32);
			}
			let t21 = x60;
			x60 = x60.wrapping_add(1u32);
		}
		x62 = 0u32;
		loop {
			if !(x62 < x35) { break; }
			x63 = 1200u32.wrapping_add(16u32.wrapping_mul(x62));
			if (((((x34.wrapping_add((((x63).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) & (8u32))) != (0u32)) {
				(x34.wrapping_add((x63.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(9u32);
			}
			let t22 = x62;
			x62 = x62.wrapping_add(1u32);
		}
		x64 = 0u32;
		't23: loop {
			if !(x64 < x35) { break; }
			't24: {
				x65 = 1200u32.wrapping_add(16u32.wrapping_mul(x64));
				x66 = (x34.wrapping_add((x65 as u64) as usize) as *const u32).read_unaligned();
				x67 = (x34.wrapping_add((x65.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				if (((x34.wrapping_add((((x65).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
					break 't24;
				}
				x68 = iaf72914f51c62db3(l, lid0, live, x34, x35, x38, x64);
				x69 = 0u32;
				't25: loop {
					if !(x69 < x67) { break; }
					't26: {
						x70 = (x34.wrapping_add((x38.wrapping_add(4u32.wrapping_mul(x66.wrapping_add(x69))) as u64) as usize) as *const u32).read_unaligned();
						x71 = i68a0a3359dc84a1c(l, lid0, live, x34, x70);
						let mut t27: bool = x68;
						if t27 {
							t27 = x71 == 3u32;
						}
						if t27 {
							break 't26;
						}
						if ((x71) == (0u32)) {
							let t28 = x47;
							x47 = x47.wrapping_add(1u32);
						} else {
							if ((x71) == (1u32)) {
								let t29 = x48;
								x48 = x48.wrapping_add(1u32);
							} else {
								if ((x71) == (2u32)) {
									let t30 = x49;
									x49 = x49.wrapping_add(1u32);
								} else {
									let t31 = x50;
									x50 = x50.wrapping_add(1u32);
								}
							}
						}
						let mut t32: bool = x71 == 2u32;
						if t32 {
							t32 = i076f1104b8605280(l, lid0, live, x34, x35, x38, x70);
						}
						if t32 {
							let t33 = x51;
							x51 = x51.wrapping_add(1u32);
						}
					}
					let t34 = x69;
					x69 = x69.wrapping_add(1u32);
				}
			}
			let t35 = x64;
			x64 = x64.wrapping_add(1u32);
		}
		x72 = x39;
		x73 = x72.wrapping_add(4u32.wrapping_mul(x47));
		x74 = x73.wrapping_add(4u32.wrapping_mul(x48));
		x75 = x74.wrapping_add(4u32.wrapping_mul(x49));
		x76 = 0u32;
		x77 = 0u32;
		x78 = x51;
		x79 = 0u32;
		x80 = 0u32;
		x81 = 0u32;
		't36: loop {
			if !(x81 < x35) { break; }
			't37: {
				x82 = 1200u32.wrapping_add(16u32.wrapping_mul(x81));
				x83 = (x34.wrapping_add((x82 as u64) as usize) as *const u32).read_unaligned();
				x84 = (x34.wrapping_add((x82.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				x85 = (x34.wrapping_add((x82.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x85) != (0u32)) {
					let t38 = x40;
					x40 = x40.wrapping_add(1u32);
					let t39 = if09c85ed0ce7cbb5(l, lid0, live, t0.as_ptr(), x33_176, x81, 0u32);
					x86 = t39 as i32;
					let t40 = if09c85ed0ce7cbb5(l, lid0, live, t0.as_ptr(), x33_176, x81, 1u32);
					x87 = t40 as u32;
					let mut t41: bool = x42 == 0u32;
					if !t41 {
						t41 = x86 < x46;
					}
					let mut t42: bool = t41;
					if !t42 {
						let mut t43: bool = x86 == x46;
						if t43 {
							t43 = x87 < x43;
						}
						t42 = t43;
					}
					if t42 {
						x46 = x86;
						x43 = x87;
						x42 = x85;
					}
					break 't37;
				}
				x88 = iaf72914f51c62db3(l, lid0, live, x34, x35, x38, x81);
				x89 = 0u32;
				't44: loop {
					if !(x89 < x84) { break; }
					't45: {
						x90 = (x34.wrapping_add((x38.wrapping_add(4u32.wrapping_mul(x83.wrapping_add(x89))) as u64) as usize) as *const u32).read_unaligned();
						x91 = (x34.wrapping_add((x90.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
						x92 = x90.wrapping_add(48u32);
						x93 = i68a0a3359dc84a1c(l, lid0, live, x34, x90);
						let mut t46: bool = x88;
						if t46 {
							t46 = x93 == 3u32;
						}
						if t46 {
							break 't45;
						}
						x94 = (x34.wrapping_add((x90.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x95 = 4294967295u32;
						x96 = 0u32;
						loop {
							let mut t47: bool = x96 < 8u32;
							if t47 {
								t47 = x95 == 4294967295u32;
							}
							if !t47 { break; }
							let mut t48: bool = x94 != 0u32;
							if t48 {
								t48 = (x34.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(x96))) as u64) as usize) as *const u32).read_unaligned() == x94;
							}
							if t48 {
								x95 = x96;
							}
							let t49 = x96;
							x96 = x96.wrapping_add(1u32);
						}
						(x34.wrapping_add((x90.wrapping_add(44u32) as u64) as usize) as *mut u32).write_unaligned(x95);
						let mut t50: bool = x95 == 4294967295u32;
						if t50 {
							t50 = x93 == 0u32;
						}
						if t50 {
							let t51 = x45;
							x45 = x45.wrapping_add(1u32);
						}
						if (((x34.wrapping_add((((x90).wrapping_add(28u32)) as u64) as usize) as *const u32).read_unaligned()) > (x44)) {
							x44 = (x34.wrapping_add((x90.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						}
						if ((x93) == (0u32)) {
							let t52 = x76;
							x76 = x76.wrapping_add(1u32);
							(x34.wrapping_add((x72.wrapping_add(4u32.wrapping_mul(t52)) as u64) as usize) as *mut u32).write_unaligned(x83.wrapping_add(x89));
						} else {
							if ((x93) == (1u32)) {
								let t53 = x77;
								x77 = x77.wrapping_add(1u32);
								(x34.wrapping_add((x73.wrapping_add(4u32.wrapping_mul(t53)) as u64) as usize) as *mut u32).write_unaligned(x83.wrapping_add(x89));
							} else {
								let mut t54: bool = x93 == 2u32;
								if t54 {
									t54 = i076f1104b8605280(l, lid0, live, x34, x35, x38, x90);
								}
								if t54 {
									let t55 = x80;
									x80 = x80.wrapping_add(1u32);
									(x34.wrapping_add((x74.wrapping_add(4u32.wrapping_mul(t55)) as u64) as usize) as *mut u32).write_unaligned(x83.wrapping_add(x89));
								} else {
									if ((x93) == (2u32)) {
										let t56 = x78;
										x78 = x78.wrapping_add(1u32);
										(x34.wrapping_add((x74.wrapping_add(4u32.wrapping_mul(t56)) as u64) as usize) as *mut u32).write_unaligned(x83.wrapping_add(x89));
									} else {
										let t57 = x79;
										x79 = x79.wrapping_add(1u32);
										(x34.wrapping_add((x75.wrapping_add(4u32.wrapping_mul(t57)) as u64) as usize) as *mut u32).write_unaligned(x83.wrapping_add(x89));
									}
								}
							}
						}
						x97 = 0u32;
						loop {
							if !(x97 < x91) { break; }
							x98 = (x34.wrapping_add((x92 as u64) as usize) as *const u32).read_unaligned();
							x99 = (x34.wrapping_add((x92.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
							x100 = (x34.wrapping_add((x92.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
							x101 = (x34.wrapping_add((x92.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
							x102 = (x34.wrapping_add((x92.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
							let mut t58: bool = x98 != 5u32;
							if t58 {
								t58 = x98 != 7u32;
							}
							let mut t59: bool = t58;
							if t59 {
								t59 = (x101 & 255u32) == 255u32;
							}
							let mut t60: bool = t59;
							if t60 {
								t60 = x102 != 0u32;
							}
							let mut t61: bool = t60;
							if t61 {
								t61 = i764692aa7deb6730(l, lid0, live, x34, x36, x37, x99, x100 | x102.wrapping_shl(16u32 as u32));
							}
							if t61 {
								let t62 = x41;
								x41 = x41.wrapping_add(1u32);
							}
							x92 = x92.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x100))));
							let t63 = x97;
							x97 = x97.wrapping_add(1u32);
						}
						if x88 {
							(x34.wrapping_add((x92.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned((x34.wrapping_add((x92.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() | 16777216u32);
						}
					}
					let t64 = x89;
					x89 = x89.wrapping_add(1u32);
				}
			}
			let t65 = x81;
			x81 = x81.wrapping_add(1u32);
		}
		(x34.wrapping_add(476usize) as *mut u32).write_unaligned(x41);
		(x34.wrapping_add(460usize) as *mut u32).write_unaligned(x40);
		(x34.wrapping_add(496usize) as *mut u32).write_unaligned(x44);
		(x34.wrapping_add(500usize) as *mut u32).write_unaligned(x47);
		(x34.wrapping_add(504usize) as *mut u32).write_unaligned(x72);
		(x34.wrapping_add(512usize) as *mut u32).write_unaligned(x48);
		(x34.wrapping_add(516usize) as *mut u32).write_unaligned(x73);
		(x34.wrapping_add(520usize) as *mut u32).write_unaligned(x49);
		(x34.wrapping_add(524usize) as *mut u32).write_unaligned(x74);
		(x34.wrapping_add(528usize) as *mut u32).write_unaligned(x50);
		(x34.wrapping_add(532usize) as *mut u32).write_unaligned(x75);
		(x34.wrapping_add(508usize) as *mut u32).write_unaligned(x45);
		(x34.wrapping_add(536usize) as *mut u32).write_unaligned(x51);
		if ((x42) != (0u32)) {
			(x34.wrapping_add(464usize) as *mut u32).write_unaligned(x42);
			(x34.wrapping_add(468usize) as *mut i32).write_unaligned(x46);
			(x34.wrapping_add(472usize) as *mut u32).write_unaligned(x43);
		}
		(arg5.wrapping_add(102u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x34.wrapping_add(492usize) as *const u32).read_unaligned().wrapping_sub(320u32));
		if ((x40) != (0u32)) {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x42);
		}
	}
}

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6200950dba9e8724(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = ia27d8044cf8f2f02(l, lid0, live, x0b, x0i, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i1b30bbb68b8272f4(l, lid0, live, x0b, x0i);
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
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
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
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t19);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = id146557623b5511b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), t22[j]);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t20 = id572a969a14fa26b(l, lid0, t5, x0b, x0i, t19);
		}
		let t26 = words1(t2);
		stj_u32(t5, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t26[j] as usize * 80));
		let t27 = ix_on(t5, t2);
		let t28 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t27, 80);
		let t29: R<1>;
		let t30 = bits(&t5);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8);
				t32[j] = t34;
			}
			t29 = core::mem::transmute::<[u32; 8], R<1>>(t32);
		} else {
			t29 = ifffd04008e69d207(l, lid0, t5, x2);
		}
		let t35: R<1> = R([vaddq_u32(t28[0], t29[0])]);
		let t36 = words1(t2);
		stj_u32(t5, t35, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t36[j] as usize * 80));
		let t37 = x2 + splat64(344u64);
		let t38: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t39 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
		let t40 = words1(t2);
		stj_u32(t5, t39, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t40[j] as usize * 80));
		let t41 = x2 + splat64(348u64);
		let t42: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
		let t44 = words1(t2);
		stj_u32(t5, t43, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t44[j] as usize * 80));
		let t45 = x2 + splat64(344u64);
		let t46: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t47 = t45 + splat64(48u64);
		let t48: [usize; 8] = core::array::from_fn(|j| t46[j].wrapping_add(48u64 as u64 as usize));
		let t49 = words1(t2);
		stj_u64(t5, t47, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t49[j] as usize * 80));
		let t50 = splat64(0u64);
		let t51 = words1(t2);
		stj_u64(t5, t50, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t51[j] as usize * 80));
		let t52 = Z1;
		let t53 = words1(t2);
		stj_u32(t5, t52, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t53[j] as usize * 80));
		let t54 = core::mem::transmute::<R<1>, [u32; 8]>(t5);
		for j in 0..8 { if t54[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t55 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t56 = words1(t2);
		stj_u8(live, t55, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t56[j] as usize * 80));
		let t57 = x2 + splat64(336u64);
		let t58: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
		let t60 = x2 + t59;
		let t61 = words1(t2);
		stj_u64(live, t60, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t61[j] as usize * 80));
		let t62 = x2 + splat64(344u64);
		let t63: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t64 = ldj_u64(|j| (t63[j] as *const u8) as *const u8);
		let t65 = x2 + t64;
		let t66 = words1(t2);
		stj_u64(live, t65, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t66[j] as usize * 80));
		let t67 = x2 + splat64(352u64);
		let t68: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
		let t70 = x2 + t69;
		let t71 = words1(t2);
		stj_u64(live, t70, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t71[j] as usize * 80));
		let t72 = ix_on(live, t2);
		let t73 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t72, 80);
		let t74: R<1>;
		let t75 = bits(&live);
		if t75.count_ones() <= 2 {
			let t76 = core::mem::transmute::<R<2>, [u32; 16]>(t73);
			let mut t77 = [0u32; 8];
			let mut t78 = t75;
			while t78 != 0 {
				let j = t78.trailing_zeros() as usize;
				t78 &= t78 - 1;
				let t79 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8);
				t77[j] = t79;
			}
			t74 = core::mem::transmute::<[u32; 8], R<1>>(t77);
		} else {
			t74 = i802454d4e888592b(l, lid0, live, t73);
		}
		let t80 = words1(t2);
		stj_u32(live, t74, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t80[j] as usize * 80));
		let t81 = x2 + splat64(444u64);
		let t82: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t83 = ldj_u32(|j| (t82[j] as *const u8) as *const u8);
		let t84 = words1(t2);
		stj_u32(live, t83, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t84[j] as usize * 80));
		let t85 = ix_on(live, t2);
		let t86 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t85, 80);
		let t87 = Z1;
		let t88: R<1> = R([vcneq_u32(t86[0], t87[0])]);
		let t89 = x2 + splat64(392u64);
		let t90: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t91 = ldj_u64(|j| (t90[j] as *const u8) as *const u8);
		let t92 = ne64(t91, splat64(0u64));
		let t93: R<1> = R([vandq_u32(t88[0], t92[0])]);
		let mut t94 = Z2;
		let t95: R<1> = R([vandq_u32(live[0], t93[0])]);
		let t96: R<1> = R([vbicq_u32(live[0], t93[0])]);
		{
			let t97 = x2 + splat64(392u64);
			let t98: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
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
			let t105 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t106 = [0u32; 8];
			let mut t107 = t104;
			while t107 != 0 {
				let j = t107.trailing_zeros() as usize;
				t107 &= t107 - 1;
				let t108 = i49d7f23fe7ab4cee(l, lid0, splat(u32::MAX), ((t105[8 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8);
				t106[j] = t108;
			}
			t103 = core::mem::transmute::<[u32; 8], R<1>>(t106);
		} else {
			t103 = ia5a45f169e9f013d(l, lid0, live, x2);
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
		let t127: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t128 = ldj_u32(|j| (t127[j] as *const u8) as *const u8);
		let t129 = words1(t2);
		stj_u32(live, t128, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t129[j] as usize * 80));
		let t130 = x2 + splat64(436u64);
		let t131: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t132 = ldj_u32(|j| (t131[j] as *const u8) as *const u8);
		let t133 = words1(t2);
		stj_u32(live, t132, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t133[j] as usize * 80));
		let t134 = x2 + splat64(432u64);
		let t135: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t136 = t134 + splat64(48u64);
		let t137: [usize; 8] = core::array::from_fn(|j| t135[j].wrapping_add(48u64 as u64 as usize));
		let t138 = words1(t2);
		stj_u64(live, t136, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t138[j] as usize * 80));
		let t139 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t139[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_encsum_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i627a098693eb8872(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_96: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = if9ee2fac816f33cf(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_96 = (t5.as_ptr().wrapping_add(96) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_96).wrapping_mul(6u32);
	}
	res = t7;
	return res;
}

/// `order_fences_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i628ca8adf665cd24(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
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
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ie964d78e19bc1127(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ie964d78e19bc1127(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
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

/// `delta_below`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62d8bbccd25488cd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(64usize) as *const u32).read_unaligned() == 809911634u32;
	if t0 {
		t0 = (x0.wrapping_add(68usize) as *const u32).read_unaligned() > 0u32;
	}
	let t1: u32;
	if t0 {
		t1 = (x0.wrapping_add(72usize) as *const u32).read_unaligned();
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `sk_atomic_register`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i630049af1f97ec51(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!3u32);
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = splat64(x0.wrapping_add(80usize) as usize as u64) + cat_w(t2, Z1);
	x3 = cat_w(lo(t3), hi(t3));
	let t4 = addrs_w(x3, live);
	let t5 = splat(3u32);
	let t6: R<1> = R([vandq_u32(x1[0], t5[0])]);
	let t7 = splat(8u32);
	x4 = R([vmulq_u32(t7[0], t6[0])]);
	x5 = ldj_u32(|j| (t4[j] as *const u8) as *const u8);
	let mut t8 = live;
	loop {
		let t9 = splat(if true { u32::MAX } else { 0 });
		t8 = R([vandq_u32(t8[0], t9[0])]);
		if !any(&t8) { break; }
		let t10: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31)))))]);
		let t11 = splat(255u32);
		let t12: R<1> = R([vandq_u32(t10[0], t11[0])]);
		let t13: R<1> = R([vcgeq_u32(t12[0], x2[0])]);
		let t14: R<1> = R([vandq_u32(t8[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t15: R<1> = R([vandq_u32(t8[0], live[0])]);
		if any(&t15) {
			let t16: R<1> = R([vshlq_u32(t11[0], vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31))))]);
			let t17: R<1> = R([vmvnq_u32(t16[0])]);
			let t18: R<1> = R([vandq_u32(x5[0], t17[0])]);
			let t19: R<1> = R([vshlq_u32(x2[0], vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31))))]);
			let t20: R<1> = R([vorrq_u32(t18[0], t19[0])]);
			x6 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t15)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x3)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t20)))));
			let t21: R<1> = R([vceqq_u32(x6[0], x5[0])]);
			let t22: R<1> = R([vandq_u32(t15[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			let t23: R<1> = R([vandq_u32(t15[0], live[0])]);
			if any(&t23) {
				x5 = x6;
			}
		}
		let t24: R<1> = R([vandq_u32(t8[0], live[0])]);
		t8 = R([vandq_u32(t8[0], live[0])]);
	}
}

/// `parts_seal`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i632f9fa951dc0a1a(l: &Launch, lid0: u32, x0: *const u8, mut x1: R<1>, x2: u32, x3: u32, shared: *const u8) -> R<1> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x19, mut x20_0, mut x20_4] = [Z1; 10];
	let [mut x13, mut x14, mut x18] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = ia77ac9bf92052f0c(l, lid0, splat(u32::MAX), x1, x2, shared);
	x1 = splat(t0);
	let t1 = splat(1u32);
	x5 = t1;
	let mut t2 = live;
	loop {
		let t3: R<1> = R([vcltq_u32(x5[0], x1[0])]);
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = bits(&t2);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut x1_j: u32 = t6[j];
				let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut x5_j: u32 = t7[j];
				loop {
					if !(x5_j < x1_j) { break; }
					x5_j = x5_j.wrapping_shl(1u32 as u32);
				}
				let mut t8 = words1(x5);
				t8[j] = x5_j as u32;
				x5 = regs1(t8);
			}
			break;
		}
		let t9: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32((1u32 & 31) as i32))]);
		x5 = R([vbslq_u32(t2[0], t9[0], x5[0])]);
	}
	x6 = 2u32;
	let mut t10 = live;
	loop {
		let t11 = splat(x6);
		let t12: R<1> = R([vcleq_u32(t11[0], x5[0])]);
		t10 = R([vandq_u32(t10[0], t12[0])]);
		if !any(&t10) { break; }
		let mut t13 = Z1;
		x7 = x6.wrapping_shr(1u32 as u32);
		't14: loop {
			if !(x7 > 0u32) { break; }
			let t15 = iota(x2);
			x8 = R([vbslq_u32(t10[0], t15[0], x8[0])]);
			let mut t16 = t10;
			loop {
				let t17: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32(-1))]);
				let t18: R<1> = R([vcltq_u32(x8[0], t17[0])]);
				t16 = R([vandq_u32(t16[0], t18[0])]);
				if !any(&t16) { break; }
				let mut t19 = Z1;
				let t20 = splat(x7);
				let mut t21x = [0u32; 8];
				let mut t21y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(8 * r), t20[r]); }
				for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_div(t21y[j] as u32).unwrap_or(0) as u32; }
				x9 = R([vld1q_u32(t21x.as_ptr().add(0))]);
				let t22 = splat(x7);
				let mut t23x = [0u32; 8];
				let mut t23y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t23x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t23y.as_mut_ptr().add(8 * r), t22[r]); }
				for j in 0..8 { t23x[j] = (t23x[j] as u32).checked_rem(t23y[j] as u32).unwrap_or(0) as u32; }
				x10 = R([vld1q_u32(t23x.as_ptr().add(0))]);
				let t24: R<1>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t25 = splat(x6);
					let t26: R<1> = R([vmulq_u32(x9[0], t25[0])]);
					t24 = R([vaddq_u32(t26[0], x10[0])]);
				} else {
					let t27 = splat(2u32);
					let t28: R<1> = R([vmulq_u32(x9[0], t27[0])]);
					let t29 = splat(x7);
					let t30: R<1> = R([vmulq_u32(t28[0], t29[0])]);
					t24 = R([vaddq_u32(t30[0], x10[0])]);
				}
				x11 = t24;
				let t31: R<1>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t32 = splat(x6);
					let t33: R<1> = R([vmulq_u32(x9[0], t32[0])]);
					let t34 = splat(x6);
					let t35: R<1> = R([vaddq_u32(t33[0], t34[0])]);
					let t36: R<1> = R([vsubq_u32(t35[0], t1[0])]);
					t31 = R([vsubq_u32(t36[0], x10[0])]);
				} else {
					let t37 = splat(x7);
					t31 = R([vaddq_u32(x11[0], t37[0])]);
				}
				x12 = t31;
				let t38: R<1> = R([vcgeq_u32(x12[0], x1[0])]);
				let t39: R<1> = R([vandq_u32(t16[0], t38[0])]);
				if any(&t39) {
					t19 = R([vorrq_u32(t19[0], t39[0])]);
				}
				let t40: R<1> = R([vbicq_u32(vandq_u32(t16[0], live[0]), t19[0])]);
				if any(&t40) {
					let t41 = splat(8u32);
					let t42: R<1> = R([vmulq_u32(t41[0], x11[0])]);
					let t43 = splat(336u32);
					let t44: R<1> = R([vaddq_u32(t43[0], t42[0])]);
					let t45 = ix_on(t40, t44);
					x13 = ld_u64(x0 as *const u8, t45, 1);
					let t46: R<1> = R([vmulq_u32(t41[0], x12[0])]);
					let t47: R<1> = R([vaddq_u32(t43[0], t46[0])]);
					let t48 = ix_on(t40, t47);
					x14 = ld_u64(x0 as *const u8, t48, 1);
					let t49 = lt64s(x14, x13);
					let t50: R<1> = R([vandq_u32(t40[0], t49[0])]);
					{
						let t51: R<1> = R([vmulq_u32(t41[0], x11[0])]);
						let t52: R<1> = R([vaddq_u32(t43[0], t51[0])]);
						let t53 = words1(t52);
						stj_u64(t50, x14, |j| (x0 as *mut u8).add(t53[j] as usize * 1));
						let t54: R<1> = R([vmulq_u32(t41[0], x12[0])]);
						let t55: R<1> = R([vaddq_u32(t43[0], t54[0])]);
						let t56 = words1(t55);
						stj_u64(t50, x13, |j| (x0 as *mut u8).add(t56[j] as usize * 1));
					}
				}
				let t57: R<1> = R([vandq_u32(t16[0], live[0])]);
				let t58 = splat(x3);
				let t59: R<1> = R([vaddq_u32(x8[0], t58[0])]);
				x8 = R([vbslq_u32(t57[0], t59[0], x8[0])]);
			}
			i1524a186ede64168(l, lid0, t10);
			x7 = x7.wrapping_shr(1u32 as u32);
		}
		let t60: R<1> = R([vandq_u32(t10[0], live[0])]);
		x6 = x6.wrapping_shl(1u32 as u32);
	}
	let t61 = Z1;
	x15 = t61;
	x16 = 0u32;
	let mut t62 = live;
	loop {
		let t63 = splat(x16);
		let t64: R<1> = R([vcltq_u32(t63[0], x1[0])]);
		t62 = R([vandq_u32(t62[0], t64[0])]);
		if !any(&t62) { break; }
		x17 = x2.wrapping_add(x16);
		let t65 = iota(x17);
		let t66: R<1> = R([vcltq_u32(t65[0], x1[0])]);
		let mut t67 = Z2;
		let t68: R<1> = R([vandq_u32(t62[0], t66[0])]);
		let t69: R<1> = R([vbicq_u32(t62[0], t66[0])]);
		if any(&t68) {
			let t70: R<2>;
			if (8u32) == 8u32 && ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
				let t71 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t72 = vld2q_u32((t71 as *const u32).add(0));
				t70 = R([t72.0, t72.1]);
			} else {
				let mut t73 = Z2;
				if ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
					let t74 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
					let t75 = (8u32 as usize) * 1;
					t73 = ldj_u64(|j| t74.add(j * t75) as *const u8);
				} else {
					let t76: R<1> = R([vmlaq_u32(vdupq_n_u32(x17.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
					let t77 = ix_on(t68, t76);
					t73 = ld_u64(x0 as *const u8, t77, 1);
				}
				t70 = t73;
			}
			t67 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t70[r], t67[r])));
		}
		{
			let t78 = splat64(0i64 as u64);
			t67 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t78[r], t67[r])));
		}
		x18 = t67;
		let t79: R<1> = R([vcltq_u32(t65[0], x1[0])]);
		let t80: R<2>;
		if (8u32) == 8u32 && ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
			let t81 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t82 = vld2q_u32((t81 as *const u32).add(0));
			t80 = R([t82.0, t82.1]);
		} else {
			let mut t83 = Z2;
			if ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
				let t84 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t85 = (8u32 as usize) * 1;
				t83 = ldj_u64(|j| t84.add(j * t85) as *const u8);
			} else {
				let t86: R<1> = R([vmlaq_u32(vdupq_n_u32(x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
				let t87 = ix_on(t62, t86);
				t83 = ld_u64(x0 as *const u8, t87, 1);
			}
			t80 = t83;
		}
		let t88 = ne64(t80, x18);
		let t89: R<1> = R([vceqq_u32(t65[0], t61[0])]);
		let t90: R<1> = R([vorrq_u32(t89[0], t88[0])]);
		x19 = R([vandq_u32(t79[0], t90[0])]);
		let mut t91 = Z1;
		let t92: R<1> = R([vandq_u32(t62[0], x19[0])]);
		let t93: R<1> = R([vbicq_u32(t62[0], x19[0])]);
		{
			t91 = R([vbslq_u32(t92[0], t1[0], t91[0])]);
		}
		{
			t91 = R([vbslq_u32(t93[0], t61[0], t91[0])]);
		}
		let t94 = i396f151a39512bc3(l, lid0, t62, t91, x2, x3, shared);
		let t95 = iota(0u32);
		let t96 = ix_on(t62, t95);
		x20_0 = ld_u32((t94.as_ptr() as *const u8) as *const u8, t96, 8);
		let t97 = ix_on(t62, t95);
		x20_4 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8, t97, 8);
		i1524a186ede64168(l, lid0, t62);
		let t98: R<1> = R([vandq_u32(t62[0], x19[0])]);
		{
			let t99: R<1> = R([vaddq_u32(x15[0], x20_0[0])]);
			let t100 = splat(8u32);
			let t101: R<1> = R([vmulq_u32(t100[0], t99[0])]);
			let t102 = splat(336u32);
			let t103: R<1> = R([vaddq_u32(t102[0], t101[0])]);
			let t104 = words1(t103);
			stj_u64(t98, x18, |j| (x0 as *mut u8).add(t104[j] as usize * 1));
		}
		let t105: R<1> = R([vaddq_u32(x15[0], x20_4[0])]);
		x15 = R([vbslq_u32(t62[0], t105[0], x15[0])]);
		i1524a186ede64168(l, lid0, t62);
		let t106: R<1> = R([vandq_u32(t62[0], live[0])]);
		x16 = x16.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
	} else {
		let t107 = iota(x2);
		let t108: R<1> = R([vceqq_u32(t107[0], t61[0])]);
		let t109: R<1> = R([vandq_u32(live[0], t108[0])]);
		{
			let t110 = splat(8u32);
			let t111: R<1> = R([vmulq_u32(t110[0], x15[0])]);
			let t112 = splat(16u32);
			let t113: R<1> = R([vaddq_u32(t112[0], t111[0])]);
			let t114 = core::mem::transmute::<R<1>, [u32; 8]>(t113);
			let t115 = bits(&t109);
			if t115 != 0 { let j = 31 - t115.leading_zeros() as usize; (x0.wrapping_add(320usize) as *mut u64).write_unaligned((t114[j] as usize).wrapping_mul(1) as u64); }
			let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
			let t117 = bits(&t109);
			if t117 != 0 { let j = 31 - t117.leading_zeros() as usize; (x0.wrapping_add(328usize) as *mut u64).write_unaligned((t116[j] as usize).wrapping_mul(1) as u64); }
		}
	}
	res = x15;
	return res;
}

/// `i128_lt`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `clif_tape_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i633f8e133623fbd8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if (((x1.wrapping_add(((((12u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (17u32)) {
		res = i76a79bcc63c89a48(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	let t0 = ibd577a792169083e(l, lid0, live, x0, x1, x2, x3);
	res = splat(t0);
	return res;
}

/// `house_hash_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63700595637b8e59(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x37 = [[0u8; 32]; 8];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x39: u32 = 0;
	let mut x40: *const u8 = core::ptr::null();
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let [mut x35, mut x36, mut x38] = [Z1; 3];
	let mut x34 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		x33 = ib2a327c842ce48e3(l, lid0, live, arg1, t0.as_ptr(), arg2);
		let t12 = idb16c44b2d552bb4(l, lid0, live, x33);
		let t13 = splat(t12);
		let t14: R<1> = R([vcgeq_u32(t1[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t16 = splat64(x33 as usize as u64);
			let t17 = Z1;
			let t18 = ida10d64194e4ab8c(l, lid0, live, t16, t1, t17);
			let t19: R<1> = R([t18[0]]);
			x34 = ice66b0c7e9b39d53(l, lid0, live, t0.as_ptr(), t19);
			let t20 = addrs_w(x34, live);
			let t21 = splat64(x33 as usize as u64);
			let t22 = splat(1u32);
			let t23 = ida10d64194e4ab8c(l, lid0, live, t21, t1, t22);
			x35 = R([t23[0]]);
			let t24 = splat64(x33 as usize as u64);
			let t25 = splat(2u32);
			let t26 = ida10d64194e4ab8c(l, lid0, live, t24, t1, t25);
			x36 = R([t26[0]]);
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t27[j] != 0 { core::ptr::write_bytes(((x37.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
			let t28 = splat(1779033703u32);
			let t29 = iota(0u32);
			let t30 = words1(t29);
			stj_u32(live, t28, |j| ((x37.as_mut_ptr() as *const u8) as *mut u8).add(t30[j] as usize * 32));
			let t31 = splat(3144134277u32);
			let t32 = words1(t29);
			stj_u32(live, t31, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t32[j] as usize * 32));
			let t33 = splat(1013904242u32);
			let t34 = words1(t29);
			stj_u32(live, t33, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t34[j] as usize * 32));
			let t35 = splat(2773480762u32);
			let t36 = words1(t29);
			stj_u32(live, t35, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t36[j] as usize * 32));
			let t37 = splat(1359893119u32);
			let t38 = words1(t29);
			stj_u32(live, t37, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t38[j] as usize * 32));
			let t39 = splat(2600822924u32);
			let t40 = words1(t29);
			stj_u32(live, t39, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t40[j] as usize * 32));
			let t41 = splat(528734635u32);
			let t42 = words1(t29);
			stj_u32(live, t41, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t42[j] as usize * 32));
			let t43 = splat(1541459225u32);
			let t44 = words1(t29);
			stj_u32(live, t43, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t44[j] as usize * 32));
			let t45 = splat(9u32);
			let t46: R<1> = R([vaddq_u32(x36[0], t45[0])]);
			let t47 = splat(63u32);
			let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
			x38 = R([vshlq_u32(t48[0], vdupq_n_s32(-6))]);
			x39 = 0u32;
			let mut t49 = live;
			loop {
				let t50 = splat(x39);
				let t51: R<1> = R([vcltq_u32(t50[0], x38[0])]);
				t49 = R([vandq_u32(t49[0], t51[0])]);
				if !any(&t49) { break; }
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<2>, [u32; 16]>(x34);
					let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x35);
					let t55 = core::mem::transmute::<R<1>, [u32; 8]>(x36);
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57: *const u8 = ((x37.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						i59dc9adfdeb03ac8(l, lid0, t57, ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], t55[j], x39);
					}
				} else {
					ieac529df256aa0ed(l, lid0, t49, x37.as_mut_ptr() as *const u8, 0u32, x34, x35, x36, x39);
				}
				let t58: R<1> = R([vandq_u32(t49[0], live[0])]);
				let t59 = x39;
				x39 = x39.wrapping_add(1u32);
			}
			x40 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x41 = 0u32;
			loop {
				if !(x41 < 8u32) { break; }
				x42 = 0u32;
				loop {
					if !(x42 < 4u32) { break; }
					let t60 = ix_on(live, t29);
					let t61 = ld_u32((x37.as_mut_ptr() as *const u8).wrapping_add((x41 as u64).wrapping_mul(4u64) as usize) as *const u8, t60, 32);
					let t62: R<1> = R([vshlq_u32(t61[0], vnegq_s32(vdupq_n_s32((24u32.wrapping_sub(8u32.wrapping_mul(x42)) & 31) as i32)))]);
					let t63: R<1> = R([vandq_u32(t62[0], vdupq_n_u32(255))]);
					let t64: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(4u32.wrapping_mul(x41)).wrapping_add(x42)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
					let t65 = words1(t64);
					stj_u8(live, t63, |j| (x40 as *mut u8).add(t65[j] as usize * 1));
					let t66 = x42;
					x42 = x42.wrapping_add(1u32);
				}
				let t67 = x41;
				x41 = x41.wrapping_add(1u32);
			}
		}
	}
}

/// `by_pos`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i637dd65f1a4ff2c3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vaddq_u32(t0[0], x1[0])]);
	let t2 = iota(x2.wrapping_add(a0));
	res = i832e4217725e220e(l, lid0, live, x0, t1, t2);
	return res;
}

/// `wave_join_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i638687f68fc82be6(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x35, mut x37] = [Z1; 2];
	let mut x39 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(x34 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i5eb6b67aede8ef98(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		x35 = ld_u32(x34 as *const u8, t15, 1);
		x36 = (arg2 as *const u32).read_unaligned();
		let t16: R<1> = R([vshlq_u32(x35[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(2u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x37 = idaeb36ce825586b0(l, lid0, live, x33, t20, x34, x32, x36, 2u32);
			let t21 = splat(4294967295u32);
			let t22: R<1> = R([vceqq_u32(x37[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
			{
				live = R([vbicq_u32(live[0], t23[0])]);
			}
			if any(&live) {
				let t24 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = i556270d6317fc0ac(l, lid0, live, arg1, t24, t25, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
				let t27 = ic0ad279904dc9dec(l, lid0, live, x33, x34, x32, x36);
				let mut t28 = Z2;
				let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
				if any(&t29) {
					let t31: R<2>;
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 16];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t36: u64 = t35 as usize as u64;
							t33[j] = t36 as u32;
							t33[8 + j] = (t36 >> 32) as u32;
						}
						t31 = core::mem::transmute::<[u32; 16], R<2>>(t33);
					} else {
						let t37 = i3263a9b19f7c8ac8(l, lid0, t29, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t31 = splat64(t37 as usize as u64);
					}
					t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t31[r], t28[r])));
				}
				if any(&t30) {
					let t38: R<2>;
					let t39 = bits(&t30);
					if t39.count_ones() <= 2 {
						let mut t40 = [0u32; 16];
						let mut t41 = t39;
						while t41 != 0 {
							let j = t41.trailing_zeros() as usize;
							t41 &= t41 - 1;
							let t42 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t43: u64 = t42 as usize as u64;
							t40[j] = t43 as u32;
							t40[8 + j] = (t43 >> 32) as u32;
						}
						t38 = core::mem::transmute::<[u32; 16], R<2>>(t40);
					} else {
						let t44 = i3263a9b19f7c8ac8(l, lid0, t30, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t38 = splat64(t44 as usize as u64);
					}
					t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t38[r], t28[r])));
				}
				x39 = t28;
				let t45 = addrs_w(x39, live);
				let t46 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = splat(268435455u32);
				let t51: R<1> = R([vandq_u32(x35[0], t50[0])]);
				let t52 = id324458d034641ef(l, lid0, live, t0.as_ptr(), x33, t46, t47, t48, t49, t26.as_ptr(), x34, x32, x37, 2u32, x39, t51);
			}
		}
	}
}

/// `clif_f17_start_stated`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63be8aea3b979dfb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	x4 = i766c683189b45e5c(l, lid0, live, x0, x1, x2, x3);
	x5 = x4.wrapping_shr(32u64 as u32) as u32;
	x6 = x4 as u32;
	let t0 = ::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32)).0;
	x7 = splat(t0 as u32);
	x8 = 1u32;
	loop {
		if !(x8 <= x6) { break; }
		let t1 = ib33c62801bdb0a78(l, lid0, live, x0, x1, x2, x5, x8, 1u32, 2u32, x3.wrapping_sub(x6).wrapping_add(x8));
		x7 = R([vaddq_u32(x7[0], t1[0])]);
		let t2 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	res = x7;
	return res;
}

/// `rr_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63e2123fb9d50f0d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i851499a502989f16(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t7 = [0u32; 8];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = id70b97d5375cfee0(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			t3 = i52a229a605005420(l, lid0, t0, x0, x3);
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
			let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t19 = [0u32; 8];
			let mut t20 = t15;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i6cb25a3f2e983bcf(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t19);
		} else {
			t14 = i4b018fc862dce8d0(l, lid0, t13, x0, x1, x3);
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

/// `clif_f17_start_stated`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63ed8832dd160369(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	x4 = icb2a635dc5882451(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t0 = shr64(x4, 32u64 as u32);
	x5 = R([t0[0]]);
	x6 = R([x4[0]]);
	let t1 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x7 = R([t1[0]]);
	x8 = 1u32;
	let mut t2 = live;
	loop {
		let t3 = splat(x8);
		let t4: R<1> = R([vcleq_u32(t3[0], x6[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let t5: R<1> = R([vsubq_u32(x3[0], x6[0])]);
		let t6 = splat(x8);
		let t7: R<1> = R([vaddq_u32(t5[0], t6[0])]);
		let t8 = splat(x8);
		let t9 = id3cc235fcbcc17a6(l, lid0, t2, x0, &mut (*x1), x2, x5, t8, 1u32, 2u32, t7);
		let t10: R<1> = R([vaddq_u32(x7[0], t9[0])]);
		x7 = R([vbslq_u32(t2[0], t10[0], x7[0])]);
		let t11: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t12 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	res = x7;
	return res;
}

/// `text_ok`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6439ac96e9f349cf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let mut t0 = live;
	loop {
		let t1 = ia015ddc226c7acde(l, lid0, t0, x0, &mut x1, &mut x2);
		x3 = t1;
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t3[0])]);
		if !any(&t0) { break; }
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		{
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t6[0], t7[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i643a5289eeffed96(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z1; 4];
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
		let t3 = i5d06dee2753a6eb7(l, lid0, t0, x0b, x0i, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8: R<1> = R([vcgeq_u32(x2[0], x4_44[0])]);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10: R<1> = R([vcltq_u32(x2[0], x4_48[0])]);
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
			x3 = x4_52;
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

/// `ch_reaches`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `replace_rows_replace_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64934b55b7b973d0(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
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
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i90b7b4e4cfcb64c5(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i90b7b4e4cfcb64c5(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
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

/// `enc_min`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `consolidate_xpasses_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64bec85f128e4db9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = idd89a2e4db34e5d8(l, lid0, live, t0.as_ptr());
		let t8 = idd89a2e4db34e5d8(l, lid0, live, t0.as_ptr());
		let t9 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t10: u32 = (t7.as_ptr() as *const u32).read_unaligned().wrapping_add((t8.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t9);
		let t11 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t10);
		t4 = t6.wrapping_add(t11);
	}
	res = t4;
	return res;
}

