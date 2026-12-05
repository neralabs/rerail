//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `order_fences_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bf1688f312ede41(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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

/// `ch_item_live`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bf2f0baf37b246f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x1)).wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == 0u32;
	if t0 {
		t0 = (x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x1)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() > 0u32;
	}
	res = t0;
	return res;
}

/// `st_rel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c06c1558ed043dc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	res = lda_u32(t3, live);
	return res;
}

/// `square_map_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c0a68f1fd533348(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
							let t25 = i74c453f23da0e8d2(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i74c453f23da0e8d2(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `semi_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c0cae21df359329(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg2: *const u8, x2: bool, x3: R<1>, x4: &mut R<1>) -> R<1> {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [Z1; 4];
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iba981afb3b278e7a(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = i4ecaf2ebb6448d25(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32;
	let t2 = splat(x5_0);
	x8 = ieff5e8a0a2c4f1fc(l, lid0, live, x0, t2, x3);
	let t3 = splat(x5_4);
	x9 = ieff5e8a0a2c4f1fc(l, lid0, live, x0, t3, x3);
	let t4: R<1> = R([vmvnq_u32(x9[0])]);
	let t5: R<1> = R([vandq_u32(x8[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t6[0], t7[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
		let mut t8 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t9 = splat(x5_0);
			let t10 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t11 = i656c3864ab04c6d7(l, lid0, t6, x0, t9, x3, t10);
			let t12 = id296d3560469887c(l, lid0, t6, x0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t11);
			let t13: R<1> = R([vshrq_n_u32::<31>(t12[0])]);
			let t14 = splat((x7 as i32) as u32);
			t8 = R([vcneq_u32(t13[0], t14[0])]);
		}
		let mut t15 = Z1;
		let t16: R<1> = R([vandq_u32(t6[0], t8[0])]);
		let t17: R<1> = R([vbicq_u32(t6[0], t8[0])]);
		{
			let t18 = splat((-1i32) as u32);
			t15 = R([vbslq_u32(t16[0], t18[0], t15[0])]);
		}
		{
			let t19 = splat(0i32 as u32);
			t15 = R([vbslq_u32(t17[0], t19[0], t15[0])]);
		}
		res = R([vbslq_u32(t6[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t20: R<1> = R([vmvnq_u32(x8[0])]);
		let t21: R<1> = R([vandq_u32(x9[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			let t23 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t22[0], t23[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
			let mut t24 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t25 = splat(x5_4);
				let t26 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t27 = i656c3864ab04c6d7(l, lid0, t22, x0, t25, x3, t26);
				let t28 = id296d3560469887c(l, lid0, t22, x0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t27);
				let t29: R<1> = R([vshrq_n_u32::<31>(t28[0])]);
				let t30 = splat((x7 as i32) as u32);
				t24 = R([vcneq_u32(t29[0], t30[0])]);
			}
			let mut t31 = Z1;
			let t32: R<1> = R([vandq_u32(t22[0], t24[0])]);
			let t33: R<1> = R([vbicq_u32(t22[0], t24[0])]);
			{
				let t34 = splat(1i32 as u32);
				t31 = R([vbslq_u32(t32[0], t34[0], t31[0])]);
			}
			{
				let t35 = splat(0i32 as u32);
				t31 = R([vbslq_u32(t33[0], t35[0], t31[0])]);
			}
			res = R([vbslq_u32(t22[0], t31[0], res[0])]);
			live = R([vbicq_u32(live[0], t22[0])]);
		}
		if any(&live) {
			let t36: R<1> = R([vmvnq_u32(x8[0])]);
			let t37 = splat(if !x2 { u32::MAX } else { 0 });
			let t38: R<1> = R([vorrq_u32(t36[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
			{
				let t40 = splat(0i32 as u32);
				res = R([vbslq_u32(t39[0], t40[0], res[0])]);
				live = R([vbicq_u32(live[0], t39[0])]);
			}
			if any(&live) {
				let t41 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t41[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
				let t42 = splat(x5_4);
				let t43 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = i656c3864ab04c6d7(l, lid0, live, x0, t42, x3, t43);
				x11 = id296d3560469887c(l, lid0, live, x0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = id296d3560469887c(l, lid0, live, x0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t44: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
				let t45: R<1> = R([vshrq_n_u32::<31>(x11[0])]);
				let t46: R<1> = R([vceqq_u32(t44[0], t45[0])]);
				let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
				{
					let t48 = splat(0i32 as u32);
					res = R([vbslq_u32(t47[0], t48[0], res[0])]);
					live = R([vbicq_u32(live[0], t47[0])]);
				}
				if any(&live) {
					let t49: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
					let t50 = splat((x7 as i32) as u32);
					let t51: R<1> = R([vcneq_u32(t49[0], t50[0])]);
					let mut t52 = Z1;
					let t53: R<1> = R([vandq_u32(live[0], t51[0])]);
					let t54: R<1> = R([vbicq_u32(live[0], t51[0])]);
					{
						let t55 = splat(1i32 as u32);
						t52 = R([vbslq_u32(t53[0], t55[0], t52[0])]);
					}
					{
						let t56 = splat((-1i32) as u32);
						t52 = R([vbslq_u32(t54[0], t56[0], t52[0])]);
					}
					res = R([vbslq_u32(live[0], t52[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `ix_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c14a0f7f43b1413(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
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
			let t14 = id1011407fb6a8a2f(l, lid0, t12, x0b, x0i, x6, t0);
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

/// `clif_f17_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c2a3cbd360c7704(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = i2d5a0ddb69daaaa8(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t0 = icaa9715c5e752f62(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t1 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x4)))));
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(*((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 1) as *mut R<1>))))));
	return res;
}

