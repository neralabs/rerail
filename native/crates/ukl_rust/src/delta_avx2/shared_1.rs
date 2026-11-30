//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_keep_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00917cfcebd31fd7(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00d49dbdf03280dc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i8ed27d1520d30ab5(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6: R<1> = R([vaddq_u32(x2[0], t1[0])]);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `ukl_atomic_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00ebfe2efd1583b5(l: &Launch, lid0: u32, k: R<1>, arg5_x0: *const u8, x1: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: R<1> = R([vbslq_u32(live[0], x1[0], Z)]);
	let t1 = vmaxvq_u32(t0[0]);
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// `rel_create`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0109f31bcaeaaed1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: &mut [R<1>; 16], x4: u32, x5: u32, x6: u32) -> R<1> {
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
		i9c3098a79334c569(l, lid0, live, x0, t23, t25, &mut (*x3), x4, t26);
		x10 = t7;
		x10 = splat(4u32);
		let t32 = splat(72u32);
		let t33: R<1> = R([vaddq_u32(x8[0], t32[0])]);
		let t34: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t35 = splat(x4.wrapping_mul(776u32));
		let t36: R<1> = R([vaddq_u32(t34[0], t35[0])]);
		let t37 = splat(6u32);
		i6a6172a756aa72c7(l, lid0, live, x0, t33, t36, &mut x10, 1u32, t37);
		res = R([vbslq_u32(live[0], x8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ix_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i015a03def0dbeb88(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [[u8; 200]; 8] {
	let mut x2 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = i9927e8cb7da42080(l, lid0, live, x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 184); } }
	let t2 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t3 = splat(t2);
	let t4 = iota(0u32);
	let t5 = words1(t4);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = ix_on(live, t4);
	let t7 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t6, 200);
	let t8 = i47f4522cf494d385(l, lid0, live, x1, t7);
	let t9 = words1(t4);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *mut u8).add(t9[j] as usize * 200));
	let t10 = ix_on(live, t4);
	let t11 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t10, 200);
	let t12 = splat(8u32);
	let t13: R<1> = R([vaddq_u32(t11[0], t12[0])]);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x1 as *const u8, t14, 1);
	let t16 = words1(t4);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat(1u32);
	let t18 = words1(t4);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	let mut t19 = live;
	loop {
		let t20 = ix_on(t19, t4);
		let t21 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t20, 200);
		let t22 = ix_on(t19, t4);
		let t23 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *const u8, t22, 200);
		let t24: R<1> = R([vcltq_u32(t21[0], t23[0])]);
		t19 = R([vandq_u32(t19[0], t24[0])]);
		if !any(&t19) { break; }
		let t25 = ix_on(t19, t4);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t25, 200);
		let t27 = splat(2u32);
		let t28: R<1> = R([vmulq_u32(t26[0], t27[0])]);
		let t29 = words1(t4);
		stj_u32(t19, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t29[j] as usize * 200));
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `merge_digests_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01a6665ed3db8fb6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<1>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
					t4 = R([vmvnq_u32(t5[0])]);
				}
				x10 = t4;
				let t10: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z1;
				let t12: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t13: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t12) {
					let t14: R<1>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i84e20a6b1f937570(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 8], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i84e20a6b1f937570(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
				}
				{
					t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
				}
				let t28 = bits(&live);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `sk_label_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01c8bcdbaa983924(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) -> R<1> {
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ib7c24f594b631e17(l, lid0, live, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let mut t4 = splat(if (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64 { u32::MAX } else { 0 });
		if ((((x0.wrapping_add(56usize) as *const u64).read_unaligned()) >= (1024u64))) {
			let t5: R<1>;
			let t6 = bits(&live);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t8 = [0u32; 8];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t7[8 + j] as u64) << 32 | t7[j] as u64) as i64);
					t8[j] = t10;
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
			} else {
				t5 = i6530994c99f3902c(l, lid0, live, x0, x1);
			}
			let t11 = ix_on(live, t5);
			let t12 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t11, 16);
			t4 = eq64(t12, splat64((-1i64) as u64));
		}
		let t13: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t15 = bits(&live);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					ia24cedc4624d8b5a(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				ia24cedc4624d8b5a(l, lid0, live, x0);
			}
			let t17: R<1>;
			let t18 = bits(&live);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t20 = [0u32; 8];
				let mut t21 = t18;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as i64);
					t20[j] = t22;
				}
				t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
			} else {
				t17 = i6530994c99f3902c(l, lid0, live, x0, x1);
			}
			x3 = t17;
			let t23 = ix_on(live, x3);
			let t24 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t23, 16);
			let t25 = eq64(t24, splat64((-1i64) as u64));
			let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
			{
				let t27 = words1(x3);
				stj_u64(t26, x1, |j| (x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut u8).add(t27[j] as usize * 16));
				let t28 = splat64(0i64 as u64);
				let t29 = words1(x3);
				stj_u64(t26, t28, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t29[j] as usize * 16));
				let t30 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
				if any(&t26) { (x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
			let t31: R<1> = R([vbicq_u32(live[0], t25[0])]);
			if any(&t31) {
				let t32 = ix_on(t31, x3);
				let t33 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t32, 16);
				let t34 = eq64(t33, splat64(0i64 as u64));
				let t35: R<1> = R([vandq_u32(t31[0], t34[0])]);
				{
					let t36 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
					if any(&t35) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
				}
			}
			let t37 = ix_on(live, x3);
			x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t37, 16);
			let t38 = splat64(2u64) * x4;
			let t39 = t38 * splat64(x2);
			let t40 = t39 + splat64(x2.wrapping_mul(x2));
			let t41 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) + t40;
			let t42 = core::mem::transmute::<R<2>, [u32; 16]>(t41);
			let t43 = bits(&live);
			if t43 != 0 { let j = 31 - t43.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t42[8 + j] as u64) << 32 | t42[j] as u64); }
			let t44 = ix_on(live, x3);
			let t45 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t44, 16);
			let t46 = t45 + splat64((x2 as i64) as u64);
			let t47 = words1(x3);
			stj_u64(live, t46, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t47[j] as usize * 16));
			let t48 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t48[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_t_mask`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i021962cfc8765814(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(8u32);
	let t1: R<1> = R([vcgeq_u32(x0[0], t0[0])]);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat64(!0u64);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t5[r], t2[r])));
	}
	{
		let t6: R<1> = R([vmulq_u32(x0[0], t0[0])]);
		let t7: R<1> = R([t6[0]]);
		let t8 = shlv64(splat64(1u64), t7);
		let t9 = t8 - splat64(1u64);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t9[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `own_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02270f29ab0d2abd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>, x3: R<1>, x4b: *const u8, x4i: R<1>, x5: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2: R<1> = R([vcltq_u32(t1[0], x5[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = ix_on(t0, x4i);
		let t4 = ld_u32(x4b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 32);
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t8 = core::mem::transmute::<R<1>, [u32; 8]>(t4);
			let mut t9 = [0u32; 16];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i7a883994139c7412(l, lid0, splat(u32::MAX), x0, x1, t7[j], t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t11[1]);
			}
			t5 = core::mem::transmute::<[u32; 16], R<2>>(t9);
		} else {
			let t12 = splat(x1);
			t5 = i736eca888fd90e30(l, lid0, t0, x0, t12, x2, t4);
		}
		let t13 = ix_on(t0, x4i);
		let t14 = ld_u32(x4b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t13, 32);
		let t15: R<2>;
		let t16 = bits(&t0);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i7a883994139c7412(l, lid0, splat(u32::MAX), x0, x1, t17[j], t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[8 + j] = vgetq_lane_u32::<0>(t21[1]);
			}
			t15 = core::mem::transmute::<[u32; 16], R<2>>(t19);
		} else {
			let t22 = splat(x1);
			t15 = i736eca888fd90e30(l, lid0, t0, x0, t22, x3, t14);
		}
		let t23 = ne64(t5, t15);
		let t24: R<1> = R([vandq_u32(t0[0], t23[0])]);
		{
			let t25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t24[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		let t26: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t27 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t28 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t28[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_t_ld`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i026e828e67d22b49(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = i814a10425bec4c3e(l, lid0, live, x0, (x1 as u64).wrapping_add(x2 as u64), x3);
	let t0: u64;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = iff8cac079a8055fb(l, lid0, live, 8u32.wrapping_mul(x3));
		t0 = x4 & t1;
	}
	res = t0;
	return res;
}

/// `sk_cell`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02c133942fbd0384(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x1) < (32u32)) {
		t0 = x1;
	} else {
		t0 = 32u32;
	}
	res = x0.wrapping_mul(32u32).wrapping_add(t0).wrapping_sub(1u32);
	return res;
}

/// `rr_string`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03c13a5012ff3b9c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z1; 4];
	let [mut x3_0, mut x4_0] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = i61ac4058412499c8(l, lid0, live, t0, x1);
	let t2 = iota(0u32);
	let t3 = ix_on(live, t2);
	x3_0 = ld_u64((t1.as_ptr() as *const u8) as *const u8, t3, 24);
	let t4 = addrs_w(x3_0, live);
	let t5 = ix_on(live, t2);
	x3_8 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(8) as *const u8, t5, 24);
	let t6 = ix_on(live, t2);
	x3_12 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(12) as *const u8, t6, 24);
	let t7 = splat64(x0 as usize as u64);
	let t8 = i5d05aeab48c00782(l, lid0, live, t7, x1);
	let t9 = splat(46u32);
	let t10: R<1> = R([vcneq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vsubq_u32(x3_12[0], x3_8[0])]);
	let t12 = splat(2u32);
	let t13: R<1> = R([vcltq_u32(t11[0], t12[0])]);
	let t14: R<1> = R([vorrq_u32(t10[0], t13[0])]);
	let t15: R<1> = R([x3_8[0]]);
	let t16 = x3_0 + cat_w(t15, Z1);
	let t17 = lda_u8(t16, live);
	let t18 = splat(34i32 as u32);
	let t19: R<1> = R([vcneq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([vorrq_u32(t14[0], t19[0])]);
	let t21 = splat(1u32);
	let t22: R<1> = R([vsubq_u32(x3_12[0], t21[0])]);
	let t23: R<1> = R([t22[0]]);
	let t24 = x3_0 + cat_w(t23, Z1);
	let t25 = lda_u8(t24, live);
	let t26: R<1> = R([vcneq_u32(t25[0], t18[0])]);
	let t27: R<1> = R([vorrq_u32(t20[0], t26[0])]);
	let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
	{
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t28[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], t28[0])]);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t30 = addrs_w(x4_0, live);
		let t31 = Z1;
		x4_8 = t31;
		x4_12 = t31;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t32 = addrs_w(x4_0, live);
		x4_8 = R([vaddq_u32(x3_8[0], t21[0])]);
		x4_12 = R([vsubq_u32(x3_12[0], t21[0])]);
		x4_16 = 1i32 != 0;
		let t33 = iota(x2i);
		let t34 = words1(t33);
		stj_u64(live, x4_0, |j| (x2b as *mut u8).add(t34[j] as usize * 56));
		let t35 = words1(t33);
		stj_u32(live, x4_8, |j| (x2b.wrapping_add(8) as *mut u8).add(t35[j] as usize * 56));
		let t36 = words1(t33);
		stj_u32(live, x4_12, |j| (x2b.wrapping_add(12) as *mut u8).add(t36[j] as usize * 56));
		let t37 = splat(if x4_16 { 1 } else { 0 });
		let t38 = words1(t33);
		stj_u8(live, t37, |j| (x2b.wrapping_add(16) as *mut u8).add(t38[j] as usize * 56));
		let t39 = splat(x4_17 as u32);
		let t40 = words1(t33);
		stj_u8(live, t39, |j| (x2b.wrapping_add(17) as *mut u8).add(t40[j] as usize * 56));
		let t41 = splat(x4_18 as u32);
		let t42 = words1(t33);
		stj_u16(live, t41, |j| (x2b.wrapping_add(18) as *mut u8).add(t42[j] as usize * 56));
		let t43 = splat(x4_20);
		let t44 = words1(t33);
		stj_u32(live, t43, |j| (x2b.wrapping_add(20) as *mut u8).add(t44[j] as usize * 56));
		let mut t45 = [[0u8; 24]; 8];
		let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
		let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
		let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
		for j in 0..8 { (t45[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8); (t45[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t47[j]); (t45[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t48[j]); (t45[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t45[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t45[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t45[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t49: R<1>;
		let t50 = bits(&live);
		if t50.count_ones() <= 2 {
			let mut t51 = [0u32; 8];
			let mut t52 = t50;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				let t53: *const u8 = ((t45.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t54 = i98c01bc4a4fca4f2(l, lid0, splat(u32::MAX), t53);
				t51[j] = vgetq_lane_u32::<0>(t54[0]);
			}
			t49 = core::mem::transmute::<[u32; 8], R<1>>(t51);
		} else {
			t49 = i302f6e1bb6f336e2(l, lid0, live, t45.as_ptr() as *const u8, 0u32);
		}
		res = R([vbslq_u32(live[0], t49[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `kept_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03c917af720608e1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>, x5: R<1>, x6: *const u8, x7: R<1>, x8: *const u8, x9: R<1>, x10: u32) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = icd6afb501b8e471e(l, lid0, live, arg0, a0, x2, x4);
	x12 = Z1;
	x13 = iecd44b46370a8adf(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x13[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let mut t4 = Z1;
		let t5 = iee884e8933449b71(l, lid0, t1, arg0, x1, x13);
		let t6: R<1> = R([vmvnq_u32(t5[0])]);
		let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
		if any(&t7) {
			t4 = R([vorrq_u32(t4[0], t7[0])]);
		}
		let t8: R<1> = R([vbicq_u32(vandq_u32(t1[0], live[0]), t4[0])]);
		if any(&t8) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t9: R<1> = R([vaddq_u32(x7[0], x12[0])]);
					let t10 = splat(a0);
					let t11 = splat(x14);
					let t12 = ibf3c9899ef78e8a9(l, lid0, t8, arg0, t10, x13, t11);
					let t13 = bits(&t8);
					if t13.count_ones() <= 2 {
						let t14 = core::mem::transmute::<R<1>, [u32; 8]>(t9);
						let t15 = core::mem::transmute::<R<2>, [u32; 16]>(t12);
						let mut t16 = t13;
						while t16 != 0 {
							let j = t16.trailing_zeros() as usize;
							t16 &= t16 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t14[j], x14, ((t15[8 + j] as u64) << 32 | t15[j] as u64) as i64);
						}
					} else {
						let t17 = splat64(x6 as usize as u64);
						if2cccd7e64f25353(l, lid0, t8, t17, t9, x14, t12);
					}
					let t18 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t19: R<1> = R([vaddq_u32(x7[0], x12[0])]);
				let t20 = bits(&t8);
				if t20.count_ones() <= 2 {
					let t21 = core::mem::transmute::<R<1>, [u32; 8]>(t19);
					let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t23 = t20;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x6, t21[j], t22[j] as i32);
					}
				} else {
					let t24 = splat64(x6 as usize as u64);
					i32ca016f1705c17e(l, lid0, t8, t24, t19, x5);
				}
			}
			let t25 = splat(x10);
			let t26: R<1> = R([vceqq_u32(x5[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t26[0])]);
			let t28: R<1> = R([vandq_u32(t8[0], t27[0])]);
			{
				let t29: R<1> = R([vaddq_u32(x9[0], x12[0])]);
				let t30 = bits(&t28);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t29);
					let t32 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x8, t31[j], ((t32[8 + j] as u64) << 32 | t32[j] as u64) as i64);
					}
				} else {
					idd78f41517331159(l, lid0, t28, x8, t29, x4);
				}
			}
			let t34 = x12;
			x12 = R([vsubq_u32(x12[0], t8[0])]);
		}
		let t35: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t36 = iecd44b46370a8adf(l, lid0, t35, t0.as_ptr() as *const u8, 0u32);
		x13 = R([vbslq_u32(t35[0], t36[0], x13[0])]);
	}
	res = x12;
	return res;
}

