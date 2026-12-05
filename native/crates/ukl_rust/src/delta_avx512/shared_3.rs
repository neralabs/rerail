//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `intern_made_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bc6fa724088a452(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = icedb5d148d2073fa(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = icedb5d148d2073fa(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `px_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bd1cdfa0cb3bdb2(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 328u32.wrapping_add(4u32.wrapping_mul(x0));
	return res;
}

/// `tr_pop`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bd5379b4be2d611(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < 32u32) { break; }
		x1 = x1.wrapping_add(x0.wrapping_shr(x2 as u32) & 1u32);
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `cache_commit_commit_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bf04a09d1368e62(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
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
		(x11.wrapping_add(328usize) as *mut u64).write_unaligned((arg2 as *const u64).read_unaligned());
		(x11.wrapping_add(336usize) as *mut u64).write_unaligned(0u64);
	}
}

/// `i128_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c3af27f6c67a55e(l: &Launch, lid0: u32, k: R<1>, x0: i64) -> [u8; 16] {
	let mut x1_0: u64 = 0;
	let mut x1_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = x0 as u64;
	x1_8 = x0.wrapping_shr(63i64 as u32);
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x1_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `ukl_reduce64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c8f0abfc36d3c6c(l: &Launch, lid0: u32, x0: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z1;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	if ((x0) == (0u32)) {
		res = x1 + x2;
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: R<2>;
	if ((x0) == (1u32)) {
		let mut t1 = Z2;
		let t2: R<1> = R([vmvnq_u32(x3[0])]);
		{
			t1 = R(core::array::from_fn(|r| vbslq_u32(x3[0], x1[r], t1[r])));
		}
		{
			t1 = R(core::array::from_fn(|r| vbslq_u32(t2[0], x2[r], t1[r])));
		}
		t0 = t1;
	} else {
		let mut t3 = Z2;
		let t4: R<1> = R([vmvnq_u32(x3[0])]);
		{
			t3 = R(core::array::from_fn(|r| vbslq_u32(x3[0], x2[r], t3[r])));
		}
		{
			t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], x1[r], t3[r])));
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cb6125acced8fae(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1>;
	if a0 {
		let t1 = if3c5ddb872824d98(l, lid0, live, x0, x1b, x1i, x3);
		let t2 = splat(0i32 as u32);
		let t3: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t1[0]), vreinterpretq_s32_u32(t2[0]))]);
		t0 = R([vshrq_n_u32::<31>(t3[0])]);
	} else {
		let t4 = i83d6d3def9a4bc1c(l, lid0, live, x0, x2, x3);
		t0 = R([vshrq_n_u32::<31>(t4[0])]);
	}
	res = R([vtstq_u32(t0[0], t0[0])]);
	return res;
}

/// `wv_present`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cc5d985f9d9ae14(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: R<1>, x6: R<1>, x7: R<1>) -> R<1> {
	let mut x11: [R<2>; 16] = [Z2; 16];
	let mut x12: u32 = 0;
	let [mut x8, mut x10, mut x13, mut x14] = [Z1; 4];
	let mut x9 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i5fc9e3d704c246fd(l, lid0, live, x1, x3, 1u32);
	let t1 = splat(1u32);
	x8 = R([vsubq_u32(t0[0], t1[0])]);
	x9 = id041e61e9b17bce2(l, lid0, live, x0, x1, x3, x5, x6, x8);
	let t2 = ib2ae4c5d92e03411(l, lid0, live, x2b, x2i);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = iota(x2i);
		let t6 = ix_on(t3, t5);
		let t7 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t6, 120);
		let t8: R<1> = R([t7[0]]);
		let t9 = lt64s(cat_w(t8, Z1), x9);
		t4 = R([vbslq_u32(t3[0], t9[0], t4[0])]);
	}
	let t10: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 16];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i007c3db79376a3eb(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t12 = ib2ae4c5d92e03411(l, lid0, live, x2b, x2i);
		}
		let t17: R<1> = R([vandq_u32(live[0], t12[0])]);
		let mut t18: R<1> = t12;
		if any(&t17) {
			let t19 = iota(x2i);
			let t20 = ix_on(t17, t19);
			let t21 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t20, 120);
			let t22: R<1> = R([t21[0]]);
			let t23 = eq64(x9, cat_w(t22, Z1));
			t18 = R([vbslq_u32(t17[0], t23[0], t18[0])]);
		}
		x10 = t18;
		x12 = 0u32;
		let mut t24 = live;
		loop {
			let t25 = splat(x12);
			let t26: R<1> = R([vcltq_u32(t25[0], x8[0])]);
			t24 = R([vandq_u32(t24[0], t26[0])]);
			if !any(&t24) { break; }
			let t27 = splat(x12);
			let t28 = id041e61e9b17bce2(l, lid0, t24, x0, x1, x3, x5, x6, t27);
			let t29 = x12 as usize;
			x11[t29] = R(core::array::from_fn(|r| vbslq_u32(t24[0], t28[r], x11[t29][r])));
			let t30: R<1> = R([vandq_u32(t24[0], live[0])]);
			let t31 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		x13 = ia7181088ff837563(l, lid0, live, x0, x1, x2b, x2i, x4, &mut x11, x8);
		let t32 = Z1;
		let t33: R<1> = R([vceqq_u32(x13[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		{
			let t35 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t34[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t36 = splat(2147483648u32);
			let t37: R<1> = R([vandq_u32(x13[0], t36[0])]);
			let t38: R<1> = R([vcneq_u32(t37[0], t32[0])]);
			let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
			{
				let t40: R<1> = R([vmvnq_u32(x10[0])]);
				res = R([vbslq_u32(t39[0], t40[0], res[0])]);
				live = R([vbicq_u32(live[0], t39[0])]);
			}
			if any(&live) {
				let t41 = splat(268435455u32);
				let t42: R<1> = R([vandq_u32(x13[0], t41[0])]);
				x14 = R([vsubq_u32(t42[0], t1[0])]);
				let t43: R<1> = R([vandq_u32(live[0], x7[0])]);
				let mut t44: R<1> = x7;
				if any(&t43) {
					let t45: R<1>;
					let t46 = bits(&t43);
					if t46.count_ones() <= 2 {
						let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t48 = [0u32; 16];
						let mut t49 = t46;
						while t49 != 0 {
							let j = t49.trailing_zeros() as usize;
							t49 &= t49 - 1;
							let t50 = i652e6620f433241a(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t47[j]);
							t48[j] = t50;
						}
						t45 = core::mem::transmute::<[u32; 16], R<1>>(t48);
					} else {
						t45 = i91ca01abcac2a8ea(l, lid0, t43, x2b, x2i, x4);
					}
					let t51: R<1> = R([vcgeq_u32(x14[0], t45[0])]);
					t44 = R([vbslq_u32(t43[0], t51[0], t44[0])]);
				}
				let t52: R<1> = R([vandq_u32(live[0], t44[0])]);
				let mut t53: R<1> = t44;
				if any(&t52) {
					let t54: R<1>;
					let t55 = bits(&t52);
					if t55.count_ones() <= 2 {
						let t56 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t57 = [0u32; 16];
						let mut t58 = t55;
						while t58 != 0 {
							let j = t58.trailing_zeros() as usize;
							t58 &= t58 - 1;
							let t59 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t56[j]);
							t57[j] = t59;
						}
						t54 = core::mem::transmute::<[u32; 16], R<1>>(t57);
					} else {
						t54 = i2c74bbbd1347262e(l, lid0, t52, x2b, x2i, x4);
					}
					let t60: R<1> = R([vcltq_u32(x14[0], t54[0])]);
					t53 = R([vbslq_u32(t52[0], t60[0], t53[0])]);
				}
				let t61: R<1> = R([vandq_u32(live[0], t53[0])]);
				let mut t62: R<1> = t53;
				if any(&t61) {
					let t63: R<1>;
					let t64 = bits(&t61);
					if t64.count_ones() <= 2 {
						let mut t65 = [0u32; 16];
						let mut t66 = t64;
						while t66 != 0 {
							let j = t66.trailing_zeros() as usize;
							t66 &= t66 - 1;
							let t67 = ia35c1c522885adbd(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t65[j] = if t67 { u32::MAX } else { 0 };
						}
						t63 = core::mem::transmute::<[u32; 16], R<1>>(t65);
					} else {
						t63 = ie4f68b8f1cf223b4(l, lid0, t61, x2b, x2i);
					}
					let t68: R<1> = R([vbicq_u32(t61[0], t63[0])]);
					let mut t69: R<1> = t63;
					if any(&t68) {
						let t70: R<2>;
						let t71 = bits(&t68);
						if t71.count_ones() <= 2 {
							let t72 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
							let t73 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let mut t74 = [0u32; 32];
							let mut t75 = t71;
							while t75 != 0 {
								let j = t75.trailing_zeros() as usize;
								t75 &= t75 - 1;
								let t76 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t72[16 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t73[j]);
								let t77: u64 = t76 as usize as u64;
								t74[j] = t77 as u32;
								t74[16 + j] = (t77 >> 32) as u32;
							}
							t70 = core::mem::transmute::<[u32; 32], R<2>>(t74);
						} else {
							t70 = ib9ff796d2a6b1dca(l, lid0, t68, x0, x2b, x2i, x4);
						}
						let t78: R<1>;
						let t79 = bits(&t68);
						if t79.count_ones() <= 2 {
							let t80 = core::mem::transmute::<R<2>, [u32; 32]>(t70);
							let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
							let mut t82 = [0u32; 16];
							let mut t83 = t79;
							while t83 != 0 {
								let j = t83.trailing_zeros() as usize;
								t83 &= t83 - 1;
								let t84 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t80[16 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8, t81[j]);
								t82[j] = t84 as u32;
							}
							t78 = core::mem::transmute::<[u32; 16], R<1>>(t82);
						} else {
							t78 = i1c16358baa90b734(l, lid0, t68, t70, x14);
						}
						let t85 = splat(0i32 as u32);
						let t86: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t78[0]), vreinterpretq_s32_u32(t85[0]))]);
						t69 = R([vbslq_u32(t68[0], t86[0], t69[0])]);
					}
					t62 = R([vbslq_u32(t61[0], t69[0], t62[0])]);
				}
				res = R([vbslq_u32(live[0], t62[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ce4ee14e2ce5cfa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 32], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iaf95e8f7943dc821(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = ie50c66a6aebf45c6(l, lid0, live, x0, &mut (*x1), x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `merge_seal_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cf70511a8f6ec64(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = i25387e31e9d877d6(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i69f60da5feb217b2(l, lid0, live, t12, (t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t14: bool = 0i32 != 0;
		if t14 {
			t14 = ((t11.as_ptr().wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(340usize) as *const u32).read_unaligned() != 0u32;
		}
		if t14 {
			i8b95d107efad8ea8(l, lid0, live, t13.as_ptr(), 5u32);
		}
		let t15 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if !(t15) {
			ia571b793ab55fbfc(l, lid0, live, t11.as_ptr(), x13);
		}
		i0695b21d57337786(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, 0u64 as u64 as usize as *const u8);
		let t16 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if !(t16) {
			(arg5.wrapping_add(93u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x13.wrapping_add(320usize) as *const u64).read_unaligned() as u32);
		}
		let t17 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if t17 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

/// `probe_price`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d5081abf285f08e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>) -> R<2> {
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
		let t4 = ibec9f87b41358bac(l, lid0, t0, t3, x5);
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
			let t16: R<1> = R([vandq_u32(t12[0], t15[0])]);
			let mut t17: R<1> = t15;
			if any(&t16) {
				let t18 = ix_on(t16, t7);
				let t19 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t18, 80);
				let t20 = splat(8u32);
				let t21: R<1> = R([vmulq_u32(t20[0], x7[0])]);
				let t22 = splat(648u32);
				let t23: R<1> = R([vaddq_u32(t22[0], t21[0])]);
				let t24: R<1> = R([t23[0]]);
				let t25 = t19 + cat_w(t24, Z1);
				let t26 = lda_u64(t25, t16);
				let t27 = ne64(t26, splat64(0u64));
				t17 = R([vbslq_u32(t16[0], t27[0], t17[0])]);
			}
			let t28: R<1> = R([vshrq_n_u32::<31>(t17[0])]);
			t11 = R([vbslq_u32(t12[0], t28[0], t11[0])]);
		}
		if any(&t13) {
			let t29: R<1>;
			let t30 = bits(&t13);
			if t30.count_ones() <= 2 {
				let t31 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t33 = [0u32; 16];
				let mut t34 = t30;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35: *const u8 = ((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t36 = i1b7af77037dc3ee4(l, lid0, splat(u32::MAX), t35, (t31[16 + j] as u64) << 32 | t31[j] as u64, t32[j]);
					t33[j] = if t36 { u32::MAX } else { 0 };
				}
				t29 = core::mem::transmute::<[u32; 16], R<1>>(t33);
			} else {
				t29 = i5093f62fac1faeec(l, lid0, t13, t4.as_ptr() as *const u8, 0u32, x2, x3);
			}
			let t37: R<1> = R([vshrq_n_u32::<31>(t29[0])]);
			t11 = R([vbslq_u32(t13[0], t37[0], t11[0])]);
		}
		x8 = R([vtstq_u32(t11[0], t11[0])]);
		let mut t38 = Z2;
		let t39: R<1> = R([vandq_u32(t0[0], x8[0])]);
		let t40: R<1> = R([vbicq_u32(t0[0], x8[0])]);
		{
			let t41 = splat64(1u64);
			t38 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t41[r], t38[r])));
		}
		if any(&t40) {
			let t42 = ix_on(t40, t7);
			let t43 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t42, 80);
			let t44 = ix_on(t40, t7);
			let t45 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t44, 80);
			let t46: R<1> = R([vsubq_u32(t43[0], t45[0])]);
			let t47 = cat_w(lo(t46), Z1);
			t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t47[r], t38[r])));
		}
		let t48 = x4 + t38;
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t48[r], x4[r])));
		let t49 = ix_on(t0, t7);
		x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t49, 80);
		let t50: R<1> = R([vandq_u32(t0[0], live[0])]);
	}
	res = x4;
	return res;
}