/// `runs_keys`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c3f3de696de4968(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(616usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `state_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c46ddbd69f3f6be(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i643a5289eeffed96(l, lid0, live, x0b, x0i, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = i5d06dee2753a6eb7(l, lid0, t2, x0b, x0i, x3);
		let t5 = i46dcaa792f0f91fa(l, lid0, t2, x0b, x0i, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = R([vbslq_u32(t2[0], t5[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `rl_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c5854f00846a4b7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i5fc9e3d704c246fd(l, lid0, live, x0, x1, 5u32);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		res = R([vbslq_u32(t3[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = Z1;
		let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
		let mut t6 = Z1;
		let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
		let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
		{
			t6 = R([vbslq_u32(t7[0], t4[0], t6[0])]);
		}
		{
			let t9: R<1> = R([vceqq_u32(x2[0], t1[0])]);
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t8[0], t9[0])]);
			let t12: R<1> = R([vbicq_u32(t8[0], t9[0])]);
			{
				t10 = R([vbslq_u32(t11[0], t1[0], t10[0])]);
			}
			{
				let t13 = splat(4294967295u32);
				t10 = R([vbslq_u32(t12[0], t13[0], t10[0])]);
			}
			t6 = R([vbslq_u32(t8[0], t10[0], t6[0])]);
		}
		res = R([vbslq_u32(live[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `text_utf8`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d881ea48724f194(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: &mut R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t2[0], x0[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t3 = splat(1u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5: R<1> = R([vcltq_u32(x0[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		if any(&t6) {
			let t7: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
			let t8 = splat(192u32);
			let t9: R<1> = R([vorrq_u32(t8[0], t7[0])]);
			let t10 = splat(63u32);
			let t11: R<1> = R([vandq_u32(x0[0], t10[0])]);
			let t12: R<1> = R([vorrq_u32(t0[0], t11[0])]);
			let t13: R<1> = R([vshlq_u32(t12[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t14: R<1> = R([vorrq_u32(t9[0], t13[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t6[0], t14[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t15 = splat(2u32);
			res = R([vbslq_u32(t6[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17: R<1> = R([vcltq_u32(x0[0], t16[0])]);
			let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
			if any(&t18) {
				let t19: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t20 = splat(224u32);
				let t21: R<1> = R([vorrq_u32(t20[0], t19[0])]);
				let t22: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t23 = splat(63u32);
				let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
				let t25: R<1> = R([vorrq_u32(t0[0], t24[0])]);
				let t26: R<1> = R([vshlq_u32(t25[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t27: R<1> = R([vorrq_u32(t21[0], t26[0])]);
				let t28: R<1> = R([vandq_u32(x0[0], t23[0])]);
				let t29: R<1> = R([vorrq_u32(t0[0], t28[0])]);
				let t30: R<1> = R([vshlq_u32(t29[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t31: R<1> = R([vorrq_u32(t27[0], t30[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t18[0], t31[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t32 = splat(3u32);
				res = R([vbslq_u32(t18[0], t32[0], res[0])]);
				live = R([vbicq_u32(live[0], t18[0])]);
			}
			if any(&live) {
				let t33: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
				let t34 = splat(240u32);
				let t35: R<1> = R([vorrq_u32(t34[0], t33[0])]);
				let t36: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t37 = splat(63u32);
				let t38: R<1> = R([vandq_u32(t36[0], t37[0])]);
				let t39: R<1> = R([vorrq_u32(t0[0], t38[0])]);
				let t40: R<1> = R([vshlq_u32(t39[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t41: R<1> = R([vorrq_u32(t35[0], t40[0])]);
				let t42: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t43: R<1> = R([vandq_u32(t42[0], t37[0])]);
				let t44: R<1> = R([vorrq_u32(t0[0], t43[0])]);
				let t45: R<1> = R([vshlq_u32(t44[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t46: R<1> = R([vorrq_u32(t41[0], t45[0])]);
				let t47: R<1> = R([vandq_u32(x0[0], t37[0])]);
				let t48: R<1> = R([vorrq_u32(t0[0], t47[0])]);
				let t49: R<1> = R([vshlq_u32(t48[0], vdupq_n_s32((24u32 & 31) as i32))]);
				let t50: R<1> = R([vorrq_u32(t46[0], t49[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t50[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t51 = splat(4u32);
				res = R([vbslq_u32(live[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `fx_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dd88f0bf58798ac(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5fc9e3d704c246fd(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-3))]);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t4, 48);
	let t6: R<1> = R([vceqq_u32(t2[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t11: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(7u32))]);
		t8 = R([vbslq_u32(t9[0], t11[0], t8[0])]);
	}
	{
		t8 = R([vbslq_u32(t10[0], t0[0], t8[0])]);
	}
	res = t8;
	return res;
}

/// `wave_head_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dfc52786229a8fd(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x60 = [[0u8; 128]; 8];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: *const u8 = core::ptr::null();
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x47: u32 = 0;
	let mut x53: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x64: u32 = 0;
	let [mut x39, mut x42, mut x43, mut x44, mut x45, mut x46, mut x48, mut x49, mut x54, mut x58, mut x59, mut x62, mut x65] = [Z1; 13];
	let [mut x50, mut x51, mut x52, mut x55, mut x61, mut x63] = [Z2; 6];
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x36 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x37 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x38 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(x37 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i5eb6b67aede8ef98(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		x39 = ld_u32(x37 as *const u8, t15, 1);
		let t16: R<1> = R([vshlq_u32(x39[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(6u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			x40 = (arg2 as *const u32).read_unaligned();
			x41 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x42 = i0693096afc36626d(l, lid0, live, x33, x36, x37, t1, x40);
			x43 = i817b785107df3fac(l, lid0, live, x33, x36, x37, t1, x40, x41);
			let t20 = ic1ed42fd1b467e8a(l, lid0, live, x43);
			let t21: R<1> = R([vmvnq_u32(t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				let t23 = splat64(x37 as usize as u64);
				let t24 = Z1;
				let t25 = i5eb6b67aede8ef98(l, lid0, live, t23, t1, t24);
				let t26 = ix_on(live, t25);
				let t27 = ld_u32(x37 as *const u8, t26, 1);
				let t28 = splat64(x33 as usize as u64);
				let t29 = splat(x40);
				x44 = i71e0454f40234285(l, lid0, live, t28, t27, t29);
				let t30 = splat(268435455u32);
				x45 = R([vandq_u32(x39[0], t30[0])]);
				let t31 = splat64(x33 as usize as u64);
				x46 = i6b371e870e33c626(l, lid0, live, t31, x44);
				let t32 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t34 = i556270d6317fc0ac(l, lid0, live, arg1, t32, t33, 5u32, x41, 2u32);
				let t35 = splat(x41.wrapping_mul(8u32));
				let t36: R<1> = R([vaddq_u32(t35[0], x43[0])]);
				let t37 = splat64(x36 as usize as u64);
				x48 = i34384edc517d1117(l, lid0, live, t37, t36);
				let t38 = i3532b192a3d98f53(l, lid0, live, x33, x36, x37, t1, x40);
				let t39 = splat(4294967295u32);
				let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
				let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
				if any(&t41) {
					x49 = i943ceb8c8caf8e8a(l, lid0, t41, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, x38, x32, x40, x41);
					let t42: R<1> = R([vceqq_u32(x49[0], t39[0])]);
					let t43: R<1> = R([vandq_u32(t41[0], t42[0])]);
					{
						live = R([vbicq_u32(live[0], t43[0])]);
					}
					let t44: R<1> = R([vandq_u32(t41[0], live[0])]);
					if any(&t44) {
						let t45 = splat(4u32);
						let t46: R<1> = R([vmulq_u32(t45[0], x49[0])]);
						let t47 = splat(2u32);
						let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
						let t49: R<1> = R([vmulq_u32(t45[0], t48[0])]);
						let t50 = splat(384u32);
						let t51: R<1> = R([vaddq_u32(t50[0], t49[0])]);
						let t52 = ix_on(t44, t51);
						let t53 = ld_u32(x38 as *const u8, t52, 1);
						x50 = cat_w(lo(t53), Z1);
						let t54: R<1> = R([vmulq_u32(t45[0], x49[0])]);
						let t55 = splat(1u32);
						let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
						let t57: R<1> = R([vmulq_u32(t45[0], t56[0])]);
						let t58: R<1> = R([vaddq_u32(t50[0], t57[0])]);
						let t59 = ix_on(t44, t58);
						let t60 = ld_u32(x38 as *const u8, t59, 1);
						let t61 = sx64(t60);
						x51 = x50 + t61;
						let t62: R<1> = R([vcneq_u32(x45[0], t30[0])]);
						let t63 = splat(268435454u32);
						let t64: R<1> = R([vcneq_u32(x45[0], t63[0])]);
						let t65: R<1> = R([vandq_u32(t62[0], t64[0])]);
						let t66: R<1> = R([vandq_u32(t44[0], t65[0])]);
						if any(&t66) {
							let t67 = splat(5u32);
							let t68: R<1> = R([vaddq_u32(t67[0], x43[0])]);
							let t69 = ix_on(t66, t68);
							let t70 = arg1 as *const u32;
							let mut t71 = Z1;
							let t72 = words1(t69);
							t71 = ldj_u32(|j| t70.add(t72[j] as usize) as *const u8);
							let t73: R<2>;
							let t74 = bits(&t66);
							if t74.count_ones() <= 2 {
								let t75 = core::mem::transmute::<R<1>, [u32; 8]>(t71);
								let mut t76 = [0u32; 16];
								let mut t77 = t74;
								while t77 != 0 {
									let j = t77.trailing_zeros() as usize;
									t77 &= t77 - 1;
									let t78 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t75[j]);
									let t79: u64 = t78 as usize as u64;
									t76[j] = t79 as u32;
									t76[8 + j] = (t79 >> 32) as u32;
								}
								t73 = core::mem::transmute::<[u32; 16], R<2>>(t76);
							} else {
								t73 = ice66b0c7e9b39d53(l, lid0, t66, t0.as_ptr(), t71);
							}
							x52 = t73;
							let t80 = addrs_w(x52, t66);
							x53 = 0u32;
							let mut t81 = t66;
							loop {
								let t82 = splat(x53);
								let t83: R<1> = R([vcltq_u32(t82[0], x46[0])]);
								t81 = R([vandq_u32(t81[0], t83[0])]);
								if !any(&t81) { break; }
								let t84 = ibc31e0c056c2255e(l, lid0, t81, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, t1, x44, x53);
								let t85 = bits(&t81);
								if t85.count_ones() <= 2 {
									let t86 = core::mem::transmute::<R<2>, [u32; 16]>(x52);
									let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x45);
									let t88 = core::mem::transmute::<R<2>, [u32; 16]>(t84);
									let mut t89 = t85;
									while t89 != 0 {
										let j = t89.trailing_zeros() as usize;
										t89 &= t89 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t87[j], x53, ((t88[8 + j] as u64) << 32 | t88[j] as u64) as i64);
									}
								} else {
									let t90 = splat(x53);
									ieada0311f9031904(l, lid0, t81, x52, x45, t90, t84);
								}
								let t91: R<1> = R([vandq_u32(t81[0], live[0])]);
								let t92 = x53;
								x53 = x53.wrapping_add(1u32);
							}
							let t93: R<1> = R([vandq_u32(t66[0], x48[0])]);
							if any(&t93) {
								let t94 = i504e432fa8450d31(l, lid0, t93, t0.as_ptr(), x33, x36, t34.as_ptr(), x37, x32);
								let t95 = bits(&t93);
								if t95.count_ones() <= 2 {
									let t96 = core::mem::transmute::<R<2>, [u32; 16]>(x52);
									let t97 = core::mem::transmute::<R<1>, [u32; 8]>(x45);
									let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x46);
									let t99 = core::mem::transmute::<R<2>, [u32; 16]>(t94);
									let mut t100 = t95;
									while t100 != 0 {
										let j = t100.trailing_zeros() as usize;
										t100 &= t100 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j], t98[j], ((t99[8 + j] as u64) << 32 | t99[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t93, x52, x45, x46, t94);
								}
							}
							let t101 = eq64(x50, splat64(0i64 as u64));
							let mut t102 = Z1;
							let t103: R<1> = R([vandq_u32(t66[0], t101[0])]);
							let t104: R<1> = R([vbicq_u32(t66[0], t101[0])]);
							{
								let t105 = splat(1i32 as u32);
								t102 = R([vbslq_u32(t103[0], t105[0], t102[0])]);
							}
							{
								let t106 = splat((-1i32) as u32);
								t102 = R([vbslq_u32(t104[0], t106[0], t102[0])]);
							}
							ib150a1927d6723e9(l, lid0, t66, x52, x45, t102);
						}
						let t107: R<1> = R([vmulq_u32(t45[0], x49[0])]);
						let t108: R<1> = R([vaddq_u32(t107[0], t13[0])]);
						let t109: R<1> = R([vmulq_u32(t45[0], t108[0])]);
						let t110: R<1> = R([vaddq_u32(t50[0], t109[0])]);
						let t111 = ix_on(t44, t110);
						x54 = ld_u32(x38 as *const u8, t111, 1);
						let t112 = eq64(x50, x51);
						let t113: R<1> = R([vceqq_u32(x54[0], t30[0])]);
						let t114: R<1> = R([vorrq_u32(t112[0], t113[0])]);
						let t115: R<1> = R([vandq_u32(t44[0], t114[0])]);
						{
							live = R([vbicq_u32(live[0], t115[0])]);
						}
						let t116: R<1> = R([vandq_u32(t44[0], live[0])]);
						if any(&t116) {
							let t117: R<1>;
							let t118 = bits(&t116);
							if t118.count_ones() <= 2 {
								let mut t119 = [0u32; 8];
								let mut t120 = t118;
								while t120 != 0 {
									let j = t120.trailing_zeros() as usize;
									t120 &= t120 - 1;
									let t121 = id7e5fde5a2afaa77(l, lid0, splat(u32::MAX), x33, x36, x37, x32.wrapping_add(j as u32), x40);
									t119[j] = vgetq_lane_u32::<0>(t121[0]);
								}
								t117 = core::mem::transmute::<[u32; 8], R<1>>(t119);
							} else {
								t117 = i79ac8dea8e39185c(l, lid0, t116, x33, x36, x37, x32, x40);
							}
							let t122 = splat(5u32);
							let t123: R<1> = R([vaddq_u32(t122[0], t117[0])]);
							let t124 = ix_on(t116, t123);
							let t125 = arg1 as *const u32;
							let mut t126 = Z1;
							let t127 = words1(t124);
							t126 = ldj_u32(|j| t125.add(t127[j] as usize) as *const u8);
							let t128: R<2>;
							let t129 = bits(&t116);
							if t129.count_ones() <= 2 {
								let t130 = core::mem::transmute::<R<1>, [u32; 8]>(t126);
								let mut t131 = [0u32; 16];
								let mut t132 = t129;
								while t132 != 0 {
									let j = t132.trailing_zeros() as usize;
									t132 &= t132 - 1;
									let t133 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t130[j]);
									let t134: u64 = t133 as usize as u64;
									t131[j] = t134 as u32;
									t131[8 + j] = (t134 >> 32) as u32;
								}
								t128 = core::mem::transmute::<[u32; 16], R<2>>(t131);
							} else {
								t128 = ice66b0c7e9b39d53(l, lid0, t116, t0.as_ptr(), t126);
							}
							x55 = t128;
							let t135 = addrs_w(x55, t116);
							let t136 = lt64s(splat64(0i64 as u64), x50);
							let t137: R<1> = R([vandq_u32(t116[0], t136[0])]);
							if any(&t137) {
								x56 = 0u32;
								let mut t138 = t137;
								loop {
									let t139 = splat(x56);
									let t140: R<1> = R([vcltq_u32(t139[0], x46[0])]);
									t138 = R([vandq_u32(t138[0], t140[0])]);
									if !any(&t138) { break; }
									let t141 = ibc31e0c056c2255e(l, lid0, t138, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, t1, x44, x56);
									let t142 = bits(&t138);
									if t142.count_ones() <= 2 {
										let t143 = core::mem::transmute::<R<2>, [u32; 16]>(x55);
										let t144 = core::mem::transmute::<R<1>, [u32; 8]>(x54);
										let t145 = core::mem::transmute::<R<2>, [u32; 16]>(t141);
										let mut t146 = t142;
										while t146 != 0 {
											let j = t146.trailing_zeros() as usize;
											t146 &= t146 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t143[8 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j], x56, ((t145[8 + j] as u64) << 32 | t145[j] as u64) as i64);
										}
									} else {
										let t147 = splat(x56);
										ieada0311f9031904(l, lid0, t138, x55, x54, t147, t141);
									}
									let t148: R<1> = R([vandq_u32(t138[0], live[0])]);
									let t149 = x56;
									x56 = x56.wrapping_add(1u32);
								}
								let t150 = bits(&t137);
								if t150.count_ones() <= 2 {
									let t151 = core::mem::transmute::<R<2>, [u32; 16]>(x55);
									let t152 = core::mem::transmute::<R<1>, [u32; 8]>(x54);
									let t153 = core::mem::transmute::<R<1>, [u32; 8]>(x46);
									let t154 = core::mem::transmute::<R<2>, [u32; 16]>(x50);
									let mut t155 = t150;
									while t155 != 0 {
										let j = t155.trailing_zeros() as usize;
										t155 &= t155 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t151[8 + j] as u64) << 32 | t151[j] as u64) as usize as *const u8, t152[j], t153[j], ((t154[8 + j] as u64) << 32 | t154[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t137, x55, x54, x46, x50);
								}
								let t156 = splat((-1i32) as u32);
								ib150a1927d6723e9(l, lid0, t137, x55, x54, t156);
								let t157 = x54;
								x54 = R([vsubq_u32(x54[0], t137[0])]);
							}
							let t158 = lt64s(splat64(0i64 as u64), x51);
							let t159: R<1> = R([vandq_u32(t116[0], t158[0])]);
							if any(&t159) {
								x57 = 0u32;
								let mut t160 = t159;
								loop {
									let t161 = splat(x57);
									let t162: R<1> = R([vcltq_u32(t161[0], x46[0])]);
									t160 = R([vandq_u32(t160[0], t162[0])]);
									if !any(&t160) { break; }
									let t163 = ibc31e0c056c2255e(l, lid0, t160, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, t1, x44, x57);
									let t164 = bits(&t160);
									if t164.count_ones() <= 2 {
										let t165 = core::mem::transmute::<R<2>, [u32; 16]>(x55);
										let t166 = core::mem::transmute::<R<1>, [u32; 8]>(x54);
										let t167 = core::mem::transmute::<R<2>, [u32; 16]>(t163);
										let mut t168 = t164;
										while t168 != 0 {
											let j = t168.trailing_zeros() as usize;
											t168 &= t168 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t165[8 + j] as u64) << 32 | t165[j] as u64) as usize as *const u8, t166[j], x57, ((t167[8 + j] as u64) << 32 | t167[j] as u64) as i64);
										}
									} else {
										let t169 = splat(x57);
										ieada0311f9031904(l, lid0, t160, x55, x54, t169, t163);
									}
									let t170: R<1> = R([vandq_u32(t160[0], live[0])]);
									let t171 = x57;
									x57 = x57.wrapping_add(1u32);
								}
								let t172 = bits(&t159);
								if t172.count_ones() <= 2 {
									let t173 = core::mem::transmute::<R<2>, [u32; 16]>(x55);
									let t174 = core::mem::transmute::<R<1>, [u32; 8]>(x54);
									let t175 = core::mem::transmute::<R<1>, [u32; 8]>(x46);
									let t176 = core::mem::transmute::<R<2>, [u32; 16]>(x51);
									let mut t177 = t172;
									while t177 != 0 {
										let j = t177.trailing_zeros() as usize;
										t177 &= t177 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t173[8 + j] as u64) << 32 | t173[j] as u64) as usize as *const u8, t174[j], t175[j], ((t176[8 + j] as u64) << 32 | t176[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t159, x55, x54, x46, x51);
								}
								let t178 = splat(1i32 as u32);
								ib150a1927d6723e9(l, lid0, t159, x55, x54, t178);
							}
							live = R([vbicq_u32(live[0], t116[0])]);
						}
					}
				}
				if any(&live) {
					let t179: R<1> = R([vceqq_u32(x45[0], t30[0])]);
					let t180: R<1> = R([vandq_u32(live[0], t179[0])]);
					{
						live = R([vbicq_u32(live[0], t180[0])]);
					}
					if any(&live) {
						let t181 = splat64(x37 as usize as u64);
						let t182 = splat(2u32);
						let t183 = i5eb6b67aede8ef98(l, lid0, live, t181, t1, t182);
						let t184 = ix_on(live, t183);
						x58 = ld_u32(x37 as *const u8, t184, 1);
						let t185 = splat(if (t34.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
						x59 = R([vandq_u32(x48[0], t185[0])]);
						let t186: R<1> = R([vandq_u32(live[0], x59[0])]);
						if any(&t186) {
							let t187 = i49941f676b708af7(l, lid0, t186, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, t1, x44, x60.as_mut_ptr() as *const u8, 0u32);
						}
						let t188 = splat(0i32 as u32);
						let t189: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x58[0]), vreinterpretq_s32_u32(t188[0]))]);
						let t190: R<1> = R([vandq_u32(live[0], t189[0])]);
						if any(&t190) {
							let t191: R<2>;
							let t192 = bits(&t190);
							if t192.count_ones() <= 2 {
								let mut t193 = [0u32; 16];
								let mut t194 = t192;
								while t194 != 0 {
									let j = t194.trailing_zeros() as usize;
									t194 &= t194 - 1;
									let t195 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t196: u64 = t195 as usize as u64;
									t193[j] = t196 as u32;
									t193[8 + j] = (t196 >> 32) as u32;
								}
								t191 = core::mem::transmute::<[u32; 16], R<2>>(t193);
							} else {
								let t197 = i3263a9b19f7c8ac8(l, lid0, t190, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t191 = splat64(t197 as usize as u64);
							}
							x61 = t191;
							let t198 = addrs_w(x61, t190);
							x62 = i4daa46dbb56d055d(l, lid0, t190, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, x32, x44, x42);
							let t199 = splat(8u32);
							let t200: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t201: R<1> = R([vaddq_u32(t200[0], t24[0])]);
							let t202 = splat(4u32);
							let t203: R<1> = R([vmulq_u32(t202[0], t201[0])]);
							let t204 = splat(448u32);
							let t205: R<1> = R([vaddq_u32(t204[0], t203[0])]);
							let t206: R<1> = R([t205[0]]);
							let t207 = x61 + cat_w(t206, Z1);
							sta_u32(t207, t190, x42);
							let t208: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t209 = splat(1u32);
							let t210: R<1> = R([vaddq_u32(t208[0], t209[0])]);
							let t211: R<1> = R([vmulq_u32(t202[0], t210[0])]);
							let t212: R<1> = R([vaddq_u32(t204[0], t211[0])]);
							let t213: R<1> = R([t212[0]]);
							let t214 = x61 + cat_w(t213, Z1);
							sta_u32(t214, t190, x62);
							let t215: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t216: R<1> = R([vaddq_u32(t215[0], t182[0])]);
							let t217: R<1> = R([vmulq_u32(t202[0], t216[0])]);
							let t218: R<1> = R([vaddq_u32(t204[0], t217[0])]);
							let t219: R<1> = R([t218[0]]);
							let t220 = x61 + cat_w(t219, Z1);
							sta_u32(t220, t190, t24);
							let t221: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t222: R<1> = R([vaddq_u32(t221[0], t13[0])]);
							let t223: R<1> = R([vmulq_u32(t202[0], t222[0])]);
							let t224: R<1> = R([vaddq_u32(t204[0], t223[0])]);
							let t225: R<1> = R([t224[0]]);
							let t226 = x61 + cat_w(t225, Z1);
							sta_u32(t226, t190, t30);
							let mut t227 = Z1;
							let t228: R<1> = R([vandq_u32(t190[0], x59[0])]);
							let t229: R<1> = R([vbicq_u32(t190[0], x59[0])]);
							if any(&t228) {
								let t230: R<1>;
								let t231 = bits(&t228);
								if t231.count_ones() <= 2 {
									let t232 = core::mem::transmute::<R<1>, [u32; 8]>(x42);
									let mut t233 = [0u32; 8];
									let mut t234 = t231;
									while t234 != 0 {
										let j = t234.trailing_zeros() as usize;
										t234 &= t234 - 1;
										let t235 = i096e30986a79374c(l, lid0, splat(u32::MAX), x36, t232[j], 2u32);
										t233[j] = t235;
									}
									t230 = core::mem::transmute::<[u32; 8], R<1>>(t233);
								} else {
									let t236 = splat64(x36 as usize as u64);
									t230 = i5fc9e3d704c246fd(l, lid0, t228, t236, x42, 2u32);
								}
								let t237: R<1>;
								let t238 = bits(&t228);
								if t238.count_ones() <= 2 {
									let t239 = core::mem::transmute::<R<1>, [u32; 8]>(x42);
									let mut t240 = [0u32; 8];
									let mut t241 = t238;
									while t241 != 0 {
										let j = t241.trailing_zeros() as usize;
										t241 &= t241 - 1;
										let t242 = i096e30986a79374c(l, lid0, splat(u32::MAX), x36, t239[j], 1u32);
										t240[j] = t242;
									}
									t237 = core::mem::transmute::<[u32; 8], R<1>>(t240);
								} else {
									let t243 = splat64(x36 as usize as u64);
									t237 = i5fc9e3d704c246fd(l, lid0, t228, t243, x42, 1u32);
								}
								let t244: R<1> = R([vsubq_u32(t237[0], t209[0])]);
								let t245 = ic1a56cf9cc48f4da(l, lid0, t228, t0.as_ptr(), t230, x62, t244);
								let t246: R<1> = R([t245[0]]);
								t227 = R([vbslq_u32(t228[0], t246[0], t227[0])]);
							}
							{
								t227 = R([vbslq_u32(t229[0], t24[0], t227[0])]);
							}
							let t247: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t248: R<1> = R([vaddq_u32(t247[0], t202[0])]);
							let t249: R<1> = R([vmulq_u32(t202[0], t248[0])]);
							let t250: R<1> = R([vaddq_u32(t204[0], t249[0])]);
							let t251: R<1> = R([t250[0]]);
							let t252 = x61 + cat_w(t251, Z1);
							sta_u32(t252, t190, t227);
							let mut t253 = Z1;
							let t254: R<1> = R([vandq_u32(t190[0], x59[0])]);
							let t255: R<1> = R([vbicq_u32(t190[0], x59[0])]);
							{
								t253 = R([vbslq_u32(t254[0], t209[0], t253[0])]);
							}
							{
								t253 = R([vbslq_u32(t255[0], t24[0], t253[0])]);
							}
							let t256: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t257 = splat(5u32);
							let t258: R<1> = R([vaddq_u32(t256[0], t257[0])]);
							let t259: R<1> = R([vmulq_u32(t202[0], t258[0])]);
							let t260: R<1> = R([vaddq_u32(t204[0], t259[0])]);
							let t261: R<1> = R([t260[0]]);
							let t262 = x61 + cat_w(t261, Z1);
							sta_u32(t262, t190, t253);
							let t263: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t264: R<1> = R([vaddq_u32(t263[0], t17[0])]);
							let t265: R<1> = R([vmulq_u32(t202[0], t264[0])]);
							let t266: R<1> = R([vaddq_u32(t204[0], t265[0])]);
							let t267: R<1> = R([t266[0]]);
							let t268 = x61 + cat_w(t267, Z1);
							sta_u32(t268, t190, t24);
							let t269: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t270 = splat(7u32);
							let t271: R<1> = R([vaddq_u32(t269[0], t270[0])]);
							let t272: R<1> = R([vmulq_u32(t202[0], t271[0])]);
							let t273: R<1> = R([vaddq_u32(t204[0], t272[0])]);
							let t274: R<1> = R([t273[0]]);
							let t275 = x61 + cat_w(t274, Z1);
							sta_u32(t275, t190, t24);
							let t276: R<1> = R([vandq_u32(t190[0], x59[0])]);
							if any(&t276) {
								let t277: R<2>;
								let t278 = bits(&t276);
								if t278.count_ones() <= 2 {
									let mut t279 = [0u32; 16];
									let mut t280 = t278;
									while t280 != 0 {
										let j = t280.trailing_zeros() as usize;
										t280 &= t280 - 1;
										let t281 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t282: u64 = t281 as usize as u64;
										t279[j] = t282 as u32;
										t279[8 + j] = (t282 >> 32) as u32;
									}
									t277 = core::mem::transmute::<[u32; 16], R<2>>(t279);
								} else {
									let t283 = i3263a9b19f7c8ac8(l, lid0, t276, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t277 = splat64(t283 as usize as u64);
								}
								let t284: R<1> = R([vshlq_u32(x43[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t285 = splat(2147483648u32);
								let t286: R<1> = R([vorrq_u32(t285[0], t284[0])]);
								let t287: R<1> = R([vaddq_u32(x45[0], t209[0])]);
								let t288: R<1> = R([vorrq_u32(t286[0], t287[0])]);
								let t289 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								i585cd9c5beafc24f(l, lid0, t276, t0.as_ptr(), x36, t34.as_ptr(), t277, x43, x60.as_mut_ptr() as *const u8, 0u32, x46, t289, t288);
							}
							live = R([vbicq_u32(live[0], t190[0])]);
						}
						if any(&live) {
							let t290 = splat(5u32);
							let t291: R<1> = R([vaddq_u32(t290[0], x43[0])]);
							let t292 = ix_on(live, t291);
							let t293 = arg1 as *const u32;
							let mut t294 = Z1;
							let t295 = words1(t292);
							t294 = ldj_u32(|j| t293.add(t295[j] as usize) as *const u8);
							x63 = ice66b0c7e9b39d53(l, lid0, live, t0.as_ptr(), t294);
							let t296 = addrs_w(x63, live);
							x64 = 0u32;
							let mut t297 = live;
							loop {
								let t298 = splat(x64);
								let t299: R<1> = R([vcltq_u32(t298[0], x46[0])]);
								t297 = R([vandq_u32(t297[0], t299[0])]);
								if !any(&t297) { break; }
								let t300 = ibc31e0c056c2255e(l, lid0, t297, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, t1, x44, x64);
								let t301 = bits(&t297);
								if t301.count_ones() <= 2 {
									let t302 = core::mem::transmute::<R<2>, [u32; 16]>(x63);
									let t303 = core::mem::transmute::<R<1>, [u32; 8]>(x45);
									let t304 = core::mem::transmute::<R<2>, [u32; 16]>(t300);
									let mut t305 = t301;
									while t305 != 0 {
										let j = t305.trailing_zeros() as usize;
										t305 &= t305 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t302[8 + j] as u64) << 32 | t302[j] as u64) as usize as *const u8, t303[j], x64, ((t304[8 + j] as u64) << 32 | t304[j] as u64) as i64);
									}
								} else {
									let t306 = splat(x64);
									ieada0311f9031904(l, lid0, t297, x63, x45, t306, t300);
								}
								let t307: R<1> = R([vandq_u32(t297[0], live[0])]);
								let t308 = x64;
								x64 = x64.wrapping_add(1u32);
							}
							let mut t309 = Z1;
							let t310: R<1> = R([vandq_u32(live[0], x48[0])]);
							let t311: R<1> = R([vbicq_u32(live[0], x48[0])]);
							if any(&t310) {
								let t312: R<1>;
								let t313 = bits(&t310);
								if t313.count_ones() <= 2 {
									let mut t314 = [0u32; 8];
									let mut t315 = t313;
									while t315 != 0 {
										let j = t315.trailing_zeros() as usize;
										t315 &= t315 - 1;
										let t316 = ic22cf16904bbad5e(l, lid0, splat(u32::MAX), x33, x36, x37, x32.wrapping_add(j as u32), x40, x41);
										t314[j] = vgetq_lane_u32::<0>(t316[0]);
									}
									t312 = core::mem::transmute::<[u32; 8], R<1>>(t314);
								} else {
									t312 = ia53339eb93255292(l, lid0, t310, x33, x36, x37, t1, x40, x41);
								}
								let t317 = i5b91bd80430a8a8e(l, lid0, t310, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, x38, t1, x44, t312, x40, x41);
								t309 = R([vbslq_u32(t310[0], t317[0], t309[0])]);
							}
							{
								t309 = R([vbslq_u32(t311[0], t39[0], t309[0])]);
							}
							x65 = t309;
							let t318: R<1> = R([vandq_u32(live[0], x48[0])]);
							if any(&t318) {
								let t319 = splat(4u32);
								let t320: R<1> = R([vmulq_u32(t319[0], x65[0])]);
								let t321: R<1> = R([vaddq_u32(t320[0], t182[0])]);
								let t322: R<1> = R([vmulq_u32(t319[0], t321[0])]);
								let t323 = splat(384u32);
								let t324: R<1> = R([vaddq_u32(t323[0], t322[0])]);
								let t325 = ix_on(t318, t324);
								let t326 = ld_u32(x38 as *const u8, t325, 1);
								let t327: R<1> = R([vsubq_u32(t39[0], t326[0])]);
								let t328 = bits(&t318);
								if t328.count_ones() <= 2 {
									let t329 = core::mem::transmute::<R<2>, [u32; 16]>(x63);
									let t330 = core::mem::transmute::<R<1>, [u32; 8]>(x45);
									let t331 = core::mem::transmute::<R<1>, [u32; 8]>(x46);
									let t332 = core::mem::transmute::<R<1>, [u32; 8]>(t327);
									let mut t333 = t328;
									while t333 != 0 {
										let j = t333.trailing_zeros() as usize;
										t333 &= t333 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t329[8 + j] as u64) << 32 | t329[j] as u64) as usize as *const u8, t330[j], t331[j], ((t332[j] as usize).wrapping_mul(1) as u64) as i64);
									}
								} else {
									let t334 = cat_w(lo(t327), Z1);
									ieada0311f9031904(l, lid0, t318, x63, x45, x46, t334);
								}
							}
							ib150a1927d6723e9(l, lid0, live, x63, x45, x58);
							let t335: R<1> = R([vandq_u32(live[0], x59[0])]);
							if any(&t335) {
								let t336: R<2>;
								let t337 = bits(&t335);
								if t337.count_ones() <= 2 {
									let mut t338 = [0u32; 16];
									let mut t339 = t337;
									while t339 != 0 {
										let j = t339.trailing_zeros() as usize;
										t339 &= t339 - 1;
										let t340 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t341: u64 = t340 as usize as u64;
										t338[j] = t341 as u32;
										t338[8 + j] = (t341 >> 32) as u32;
									}
									t336 = core::mem::transmute::<[u32; 16], R<2>>(t338);
								} else {
									let t342 = i3263a9b19f7c8ac8(l, lid0, t335, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t336 = splat64(t342 as usize as u64);
								}
								let t343 = i4daa46dbb56d055d(l, lid0, t335, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, x32, x44, x42);
								let t344: R<1> = R([vcneq_u32(t343[0], t39[0])]);
								let t345: R<1> = R([vshlq_u32(x43[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t346 = splat(1u32);
								let t347: R<1> = R([vaddq_u32(x45[0], t346[0])]);
								let t348: R<1> = R([vorrq_u32(t345[0], t347[0])]);
								i585cd9c5beafc24f(l, lid0, t335, t0.as_ptr(), x36, t34.as_ptr(), t336, x43, x60.as_mut_ptr() as *const u8, 0u32, x46, t344, t348);
							}
							let t349: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x58[0]), vreinterpretq_s32_u32(t188[0]))]);
							let t350: R<1> = R([vandq_u32(x59[0], t349[0])]);
							let t351: R<1> = R([vandq_u32(live[0], t350[0])]);
							{
								let t352: R<2>;
								let t353 = bits(&t351);
								if t353.count_ones() <= 2 {
									let mut t354 = [0u32; 16];
									let mut t355 = t353;
									while t355 != 0 {
										let j = t355.trailing_zeros() as usize;
										t355 &= t355 - 1;
										let t356 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t357: u64 = t356 as usize as u64;
										t354[j] = t357 as u32;
										t354[8 + j] = (t357 >> 32) as u32;
									}
									t352 = core::mem::transmute::<[u32; 16], R<2>>(t354);
								} else {
									let t358 = i3263a9b19f7c8ac8(l, lid0, t351, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t352 = splat64(t358 as usize as u64);
								}
								let t359: R<2>;
								let t360 = bits(&t351);
								if t360.count_ones() <= 2 {
									let mut t361 = [0u32; 16];
									let mut t362 = t360;
									while t362 != 0 {
										let j = t362.trailing_zeros() as usize;
										t362 &= t362 - 1;
										let t363 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t364: u64 = t363 as usize as u64;
										t361[j] = t364 as u32;
										t361[8 + j] = (t364 >> 32) as u32;
									}
									t359 = core::mem::transmute::<[u32; 16], R<2>>(t361);
								} else {
									let t365 = i3263a9b19f7c8ac8(l, lid0, t351, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t359 = splat64(t365 as usize as u64);
								}
								let t366 = t359 + splat64(360u64);
								let t367 = lda_u32(t366, t351);
								i964ffd6c2c9ad2a8(l, lid0, t351, t352, t367, x43, x63, x45);
							}
						}
					}
				}
			}
		}
	}
}