/// `square_map_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03ea4a7e5f443fb2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<1>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
					t4 = R([vmvnq_u32(t5[0])]);
				}
				x10 = t4;
				let t10: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z1;
				let t12: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t13: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t12) {
					let t14: R<1>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i05c4c0f8f1915e02(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 8], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i05c4c0f8f1915e02(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
				}
				{
					t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
				}
				let t28 = bits(&live);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `order_fences_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0401c493ca977722(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_96: u32 = 0;
	let mut x6_120: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ibdf36ec08983625e(l, lid0, live, arg0, x1, x2);
	x6_96 = (t0.as_ptr().wrapping_add(96) as *const u32).read_unaligned();
	x6_120 = (t0.as_ptr().wrapping_add(120) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_120 {
		t1 = 0u32;
	} else {
		t1 = x6_96;
	}
	res = t1;
	return res;
}

/// `room_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04309d290fcbb4ea(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: &mut [R<1>; 8]) {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i5f4830cc04e63d03(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x4 = 0u32;
		let t3 = splat(24u32);
		let t4: R<1> = R([vaddq_u32(x3[0], t3[0])]);
		let t5 = ix_on(live, t4);
		x5 = ld_u32(x0 as *const u8, t5, 1);
		let mut t6 = live;
		loop {
			let t7 = splat(x4);
			let t8: R<1> = R([vcltq_u32(t7[0], x5[0])]);
			let t9 = splat(if x4 < 8u32 { u32::MAX } else { 0 });
			let t10: R<1> = R([vandq_u32(t8[0], t9[0])]);
			t6 = R([vandq_u32(t6[0], t10[0])]);
			if !any(&t6) { break; }
			let t11 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = splat(32u32);
			let t13: R<1> = R([vaddq_u32(x3[0], t12[0])]);
			let t14 = splat(4u32.wrapping_mul(x4));
			let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
			let t16 = ix_on(t6, t15);
			let t17 = ld_u32(x0 as *const u8, t16, 1);
			let t18: R<1> = R([vaddq_u32((*x2)[t11][0], t17[0])]);
			(*x2)[t11] = R([vbslq_u32(t6[0], t18[0], (*x2)[t11][0])]);
			let t19: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
		}
	}
}

/// `src_diff`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0435aae05f1633b1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		res = i4fd22e2028110f7e(l, lid0, live, a0, x1);
		return res;
	}
	let t0 = id120cde9b13546e8(l, lid0, live, x0, x1, &mut x2, &mut x3);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], x3[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], x3[0])]);
	{
		let t4 = splat((-1i32) as u32);
		t1 = R([vbslq_u32(t2[0], t4[0], t1[0])]);
	}
	{
		let t5 = splat(1i32 as u32);
		t1 = R([vbslq_u32(t3[0], t5[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `own_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04564132c16752a4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [Z1; 6];
	let [mut x4, mut x7, mut x11, mut x13] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (a1)) {
		res = splat(4294967295u32);
		return res;
	}
	if (((a2.wrapping_add(36usize) as *const u32).read_unaligned()) == (0u32)) {
		x3 = a1;
		let mut t0 = live;
		loop {
			let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
			t0 = R([vandq_u32(t0[0], t1[0])]);
			if !any(&t0) { break; }
			let t2 = splat(x3);
			let t3 = i09ed02580f8666e7(l, lid0, t0, x0, x1, t2, x2);
			let t4: R<1> = R([vandq_u32(t0[0], t3[0])]);
			{
				let t5 = splat(x3);
				res = R([vbslq_u32(t4[0], t5[0], res[0])]);
				live = R([vbicq_u32(live[0], t4[0])]);
			}
			let t6: R<1> = R([vandq_u32(t0[0], live[0])]);
			let t7 = x3;
			x3 = x3.wrapping_add(1u32);
			t0 = R([vandq_u32(t0[0], live[0])]);
		}
		if any(&live) {
			let t8 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	if any(&live) {
		let t9: R<1>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), a2, 112u32, 8u32);
				t11[j] = t13;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			let t14 = idbd574e8f70b9cd0(l, lid0, live, a2, 112u32, 8u32);
			t9 = splat(t14);
		}
		let t15: R<1> = R([t9[0]]);
		let t16 = splat64(a2 as usize as u64) + cat_w(t15, Z1);
		x4 = cat_w(lo(t16), hi(t16));
		let t17 = addrs_w(x4, live);
		let t18 = x4 + splat64(0u64);
		let t19: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(0u64 as u64 as usize));
		x5 = ldj_u32(|j| (t19[j] as *const u8) as *const u8);
		let t20 = x4 + splat64(4u64);
		let t21: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(4u64 as u64 as usize));
		let t22 = ldj_u32(|j| (t21[j] as *const u8) as *const u8);
		let t23 = Z1;
		let t24: R<1> = R([vcneq_u32(t22[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			let t26 = x4 + splat64(8u64);
			let t27: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(8u64 as u64 as usize));
			x6 = ldj_u16(|j| (t27[j] as *const u8) as *const u8);
			x7 = iea62795b33344ada(l, lid0, t25, x0, x2, x6);
			x8 = splat(a1);
			let t28 = splat(a0);
			x9 = t28;
			let mut t29 = t25;
			loop {
				let t30: R<1> = R([vcltq_u32(x8[0], x9[0])]);
				t29 = R([vandq_u32(t29[0], t30[0])]);
				if !any(&t29) { break; }
				let t31: R<1> = R([vaddq_u32(x8[0], x9[0])]);
				x10 = R([vshlq_u32(t31[0], vdupq_n_s32(-1))]);
				let t32 = ifad8fe6e9805237c(l, lid0, t29, x1, x10, x6);
				let t33 = lt64s(t32, x7);
				let t34: R<1> = R([vandq_u32(t29[0], t33[0])]);
				{
					let t35 = splat(1u32);
					let t36: R<1> = R([vaddq_u32(x10[0], t35[0])]);
					x8 = R([vbslq_u32(t34[0], t36[0], x8[0])]);
				}
				let t37: R<1> = R([vbicq_u32(t29[0], t33[0])]);
				{
					x9 = R([vbslq_u32(t37[0], x10[0], x9[0])]);
				}
			}
			let mut t38 = t25;
			loop {
				let t39: R<1> = R([vcltq_u32(x8[0], t28[0])]);
				let t40: R<1> = R([vandq_u32(t38[0], t39[0])]);
				let mut t41: R<1> = t39;
				if any(&t40) {
					let t42 = ifad8fe6e9805237c(l, lid0, t40, x1, x8, x6);
					let t43 = eq64(t42, x7);
					t41 = R([vbslq_u32(t40[0], t43[0], t41[0])]);
				}
				t38 = R([vandq_u32(t38[0], t41[0])]);
				if !any(&t38) { break; }
				let t44 = i09ed02580f8666e7(l, lid0, t38, x0, x1, x8, x2);
				let t45: R<1> = R([vandq_u32(t38[0], t44[0])]);
				{
					res = R([vbslq_u32(t45[0], x8[0], res[0])]);
					live = R([vbicq_u32(live[0], t45[0])]);
				}
				let t46: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t47 = splat(1u32);
				let t48: R<1> = R([vaddq_u32(x8[0], t47[0])]);
				let t49 = x8;
				x8 = t48;
				t38 = R([vandq_u32(t38[0], live[0])]);
			}
			let t50: R<1> = R([vandq_u32(t25[0], live[0])]);
			if any(&t50) {
				let t51 = splat(4294967295u32);
				res = R([vbslq_u32(t50[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], t50[0])]);
			}
		}
		if any(&live) {
			x11 = splat64(2611923443488327891u64);
			x12 = 0u32;
			let mut t52 = live;
			loop {
				let t53 = splat(x12);
				let t54: R<1> = R([vcltq_u32(t53[0], x5[0])]);
				t52 = R([vandq_u32(t52[0], t54[0])]);
				if !any(&t52) { break; }
				let t55 = x4 + splat64(8u64);
				let t56: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(8u64 as u64 as usize));
				let t57 = t55 + splat64(2u32.wrapping_mul(x12) as u64);
				let t58: [usize; 8] = core::array::from_fn(|j| t56[j].wrapping_add((2u32.wrapping_mul(x12) as u64) as u64 as usize));
				let t59 = ldj_u16(|j| (t58[j] as *const u8) as *const u8);
				let t60 = iea62795b33344ada(l, lid0, t52, x0, x2, t59);
				let t61: R<2>;
				let t62 = bits(&t52);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
					let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t60);
					let mut t65 = [0u32; 16];
					let mut t66 = t62;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), a2, 0u32, (t63[8 + j] as u64) << 32 | t63[j] as u64, (t64[8 + j] as u64) << 32 | t64[j] as u64);
						let t68: u64 = t67;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t61 = core::mem::transmute::<[u32; 16], R<2>>(t65);
				} else {
					let t69 = splat64(a2 as usize as u64);
					t61 = i9746db4fcee249a6(l, lid0, t52, t69, 0u32, x11, t60);
				}
				x11 = R(core::array::from_fn(|r| vbslq_u32(t52[0], t61[r], x11[r])));
				let t70: R<1> = R([vandq_u32(t52[0], live[0])]);
				let t71 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t72: R<2>;
			let t73 = bits(&live);
			if t73.count_ones() <= 2 {
				let t74 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut t75 = [0u32; 16];
				let mut t76 = t73;
				while t76 != 0 {
					let j = t76.trailing_zeros() as usize;
					t76 &= t76 - 1;
					let t77 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), a2, 0u32, 0u32, (t74[8 + j] as u64) << 32 | t74[j] as u64);
					let t78: u64 = t77;
					t75[j] = t78 as u32;
					t75[8 + j] = (t78 >> 32) as u32;
				}
				t72 = core::mem::transmute::<[u32; 16], R<2>>(t75);
			} else {
				let t79 = splat64(a2 as usize as u64);
				t72 = i28ef393274f5b594(l, lid0, live, t79, 0u32, t23, x11);
			}
			x13 = t72;
			x14 = 0u32;
			let mut t80 = live;
			loop {
				let t81: R<1> = R([x13[0]]);
				let t82 = splat(x14);
				let t83: R<1> = R([vcltq_u32(t82[0], t81[0])]);
				t80 = R([vandq_u32(t80[0], t83[0])]);
				if !any(&t80) { break; }
				let t84 = shr64(x13, 32u64 as u32);
				let t85: R<1> = R([t84[0]]);
				let t86 = splat(x14);
				let t87: R<1> = R([vaddq_u32(t85[0], t86[0])]);
				let t88: R<1>;
				let t89 = bits(&t80);
				if t89.count_ones() <= 2 {
					let t90 = core::mem::transmute::<R<1>, [u32; 8]>(t87);
					let mut t91 = [0u32; 8];
					let mut t92 = t89;
					while t92 != 0 {
						let j = t92.trailing_zeros() as usize;
						t92 &= t92 - 1;
						let t93 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), a2, 0u32, 0u32, t90[j]);
						t91[j] = t93;
					}
					t88 = core::mem::transmute::<[u32; 8], R<1>>(t91);
				} else {
					let t94 = splat64(a2 as usize as u64);
					t88 = ibaa008ab1e0cd56f(l, lid0, t80, t94, 0u32, t23, t87);
				}
				x15 = t88;
				let t95 = i09ed02580f8666e7(l, lid0, t80, x0, x1, x15, x2);
				let t96: R<1> = R([vandq_u32(t80[0], t95[0])]);
				{
					res = R([vbslq_u32(t96[0], x15[0], res[0])]);
					live = R([vbicq_u32(live[0], t96[0])]);
				}
				let t97: R<1> = R([vandq_u32(t80[0], live[0])]);
				let t98 = x14;
				x14 = x14.wrapping_add(1u32);
				t80 = R([vandq_u32(t80[0], live[0])]);
			}
			if any(&live) {
				let t99 = splat(4294967295u32);
				res = R([vbslq_u32(live[0], t99[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `src_place_pass`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0499eb49cb28c3c5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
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
	let t7 = i55ef4da27ed75325(l, lid0, live, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10 = splat(x9);
	let t11: R<1> = R([vaddq_u32(t10[0], t9[0])]);
	let t12 = words1(t11);
	stj_u32(live, t0, |j| (x3 as *mut u8).add(t12[j] as usize * 1));
}

/// `ix_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04b18f7fbf08dd5f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> u32 {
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
				let t5 = i332ef09b66d5407e(l, lid0, splat(u32::MAX), x0, t4, x9);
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

/// `chunks_hold`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0574360066bd113d(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u64 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x2 = x0.checked_div(4u32).unwrap_or(0);
	let t0 = ib4bfce1b1ede9047(l, lid0, live, x0, x1);
	res = 1u64.wrapping_shl((x2 as u64) as u32).wrapping_sub(1u64).wrapping_shl((x1 as u64) as u32).wrapping_add((x0.checked_rem(4u32).unwrap_or(0) as u64).wrapping_mul(t0));
	return res;
}

/// `killed_above`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05b064b23d6287f6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = ie174ad2e57fa1290(l, lid0, t0, x0.wrapping_add((x4 as u64).wrapping_mul(64u64) as usize), x2, x3);
		let t4: R<1> = R([vandq_u32(t0[0], t3[0])]);
		{
			let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t4[0], t5[0], res[0])]);
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		let t6: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t7 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t8 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `square_map_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05c4c0f8f1915e02(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `rr_sym_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05c981a15f51404a(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[2] + splat64(344u64);
	let t1 = lda_u32(t0, live);
	let t2 = (*x0)[2] + splat64(348u64);
	let t3 = lda_u32(t2, live);
	let t4: R<1> = R([vaddq_u32(t1[0], t3[0])]);
	let t5 = splat(7u32);
	let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
	let t7 = splat(!7u32);
	let t8: R<1> = R([vandq_u32(t6[0], t7[0])]);
	let t9 = splat(488u32);
	let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
	let t11 = splat(8u32);
	let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
	let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
	res = cat_w(lo(t13), Z1);
	return res;
}

/// `k0_pass_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i061bd83fd2f3be87(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `desc_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i063dfadfd87d1465(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: u32 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x2 = (x0 as *const u32).read_unaligned();
	x3 = x0.wrapping_add(8usize);
	x4 = 0u32;
	x5 = x2;
	loop {
		if !(x4 < x5) { break; }
		x6 = x4.wrapping_add(x5).checked_div(2u32).unwrap_or(0);
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1)) {
			x4 = x6.wrapping_add(1u32);
		} else {
			x5 = x6;
		}
	}
	let mut t0: bool = x4 < x2;
	if t0 {
		t0 = (x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize) as *const u32).read_unaligned() == x1;
	}
	let t1: *const u8;
	if t0 {
		t1 = x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `semi_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07665639a5f22a12(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<1>, x4: &mut R<1>) -> R<1> {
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
	x8 = iacf9508144f21a10(l, lid0, live, arg0, x5_0, x3);
	x9 = iacf9508144f21a10(l, lid0, live, arg0, x5_4, x3);
	let t2: R<1> = R([vmvnq_u32(x9[0])]);
	let t3: R<1> = R([vandq_u32(x8[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t4[0], t5[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
		let mut t6 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t7 = splat(x5_0);
			let t8 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t9 = ibf3c9899ef78e8a9(l, lid0, t4, arg0, t7, x3, t8);
			let t10 = ica7e662c7c533fad(l, lid0, t4, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t9);
			let t11: R<1> = R([vshrq_n_u32::<31>(t10[0])]);
			let t12 = splat((x7 as i32) as u32);
			t6 = R([vcneq_u32(t11[0], t12[0])]);
		}
		let mut t13 = Z1;
		let t14: R<1> = R([vandq_u32(t4[0], t6[0])]);
		let t15: R<1> = R([vbicq_u32(t4[0], t6[0])]);
		{
			let t16 = splat((-1i32) as u32);
			t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
		}
		{
			let t17 = splat(0i32 as u32);
			t13 = R([vbslq_u32(t15[0], t17[0], t13[0])]);
		}
		res = R([vbslq_u32(t4[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t18: R<1> = R([vmvnq_u32(x8[0])]);
		let t19: R<1> = R([vandq_u32(x9[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		if any(&t20) {
			let t21 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t20[0], t21[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
			let mut t22 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t23 = splat(x5_4);
				let t24 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t25 = ibf3c9899ef78e8a9(l, lid0, t20, arg0, t23, x3, t24);
				let t26 = ica7e662c7c533fad(l, lid0, t20, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t25);
				let t27: R<1> = R([vshrq_n_u32::<31>(t26[0])]);
				let t28 = splat((x7 as i32) as u32);
				t22 = R([vcneq_u32(t27[0], t28[0])]);
			}
			let mut t29 = Z1;
			let t30: R<1> = R([vandq_u32(t20[0], t22[0])]);
			let t31: R<1> = R([vbicq_u32(t20[0], t22[0])]);
			{
				let t32 = splat(1i32 as u32);
				t29 = R([vbslq_u32(t30[0], t32[0], t29[0])]);
			}
			{
				let t33 = splat(0i32 as u32);
				t29 = R([vbslq_u32(t31[0], t33[0], t29[0])]);
			}
			res = R([vbslq_u32(t20[0], t29[0], res[0])]);
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		if any(&live) {
			let t34: R<1> = R([vmvnq_u32(x8[0])]);
			let t35 = splat(if !x2 { u32::MAX } else { 0 });
			let t36: R<1> = R([vorrq_u32(t34[0], t35[0])]);
			let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
			{
				let t38 = splat(0i32 as u32);
				res = R([vbslq_u32(t37[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t37[0])]);
			}
			if any(&live) {
				let t39 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t39[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
				let t40 = splat(x5_4);
				let t41 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = ibf3c9899ef78e8a9(l, lid0, live, arg0, t40, x3, t41);
				x11 = ica7e662c7c533fad(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = ica7e662c7c533fad(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t42: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
				let t43: R<1> = R([vshrq_n_u32::<31>(x11[0])]);
				let t44: R<1> = R([vceqq_u32(t42[0], t43[0])]);
				let t45: R<1> = R([vandq_u32(live[0], t44[0])]);
				{
					let t46 = splat(0i32 as u32);
					res = R([vbslq_u32(t45[0], t46[0], res[0])]);
					live = R([vbicq_u32(live[0], t45[0])]);
				}
				if any(&live) {
					let t47: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
					let t48 = splat((x7 as i32) as u32);
					let t49: R<1> = R([vcneq_u32(t47[0], t48[0])]);
					let mut t50 = Z1;
					let t51: R<1> = R([vandq_u32(live[0], t49[0])]);
					let t52: R<1> = R([vbicq_u32(live[0], t49[0])]);
					{
						let t53 = splat(1i32 as u32);
						t50 = R([vbslq_u32(t51[0], t53[0], t50[0])]);
					}
					{
						let t54 = splat((-1i32) as u32);
						t50 = R([vbslq_u32(t52[0], t54[0], t50[0])]);
					}
					res = R([vbslq_u32(live[0], t50[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `row_before`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0795a6e92a798c63(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: R<1>, x3: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < a0 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		x5 = (a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as u32;
		let t2 = splat(x5);
		x6 = if138dfeab596456a(l, lid0, t0, x0, x1, t2);
		let t3 = splat(x5);
		x7 = i92d6e58a580f7487(l, lid0, t0, x2b, x2i, x3, t3);
		let t4 = ne64(x6, x7);
		let t5: R<1> = R([vandq_u32(t0[0], t4[0])]);
		{
			let t6 = lt64s(x6, x7);
			res = R([vbslq_u32(t5[0], t6[0], res[0])]);
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t8 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_text`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i080fc3b2be3fca85(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	let t0 = ied3c770049275e5b(l, lid0, x0, x1);
	res = t0 as i64;
	return res;
}

/// `sk_labelled`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0811a12302195364(l: &Launch, lid0: u32, k: R<1>, x0: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 >= 0i64;
	if t0 {
		t0 = (x0 as u64) < 4294967296u64;
	}
	res = t0;
	return res;
}