/// `rr_tape_u32`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d692dfd4793cfb8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(x1 as usize) as *const u32).read_unaligned();
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d6f1f4e62b3818c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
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
	let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
	if any(&t2) {
		res = Z1;
		return res;
	}
	let t3 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t4 = splat(1u32);
	let t5: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	let t6 = ix_on(live, t3);
	x3 = ld_u8(a1 as *const u8, t6, 1);
	let t7 = splat(92u32);
	let t8: R<1> = R([vcneq_u32(x3[0], t7[0])]);
	let t9: R<1> = R([vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t8[0])]);
	let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
	if any(&t10) {
		let t11 = splat(128u32);
		let t12: R<1> = R([vcltq_u32(x3[0], t11[0])]);
		let mut t13 = Z1;
		let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
		let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
		{
			t13 = R([vbslq_u32(t14[0], t4[0], t13[0])]);
		}
		{
			let t16 = splat(224u32);
			let t17: R<1> = R([vcltq_u32(x3[0], t16[0])]);
			let mut t18 = Z1;
			let t19: R<1> = R([vandq_u32(t15[0], t17[0])]);
			let t20: R<1> = R([vbicq_u32(t15[0], t17[0])]);
			{
				let t21 = splat(2u32);
				t18 = R([vbslq_u32(t19[0], t21[0], t18[0])]);
			}
			{
				let t22 = splat(240u32);
				let t23: R<1> = R([vcltq_u32(x3[0], t22[0])]);
				let mut t24 = Z1;
				let t25: R<1> = R([vandq_u32(t20[0], t23[0])]);
				let t26: R<1> = R([vbicq_u32(t20[0], t23[0])]);
				{
					let t27 = splat(3u32);
					t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
				}
				{
					let t28 = splat(4u32);
					t24 = R([vbslq_u32(t26[0], t28[0], t24[0])]);
				}
				t18 = R([vbslq_u32(t20[0], t24[0], t18[0])]);
			}
			t13 = R([vbslq_u32(t15[0], t18[0], t13[0])]);
		}
		x4 = t13;
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
		x5 = 1u32;
		loop {
			let t29 = splat(x5);
			let t30: R<1> = R([vcltq_u32(t29[0], x4[0])]);
			let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
				t32 = R([vbslq_u32(t31[0], t33[0], t32[0])]);
			}
			let t34: R<1> = R([vandq_u32(t32[0], live[0])]);
			if !any(&t34) { break; }
			let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
			let t36: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t36[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t37 = ix_on(live, t35);
			let t38 = ld_u8(a1 as *const u8, t37, 1);
			let t39: R<1> = R([vshlq_u32(t38[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
			let t40: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t39[0])]);
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t40[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t41 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		res = x4;
		return res;
	}
	let t42: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
	let t43: R<1> = R([vandq_u32(t42[0], live[0])]);
	if any(&t43) {
		let t44 = if4a548d2324559dc(l, lid0, live, t7, &mut (*x2));
		res = splat(t44);
		return res;
	}
	let t45 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t46: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t46[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	let t47 = ix_on(live, t45);
	x6 = ld_u8(a1 as *const u8, t47, 1);
	let t48 = R([vdupq_n_u32(6)]);
	let t49: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t48[0])]);
	let t50: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t49[0])]);
	let t51: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t50[0])]);
	let t52: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t51[0])]);
	let t53: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t52[0])]);
	let t54: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t53[0])]);
	let t55 = t54;
	't56: {
		let t57: R<1> = R([vandq_u32(live[0], vcleq_u32(t55[0], Z))]);
		if any(&t57) {
			let t58 = splat(34u32);
			let t59 = if4a548d2324559dc(l, lid0, t57, t58, &mut (*x2));
			let t60 = splat(t59);
			res = R([vbslq_u32(t57[0], t60[0], res[0])]);
			live = R([vbicq_u32(live[0], t57[0])]);
		}
		let t61: R<1> = R([vandq_u32(live[0], vcleq_u32(t55[0], vdupq_n_u32(1)))]);
		if any(&t61) {
			let t62 = if4a548d2324559dc(l, lid0, t61, t7, &mut (*x2));
			let t63 = splat(t62);
			res = R([vbslq_u32(t61[0], t63[0], res[0])]);
			live = R([vbicq_u32(live[0], t61[0])]);
		}
		let t64: R<1> = R([vandq_u32(live[0], vcleq_u32(t55[0], vdupq_n_u32(2)))]);
		if any(&t64) {
			let t65 = splat(10u32);
			let t66 = if4a548d2324559dc(l, lid0, t64, t65, &mut (*x2));
			let t67 = splat(t66);
			res = R([vbslq_u32(t64[0], t67[0], res[0])]);
			live = R([vbicq_u32(live[0], t64[0])]);
		}
		let t68: R<1> = R([vandq_u32(live[0], vcleq_u32(t55[0], vdupq_n_u32(3)))]);
		if any(&t68) {
			let t69 = splat(9u32);
			let t70 = if4a548d2324559dc(l, lid0, t68, t69, &mut (*x2));
			let t71 = splat(t70);
			res = R([vbslq_u32(t68[0], t71[0], res[0])]);
			live = R([vbicq_u32(live[0], t68[0])]);
		}
		let t72: R<1> = R([vandq_u32(live[0], vcleq_u32(t55[0], vdupq_n_u32(4)))]);
		if any(&t72) {
			let t73 = splat(13u32);
			let t74 = if4a548d2324559dc(l, lid0, t72, t73, &mut (*x2));
			let t75 = splat(t74);
			res = R([vbslq_u32(t72[0], t75[0], res[0])]);
			live = R([vbicq_u32(live[0], t72[0])]);
		}
		let t76: R<1> = R([vandq_u32(live[0], vcleq_u32(t55[0], vdupq_n_u32(5)))]);
		if any(&t76) {
			let t77 = ib3853bc0da892721(l, lid0, t76, x0, &mut (*x1));
			x7 = R([vbslq_u32(t76[0], t77[0], x7[0])]);
			let t78 = splat(4294967295u32);
			let t79: R<1> = R([vceqq_u32(x7[0], t78[0])]);
			let mut t80 = Z1;
			let t81: R<1> = R([vandq_u32(t76[0], t79[0])]);
			let t82: R<1> = R([vbicq_u32(t76[0], t79[0])]);
			{
				t80 = R([vbslq_u32(t81[0], t78[0], t80[0])]);
			}
			if any(&t82) {
				let t83 = if4a548d2324559dc(l, lid0, t82, x7, &mut (*x2));
				let t84 = splat(t83);
				t80 = R([vbslq_u32(t82[0], t84[0], t80[0])]);
			}
			res = R([vbslq_u32(t76[0], t80[0], res[0])]);
			live = R([vbicq_u32(live[0], t76[0])]);
		}
		let t85: R<1> = R([vandq_u32(live[0], vcleq_u32(t55[0], vdupq_n_u32(6)))]);
		if any(&t85) {
			let t86 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
			let t87: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t85[0], t87[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t88 = if4a548d2324559dc(l, lid0, t85, t7, &mut (*x2));
			let t89 = splat(t88);
			res = R([vbslq_u32(t85[0], t89[0], res[0])]);
			live = R([vbicq_u32(live[0], t85[0])]);
		}
	}
	res
}