/// `ch_loc_fcol`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e6f951f51af87ab(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0 & 255u32;
	return res;
}

/// `wv_head_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ea6f2634fe49b8f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: u32) -> R<2> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x7, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = ie87b9e27d1fb4d24(l, lid0, live, x1, t4);
	let t6: R<1> = R([vcneq_u32(t5[0], t1[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = i54093a01cf59b100(l, lid0, t7, x0, x1, x4, x6, x7, x5);
		let t9: R<1>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t11[j], x9);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			let t15 = splat(x9);
			t9 = i76407ef7fb0397e1(l, lid0, t7, x8, t15);
		}
		let t16 = i4434809a7c87872f(l, lid0, t7, t8.as_ptr(), t9);
		res = R(core::array::from_fn(|r| vbslq_u32(t7[0], t16[r], res[r])));
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, t19[j], 1u32);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			let t23 = splat64(x6 as usize as u64);
			let t24 = splat(1u32);
			t17 = i5eb6b67aede8ef98(l, lid0, live, t23, x7, t24);
		}
		let t25 = ix_on(live, t17);
		x10 = ld_u32(x6 as *const u8, t25, 1);
		let t26 = iffa695b00f223d82(l, lid0, live, x0, x2, x10, x3);
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
			let mut t30 = [0u32; 16];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t29[j]);
				let t33: u64 = t32 as u64;
				t30[j] = t33 as u32;
				t30[8 + j] = (t33 >> 32) as u32;
			}
			t27 = core::mem::transmute::<[u32; 16], R<2>>(t30);
		} else {
			t27 = iad27f547e8f12d89(l, lid0, live, x2, x10);
		}
		let t34: R<1>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t36[j], x9);
				t37[j] = t39;
			}
			t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
		} else {
			let t40 = splat(x9);
			t34 = i76407ef7fb0397e1(l, lid0, live, x8, t40);
		}
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
			let mut t46 = [0u32; 16];
			let mut t47 = t42;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48 = if0b918bee249ea6f(l, lid0, splat(u32::MAX), x1, t26.as_ptr(), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as i64, x6, t44[j], t45[j]);
				t46[j] = vgetq_lane_u32::<0>(t48[0]);
				t46[8 + j] = vgetq_lane_u32::<0>(t48[1]);
			}
			t41 = core::mem::transmute::<[u32; 16], R<2>>(t46);
		} else {
			let t49 = splat64(t26.as_ptr() as usize as u64);
			t41 = i7966bb82c076346a(l, lid0, live, x1, t49, t27, x6, x7, t34);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t41[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `px_word`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7eaadaf05cc83777(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i6014be497089977a(l, lid0, live, x1);
	let t1 = splat(4u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3 = splat(5u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x2[0])]);
	let t5 = splat(x3);
	let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vmulq_u32(t1[0], t6[0])]);
	let t8: R<1> = R([vaddq_u32(t2[0], t7[0])]);
	let t9: R<1> = R([t8[0]]);
	let t10 = x0 + cat_w(t9, Z1);
	res = lda_u32(t10, live);
	return res;
}