/// `refuse`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0826f4db77f54f51(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let t0 = idf5b6583818d6bfe(l, lid0, live, a0.wrapping_add(8usize), 0u32, x1);
}

/// `consolidate_rowsout_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08c696804ea8a2ac(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x8 = ia633b00d1c38c00e(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t11 = i9358ee3d391b3bc3(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i0aa8d24318f1973d(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i9927e8cb7da42080(l, lid0, live, t11.as_ptr());
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u32((t15.as_ptr() as *const u8) as *const u8, t17, 184);
		let t19 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t20 = splat(t19);
		let t21: R<1> = R([vmulq_u32(t18[0], t20[0])]);
		let t22 = if7cc912f7ddd430a(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), t21);
		let t23 = i31094903b6b44f74(l, lid0, live, t13.as_ptr());
		let t24 = splat(t23);
		let t25: R<1> = R([vcltq_u32(t0[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
		if any(&t26) {
			ib99987c0a52846bc(l, lid0, t26, t11.as_ptr(), t13.as_ptr(), x10);
			ib02efcbcf6030574(l, lid0, t26, t11.as_ptr(), t13.as_ptr(), x10);
		}
		let t27 = i9927e8cb7da42080(l, lid0, live, t11.as_ptr());
		let t28 = ix_on(live, t16);
		let t29 = ld_u32((t27.as_ptr() as *const u8) as *const u8, t28, 184);
		let t30 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t31 = splat(t30);
		let t32: R<1> = R([vmulq_u32(t29[0], t31[0])]);
		let t33: R<1> = R([vcltq_u32(t0[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = i015a03def0dbeb88(l, lid0, t34, t11.as_ptr(), x13);
			let t36 = bits(&t34);
			if t36.count_ones() <= 2 {
				let mut t37 = t36;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t39: *const u8 = ((t35.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i71ba3d056253ccfd(l, lid0, x13, t38, t39, x10.wrapping_add(j as u32));
				}
			} else {
				i745d54c4a0b21e1c(l, lid0, t34, x13, t22.as_ptr() as *const u8, 0u32, t35.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0941ee83db8c0822(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ia893664ddfd44c29(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `cache_index_room`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09bfa32b7b3a4511(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = icdebbcf750390b4c(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t0);
	let t1 = i12904d9fceec0513(l, lid0, live, x0);
	let t2: u32;
	if t1 {
		let t3: u32;
		if ((x1) > (16u32)) {
			t3 = x1;
		} else {
			t3 = 16u32;
		}
		t2 = 32u32.wrapping_add(4u32.wrapping_mul(t3));
	} else {
		t2 = 0u32;
	}
	res = t2;
	return res;
}

/// `row_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09ed02580f8666e7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	x5 = icc6aaa53443cdadb(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < x5 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(x4);
		let t3 = ifad8fe6e9805237c(l, lid0, t0, x1, x2, t2);
		let t4 = splat(x4);
		let t5 = iea62795b33344ada(l, lid0, t0, x0, x3, t4);
		let t6 = ne64(t3, t5);
		let t7: R<1> = R([vandq_u32(t0[0], t6[0])]);
		{
			let t8 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t7[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t7[0])]);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t10 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_group_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a0cb98e1fc6c86d(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32, arg8: *const u8) {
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
				idefa999ac6652d84(l, lid0, t3, x0, x1, x2, x3, x4, x5, 0u32, x9);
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
		let t8 = splat(x4);
		let t9 = splat(1u32);
		let t10 = i736eca888fd90e30(l, lid0, splat(u32::MAX), x3, t8, t5, t9);
		let t11: R<1> = R([t10[0]]);
		let t12 = splat(x2);
		let t13 = splat(x5);
		let t14 = ibf3c9899ef78e8a9(l, lid0, splat(u32::MAX), x1, t12, t11, t13);
		x13 = i2359ab7ea0ed9f54(l, lid0, splat(u32::MAX), t14);
		let t15 = ie2ce9d5c0b08a4d6(l, lid0, splat(u32::MAX), x13);
		let t16 = i8fa391c66739d81b(l, lid0, splat(u32::MAX), x13);
		let t17: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t16[0])))]);
		i53125de833df590d(l, lid0, splat(u32::MAX), x0.wrapping_add(336usize), t15, t17);
		let t18 = i5aa00a19c3fbfef0(l, lid0, splat(u32::MAX), x13);
		let t19 = i29557fe04999b2a7(l, lid0, splat(u32::MAX), x13);
		let t20 = if322c36acae7367f(l, lid0, splat(u32::MAX), t18, t19);
		if95734dc60f87a8b(l, lid0, splat(u32::MAX), x0.wrapping_add(51536usize), t20);
		x12 = x12.wrapping_add(x7);
	}
	let mut t21 = live;
	loop {
		let t22 = iota(x12);
		let t23 = splat(x11);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		t21 = R([vandq_u32(t21[0], t24[0])]);
		if !any(&t21) { break; }
		let t25: R<2>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 16];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i7a883994139c7412(l, lid0, splat(u32::MAX), x3, x4, x12.wrapping_add(j as u32), 1u32);
				t27[j] = vgetq_lane_u32::<0>(t29[0]);
				t27[8 + j] = vgetq_lane_u32::<0>(t29[1]);
			}
			t25 = core::mem::transmute::<[u32; 16], R<2>>(t27);
		} else {
			let t30 = splat(x4);
			let t31 = splat(1u32);
			t25 = i736eca888fd90e30(l, lid0, t21, x3, t30, t22, t31);
		}
		let t32: R<1> = R([t25[0]]);
		let t33 = splat(x2);
		let t34 = splat(x5);
		let t35 = ibf3c9899ef78e8a9(l, lid0, t21, x1, t33, t32, t34);
		let t36: R<2>;
		let t37 = bits(&t21);
		if t37.count_ones() <= 2 {
			let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t35);
			let mut t39 = [0u32; 16];
			let mut t40 = t37;
			while t40 != 0 {
				let j = t40.trailing_zeros() as usize;
				t40 &= t40 - 1;
				let t41 = i39a4a961c3a90a2e(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as i64);
				let t42: u64 = t41;
				t39[j] = t42 as u32;
				t39[8 + j] = (t42 >> 32) as u32;
			}
			t36 = core::mem::transmute::<[u32; 16], R<2>>(t39);
		} else {
			t36 = i2359ab7ea0ed9f54(l, lid0, t21, t35);
		}
		x13 = t36;
		let t43: R<1>;
		let t44 = bits(&t21);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t46 = [0u32; 8];
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48 = i55fab4fe745dd830(l, lid0, splat(u32::MAX), (t45[8 + j] as u64) << 32 | t45[j] as u64);
				t46[j] = t48;
			}
			t43 = core::mem::transmute::<[u32; 8], R<1>>(t46);
		} else {
			t43 = ie2ce9d5c0b08a4d6(l, lid0, t21, x13);
		}
		let t49: R<1>;
		let t50 = bits(&t21);
		if t50.count_ones() <= 2 {
			let t51 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t52 = [0u32; 8];
			let mut t53 = t50;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i9ef947b75eb11bf3(l, lid0, splat(u32::MAX), (t51[8 + j] as u64) << 32 | t51[j] as u64);
				t52[j] = t54 as u32;
			}
			t49 = core::mem::transmute::<[u32; 8], R<1>>(t52);
		} else {
			t49 = i8fa391c66739d81b(l, lid0, t21, x13);
		}
		let t55: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t49[0])))]);
		i53125de833df590d(l, lid0, t21, x0.wrapping_add(336usize), t43, t55);
		let t56: R<1>;
		let t57 = bits(&t21);
		if t57.count_ones() <= 2 {
			let t58 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t59 = [0u32; 8];
			let mut t60 = t57;
			while t60 != 0 {
				let j = t60.trailing_zeros() as usize;
				t60 &= t60 - 1;
				let t61 = i3baf8410a39a5cfd(l, lid0, splat(u32::MAX), (t58[8 + j] as u64) << 32 | t58[j] as u64);
				t59[j] = t61;
			}
			t56 = core::mem::transmute::<[u32; 8], R<1>>(t59);
		} else {
			t56 = i5aa00a19c3fbfef0(l, lid0, t21, x13);
		}
		let t62: R<1>;
		let t63 = bits(&t21);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t65 = [0u32; 8];
			let mut t66 = t63;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = i1b82f67f19904546(l, lid0, splat(u32::MAX), (t64[8 + j] as u64) << 32 | t64[j] as u64);
				t65[j] = t67;
			}
			t62 = core::mem::transmute::<[u32; 8], R<1>>(t65);
		} else {
			t62 = i29557fe04999b2a7(l, lid0, t21, x13);
		}
		let t68: R<1>;
		let t69 = bits(&t21);
		if t69.count_ones() <= 2 {
			let t70 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
			let t71 = core::mem::transmute::<R<1>, [u32; 8]>(t62);
			let mut t72 = [0u32; 8];
			let mut t73 = t69;
			while t73 != 0 {
				let j = t73.trailing_zeros() as usize;
				t73 &= t73 - 1;
				let t74 = i02c133942fbd0384(l, lid0, splat(u32::MAX), t70[j], t71[j]);
				t72[j] = t74;
			}
			t68 = core::mem::transmute::<[u32; 8], R<1>>(t72);
		} else {
			t68 = if322c36acae7367f(l, lid0, t21, t56, t62);
		}
		if95734dc60f87a8b(l, lid0, t21, x0.wrapping_add(51536usize), t68);
		let t75: R<1> = R([vandq_u32(t21[0], live[0])]);
		x12 = x12.wrapping_add(x7);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
	} else {
		let t76 = iota(x6);
		let t77 = Z1;
		let t78: R<1> = R([vceqq_u32(t76[0], t77[0])]);
		let t79: R<1> = R([vandq_u32(live[0], t78[0])]);
		{
			if any(&t79) { (x0 as *mut u64).write_unaligned(x10.wrapping_sub(x11 as u64)); }
		}
	}
	if ((x11) != (0u32)) {
		x14 = x6;
		loop {
			let t80 = iota(x14);
			let t81 = splat(256u32);
			let t82: R<1> = R([vcltq_u32(t80[0], t81[0])]);
			if !all(&t82) { break; }
			let t83 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let t84: R<1> = R(core::array::from_fn(|r| vldw_u8((t83 as *const u8).add(8 * r))));
			let t85 = splat(32u32);
			let t86: R<1> = R([vcleq_u32(t84[0], t85[0])]);
			if any(&t86) {
				let t87 = i4fcc8480e509d425(l, lid0, t86, x0, t80);
				let t88 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t86) {
					stjf_u8(t87, |j| (t88 as *mut u8).add(j));
				} else {
					stj_u8(t86, t87, |j| (t88 as *mut u8).add(j) as *mut u8);
				}
			}
			x14 = x14.wrapping_add(x7);
		}
		let mut t89 = live;
		loop {
			let t90 = iota(x14);
			let t91 = splat(256u32);
			let t92: R<1> = R([vcltq_u32(t90[0], t91[0])]);
			t89 = R([vandq_u32(t89[0], t92[0])]);
			if !any(&t89) { break; }
			let t93 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let mut t94: R<1>;
			if all(&t89) {
				t94 = R(core::array::from_fn(|r| vldw_u8((t93 as *const u8).add(8 * r))));
			} else {
				let t95 = ix_on(t89, t90);
				t94 = ld_u8(x0.wrapping_add(80usize) as *const u8, t95, 1);
			}
			let t96 = splat(32u32);
			let t97: R<1> = R([vcleq_u32(t94[0], t96[0])]);
			let t98: R<1> = R([vandq_u32(t89[0], t97[0])]);
			if any(&t98) {
				let t99 = i4fcc8480e509d425(l, lid0, t98, x0, t90);
				let t100 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t98) {
					stjf_u8(t99, |j| (t100 as *mut u8).add(j));
				} else {
					stj_u8(t98, t99, |j| (t100 as *mut u8).add(j) as *mut u8);
				}
			}
			let t101: R<1> = R([vandq_u32(t89[0], live[0])]);
			x14 = x14.wrapping_add(x7);
		}
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
}