/// `probe_price`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d7a85b38f0054ac(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64, x3: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x8] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = splat(x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x5[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = ibec9f87b41358bac(l, lid0, t0, t3, x5);
		x7 = (x2 as u32) & 15u32;
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		let t7 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t6, 80);
		let t8: R<1> = R([vtstq_u32(t7[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(t0[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(t0[0], t8[0])]);
		if any(&t10) {
			let mut t12 = splat(if x3 > 0u32 { u32::MAX } else { 0 });
			if (((x3) > (0u32))) {
				let t13 = ix_on(t10, t5);
				let t14 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t13, 80);
				let t15 = t14 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x7)) as u64);
				let t16 = lda_u64(t15, t10);
				t12 = ne64(t16, splat64(0u64));
			}
			let t17: R<1> = R([vshrq_n_u32::<31>(t12[0])]);
			t9 = R([vbslq_u32(t10[0], t17[0], t9[0])]);
		}
		if any(&t11) {
			let t18: R<1>;
			let t19 = bits(&t11);
			if t19.count_ones() <= 2 {
				let mut t20 = [0u32; 16];
				let mut t21 = t19;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22: *const u8 = ((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t23 = i1b7af77037dc3ee4(l, lid0, splat(u32::MAX), t22, x2, x3);
					t20[j] = if t23 { u32::MAX } else { 0 };
				}
				t18 = core::mem::transmute::<[u32; 16], R<1>>(t20);
			} else {
				let t24 = splat64(x2);
				let t25 = splat(x3);
				t18 = i5093f62fac1faeec(l, lid0, t11, t4.as_ptr() as *const u8, 0u32, t24, t25);
			}
			let t26: R<1> = R([vshrq_n_u32::<31>(t18[0])]);
			t9 = R([vbslq_u32(t11[0], t26[0], t9[0])]);
		}
		x8 = R([vtstq_u32(t9[0], t9[0])]);
		let mut t27 = Z2;
		let t28: R<1> = R([vandq_u32(t0[0], x8[0])]);
		let t29: R<1> = R([vbicq_u32(t0[0], x8[0])]);
		{
			let t30 = splat64(1u64);
			t27 = R(core::array::from_fn(|r| vbslq_u32(t28[0], t30[r], t27[r])));
		}
		if any(&t29) {
			let t31 = ix_on(t29, t5);
			let t32 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t31, 80);
			let t33 = ix_on(t29, t5);
			let t34 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t33, 80);
			let t35: R<1> = R([vsubq_u32(t32[0], t34[0])]);
			let t36 = cat_w(lo(t35), Z1);
			t27 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t36[r], t27[r])));
		}
		let t37 = x4 + t27;
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t37[r], x4[r])));
		let t38 = ix_on(t0, t5);
		x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t38, 80);
		let t39: R<1> = R([vandq_u32(t0[0], live[0])]);
	}
	res = x4;
	return res;
}

/// `wv_refuse`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d994228bff00758(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, arg5: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(324u64);
	let t1 = Z1;
	let t2 = splat(x2);
	let t3 = ia1a11fd4cae6e899(l, lid0, live, t0, t1, t2);
	(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x2);
}

/// `span_set`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dbf0ffad259971c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) {
	let mut x5: i64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x5 = (x1 & (!x4.wrapping_sub(1u32))) as i64;
	let t0: i32;
	if ((x3) == (0u32)) {
		t0 = 0i32;
	} else {
		t0 = (x2 as i64).wrapping_sub(x5).checked_div(x4 as i64).unwrap_or(0) as i32;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut i32).write_unaligned(t0);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x3);
}

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ddaa0ed60ef9f97(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4 = [[0u8; 200]; 16];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0i32 as usize;
	let t1 = ia81eba4c8d929ec7(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	x5 = i22b83cefbc4407b8(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x5[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t7 = t3;
		loop {
			let t8: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t7 = R([vandq_u32(t7[0], t8[0])]);
			if !any(&t7) { break; }
			let t9 = splat(x7);
			let t10 = ida951a5a039503cf(l, lid0, t7, x0, x1, x5, t9);
			let t11 = x7 as usize;
			let t12 = eq64(t10, (*x2)[t11]);
			x6 = R([vbslq_u32(t7[0], t12[0], x6[0])]);
			let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
			let t14 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t15: R<1> = R([vmvnq_u32(x6[0])]);
		let t16: R<1> = R([vandq_u32(t3[0], t15[0])]);
		if any(&t16) {
			t6 = R([vorrq_u32(t6[0], t16[0])]);
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t17) {
			let t18 = splat(4u32);
			let t19 = ida951a5a039503cf(l, lid0, t17, x0, x1, x5, t18);
			let t20: R<1> = R([t19[0]]);
			(*x3)[0] = R([vbslq_u32(t17[0], t20[0], (*x3)[0][0])]);
			let t21 = splat(5u32);
			let t22 = ida951a5a039503cf(l, lid0, t17, x0, x1, x5, t21);
			let t23: R<1> = R([t22[0]]);
			(*x3)[1] = R([vbslq_u32(t17[0], t23[0], (*x3)[1][0])]);
			let t24 = splat(6u32);
			let t25 = ida951a5a039503cf(l, lid0, t17, x0, x1, x5, t24);
			let t26: R<1> = R([t25[0]]);
			(*x3)[2] = R([vbslq_u32(t17[0], t26[0], (*x3)[2][0])]);
			let t27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t17[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t28: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t29 = i22b83cefbc4407b8(l, lid0, t28, x4.as_mut_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t28[0], t29[0], x5[0])]);
		t3 = R([vandq_u32(t3[0], live[0])]);
	}
	if any(&live) {
		let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t30[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_count_before`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0df9678335334baa(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x1 as usize as u64);
	x6 = i5fc9e3d704c246fd(l, lid0, live, t0, x5, 2u32);
	x7 = i8ef240d1552d248c(l, lid0, live, arg0, x2, x3, x4, x6);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(x7[0], t1[0])]);
	let mut t3 = Z2;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat64(0i64 as u64);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t6[r], t3[r])));
	}
	if any(&t5) {
		let t7 = splat64(arg0 as usize as u64);
		let t8 = ida951a5a039503cf(l, lid0, t5, t7, x6, x7, x4);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t8[r], t3[r])));
	}
	res = t3;
	return res;
}

/// `kill_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e2a76dc9c2b1481(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> u32 {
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
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x6 = x4.wrapping_mul(16u32);
	x7 = x5.checked_div(x6).unwrap_or(0).wrapping_mul(x6);
	x8 = x5.checked_div(x4).unwrap_or(0).wrapping_mul(x4);
	x9 = (x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x5)) as u64) as usize) as *const u32).read_unaligned();
	x10 = x7.wrapping_add(x5.wrapping_sub(x8));
	let t0: u32;
	if (((x3).wrapping_sub(x7)) < (x6)) {
		t0 = x3;
	} else {
		t0 = x7.wrapping_add(x6);
	}
	x11 = t0;
	x12 = x7;
	't1: loop {
		if !(x12 < x11) { break; }
		't2: {
			if ((x12) == (x8)) {
				break 't2;
			}
			x13 = x12;
			let t3: u32;
			if (((x11).wrapping_sub(x12)) < (x4)) {
				t3 = x11;
			} else {
				t3 = x12.wrapping_add(x4);
			}
			x14 = t3;
			loop {
				if !(x13 < x14) { break; }
				x15 = x13.wrapping_add(x14).checked_div(2u32).unwrap_or(0);
				let t4: u32 = (x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x15)) as u64) as usize) as *const u32).read_unaligned();
				let t5 = i77a8abf871356497(l, lid0, splat(u32::MAX), x0, t4, x9);
				if t5 {
					x13 = x15.wrapping_add(1u32);
				} else {
					x14 = x15;
				}
			}
			x10 = x10.wrapping_add(x13.wrapping_sub(x12));
		}
		x12 = x12.wrapping_add(x4);
	}
	res = x10;
	return res;
}

/// `wave_map_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e9da8d894ebb6b6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1eb34e55893f8a91(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1eb34e55893f8a91(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_atomic_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ea53484ad1218db(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
	let mut t2 = [0u32; 16];
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0))]);
	return res;
}