/// `chains_place_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7eae0ea867b98db5(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: *const u8 = core::ptr::null();
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let [mut x35, mut x36, mut x37, mut x40] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32))]);
		let t13 = ix_on(live, x35);
		x36 = ld_u32(x34 as *const u8, t13, 1);
		let t14 = splat(4u32);
		let t15: R<1> = R([vaddq_u32(x35[0], t14[0])]);
		let t16 = ix_on(live, t15);
		x37 = ld_u32(x34 as *const u8, t16, 1);
		x38 = (x34.wrapping_add(488usize) as *const u32).read_unaligned();
		x39 = 0u32;
		let mut t17 = live;
		loop {
			let t18 = splat(x39);
			let t19: R<1> = R([vcltq_u32(t18[0], x37[0])]);
			t17 = R([vandq_u32(t17[0], t19[0])]);
			if !any(&t17) { break; }
			let t20 = splat(x39);
			let t21: R<1> = R([vaddq_u32(x36[0], t20[0])]);
			let t22: R<1> = R([vmulq_u32(t14[0], t21[0])]);
			let t23 = splat(x38);
			let t24: R<1> = R([vaddq_u32(t23[0], t22[0])]);
			let t25 = ix_on(t17, t24);
			let t26 = ld_u32(x34 as *const u8, t25, 1);
			x40 = i3c68274171600973(l, lid0, t17, t12.as_ptr(), x34, x32, x39, t26);
			let t27 = Z1;
			let t28: R<1> = R([vcneq_u32(x40[0], t27[0])]);
			let t29: R<1> = R([vandq_u32(t17[0], t28[0])]);
			if any(&t29) {
				let t30 = splat(12u32);
				let t31: R<1> = R([vaddq_u32(x35[0], t30[0])]);
				let t32 = words1(t31);
				stj_u32(t29, x40, |j| (x34 as *mut u8).add(t32[j] as usize * 1));
				live = R([vbicq_u32(live[0], t29[0])]);
			}
			let t33: R<1> = R([vandq_u32(t17[0], live[0])]);
			let t34 = x39;
			x39 = x39.wrapping_add(1u32);
			t17 = R([vandq_u32(t17[0], live[0])]);
		}
	}
}