/// `merge_places_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a9c8f1303535d13(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<1>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
					t4 = R([vmvnq_u32(t5[0])]);
				}
				x10 = t4;
				let t10: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z1;
				let t12: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t13: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t12) {
					let t14: R<1>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i8c7ca904b3145032(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 8], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i8c7ca904b3145032(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
				}
				{
					t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
				}
				let t28 = bits(&live);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `work_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0aa8d24318f1973d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x3: u32 = 0;
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let mut x2_48: u32 = 0;
	let mut x2_52: u32 = 0;
	let mut x2_56: u32 = 0;
	let mut x2_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = i90a502af94061c4f(l, lid0, live, 552u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	x2_12 = x1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_20 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_24 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_28 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_32 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_36 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_40 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_44 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_48 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_52 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_56 = x3;
	let mut t1 = [0u8; 64];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t1.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t1.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t1.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t1.as_mut_ptr().add(48) as *mut u32).write_unaligned(x2_48);
	(t1.as_mut_ptr().add(52) as *mut u32).write_unaligned(x2_52);
	(t1.as_mut_ptr().add(56) as *mut u32).write_unaligned(x2_56);
	(t1.as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60);
	res = (t1.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `delta_sort_again`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ae9de9c8bf4cb17(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	if ((x3) >= (x2)) {
		res = 0i32 != 0;
		return res;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut u32).write_unaligned(16u32.wrapping_mul(x3));
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() ^ 1u32);
	res = 16u32.wrapping_mul(x3) < x2;
	return res;
}

/// `layer_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b26481f7b37edce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(56usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i30ce89e133ba0158(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4: R<1>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = ie713fe6cb41d6eb5(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
				t13[8 + j] = vgetq_lane_u32::<0>(t15[1]);
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			let t16 = splat64(a1 as usize as u64);
			let t17 = splat(5u32);
			t10 = i8662c43f4e55a1aa(l, lid0, live, t16, x3, t17);
		}
		let t18: R<1> = R([t10[0]]);
		x4 = R([vaddq_u32(t4[0], t18[0])]);
		let t19: R<2>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a1, t21[j], 3u32);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
				t22[8 + j] = vgetq_lane_u32::<0>(t24[1]);
			}
			t19 = core::mem::transmute::<[u32; 16], R<2>>(t22);
		} else {
			let t25 = splat64(a1 as usize as u64);
			let t26 = splat(3u32);
			t19 = i8662c43f4e55a1aa(l, lid0, live, t25, x3, t26);
		}
		x5 = R([t19[0]]);
		x6 = x4;
		x7 = R([vaddq_u32(x4[0], x5[0])]);
		let mut t27 = live;
		loop {
			let t28: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			let t29: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t29[0], vdupq_n_s32(-1))]);
			i1f5086f597907bbb(l, lid0, t27, a2, 1u32);
			let t30: R<2>;
			let t31 = bits(&t27);
			if t31.count_ones() <= 2 {
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a0, t32[j], 1u32);
					t33[j] = vgetq_lane_u32::<0>(t35[0]);
					t33[8 + j] = vgetq_lane_u32::<0>(t35[1]);
				}
				t30 = core::mem::transmute::<[u32; 16], R<2>>(t33);
			} else {
				let t36 = splat64(a0 as usize as u64);
				let t37 = splat(1u32);
				t30 = i8662c43f4e55a1aa(l, lid0, t27, t36, x8, t37);
			}
			let t38: R<1> = R([t30[0]]);
			let t39: R<1> = R([vcltq_u32(t38[0], x2[0])]);
			let t40: R<1> = R([vandq_u32(t27[0], t39[0])]);
			{
				let t41 = splat(1u32);
				let t42: R<1> = R([vaddq_u32(x8[0], t41[0])]);
				x6 = R([vbslq_u32(t40[0], t42[0], x6[0])]);
			}
			let t43: R<1> = R([vbicq_u32(t27[0], t39[0])]);
			{
				x7 = R([vbslq_u32(t43[0], x8[0], x7[0])]);
			}
		}
		let t44: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		let t45: R<1> = R([vcltq_u32(x6[0], t44[0])]);
		let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
		let mut t47: R<1> = t45;
		if any(&t46) {
			let t48: R<2>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a0, t50[j], 1u32);
					t51[j] = vgetq_lane_u32::<0>(t53[0]);
					t51[8 + j] = vgetq_lane_u32::<0>(t53[1]);
				}
				t48 = core::mem::transmute::<[u32; 16], R<2>>(t51);
			} else {
				let t54 = splat64(a0 as usize as u64);
				let t55 = splat(1u32);
				t48 = i8662c43f4e55a1aa(l, lid0, t46, t54, x6, t55);
			}
			let t56: R<1> = R([t48[0]]);
			let t57: R<1> = R([vceqq_u32(t56[0], x2[0])]);
			t47 = R([vbslq_u32(t46[0], t57[0], t47[0])]);
		}
		res = R([vbslq_u32(live[0], t47[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `kill_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b695c2e87aec63a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: R<1>, x4: u32, x5: u32) -> R<1> {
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
	let t17: R<1> = R([vsubq_u32(x3[0], x7[0])]);
	let t18 = splat(x6);
	let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
	let mut t20 = Z1;
	let t21: R<1> = R([vandq_u32(live[0], t19[0])]);
	let t22: R<1> = R([vbicq_u32(live[0], t19[0])]);
	{
		t20 = R([vbslq_u32(t21[0], x3[0], t20[0])]);
	}
	{
		let t23 = splat(x6);
		let t24: R<1> = R([vaddq_u32(x7[0], t23[0])]);
		t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
	}
	x11 = t20;
	x12 = x7;
	let mut t25 = live;
	loop {
		let t26: R<1> = R([vcltq_u32(x12[0], x11[0])]);
		t25 = R([vandq_u32(t25[0], t26[0])]);
		if !any(&t25) { break; }
		let mut t27 = Z1;
		let t28: R<1> = R([vceqq_u32(x12[0], x8[0])]);
		let t29: R<1> = R([vandq_u32(t25[0], t28[0])]);
		if any(&t29) {
			t27 = R([vorrq_u32(t27[0], t29[0])]);
		}
		let t30: R<1> = R([vbicq_u32(vandq_u32(t25[0], live[0]), t27[0])]);
		if any(&t30) {
			x13 = x12;
			let t31: R<1> = R([vsubq_u32(x11[0], x12[0])]);
			let t32 = splat(x4);
			let t33: R<1> = R([vcltq_u32(t31[0], t32[0])]);
			let mut t34 = Z1;
			let t35: R<1> = R([vandq_u32(t30[0], t33[0])]);
			let t36: R<1> = R([vbicq_u32(t30[0], t33[0])]);
			{
				t34 = R([vbslq_u32(t35[0], x11[0], t34[0])]);
			}
			{
				let t37 = splat(x4);
				let t38: R<1> = R([vaddq_u32(x12[0], t37[0])]);
				t34 = R([vbslq_u32(t36[0], t38[0], t34[0])]);
			}
			x14 = t34;
			let mut t39 = t30;
			loop {
				let t40: R<1> = R([vcltq_u32(x13[0], x14[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41: R<1> = R([vaddq_u32(x13[0], x14[0])]);
				x15 = R([vshlq_u32(t41[0], vdupq_n_s32(-1))]);
				let t42 = splat(4u32);
				let t43: R<1> = R([vmulq_u32(t42[0], x15[0])]);
				let t44 = splat(x2);
				let t45: R<1> = R([vaddq_u32(t44[0], t43[0])]);
				let t46 = ix_on(t39, t45);
				let t47 = ld_u32(x1 as *const u8, t46, 1);
				let t48: R<1>;
				let t49 = bits(&t39);
				if t49.count_ones() <= 2 {
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
					let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t52 = [0u32; 8];
					let mut t53 = t49;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i77a8abf871356497(l, lid0, splat(u32::MAX), x0, t50[j], t51[j]);
						t52[j] = if t54 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 8], R<1>>(t52);
				} else {
					t48 = i2c6b2c14cad040fb(l, lid0, t39, x0, t47, x9);
				}
				let t55: R<1> = R([vandq_u32(t39[0], t48[0])]);
				{
					let t56 = splat(1u32);
					let t57: R<1> = R([vaddq_u32(x15[0], t56[0])]);
					x13 = R([vbslq_u32(t55[0], t57[0], x13[0])]);
				}
				let t58: R<1> = R([vbicq_u32(t39[0], t48[0])]);
				{
					x14 = R([vbslq_u32(t58[0], x15[0], x14[0])]);
				}
			}
			let t59: R<1> = R([vsubq_u32(x13[0], x12[0])]);
			let t60: R<1> = R([vaddq_u32(x10[0], t59[0])]);
			x10 = R([vbslq_u32(t30[0], t60[0], x10[0])]);
		}
		let t61: R<1> = R([vandq_u32(t25[0], live[0])]);
		let t62 = splat(x4);
		let t63: R<1> = R([vaddq_u32(x12[0], t62[0])]);
		x12 = R([vbslq_u32(t61[0], t63[0], x12[0])]);
	}
	res = x10;
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0be9b95ce77278f4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<2> {
    let a0: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if ((a0) == (4294967295u32)) {
		t0 = splat64(0i64 as u64);
	} else {
		t0 = idb90ef6f2db55143(l, lid0, live, x0, x1, a0);
	}
	res = t0;
	return res;
}

/// `merge_passes_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c4f9834e04041c3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<1>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = i15d1b15cfe64b877(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					x10 = t15;
					let mut t24 = Z1;
					let t25: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t26: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t27 = splat(1u32);
						t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
					}
					{
						t24 = R([vbslq_u32(t26[0], t1[0], t24[0])]);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t24)[j]);
					}
					let t29: R<1> = R([vandq_u32(x10[0], live[0])]);
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t32: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t31) {
						let t33: R<1>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = i7c1922c852387221(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i7c1922c852387221(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `merge_rowsout_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c6e667babedae6f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x8 = ia633b00d1c38c00e(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t11 = i9358ee3d391b3bc3(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i0aa8d24318f1973d(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i9927e8cb7da42080(l, lid0, live, t11.as_ptr());
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u32((t15.as_ptr() as *const u8) as *const u8, t17, 184);
		let t19 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t20 = splat(t19);
		let t21: R<1> = R([vmulq_u32(t18[0], t20[0])]);
		let t22 = if7cc912f7ddd430a(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), t21);
		let t23 = i31094903b6b44f74(l, lid0, live, t13.as_ptr());
		let t24 = splat(t23);
		let t25: R<1> = R([vcltq_u32(t0[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
		if any(&t26) {
			ib99987c0a52846bc(l, lid0, t26, t11.as_ptr(), t13.as_ptr(), x10);
			ib02efcbcf6030574(l, lid0, t26, t11.as_ptr(), t13.as_ptr(), x10);
		}
		let t27 = i9927e8cb7da42080(l, lid0, live, t11.as_ptr());
		let t28 = ix_on(live, t16);
		let t29 = ld_u32((t27.as_ptr() as *const u8) as *const u8, t28, 184);
		let t30 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t31 = splat(t30);
		let t32: R<1> = R([vmulq_u32(t29[0], t31[0])]);
		let t33: R<1> = R([vcltq_u32(t0[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = i015a03def0dbeb88(l, lid0, t34, t11.as_ptr(), x13);
			let t36 = bits(&t34);
			if t36.count_ones() <= 2 {
				let mut t37 = t36;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t39: *const u8 = ((t35.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i71ba3d056253ccfd(l, lid0, x13, t38, t39, x10.wrapping_add(j as u32));
				}
			} else {
				i745d54c4a0b21e1c(l, lid0, t34, x13, t22.as_ptr() as *const u8, 0u32, t35.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `ukl_reduce64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `named_blocks_named_blocks_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ca62c7b7c0075f3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	x11 = ia633b00d1c38c00e(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
	x22 = i6619cdf7bed41e78(l, lid0, splat(u32::MAX), arg0, x18);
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
			let t24 = i23973dd9b43cb883(l, lid0, t22, arg0, x18, t20);
			t23 = R([vbslq_u32(t22[0], t24[0], t23[0])]);
		}
		x26 = t23;
		if any(&x26) {
			let mut t25 = [0u8; 40];
			(t25.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t25.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t25.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t25.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t25.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t25.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t25.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t25.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t25.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t26 = i5b305548a35089ea(l, lid0, x26, arg0, t25.as_ptr(), t20, x24.as_mut_ptr() as *const u8, 0u32);
			x25 = R([vbslq_u32(x26[0], t26[0], x25[0])]);
		}
		let t27 = splat(1u32);
		let t28: R<1> = R([vandq_u32(x25[0], t27[0])]);
		let t29: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))]);
		let t30: R<1> = R([vandq_u32(t29[0], t27[0])]);
		let t31: R<1> = R([vaddq_u32(t28[0], t30[0])]);
		let t32: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32)))]);
		let t33: R<1> = R([vandq_u32(t32[0], t27[0])]);
		x27 = R([vaddq_u32(t31[0], t33[0])]);
		let t34 = splat(3u32);
		let t35: R<1> = R([vandq_u32(x25[0], t34[0])]);
		let t36: R<1> = R([vcneq_u32(t35[0], t34[0])]);
		x28 = R([vandq_u32(x26[0], t36[0])]);
		let t37 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t16, 8);
		x29_4 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		let mut t38 = Z1;
		let t39: R<1> = R([vmvnq_u32(x28[0])]);
		{
			t38 = R([vbslq_u32(x28[0], t27[0], t38[0])]);
		}
		{
			t38 = R([vbslq_u32(t39[0], t15[0], t38[0])]);
		}
		let t40 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t38, x9, x10, arg8);
		x30_0 = ld_u32((t40.as_ptr() as *const u8) as *const u8, t16, 8);
		x30_4 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		x31 = 0u32;
		x32 = t15;
		loop {
			if !(x31 < 3u32) { break; }
			let t41: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((x31 & 31) as i32)))]);
			let t42: R<1> = R([vandq_u32(t41[0], t27[0])]);
			let t43: R<1> = R([vcneq_u32(t42[0], t15[0])]);
			if any(&t43) {
				let t44: R<1> = R([vaddq_u32(x19[0], x29_0[0])]);
				let t45 = x32;
				x32 = R([vsubq_u32(x32[0], t43[0])]);
				let t46: R<1> = R([vaddq_u32(t44[0], t45[0])]);
				let t47 = ix_on(t43, t16);
				let t48 = ld_u32((x24.as_mut_ptr() as *const u8).wrapping_add((x31 as u64).wrapping_mul(4u64) as usize) as *const u8, t47, 12);
				let t49 = bits(&t43);
				if t49.count_ones() <= 2 {
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
					let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
					let mut t52 = t49;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x16, t50[j], ((t51[j] as usize).wrapping_mul(1) as u64) as i64);
					}
				} else {
					let t53 = cat_w(lo(t48), Z1);
					idd78f41517331159(l, lid0, t43, x16, t46, t53);
				}
			}
			let t54 = x31;
			x31 = x31.wrapping_add(1u32);
		}
		if any(&x28) {
			let t55: R<1> = R([vaddq_u32(x20[0], x30_0[0])]);
			let t56 = splat(x18);
			let t57 = splat(x15_20);
			let t58 = i2b9bbff694698da1(l, lid0, x28, arg0, t56, t20, t57);
			let t59 = bits(&x28);
			if t59.count_ones() <= 2 {
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t55);
				let t61 = core::mem::transmute::<R<2>, [u32; 16]>(t58);
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					i80ebbc824f838156(l, lid0, splat(u32::MAX), x17, t60[j], ((t61[8 + j] as u64) << 32 | t61[j] as u64) as i64);
				}
			} else {
				idd78f41517331159(l, lid0, x28, x17, t55, t58);
			}
		}
		x19 = R([vaddq_u32(x19[0], x29_4[0])]);
		x20 = R([vaddq_u32(x20[0], x30_4[0])]);
		x21 = x21.wrapping_add(x10);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	let t63 = i946ddbd1dfdfe129(l, lid0, x16, x19, x9, x10, arg8);
	let t64 = i946ddbd1dfdfe129(l, lid0, x17, x20, x9, x10, arg8);
}

/// `span_set`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `kill_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

