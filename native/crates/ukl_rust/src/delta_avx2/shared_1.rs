//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `fx_capped`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i007c3db79376a3eb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(52usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 == 4u32;
	if t0 {
		t0 = a1 == 1u32;
	}
	res = t0;
	return res;
}

/// `sk_decode_cleared`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i007c8910627d7d1c(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut x4: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x4 = i42ce137c249ebd01(l, lid0, x0, x1, x2, x3, 1i32 != 0);
	if !(x4) {
		iea1a89895a6ffe6b(l, lid0, x0);
	}
	res = x4;
	return res;
}

/// `k0_pass_keep_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00917cfcebd31fd7(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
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

/// `enc_rel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00f48d5c78813adc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x4 = 0u32;
		let mut t3 = live;
		loop {
			let t4 = bits(&t3);
			if t4.count_ones() <= 2 {
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let mut x0_j: *const u8 = ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8;
					let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut x1_j: u32 = t7[j];
					let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut x2_j: u32 = t8[j];
					let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut x3_j: bool = t9[j] != 0;
					let mut x4_j: u32 = x4;
					loop {
						let t10: u32;
						if ((x1_j) < (8u32)) {
							t10 = x1_j;
						} else {
							t10 = 8u32;
						}
						if !(x4_j < t10) { break; }
						let mut t11: bool = x3_j;
						if !t11 {
							t11 = ((x0_j.wrapping_add((48u32.wrapping_add(x4_j) as u64) as usize) as *const u8).read_unaligned() as u32) == x2_j;
						}
						x3_j = t11;
						let t12 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t13 = words1(x3);
					t13[j] = if x3_j { u32::MAX } else { 0 };
					x3 = regs1(t13);
				}
				break;
			}
			let t14 = splat(8u32);
			let t15: R<1> = R([vcltq_u32(x1[0], t14[0])]);
			let mut t16 = Z1;
			let t17: R<1> = R([vandq_u32(t3[0], t15[0])]);
			let t18: R<1> = R([vbicq_u32(t3[0], t15[0])]);
			{
				t16 = R([vbslq_u32(t17[0], x1[0], t16[0])]);
			}
			{
				t16 = R([vbslq_u32(t18[0], t14[0], t16[0])]);
			}
			let t19 = splat(x4);
			let t20: R<1> = R([vcltq_u32(t19[0], t16[0])]);
			t3 = R([vandq_u32(t3[0], t20[0])]);
			if !any(&t3) { break; }
			let t21: R<1> = R([vbicq_u32(t3[0], x3[0])]);
			let mut t22: R<1> = x3;
			if any(&t21) {
				let t23 = x0 + splat64(48u32.wrapping_add(x4) as u64);
				let t24 = lda_u8(t23, t21);
				let t25: R<1> = R([vceqq_u32(t24[0], x2[0])]);
				t22 = R([vbslq_u32(t21[0], t25[0], t22[0])]);
			}
			x3 = R([vbslq_u32(t3[0], t22[0], x3[0])]);
			let t26: R<1> = R([vandq_u32(t3[0], live[0])]);
			let t27 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t28: R<1> = R([vmvnq_u32(x3[0])]);
		let mut t29 = Z1;
		let t30: R<1> = R([vandq_u32(live[0], t28[0])]);
		let t31: R<1> = R([vbicq_u32(live[0], t28[0])]);
		{
			let t32 = splat(2u32);
			t29 = R([vbslq_u32(t30[0], t32[0], t29[0])]);
		}
		{
			let t33 = x0 + splat64(48u64);
			let t34 = lda_u8(t33, t31);
			let t35: R<1> = R([vceqq_u32(t34[0], t0[0])]);
			let mut t36 = Z1;
			let t37: R<1> = R([vandq_u32(t31[0], t35[0])]);
			let t38: R<1> = R([vbicq_u32(t31[0], t35[0])]);
			{
				let t39 = splat(1u32);
				t36 = R([vbslq_u32(t37[0], t39[0], t36[0])]);
			}
			{
				t36 = R([vbslq_u32(t38[0], t0[0], t36[0])]);
			}
			t29 = R([vbslq_u32(t31[0], t36[0], t29[0])]);
		}
		res = R([vbslq_u32(live[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_head_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i011677240d182fee(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9b: *const u8, x9i: u32) -> R<1> {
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
		let t4 = i23165820efd882c8(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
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

/// `k0_pass_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0134c2581d1a174a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24: [R<2>; 34] = [Z2; 34];
	let mut x28 = [[0u8; 152]; 8];
	let mut x29: [R<1>; 9] = [Z1; 9];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x25, mut x26, mut x27, mut x34, mut x36, mut x38, mut x35_0, mut x35_4] = [Z1; 8];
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
	x19 = iec67ed22902865fc(l, lid0, splat(u32::MAX), x15, x18);
	x20 = 4294967295u32;
	x21 = 0u32;
	loop {
		if !(x21 < x19) { break; }
		x22 = x9.wrapping_add(x21);
		let t15 = iota(x22);
		let t16 = splat(x19);
		let t17: R<1> = R([vcltq_u32(t15[0], t16[0])]);
		let mut t18: R<1> = t17;
		if any(&t17) {
			let t19: R<1>;
			let t20 = bits(&t17);
			if t20.count_ones() <= 2 {
				let mut t21 = [0u32; 8];
				let mut t22 = t20;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), x18);
					t21[j] = t23;
				}
				t19 = core::mem::transmute::<[u32; 8], R<1>>(t21);
			} else {
				let t24 = i25b9200fcee4489d(l, lid0, t17, x18);
				t19 = splat(t24);
			}
			let t25: R<1> = R([vmlaq_u32(vdupq_n_u32(x22.wrapping_mul(9u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
			let t26: R<1> = R([vaddq_u32(t19[0], t25[0])]);
			let t27 = ix_on(t17, t26);
			let t28 = ld_u32(x15 as *const u8, t27, 1);
			let t29 = splat(4294967295u32);
			let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
			t18 = R([vbslq_u32(t17[0], t30[0], t18[0])]);
		}
		let mut t31 = Z1;
		let t32: R<1> = R([vmvnq_u32(t18[0])]);
		{
			t31 = R([vbslq_u32(t18[0], t15[0], t31[0])]);
		}
		{
			let t33 = splat(4294967295u32);
			t31 = R([vbslq_u32(t32[0], t33[0], t31[0])]);
		}
		x23 = i6bb0a54df7032608(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t34: u32;
		if ((x23) < (x20)) {
			t34 = x23;
		} else {
			t34 = x20;
		}
		x20 = t34;
		x21 = x21.wrapping_add(x10);
	}
	if ((x20) != (4294967295u32)) {
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
			return;
		} else {
			let t35 = iota(x9);
			let t36 = Z1;
			let t37: R<1> = R([vcneq_u32(t35[0], t36[0])]);
			let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
			{
				live = R([vbicq_u32(live[0], t38[0])]);
			}
			if any(&live) {
				x26 = splat(4294967295u32);
				let t39 = splat(x20);
				x27 = i900f09179ec3d413(l, lid0, live, arg0, arg1, arg2, t39, &mut x24, &mut x25);
				let t40 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t40[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 152); } }
				let t41 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t41[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
				let t42 = iota(0u32);
				let t43 = words1(t42);
				stj_u32(live, t36, |j| ((x28.as_mut_ptr() as *const u8) as *mut u8).add(t43[j] as usize * 152));
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t44[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(36) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
				let t45 = words1(t42);
				stj_u32(live, t36, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u8).add(t45[j] as usize * 152));
				let t46 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t46[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(72) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 72); } }
				let t47 = splat64(0u64);
				let t48 = words1(t42);
				stj_u64(live, t47, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u8).add(t48[j] as usize * 152));
				let t49 = splat(if 0i32 != 0 { 1 } else { 0 });
				let t50 = words1(t42);
				stj_u8(live, t49, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u8).add(t50[j] as usize * 152));
				let t51 = splat(0i32 as u32);
				let t52 = words1(t42);
				stj_u32(live, t51, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u8).add(t52[j] as usize * 152));
				let t53 = x28.as_mut_ptr() as *const u8;
				let t54 = if2bdb229a734055c(l, lid0, live, &mut x24, t53, 0u32, x27, &mut x26);
				let t55 = bits(&live);
				if t55 != 0 {
				    let j = 31 - t55.leading_zeros() as usize;
				    (x15.wrapping_add(328usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t54)[j]);
				}
				let t56 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
				let t57 = bits(&live);
				if t57 != 0 { let j = 31 - t57.leading_zeros() as usize; (x15.wrapping_add(320usize) as *mut u64).write_unaligned((t56[j] as usize).wrapping_mul(1) as u64); }
				let t58 = bits(&live);
				if t58 != 0 {
				    let j = 31 - t58.leading_zeros() as usize;
				    (x15.wrapping_add(332usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x25)[j]);
				}
				let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x24[22]);
				let t60 = bits(&live);
				if t60 != 0 { let j = 31 - t60.leading_zeros() as usize; (x15.wrapping_add(344usize) as *mut i64).write_unaligned(((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64); }
				(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32);
				return;
			}
		}
	}
	if any(&live) {
		x30 = 0u32;
		loop {
			if !(x30 < 9u32) { break; }
			let t61 = x30 as usize;
			let t62 = Z1;
			x29[t61] = R([vbslq_u32(live[0], t62[0], x29[t61][0])]);
			let t63 = x30;
			x30 = x30.wrapping_add(1u32);
		}
		x31 = 0u32;
		loop {
			if !(x31 < x19) { break; }
			x32 = x9.wrapping_add(x31);
			x33 = 0u32;
			loop {
				if !(x33 < 9u32) { break; }
				let t64 = iota(x32);
				let t65 = splat(x19);
				let t66: R<1> = R([vcltq_u32(t64[0], t65[0])]);
				let mut t67 = Z1;
				let t68: R<1> = R([vandq_u32(live[0], t66[0])]);
				let t69: R<1> = R([vbicq_u32(live[0], t66[0])]);
				if any(&t68) {
					let t70: R<1>;
					let t71 = bits(&t68);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 8];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), x18);
							t72[j] = t74;
						}
						t70 = core::mem::transmute::<[u32; 8], R<1>>(t72);
					} else {
						let t75 = i25b9200fcee4489d(l, lid0, t68, x18);
						t70 = splat(t75);
					}
					let t76: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(9u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
					let t77: R<1> = R([vaddq_u32(t70[0], t76[0])]);
					let t78 = ix_on(t68, t77);
					let t79 = ld_u32(x15 as *const u8, t78, 1);
					t67 = R([vbslq_u32(t68[0], t79[0], t67[0])]);
				}
				{
					let t80 = Z1;
					t67 = R([vbslq_u32(t69[0], t80[0], t67[0])]);
				}
				x34 = t67;
				let t81 = ib959f363e7329cc2(l, lid0, live, x34, x9, x10, arg8);
				let t82 = iota(0u32);
				let t83 = ix_on(live, t82);
				x35_0 = ld_u32((t81.as_ptr() as *const u8) as *const u8, t83, 8);
				let t84 = ix_on(live, t82);
				x35_4 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(4) as *const u8, t84, 8);
				let t85 = splat(x19);
				let t86: R<1> = R([vcltq_u32(t64[0], t85[0])]);
				let t87: R<1> = R([vandq_u32(live[0], t86[0])]);
				{
					let t88 = x33 as usize;
					let t89: R<1> = R([vaddq_u32(x29[t88][0], x35_0[0])]);
					let t90: R<1>;
					let t91 = bits(&t87);
					if t91.count_ones() <= 2 {
						let mut t92 = [0u32; 8];
						let mut t93 = t91;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), x18);
							t92[j] = t94;
						}
						t90 = core::mem::transmute::<[u32; 8], R<1>>(t92);
					} else {
						let t95 = i25b9200fcee4489d(l, lid0, t87, x18);
						t90 = splat(t95);
					}
					let t96: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(9u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
					let t97: R<1> = R([vaddq_u32(t90[0], t96[0])]);
					let t98 = words1(t97);
					stj_u32(t87, t89, |j| (x15 as *mut u8).add(t98[j] as usize * 1));
				}
				let t99 = x33 as usize;
				let t100: R<1> = R([vaddq_u32(x29[t99][0], x35_4[0])]);
				x29[t99] = R([vbslq_u32(live[0], t100[0], x29[t99][0])]);
				let t101 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			x31 = x31.wrapping_add(x10);
		}
		let t102 = iota(x9);
		let t103 = Z1;
		let t104: R<1> = R([vceqq_u32(t102[0], t103[0])]);
		let t105: R<1> = R([vandq_u32(live[0], t104[0])]);
		{
			x36 = t103;
			x37 = 0u32;
			loop {
				if !(x37 < 9u32) { break; }
				let t106 = x37 as usize;
				let t107: R<1> = R([vceqq_u32(x29[t106][0], t103[0])]);
				let mut t108 = Z1;
				let t109: R<1> = R([vandq_u32(t105[0], t107[0])]);
				let t110: R<1> = R([vbicq_u32(t105[0], t107[0])]);
				{
					t108 = R([vbslq_u32(t109[0], t103[0], t108[0])]);
				}
				if any(&t110) {
					let t111: R<2>;
					let t112 = bits(&t110);
					let mut t113 = [0u32; 16];
					let mut t114 = t112;
					while t114 != 0 {
						let j = t114.trailing_zeros() as usize;
						t114 &= t114 - 1;
						let t115: u32 = (arg1.wrapping_add((4u32.wrapping_add(x37) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t116 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t115);
						let t117: u64 = t116 as usize as u64;
						t113[j] = t117 as u32;
						t113[8 + j] = (t117 >> 32) as u32;
					}
					t111 = core::mem::transmute::<[u32; 16], R<2>>(t113);
					let t118 = x37 as usize;
					let t119 = i5e3ec8b09dba24e5(l, lid0, t110, t111, x29[t118]);
					t108 = R([vbslq_u32(t110[0], t119[0], t108[0])]);
				}
				x38 = t108;
				let t120 = bits(&t105);
				if t120 != 0 {
				    let j = 31 - t120.leading_zeros() as usize;
				    (arg8_x7.wrapping_add((x37 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x38)[j]);
				}
				let t121 = splat(4294967295u32);
				let t122: R<1> = R([vceqq_u32(x38[0], t121[0])]);
				let mut t123 = Z1;
				let t124: R<1> = R([vandq_u32(t105[0], t122[0])]);
				let t125: R<1> = R([vbicq_u32(t105[0], t122[0])]);
				{
					t123 = R([vbslq_u32(t124[0], t121[0], t123[0])]);
				}
				{
					let t126 = x37 as usize;
					let t127: R<1> = R([vaddq_u32(x38[0], x29[t126][0])]);
					t123 = R([vbslq_u32(t125[0], t127[0], t123[0])]);
				}
				let t128 = bits(&t105);
				if t128 != 0 {
				    let j = 31 - t128.leading_zeros() as usize;
				    (x15.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x37)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t123)[j]);
				}
				let t129: R<1> = R([vceqq_u32(x38[0], t121[0])]);
				let mut t130 = Z1;
				let t131: R<1> = R([vandq_u32(t105[0], t129[0])]);
				let t132: R<1> = R([vbicq_u32(t105[0], t129[0])]);
				{
					t130 = R([vbslq_u32(t131[0], t103[0], t130[0])]);
				}
				{
					let t133 = x37 as usize;
					t130 = R([vbslq_u32(t132[0], x29[t133][0], t130[0])]);
				}
				x36 = R([vaddq_u32(x36[0], t130[0])]);
				let t134 = x37;
				x37 = x37.wrapping_add(1u32);
			}
			let t135 = core::mem::transmute::<R<1>, [u32; 8]>(x36);
			let t136 = bits(&t105);
			if t136 != 0 { let j = 31 - t136.leading_zeros() as usize; (x15.wrapping_add(336usize) as *mut u64).write_unaligned((t135[j] as usize).wrapping_mul(1) as u64); }
		}
		i20df2760bcb5ce2d(l, lid0, live);
		x39 = x9;
		let mut t137 = live;
		loop {
			let t138 = iota(x39);
			let t139 = splat(x19);
			let t140: R<1> = R([vcltq_u32(t138[0], t139[0])]);
			t137 = R([vandq_u32(t137[0], t140[0])]);
			if !any(&t137) { break; }
			x40 = 0u32;
			loop {
				if !(x40 < 9u32) { break; }
				let t141: R<1>;
				if (((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					t141 = splat(4294967295u32);
				} else {
					let t142: R<1>;
					let t143 = bits(&t137);
					if t143.count_ones() <= 2 {
						let mut t144 = [0u32; 8];
						let mut t145 = t143;
						while t145 != 0 {
							let j = t145.trailing_zeros() as usize;
							t145 &= t145 - 1;
							let t146 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), x18);
							t144[j] = t146;
						}
						t142 = core::mem::transmute::<[u32; 8], R<1>>(t144);
					} else {
						let t147 = i25b9200fcee4489d(l, lid0, t137, x18);
						t142 = splat(t147);
					}
					let t148: R<1> = R([vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(9u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
					let t149: R<1> = R([vaddq_u32(t142[0], t148[0])]);
					let t150 = ix_on(t137, t149);
					let t151 = ld_u32(x15 as *const u8, t150, 1);
					let t152 = splat((arg8_x7.wrapping_add((x40 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t141 = R([vaddq_u32(t152[0], t151[0])]);
				}
				let t153: R<1>;
				let t154 = bits(&t137);
				if t154.count_ones() <= 2 {
					let mut t155 = [0u32; 8];
					let mut t156 = t154;
					while t156 != 0 {
						let j = t156.trailing_zeros() as usize;
						t156 &= t156 - 1;
						let t157 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), x18);
						t155[j] = t157;
					}
					t153 = core::mem::transmute::<[u32; 8], R<1>>(t155);
				} else {
					let t158 = i25b9200fcee4489d(l, lid0, t137, x18);
					t153 = splat(t158);
				}
				let t159: R<1> = R([vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(9u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
				let t160: R<1> = R([vaddq_u32(t153[0], t159[0])]);
				let t161 = words1(t160);
				stj_u32(t137, t141, |j| (x15 as *mut u8).add(t161[j] as usize * 1));
				let t162 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t163: R<1> = R([vandq_u32(t137[0], live[0])]);
			x39 = x39.wrapping_add(x10);
		}
	}
}

/// `order_passes_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0164eb24be01000b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_108: u32 = 0;
	let mut x6_128: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic2162f4df4cdfd21(l, lid0, live, arg0, x1, x2);
	x6_108 = (t0.as_ptr().wrapping_add(108) as *const u32).read_unaligned();
	x6_128 = (t0.as_ptr().wrapping_add(128) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = ia4a1ab86f8177c7b(l, lid0, live, x7, x6_128, x6_108);
	}
	res = t1;
	return res;
}

/// `house_adds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i019acdb48b6fd670(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x12 = [[0u8; 200]; 8];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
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
				let t65 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t65[j] != 0 { core::ptr::copy(((t64.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
				x13 = iec79562c089aacee(l, lid0, live, x12.as_mut_ptr() as *const u8, 0u32);
				let mut t66 = live;
				loop {
					let t67 = splat(4294967295u32);
					let t68: R<1> = R([vcneq_u32(x13[0], t67[0])]);
					t66 = R([vandq_u32(t66[0], t68[0])]);
					if !any(&t66) { break; }
					x14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x15 = 1u32;
					loop {
						if !(x15 < 4u32) { break; }
						let t69: R<1> = R([vandq_u32(t66[0], x14[0])]);
						let mut t70: R<1> = x14;
						if any(&t69) {
							let t71 = splat64(arg0 as usize as u64);
							let t72 = splat(x4);
							let t73 = splat(x15);
							let t74 = if51983b66f5be3e4(l, lid0, t69, t71, t72, x13, t73);
							let t75: R<2>;
							let t76 = bits(&t69);
							if t76.count_ones() <= 2 {
								let mut t77 = [0u32; 16];
								let mut t78 = t76;
								while t78 != 0 {
									let j = t78.trailing_zeros() as usize;
									t78 &= t78 - 1;
									let t79 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x15);
									let t80: u64 = t79 as u64;
									t77[j] = t80 as u32;
									t77[8 + j] = (t80 >> 32) as u32;
								}
								t75 = core::mem::transmute::<[u32; 16], R<2>>(t77);
							} else {
								t75 = i762bee3b00dd7ed0(l, lid0, t69, x1, x5, x15);
							}
							let t81 = eq64(t74, t75);
							t70 = R([vbslq_u32(t69[0], t81[0], t70[0])]);
						}
						x14 = t70;
						let t82 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t83: R<1> = R([vandq_u32(t66[0], x14[0])]);
					{
						let t84 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t83[0], t84[0], res[0])]);
						live = R([vbicq_u32(live[0], t83[0])]);
					}
					let t85: R<1> = R([vandq_u32(t66[0], live[0])]);
					x13 = iec79562c089aacee(l, lid0, t85, x12.as_mut_ptr() as *const u8, 0u32);
					t66 = R([vandq_u32(t66[0], live[0])]);
				}
				if any(&live) {
					let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t86[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01b5b5a4d0b40936(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 24]; 8] {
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
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(40u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(40u64 as u64 as usize));
	x2_8 = id29635c653196f5d(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(40u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(40u64 as u64 as usize));
	x2_12 = ic4cea1b766a37e5c(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `member_serves`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01d2254fdba687e1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t5, 80);
		let t7: R<1> = R([vtstq_u32(t6[0], t6[0])]);
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
		if any(&t9) {
			let t11 = ix_on(t9, t4);
			let t12 = ld_u64(x0b as *const u8, t11, 80);
			let t13: R<1> = R([x1[0]]);
			let t14 = splat(15u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16 = splat(8u32);
			let t17: R<1> = R([vmulq_u32(t16[0], t15[0])]);
			let t18 = splat(648u32);
			let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
			let t20: R<1> = R([t19[0]]);
			let t21 = t12 + cat_w(t20, Z1);
			let t22 = lda_u64(t21, t9);
			let t23 = ne64(t22, splat64(0u64));
			let t24: R<1> = R([vshrq_n_u32::<31>(t23[0])]);
			t8 = R([vbslq_u32(t9[0], t24[0], t8[0])]);
		}
		if any(&t10) {
			let t25: R<1>;
			let t26 = bits(&t10);
			if t26.count_ones() <= 2 {
				let t27 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t29 = [0u32; 8];
				let mut t30 = t26;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i1b7af77037dc3ee4(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)), (t27[8 + j] as u64) << 32 | t27[j] as u64, t28[j]);
					t29[j] = if t31 { u32::MAX } else { 0 };
				}
				t25 = core::mem::transmute::<[u32; 8], R<1>>(t29);
			} else {
				t25 = i7645494af888d4f3(l, lid0, t10, x0b, x0i, x1, x2);
			}
			let t32: R<1> = R([vshrq_n_u32::<31>(t25[0])]);
			t8 = R([vbslq_u32(t10[0], t32[0], t8[0])]);
		}
		let t33: R<1> = R([vtstq_u32(t8[0], t8[0])]);
		res = R([vbslq_u32(live[0], t33[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_head_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01e56f33f07d112e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i68c5bfd9c0ca28a9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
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

/// `wave_head_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i020dbcec40455683(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x39 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x25: u32 = 0;
	let mut x31: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x43: u32 = 0;
	let [mut x17, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x32, mut x36, mut x37, mut x38, mut x41] = [Z1; 13];
	let [mut x28, mut x29, mut x30, mut x33, mut x40, mut x42] = [Z2; 6];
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
		x17 = ld_u32(x15 as *const u8, t14, 1);
		let t15: R<1> = R([vshlq_u32(x17[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16 = splat(6u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			x18 = (arg2 as *const u32).read_unaligned();
			x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x20 = iaab80d2482503645(l, lid0, live, x11, x14, x15, t0, x18);
			x21 = i59f27088b8cc8d38(l, lid0, live, x11, x14, x15, t0, x18, x19);
			let t19 = ic1ed42fd1b467e8a(l, lid0, live, x21);
			let t20: R<1> = R([vmvnq_u32(t19[0])]);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			if any(&live) {
				let t22 = splat64(x15 as usize as u64);
				let t23 = Z1;
				let t24 = i5eb6b67aede8ef98(l, lid0, live, t22, t0, t23);
				let t25 = ix_on(live, t24);
				let t26 = ld_u32(x15 as *const u8, t25, 1);
				let t27 = splat64(x11 as usize as u64);
				let t28 = splat(x18);
				x22 = if5c1a8d9aa4812fb(l, lid0, live, t27, t26, t28);
				let t29 = splat(268435455u32);
				x23 = R([vandq_u32(x17[0], t29[0])]);
				let t30 = splat64(x11 as usize as u64);
				x24 = i6b371e870e33c626(l, lid0, live, t30, x22);
				let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t34 = ie9b6294900e29a40(l, lid0, live, arg1, t31, t32, 5u32, x19, 2u32, t33);
				let t35 = splat(x19.wrapping_mul(8u32));
				let t36: R<1> = R([vaddq_u32(t35[0], x21[0])]);
				let t37 = splat64(x14 as usize as u64);
				x26 = i34384edc517d1117(l, lid0, live, t37, t36);
				let t38 = i1dfa2587f22159a6(l, lid0, live, x11, x14, x15, t0, x18);
				let t39 = splat(4294967295u32);
				let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
				let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
				if any(&t41) {
					x27 = i96af4e3999479648(l, lid0, t41, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
					let t42: R<1> = R([vceqq_u32(x27[0], t39[0])]);
					let t43: R<1> = R([vandq_u32(t41[0], t42[0])]);
					{
						live = R([vbicq_u32(live[0], t43[0])]);
					}
					let t44: R<1> = R([vandq_u32(t41[0], live[0])]);
					if any(&t44) {
						let t45 = splat(4u32);
						let t46: R<1> = R([vmulq_u32(t45[0], x27[0])]);
						let t47 = splat(2u32);
						let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
						let t49: R<1> = R([vmulq_u32(t45[0], t48[0])]);
						let t50 = splat(384u32);
						let t51: R<1> = R([vaddq_u32(t50[0], t49[0])]);
						let t52 = ix_on(t44, t51);
						let t53 = ld_u32(x16 as *const u8, t52, 1);
						x28 = cat_w(lo(t53), Z1);
						let t54: R<1> = R([vmulq_u32(t45[0], x27[0])]);
						let t55 = splat(1u32);
						let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
						let t57: R<1> = R([vmulq_u32(t45[0], t56[0])]);
						let t58: R<1> = R([vaddq_u32(t50[0], t57[0])]);
						let t59 = ix_on(t44, t58);
						let t60 = ld_u32(x16 as *const u8, t59, 1);
						let t61 = sx64(t60);
						x29 = x28 + t61;
						let t62: R<1> = R([vcneq_u32(x23[0], t29[0])]);
						let t63 = splat(268435454u32);
						let t64: R<1> = R([vcneq_u32(x23[0], t63[0])]);
						let t65: R<1> = R([vandq_u32(t62[0], t64[0])]);
						let t66: R<1> = R([vandq_u32(t44[0], t65[0])]);
						if any(&t66) {
							let t67 = splat(5u32);
							let t68: R<1> = R([vaddq_u32(t67[0], x21[0])]);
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
									let t78 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t75[j]);
									let t79: u64 = t78 as usize as u64;
									t76[j] = t79 as u32;
									t76[8 + j] = (t79 >> 32) as u32;
								}
								t73 = core::mem::transmute::<[u32; 16], R<2>>(t76);
							} else {
								let t80 = splat64(arg0 as usize as u64);
								t73 = icec95f702faee30a(l, lid0, t66, t80, t71);
							}
							x30 = t73;
							let t81 = addrs_w(x30, t66);
							x31 = 0u32;
							let mut t82 = t66;
							loop {
								let t83 = splat(x31);
								let t84: R<1> = R([vcltq_u32(t83[0], x24[0])]);
								t82 = R([vandq_u32(t82[0], t84[0])]);
								if !any(&t82) { break; }
								let t85 = if9716b438bbc9d03(l, lid0, t82, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x31);
								let t86 = bits(&t82);
								if t86.count_ones() <= 2 {
									let t87 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
									let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t89 = core::mem::transmute::<R<2>, [u32; 16]>(t85);
									let mut t90 = t86;
									while t90 != 0 {
										let j = t90.trailing_zeros() as usize;
										t90 &= t90 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], x31, ((t89[8 + j] as u64) << 32 | t89[j] as u64) as i64);
									}
								} else {
									let t91 = splat(x31);
									ieada0311f9031904(l, lid0, t82, x30, x23, t91, t85);
								}
								let t92: R<1> = R([vandq_u32(t82[0], live[0])]);
								let t93 = x31;
								x31 = x31.wrapping_add(1u32);
							}
							let t94: R<1> = R([vandq_u32(t66[0], x26[0])]);
							if any(&t94) {
								let t95 = i5883857b90b03408(l, lid0, t94, arg0, x11, x14, t34.as_ptr(), x15, x10);
								let t96 = bits(&t94);
								if t96.count_ones() <= 2 {
									let t97 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
									let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t100 = core::mem::transmute::<R<2>, [u32; 16]>(t95);
									let mut t101 = t96;
									while t101 != 0 {
										let j = t101.trailing_zeros() as usize;
										t101 &= t101 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t97[8 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j], t99[j], ((t100[8 + j] as u64) << 32 | t100[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t94, x30, x23, x24, t95);
								}
							}
							let t102 = eq64(x28, splat64(0i64 as u64));
							let mut t103 = Z1;
							let t104: R<1> = R([vandq_u32(t66[0], t102[0])]);
							let t105: R<1> = R([vbicq_u32(t66[0], t102[0])]);
							{
								let t106 = splat(1i32 as u32);
								t103 = R([vbslq_u32(t104[0], t106[0], t103[0])]);
							}
							{
								let t107 = splat((-1i32) as u32);
								t103 = R([vbslq_u32(t105[0], t107[0], t103[0])]);
							}
							iaee5656c67a2d849(l, lid0, t66, x30, x23, t103);
						}
						let t108: R<1> = R([vmulq_u32(t45[0], x27[0])]);
						let t109: R<1> = R([vaddq_u32(t108[0], t12[0])]);
						let t110: R<1> = R([vmulq_u32(t45[0], t109[0])]);
						let t111: R<1> = R([vaddq_u32(t50[0], t110[0])]);
						let t112 = ix_on(t44, t111);
						x32 = ld_u32(x16 as *const u8, t112, 1);
						let t113 = eq64(x28, x29);
						let t114: R<1> = R([vceqq_u32(x32[0], t29[0])]);
						let t115: R<1> = R([vorrq_u32(t113[0], t114[0])]);
						let t116: R<1> = R([vandq_u32(t44[0], t115[0])]);
						{
							live = R([vbicq_u32(live[0], t116[0])]);
						}
						let t117: R<1> = R([vandq_u32(t44[0], live[0])]);
						if any(&t117) {
							let t118: R<1>;
							let t119 = bits(&t117);
							if t119.count_ones() <= 2 {
								let mut t120 = [0u32; 8];
								let mut t121 = t119;
								while t121 != 0 {
									let j = t121.trailing_zeros() as usize;
									t121 &= t121 - 1;
									let t122 = i40475e6f4363a50f(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x18);
									t120[j] = vgetq_lane_u32::<0>(t122[0]);
								}
								t118 = core::mem::transmute::<[u32; 8], R<1>>(t120);
							} else {
								t118 = if32fd5c7eb1b1666(l, lid0, t117, x11, x14, x15, x10, x18);
							}
							let t123 = splat(5u32);
							let t124: R<1> = R([vaddq_u32(t123[0], t118[0])]);
							let t125 = ix_on(t117, t124);
							let t126 = arg1 as *const u32;
							let mut t127 = Z1;
							let t128 = words1(t125);
							t127 = ldj_u32(|j| t126.add(t128[j] as usize) as *const u8);
							let t129: R<2>;
							let t130 = bits(&t117);
							if t130.count_ones() <= 2 {
								let t131 = core::mem::transmute::<R<1>, [u32; 8]>(t127);
								let mut t132 = [0u32; 16];
								let mut t133 = t130;
								while t133 != 0 {
									let j = t133.trailing_zeros() as usize;
									t133 &= t133 - 1;
									let t134 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t131[j]);
									let t135: u64 = t134 as usize as u64;
									t132[j] = t135 as u32;
									t132[8 + j] = (t135 >> 32) as u32;
								}
								t129 = core::mem::transmute::<[u32; 16], R<2>>(t132);
							} else {
								let t136 = splat64(arg0 as usize as u64);
								t129 = icec95f702faee30a(l, lid0, t117, t136, t127);
							}
							x33 = t129;
							let t137 = addrs_w(x33, t117);
							let t138 = lt64s(splat64(0i64 as u64), x28);
							let t139: R<1> = R([vandq_u32(t117[0], t138[0])]);
							if any(&t139) {
								x34 = 0u32;
								let mut t140 = t139;
								loop {
									let t141 = splat(x34);
									let t142: R<1> = R([vcltq_u32(t141[0], x24[0])]);
									t140 = R([vandq_u32(t140[0], t142[0])]);
									if !any(&t140) { break; }
									let t143 = if9716b438bbc9d03(l, lid0, t140, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x34);
									let t144 = bits(&t140);
									if t144.count_ones() <= 2 {
										let t145 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
										let t146 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
										let t147 = core::mem::transmute::<R<2>, [u32; 16]>(t143);
										let mut t148 = t144;
										while t148 != 0 {
											let j = t148.trailing_zeros() as usize;
											t148 &= t148 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t145[8 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8, t146[j], x34, ((t147[8 + j] as u64) << 32 | t147[j] as u64) as i64);
										}
									} else {
										let t149 = splat(x34);
										ieada0311f9031904(l, lid0, t140, x33, x32, t149, t143);
									}
									let t150: R<1> = R([vandq_u32(t140[0], live[0])]);
									let t151 = x34;
									x34 = x34.wrapping_add(1u32);
								}
								let t152 = bits(&t139);
								if t152.count_ones() <= 2 {
									let t153 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
									let t154 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
									let t155 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t156 = core::mem::transmute::<R<2>, [u32; 16]>(x28);
									let mut t157 = t152;
									while t157 != 0 {
										let j = t157.trailing_zeros() as usize;
										t157 &= t157 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j], t155[j], ((t156[8 + j] as u64) << 32 | t156[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t139, x33, x32, x24, x28);
								}
								let t158 = splat((-1i32) as u32);
								iaee5656c67a2d849(l, lid0, t139, x33, x32, t158);
								let t159 = x32;
								x32 = R([vsubq_u32(x32[0], t139[0])]);
							}
							let t160 = lt64s(splat64(0i64 as u64), x29);
							let t161: R<1> = R([vandq_u32(t117[0], t160[0])]);
							if any(&t161) {
								x35 = 0u32;
								let mut t162 = t161;
								loop {
									let t163 = splat(x35);
									let t164: R<1> = R([vcltq_u32(t163[0], x24[0])]);
									t162 = R([vandq_u32(t162[0], t164[0])]);
									if !any(&t162) { break; }
									let t165 = if9716b438bbc9d03(l, lid0, t162, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x35);
									let t166 = bits(&t162);
									if t166.count_ones() <= 2 {
										let t167 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
										let t168 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
										let t169 = core::mem::transmute::<R<2>, [u32; 16]>(t165);
										let mut t170 = t166;
										while t170 != 0 {
											let j = t170.trailing_zeros() as usize;
											t170 &= t170 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t167[8 + j] as u64) << 32 | t167[j] as u64) as usize as *const u8, t168[j], x35, ((t169[8 + j] as u64) << 32 | t169[j] as u64) as i64);
										}
									} else {
										let t171 = splat(x35);
										ieada0311f9031904(l, lid0, t162, x33, x32, t171, t165);
									}
									let t172: R<1> = R([vandq_u32(t162[0], live[0])]);
									let t173 = x35;
									x35 = x35.wrapping_add(1u32);
								}
								let t174 = bits(&t161);
								if t174.count_ones() <= 2 {
									let t175 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
									let t176 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
									let t177 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t178 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
									let mut t179 = t174;
									while t179 != 0 {
										let j = t179.trailing_zeros() as usize;
										t179 &= t179 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t175[8 + j] as u64) << 32 | t175[j] as u64) as usize as *const u8, t176[j], t177[j], ((t178[8 + j] as u64) << 32 | t178[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t161, x33, x32, x24, x29);
								}
								let t180 = splat(1i32 as u32);
								iaee5656c67a2d849(l, lid0, t161, x33, x32, t180);
							}
							live = R([vbicq_u32(live[0], t117[0])]);
						}
					}
				}
				if any(&live) {
					let t181: R<1> = R([vceqq_u32(x23[0], t29[0])]);
					let t182: R<1> = R([vandq_u32(live[0], t181[0])]);
					{
						live = R([vbicq_u32(live[0], t182[0])]);
					}
					if any(&live) {
						let t183 = splat64(x15 as usize as u64);
						let t184 = splat(2u32);
						let t185 = i5eb6b67aede8ef98(l, lid0, live, t183, t0, t184);
						let t186 = ix_on(live, t185);
						x36 = ld_u32(x15 as *const u8, t186, 1);
						let t187 = i3c9670dfa41a49a7(l, lid0, live, x11, x14, x15, t0, x18, x19);
						x37 = if209888744bcd564(l, lid0, live, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, t0, x22, t187, x18, x19);
						let t188: R<1> = R([vandq_u32(live[0], x26[0])]);
						let mut t189: R<1> = x26;
						if any(&t188) {
							let t190 = splat(if (t34.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
							t189 = R([vbslq_u32(t188[0], t190[0], t189[0])]);
						}
						x38 = t189;
						let t191: R<1> = R([vandq_u32(live[0], x38[0])]);
						if any(&t191) {
							let t192 = i51e511c56bc2b1c6(l, lid0, t191, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x39.as_mut_ptr() as *const u8, 0u32);
						}
						let t193 = splat(0i32 as u32);
						let t194: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x36[0]), vreinterpretq_s32_u32(t193[0]))]);
						let t195: R<1> = R([vandq_u32(live[0], t194[0])]);
						if any(&t195) {
							let t196: R<2>;
							let t197 = bits(&t195);
							if t197.count_ones() <= 2 {
								let mut t198 = [0u32; 16];
								let mut t199 = t197;
								while t199 != 0 {
									let j = t199.trailing_zeros() as usize;
									t199 &= t199 - 1;
									let t200 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t201: u64 = t200 as usize as u64;
									t198[j] = t201 as u32;
									t198[8 + j] = (t201 >> 32) as u32;
								}
								t196 = core::mem::transmute::<[u32; 16], R<2>>(t198);
							} else {
								let t202 = i23fa898e87babca6(l, lid0, t195, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t196 = splat64(t202 as usize as u64);
							}
							x40 = t196;
							let t203 = addrs_w(x40, t195);
							x41 = ifcc1472b02c95cf2(l, lid0, t195, arg0, x14, x16, x37, x24, x20);
							let t204 = splat(8u32);
							let t205: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t206: R<1> = R([vaddq_u32(t205[0], t23[0])]);
							let t207 = splat(4u32);
							let t208: R<1> = R([vmulq_u32(t207[0], t206[0])]);
							let t209 = splat(480u32);
							let t210: R<1> = R([vaddq_u32(t209[0], t208[0])]);
							let t211: R<1> = R([t210[0]]);
							let t212 = x40 + cat_w(t211, Z1);
							sta_u32(t212, t195, x20);
							let t213: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t214 = splat(1u32);
							let t215: R<1> = R([vaddq_u32(t213[0], t214[0])]);
							let t216: R<1> = R([vmulq_u32(t207[0], t215[0])]);
							let t217: R<1> = R([vaddq_u32(t209[0], t216[0])]);
							let t218: R<1> = R([t217[0]]);
							let t219 = x40 + cat_w(t218, Z1);
							sta_u32(t219, t195, x41);
							let t220: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t221: R<1> = R([vaddq_u32(t220[0], t184[0])]);
							let t222: R<1> = R([vmulq_u32(t207[0], t221[0])]);
							let t223: R<1> = R([vaddq_u32(t209[0], t222[0])]);
							let t224: R<1> = R([t223[0]]);
							let t225 = x40 + cat_w(t224, Z1);
							sta_u32(t225, t195, t23);
							let t226: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t227: R<1> = R([vaddq_u32(t226[0], t12[0])]);
							let t228: R<1> = R([vmulq_u32(t207[0], t227[0])]);
							let t229: R<1> = R([vaddq_u32(t209[0], t228[0])]);
							let t230: R<1> = R([t229[0]]);
							let t231 = x40 + cat_w(t230, Z1);
							sta_u32(t231, t195, t29);
							let mut t232 = Z1;
							let t233: R<1> = R([vandq_u32(t195[0], x38[0])]);
							let t234: R<1> = R([vbicq_u32(t195[0], x38[0])]);
							if any(&t233) {
								let t235: R<1>;
								let t236 = bits(&t233);
								if t236.count_ones() <= 2 {
									let t237 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
									let mut t238 = [0u32; 8];
									let mut t239 = t236;
									while t239 != 0 {
										let j = t239.trailing_zeros() as usize;
										t239 &= t239 - 1;
										let t240 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t237[j], 2u32);
										t238[j] = t240;
									}
									t235 = core::mem::transmute::<[u32; 8], R<1>>(t238);
								} else {
									let t241 = splat64(x14 as usize as u64);
									t235 = i5fc9e3d704c246fd(l, lid0, t233, t241, x20, 2u32);
								}
								let t242: R<1>;
								let t243 = bits(&t233);
								if t243.count_ones() <= 2 {
									let t244 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
									let mut t245 = [0u32; 8];
									let mut t246 = t243;
									while t246 != 0 {
										let j = t246.trailing_zeros() as usize;
										t246 &= t246 - 1;
										let t247 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t244[j], 1u32);
										t245[j] = t247;
									}
									t242 = core::mem::transmute::<[u32; 8], R<1>>(t245);
								} else {
									let t248 = splat64(x14 as usize as u64);
									t242 = i5fc9e3d704c246fd(l, lid0, t233, t248, x20, 1u32);
								}
								let t249: R<1> = R([vsubq_u32(t242[0], t214[0])]);
								let t250 = splat64(arg0 as usize as u64);
								let t251 = if51983b66f5be3e4(l, lid0, t233, t250, t235, x41, t249);
								let t252: R<1> = R([t251[0]]);
								t232 = R([vbslq_u32(t233[0], t252[0], t232[0])]);
							}
							{
								t232 = R([vbslq_u32(t234[0], t23[0], t232[0])]);
							}
							let t253: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t254: R<1> = R([vaddq_u32(t253[0], t207[0])]);
							let t255: R<1> = R([vmulq_u32(t207[0], t254[0])]);
							let t256: R<1> = R([vaddq_u32(t209[0], t255[0])]);
							let t257: R<1> = R([t256[0]]);
							let t258 = x40 + cat_w(t257, Z1);
							sta_u32(t258, t195, t232);
							let mut t259 = Z1;
							let t260: R<1> = R([vandq_u32(t195[0], x38[0])]);
							let t261: R<1> = R([vbicq_u32(t195[0], x38[0])]);
							{
								t259 = R([vbslq_u32(t260[0], t214[0], t259[0])]);
							}
							{
								t259 = R([vbslq_u32(t261[0], t23[0], t259[0])]);
							}
							let t262: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t263 = splat(5u32);
							let t264: R<1> = R([vaddq_u32(t262[0], t263[0])]);
							let t265: R<1> = R([vmulq_u32(t207[0], t264[0])]);
							let t266: R<1> = R([vaddq_u32(t209[0], t265[0])]);
							let t267: R<1> = R([t266[0]]);
							let t268 = x40 + cat_w(t267, Z1);
							sta_u32(t268, t195, t259);
							let t269: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t270: R<1> = R([vaddq_u32(t269[0], t16[0])]);
							let t271: R<1> = R([vmulq_u32(t207[0], t270[0])]);
							let t272: R<1> = R([vaddq_u32(t209[0], t271[0])]);
							let t273: R<1> = R([t272[0]]);
							let t274 = x40 + cat_w(t273, Z1);
							sta_u32(t274, t195, t23);
							let t275: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t276 = splat(7u32);
							let t277: R<1> = R([vaddq_u32(t275[0], t276[0])]);
							let t278: R<1> = R([vmulq_u32(t207[0], t277[0])]);
							let t279: R<1> = R([vaddq_u32(t209[0], t278[0])]);
							let t280: R<1> = R([t279[0]]);
							let t281 = x40 + cat_w(t280, Z1);
							sta_u32(t281, t195, t23);
							let t282: R<1> = R([vandq_u32(t195[0], x38[0])]);
							if any(&t282) {
								let t283: R<2>;
								let t284 = bits(&t282);
								if t284.count_ones() <= 2 {
									let mut t285 = [0u32; 16];
									let mut t286 = t284;
									while t286 != 0 {
										let j = t286.trailing_zeros() as usize;
										t286 &= t286 - 1;
										let t287 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t288: u64 = t287 as usize as u64;
										t285[j] = t288 as u32;
										t285[8 + j] = (t288 >> 32) as u32;
									}
									t283 = core::mem::transmute::<[u32; 16], R<2>>(t285);
								} else {
									let t289 = i23fa898e87babca6(l, lid0, t282, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t283 = splat64(t289 as usize as u64);
								}
								let t290: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t291 = splat(2147483648u32);
								let t292: R<1> = R([vorrq_u32(t291[0], t290[0])]);
								let t293: R<1> = R([vaddq_u32(x23[0], t214[0])]);
								let t294: R<1> = R([vorrq_u32(t292[0], t293[0])]);
								let t295 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								ifa1d225c9a10dd12(l, lid0, t282, arg0, x14, t34.as_ptr(), t283, x21, x39.as_mut_ptr() as *const u8, 0u32, x24, t295, t294);
							}
							live = R([vbicq_u32(live[0], t195[0])]);
						}
						if any(&live) {
							let t296 = splat(5u32);
							let t297: R<1> = R([vaddq_u32(t296[0], x21[0])]);
							let t298 = ix_on(live, t297);
							let t299 = arg1 as *const u32;
							let mut t300 = Z1;
							let t301 = words1(t298);
							t300 = ldj_u32(|j| t299.add(t301[j] as usize) as *const u8);
							let t302 = splat64(arg0 as usize as u64);
							x42 = icec95f702faee30a(l, lid0, live, t302, t300);
							let t303 = addrs_w(x42, live);
							x43 = 0u32;
							let mut t304 = live;
							loop {
								let t305 = splat(x43);
								let t306: R<1> = R([vcltq_u32(t305[0], x24[0])]);
								t304 = R([vandq_u32(t304[0], t306[0])]);
								if !any(&t304) { break; }
								let t307 = if9716b438bbc9d03(l, lid0, t304, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x43);
								let t308 = bits(&t304);
								if t308.count_ones() <= 2 {
									let t309 = core::mem::transmute::<R<2>, [u32; 16]>(x42);
									let t310 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t311 = core::mem::transmute::<R<2>, [u32; 16]>(t307);
									let mut t312 = t308;
									while t312 != 0 {
										let j = t312.trailing_zeros() as usize;
										t312 &= t312 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t309[8 + j] as u64) << 32 | t309[j] as u64) as usize as *const u8, t310[j], x43, ((t311[8 + j] as u64) << 32 | t311[j] as u64) as i64);
									}
								} else {
									let t313 = splat(x43);
									ieada0311f9031904(l, lid0, t304, x42, x23, t313, t307);
								}
								let t314: R<1> = R([vandq_u32(t304[0], live[0])]);
								let t315 = x43;
								x43 = x43.wrapping_add(1u32);
							}
							let t316: R<1> = R([vandq_u32(live[0], x26[0])]);
							if any(&t316) {
								let t317 = splat(4u32);
								let t318: R<1> = R([vmulq_u32(t317[0], x37[0])]);
								let t319: R<1> = R([vaddq_u32(t318[0], t184[0])]);
								let t320: R<1> = R([vmulq_u32(t317[0], t319[0])]);
								let t321 = splat(384u32);
								let t322: R<1> = R([vaddq_u32(t321[0], t320[0])]);
								let t323 = ix_on(t316, t322);
								let t324 = ld_u32(x16 as *const u8, t323, 1);
								let t325: R<1> = R([vsubq_u32(t39[0], t324[0])]);
								let t326 = bits(&t316);
								if t326.count_ones() <= 2 {
									let t327 = core::mem::transmute::<R<2>, [u32; 16]>(x42);
									let t328 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t329 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t330 = core::mem::transmute::<R<1>, [u32; 8]>(t325);
									let mut t331 = t326;
									while t331 != 0 {
										let j = t331.trailing_zeros() as usize;
										t331 &= t331 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t327[8 + j] as u64) << 32 | t327[j] as u64) as usize as *const u8, t328[j], t329[j], ((t330[j] as usize).wrapping_mul(1) as u64) as i64);
									}
								} else {
									let t332 = cat_w(lo(t325), Z1);
									ieada0311f9031904(l, lid0, t316, x42, x23, x24, t332);
								}
							}
							iaee5656c67a2d849(l, lid0, live, x42, x23, x36);
							let t333: R<1> = R([vandq_u32(live[0], x38[0])]);
							if any(&t333) {
								let t334: R<2>;
								let t335 = bits(&t333);
								if t335.count_ones() <= 2 {
									let mut t336 = [0u32; 16];
									let mut t337 = t335;
									while t337 != 0 {
										let j = t337.trailing_zeros() as usize;
										t337 &= t337 - 1;
										let t338 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t339: u64 = t338 as usize as u64;
										t336[j] = t339 as u32;
										t336[8 + j] = (t339 >> 32) as u32;
									}
									t334 = core::mem::transmute::<[u32; 16], R<2>>(t336);
								} else {
									let t340 = i23fa898e87babca6(l, lid0, t333, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t334 = splat64(t340 as usize as u64);
								}
								let t341 = ifcc1472b02c95cf2(l, lid0, t333, arg0, x14, x16, x37, x24, x20);
								let t342: R<1> = R([vcneq_u32(t341[0], t39[0])]);
								let t343: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t344 = splat(1u32);
								let t345: R<1> = R([vaddq_u32(x23[0], t344[0])]);
								let t346: R<1> = R([vorrq_u32(t343[0], t345[0])]);
								ifa1d225c9a10dd12(l, lid0, t333, arg0, x14, t34.as_ptr(), t334, x21, x39.as_mut_ptr() as *const u8, 0u32, x24, t342, t346);
							}
							let t347: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x36[0]), vreinterpretq_s32_u32(t193[0]))]);
							let t348: R<1> = R([vandq_u32(x38[0], t347[0])]);
							let t349: R<1> = R([vandq_u32(live[0], t348[0])]);
							{
								let t350: R<2>;
								let t351 = bits(&t349);
								if t351.count_ones() <= 2 {
									let mut t352 = [0u32; 16];
									let mut t353 = t351;
									while t353 != 0 {
										let j = t353.trailing_zeros() as usize;
										t353 &= t353 - 1;
										let t354 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t355: u64 = t354 as usize as u64;
										t352[j] = t355 as u32;
										t352[8 + j] = (t355 >> 32) as u32;
									}
									t350 = core::mem::transmute::<[u32; 16], R<2>>(t352);
								} else {
									let t356 = i23fa898e87babca6(l, lid0, t349, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t350 = splat64(t356 as usize as u64);
								}
								let t357: R<2>;
								let t358 = bits(&t349);
								if t358.count_ones() <= 2 {
									let mut t359 = [0u32; 16];
									let mut t360 = t358;
									while t360 != 0 {
										let j = t360.trailing_zeros() as usize;
										t360 &= t360 - 1;
										let t361 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t362: u64 = t361 as usize as u64;
										t359[j] = t362 as u32;
										t359[8 + j] = (t362 >> 32) as u32;
									}
									t357 = core::mem::transmute::<[u32; 16], R<2>>(t359);
								} else {
									let t363 = i23fa898e87babca6(l, lid0, t349, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t357 = splat64(t363 as usize as u64);
								}
								let t364 = t357 + splat64(360u64);
								let t365 = lda_u32(t364, t349);
								i48841945a05f40a5(l, lid0, t349, t350, t365, x21, x42, x23);
							}
						}
					}
				}
			}
		}
	}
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

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i023c7a1dc614c68d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1.wrapping_sub(1u32));
	}
	x4 = t0;
	x5 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = i3f6fd0a92e38e31c(l, lid0, t1, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t1[0], t2[0], x8[0])]);
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x8[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x9 = 0u32;
		let mut t8 = t1;
		loop {
			let t9 = splat(x9);
			let t10: R<1> = R([vcltq_u32(t9[0], x8[0])]);
			t8 = R([vandq_u32(t8[0], t10[0])]);
			if !any(&t8) { break; }
			let mut t11 = splat(if x4 >= x5 { u32::MAX } else { 0 });
			if !(((x4) >= (x5))) {
				let t12: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t13 = splat(255u32);
				let t14: R<1> = R([vandq_u32(t12[0], t13[0])]);
				let t15 = splat((a1.wrapping_add((x3.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32);
				t11 = R([vcneq_u32(t15[0], t14[0])]);
			}
			let t16: R<1> = R([vandq_u32(t11[0], t8[0])]);
			if any(&t16) {
				let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t17[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t18: R<1> = R([vandq_u32(t8[0], live[0])]);
			let t19 = x9;
			x9 = x9.wrapping_add(1u32);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
			t8 = R([vandq_u32(t8[0], live[0])]);
		}
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		let t22: R<1> = R([vceqq_u32(x8[0], t21[0])]);
		let t23 = splat(if x4 == x5 { u32::MAX } else { 0 });
		let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
		res = R([vbslq_u32(live[0], t24[0], res[0])]);
		return res;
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

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0317a54c8f964651(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 29], x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i5a8c6a36946a59ce(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `rr_kind`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03a09f49498356a4(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 34], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibeace912c1e23907(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(65535u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `wave_seed_open_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03f17e8964819736(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id6ed5cdb6623b172(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id6ed5cdb6623b172(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `packed_perm`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i041a820f3f3153ad(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 8u32);
	let t2: R<1> = R([t1[0]]);
	x2 = x0 + cat_w(t2, Z1);
	let t3 = addrs_w(x2, live);
	x3 = 0u32;
	let t4 = x0 + splat64(12u64);
	x4 = lda_u32(t4, live);
	let mut t5 = live;
	loop {
		let t6 = splat(x3);
		let t7: R<1> = R([vcltq_u32(t6[0], x4[0])]);
		t5 = R([vandq_u32(t5[0], t7[0])]);
		if !any(&t5) { break; }
		let t8 = x2 + splat64(x3.wrapping_mul(200u32) as u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((x3.wrapping_mul(200u32) as u64) as u64 as usize));
		let t10 = t8 + splat64(0u64);
		let t11: [usize; 8] = core::array::from_fn(|j| t9[j].wrapping_add(0u64 as u64 as usize));
		let t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
		let t13: R<1> = R([vceqq_u32(t12[0], x1[0])]);
		let t14: R<1> = R([vandq_u32(t5[0], t13[0])]);
		{
			let t15 = x2 + splat64(x3.wrapping_mul(200u32) as u64);
			let t16: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((x3.wrapping_mul(200u32) as u64) as u64 as usize));
			res = R(core::array::from_fn(|r| vbslq_u32(t14[0], t15[r], res[r])));
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t17: R<1> = R([vandq_u32(t5[0], live[0])]);
		let t18 = x3;
		x3 = x3.wrapping_add(1u32);
		t5 = R([vandq_u32(t5[0], live[0])]);
	}
	if any(&live) {
		let t19 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t19[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `po_search`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i041e16288cb18ba3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: *const u8, x4: R<1>, x5: *const u8) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x29: u32 = 0;
	let mut x43: u32 = 0;
	let [mut x6, mut x8, mut x13, mut x14, mut x15, mut x19, mut x20, mut x22, mut x24, mut x25, mut x27, mut x28, mut x33, mut x34, mut x35, mut x36, mut x37, mut x39, mut x40, mut x41, mut x42] = [Z1; 21];
	let [mut x10, mut x11, mut x12, mut x16, mut x17, mut x18, mut x30, mut x31, mut x32, mut x38] = [Z2; 10];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x6 = t0;
	x7 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t3, 64);
		let t5 = splat(x7);
		let t6: R<1> = R([vcltq_u32(t5[0], t4[0])]);
		t1 = R([vandq_u32(t1[0], t6[0])]);
		if !any(&t1) { break; }
		let mut t7 = Z1;
		let t8 = shr64(x2, (x7 as u64) as u32);
		let t9 = splat(1u32);
		let t10: R<1> = R([vandq_u32(t8[0], t9[0])]);
		let t11 = ne64(cat_w(t10, Z1), splat64(0u64));
		let t12: R<1> = R([vbicq_u32(t1[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14 = splat(x7);
			let t15 = i793cd9baa85daf21(l, lid0, t12, x0, x1b, x1i, t14);
			let t16: R<1> = R([vmvnq_u32(t15[0])]);
			t13 = R([vbslq_u32(t12[0], t16[0], t13[0])]);
		}
		let t17: R<1> = R([vandq_u32(t1[0], t13[0])]);
		if any(&t17) {
			t7 = R([vorrq_u32(t7[0], t17[0])]);
		}
		let t18: R<1> = R([vbicq_u32(vandq_u32(t1[0], live[0]), t7[0])]);
		if any(&t18) {
			let t19 = splat(12u32);
			let t20: R<1> = R([vceqq_u32(x6[0], t19[0])]);
			let t21: R<1> = R([vandq_u32(t18[0], t20[0])]);
			{
				let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t21[0], t22[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			let t23: R<1> = R([vbicq_u32(vandq_u32(t18[0], live[0]), t7[0])]);
			if any(&t23) {
				let t24 = splat(114688u32);
				let t25: R<1> = R([vaddq_u32(x4[0], t24[0])]);
				let t26: R<1> = R([vaddq_u32(t25[0], x6[0])]);
				let t27 = splat((x7 as u8) as u32);
				let t28 = words1(t26);
				stj_u8(t23, t27, |j| (x3 as *mut u8).add(t28[j] as usize * 1));
				let t29 = x6;
				x6 = R([vsubq_u32(x6[0], t23[0])]);
			}
		}
		let t30: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t31 = x7;
		x7 = x7.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t32 = splat(2u32);
		let t33: R<1> = R([vcltq_u32(x6[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		{
			let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t34[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t36 = splat(1u32);
			x8 = R([vshlq_u32(t36[0], vreinterpretq_s32_u32(vandq_u32(x6[0], vdupq_n_u32(31))))]);
			x9 = 0u32;
			let mut t37 = live;
			loop {
				let t38 = splat(x9);
				let t39: R<1> = R([vcltq_u32(t38[0], x8[0])]);
				t37 = R([vandq_u32(t37[0], t39[0])]);
				if !any(&t37) { break; }
				let t40 = splat(24u32.wrapping_mul(x9));
				let t41: R<1> = R([vaddq_u32(x4[0], t40[0])]);
				let t42 = splat64(18446744073709551615u64);
				let t43 = words1(t41);
				stj_u64(t37, t42, |j| (x3 as *mut u8).add(t43[j] as usize * 1));
				let t44: R<1> = R([vandq_u32(t37[0], live[0])]);
				let t45 = x9;
				x9 = x9.wrapping_add(1u32);
			}
			x10 = x2;
			let t46 = splat64(0u64);
			x11 = t46;
			x12 = splat64(65536u64);
			let t47 = ie991e15dbd27680c(l, lid0, live, x0, x1b, x1i, &mut x10, &mut x11, &mut x12);
			let t48: R<1> = R([vmvnq_u32(t47[0])]);
			let t49: R<1> = R([vandq_u32(live[0], t48[0])]);
			{
				let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t49[0], t50[0], res[0])]);
				live = R([vbicq_u32(live[0], t49[0])]);
			}
			if any(&live) {
				let t51: R<1>;
				let t52 = bits(&live);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let t55 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
					let mut t56 = [0u32; 8];
					let mut t57 = t52;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = i9768bd297959f993(l, lid0, splat(u32::MAX), x3, t53[j], t54[j], (t55[8 + j] as u64) << 32 | t55[j] as u64);
						t56[j] = t58;
					}
					t51 = core::mem::transmute::<[u32; 8], R<1>>(t56);
				} else {
					t51 = i3f46e71fc505f031(l, lid0, live, x3, x4, x6, x10);
				}
				x13 = t51;
				let t59 = splat(24u32);
				let t60: R<1> = R([vmulq_u32(t59[0], x13[0])]);
				let t61: R<1> = R([vaddq_u32(x4[0], t60[0])]);
				let t62 = words1(t61);
				stj_u64(live, x11, |j| (x3 as *mut u8).add(t62[j] as usize * 1));
				let t63: R<1> = R([vmulq_u32(t59[0], x13[0])]);
				let t64: R<1> = R([vaddq_u32(x4[0], t63[0])]);
				let t65 = splat(8u32);
				let t66: R<1> = R([vaddq_u32(t64[0], t65[0])]);
				let t67 = words1(t66);
				stj_u64(live, x12, |j| (x3 as *mut u8).add(t67[j] as usize * 1));
				let t68: R<1> = R([vmulq_u32(t59[0], x13[0])]);
				let t69: R<1> = R([vaddq_u32(x4[0], t68[0])]);
				let t70 = splat(16u32);
				let t71: R<1> = R([vaddq_u32(t69[0], t70[0])]);
				let t72 = words1(t71);
				stj_u64(live, x10, |j| (x3 as *mut u8).add(t72[j] as usize * 1));
				let t73 = splat(98304u32);
				let t74: R<1> = R([vaddq_u32(x4[0], t73[0])]);
				let t75 = splat(4u32);
				let t76: R<1> = R([vmulq_u32(t75[0], x13[0])]);
				let t77: R<1> = R([vaddq_u32(t74[0], t76[0])]);
				let t78 = splat(4294967295u32);
				let t79 = words1(t77);
				stj_u32(live, t78, |j| (x3 as *mut u8).add(t79[j] as usize * 1));
				x14 = R([vbslq_u32(live[0], x13[0], x14[0])]);
				let mut t80 = live;
				loop {
					let t81: R<1> = R([vcltq_u32(x14[0], x8[0])]);
					t80 = R([vandq_u32(t80[0], t81[0])]);
					if !any(&t80) { break; }
					let mut t82 = Z1;
					let t83: R<1> = R([vmulq_u32(t59[0], x14[0])]);
					x15 = R([vaddq_u32(x4[0], t83[0])]);
					let t84 = ix_on(t80, x15);
					x16 = ld_u64(x3 as *const u8, t84, 1);
					let t85 = eq64(x16, splat64(18446744073709551615u64));
					let t86: R<1> = R([vandq_u32(t80[0], t85[0])]);
					if any(&t86) {
						t82 = R([vorrq_u32(t82[0], t86[0])]);
					}
					let t87: R<1> = R([vbicq_u32(vandq_u32(t80[0], live[0]), t82[0])]);
					if any(&t87) {
						let t88: R<1> = R([vaddq_u32(x15[0], t65[0])]);
						let t89 = ix_on(t87, t88);
						x17 = ld_u64(x3 as *const u8, t89, 1);
						let t90: R<1> = R([vaddq_u32(x15[0], t70[0])]);
						let t91 = ix_on(t87, t90);
						x18 = ld_u64(x3 as *const u8, t91, 1);
						x19 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x21 = 0u32;
						let mut t92 = t87;
						loop {
							let t93 = splat(x21);
							let t94: R<1> = R([vcltq_u32(t93[0], x6[0])]);
							t92 = R([vandq_u32(t92[0], t94[0])]);
							if !any(&t92) { break; }
							let t95 = splat(114688u32);
							let t96: R<1> = R([vaddq_u32(x4[0], t95[0])]);
							let t97 = splat(x21);
							let t98: R<1> = R([vaddq_u32(t96[0], t97[0])]);
							let t99 = ix_on(t92, t98);
							x22 = ld_u8(x3 as *const u8, t99, 1);
							let t100: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x21 & 31) as i32)))]);
							let t101: R<1> = R([vandq_u32(t100[0], t36[0])]);
							let t102: R<1> = R([vceqq_u32(t101[0], t0[0])]);
							let t103: R<1> = R([x22[0]]);
							let t104 = shrv64(x18, t103);
							let t105: R<1> = R([vandq_u32(t104[0], t36[0])]);
							let t106 = eq64(cat_w(t105, Z1), splat64(0u64));
							let t107: R<1> = R([vandq_u32(t102[0], t106[0])]);
							let t108: R<1> = R([vandq_u32(t92[0], t107[0])]);
							let mut t109: R<1> = t107;
							if any(&t108) {
								let t110 = i324ec7b4cea8cd88(l, lid0, t108, x0, x1b, x1i, x22, x18);
								t109 = R([vbslq_u32(t108[0], t110[0], t109[0])]);
							}
							let t111: R<1> = R([vandq_u32(t92[0], t109[0])]);
							{
								let t112 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x19 = R([vbslq_u32(t111[0], t112[0], x19[0])]);
							}
							let t113: R<1> = R([vandq_u32(t92[0], live[0])]);
							let t114 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						x23 = 0u32;
						let mut t115 = t87;
						loop {
							let t116 = splat(x23);
							let t117: R<1> = R([vcltq_u32(t116[0], x6[0])]);
							t115 = R([vandq_u32(t115[0], t117[0])]);
							if !any(&t115) { break; }
							let mut t118 = Z1;
							let t119 = splat(114688u32);
							let t120: R<1> = R([vaddq_u32(x4[0], t119[0])]);
							let t121 = splat(x23);
							let t122: R<1> = R([vaddq_u32(t120[0], t121[0])]);
							let t123 = ix_on(t115, t122);
							x24 = ld_u8(x3 as *const u8, t123, 1);
							let t124: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x23 & 31) as i32)))]);
							let t125: R<1> = R([vandq_u32(t124[0], t36[0])]);
							let t126: R<1> = R([vcneq_u32(t125[0], t0[0])]);
							let t127: R<1> = R([x24[0]]);
							let t128 = shrv64(x18, t127);
							let t129: R<1> = R([vandq_u32(t128[0], t36[0])]);
							let t130 = ne64(cat_w(t129, Z1), splat64(0u64));
							let t131: R<1> = R([vorrq_u32(t126[0], t130[0])]);
							let t132: R<1> = R([vandq_u32(t115[0], t131[0])]);
							if any(&t132) {
								t118 = R([vorrq_u32(t118[0], t132[0])]);
							}
							let t133: R<1> = R([vbicq_u32(vandq_u32(t115[0], live[0]), t118[0])]);
							if any(&t133) {
								let t134: R<1> = R([vandq_u32(t133[0], x19[0])]);
								let mut t135: R<1> = x19;
								if any(&t134) {
									let t136 = i324ec7b4cea8cd88(l, lid0, t134, x0, x1b, x1i, x24, x18);
									let t137: R<1> = R([vmvnq_u32(t136[0])]);
									t135 = R([vbslq_u32(t134[0], t137[0], t135[0])]);
								}
								let t138: R<1> = R([vandq_u32(t133[0], t135[0])]);
								if any(&t138) {
									t118 = R([vorrq_u32(t118[0], t138[0])]);
								}
								let t139: R<1> = R([vbicq_u32(vandq_u32(t133[0], live[0]), t118[0])]);
								if any(&t139) {
									let t140 = i497e1f09730e1820(l, lid0, t139, x0, x1b, x1i, x24, x18, &mut x25);
									let t141: R<1> = R([vcneq_u32(t140[0], t0[0])]);
									let t142: R<1> = R([vandq_u32(t139[0], t141[0])]);
									{
										let t143 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
										x20 = R([vbslq_u32(t142[0], t143[0], x20[0])]);
									}
								}
							}
							let t144: R<1> = R([vandq_u32(t115[0], live[0])]);
							let t145 = x23;
							x23 = x23.wrapping_add(1u32);
						}
						x26 = 0u32;
						let mut t146 = t87;
						loop {
							let t147 = splat(x26);
							let t148: R<1> = R([vcltq_u32(t147[0], x6[0])]);
							t146 = R([vandq_u32(t146[0], t148[0])]);
							if !any(&t146) { break; }
							let mut t149 = Z1;
							let t150 = splat(114688u32);
							let t151: R<1> = R([vaddq_u32(x4[0], t150[0])]);
							let t152 = splat(x26);
							let t153: R<1> = R([vaddq_u32(t151[0], t152[0])]);
							let t154 = ix_on(t146, t153);
							x27 = ld_u8(x3 as *const u8, t154, 1);
							let t155: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x26 & 31) as i32)))]);
							let t156: R<1> = R([vandq_u32(t155[0], t36[0])]);
							let t157: R<1> = R([vcneq_u32(t156[0], t0[0])]);
							let t158: R<1> = R([x27[0]]);
							let t159 = shrv64(x18, t158);
							let t160: R<1> = R([vandq_u32(t159[0], t36[0])]);
							let t161 = ne64(cat_w(t160, Z1), splat64(0u64));
							let t162: R<1> = R([vorrq_u32(t157[0], t161[0])]);
							let t163: R<1> = R([vandq_u32(t146[0], t162[0])]);
							if any(&t163) {
								t149 = R([vorrq_u32(t149[0], t163[0])]);
							}
							let t164: R<1> = R([vbicq_u32(vandq_u32(t146[0], live[0]), t149[0])]);
							if any(&t164) {
								let t165: R<1> = R([vandq_u32(t164[0], x19[0])]);
								let mut t166: R<1> = x19;
								if any(&t165) {
									let t167 = i324ec7b4cea8cd88(l, lid0, t165, x0, x1b, x1i, x27, x18);
									let t168: R<1> = R([vmvnq_u32(t167[0])]);
									t166 = R([vbslq_u32(t165[0], t168[0], t166[0])]);
								}
								let t169: R<1> = R([vandq_u32(t164[0], t166[0])]);
								if any(&t169) {
									t149 = R([vorrq_u32(t149[0], t169[0])]);
								}
								let t170: R<1> = R([vbicq_u32(vandq_u32(t164[0], live[0]), t149[0])]);
								if any(&t170) {
									let t171: R<1> = R([vandq_u32(t170[0], x20[0])]);
									let mut t172: R<1> = x20;
									if any(&t171) {
										let t173 = i497e1f09730e1820(l, lid0, t171, x0, x1b, x1i, x27, x18, &mut x28);
										let t174: R<1> = R([vceqq_u32(t173[0], t0[0])]);
										t172 = R([vbslq_u32(t171[0], t174[0], t172[0])]);
									}
									let t175: R<1> = R([vandq_u32(t170[0], t172[0])]);
									if any(&t175) {
										t149 = R([vorrq_u32(t149[0], t175[0])]);
									}
									let t176: R<1> = R([vbicq_u32(vandq_u32(t170[0], live[0]), t149[0])]);
									if any(&t176) {
										let t177 = i720c80abf942cd0d(l, lid0, t176, x0, x1b, x1i, x27, x18);
										let t178 = iota(0u32);
										let t179 = ix_on(t176, t178);
										let t180 = ld_u32((t177.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t179, 48);
										let t181: R<1> = R([vceqq_u32(t180[0], t0[0])]);
										let t182: R<1> = R([vandq_u32(t176[0], t181[0])]);
										{
											let t183 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											res = R([vbslq_u32(t182[0], t183[0], res[0])]);
											live = R([vbicq_u32(live[0], t182[0])]);
										}
										let t184: R<1> = R([vbicq_u32(vandq_u32(t176[0], live[0]), t149[0])]);
										if any(&t184) {
											let t185: R<2>;
											let t186 = bits(&t184);
											if t186.count_ones() <= 2 {
												let t187 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
												let t188 = core::mem::transmute::<R<2>, [u32; 16]>(x17);
												let mut t189 = [0u32; 16];
												let mut t190 = t186;
												while t190 != 0 {
													let j = t190.trailing_zeros() as usize;
													t190 &= t190 - 1;
													let t191: *const u8 = ((t177.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
													let t192 = if970ca69a8884664(l, lid0, splat(u32::MAX), t191, (t187[8 + j] as u64) << 32 | t187[j] as u64, (t188[8 + j] as u64) << 32 | t188[j] as u64);
													let t193: u64 = t192;
													t189[j] = t193 as u32;
													t189[8 + j] = (t193 >> 32) as u32;
												}
												t185 = core::mem::transmute::<[u32; 16], R<2>>(t189);
											} else {
												t185 = i85081aa5721dca26(l, lid0, t184, t177.as_ptr() as *const u8, 0u32, x16, x17);
											}
											x30 = t185;
											let t194 = ix_on(t184, t178);
											let t195 = ld_u64((t177.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t194, 48);
											let t196: R<2>;
											let t197 = bits(&t184);
											if t197.count_ones() <= 2 {
												let t198 = core::mem::transmute::<R<2>, [u32; 16]>(x17);
												let t199 = core::mem::transmute::<R<2>, [u32; 16]>(t195);
												let mut t200 = [0u32; 16];
												let mut t201 = t197;
												while t201 != 0 {
													let j = t201.trailing_zeros() as usize;
													t201 &= t201 - 1;
													let t202 = ib808d7228f9513aa(l, lid0, splat(u32::MAX), (t198[8 + j] as u64) << 32 | t198[j] as u64, (t199[8 + j] as u64) << 32 | t199[j] as u64);
													let t203: u64 = t202;
													t200[j] = t203 as u32;
													t200[8 + j] = (t203 >> 32) as u32;
												}
												t196 = core::mem::transmute::<[u32; 16], R<2>>(t200);
											} else {
												t196 = i20b42e3bc53d17de(l, lid0, t184, x17, t195);
											}
											x31 = t196;
											let t204: R<1> = R([x27[0]]);
											let t205 = shlv64(splat64(1u64), t204);
											x32 = x18 | t205;
											let t206 = ie991e15dbd27680c(l, lid0, t184, x0, x1b, x1i, &mut x32, &mut x30, &mut x31);
											let t207: R<1> = R([vmvnq_u32(t206[0])]);
											let t208: R<1> = R([vandq_u32(t184[0], t207[0])]);
											{
												let t209 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												res = R([vbslq_u32(t208[0], t209[0], res[0])]);
												live = R([vbicq_u32(live[0], t208[0])]);
											}
											let t210: R<1> = R([vbicq_u32(vandq_u32(t184[0], live[0]), t149[0])]);
											if any(&t210) {
												let t211: R<1>;
												let t212 = bits(&t210);
												if t212.count_ones() <= 2 {
													let t213 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
													let t214 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
													let t215 = core::mem::transmute::<R<2>, [u32; 16]>(x32);
													let mut t216 = [0u32; 8];
													let mut t217 = t212;
													while t217 != 0 {
														let j = t217.trailing_zeros() as usize;
														t217 &= t217 - 1;
														let t218 = i9768bd297959f993(l, lid0, splat(u32::MAX), x3, t213[j], t214[j], (t215[8 + j] as u64) << 32 | t215[j] as u64);
														t216[j] = t218;
													}
													t211 = core::mem::transmute::<[u32; 8], R<1>>(t216);
												} else {
													t211 = i3f46e71fc505f031(l, lid0, t210, x3, x4, x6, x32);
												}
												x33 = t211;
												let t219: R<1> = R([vmulq_u32(t59[0], x33[0])]);
												x34 = R([vaddq_u32(x4[0], t219[0])]);
												let t220 = ix_on(t210, x34);
												let t221 = ld_u64(x3 as *const u8, t220, 1);
												let t222 = lt64(x30, t221);
												let t223: R<1> = R([vandq_u32(t210[0], t222[0])]);
												{
													let t224 = words1(x34);
													stj_u64(t223, x30, |j| (x3 as *mut u8).add(t224[j] as usize * 1));
													let t225: R<1> = R([vaddq_u32(x34[0], t65[0])]);
													let t226 = words1(t225);
													stj_u64(t223, x31, |j| (x3 as *mut u8).add(t226[j] as usize * 1));
													let t227: R<1> = R([vaddq_u32(x34[0], t70[0])]);
													let t228 = words1(t227);
													stj_u64(t223, x32, |j| (x3 as *mut u8).add(t228[j] as usize * 1));
													let t229 = splat(x26.wrapping_shl(16u32 as u32));
													let t230: R<1> = R([vorrq_u32(x14[0], t229[0])]);
													let t231: R<1> = R([vaddq_u32(x4[0], t73[0])]);
													let t232: R<1> = R([vmulq_u32(t75[0], x33[0])]);
													let t233: R<1> = R([vaddq_u32(t231[0], t232[0])]);
													let t234 = words1(t233);
													stj_u32(t223, t230, |j| (x3 as *mut u8).add(t234[j] as usize * 1));
												}
											}
										}
									}
								}
							}
							let t235: R<1> = R([vandq_u32(t146[0], live[0])]);
							let t236 = x26;
							x26 = x26.wrapping_add(1u32);
							t146 = R([vandq_u32(t146[0], live[0])]);
						}
					}
					let t237: R<1> = R([vandq_u32(t80[0], live[0])]);
					let t238 = x14;
					x14 = R([vsubq_u32(x14[0], t237[0])]);
					t80 = R([vandq_u32(t80[0], live[0])]);
				}
				if any(&live) {
					x35 = R([vsubq_u32(x8[0], t36[0])]);
					let t239: R<1> = R([vmulq_u32(t59[0], x35[0])]);
					let t240: R<1> = R([vaddq_u32(x4[0], t239[0])]);
					let t241 = ix_on(live, t240);
					let t242 = ld_u64(x3 as *const u8, t241, 1);
					let t243 = eq64(t242, splat64(18446744073709551615u64));
					let t244: R<1> = R([vandq_u32(live[0], t243[0])]);
					{
						let t245 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t244[0], t245[0], res[0])]);
						live = R([vbicq_u32(live[0], t244[0])]);
					}
					if any(&live) {
						x36 = R([vbslq_u32(live[0], t0[0], x36[0])]);
						x37 = R([vbslq_u32(live[0], x35[0], x37[0])]);
						let mut t246 = live;
						loop {
							let t247 = bits(&t246);
							if t247.count_ones() <= 2 {
								let mut t248 = t247;
								while t248 != 0 {
									let j = t248.trailing_zeros() as usize;
									t248 &= t248 - 1;
									let t249 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let mut x4_j: u32 = t249[j];
									let t250 = core::mem::transmute::<R<1>, [u32; 8]>(x36);
									let mut x36_j: u32 = t250[j];
									let t251 = core::mem::transmute::<R<1>, [u32; 8]>(x37);
									let mut x37_j: u32 = t251[j];
									loop {
										if !((x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x37_j)) as u64) as usize) as *const u32).read_unaligned() != 4294967295u32) { break; }
										let t252 = x36_j;
										x36_j = x36_j.wrapping_add(1u32);
										x37_j = (x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x37_j)) as u64) as usize) as *const u32).read_unaligned() & 65535u32;
									}
									let mut t253 = words1(x36);
									t253[j] = x36_j as u32;
									x36 = regs1(t253);
									let mut t254 = words1(x37);
									t254[j] = x37_j as u32;
									x37 = regs1(t254);
								}
								break;
							}
							let t255: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t256: R<1> = R([vmulq_u32(t75[0], x37[0])]);
							let t257: R<1> = R([vaddq_u32(t255[0], t256[0])]);
							let t258 = ix_on(t246, t257);
							let t259 = ld_u32(x3 as *const u8, t258, 1);
							let t260: R<1> = R([vcneq_u32(t259[0], t78[0])]);
							t246 = R([vandq_u32(t246[0], t260[0])]);
							if !any(&t246) { break; }
							let t261 = x36;
							x36 = R([vsubq_u32(x36[0], t246[0])]);
							let t262: R<1> = R([vandq_u32(t246[0], live[0])]);
							if any(&t262) {
								let t263: R<1> = R([vaddq_u32(x4[0], t73[0])]);
								let t264: R<1> = R([vmulq_u32(t75[0], x37[0])]);
								let t265: R<1> = R([vaddq_u32(t263[0], t264[0])]);
								let t266 = ix_on(t262, t265);
								let t267 = ld_u32(x3 as *const u8, t266, 1);
								let t268 = splat(65535u32);
								x37 = R([vandq_u32(t267[0], t268[0])]);
							}
						}
						x38 = R(core::array::from_fn(|r| vbslq_u32(live[0], t46[r], x38[r])));
						x39 = R([vbslq_u32(live[0], x36[0], x39[0])]);
						x40 = R([vbslq_u32(live[0], x35[0], x40[0])]);
						let mut t269 = live;
						loop {
							let t270: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t271: R<1> = R([vmulq_u32(t75[0], x40[0])]);
							let t272: R<1> = R([vaddq_u32(t270[0], t271[0])]);
							let t273 = ix_on(t269, t272);
							let t274 = ld_u32(x3 as *const u8, t273, 1);
							let t275: R<1> = R([vcneq_u32(t274[0], t78[0])]);
							t269 = R([vandq_u32(t269[0], t275[0])]);
							if !any(&t269) { break; }
							let t276 = splat(114688u32);
							let t277: R<1> = R([vaddq_u32(x4[0], t276[0])]);
							let t278: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t279: R<1> = R([vmulq_u32(t75[0], x40[0])]);
							let t280: R<1> = R([vaddq_u32(t278[0], t279[0])]);
							let t281 = ix_on(t269, t280);
							let t282 = ld_u32(x3 as *const u8, t281, 1);
							let t283: R<1> = R([vshlq_u32(t282[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
							let t284: R<1> = R([vaddq_u32(t277[0], t283[0])]);
							let t285 = ix_on(t269, t284);
							x41 = ld_u8(x3 as *const u8, t285, 1);
							let t286: R<1> = R([vsubq_u32(x39[0], t36[0])]);
							let t287 = x39;
							x39 = t286;
							let t288: R<1> = R([vandq_u32(x41[0], vdupq_n_u32(255))]);
							let t289 = iota(x1i);
							let t290 = ix_on(t269, t289);
							let t291 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t290, 64);
							let t292: R<1> = R([vaddq_u32(t291[0], t59[0])]);
							let t293: R<1> = R([vaddq_u32(t292[0], x39[0])]);
							let t294 = words1(t293);
							stj_u8(t269, t288, |j| (x5 as *mut u8).add(t294[j] as usize * 1));
							let t295: R<1> = R([x41[0]]);
							let t296 = shlv64(splat64(1u64), t295);
							let t297 = x38 | t296;
							x38 = R(core::array::from_fn(|r| vbslq_u32(t269[0], t297[r], x38[r])));
							let t298: R<1> = R([vandq_u32(t269[0], live[0])]);
							if any(&t298) {
								let t299: R<1> = R([vaddq_u32(x4[0], t73[0])]);
								let t300: R<1> = R([vmulq_u32(t75[0], x40[0])]);
								let t301: R<1> = R([vaddq_u32(t299[0], t300[0])]);
								let t302 = ix_on(t298, t301);
								let t303 = ld_u32(x3 as *const u8, t302, 1);
								let t304 = splat(65535u32);
								x40 = R([vandq_u32(t303[0], t304[0])]);
							}
						}
						x42 = R([vbslq_u32(live[0], x36[0], x42[0])]);
						x43 = 0u32;
						loop {
							if !(x43 < 64u32) { break; }
							let t305 = shr64(x38, (x43 as u64) as u32);
							let t306: R<1> = R([vandq_u32(t305[0], t36[0])]);
							let t307 = eq64(cat_w(t306, Z1), splat64(0u64));
							let t308: R<1> = R([vandq_u32(live[0], t307[0])]);
							if any(&t308) {
								let t309 = iota(x1i);
								let t310 = ix_on(t308, t309);
								let t311 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t310, 64);
								let t312: R<1> = R([vaddq_u32(t311[0], t59[0])]);
								let t313: R<1> = R([vaddq_u32(t312[0], x42[0])]);
								let t314 = splat((x43 as u8) as u32);
								let t315 = words1(t313);
								stj_u8(t308, t314, |j| (x5 as *mut u8).add(t315[j] as usize * 1));
								let t316 = x42;
								x42 = R([vsubq_u32(x42[0], t308[0])]);
							}
							let t317 = x43;
							x43 = x43.wrapping_add(1u32);
						}
						let t318 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(live[0], t318[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `runs_net`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04388703f7e34912(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i115fef5e94801565(l, lid0, live, x0, x1);
	res = icf1759c879d72208(l, lid0, live, x0, t0);
	return res;
}