/// `consolidate_enckeys_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f338869dd3ad494(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
							let t25 = i3c877926095904a8(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i3c877926095904a8(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `wv_xoutputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f6ebac00448cc42(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t1, 256);
	x5 = ie3f59bb709e17b41(l, lid0, live, t2, x2);
	let t3 = splat(1u32);
	let t4: R<1> = R([vceqq_u32(x5[0], t3[0])]);
	let t5 = splat(2u32);
	let t6: R<1> = R([vceqq_u32(x5[0], t5[0])]);
	let t7: R<1> = R([vorrq_u32(t4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9 = i68c9be467cb0be27(l, lid0, t8, x0b, x0i, x2, 0i32 != 0, x3, x4);
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = splat(7u32);
		let t11: R<1> = R([vceqq_u32(x5[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		if any(&t12) {
			let t13 = i118cd70ce1a2b5ed(l, lid0, t12, x0b, x0i, x1, x2);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t12[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t12[0], t13[0])]);
			{
				t14 = R([vbslq_u32(t15[0], t3[0], t14[0])]);
			}
			{
				let t17 = Z1;
				t14 = R([vbslq_u32(t16[0], t17[0], t14[0])]);
			}
			x6 = R([vbslq_u32(t12[0], t14[0], x6[0])]);
		}
		let t18: R<1> = R([vbicq_u32(live[0], t11[0])]);
		if any(&t18) {
			let t19 = splat(4u32);
			let t20: R<1> = R([vceqq_u32(x5[0], t19[0])]);
			let t21: R<1> = R([vandq_u32(t18[0], t20[0])]);
			let mut t22: R<1> = t20;
			if any(&t21) {
				let t23 = ix_on(t21, t0);
				let t24 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t23, 256);
				let t25: R<1>;
				let t26 = bits(&t21);
				if t26.count_ones() <= 2 {
					let t27 = core::mem::transmute::<R<2>, [u32; 16]>(t24);
					let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t29 = [0u32; 8];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j]);
						t29[j] = t31;
					}
					t25 = core::mem::transmute::<[u32; 8], R<1>>(t29);
				} else {
					t25 = i4e7f85ed6c92bde8(l, lid0, t21, t24, x2);
				}
				let t32: R<1> = R([vceqq_u32(t25[0], t19[0])]);
				t22 = R([vbslq_u32(t21[0], t32[0], t22[0])]);
			}
			let t33: R<1> = R([vandq_u32(t18[0], t22[0])]);
			if any(&t33) {
				let t34 = idbeb8451dcc7eeea(l, lid0, t33, x0b, x0i, x2, 0u32);
				let t35: R<1> = R([vmvnq_u32(t34[0])]);
				let t36: R<1> = R([vandq_u32(t33[0], t35[0])]);
				let mut t37: R<1> = t35;
				if any(&t36) {
					let t38 = idbeb8451dcc7eeea(l, lid0, t36, x0b, x0i, x2, 1u32);
					let t39: R<1> = R([vmvnq_u32(t38[0])]);
					t37 = R([vbslq_u32(t36[0], t39[0], t37[0])]);
				}
				let mut t40 = Z1;
				let t41: R<1> = R([vandq_u32(t33[0], t37[0])]);
				let t42: R<1> = R([vbicq_u32(t33[0], t37[0])]);
				{
					t40 = R([vbslq_u32(t41[0], t3[0], t40[0])]);
				}
				{
					let t43 = Z1;
					t40 = R([vbslq_u32(t42[0], t43[0], t40[0])]);
				}
				x6 = R([vbslq_u32(t33[0], t40[0], x6[0])]);
			}
			let t44: R<1> = R([vbicq_u32(t18[0], t22[0])]);
			if any(&t44) {
				let t45 = splat(3u32);
				let t46: R<1> = R([vceqq_u32(x5[0], t45[0])]);
				let t47: R<1> = R([vceqq_u32(x5[0], t19[0])]);
				let t48: R<1> = R([vorrq_u32(t46[0], t47[0])]);
				let t49: R<1> = R([vandq_u32(t44[0], t48[0])]);
				if any(&t49) {
					let t50 = splat64(0u64);
					let t51 = Z1;
					let t52 = i68c9be467cb0be27(l, lid0, t49, x0b, x0i, x2, 1i32 != 0, t50, t51);
					let t53: R<1> = R([vcgtq_u32(t52[0], t51[0])]);
					let t54 = ix_on(t49, t0);
					let t55 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t54, 256);
					let t56: R<1>;
					let t57 = bits(&t49);
					if t57.count_ones() <= 2 {
						let t58 = core::mem::transmute::<R<2>, [u32; 16]>(t55);
						let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t60 = [0u32; 8];
						let mut t61 = t57;
						while t61 != 0 {
							let j = t61.trailing_zeros() as usize;
							t61 &= t61 - 1;
							let t62 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
							t60[j] = if t62 { u32::MAX } else { 0 };
						}
						t56 = core::mem::transmute::<[u32; 8], R<1>>(t60);
					} else {
						t56 = i9b718872bf565273(l, lid0, t49, t55, x2);
					}
					let t63: R<1> = R([vshrq_n_u32::<31>(t53[0])]);
					let t64: R<1> = R([vshrq_n_u32::<31>(t56[0])]);
					let t65: R<1> = R([vcneq_u32(t63[0], t64[0])]);
					let mut t66 = Z1;
					let t67: R<1> = R([vandq_u32(t49[0], t65[0])]);
					let t68: R<1> = R([vbicq_u32(t49[0], t65[0])]);
					{
						t66 = R([vbslq_u32(t67[0], t3[0], t66[0])]);
					}
					{
						t66 = R([vbslq_u32(t68[0], t51[0], t66[0])]);
					}
					x6 = R([vbslq_u32(t49[0], t66[0], x6[0])]);
				}
				let t69: R<1> = R([vbicq_u32(t44[0], t48[0])]);
				if any(&t69) {
					let t70 = ix_on(t69, t0);
					let t71 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t70, 256);
					let t72: R<1>;
					let t73 = bits(&t69);
					if t73.count_ones() <= 2 {
						let t74 = core::mem::transmute::<R<2>, [u32; 16]>(t71);
						let t75 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t76 = [0u32; 8];
						let mut t77 = t73;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, t75[j]);
							t76[j] = t78;
						}
						t72 = core::mem::transmute::<[u32; 8], R<1>>(t76);
					} else {
						t72 = i1501218a68f73c85(l, lid0, t69, t71, x2);
					}
					let t79: R<1>;
					let t80 = bits(&t69);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t81[j], 0u32);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t82);
					} else {
						let t85 = Z1;
						t79 = i76407ef7fb0397e1(l, lid0, t69, x2, t85);
					}
					let t86 = ieb6bd288526c8513(l, lid0, t69, x0b, x0i, t79);
					let t87: R<1>;
					let t88 = bits(&t69);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t90 = [0u32; 8];
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t89[j], 1u32);
							t90[j] = t92;
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t90);
					} else {
						t87 = i76407ef7fb0397e1(l, lid0, t69, x2, t3);
					}
					let t93 = ieb6bd288526c8513(l, lid0, t69, x0b, x0i, t87);
					let t94: R<1>;
					let t95 = bits(&t69);
					if t95.count_ones() <= 2 {
						let t96 = core::mem::transmute::<R<1>, [u32; 8]>(t72);
						let t97 = core::mem::transmute::<R<2>, [u32; 16]>(t86);
						let t98 = core::mem::transmute::<R<2>, [u32; 16]>(t93);
						let mut t99 = [0u32; 8];
						let mut t100 = t95;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i8228aa2bb06dde08(l, lid0, splat(u32::MAX), t96[j], ((t97[8 + j] as u64) << 32 | t97[j] as u64) as i64, ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64);
							t99[j] = if t101 { u32::MAX } else { 0 };
						}
						t94 = core::mem::transmute::<[u32; 8], R<1>>(t99);
					} else {
						t94 = i567d57b89b0971a2(l, lid0, t69, t72, t86, t93);
					}
					let mut t102 = Z1;
					let t103: R<1> = R([vandq_u32(t69[0], t94[0])]);
					let t104: R<1> = R([vbicq_u32(t69[0], t94[0])]);
					{
						t102 = R([vbslq_u32(t103[0], t3[0], t102[0])]);
					}
					{
						let t105 = Z1;
						t102 = R([vbslq_u32(t104[0], t105[0], t102[0])]);
					}
					x6 = R([vbslq_u32(t69[0], t102[0], x6[0])]);
				}
			}
		}
		let t106: R<1> = R([vceqq_u32(x6[0], t3[0])]);
		let t107 = ne64(x3, splat64(0u64));
		let t108: R<1> = R([vandq_u32(t106[0], t107[0])]);
		let t109: R<1> = R([vandq_u32(live[0], t108[0])]);
		if any(&t109) {
			let t110 = ix_on(t109, t0);
			let t111 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t110, 256);
			let t112 = ix_on(t109, t0);
			let t113 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t112, 256);
			let t114 = bits(&t109);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 16]>(t111);
				let t116 = core::mem::transmute::<R<1>, [u32; 8]>(t113);
				let t117 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
				let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t118[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t120 = splat(1i32 as u32);
				let t121 = splat(4294967295u32);
				let t122 = Z1;
				i69f38b0511cbefe1(l, lid0, t109, t111, t113, x3, x4, t120, t121, t122);
			}
		}
		res = R([vbslq_u32(live[0], x6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_seed_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f76dbc613eac046(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			(x33.wrapping_add(320usize) as *mut u32).write_unaligned(0u32);
			(x33.wrapping_add(324usize) as *mut u32).write_unaligned(0u32);
			(x33.wrapping_add(328usize) as *mut u64).write_unaligned(0u64);
			(x33.wrapping_add(336usize) as *mut u64).write_unaligned(0u64);
			(x33.wrapping_add(344usize) as *mut u64).write_unaligned(0u64);
			let t12: u32;
			if (((arg2.wrapping_add(12usize) as *const u32).read_unaligned()) != (0u32)) {
				t12 = 1u32;
			} else {
				t12 = 0u32;
			}
			(x33.wrapping_add(352usize) as *mut u32).write_unaligned(t12);
			(x33.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			(x33.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t13: u32;
			if (((arg2.wrapping_add(8usize) as *const u32).read_unaligned()) == (1u32)) {
				t13 = 0u32;
			} else {
				t13 = 1u32;
			}
			(x33.wrapping_add(364usize) as *mut u32).write_unaligned(t13);
			(x33.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			(x33.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			x34 = 0u32;
			loop {
				if !(x34 < 16u32) { break; }
				(x33.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x34)) as u64) as usize) as *mut u32).write_unaligned(0u32);
				let t14 = x34;
				x34 = x34.wrapping_add(1u32);
			}
		}
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x36 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		let t15 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t16 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x37 = ib26a861309f577cd(l, lid0, live, x35, t15, x33, t16, x36);
		x38 = ibdb7485fa58ac7c8(l, lid0, live, x35);
		let t17 = ia690b10a7c1dba0c(l, lid0, live, arg5, 2u32, 384u32.wrapping_add(4u32.wrapping_mul(x38).wrapping_mul(x37)) as u64);
		if !(t17) {
			return;
		}
		let t18 = ia690b10a7c1dba0c(l, lid0, live, arg5, 4u32, 384u64);
		if !(t18) {
			return;
		}
		x39 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x40 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x39.wrapping_add(320usize) as *mut u32).write_unaligned(x37);
		(x39.wrapping_add(324usize) as *mut u32).write_unaligned(x38);
		(x40.wrapping_add(320usize) as *mut u32).write_unaligned(0u32);
		(x40.wrapping_add(324usize) as *mut u32).write_unaligned(x38);
	}
}

/// `chains_finish_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f939c32088ab74c(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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

/// `clif_f17_end_stated`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fc65d4461de94e2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i0e18922925723a21(l, lid0, live, x0, x1, x2, x3);
	let t1 = if0291745595675d9(l, lid0, live, x0, x1, x2, x3);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `ic_bits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i800022d4b7c7e079(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = shr64(x1, 6u64 as u32);
	x3 = R([t0[0]]);
	let t1 = splat(63u32);
	x4 = R([vandq_u32(x1[0], t1[0])]);
	let t2 = splat(8u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x5 = lda_u64(t5, live);
	let t6: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t7: R<1> = R([vaddq_u32(t6[0], t2[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	x6 = lda_u64(t9, live);
	let t10: R<1> = R([x4[0]]);
	let t11 = shrv64(x5, t10);
	let t12 = shl64(x6, 1u64 as u32);
	let t13: R<1> = R([vsubq_u32(t1[0], x4[0])]);
	let t14: R<1> = R([t13[0]]);
	let t15 = shlv64(t12, t14);
	let t16 = t11 | t15;
	res = t16 & x2;
	return res;
}

