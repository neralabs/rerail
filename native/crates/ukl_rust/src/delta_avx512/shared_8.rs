//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `live_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6304b778c236cb39(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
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
		let t3 = ifc20916d857b0a51(l, lid0, t0, x0b, x0i, x3);
		x5 = ie20e862f635e20f7(l, lid0, t0, x0b, x0i, t3.as_ptr() as *const u8, 0u32, x2);
		let t4: R<1> = R([vcneq_u32(x5[0], t1[0])]);
		let t5: R<1> = R([vandq_u32(t0[0], t4[0])]);
		let mut t6: R<1> = t4;
		if any(&t5) {
			let t7 = iea55c25c452660b0(l, lid0, t5, x0b, x0i, x1, x5);
			t6 = R([vbslq_u32(t5[0], t7[0], t6[0])]);
		}
		let t8: R<1> = R([vandq_u32(t0[0], t6[0])]);
		{
			res = R([vbslq_u32(t8[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t9) {
			let t10 = iota(0u32);
			let t11 = ix_on(t9, t10);
			x3 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t11, 64);
		}
		let t12: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t13 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `phase_ixoffs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63053bb417b59ad9(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(196usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0.wrapping_add(1u32)).unwrap_or(0);
	x6 = x4.checked_rem(a0.wrapping_add(1u32)).unwrap_or(0);
	x7 = ib3d2cb72f158fd81(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = icee69bb5ece9cecd(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t0 {
		return;
	}
	x8 = 0u32;
	x9 = a1;
	loop {
		if !(x8 < x9) { break; }
		x10 = x8.wrapping_add(x9).checked_div(2u32).unwrap_or(0);
		x11 = (a2.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x5.wrapping_mul(a1).wrapping_add(x10))) as u64) as usize) as *const u32).read_unaligned();
		if (((((((a2.wrapping_add((((a3).wrapping_add((8u32).wrapping_mul(x11))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & ((a0).wrapping_sub(1u32)))) < (x6)) {
			x8 = x10.wrapping_add(1u32);
		} else {
			x9 = x10;
		}
	}
	let t1 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(32u32), 4u32);
	(x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *mut u32).write_unaligned(x8);
}

/// `phase_sketch`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63833109f55b895d(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, arg29: *const u8, arg29_x7: *const u8, arg5: *const u8) {
    let a0: u32 = (x0.wrapping_add(200usize) as *const u32).read_unaligned();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x17 = Z1;
	let mut live = splat(u32::MAX);
	x9 = x2.wrapping_add(((383u32 & (!63u32)) as u64) as usize).wrapping_add((x3.wrapping_mul(84352u32) as u64) as usize);
	x10 = 0u64 as u64 as usize as *const u8;
	x11 = 4294967295u32;
	x12 = 0u32;
	if ((a0) != (4294967295u32)) {
		x10 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, a0);
		x13 = (x10.wrapping_add(336usize) as *const u64).read_unaligned() as u32;
		x14 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32), 1u32);
		let t0 = i8e57f017c4174f5f(l, lid0, x10, x13.wrapping_add(216u32));
		let mut t1: bool = t0 > 8u32.wrapping_mul(x3);
		if t1 {
			let t2 = i8e57f017c4174f5f(l, lid0, x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			t1 = t2 > 0u32;
		}
		if t1 {
			x11 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)), 1u32);
			let t3 = i8e57f017c4174f5f(l, lid0, x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			x12 = x11.wrapping_add(t3);
		}
	}
	if ((x11) != (4294967295u32)) {
		ic51006b3beebfbb2(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x15 = i5d1e6755a9f85b05(l, lid0, splat(u32::MAX), x1);
	x16 = i5f24ed675e925d7d(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t4 = iota(x4);
		let t5 = Z1;
		let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
		{
			let t8 = bits(&t7);
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				iea1a89895a6ffe6b(l, lid0, x9);
			}
			let mut t10 = splat(if x11 != 4294967295u32 { u32::MAX } else { 0 });
			if (((x11) != (4294967295u32))) {
				let t11: R<1>;
				let t12 = bits(&t7);
				let mut t13 = [0u32; 16];
				let mut t14 = t12;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = ibf0c11b4d563f5fb(l, lid0, x9, x10, x11, x12);
					t13[j] = if t15 { u32::MAX } else { 0 };
				}
				t11 = core::mem::transmute::<[u32; 16], R<1>>(t13);
				t10 = R([vmvnq_u32(t11[0])]);
			}
			let t16: R<1> = R([vandq_u32(t10[0], t7[0])]);
			if any(&t16) {
				let t17 = bits(&t7);
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					iea1a89895a6ffe6b(l, lid0, x9);
				}
			}
		}
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	ia1a3d7c522a474c5(l, lid0, x9, x1, x15, x3, x4, x5, arg29);
	i9bf33e1a1b70a37f(l, lid0, x9, x0, a0, x1, x16, x3, x4, x5, arg29);
	x17 = i63b95c1111b1cd09(l, lid0, x9, 0u64 as u64 as usize as *const u8, 0u32, x4, x5, arg29);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t19 = iota(x4);
		let t20 = Z1;
		let t21: R<1> = R([vceqq_u32(t19[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		{
			let t23 = splat(8u32);
			let t24 = i59c3730dd6eb9d73(l, lid0, t22, arg5, 1u32, x17, t23);
			let t25 = bits(&t22);
			if t25 != 0 {
			    let j = 31 - t25.leading_zeros() as usize;
			    (arg29_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t24)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x18 = (arg29_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x18) == (4294967295u32)) {
		return;
	}
	let t26 = i63b95c1111b1cd09(l, lid0, x9, x1, x18, x4, x5, arg29);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t27 = iota(x4);
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(t27[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		{
			let t31: R<1>;
			let t32 = bits(&t30);
			let mut t33 = [0u32; 16];
			let mut t34 = t32;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x1, x15.wrapping_add(216u32), 1u32);
				t33[j] = t35;
			}
			t31 = core::mem::transmute::<[u32; 16], R<1>>(t33);
			let t36 = splat(8u32.wrapping_mul(x3));
			let t37: R<1> = R([vaddq_u32(t31[0], t36[0])]);
			let t38 = bits(&t30);
			let t39 = core::mem::transmute::<R<1>, [u32; 16]>(t37);
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
			let mut t41 = t38;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t39[j], x18, t40[j], 1u32);
			}
		}
	}
}

/// `sk_group_emit`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63b95c1111b1cd09(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg29: *const u8) -> R<1> {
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
				t54 = i90dca857219f549d(l, lid0, t51, x11);
			}
			t52 = R([vbslq_u32(t51[0], t54[0], t52[0])]);
		}
		{
			t52 = R([vbslq_u32(t53[0], t2[0], t52[0])]);
		}
		let t60 = i5f9cdb7de8d76d07(l, lid0, splat(u32::MAX), t52, x3, x4, arg29);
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
			let t125 = bits(&t124);
			if t125.count_ones() <= 2 {
				let mut t126 = t125;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let mut x19_j: u32 = t127[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18) { break; }
						let mut t128: bool = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t128 {
							t128 = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t129: u32;
						if t128 {
							t129 = 1u32;
						} else {
							t129 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t129);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t130 = words1(x19);
					t130[j] = x19_j as u32;
					x19 = regs1(t130);
				}
				break;
			}
			let t131 = iota(x20);
			let t132 = splat(x18);
			let t133: R<1> = R([vcltq_u32(t131[0], t132[0])]);
			t124 = R([vandq_u32(t124[0], t133[0])]);
			if !any(&t124) { break; }
			let t134 = ix_on(t124, t131);
			let t135 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t134, 16);
			let t136 = ne64(t135, splat64((-1i64) as u64));
			let t137 = ix_on(t124, t131);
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
		let t147 = ic3ce0412218a82a2(l, lid0, splat(u32::MAX), x19, x3, x4, arg29);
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
		let t160 = i90dca857219f549d(l, lid0, splat(u32::MAX), t159);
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
					t173 = i90dca857219f549d(l, lid0, x23, t172);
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
					t181 = i90dca857219f549d(l, lid0, x23, t180);
				}
				let t187: R<1> = R([vaddq_u32(t173[0], t181[0])]);
				t169 = R([vbslq_u32(x23[0], t187[0], t169[0])]);
			}
			{
				t169 = R([vbslq_u32(t170[0], t2[0], t169[0])]);
			}
			let t188 = i5f9cdb7de8d76d07(l, lid0, splat(u32::MAX), t169, x3, x4, arg29);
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
		let t224 = bits(&t223);
		if t224.count_ones() <= 2 {
			let mut t225 = t224;
			while t225 != 0 {
				let j = t225.trailing_zeros() as usize;
				t225 &= t225 - 1;
				let t226 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
				let mut x28_j: u32 = t226[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27) { break; }
					let t227: u32;
					if (((x26.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t227 = 1u32;
					} else {
						t227 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t227);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t228 = words1(x28);
				t228[j] = x28_j as u32;
				x28 = regs1(t228);
			}
			break;
		}
		let t229 = iota(x29);
		let t230 = splat(x27);
		let t231: R<1> = R([vcltq_u32(t229[0], t230[0])]);
		t223 = R([vandq_u32(t223[0], t231[0])]);
		if !any(&t223) { break; }
		let mut t232: R<1>;
		if all(&t223) {
			let t233 = (x26 as *const u32).add(x29 as usize);
			t232 = R([vld1q_u32(t233.add(0))]);
		} else {
			let t234 = ix_on(t223, t229);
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
	let t245 = ic3ce0412218a82a2(l, lid0, splat(u32::MAX), x28, x3, x4, arg29);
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
	let t271 = i90dca857219f549d(l, lid0, splat(u32::MAX), t270);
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
	res = i5046a9320aa3509f(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg29);
	return res;
}

/// `clif_f16_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6415af794cd002ec(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = ie01aa6cb23c343d7(l, lid0, live, x0, x1, x2, x3);
	let t0 = ida3cba2743ab197c(l, lid0, live, x0, x1, x2, x3);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x4);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = idac1e0f63776b4cc(l, lid0, live, t1, t3);
	return res;
}

/// `delta_set_grid`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64171258a33c2bed(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add((0u32.wrapping_add((x1 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	let t0: u32;
	if (((x1.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x2.wrapping_add(16u32).wrapping_sub(1u32).checked_div(16u32).unwrap_or(0);
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `clif_f16_first_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64b67229280c6fb9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i47a1da96a9d03cff(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6: R<1> = R([vaddq_u32(x3[0], t1[0])]);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64b748e93d5fad5a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = i44ecaa5fe41c6be1(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t15[0], t16[0], x8[0])]);
		let t17: R<1> = R([vcneq_u32(t16[0], t0[0])]);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x8[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
		t15 = R([vandq_u32(t15[0], t20[0])]);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23: R<1> = R([vcltq_u32(t22[0], x8[0])]);
			t21 = R([vandq_u32(t21[0], t23[0])]);
			if !any(&t21) { break; }
			let t24: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vaddq_u32(t25[0], x4[0])]);
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t30 = splat(255u32);
			let t31: R<1> = R([vandq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vcneq_u32(t28[0], t31[0])]);
			let t33: R<1> = R([vorrq_u32(t24[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t21[0], t33[0])]);
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t34[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			let t36: R<1> = R([vandq_u32(t21[0], live[0])]);
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = R([vsubq_u32(x4[0], t36[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		t15 = R([vandq_u32(t15[0], live[0])]);
	}
	if any(&live) {
		let t39: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t40: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
		res = R([vbslq_u32(live[0], t41[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_tg_reduce64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64dbaa6b06ec0899(l: &Launch, lid0: u32, x0: u32, mut x1: R<2>, x2: u32, x3: u32, arg29_x4: *const u8) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x5 = x2 & 15u32;
	x6 = x2 >> 4;
	x7 = x3.checked_div(16u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 16u32) { break; }
		let t0 = i662b0223043f9759(l, lid0, x1, x8);
		x1 = i0c8f0abfc36d3c6c(l, lid0, x0, x1, t0);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 15))) {
	} else {
		let t1 = iota(x5);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let t5: R<1> = R([x1[0]]);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg29_x4.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: R<1> = R([t7[0]]);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg29_x4.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t8)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x9 = ((arg29_x4.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg29_x4.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg29_x4.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg29_x4.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		x9 = if46d1f2ab5c86547(l, lid0, x0, x9, t10);
		let t11 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	res = splat64(x9);
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64eda2be7e4e2e2d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia2a383a3478511a8(l, lid0, live, x0, x1);
	}
}

/// `rr_number`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6531ec74e1f67289(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: &mut R<2>) -> R<1> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z1; 5];
	let [mut x6, mut x7, mut x3_0] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i741bd9ffc8f537c8(l, lid0, live, t5, x1);
	let t7 = splat(44u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t11: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
		let t12: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
		let t13 = cat_w(lo(t11), lo(t12));
		let t14 = splat64(x0b as usize as u64) + t13;
		let t15 = cat_w(lo(t14), hi(t14));
		let t16 = iaf99b94ce042294e(l, lid0, live, t15, x1);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		x3_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t18, 24);
		let t19 = addrs_w(x3_0, live);
		let t20 = ix_on(live, t17);
		x3_8 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(8) as *const u8, t20, 24);
		let t21 = ix_on(live, t17);
		x3_12 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(12) as *const u8, t21, 24);
		x4 = x3_8;
		let t22: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t23: R<1> = R([x4[0]]);
		let t24 = x3_0 + cat_w(t23, Z1);
		let t25 = lda_u8(t24, live);
		let t26 = splat(45i32 as u32);
		let t27: R<1> = R([vceqq_u32(t25[0], t26[0])]);
		x5 = R([vandq_u32(t22[0], t27[0])]);
		let t28: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t29: R<1> = R([x4[0]]);
		let t30 = x3_0 + cat_w(t29, Z1);
		let t31 = lda_u8(t30, live);
		let t32: R<1> = R([vceqq_u32(t31[0], t26[0])]);
		let t33: R<1> = R([x4[0]]);
		let t34 = x3_0 + cat_w(t33, Z1);
		let t35 = lda_u8(t34, live);
		let t36 = splat(43i32 as u32);
		let t37: R<1> = R([vceqq_u32(t35[0], t36[0])]);
		let t38: R<1> = R([vorrq_u32(t32[0], t37[0])]);
		let t39: R<1> = R([vandq_u32(t28[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
		{
			let t41 = x4;
			x4 = R([vsubq_u32(x4[0], t40[0])]);
		}
		let t42: R<1> = R([vceqq_u32(x4[0], x3_12[0])]);
		let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
		{
			let t44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t43[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t45 = Z2;
			let t46: R<1> = R([vandq_u32(live[0], x5[0])]);
			let t47: R<1> = R([vbicq_u32(live[0], x5[0])]);
			{
				let t48 = splat64(9223372036854775808u64);
				t45 = R(core::array::from_fn(|r| vbslq_u32(t46[0], t48[r], t45[r])));
			}
			{
				let t49 = splat64(9223372036854775807u64);
				t45 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t49[r], t45[r])));
			}
			x7 = t45;
			let mut t50 = live;
			loop {
				let t51: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
				t50 = R([vandq_u32(t50[0], t51[0])]);
				if !any(&t50) { break; }
				let t52: R<1> = R([x4[0]]);
				let t53 = x3_0 + cat_w(t52, Z1);
				let t54 = lda_u8(t53, t50);
				let t55 = splat(48u32);
				x8 = R([vsubq_u32(t54[0], t55[0])]);
				let t56 = splat(9u32);
				let t57: R<1> = R([vcgtq_u32(x8[0], t56[0])]);
				let t58: R<1> = R([x8[0]]);
				let t59 = x7 - cat_w(t58, Z1);
				let t60 = splat(10u32);
				let (mut t61xl, mut t61xh, mut t61yl, mut t61yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
				vst1q_u32(t61xl.as_mut_ptr().add(0), t59[0]); vst1q_u32(t61xh.as_mut_ptr().add(0), t59[1]); vst1q_u32(t61yl.as_mut_ptr().add(0), t60[0]); vst1q_u32(t61yh.as_mut_ptr().add(0), Z);
				for j in 0..16 { let q = (((t61xh[j] as u64) << 32 | t61xl[j] as u64) as u64).checked_div(((t61yh[j] as u64) << 32 | t61yl[j] as u64) as u64).unwrap_or(0) as u64; t61xl[j] = q as u32; t61xh[j] = (q >> 32) as u32; }
				let t62: R<1> = R([vld1q_u32(t61xl.as_ptr().add(0))]);
				let t63: R<1> = R([vld1q_u32(t61xh.as_ptr().add(0))]);
				let t64 = cat_w(t62, t63);
				let t65 = lt64(t64, x6);
				let t66: R<1> = R([vorrq_u32(t57[0], t65[0])]);
				let t67: R<1> = R([vandq_u32(t50[0], t66[0])]);
				{
					let t68 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t67[0], t68[0], res[0])]);
					live = R([vbicq_u32(live[0], t67[0])]);
				}
				let t69: R<1> = R([vandq_u32(t50[0], live[0])]);
				if any(&t69) {
					let t70 = x6 * splat64(10u64);
					let t71: R<1> = R([x8[0]]);
					let t72 = t70 + cat_w(t71, Z1);
					x6 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t72[r], x6[r])));
				}
				let t73: R<1> = R([vandq_u32(t50[0], live[0])]);
				let t74 = splat(1u32);
				let t75: R<1> = R([vaddq_u32(x4[0], t74[0])]);
				let t76 = x4;
				x4 = t75;
				t50 = R([vandq_u32(t50[0], live[0])]);
			}
			if any(&live) {
				let mut t77 = Z2;
				let t78: R<1> = R([vandq_u32(live[0], x5[0])]);
				let t79: R<1> = R([vbicq_u32(live[0], x5[0])]);
				{
					let t80 = splat64(0u64) - x6;
					t77 = R(core::array::from_fn(|r| vbslq_u32(t78[0], t80[r], t77[r])));
				}
				{
					t77 = R(core::array::from_fn(|r| vbslq_u32(t79[0], x6[r], t77[r])));
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t77[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
				let t81 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t81[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `src_written`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65c1e27605a5ff7c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0.wrapping_add(184usize) as *const *const u8).read_unaligned();
	let mut x1: bool = false;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x1 = 1i32 != 0;
	x2 = 0u32;
	loop {
		if !(x2 < (a0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let mut t0: bool = x1;
		if t0 {
			let t1 = i369924d78e255c9f(l, lid0, live, a0, x2);
			t0 = t1 == 8u32;
		}
		x1 = t0;
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let mut t3: bool = x1;
	if t3 {
		t3 = (a0.wrapping_add(12usize) as *const u32).read_unaligned() == 0u32;
	}
	let mut t4: bool = t3;
	if t4 {
		t4 = (a0.wrapping_add(8usize) as *const u32).read_unaligned() == 0u32;
	}
	let mut t5: bool = t4;
	if t5 {
		let t6 = if564251c6af5ebfb(l, lid0, live, x0);
		t5 = t6 <= 16u32;
	}
	res = t5;
	return res;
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

/// `clif_tape_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6688ba46b26f7751(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5: R<1>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t11 = [0u32; 16];
			let mut t12 = t6;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i1903e86179300a8c(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			t5 = i373911c0ed699705(l, lid0, t4, x0, x1, x2, x3);
		}
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t14: R<1>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t20 = [0u32; 16];
			let mut t21 = t15;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = iffed7118840c767b(l, lid0, splat(u32::MAX), ((t16[16 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = vgetq_lane_u32::<0>(t22[0]);
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t14 = if81758694a394fd9(l, lid0, live, x0, x1, x2, x3);
		}
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `cache_commit_commit_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66df3857dec31f6d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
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
		(x33.wrapping_add(328usize) as *mut u64).write_unaligned((arg2 as *const u64).read_unaligned());
		(x33.wrapping_add(336usize) as *mut u64).write_unaligned(0u64);
	}
}

/// `clif_f17_cell`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i671bd9e5c0f5e594(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>, x4: R<1>, x5: u32, x6: u32, x7: R<1>) -> R<1> {
	let mut x8 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = i1ef9772dd28e060c(l, lid0, live, x0, &mut (*x1), x2, x5);
	let t1: R<1> = R([vaddq_u32(t0[0], x4[0])]);
	x8 = i49a8c24a4067047b(l, lid0, live, x0, &mut (*x1), x2, x3, t1);
	let t2 = splat(255u32);
	let t3: R<1> = R([vcneq_u32(x8[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R([vbslq_u32(t5[0], x8[0], t4[0])]);
	}
	if any(&t6) {
		let t7 = i59619de8d3077f60(l, lid0, t6, x0, &mut (*x1), x2, x6, x7);
		t4 = R([vbslq_u32(t6[0], t7[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `sk_zigzag`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6754608daadf64a0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `sk_add_shared`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67a33d1755c73771(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let [mut x2, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	x3 = i5aa00a19c3fbfef0(l, lid0, live, x2);
	x4 = ie4bbd2ef4cb219d2(l, lid0, live, x2);
	ie3d0a506c9f3ffaf(l, lid0, live, x0, x3, x4);
	let t0 = ie2ce9d5c0b08a4d6(l, lid0, live, x2);
	let t1 = i8fa391c66739d81b(l, lid0, live, x2);
	i78d3567123ae05ac(l, lid0, live, x0.wrapping_add(336usize), t0, t1);
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t2 = if322c36acae7367f(l, lid0, live, x3, x4);
		let t3 = splat(1u32);
		i4cd57f57ba400b85(l, lid0, live, x0.wrapping_add(51536usize), t2, t3);
		res = splat64(0u64);
		return res;
	}
	let t4 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t5: R<1> = R([vshlq_n_u32::<2>(t4[0])]);
	let t6: R<1> = R([vshrq_n_u32::<30>(t4[0])]);
	let t7 = cat_w(t5, t6);
	let t8 = splat64(x0.wrapping_add(2384usize) as usize as u64) + t7;
	let t9 = cat_w(lo(t8), hi(t8));
	let t10 = splat(1u32);
	let t11 = i0ea53484ad1218db(l, lid0, live, t9, t10);
	x5 = cat_w(lo(t11), Z1);
	let t12 = splat64(2u64) * x5;
	res = t12 + splat64(1u64);
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i684c3e484c8fb561(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = iedd4c0bdcd0e34c5(l, lid0, live, x3b, x3i, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		let t1: R<1> = R([vcneq_u32(x6[0], x2[0])]);
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = ic6b9fac8bb7f72e6(l, lid0, t0, x0b, x0i, x6);
		let t3 = i03eb5db58d06f6ed(l, lid0, t0, t2.as_ptr() as *const u8, 0u32, x5, x4);
		let t4: R<1> = R([vandq_u32(t0[0], t3[0])]);
		{
			let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t4[0], t5[0], res[0])]);
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		let t6: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t6) {
			let t7 = iota(0u32);
			let t8 = ix_on(t6, t7);
			x6 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t8, 64);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_total`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6874341529fc457a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `src_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68b1b0592c76ad56(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 208]; 16] {
	let mut x4 = [[0u8; 208]; 16];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 208]; 16] = [[0u8; 208]; 16];
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t0[j] != 0 { core::ptr::copy(x0, ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 176); } }
	if x3 {
		let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t2 = splat64(t1 as usize as u64);
		let t3 = iota(0u32);
		let t4 = words1(t3);
		stj_u64(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *mut u8).add(t4[j] as usize * 208));
		let t5 = ix_on(live, t3);
		let t6 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *const u8, t5, 208);
		let t7 = t6 + splat64(344u64);
		let t8 = words1(t3);
		stj_u64(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t8[j] as usize * 208));
		let t9 = splat((x2 as *const u32).read_unaligned());
		let t10 = words1(t3);
		stj_u32(live, t9, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(200u64 as usize) as *mut u8).add(t10[j] as usize * 208));
		let t11 = ix_on(live, t3);
		let t12 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *const u8, t11, 208);
		let t13 = ifffd04008e69d207(l, lid0, live, t12);
		let t14 = words1(t3);
		stj_u32(live, t13, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(204u64 as usize) as *mut u8).add(t14[j] as usize * 208));
		let t15 = splat(4294967295u32);
		let t16 = words1(t3);
		stj_u32(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t16[j] as usize * 208));
		let t17 = Z1;
		let t18 = words1(t3);
		stj_u32(live, t17, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t18[j] as usize * 208));
		for j in 0..16 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	let t19 = splat64(0u64);
	let t20 = iota(0u32);
	let t21 = words1(t20);
	stj_u64(live, t19, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *mut u8).add(t21[j] as usize * 208));
	let t22 = splat(x5_0);
	let t23 = words1(t20);
	stj_u32(live, t22, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t23[j] as usize * 208));
	let t24 = splat(x5_4);
	let t25 = words1(t20);
	stj_u32(live, t24, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t25[j] as usize * 208));
	let t26 = splat(x5_8);
	let t27 = words1(t20);
	stj_u32(live, t26, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(200u64 as usize) as *mut u8).add(t27[j] as usize * 208));
	let t28 = i3263a9b19f7c8ac8(l, lid0, live, x0, x5_0);
	let t29 = splat64(t28.wrapping_add(424usize) as usize as u64);
	let t30 = words1(t20);
	stj_u64(live, t29, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t30[j] as usize * 208));
	let t31 = Z1;
	let t32 = words1(t20);
	stj_u32(live, t31, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(204u64 as usize) as *mut u8).add(t32[j] as usize * 208));
	x6 = x5_0;
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t33 = i923e9125912f276d(l, lid0, live, x0, x6);
		let t34 = ix_on(live, t20);
		let t35 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t34, 208);
		let t36 = ia55efe13f274c1d4(l, lid0, live, t33.as_ptr());
		let t37 = splat((t33.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned().wrapping_sub((t33.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_add(t36));
		let t38: R<1> = R([vaddq_u32(t35[0], t37[0])]);
		let t39 = words1(t20);
		stj_u32(live, t38, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(204u64 as usize) as *mut u8).add(t39[j] as usize * 208));
		x6 = (t33.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
		let t40 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	for j in 0..16 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `clif_tape_number`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68e9d8a36aeb7ef6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1 = splat(17u32);
	let t2: R<1> = R([vceqq_u32((*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut R<1>)).0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = i86df872dc5c27dd0(l, lid0, t3, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = iab845db0a6954e96(l, lid0, live, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(live[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_xpasses_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68f7702f2156de00(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i219b64a821183566(l, lid0, splat(u32::MAX), x0, x1, x2, 1i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = idf15d465efeb3803(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = ibb398414e703c345(l, lid0, splat(u32::MAX), t2.as_ptr());
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t5.as_ptr() as *const u32).read_unaligned().wrapping_mul(t6));
	let mut t7: bool = x9;
	if !t7 {
		t7 = x10;
	}
	res = t7;
	return res;
}

/// `intern_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69081e349e93a01a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: *const u8 = core::ptr::null();
	let mut x49: *const u8 = core::ptr::null();
	let mut x50: u32 = 0;
	let mut x51: u64 = 0;
	let mut x58: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let [mut x42, mut x43, mut x52, mut x55, mut x56, mut x57, mut x59, mut x60, mut x63, mut x64, mut x65, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x75, mut x76, mut x53_0, mut x61_0, mut x62_0, mut x53_4, mut x53_8, mut x53_12, mut x53_16, mut x53_20, mut x53_24, mut x53_25, mut x53_26, mut x53_28] = [Z1; 31];
	let mut x54 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i25c40bb3719e985a(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i2854445ffed4a333(l, lid0, splat(u32::MAX), t17);
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = i45693f05a5128d5e(l, lid0, (t16.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned());
	let t19 = i7a65648a5ac5d0ec(l, lid0, splat(u32::MAX), (t16.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), x40.wrapping_sub(1u32));
	let t20 = ie2b0f0cf4589d507(l, lid0, splat(u32::MAX), t19.as_ptr());
	let t21 = iacfba33cefde65c7(l, lid0, splat(u32::MAX), t18.as_ptr(), t19.as_ptr(), t20);
	let t22 = splat(4294967295u32);
	let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
	let mut t24 = Z1;
	let t25: R<1> = R([vmvnq_u32(t23[0])]);
	{
		let t26 = splat(x40);
		t24 = R([vbslq_u32(t23[0], t26[0], t24[0])]);
	}
	{
		let t27 = Z1;
		t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
	}
	x42 = t24;
	let t28 = splat(2u32);
	let t29: R<1> = R([vaddq_u32(x42[0], t28[0])]);
	let t30 = ibcbfef696fbc0c02(l, lid0, splat(u32::MAX), x39);
	let t31 = splat(2u32.wrapping_mul(t30));
	x43 = R([vaddq_u32(t29[0], t31[0])]);
	x44 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 0u32);
	x45 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 16u32);
	x46 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 24u32);
	let t32 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 48u32);
	x47 = t32.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x48 = arg29_x28.wrapping_add((2u32.wrapping_mul(x31) as u64).wrapping_mul(4u64) as usize);
	x49 = arg29_x28.wrapping_add((3u32.wrapping_mul(x31) as u64).wrapping_mul(4u64) as usize);
	x50 = 0u32;
	let mut t33 = live;
	loop {
		let t34 = splat(x50);
		let t35: R<1> = R([vcltq_u32(t34[0], x43[0])]);
		t33 = R([vandq_u32(t33[0], t35[0])]);
		if !any(&t33) { break; }
		x51 = i346c7d1c49ff7b3e(l, lid0, t33, t16.as_ptr(), x39, x42, x43, x50, x49, x30, x31, arg29);
		x50 = x51.wrapping_shr(32u64 as u32) as u32;
		let t36 = iota(x30);
		let t37 = splat(x51 as u32);
		let t38: R<1> = R([vcltq_u32(t36[0], t37[0])]);
		let mut t39 = Z1;
		let t40: R<1> = R([vandq_u32(t33[0], t38[0])]);
		let t41: R<1> = R([vbicq_u32(t33[0], t38[0])]);
		if any(&t40) {
			let mut t42: R<1>;
			if all(&t40) {
				let t43 = (x49 as *const u32).add(x30 as usize);
				t42 = R([vld1q_u32(t43.add(0))]);
			} else {
				let t44 = ix_on(t40, t36);
				let t45 = x49 as *const u32;
				let mut t46 = Z1;
				let t47 = words1(t44);
				t46 = ldj_u32(|j| t45.add(t47[j] as usize) as *const u8);
				t42 = t46;
			}
			t39 = R([vbslq_u32(t40[0], t42[0], t39[0])]);
		}
		{
			t39 = R([vbslq_u32(t41[0], t22[0], t39[0])]);
		}
		x52 = t39;
		x53_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x53_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x53_28 = t22;
		let t48: R<1> = R([vcneq_u32(x52[0], t22[0])]);
		let t49: R<1> = R([vandq_u32(t33[0], t48[0])]);
		if any(&t49) {
			let t50 = id883225458c6a69b(l, lid0, t49, t16.as_ptr(), x39, x42, x52);
			let t51 = iota(0u32);
			let t52 = ix_on(t49, t51);
			let t53 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t52, 32);
			x53_0 = R([vbslq_u32(t49[0], t53[0], x53_0[0])]);
			let t54 = ix_on(t49, t51);
			let t55 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 32);
			x53_4 = R([vbslq_u32(t49[0], t55[0], x53_4[0])]);
			let t56 = ix_on(t49, t51);
			let t57 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(8) as *const u8, t56, 32);
			x53_8 = R([vbslq_u32(t49[0], t57[0], x53_8[0])]);
			let t58 = ix_on(t49, t51);
			let t59 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(12) as *const u8, t58, 32);
			x53_12 = R([vbslq_u32(t49[0], t59[0], x53_12[0])]);
			let t60 = ix_on(t49, t51);
			let t61 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(16) as *const u8, t60, 32);
			x53_16 = R([vbslq_u32(t49[0], t61[0], x53_16[0])]);
			let t62 = ix_on(t49, t51);
			let t63 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(20) as *const u8, t62, 32);
			x53_20 = R([vbslq_u32(t49[0], t63[0], x53_20[0])]);
			let t64 = ix_on(t49, t51);
			let t65 = ld_u8((t50.as_ptr() as *const u8).wrapping_add(24) as *const u8, t64, 32);
			let t66: R<1> = R([vtstq_u32(t65[0], t65[0])]);
			x53_24 = R([vbslq_u32(t49[0], t66[0], x53_24[0])]);
			let t67 = ix_on(t49, t51);
			let t68 = ld_u8((t50.as_ptr() as *const u8).wrapping_add(25) as *const u8, t67, 32);
			let t69: R<1> = R([vtstq_u32(t68[0], t68[0])]);
			x53_25 = R([vbslq_u32(t49[0], t69[0], x53_25[0])]);
			let t70 = ix_on(t49, t51);
			let t71 = ld_u16((t50.as_ptr() as *const u8).wrapping_add(26) as *const u8, t70, 32);
			x53_26 = R([vbslq_u32(t49[0], t71[0], x53_26[0])]);
			let t72 = ix_on(t49, t51);
			let t73 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(28) as *const u8, t72, 32);
			x53_28 = R([vbslq_u32(t49[0], t73[0], x53_28[0])]);
		}
		let mut t74 = Z2;
		let t75: R<1> = R([vandq_u32(t33[0], x53_24[0])]);
		let t76: R<1> = R([vbicq_u32(t33[0], x53_24[0])]);
		if any(&t75) {
			let mut t77 = [[0u8; 32]; 16];
			let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x53_0);
			let t79 = core::mem::transmute::<R<1>, [u32; 16]>(x53_4);
			let t80 = core::mem::transmute::<R<1>, [u32; 16]>(x53_8);
			let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x53_12);
			let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x53_16);
			let t83 = core::mem::transmute::<R<1>, [u32; 16]>(x53_20);
			let t84 = core::mem::transmute::<R<1>, [u32; 16]>(x53_24);
			let t85 = core::mem::transmute::<R<1>, [u32; 16]>(x53_25);
			let t86 = core::mem::transmute::<R<1>, [u32; 16]>(x53_26);
			let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x53_28);
			for j in 0..16 { (t77[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t78[j]); (t77[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t79[j]); (t77[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t80[j]); (t77[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t81[j]); (t77[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t82[j]); (t77[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t83[j]); (t77[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t84[j] != 0); (t77[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t85[j] != 0); (t77[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t86[j] as u16); (t77[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t87[j]); }
			let t88: R<2>;
			let t89 = bits(&t75);
			if t89.count_ones() <= 2 {
				let mut t90 = [0u32; 32];
				let mut t91 = t89;
				while t91 != 0 {
					let j = t91.trailing_zeros() as usize;
					t91 &= t91 - 1;
					let t92: *const u8 = ((t77.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t93 = ie2b0f0cf4589d507(l, lid0, splat(u32::MAX), t92);
					t90[j] = vgetq_lane_u32::<0>(t93[0]);
					t90[16 + j] = vgetq_lane_u32::<0>(t93[1]);
				}
				t88 = core::mem::transmute::<[u32; 32], R<2>>(t90);
			} else {
				t88 = id088d8b602678365(l, lid0, t75, t77.as_ptr() as *const u8, 0u32);
			}
			t74 = R(core::array::from_fn(|r| vbslq_u32(t75[0], t88[r], t74[r])));
		}
		{
			let t94 = splat64(0u64);
			t74 = R(core::array::from_fn(|r| vbslq_u32(t76[0], t94[r], t74[r])));
		}
		x54 = t74;
		let mut t95 = Z1;
		let t96: R<1> = R([vandq_u32(t33[0], x53_24[0])]);
		let t97: R<1> = R([vbicq_u32(t33[0], x53_24[0])]);
		if any(&t96) {
			let mut t98 = [[0u8; 32]; 16];
			let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x53_0);
			let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x53_4);
			let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x53_8);
			let t102 = core::mem::transmute::<R<1>, [u32; 16]>(x53_12);
			let t103 = core::mem::transmute::<R<1>, [u32; 16]>(x53_16);
			let t104 = core::mem::transmute::<R<1>, [u32; 16]>(x53_20);
			let t105 = core::mem::transmute::<R<1>, [u32; 16]>(x53_24);
			let t106 = core::mem::transmute::<R<1>, [u32; 16]>(x53_25);
			let t107 = core::mem::transmute::<R<1>, [u32; 16]>(x53_26);
			let t108 = core::mem::transmute::<R<1>, [u32; 16]>(x53_28);
			for j in 0..16 { (t98[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t99[j]); (t98[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t100[j]); (t98[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t101[j]); (t98[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t102[j]); (t98[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t103[j]); (t98[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t104[j]); (t98[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t105[j] != 0); (t98[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t106[j] != 0); (t98[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t107[j] as u16); (t98[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t108[j]); }
			let t109: R<1>;
			let t110 = bits(&t96);
			if t110.count_ones() <= 2 {
				let t111 = core::mem::transmute::<R<2>, [u32; 32]>(x54);
				let mut t112 = [0u32; 16];
				let mut t113 = t110;
				while t113 != 0 {
					let j = t113.trailing_zeros() as usize;
					t113 &= t113 - 1;
					let t114: *const u8 = ((t98.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t115 = ia9179030867096ce(l, lid0, splat(u32::MAX), t18.as_ptr(), t114, (t111[16 + j] as u64) << 32 | t111[j] as u64);
					t112[j] = vgetq_lane_u32::<0>(t115[0]);
				}
				t109 = core::mem::transmute::<[u32; 16], R<1>>(t112);
			} else {
				t109 = iddc71ba9aee9eec9(l, lid0, t96, t18.as_ptr(), t98.as_ptr() as *const u8, 0u32, x54);
			}
			t95 = R([vbslq_u32(t96[0], t109[0], t95[0])]);
		}
		{
			t95 = R([vbslq_u32(t97[0], t22[0], t95[0])]);
		}
		x55 = t95;
		let t116: R<1> = R([vandq_u32(x53_24[0], x53_25[0])]);
		let t117: R<1> = R([vceqq_u32(x55[0], t22[0])]);
		x56 = R([vandq_u32(t116[0], t117[0])]);
		let mut t118 = Z1;
		let t119: R<1> = R([vandq_u32(t33[0], x56[0])]);
		let t120: R<1> = R([vbicq_u32(t33[0], x56[0])]);
		{
			t118 = R([vbslq_u32(t119[0], x52[0], t118[0])]);
		}
		{
			t118 = R([vbslq_u32(t120[0], t22[0], t118[0])]);
		}
		if ((x30.wrapping_mul(2u32)) as u64) + 15 * ((2u32) as u64) <= u32::MAX as u64 {
			let t121 = (arg29_x28 as *mut u32).add(x30.wrapping_mul(2u32) as usize);
			let t122 = 2u32 as usize;
			stj_u32(t33, t118, |j| t121.add(j * t122) as *mut u8);
		} else {
			let t123: R<1> = R([vmlaq_u32(vdupq_n_u32(x30.wrapping_mul(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t124 = words1(t123);
			stj_u32(t33, t118, |j| (arg29_x28 as *mut u32).add(t124[j] as usize) as *mut u8);
		}
		let t125: R<1> = R([x54[0]]);
		if ((x30.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 15 * ((2u32) as u64) <= u32::MAX as u64 {
			let t126 = (arg29_x28 as *mut u32).add(x30.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t127 = 2u32 as usize;
			stj_u32(t33, t125, |j| t126.add(j * t127) as *mut u8);
		} else {
			let t128: R<1> = R([vmlaq_u32(vdupq_n_u32(x30.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t129 = words1(t128);
			stj_u32(t33, t125, |j| (arg29_x28 as *mut u32).add(t129[j] as usize) as *mut u8);
		}
		i20df2760bcb5ce2d(l, lid0, t33);
		x57 = t22;
		x58 = 0u32;
		let mut t130 = t33;
		loop {
			let t131 = splat(x58);
			let t132: R<1> = R([vcgtq_u32(t36[0], t131[0])]);
			let t133: R<1> = R([vandq_u32(x56[0], t132[0])]);
			let t134: R<1> = R([vceqq_u32(x57[0], t22[0])]);
			let t135: R<1> = R([vandq_u32(t133[0], t134[0])]);
			t130 = R([vandq_u32(t130[0], t135[0])]);
			if !any(&t130) { break; }
			let mut t136 = splat(if (arg29_x28.wrapping_add((2u32.wrapping_mul(x58) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg29_x28.wrapping_add(((((2u32).wrapping_mul(x58)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t137: R<1> = R([x54[0]]);
				let t138 = splat((arg29_x28.wrapping_add((2u32.wrapping_mul(x58).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t136 = R([vceqq_u32(t138[0], t137[0])]);
			}
			let t139: R<1> = R([vandq_u32(t130[0], t136[0])]);
			let mut t140: R<1> = t136;
			if any(&t139) {
				let t141: u32 = (arg29_x28.wrapping_add((2u32.wrapping_mul(x58) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t142 = splat(t141);
				let t143 = id883225458c6a69b(l, lid0, t139, t16.as_ptr(), x39, x42, t142);
				let mut t144 = [[0u8; 32]; 16];
				let t145 = core::mem::transmute::<R<1>, [u32; 16]>(x53_0);
				let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x53_4);
				let t147 = core::mem::transmute::<R<1>, [u32; 16]>(x53_8);
				let t148 = core::mem::transmute::<R<1>, [u32; 16]>(x53_12);
				let t149 = core::mem::transmute::<R<1>, [u32; 16]>(x53_16);
				let t150 = core::mem::transmute::<R<1>, [u32; 16]>(x53_20);
				let t151 = core::mem::transmute::<R<1>, [u32; 16]>(x53_24);
				let t152 = core::mem::transmute::<R<1>, [u32; 16]>(x53_25);
				let t153 = core::mem::transmute::<R<1>, [u32; 16]>(x53_26);
				let t154 = core::mem::transmute::<R<1>, [u32; 16]>(x53_28);
				for j in 0..16 { (t144[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t145[j]); (t144[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t146[j]); (t144[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t147[j]); (t144[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t148[j]); (t144[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t149[j]); (t144[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t150[j]); (t144[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t151[j] != 0); (t144[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t152[j] != 0); (t144[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t153[j] as u16); (t144[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t154[j]); }
				let t155: R<1>;
				let t156 = bits(&t139);
				if t156.count_ones() <= 2 {
					let mut t157 = [0u32; 16];
					let mut t158 = t156;
					while t158 != 0 {
						let j = t158.trailing_zeros() as usize;
						t158 &= t158 - 1;
						let t159: *const u8 = ((t143.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t160: *const u8 = ((t144.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t161 = id83049e4b6fbd206(l, lid0, splat(u32::MAX), t159, t160);
						t157[j] = if t161 { u32::MAX } else { 0 };
					}
					t155 = core::mem::transmute::<[u32; 16], R<1>>(t157);
				} else {
					t155 = i36820b1b0a56eeda(l, lid0, t139, t143.as_ptr() as *const u8, 0u32, t144.as_ptr() as *const u8, 0u32);
				}
				t140 = R([vbslq_u32(t139[0], t155[0], t140[0])]);
			}
			let t162: R<1> = R([vandq_u32(t130[0], t140[0])]);
			{
				let t163 = splat(x58);
				x57 = R([vbslq_u32(t162[0], t163[0], x57[0])]);
			}
			let t164: R<1> = R([vandq_u32(t130[0], live[0])]);
			let t165 = x58;
			x58 = x58.wrapping_add(1u32);
		}
		let t166: R<1> = R([vceqq_u32(x57[0], t22[0])]);
		x59 = R([vandq_u32(x56[0], t166[0])]);
		let mut t167 = Z1;
		let t168: R<1> = R([vandq_u32(t33[0], x59[0])]);
		let t169: R<1> = R([vbicq_u32(t33[0], x59[0])]);
		if any(&t168) {
			let mut t170 = [[0u8; 32]; 16];
			let t171 = core::mem::transmute::<R<1>, [u32; 16]>(x53_0);
			let t172 = core::mem::transmute::<R<1>, [u32; 16]>(x53_4);
			let t173 = core::mem::transmute::<R<1>, [u32; 16]>(x53_8);
			let t174 = core::mem::transmute::<R<1>, [u32; 16]>(x53_12);
			let t175 = core::mem::transmute::<R<1>, [u32; 16]>(x53_16);
			let t176 = core::mem::transmute::<R<1>, [u32; 16]>(x53_20);
			let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x53_24);
			let t178 = core::mem::transmute::<R<1>, [u32; 16]>(x53_25);
			let t179 = core::mem::transmute::<R<1>, [u32; 16]>(x53_26);
			let t180 = core::mem::transmute::<R<1>, [u32; 16]>(x53_28);
			for j in 0..16 { (t170[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t171[j]); (t170[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t172[j]); (t170[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t173[j]); (t170[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t174[j]); (t170[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t175[j]); (t170[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t176[j]); (t170[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t177[j] != 0); (t170[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t178[j] != 0); (t170[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t179[j] as u16); (t170[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t180[j]); }
			let t181: R<1>;
			let t182 = bits(&t168);
			if t182.count_ones() <= 2 {
				let mut t183 = [0u32; 16];
				let mut t184 = t182;
				while t184 != 0 {
					let j = t184.trailing_zeros() as usize;
					t184 &= t184 - 1;
					let t185: *const u8 = ((t170.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t186 = ib7943f2597629922(l, lid0, t185);
					t183[j] = vgetq_lane_u32::<0>(t186[0]);
				}
				t181 = core::mem::transmute::<[u32; 16], R<1>>(t183);
			} else {
				t181 = id4650edfb250ca89(l, lid0, t168, t170.as_ptr() as *const u8, 0u32);
			}
			t167 = R([vbslq_u32(t168[0], t181[0], t167[0])]);
		}
		{
			let t187 = Z1;
			t167 = R([vbslq_u32(t169[0], t187[0], t167[0])]);
		}
		x60 = t167;
		let mut t188 = Z1;
		let t189: R<1> = R([vandq_u32(t33[0], x59[0])]);
		let t190: R<1> = R([vbicq_u32(t33[0], x59[0])]);
		{
			let t191 = splat(1u32);
			t188 = R([vbslq_u32(t189[0], t191[0], t188[0])]);
		}
		{
			let t192 = Z1;
			t188 = R([vbslq_u32(t190[0], t192[0], t188[0])]);
		}
		let t193 = i5f9cdb7de8d76d07(l, lid0, t33, t188, x30, x31, arg29);
		let t194 = iota(0u32);
		let t195 = ix_on(t33, t194);
		x61_0 = ld_u32((t193.as_ptr() as *const u8) as *const u8, t195, 8);
		let t196 = i5f9cdb7de8d76d07(l, lid0, t33, x60, x30, x31, arg29);
		let t197 = ix_on(t33, t194);
		x62_0 = ld_u32((t196.as_ptr() as *const u8) as *const u8, t197, 8);
		let t198: R<1>;
		let t199 = bits(&t33);
		if t199.count_ones() <= 2 {
			let mut t200 = [0u32; 16];
			let mut t201 = t199;
			while t201 != 0 {
				let j = t201.trailing_zeros() as usize;
				t201 &= t201 - 1;
				let t202 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 32u32);
				t200[j] = t202;
			}
			t198 = core::mem::transmute::<[u32; 16], R<1>>(t200);
		} else {
			let t203 = ib4824771414547f4(l, lid0, t33, t18.as_ptr(), 32u32);
			t198 = splat(t203);
		}
		x63 = t198;
		let t204: R<1>;
		let t205 = bits(&t33);
		if t205.count_ones() <= 2 {
			let mut t206 = [0u32; 16];
			let mut t207 = t205;
			while t207 != 0 {
				let j = t207.trailing_zeros() as usize;
				t207 &= t207 - 1;
				let t208 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 40u32);
				t206[j] = t208;
			}
			t204 = core::mem::transmute::<[u32; 16], R<1>>(t206);
		} else {
			let t209 = ib4824771414547f4(l, lid0, t33, t18.as_ptr(), 40u32);
			t204 = splat(t209);
		}
		x64 = t204;
		let t210: R<1>;
		let t211 = bits(&t33);
		if t211.count_ones() <= 2 {
			let mut t212 = [0u32; 16];
			let mut t213 = t211;
			while t213 != 0 {
				let j = t213.trailing_zeros() as usize;
				t213 &= t213 - 1;
				let t214 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 56u32);
				t212[j] = t214;
			}
			t210 = core::mem::transmute::<[u32; 16], R<1>>(t212);
		} else {
			let t215 = ib4824771414547f4(l, lid0, t33, t18.as_ptr(), 56u32);
			t210 = splat(t215);
		}
		x65 = t210;
		let t216: R<1> = R([vaddq_u32(x63[0], x61_0[0])]);
		let t217 = splat(x45);
		let t218: R<1> = R([vcltq_u32(t216[0], t217[0])]);
		let t219: R<1> = R([vandq_u32(x59[0], t218[0])]);
		let t220: R<1> = R([vaddq_u32(x64[0], x62_0[0])]);
		let t221: R<1> = R([vaddq_u32(t220[0], x60[0])]);
		let t222 = splat(x46);
		let t223: R<1> = R([vcleq_u32(t221[0], t222[0])]);
		let t224: R<1> = R([vandq_u32(t219[0], t223[0])]);
		let t225: R<1> = R([vaddq_u32(x65[0], x61_0[0])]);
		let t226 = splat(x47);
		let t227: R<1> = R([vcltq_u32(t225[0], t226[0])]);
		x66 = R([vandq_u32(t224[0], t227[0])]);
		x67 = t22;
		let t228: R<1> = R([vandq_u32(t33[0], x66[0])]);
		if any(&t228) {
			let t229: R<1>;
			let t230 = bits(&t228);
			if t230.count_ones() <= 2 {
				let mut t231 = [0u32; 16];
				let mut t232 = t230;
				while t232 != 0 {
					let j = t232.trailing_zeros() as usize;
					t232 &= t232 - 1;
					let t233 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t18.as_ptr(), 88u32, 1u32);
					t231[j] = t233;
				}
				t229 = core::mem::transmute::<[u32; 16], R<1>>(t231);
			} else {
				let t234 = if4f8b1f886891105(l, lid0, t228, t18.as_ptr(), 88u32, 1u32);
				t229 = splat(t234);
			}
			let t235: R<1> = R([vaddq_u32(t229[0], x64[0])]);
			x68 = R([vaddq_u32(t235[0], x62_0[0])]);
			x69 = x53_8;
			let mut t236 = t228;
			loop {
				let mut t237 = [[0u8; 32]; 16];
				let t238 = core::mem::transmute::<R<1>, [u32; 16]>(x53_0);
				let t239 = core::mem::transmute::<R<1>, [u32; 16]>(x53_4);
				let t240 = core::mem::transmute::<R<1>, [u32; 16]>(x53_8);
				let t241 = core::mem::transmute::<R<1>, [u32; 16]>(x53_12);
				let t242 = core::mem::transmute::<R<1>, [u32; 16]>(x53_16);
				let t243 = core::mem::transmute::<R<1>, [u32; 16]>(x53_20);
				let t244 = core::mem::transmute::<R<1>, [u32; 16]>(x53_24);
				let t245 = core::mem::transmute::<R<1>, [u32; 16]>(x53_25);
				let t246 = core::mem::transmute::<R<1>, [u32; 16]>(x53_26);
				let t247 = core::mem::transmute::<R<1>, [u32; 16]>(x53_28);
				for j in 0..16 { (t237[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t238[j]); (t237[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t239[j]); (t237[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t240[j]); (t237[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t241[j]); (t237[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t242[j]); (t237[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t243[j]); (t237[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t244[j] != 0); (t237[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t245[j] != 0); (t237[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t246[j] as u16); (t237[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t247[j]); }
				let t248 = t237.as_ptr() as *const u8;
				let t249 = ic32972c4114a8f9b(l, lid0, t236, t248, 0u32, &mut x69, &mut x70);
				x71 = R([vbslq_u32(t236[0], t249[0], x71[0])]);
				let t250 = Z1;
				let t251: R<1> = R([vcneq_u32(t249[0], t250[0])]);
				let t252: R<1> = R([vcneq_u32(x71[0], t22[0])]);
				let t253: R<1> = R([vandq_u32(t251[0], t252[0])]);
				t236 = R([vandq_u32(t236[0], t253[0])]);
				if !any(&t236) { break; }
				x72 = 0u32;
				let mut t254 = t236;
				loop {
					let t255 = splat(x72);
					let t256: R<1> = R([vcltq_u32(t255[0], x71[0])]);
					t254 = R([vandq_u32(t254[0], t256[0])]);
					if !any(&t254) { break; }
					let t257: R<1> = R([vshlq_u32(x70[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x72) & 31) as i32)))]);
					let t258: R<1> = R([vandq_u32(t257[0], vdupq_n_u32(255))]);
					let t259 = x68;
					x68 = R([vsubq_u32(x68[0], t254[0])]);
					let t260 = words1(t259);
					stj_u8(t254, t258, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t260[j] as usize * 1));
					let t261: R<1> = R([vandq_u32(t254[0], live[0])]);
					let t262 = x72;
					x72 = x72.wrapping_add(1u32);
				}
			}
			let t263: R<1> = R([vaddq_u32(x64[0], x62_0[0])]);
			let t264: R<1> = R([vaddq_u32(t263[0], x60[0])]);
			let t265: R<1>;
			let t266 = bits(&t228);
			if t266.count_ones() <= 2 {
				let mut t267 = [0u32; 16];
				let mut t268 = t266;
				while t268 != 0 {
					let j = t268.trailing_zeros() as usize;
					t268 &= t268 - 1;
					let t269 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t18.as_ptr(), 64u32, 8u32);
					t267[j] = t269;
				}
				t265 = core::mem::transmute::<[u32; 16], R<1>>(t267);
			} else {
				let t270 = if4f8b1f886891105(l, lid0, t228, t18.as_ptr(), 64u32, 8u32);
				t265 = splat(t270);
			}
			let t271: R<1> = R([vaddq_u32(x63[0], x61_0[0])]);
			let t272 = splat(8u32);
			let t273: R<1> = R([vmulq_u32(t272[0], t271[0])]);
			let t274: R<1> = R([vaddq_u32(t265[0], t273[0])]);
			let t275 = cat_w(lo(t264), Z1);
			let t276 = words1(t274);
			stj_u64(t228, t275, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t276[j] as usize * 1));
			let t277: R<1>;
			let t278 = bits(&t228);
			if t278.count_ones() <= 2 {
				let mut t279 = [0u32; 16];
				let mut t280 = t278;
				while t280 != 0 {
					let j = t280.trailing_zeros() as usize;
					t280 &= t280 - 1;
					let t281 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t18.as_ptr(), 72u32, 8u32);
					t279[j] = t281;
				}
				t277 = core::mem::transmute::<[u32; 16], R<1>>(t279);
			} else {
				let t282 = if4f8b1f886891105(l, lid0, t228, t18.as_ptr(), 72u32, 8u32);
				t277 = splat(t282);
			}
			let t283: R<1> = R([vaddq_u32(x63[0], x61_0[0])]);
			let t284: R<1> = R([vmulq_u32(t272[0], t283[0])]);
			let t285: R<1> = R([vaddq_u32(t277[0], t284[0])]);
			let t286 = words1(t285);
			stj_u64(t228, x54, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t286[j] as usize * 1));
			let t287 = splat(x44);
			let t288: R<1> = R([vaddq_u32(t287[0], x63[0])]);
			let t289: R<1> = R([vaddq_u32(t288[0], x61_0[0])]);
			x67 = R([vbslq_u32(t228[0], t289[0], x67[0])]);
		}
		let t290 = (x48 as *mut u32).add(x30 as usize);
		if all(&t33) {
			vst1q_u32(t290.add(0), x67[0]);
		} else {
			stj_u32(t33, x67, |j| t290.add(j) as *mut u8);
		}
		let mut t291 = Z1;
		let t292: R<1> = R([vandq_u32(t33[0], x66[0])]);
		let t293: R<1> = R([vbicq_u32(t33[0], x66[0])]);
		{
			let t294 = splat(1u32);
			t291 = R([vbslq_u32(t292[0], t294[0], t291[0])]);
		}
		{
			let t295 = Z1;
			t291 = R([vbslq_u32(t293[0], t295[0], t291[0])]);
		}
		x73 = ic3ce0412218a82a2(l, lid0, t33, t291, x30, x31, arg29);
		let mut t296 = Z1;
		let t297: R<1> = R([vandq_u32(t33[0], x66[0])]);
		let t298: R<1> = R([vbicq_u32(t33[0], x66[0])]);
		{
			t296 = R([vbslq_u32(t297[0], x60[0], t296[0])]);
		}
		{
			let t299 = Z1;
			t296 = R([vbslq_u32(t298[0], t299[0], t296[0])]);
		}
		x74 = ic3ce0412218a82a2(l, lid0, t33, t296, x30, x31, arg29);
		i1524a186ede64168(l, lid0, t33);
		let t300 = Z1;
		let t301: R<1> = R([vceqq_u32(t36[0], t300[0])]);
		let t302: R<1> = R([vandq_u32(t33[0], t301[0])]);
		{
			let t303 = bits(&t302);
			let t304 = core::mem::transmute::<R<1>, [u32; 16]>(x63);
			let t305 = core::mem::transmute::<R<1>, [u32; 16]>(x65);
			let t306 = core::mem::transmute::<R<1>, [u32; 16]>(x64);
			let mut t307 = t303;
			while t307 != 0 {
				let j = t307.trailing_zeros() as usize;
				t307 &= t307 - 1;
				i3246a152ca54efa6(l, lid0, t18.as_ptr(), x44, t304[j], x73, t305[j], t306[j], x74);
			}
		}
		i1524a186ede64168(l, lid0, t33);
		let t308: R<1> = R([vcneq_u32(x53_28[0], t22[0])]);
		let t309: R<1> = R([vandq_u32(x53_24[0], t308[0])]);
		let t310: R<1> = R([vandq_u32(t33[0], t309[0])]);
		if any(&t310) {
			x75 = x55;
			let t311: R<1> = R([vmvnq_u32(x53_25[0])]);
			let t312: R<1> = R([vceqq_u32(x55[0], t22[0])]);
			let t313: R<1> = R([vandq_u32(t311[0], t312[0])]);
			let t314: R<1> = R([vandq_u32(t310[0], t313[0])]);
			if any(&t314) {
				let mut t315 = [[0u8; 32]; 16];
				let t316 = core::mem::transmute::<R<1>, [u32; 16]>(x53_0);
				let t317 = core::mem::transmute::<R<1>, [u32; 16]>(x53_4);
				let t318 = core::mem::transmute::<R<1>, [u32; 16]>(x53_8);
				let t319 = core::mem::transmute::<R<1>, [u32; 16]>(x53_12);
				let t320 = core::mem::transmute::<R<1>, [u32; 16]>(x53_16);
				let t321 = core::mem::transmute::<R<1>, [u32; 16]>(x53_20);
				let t322 = core::mem::transmute::<R<1>, [u32; 16]>(x53_24);
				let t323 = core::mem::transmute::<R<1>, [u32; 16]>(x53_25);
				let t324 = core::mem::transmute::<R<1>, [u32; 16]>(x53_26);
				let t325 = core::mem::transmute::<R<1>, [u32; 16]>(x53_28);
				for j in 0..16 { (t315[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t316[j]); (t315[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t317[j]); (t315[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t318[j]); (t315[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t319[j]); (t315[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t320[j]); (t315[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t321[j]); (t315[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t322[j] != 0); (t315[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t323[j] != 0); (t315[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t324[j] as u16); (t315[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t325[j]); }
				let t326: R<1>;
				let t327 = bits(&t314);
				if t327.count_ones() <= 2 {
					let t328 = core::mem::transmute::<R<2>, [u32; 32]>(x54);
					let mut t329 = [0u32; 16];
					let mut t330 = t327;
					while t330 != 0 {
						let j = t330.trailing_zeros() as usize;
						t330 &= t330 - 1;
						let t331: *const u8 = ((t315.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t332 = ia9179030867096ce(l, lid0, splat(u32::MAX), t18.as_ptr(), t331, (t328[16 + j] as u64) << 32 | t328[j] as u64);
						t329[j] = vgetq_lane_u32::<0>(t332[0]);
					}
					t326 = core::mem::transmute::<[u32; 16], R<1>>(t329);
				} else {
					t326 = iddc71ba9aee9eec9(l, lid0, t314, t18.as_ptr(), t315.as_ptr() as *const u8, 0u32, x54);
				}
				x76 = t326;
				let t333: R<1> = R([vcneq_u32(x76[0], t22[0])]);
				let t334 = splat(x44);
				let t335: R<1> = R([vaddq_u32(t334[0], x63[0])]);
				let t336: R<1> = R([vaddq_u32(t335[0], x61_0[0])]);
				let t337: R<1> = R([vcltq_u32(x76[0], t336[0])]);
				let t338: R<1> = R([vandq_u32(t333[0], t337[0])]);
				let mut t339 = Z1;
				let t340: R<1> = R([vandq_u32(t314[0], t338[0])]);
				let t341: R<1> = R([vbicq_u32(t314[0], t338[0])]);
				{
					t339 = R([vbslq_u32(t340[0], x76[0], t339[0])]);
				}
				{
					t339 = R([vbslq_u32(t341[0], t300[0], t339[0])]);
				}
				x75 = R([vbslq_u32(t314[0], t339[0], x75[0])]);
			}
			let t342: R<1> = R([vbicq_u32(t310[0], t313[0])]);
			if any(&t342) {
				let t343: R<1> = R([vandq_u32(t342[0], x59[0])]);
				{
					x75 = R([vbslq_u32(t343[0], x67[0], x75[0])]);
				}
				let t344: R<1> = R([vbicq_u32(t342[0], x59[0])]);
				if any(&t344) {
					let t345: R<1> = R([vandq_u32(t344[0], x56[0])]);
					if any(&t345) {
						let t346 = ix_on(t345, x57);
						let t347 = x48 as *const u32;
						let mut t348 = Z1;
						let t349 = words1(t346);
						t348 = ldj_u32(|j| t347.add(t349[j] as usize) as *const u8);
						x75 = R([vbslq_u32(t345[0], t348[0], x75[0])]);
					}
				}
			}
			let t350 = words1(x53_28);
			stj_u32(t310, x75, |j| (x39 as *mut u8).add(t350[j] as usize * 1));
		}
		i20df2760bcb5ce2d(l, lid0, t33);
		let t351: R<1> = R([vandq_u32(t33[0], live[0])]);
	}
}

/// `rr_sym_value`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a1a6e08d864c1ea(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 200);
	let t3: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t4: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = splat64(x0b as usize as u64) + t5;
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = iadd55a9bdecd8be8(l, lid0, live, t7, x1);
	let t9 = t8 + splat64(4u64);
	let t10 = t2 + t9;
	res = lda_u32(t10, live);
	return res;
}

/// `cache_slots_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a300a9cb5326aca(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32).wrapping_add(32u32);
	return res;
}

/// `delta_wide_grid`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a5329ccc31de9e1(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	x2 = ib7148355ebd9a2e6(l, lid0, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < (x1.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add((arg5.wrapping_add((x4.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(107u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add((x1.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `ukl_tg_min`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a5b022cd7a27031(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, arg29: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z1;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i6cee8e04eda75782(l, lid0, live, x0);
		return res;
	}
	x7 = i6cee8e04eda75782(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		if any(&t3) { (arg29.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i20df2760bcb5ce2d(l, lid0, live);
	x8 = splat(4294967295u32);
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					let t8: u32;
					if (((arg29.wrapping_add((((x9_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) < (x8_j)) {
						t8 = (arg29.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					} else {
						t8 = x8_j;
					}
					x8_j = t8;
					x9_j = x9_j.wrapping_add(16u32);
				}
				let mut t9 = words1(x8);
				t9[j] = x8_j as u32;
				x8 = regs1(t9);
			}
			break;
		}
		let t10 = iota(x9);
		let t11 = splat(x6);
		let t12: R<1> = R([vcltq_u32(t10[0], t11[0])]);
		t4 = R([vandq_u32(t4[0], t12[0])]);
		if !any(&t4) { break; }
		let mut t13: R<1>;
		if all(&t4) {
			let t14 = (arg29 as *const u32).add(x9 as usize);
			t13 = R([vld1q_u32(t14.add(0))]);
		} else {
			let t15 = ix_on(t4, t10);
			let t16 = arg29 as *const u32;
			let mut t17 = Z1;
			let t18 = words1(t15);
			t17 = ldj_u32(|j| t16.add(t18[j] as usize) as *const u8);
			t13 = t17;
		}
		let t19: R<1> = R([vcltq_u32(t13[0], x8[0])]);
		let mut t20 = Z1;
		let t21: R<1> = R([vandq_u32(t4[0], t19[0])]);
		let t22: R<1> = R([vbicq_u32(t4[0], t19[0])]);
		if any(&t21) {
			let mut t23: R<1>;
			if all(&t21) {
				let t24 = (arg29 as *const u32).add(x9 as usize);
				t23 = R([vld1q_u32(t24.add(0))]);
			} else {
				let t25 = ix_on(t21, t10);
				let t26 = arg29 as *const u32;
				let mut t27 = Z1;
				let t28 = words1(t25);
				t27 = ldj_u32(|j| t26.add(t28[j] as usize) as *const u8);
				t23 = t27;
			}
			t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
		}
		{
			t20 = R([vbslq_u32(t22[0], x8[0], t20[0])]);
		}
		x8 = R([vbslq_u32(t4[0], t20[0], x8[0])]);
		let t29: R<1> = R([vandq_u32(t4[0], live[0])]);
		x9 = x9.wrapping_add(16u32);
	}
	x10 = i6cee8e04eda75782(l, lid0, live, x8);
	i20df2760bcb5ce2d(l, lid0, live);
	res = x10;
	return res;
}

/// `ix_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6aab2ab80d93d53f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t1, 200);
	let t3 = splat(112u32);
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5 = splat64(x0 as usize as u64);
	let t6 = i9b1c3f4b861184ea(l, lid0, live, t5, t4, 8u32);
	let t7 = splat(120u32);
	let t8: R<1> = R([vmulq_u32(x2[0], t7[0])]);
	res = R([vaddq_u32(t6[0], t8[0])]);
	return res;
}

/// `phase_digests`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ba6f9ac24ce0830(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32, x4: u32, x5: u32, arg29_x6: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x11] = [Z1; 2];
	let [mut x8, mut x12, mut x13_0, mut x13_8] = [Z2; 4];
	let mut live = splat(u32::MAX);
	x7 = iafa774092d0910a3(l, lid0, splat(u32::MAX), x1b, x1i);
	let t0 = splat64(0u64);
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t1 = iota(x10);
		let t2: R<1> = R([vcltq_u32(t1[0], x7[0])]);
		let t3 = iota(x4.wrapping_add(x9));
		let t4 = splat(64u32);
		let t5: R<1> = R([vcltq_u32(t3[0], t4[0])]);
		x11 = R([vandq_u32(t5[0], t2[0])]);
		x12 = t0;
		if any(&x11) {
			let t6 = iota(x1i);
			let t7 = ix_on(x11, t6);
			let t8 = ld_u64(x1b as *const u8, t7, 64);
			let t9 = ix_on(x11, t6);
			let t10 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t9, 64);
			let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t12: R<1> = R([vaddq_u32(t10[0], t11[0])]);
			let t13: R<1> = R([t12[0]]);
			let t14 = t8 + cat_w(t13, Z1);
			let t15 = lda_u32(t14, x11);
			let t16 = ic4764632881a4e50(l, lid0, x11, x0b, x0i, t15);
			x12 = R(core::array::from_fn(|r| vbslq_u32(x11[0], t16[r], x12[r])));
			let t17 = ix_on(x11, t6);
			let t18 = ld_u64(x1b as *const u8, t17, 64);
			let t19 = ix_on(x11, t6);
			let t20 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t19, 64);
			let t21: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t22: R<1> = R([vaddq_u32(t20[0], t21[0])]);
			let t23: R<1> = R([t22[0]]);
			let t24 = t18 + cat_w(t23, Z1);
			let t25 = lda_u32(t24, x11);
			let t26 = splat(1u32);
			let t27: R<1> = R([vceqq_u32(t25[0], t26[0])]);
			let mut t28 = Z2;
			let t29: R<1> = R([vandq_u32(x11[0], t27[0])]);
			let t30: R<1> = R([vbicq_u32(x11[0], t27[0])]);
			{
				t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], x12[r], t28[r])));
			}
			{
				let t31 = splat64(0u64) - x12;
				t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t31[r], t28[r])));
			}
			x12 = R(core::array::from_fn(|r| vbslq_u32(x11[0], t28[r], x12[r])));
		}
		let t32 = i87f43df5c334a3fc(l, lid0, x12, x4, x5, arg29_x6);
		let t33 = iota(0u32);
		x13_0 = ld_u64((t32.as_ptr() as *const u8) as *const u8, t33, 16);
		x13_8 = ld_u64((t32.as_ptr() as *const u8).wrapping_add(8) as *const u8, t33, 16);
		if any(&x11) {
			let t34 = x8 + x13_0;
			let t35 = iota(x2i);
			let t36 = ix_on(x11, t35);
			let t37 = ld_u64(x2b as *const u8, t36, 40);
			let t38 = ix_on(x11, t35);
			let t39 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t38, 40);
			let t40: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t41: R<1> = R([vaddq_u32(t39[0], t40[0])]);
			let t42: R<1> = R([t41[0]]);
			let t43 = t37 + cat_w(t42, Z1);
			sta_u64(t43, x11, t34);
		}
		x8 = x8 + x13_8;
		x9 = x9.wrapping_add(x5);
	}
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t44 = iota(x4);
		let t45 = Z1;
		let t46: R<1> = R([vceqq_u32(t44[0], t45[0])]);
		let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
		if any(&t47) {
			let t48 = iota(x2i);
			let t49 = ix_on(t47, t48);
			let t50 = ld_u64(x2b as *const u8, t49, 40);
			let t51 = ix_on(t47, t48);
			let t52 = ld_u32(x2b.wrapping_add(12u64 as usize) as *const u8, t51, 40);
			let t53 = splat(8u32.wrapping_mul(x3));
			let t54: R<1> = R([vaddq_u32(t52[0], t53[0])]);
			let t55: R<1> = R([t54[0]]);
			let t56 = t50 + cat_w(t55, Z1);
			sta_u64(t56, t47, x8);
		}
	}
}

/// `k0_args`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bc2c2b82de3e044(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	x7 = i0deb4e3066690168(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x7[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let mut t3 = Z1;
		let t4 = i514d45a0c33388db(l, lid0, t0, &mut (*x0), x7);
		let t5: R<1> = R([vmvnq_u32(t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		if any(&t6) {
			t3 = R([vorrq_u32(t3[0], t6[0])]);
		}
		let t7: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t3[0])]);
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = x6;
			x6 = R([vsubq_u32(x6[0], t7[0])]);
			let t10 = sx64(t9);
			let t11 = bits(&t7);
			if t11.count_ones() <= 2 {
				let t12 = core::mem::transmute::<R<2>, [u32; 32]>((*x0)[21]);
				let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
				let t15 = core::mem::transmute::<R<2>, [u32; 32]>(t10);
				let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t17 = t11;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 2u32, ((t12[16 + j] as u64) << 32 | t12[j] as u64) as i64, ((t13[j] as usize).wrapping_mul(1) as u64) as i64, ((t14[16 + j] as u64) << 32 | t14[j] as u64) as i64, (-1i32) as i64, ((t15[16 + j] as u64) << 32 | t15[j] as u64) as i64, ((t16[j] as usize).wrapping_mul(1) as u64) as i64);
				}
			} else {
				let t18 = cat_w(lo(x2), Z1);
				let t19 = cat_w(lo(x7), Z1);
				i0f063624a8c4b0a8(l, lid0, t7, x1b, x1i, 2u32, (*x0)[21], t18, t8, (-1i32) as i64, t10, t19);
			}
			let mut t20 = t7;
			loop {
				x8 = if28520eaceed0586(l, lid0, t20, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t21: R<1> = R([vcneq_u32(x8[0], t1[0])]);
				let t22: R<1> = R([vandq_u32(t20[0], t21[0])]);
				{
					res = R([vbslq_u32(t22[0], x8[0], res[0])]);
					live = R([vbicq_u32(live[0], t22[0])]);
				}
				t20 = R([vandq_u32(t20[0], live[0])]);
				if any(&t20) {
					let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t20 = R([vandq_u32(t20[0], t23[0])]);
				}
				if !any(&t20) { break; }
			}
		}
		let t24: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t25 = ice1c239f2ca994c9(l, lid0, t24, &mut (*x0), x4, x7);
		x7 = R([vbslq_u32(t24[0], t25[0], x7[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t26 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t26[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_rows_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bdd66583a7949f5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8, mut x9] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x4 = t0;
	x5 = t0;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2: R<1> = R([vaddq_u32(x4[0], t1[0])]);
	let t3 = ix_on(live, t2);
	x7 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x6);
	x8 = i4d811ae6bb673851(l, lid0, live, t4, x4, t5);
	x9 = icfaa2b786918e018(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `part_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c86c6ff5c793c7f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> [[u8; 24]; 16] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [Z1; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t7: R<1> = R([vaddq_u32(t4[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = t2 + cat_w(t8, Z1);
	x2_0 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 64);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t12, 64);
	let t14 = splat(1u32);
	let t15: R<1> = R([vaddq_u32(x1[0], t14[0])]);
	let t16: R<1> = R([vmulq_u32(t5[0], t15[0])]);
	let t17: R<1> = R([vaddq_u32(t13[0], t16[0])]);
	let t18: R<1> = R([t17[0]]);
	let t19 = t11 + cat_w(t18, Z1);
	x2_4 = lda_u32(t19, live);
	let t20 = ix_on(live, t0);
	let t21 = ld_u64(x0b as *const u8, t20, 64);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t22, 64);
	let t24: R<1> = R([vmulq_u32(t5[0], x2_0[0])]);
	let t25: R<1> = R([vaddq_u32(t23[0], t24[0])]);
	let t26: R<1> = R([t25[0]]);
	let t27 = t21 + cat_w(t26, Z1);
	x2_8 = lda_u32(t27, live);
	let t28 = ix_on(live, t0);
	let t29 = ld_u64(x0b as *const u8, t28, 64);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t30, 64);
	let t32: R<1> = R([vmulq_u32(t5[0], x2_4[0])]);
	let t33: R<1> = R([vaddq_u32(t31[0], t32[0])]);
	let t34: R<1> = R([t33[0]]);
	let t35 = t29 + cat_w(t34, Z1);
	let t36 = lda_u32(t35, live);
	x2_12 = R([vsubq_u32(t36[0], x2_8[0])]);
	let t37: R<1> = R([vsubq_u32(x2_4[0], x2_0[0])]);
	x2_16 = R([vsubq_u32(t37[0], x2_12[0])]);
	x2_20 = R([vsubq_u32(x2_0[0], x2_8[0])]);
	let mut t38 = [[0u8; 24]; 16];
	let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x2_0);
	let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x2_4);
	let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
	let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
	let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x2_16);
	let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x2_20);
	for j in 0..16 { (t38[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t39[j]); (t38[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t40[j]); (t38[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t41[j]); (t38[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t44[j]); }
	for j in 0..16 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ca7dd0fc115e9dd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x13: u32 = 0;
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	x4 = x3.wrapping_shr(3u32 as u32);
	x5 = i1277e6020fa0b25d(l, lid0, live, x0, x1, x2, x4);
	x6 = x4.wrapping_mul(8u32);
	x7 = x3.wrapping_sub(x6);
	if ((x7) == (0u32)) {
		res = splat(x5 as u32);
		return res;
	}
	let t0 = ic98fe408eba121a3(l, lid0, live, x0, x1, x2, 1u32);
	if ((t0) == (1u32)) {
		let t1 = i542dd618bd791b93(l, lid0, live, x0, x1, x2, 2u32, x6.wrapping_shr(10u32 as u32));
		x8 = i9c6c934080944aa7(l, lid0, live, x0, x1, x2, t1, x6 & 1023u32, 8u32);
		x9 = (!0u64).wrapping_shr((7u32.wrapping_sub(x7).wrapping_mul(8u32) as u64) as u32) & (!255u64);
		x8 = x8 & x9;
		x10 = !x8;
		x11 = (!((x10 & 9187201950435737471u64).wrapping_add(9187201950435737471u64) | x10)) & 9259542123273814144u64;
		if ((((x11) & (x9))) == (0u64)) {
			x8 = (x8 & 71777214294589695u64).wrapping_add(x8.wrapping_shr(8u64 as u32) & 71777214294589695u64);
			x8 = (x8 & 281470681808895u64).wrapping_add(x8.wrapping_shr(16u64 as u32) & 281470681808895u64);
			x8 = (x8 & 4294967295u64).wrapping_add(x8.wrapping_shr(32u64 as u32));
			res = splat(x5.wrapping_add(x8) as u32);
			return res;
		}
	}
	x12 = splat64(x5);
	x13 = x6.wrapping_add(1u32);
	loop {
		if !(x13 <= x3) { break; }
		let t2 = ib3b23ebee5c47f12(l, lid0, live, x0, x1, x2, 1u32, x13);
		x12 = x12 + t2;
		let t3 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	res = R([x12[0]]);
	return res;
}