/// `wv_xwalk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0eec624a04587098(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x14 = [[0u8; 200]; 16];
	let mut x28 = [[0u8; 200]; 16];
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x32, mut x33, mut x36, mut x37] = [Z1; 27];
	let [mut x19, mut x30] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x5 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = Z1;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8: R<1> = R([vceqq_u32(x5[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		res = R([vbslq_u32(t9[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 120);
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
				let t18 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t12 = i4e7f85ed6c92bde8(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20: R<1> = R([vcneq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 120);
			let t24: R<1>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(t23);
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				t24 = i4e7f85ed6c92bde8(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 120);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 120);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 120);
			let t37: R<1>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
				let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t36);
				let mut t41 = [0u32; 16];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t41);
			} else {
				t37 = i5eb6b67aede8ef98(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<1> = R([t37[0]]);
			let t45 = t32 + cat_w(t44, Z1);
			let t46 = lda_u32(t45, t21);
			let t47: R<1>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t24);
				let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
				let mut t52 = [0u32; 16];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
			} else {
				t47 = i8a70d4d3166e613b(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 120);
			let t57: R<1>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
				let t60 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t61 = [0u32; 16];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t64 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = core::mem::transmute::<[u32; 16], R<1>>(t61);
			} else {
				t57 = i67450eabfa9fb49f(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x8 = t57;
			let t65: R<1> = R([vceqq_u32(x7[0], t7[0])]);
			let t66: R<1> = R([vandq_u32(t21[0], t65[0])]);
			if any(&t66) {
				let t67: R<1> = R([vcneq_u32(x8[0], t7[0])]);
				let mut t68 = Z1;
				let t69: R<1> = R([vandq_u32(t66[0], t67[0])]);
				let t70: R<1> = R([vbicq_u32(t66[0], t67[0])]);
				if any(&t69) {
					let t71 = i8a1391df3b7986bd(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
					t68 = R([vbslq_u32(t69[0], t71[0], t68[0])]);
				}
				{
					t68 = R([vbslq_u32(t70[0], t6[0], t68[0])]);
				}
				res = R([vbslq_u32(t66[0], t68[0], res[0])]);
				live = R([vbicq_u32(live[0], t66[0])]);
			}
			let t72: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t72) {
				let t73 = ix_on(t72, t0);
				let t74 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t73, 120);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 32]>(t74);
					let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t77[16 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = core::mem::transmute::<[u32; 16], R<1>>(t79);
				} else {
					t75 = i4e7f85ed6c92bde8(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = R([vceqq_u32(t75[0], t82[0])]);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 120);
				let t85: R<1>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = core::mem::transmute::<R<2>, [u32; 32]>(t84);
					let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t89 = [0u32; 16];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t87[16 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = core::mem::transmute::<[u32; 16], R<1>>(t89);
				} else {
					t85 = i5fc9e3d704c246fd(l, lid0, t72, t84, x5, 2u32);
				}
				x10 = t85;
				let t92: R<1> = R([vceqq_u32(x10[0], t7[0])]);
				let t93: R<1> = R([vandq_u32(x9[0], t92[0])]);
				let t94: R<1> = R([vandq_u32(t72[0], t93[0])]);
				{
					res = R([vbslq_u32(t94[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t94[0])]);
				}
				let t95: R<1> = R([vandq_u32(t72[0], live[0])]);
				if any(&t95) {
					let mut t96 = Z1;
					let t97: R<1> = R([vandq_u32(t95[0], x9[0])]);
					let t98: R<1> = R([vbicq_u32(t95[0], x9[0])]);
					if any(&t97) {
						let t99 = ix_on(t97, t0);
						let t100 = ld_u64(x0b as *const u8, t99, 120);
						let t101: R<1>;
						let t102 = bits(&t97);
						if t102.count_ones() <= 2 {
							let t103 = core::mem::transmute::<R<2>, [u32; 32]>(t100);
							let t104 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
							let mut t105 = [0u32; 16];
							let mut t106 = t102;
							while t106 != 0 {
								let j = t106.trailing_zeros() as usize;
								t106 &= t106 - 1;
								let t107 = ia7bc528bb6d1a2df(l, lid0, splat(u32::MAX), ((t103[16 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, t104[j]);
								t105[j] = vgetq_lane_u32::<0>(t107[0]);
							}
							t101 = core::mem::transmute::<[u32; 16], R<1>>(t105);
						} else {
							t101 = idd596da06f27e3b6(l, lid0, t97, t100, x10);
						}
						t96 = R([vbslq_u32(t97[0], t101[0], t96[0])]);
					}
					{
						t96 = R([vbslq_u32(t98[0], t6[0], t96[0])]);
					}
					x11 = t96;
					let t108 = ix_on(t95, t0);
					let t109 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t108, 120);
					let t110: R<1>;
					let t111 = bits(&t95);
					if t111.count_ones() <= 2 {
						let t112 = core::mem::transmute::<R<2>, [u32; 32]>(t109);
						let t113 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t114 = [0u32; 16];
						let mut t115 = t111;
						while t115 != 0 {
							let j = t115.trailing_zeros() as usize;
							t115 &= t115 - 1;
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t117 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t112[16 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = core::mem::transmute::<[u32; 16], R<1>>(t114);
					} else {
						t110 = i67450eabfa9fb49f(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 120);
					let t120: R<1>;
					let t121 = bits(&t95);
					if t121.count_ones() <= 2 {
						let t122 = core::mem::transmute::<R<2>, [u32; 32]>(t119);
						let t123 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t124 = [0u32; 16];
						let mut t125 = t121;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t122[16 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j]);
							t124[j] = t126;
						}
						t120 = core::mem::transmute::<[u32; 16], R<1>>(t124);
					} else {
						t120 = i4e7f85ed6c92bde8(l, lid0, t95, t119, x1);
					}
					let t127 = splat(3u32);
					let t128: R<1> = R([vceqq_u32(t120[0], t127[0])]);
					let t129: R<1> = R([vandq_u32(t95[0], t128[0])]);
					let mut t130: R<1> = t128;
					if any(&t129) {
						let t131 = ix_on(t129, t0);
						let t132 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t131, 120);
						let t133 = ix_on(t129, t0);
						let t134 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t133, 120);
						let t135 = ix_on(t129, t0);
						let t136 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t135, 120);
						let t137: R<1>;
						let t138 = bits(&t129);
						if t138.count_ones() <= 2 {
							let t139 = core::mem::transmute::<R<2>, [u32; 32]>(t134);
							let t140 = core::mem::transmute::<R<1>, [u32; 16]>(t136);
							let mut t141 = [0u32; 16];
							let mut t142 = t138;
							while t142 != 0 {
								let j = t142.trailing_zeros() as usize;
								t142 &= t142 - 1;
								let t143 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t139[16 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t140[j], 2u32);
								t141[j] = t143;
							}
							t137 = core::mem::transmute::<[u32; 16], R<1>>(t141);
						} else {
							t137 = i5eb6b67aede8ef98(l, lid0, t129, t134, t136, t19);
						}
						let t144: R<1> = R([t137[0]]);
						let t145 = t132 + cat_w(t144, Z1);
						let t146 = lda_u32(t145, t129);
						let t147 = splat(0i32 as u32);
						let t148: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t146[0]), vreinterpretq_s32_u32(t147[0]))]);
						t130 = R([vbslq_u32(t129[0], t148[0], t130[0])]);
					}
					x13 = t130;
					let t149 = i01d2212b74cc8ab5(l, lid0, t95, x0b, x0i, x1, x5, x7);
					let t150 = core::mem::transmute::<R<1>, [u32; 16]>(t95);
					for j in 0..16 { if t150[j] != 0 { core::ptr::copy(((t149.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
					let t151 = bits(&t95);
					if t151.count_ones() <= 2 {
						let t152 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let t153 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t154 = t151;
						while t154 != 0 {
							let j = t154.trailing_zeros() as usize;
							t154 &= t154 - 1;
							let t155: *const u8 = ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							id0e1e64fd7711eec(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t155, t152[j], t153[j]);
						}
					} else {
						i1aae6e44e869f7d2(l, lid0, t95, x0b, x0i, x14.as_mut_ptr() as *const u8, 0u32, x5, x12);
					}
					x15 = i22b83cefbc4407b8(l, lid0, t95, x14.as_mut_ptr() as *const u8, 0u32);
					let mut t156 = t95;
					loop {
						let t157: R<1> = R([vcneq_u32(x15[0], t7[0])]);
						t156 = R([vandq_u32(t156[0], t157[0])]);
						if !any(&t156) { break; }
						let mut t158 = Z1;
						let t159: R<1> = R([vandq_u32(t156[0], x9[0])]);
						let mut t160: R<1> = x9;
						if any(&t159) {
							let t161: R<1> = R([vcgeq_u32(x15[0], x11[0])]);
							let t162: R<1> = R([vbicq_u32(t159[0], t161[0])]);
							let mut t163: R<1> = t161;
							if any(&t162) {
								let t164 = ix_on(t162, t0);
								let t165 = ld_u64(x0b as *const u8, t164, 120);
								let t166 = idc6e3863b9722f4b(l, lid0, t162, t165, x10, x15);
								let t167: R<1> = R([vmvnq_u32(t166[0])]);
								t163 = R([vbslq_u32(t162[0], t167[0], t163[0])]);
							}
							t160 = R([vbslq_u32(t159[0], t163[0], t160[0])]);
						}
						let t168: R<1> = R([vandq_u32(t156[0], t160[0])]);
						if any(&t168) {
							t158 = R([vorrq_u32(t158[0], t168[0])]);
						}
						let t169: R<1> = R([vbicq_u32(vandq_u32(t156[0], live[0]), t158[0])]);
						if any(&t169) {
							let t170 = ib90c4d47ea2516d0(l, lid0, t169, x0b, x0i, x1, x5, x7, x15);
							let t171: R<1> = R([vmvnq_u32(t170[0])]);
							let t172: R<1> = R([vandq_u32(t169[0], t171[0])]);
							if any(&t172) {
								t158 = R([vorrq_u32(t158[0], t172[0])]);
							}
							let t173: R<1> = R([vbicq_u32(vandq_u32(t169[0], live[0]), t158[0])]);
							if any(&t173) {
								let t174: R<1> = R([vcneq_u32(x12[0], t7[0])]);
								let t175: R<1> = R([vandq_u32(t173[0], t174[0])]);
								let mut t176: R<1> = t174;
								if any(&t175) {
									let t177 = ix_on(t175, t0);
									let t178 = ld_u64(x0b as *const u8, t177, 120);
									let t179 = ix_on(t175, t0);
									let t180 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t179, 120);
									let t181 = i0cc5d985f9d9ae14(l, lid0, t175, t178, t180, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t182: R<1> = R([vmvnq_u32(t181[0])]);
									t176 = R([vbslq_u32(t175[0], t182[0], t176[0])]);
								}
								let t183: R<1> = R([vandq_u32(t173[0], t176[0])]);
								if any(&t183) {
									t158 = R([vorrq_u32(t158[0], t183[0])]);
								}
								let t184: R<1> = R([vbicq_u32(vandq_u32(t173[0], live[0]), t158[0])]);
								if any(&t184) {
									let t185: R<1>;
									let t186 = bits(&t184);
									if t186.count_ones() <= 2 {
										let t187 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t188 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
										let t189 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t190 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t191 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t192 = [0u32; 16];
										let mut t193 = t186;
										while t193 != 0 {
											let j = t193.trailing_zeros() as usize;
											t193 &= t193 - 1;
											let t194 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t187[j], t188[j], 1i32, ((t189[16 + j] as u64) << 32 | t189[j] as u64) as usize as *const u8, t190[j], t191[j]);
											t192[j] = t194;
										}
										t185 = core::mem::transmute::<[u32; 16], R<1>>(t192);
									} else {
										let t195 = splat(1i32 as u32);
										t185 = i7d81c2e89a7e7adf(l, lid0, t184, x0b, x0i, x1, x15, t195, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t184[0], t185[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t184[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t184[0])]);
									}
								}
							}
						}
						let t196: R<1> = R([vandq_u32(t156[0], live[0])]);
						let t197 = i22b83cefbc4407b8(l, lid0, t196, x14.as_mut_ptr() as *const u8, 0u32);
						x15 = R([vbslq_u32(t196[0], t197[0], x15[0])]);
						t156 = R([vandq_u32(t156[0], live[0])]);
					}
					let t198: R<1> = R([vandq_u32(t95[0], live[0])]);
					if any(&t198) {
						let t199: R<1> = R([vcneq_u32(x12[0], t7[0])]);
						let mut t200 = Z1;
						let t201: R<1> = R([vandq_u32(t198[0], t199[0])]);
						let t202: R<1> = R([vbicq_u32(t198[0], t199[0])]);
						if any(&t201) {
							let t203 = i8a1391df3b7986bd(l, lid0, t201, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t200 = R([vbslq_u32(t201[0], t203[0], t200[0])]);
						}
						{
							t200 = R([vbslq_u32(t202[0], x6[0], t200[0])]);
						}
						res = R([vbslq_u32(t198[0], t200[0], res[0])]);
						live = R([vbicq_u32(live[0], t198[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t204 = ix_on(live, t0);
			let t205 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t204, 120);
			let t206: R<1>;
			let t207 = bits(&live);
			if t207.count_ones() <= 2 {
				let t208 = core::mem::transmute::<R<2>, [u32; 32]>(t205);
				let t209 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t210 = [0u32; 16];
				let mut t211 = t207;
				while t211 != 0 {
					let j = t211.trailing_zeros() as usize;
					t211 &= t211 - 1;
					let t212: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t213 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t208[16 + j] as u64) << 32 | t208[j] as u64) as usize as *const u8, t212, t209[j]);
					t210[j] = t213;
				}
				t206 = core::mem::transmute::<[u32; 16], R<1>>(t210);
			} else {
				t206 = ia4ee76a0e62a3888(l, lid0, live, t205, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t206;
			let t214: R<1> = R([vcneq_u32(x16[0], t7[0])]);
			let t215: R<1> = R([vandq_u32(live[0], t214[0])]);
			if any(&t215) {
				let t216: R<1>;
				let t217 = bits(&t215);
				if t217.count_ones() <= 2 {
					let t218 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t219 = [0u32; 16];
					let mut t220 = t217;
					while t220 != 0 {
						let j = t220.trailing_zeros() as usize;
						t220 &= t220 - 1;
						let t221: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t222 = i652e6620f433241a(l, lid0, splat(u32::MAX), t221, t218[j]);
						t219[j] = t222;
					}
					t216 = core::mem::transmute::<[u32; 16], R<1>>(t219);
				} else {
					t216 = i91ca01abcac2a8ea(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t216;
				let t223: R<1>;
				let t224 = bits(&t215);
				if t224.count_ones() <= 2 {
					let t225 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t226 = [0u32; 16];
					let mut t227 = t224;
					while t227 != 0 {
						let j = t227.trailing_zeros() as usize;
						t227 &= t227 - 1;
						let t228: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t229 = i7081941516efe9cd(l, lid0, splat(u32::MAX), t228, t225[j]);
						t226[j] = t229;
					}
					t223 = core::mem::transmute::<[u32; 16], R<1>>(t226);
				} else {
					t223 = id13d1be244013cc4(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t223;
				let t230: R<1> = R([vcgeq_u32(x17[0], x18[0])]);
				let t231: R<1> = R([vandq_u32(t215[0], t230[0])]);
				{
					res = R([vbslq_u32(t231[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t231[0])]);
				}
				let t232: R<1> = R([vandq_u32(t215[0], live[0])]);
				if any(&t232) {
					let t233 = ix_on(t232, t0);
					let t234 = ld_u64(x0b as *const u8, t233, 120);
					let t235: R<2>;
					let t236 = bits(&t232);
					if t236.count_ones() <= 2 {
						let t237 = core::mem::transmute::<R<2>, [u32; 32]>(t234);
						let t238 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
						let mut t239 = [0u32; 32];
						let mut t240 = t236;
						while t240 != 0 {
							let j = t240.trailing_zeros() as usize;
							t240 &= t240 - 1;
							let t241: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t242 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t237[16 + j] as u64) << 32 | t237[j] as u64) as usize as *const u8, t241, t238[j]);
							let t243: u64 = t242 as usize as u64;
							t239[j] = t243 as u32;
							t239[16 + j] = (t243 >> 32) as u32;
						}
						t235 = core::mem::transmute::<[u32; 32], R<2>>(t239);
					} else {
						t235 = ib9ff796d2a6b1dca(l, lid0, t232, t234, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t235;
					let t244 = addrs_w(x19, t232);
					x20 = x17;
					let mut t245 = t232;
					loop {
						let t246: R<1> = R([vcltq_u32(x20[0], x18[0])]);
						t245 = R([vandq_u32(t245[0], t246[0])]);
						if !any(&t245) { break; }
						let mut t247 = Z1;
						let t248 = ix_on(t245, t0);
						let t249 = ld_u64(x0b as *const u8, t248, 120);
						let t250: R<2>;
						let t251 = bits(&t245);
						if t251.count_ones() <= 2 {
							let t252 = core::mem::transmute::<R<2>, [u32; 32]>(t249);
							let mut t253 = [0u32; 32];
							let mut t254 = t251;
							while t254 != 0 {
								let j = t254.trailing_zeros() as usize;
								t254 &= t254 - 1;
								let t255 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t252[16 + j] as u64) << 32 | t252[j] as u64) as usize as *const u8);
								let t256: u64 = t255 as usize as u64;
								t253[j] = t256 as u32;
								t253[16 + j] = (t256 >> 32) as u32;
							}
							t250 = core::mem::transmute::<[u32; 32], R<2>>(t253);
						} else {
							t250 = if3e1524c0f3aae82(l, lid0, t245, t249);
						}
						i3209f188cf4be756(l, lid0, t245, t250, 1u32);
						let t257 = i70f7633f29481e56(l, lid0, t245, x0b, x0i, x1, x19, x20);
						let t258: R<1> = R([vmvnq_u32(t257[0])]);
						let t259: R<1> = R([vandq_u32(t245[0], t258[0])]);
						if any(&t259) {
							t247 = R([vorrq_u32(t247[0], t259[0])]);
						}
						let t260: R<1> = R([vbicq_u32(vandq_u32(t245[0], live[0]), t247[0])]);
						if any(&t260) {
							let t261: R<1>;
							let t262 = bits(&t260);
							if t262.count_ones() <= 2 {
								let t263 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
								let t264 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let mut t265 = [0u32; 16];
								let mut t266 = t262;
								while t266 != 0 {
									let j = t266.trailing_zeros() as usize;
									t266 &= t266 - 1;
									let t267 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t263[16 + j] as u64) << 32 | t263[j] as u64) as usize as *const u8, t264[j]);
									t265[j] = t267 as u32;
								}
								t261 = core::mem::transmute::<[u32; 16], R<1>>(t265);
							} else {
								t261 = i1c16358baa90b734(l, lid0, t260, x19, x20);
							}
							let t268: R<1>;
							let t269 = bits(&t260);
							if t269.count_ones() <= 2 {
								let t270 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
								let t271 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let t272 = core::mem::transmute::<R<1>, [u32; 16]>(t261);
								let t273 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
								let t274 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t275 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t276 = [0u32; 16];
								let mut t277 = t269;
								while t277 != 0 {
									let j = t277.trailing_zeros() as usize;
									t277 &= t277 - 1;
									let t278 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t270[j], t271[j], t272[j] as i32, ((t273[16 + j] as u64) << 32 | t273[j] as u64) as usize as *const u8, t274[j], t275[j]);
									t276[j] = t278;
								}
								t268 = core::mem::transmute::<[u32; 16], R<1>>(t276);
							} else {
								t268 = i7d81c2e89a7e7adf(l, lid0, t260, x0b, x0i, x1, x20, t261, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t260[0], t268[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t260[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t260[0])]);
							}
						}
						let t279: R<1> = R([vandq_u32(t245[0], live[0])]);
						let t280 = x20;
						x20 = R([vsubq_u32(x20[0], t279[0])]);
						t245 = R([vandq_u32(t245[0], live[0])]);
					}
					let t281: R<1> = R([vandq_u32(t232[0], live[0])]);
					if any(&t281) {
						res = R([vbslq_u32(t281[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t281[0])]);
					}
				}
			}
			if any(&live) {
				let t282: R<1>;
				let t283 = bits(&live);
				if t283.count_ones() <= 2 {
					let mut t284 = [0u32; 16];
					let mut t285 = t283;
					while t285 != 0 {
						let j = t285.trailing_zeros() as usize;
						t285 &= t285 - 1;
						let t286: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t287 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), t286);
						t284[j] = if t287 { u32::MAX } else { 0 };
					}
					t282 = core::mem::transmute::<[u32; 16], R<1>>(t284);
				} else {
					t282 = iaa3ef0401bca74b0(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t288: R<1> = R([vmvnq_u32(t282[0])]);
				let t289: R<1> = R([vandq_u32(live[0], t288[0])]);
				{
					res = R([vbslq_u32(t289[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t289[0])]);
				}
				if any(&live) {
					let t290 = ix_on(live, t0);
					let t291 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t290, 120);
					let t292: R<1>;
					let t293 = bits(&live);
					if t293.count_ones() <= 2 {
						let t294 = core::mem::transmute::<R<2>, [u32; 32]>(t291);
						let t295 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t296 = [0u32; 16];
						let mut t297 = t293;
						while t297 != 0 {
							let j = t297.trailing_zeros() as usize;
							t297 &= t297 - 1;
							let t298 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t294[16 + j] as u64) << 32 | t294[j] as u64) as usize as *const u8, t295[j], 2u32);
							t296[j] = t298;
						}
						t292 = core::mem::transmute::<[u32; 16], R<1>>(t296);
					} else {
						t292 = i5fc9e3d704c246fd(l, lid0, live, t291, x5, 2u32);
					}
					x21 = R([vbslq_u32(live[0], t292[0], x21[0])]);
					let t299 = ix_on(live, t0);
					let t300 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t299, 120);
					let t301: R<1>;
					let t302 = bits(&live);
					if t302.count_ones() <= 2 {
						let t303 = core::mem::transmute::<R<2>, [u32; 32]>(t300);
						let t304 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t305 = [0u32; 16];
						let mut t306 = t302;
						while t306 != 0 {
							let j = t306.trailing_zeros() as usize;
							t306 &= t306 - 1;
							let t307 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t303[16 + j] as u64) << 32 | t303[j] as u64) as usize as *const u8, t304[j], 3u32);
							t305[j] = t307;
						}
						t301 = core::mem::transmute::<[u32; 16], R<1>>(t305);
					} else {
						t301 = i5fc9e3d704c246fd(l, lid0, live, t300, x5, 3u32);
					}
					x22 = t301;
					let t308 = ix_on(live, t0);
					let t309 = ld_u64(x0b as *const u8, t308, 120);
					let t310: R<1>;
					let t311 = bits(&live);
					if t311.count_ones() <= 2 {
						let t312 = core::mem::transmute::<R<2>, [u32; 32]>(t309);
						let t313 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t314 = [0u32; 16];
						let mut t315 = t311;
						while t315 != 0 {
							let j = t315.trailing_zeros() as usize;
							t315 &= t315 - 1;
							let t316 = ia7bc528bb6d1a2df(l, lid0, splat(u32::MAX), ((t312[16 + j] as u64) << 32 | t312[j] as u64) as usize as *const u8, t313[j]);
							t314[j] = vgetq_lane_u32::<0>(t316[0]);
						}
						t310 = core::mem::transmute::<[u32; 16], R<1>>(t314);
					} else {
						t310 = idd596da06f27e3b6(l, lid0, live, t309, x21);
					}
					x23 = t310;
					let t317 = ix_on(live, t0);
					let t318 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t317, 120);
					let t319: R<1>;
					let t320 = bits(&live);
					if t320.count_ones() <= 2 {
						let t321 = core::mem::transmute::<R<2>, [u32; 32]>(t318);
						let t322 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t323 = [0u32; 16];
						let mut t324 = t320;
						while t324 != 0 {
							let j = t324.trailing_zeros() as usize;
							t324 &= t324 - 1;
							let t325 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t321[16 + j] as u64) << 32 | t321[j] as u64) as usize as *const u8, t322[j]);
							t323[j] = if t325 { u32::MAX } else { 0 };
						}
						t319 = core::mem::transmute::<[u32; 16], R<1>>(t323);
					} else {
						t319 = i9b718872bf565273(l, lid0, live, t318, x1);
					}
					let mut t326 = Z1;
					let t327: R<1> = R([vandq_u32(live[0], t319[0])]);
					let t328: R<1> = R([vbicq_u32(live[0], t319[0])]);
					{
						let t329 = splat((-1i32) as u32);
						t326 = R([vbslq_u32(t327[0], t329[0], t326[0])]);
					}
					{
						let t330 = splat(1i32 as u32);
						t326 = R([vbslq_u32(t328[0], t330[0], t326[0])]);
					}
					x24 = t326;
					let t331: R<1>;
					let t332 = bits(&live);
					if t332.count_ones() <= 2 {
						let mut t333 = [0u32; 16];
						let mut t334 = t332;
						while t334 != 0 {
							let j = t334.trailing_zeros() as usize;
							t334 &= t334 - 1;
							let t335 = if718263cbbcbe798(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t333[j] = vgetq_lane_u32::<0>(t335[0]);
						}
						t331 = core::mem::transmute::<[u32; 16], R<1>>(t333);
					} else {
						t331 = i6d7a9f7e96c3eff3(l, lid0, live, x0b, x0i);
					}
					x25 = R([vbslq_u32(live[0], t331[0], x25[0])]);
					let t336: R<1>;
					let t337 = bits(&live);
					if t337.count_ones() <= 2 {
						let t338 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let t339 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let mut t340 = [0u32; 16];
						let mut t341 = t337;
						while t341 != 0 {
							let j = t341.trailing_zeros() as usize;
							t341 &= t341 - 1;
							let t342: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t343 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t342, t338[j] as i32, t339[j] != 0);
							t340[j] = if t343 { u32::MAX } else { 0 };
						}
						t336 = core::mem::transmute::<[u32; 16], R<1>>(t340);
					} else {
						t336 = ied8bc0491e164e28(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t336;
					let t344: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
					let t345: R<1>;
					let t346 = bits(&live);
					if t346.count_ones() <= 2 {
						let t347 = core::mem::transmute::<R<1>, [u32; 16]>(t344);
						let t348 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let mut t349 = [0u32; 16];
						let mut t350 = t346;
						while t350 != 0 {
							let j = t350.trailing_zeros() as usize;
							t350 &= t350 - 1;
							let t351: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t352 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t351, t347[j] as i32, t348[j] != 0);
							t349[j] = if t352 { u32::MAX } else { 0 };
						}
						t345 = core::mem::transmute::<[u32; 16], R<1>>(t349);
					} else {
						t345 = ied8bc0491e164e28(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t344, x25);
					}
					x27 = t345;
					let t353: R<1> = R([vceqq_u32(x22[0], t7[0])]);
					let t354: R<1> = R([vandq_u32(live[0], t353[0])]);
					if any(&t354) {
						let t355: R<1> = R([vceqq_u32(x21[0], t7[0])]);
						let t356: R<1> = R([vmvnq_u32(x27[0])]);
						let t357: R<1> = R([vorrq_u32(t355[0], t356[0])]);
						let t358: R<1> = R([vandq_u32(t354[0], t357[0])]);
						{
							res = R([vbslq_u32(t358[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t358[0])]);
						}
						let t359: R<1> = R([vandq_u32(t354[0], live[0])]);
						if any(&t359) {
							let t360 = ix_on(t359, t0);
							let t361 = ld_u64(x0b as *const u8, t360, 120);
							let t362 = i0533ed96cd310afb(l, lid0, t359, t361, x21);
							let t363 = core::mem::transmute::<R<1>, [u32; 16]>(t359);
							for j in 0..16 { if t363[j] != 0 { core::ptr::copy(((t362.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
							x29 = i22b83cefbc4407b8(l, lid0, t359, x28.as_mut_ptr() as *const u8, 0u32);
							let mut t364 = t359;
							loop {
								let t365: R<1> = R([vcneq_u32(x29[0], t7[0])]);
								t364 = R([vandq_u32(t364[0], t365[0])]);
								if !any(&t364) { break; }
								let mut t366 = Z1;
								let t367 = ib90c4d47ea2516d0(l, lid0, t364, x0b, x0i, x1, x5, x21, x29);
								let t368: R<1> = R([vmvnq_u32(t367[0])]);
								let t369: R<1> = R([vbicq_u32(t364[0], t368[0])]);
								let mut t370: R<1> = t368;
								if any(&t369) {
									let t371 = i543ed304e06db929(l, lid0, t369, x0b, x0i, x1, x5, x29, -1i32);
									let t372: R<1> = R([vmvnq_u32(t371[0])]);
									t370 = R([vbslq_u32(t369[0], t372[0], t370[0])]);
								}
								let t373: R<1> = R([vandq_u32(t364[0], t370[0])]);
								if any(&t373) {
									t366 = R([vorrq_u32(t366[0], t373[0])]);
								}
								let t374: R<1> = R([vbicq_u32(vandq_u32(t364[0], live[0]), t366[0])]);
								if any(&t374) {
									let t375: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
									let t376: R<1>;
									let t377 = bits(&t374);
									if t377.count_ones() <= 2 {
										let t378 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t379 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
										let t380 = core::mem::transmute::<R<1>, [u32; 16]>(t375);
										let t381 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t382 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t383 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t384 = [0u32; 16];
										let mut t385 = t377;
										while t385 != 0 {
											let j = t385.trailing_zeros() as usize;
											t385 &= t385 - 1;
											let t386 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t378[j], t379[j], t380[j] as i32, ((t381[16 + j] as u64) << 32 | t381[j] as u64) as usize as *const u8, t382[j], t383[j]);
											t384[j] = t386;
										}
										t376 = core::mem::transmute::<[u32; 16], R<1>>(t384);
									} else {
										t376 = i7d81c2e89a7e7adf(l, lid0, t374, x0b, x0i, x1, x29, t375, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t374[0], t376[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t374[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t374[0])]);
									}
								}
								let t387: R<1> = R([vandq_u32(t364[0], live[0])]);
								let t388 = i22b83cefbc4407b8(l, lid0, t387, x28.as_mut_ptr() as *const u8, 0u32);
								x29 = R([vbslq_u32(t387[0], t388[0], x29[0])]);
								t364 = R([vandq_u32(t364[0], live[0])]);
							}
							let t389: R<1> = R([vandq_u32(t359[0], live[0])]);
							if any(&t389) {
								res = R([vbslq_u32(t389[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t389[0])]);
							}
						}
					}
					if any(&live) {
						let t390 = ix_on(live, t0);
						let t391 = ld_u64(x0b as *const u8, t390, 120);
						let t392: R<2>;
						let t393 = bits(&live);
						if t393.count_ones() <= 2 {
							let t394 = core::mem::transmute::<R<2>, [u32; 32]>(t391);
							let mut t395 = [0u32; 32];
							let mut t396 = t393;
							while t396 != 0 {
								let j = t396.trailing_zeros() as usize;
								t396 &= t396 - 1;
								let t397 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t394[16 + j] as u64) << 32 | t394[j] as u64) as usize as *const u8);
								let t398: u64 = t397 as usize as u64;
								t395[j] = t398 as u32;
								t395[16 + j] = (t398 >> 32) as u32;
							}
							t392 = core::mem::transmute::<[u32; 32], R<2>>(t395);
						} else {
							t392 = if3e1524c0f3aae82(l, lid0, live, t391);
						}
						x30 = t392;
						let t399 = addrs_w(x30, live);
						x31 = R([vbslq_u32(live[0], x23[0], x31[0])]);
						let mut t400 = Z1;
						let t401: R<1> = R([vandq_u32(live[0], x26[0])]);
						let t402: R<1> = R([vbicq_u32(live[0], x26[0])]);
						if any(&t401) {
							let t403 = ix_on(t401, t0);
							let t404 = ld_u64(x0b as *const u8, t403, 120);
							let t405: R<1>;
							let t406 = bits(&t401);
							if t406.count_ones() <= 2 {
								let t407 = core::mem::transmute::<R<2>, [u32; 32]>(t404);
								let t408 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
								let mut t409 = [0u32; 16];
								let mut t410 = t406;
								while t410 != 0 {
									let j = t410.trailing_zeros() as usize;
									t410 &= t410 - 1;
									let t411 = ia7bc528bb6d1a2df(l, lid0, splat(u32::MAX), ((t407[16 + j] as u64) << 32 | t407[j] as u64) as usize as *const u8, t408[j]);
									t409[j] = vgetq_lane_u32::<0>(t411[0]);
								}
								t405 = core::mem::transmute::<[u32; 16], R<1>>(t409);
							} else {
								t405 = idd596da06f27e3b6(l, lid0, t401, t404, x22);
							}
							t400 = R([vbslq_u32(t401[0], t405[0], t400[0])]);
						}
						{
							t400 = R([vbslq_u32(t402[0], x23[0], t400[0])]);
						}
						x32 = R([vbslq_u32(live[0], t400[0], x32[0])]);
						let mut t412 = live;
						loop {
							let t413: R<1> = R([vcltq_u32(x31[0], x32[0])]);
							t412 = R([vandq_u32(t412[0], t413[0])]);
							if !any(&t412) { break; }
							let mut t414 = Z1;
							i3209f188cf4be756(l, lid0, t412, x30, 1u32);
							let t415 = ix_on(t412, t0);
							let t416 = ld_u64(x0b as *const u8, t415, 120);
							let t417 = idc6e3863b9722f4b(l, lid0, t412, t416, x22, x31);
							let t418: R<1> = R([vmvnq_u32(t417[0])]);
							let t419: R<1> = R([vbicq_u32(t412[0], t418[0])]);
							let mut t420: R<1> = t418;
							if any(&t419) {
								let t421 = ib90c4d47ea2516d0(l, lid0, t419, x0b, x0i, x1, x5, x22, x31);
								let t422: R<1> = R([vmvnq_u32(t421[0])]);
								t420 = R([vbslq_u32(t419[0], t422[0], t420[0])]);
							}
							let t423: R<1> = R([vbicq_u32(t412[0], t420[0])]);
							let mut t424: R<1> = t420;
							if any(&t423) {
								let t425 = i543ed304e06db929(l, lid0, t423, x0b, x0i, x1, x5, x31, 1i32);
								let t426: R<1> = R([vmvnq_u32(t425[0])]);
								t424 = R([vbslq_u32(t423[0], t426[0], t424[0])]);
							}
							let t427: R<1> = R([vandq_u32(t412[0], t424[0])]);
							if any(&t427) {
								t414 = R([vorrq_u32(t414[0], t427[0])]);
							}
							let t428: R<1> = R([vbicq_u32(vandq_u32(t412[0], live[0]), t414[0])]);
							if any(&t428) {
								let t429: R<1>;
								let t430 = bits(&t428);
								if t430.count_ones() <= 2 {
									let t431 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
									let t432 = core::mem::transmute::<R<1>, [u32; 16]>(x31);
									let t433 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t434 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
									let t435 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t436 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
									let mut t437 = [0u32; 16];
									let mut t438 = t430;
									while t438 != 0 {
										let j = t438.trailing_zeros() as usize;
										t438 &= t438 - 1;
										let t439 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t431[j], t432[j], t433[j] as i32, ((t434[16 + j] as u64) << 32 | t434[j] as u64) as usize as *const u8, t435[j], t436[j]);
										t437[j] = t439;
									}
									t429 = core::mem::transmute::<[u32; 16], R<1>>(t437);
								} else {
									t429 = i7d81c2e89a7e7adf(l, lid0, t428, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t428[0], t429[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t428[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t428[0])]);
								}
							}
							let t440: R<1> = R([vandq_u32(t412[0], live[0])]);
							let t441 = x31;
							x31 = R([vsubq_u32(x31[0], t440[0])]);
							t412 = R([vandq_u32(t412[0], live[0])]);
						}
						if any(&live) {
							let t442: R<1> = R([vceqq_u32(x21[0], t7[0])]);
							let t443: R<1> = R([vmvnq_u32(x27[0])]);
							let t444: R<1> = R([vorrq_u32(t442[0], t443[0])]);
							let t445: R<1> = R([vandq_u32(live[0], t444[0])]);
							{
								res = R([vbslq_u32(t445[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t445[0])]);
							}
							if any(&live) {
								x33 = R([vbslq_u32(live[0], x22[0], x33[0])]);
								let mut t446 = live;
								loop {
									let t447: R<1> = R([vcneq_u32(x33[0], t7[0])]);
									let t448: R<1> = R([vcneq_u32(x33[0], x21[0])]);
									let t449: R<1> = R([vandq_u32(t447[0], t448[0])]);
									t446 = R([vandq_u32(t446[0], t449[0])]);
									if !any(&t446) { break; }
									let t450 = ix_on(t446, t0);
									let t451 = ld_u64(x0b as *const u8, t450, 120);
									let t452 = ibec9f87b41358bac(l, lid0, t446, t451, x33);
									let t453 = iota(0u32);
									let t454 = ix_on(t446, t453);
									let t455 = ld_u32((t452.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t454, 80);
									x33 = R([vbslq_u32(t446[0], t455[0], x33[0])]);
								}
								let t456: R<1> = R([vceqq_u32(x33[0], x21[0])]);
								let t457: R<1> = R([vandq_u32(live[0], t456[0])]);
								if any(&t457) {
									x33 = x22;
									let mut t458 = t457;
									loop {
										let t459: R<1> = R([vcneq_u32(x33[0], x21[0])]);
										t458 = R([vandq_u32(t458[0], t459[0])]);
										if !any(&t458) { break; }
										let mut t460 = Z1;
										let t461 = ix_on(t458, t0);
										let t462 = ld_u64(x0b as *const u8, t461, 120);
										let t463 = ibec9f87b41358bac(l, lid0, t458, t462, x33);
										x35 = 0u32;
										let t464: R<1>;
										let t465 = bits(&t458);
										if t465.count_ones() <= 2 {
											let mut t466 = [0u32; 16];
											let mut t467 = t465;
											while t467 != 0 {
												let j = t467.trailing_zeros() as usize;
												t467 &= t467 - 1;
												let t468: *const u8 = ((t463.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t469 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t468);
												t466[j] = t469;
											}
											t464 = core::mem::transmute::<[u32; 16], R<1>>(t466);
										} else {
											t464 = i042de1e4b481dca5(l, lid0, t458, t463.as_ptr() as *const u8, 0u32);
										}
										x36 = t464;
										let mut t470 = t458;
										loop {
											let t471 = splat(x35);
											let t472: R<1> = R([vcltq_u32(t471[0], x36[0])]);
											t470 = R([vandq_u32(t470[0], t472[0])]);
											if !any(&t470) { break; }
											let mut t473 = Z1;
											i3209f188cf4be756(l, lid0, t470, x30, 1u32);
											let t474 = ix_on(t470, t0);
											let t475 = ld_u64(x0b as *const u8, t474, 120);
											let t476 = splat(x35);
											x37 = i5664d5d910963c65(l, lid0, t470, t475, t463.as_ptr() as *const u8, 0u32, t476);
											let t477: R<1> = R([vceqq_u32(x37[0], t7[0])]);
											let t478: R<1> = R([vcgeq_u32(x37[0], x23[0])]);
											let t479: R<1> = R([vorrq_u32(t477[0], t478[0])]);
											let t480: R<1> = R([vbicq_u32(t470[0], t479[0])]);
											let mut t481: R<1> = t479;
											if any(&t480) {
												let t482 = ix_on(t480, t0);
												let t483 = ld_u64(x0b as *const u8, t482, 120);
												let t484 = iota(0u32);
												let t485 = ix_on(t480, t484);
												let t486 = ld_u32((t463.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t485, 80);
												let t487 = idc6e3863b9722f4b(l, lid0, t480, t483, t486, x37);
												let t488: R<1> = R([vmvnq_u32(t487[0])]);
												t481 = R([vbslq_u32(t480[0], t488[0], t481[0])]);
											}
											let t489: R<1> = R([vbicq_u32(t470[0], t481[0])]);
											let mut t490: R<1> = t481;
											if any(&t489) {
												let t491 = ib90c4d47ea2516d0(l, lid0, t489, x0b, x0i, x1, x5, x21, x37);
												let t492: R<1> = R([vmvnq_u32(t491[0])]);
												t490 = R([vbslq_u32(t489[0], t492[0], t490[0])]);
											}
											let t493: R<1> = R([vbicq_u32(t470[0], t490[0])]);
											let mut t494: R<1> = t490;
											if any(&t493) {
												let t495 = i543ed304e06db929(l, lid0, t493, x0b, x0i, x1, x5, x37, -1i32);
												let t496: R<1> = R([vmvnq_u32(t495[0])]);
												t494 = R([vbslq_u32(t493[0], t496[0], t494[0])]);
											}
											let t497: R<1> = R([vandq_u32(t470[0], t494[0])]);
											if any(&t497) {
												t473 = R([vorrq_u32(t473[0], t497[0])]);
											}
											let t498: R<1> = R([vbicq_u32(vandq_u32(t470[0], live[0]), t473[0])]);
											if any(&t498) {
												let t499: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
												let t500: R<1>;
												let t501 = bits(&t498);
												if t501.count_ones() <= 2 {
													let t502 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
													let t503 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
													let t504 = core::mem::transmute::<R<1>, [u32; 16]>(t499);
													let t505 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
													let t506 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
													let t507 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
													let mut t508 = [0u32; 16];
													let mut t509 = t501;
													while t509 != 0 {
														let j = t509.trailing_zeros() as usize;
														t509 &= t509 - 1;
														let t510 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t502[j], t503[j], t504[j] as i32, ((t505[16 + j] as u64) << 32 | t505[j] as u64) as usize as *const u8, t506[j], t507[j]);
														t508[j] = t510;
													}
													t500 = core::mem::transmute::<[u32; 16], R<1>>(t508);
												} else {
													t500 = i7d81c2e89a7e7adf(l, lid0, t498, x0b, x0i, x1, x37, t499, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t498[0], t500[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t498[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t498[0])]);
												}
											}
											let t511: R<1> = R([vandq_u32(t470[0], live[0])]);
											let t512 = x35;
											x35 = x35.wrapping_add(1u32);
											t470 = R([vandq_u32(t470[0], live[0])]);
										}
										let t513: R<1> = R([vbicq_u32(vandq_u32(t458[0], live[0]), t460[0])]);
										if any(&t513) {
											let t514 = iota(0u32);
											let t515 = ix_on(t513, t514);
											let t516 = ld_u32((t463.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t515, 80);
											x33 = R([vbslq_u32(t513[0], t516[0], x33[0])]);
										}
										let t517: R<1> = R([vandq_u32(t458[0], live[0])]);
										t458 = R([vandq_u32(t458[0], live[0])]);
									}
									let t518: R<1> = R([vandq_u32(t457[0], live[0])]);
									if any(&t518) {
										res = R([vbslq_u32(t518[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t518[0])]);
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t519 = live;
									loop {
										let t520 = splat(x38);
										let t521: R<1> = R([vcltq_u32(t520[0], x23[0])]);
										t519 = R([vandq_u32(t519[0], t521[0])]);
										if !any(&t519) { break; }
										let mut t522 = Z1;
										i3209f188cf4be756(l, lid0, t519, x30, 1u32);
										let t523 = ix_on(t519, t0);
										let t524 = ld_u64(x0b as *const u8, t523, 120);
										let t525 = splat(x38);
										let t526 = idc6e3863b9722f4b(l, lid0, t519, t524, x21, t525);
										let t527: R<1> = R([vmvnq_u32(t526[0])]);
										let t528: R<1> = R([vbicq_u32(t519[0], t527[0])]);
										let mut t529: R<1> = t527;
										if any(&t528) {
											let t530 = ix_on(t528, t0);
											let t531 = ld_u64(x0b as *const u8, t530, 120);
											let t532 = splat(x38);
											let t533 = idc6e3863b9722f4b(l, lid0, t528, t531, x22, t532);
											t529 = R([vbslq_u32(t528[0], t533[0], t529[0])]);
										}
										let t534: R<1> = R([vbicq_u32(t519[0], t529[0])]);
										let mut t535: R<1> = t529;
										if any(&t534) {
											let t536 = splat(x38);
											let t537 = ib90c4d47ea2516d0(l, lid0, t534, x0b, x0i, x1, x5, x21, t536);
											let t538: R<1> = R([vmvnq_u32(t537[0])]);
											t535 = R([vbslq_u32(t534[0], t538[0], t535[0])]);
										}
										let t539: R<1> = R([vbicq_u32(t519[0], t535[0])]);
										let mut t540: R<1> = t535;
										if any(&t539) {
											let t541 = splat(x38);
											let t542 = i543ed304e06db929(l, lid0, t539, x0b, x0i, x1, x5, t541, -1i32);
											let t543: R<1> = R([vmvnq_u32(t542[0])]);
											t540 = R([vbslq_u32(t539[0], t543[0], t540[0])]);
										}
										let t544: R<1> = R([vandq_u32(t519[0], t540[0])]);
										if any(&t544) {
											t522 = R([vorrq_u32(t522[0], t544[0])]);
										}
										let t545: R<1> = R([vbicq_u32(vandq_u32(t519[0], live[0]), t522[0])]);
										if any(&t545) {
											let t546: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
											let t547: R<1>;
											let t548 = bits(&t545);
											if t548.count_ones() <= 2 {
												let t549 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
												let t550 = core::mem::transmute::<R<1>, [u32; 16]>(t546);
												let t551 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
												let t552 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
												let t553 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
												let mut t554 = [0u32; 16];
												let mut t555 = t548;
												while t555 != 0 {
													let j = t555.trailing_zeros() as usize;
													t555 &= t555 - 1;
													let t556 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t549[j], x38, t550[j] as i32, ((t551[16 + j] as u64) << 32 | t551[j] as u64) as usize as *const u8, t552[j], t553[j]);
													t554[j] = t556;
												}
												t547 = core::mem::transmute::<[u32; 16], R<1>>(t554);
											} else {
												let t557 = splat(x38);
												t547 = i7d81c2e89a7e7adf(l, lid0, t545, x0b, x0i, x1, t557, t546, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t545[0], t547[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t545[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t545[0])]);
											}
										}
										let t558: R<1> = R([vandq_u32(t519[0], live[0])]);
										let t559 = x38;
										x38 = x38.wrapping_add(1u32);
										t519 = R([vandq_u32(t519[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], live[0])]);
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `wave_filter_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f0f66c31622a281(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
				if (((x20).wrapping_shr((28u32) as u32)) != (5u32)) {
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
		let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i8127d746dd807508(l, lid0, live, x11, x12, t24, x13, x18, 5u32);
		x23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't25: loop {
			if !(x28 < x13) { break; }
			't26: {
				let t27 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't26;
				}
				let t28 = i72c8acca3779576b(l, lid0, live, x11, x12, x28, x18);
				if t28 {
					let t29 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t30 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t31 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t32: bool = 5u32 == 1u32;
		if !t32 {
			t32 = 5u32 == 2u32;
		}
		let mut t33: bool = t32;
		if !t33 {
			t33 = 5u32 == 3u32;
		}
		if t33 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
}

/// `sk_byte`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f21845251b93e01(l: &Launch, lid0: u32, x0: *const u8) -> u8 {
	let mut live = splat(u32::MAX);
	let mut res: u8 = 0;
	if (((x0.wrapping_add(8usize) as *const u32).read_unaligned()) >= ((x0.wrapping_add(12usize) as *const u32).read_unaligned())) {
		(x0.wrapping_add(16usize) as *mut bool).write_unaligned(0i32 != 0);
		res = 0u8;
		return res;
	}
	let t0 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	(x0.wrapping_add(8usize) as *mut u32).write_unaligned((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(1u32));
	res = ((x0 as *const *const u8).read_unaligned().wrapping_add((t0 as u64) as usize) as *const u8).read_unaligned();
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f2cd3b1e331355e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = id7c2cb31262ff644(l, lid0, live, x0, x1, x2);
	let t1 = ibec9f87b41358bac(l, lid0, live, x0, t0);
	res = i81ec57fa4bfb0930(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `own_alive`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f3ec00602b02d89(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if !(a0) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t0 = splat(a1);
	x2 = R([vsubq_u32(x1[0], t0[0])]);
	let t1 = splat64(a2 as usize as u64);
	let t2 = i2af5ae17bf97d19d(l, lid0, live, t1, x2);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), a2, t7[j]);
				t8[j] = t10 as u32;
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t5 = i04388703f7e34912(l, lid0, t3, t1, x2);
		}
		let t11 = splat(0i32 as u32);
		let t12: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t5[0]), vreinterpretq_s32_u32(t11[0]))]);
		t4 = R([vbslq_u32(t3[0], t12[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `ranged_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f5955efebbba53e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let [mut x5, mut x6] = [Z1; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 4u32);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = splat(24u32);
	let t5: R<1> = R([vmulq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	x3 = t3 + cat_w(t6, Z1);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i9b1c3f4b861184ea(l, lid0, live, x3, t8, 8u32);
	let t10: R<1> = R([t9[0]]);
	x4 = x3 + cat_w(t10, Z1);
	let t11 = addrs_w(x4, live);
	x5 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
	let t12 = splat(4095u32);
	x6 = R([vandq_u32(x1[0], t12[0])]);
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(t17[0], live[0])]);
	if any(&t18) {
		let t19 = splat(64u32);
		let t20: R<1> = R([vmulq_u32(x5[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x4 + cat_w(t21, Z1);
		res = icfc42eae69312c46(l, lid0, live, t22, x6);
		return res;
	}
	let t23 = splat(2u32);
	let t24: R<1> = R([vmulq_u32(t23[0], x5[0])]);
	let t25 = splat(64u32);
	let t26: R<1> = R([vmulq_u32(t24[0], t25[0])]);
	let t27: R<1> = R([t26[0]]);
	let t28 = x4 + cat_w(t27, Z1);
	x7 = icfc42eae69312c46(l, lid0, live, t28, x6);
	let t29: R<1> = R([vmulq_u32(t23[0], x5[0])]);
	let t30: R<1> = R([vaddq_u32(t29[0], t16[0])]);
	let t31: R<1> = R([vmulq_u32(t30[0], t25[0])]);
	let t32: R<1> = R([t31[0]]);
	let t33 = x4 + cat_w(t32, Z1);
	x8 = icfc42eae69312c46(l, lid0, live, t33, x6);
	let t34 = x3 + splat64(4u64);
	let t35: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
	let t36 = ldj_u32(|j| (t35[j] as *const u8) as *const u8);
	let t37: R<1> = R([t36[0]]);
	let t38 = shlv64(x7, t37);
	res = t38 | x8;
	return res;
}

/// `clif_rel_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f670d6835133b61(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>, x4: u64) -> R<2> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z1; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z1;
	x6 = t0;
	x7 = t0;
	x8 = 0u32;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	let t2 = x0 + splat64(x5.wrapping_add(144u32) as u64);
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R([vshrq_n_u32::<31>(t3[0])]);
	let t4 = splat(0i32 as u32);
	let t5: R<1> = R([vcneq_u32(x15[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		't7: loop {
			if !(1i32 != 0) { break; }
			't8: {
				let t9 = splat(8u32);
				let t10: R<1> = R([vaddq_u32(x10[0], t9[0])]);
				let t11: R<1> = R([t10[0]]);
				let t12 = x0 + cat_w(t11, Z1);
				x17 = lda_u32(t12, live);
				let t13 = splat(144u32);
				let t14: R<1> = R([vaddq_u32(x10[0], t13[0])]);
				let t15: R<1> = R([t14[0]]);
				let t16 = x0 + cat_w(t15, Z1);
				x13 = lda_u64(t16, live);
				let t17: R<1> = R([vcltq_u32(x6[0], x17[0])]);
				x18 = R([vshrq_n_u32::<31>(t17[0])]);
				let t18 = ne64(x13, splat64(0u64));
				x19 = R([vshrq_n_u32::<31>(t18[0])]);
				let t19: R<1> = R([vandq_u32(x18[0], x19[0])]);
				x20 = R([vandq_u32(t19[0], vdupq_n_u32(255))]);
				let t20: R<1> = R([vcneq_u32(x20[0], t4[0])]);
				let t21: R<1> = R([vandq_u32(t20[0], live[0])]);
				if any(&t21) {
					let t22 = splat(4u32);
					let t23: R<1> = R([vaddq_u32(x10[0], t22[0])]);
					let t24: R<1> = R([t23[0]]);
					let t25 = x0 + cat_w(t24, Z1);
					x21 = lda_u32(t25, live);
					let t26 = splat(64u32);
					x22 = R([vandq_u32(x21[0], t26[0])]);
					let t27: R<1> = R([vcneq_u32(x22[0], t0[0])]);
					let mut t28 = Z1;
					let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
					let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
					{
						let t31 = splat(x8);
						t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
					}
					{
						t28 = R([vbslq_u32(t30[0], x10[0], t28[0])]);
					}
					x23 = t28;
					let t32: R<1> = R([x13[0]]);
					x24 = R([vaddq_u32(x23[0], t32[0])]);
					let t33 = splat(152u32);
					let t34: R<1> = R([vaddq_u32(x10[0], t33[0])]);
					let t35: R<1> = R([t34[0]]);
					let t36 = x0 + cat_w(t35, Z1);
					x25 = lda_u64(t36, live);
					let t37 = splat(160u32);
					let t38: R<1> = R([vaddq_u32(x10[0], t37[0])]);
					let t39: R<1> = R([t38[0]]);
					let t40 = x0 + cat_w(t39, Z1);
					x26 = lda_u32(t40, live);
					let t41 = ne64(x25, splat64(0u64));
					x27 = R([vshrq_n_u32::<31>(t41[0])]);
					let t42: R<1> = R([vcltq_u32(x6[0], x26[0])]);
					x28 = R([vshrq_n_u32::<31>(t42[0])]);
					let t43: R<1> = R([vandq_u32(x27[0], x28[0])]);
					x29 = R([vandq_u32(t43[0], vdupq_n_u32(255))]);
					let t44: R<1> = R([x25[0]]);
					x30 = R([vaddq_u32(x10[0], t44[0])]);
					let t45: R<1> = R([vcneq_u32(x29[0], t4[0])]);
					let mut t46 = Z1;
					let t47: R<1> = R([vandq_u32(live[0], t45[0])]);
					let t48: R<1> = R([vbicq_u32(live[0], t45[0])]);
					{
						t46 = R([vbslq_u32(t47[0], x30[0], t46[0])]);
					}
					{
						t46 = R([vbslq_u32(t48[0], x24[0], t46[0])]);
					}
					x31 = t46;
					x32 = x31;
					x10 = x32;
					break 't8;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't7;
				}
			}
		}
		x35 = R([vsubq_u32(x6[0], x12[0])]);
		let t49 = splat(40u32);
		x36 = R([vaddq_u32(x11[0], t49[0])]);
		x37 = if8d8ed746820873a(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t50 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t50, live);
		x40 = R([vsubq_u32(x6[0], x39[0])]);
		x41 = x5.wrapping_add(40u32);
		let t51 = splat(x41);
		x42 = if8d8ed746820873a(l, lid0, live, x0, t51, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

