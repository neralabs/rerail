//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `chains_aggs_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4869ce55c2c545d5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i3ad4b05cecfc6649(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3ad4b05cecfc6649(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i486a797b39b7cce7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut R<2>) -> R<1> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z1; 5];
	let [mut x6, mut x7, mut x3_0] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ib8c1577fa9db923f(l, lid0, live, x0, x1);
	let t1 = splat(44u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i48a411dc0a9644e7(l, lid0, live, x0, x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t12: R<1> = R([x4[0]]);
		let t13 = x3_0 + cat_w(t12, Z1);
		let t14 = lda_u8(t13, live);
		let t15 = splat(45i32 as u32);
		let t16: R<1> = R([vceqq_u32(t14[0], t15[0])]);
		x5 = R([vandq_u32(t11[0], t16[0])]);
		let t17: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t18: R<1> = R([x4[0]]);
		let t19 = x3_0 + cat_w(t18, Z1);
		let t20 = lda_u8(t19, live);
		let t21: R<1> = R([vceqq_u32(t20[0], t15[0])]);
		let t22: R<1> = R([x4[0]]);
		let t23 = x3_0 + cat_w(t22, Z1);
		let t24 = lda_u8(t23, live);
		let t25 = splat(43i32 as u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vorrq_u32(t21[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t17[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
		{
			let t30 = x4;
			x4 = R([vsubq_u32(x4[0], t29[0])]);
		}
		let t31: R<1> = R([vceqq_u32(x4[0], x3_12[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t32[0], t33[0], res[0])]);
			live = R([vbicq_u32(live[0], t32[0])]);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = Z2;
			let t35: R<1> = R([vandq_u32(live[0], x5[0])]);
			let t36: R<1> = R([vbicq_u32(live[0], x5[0])]);
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t37[r], t34[r])));
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t34[r])));
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				let t40: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41: R<1> = R([x4[0]]);
				let t42 = x3_0 + cat_w(t41, Z1);
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = R([vsubq_u32(t43[0], t44[0])]);
				let t45 = splat(9u32);
				let t46: R<1> = R([vcgtq_u32(x8[0], t45[0])]);
				let t47: R<1> = R([x8[0]]);
				let t48 = x7 - cat_w(t47, Z1);
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[1]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				for j in 0..8 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: R<1> = R([vld1q_u32(t50xl.as_ptr().add(0))]);
				let t52: R<1> = R([vld1q_u32(t50xh.as_ptr().add(0))]);
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55: R<1> = R([vorrq_u32(t46[0], t54[0])]);
				let t56: R<1> = R([vandq_u32(t39[0], t55[0])]);
				{
					let t57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t56[0], t57[0], res[0])]);
					live = R([vbicq_u32(live[0], t56[0])]);
				}
				let t58: R<1> = R([vandq_u32(t39[0], live[0])]);
				if any(&t58) {
					let t59 = x6 * splat64(10u64);
					let t60: R<1> = R([x8[0]]);
					let t61 = t59 + cat_w(t60, Z1);
					x6 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t61[r], x6[r])));
				}
				let t62: R<1> = R([vandq_u32(t39[0], live[0])]);
				let t63 = splat(1u32);
				let t64: R<1> = R([vaddq_u32(x4[0], t63[0])]);
				let t65 = x4;
				x4 = t64;
				t39 = R([vandq_u32(t39[0], live[0])]);
			}
			if any(&live) {
				let mut t66 = Z2;
				let t67: R<1> = R([vandq_u32(live[0], x5[0])]);
				let t68: R<1> = R([vbicq_u32(live[0], x5[0])]);
				{
					let t69 = splat64(0u64) - x6;
					t66 = R(core::array::from_fn(|r| vbslq_u32(t67[0], t69[r], t66[r])));
				}
				{
					t66 = R(core::array::from_fn(|r| vbslq_u32(t68[0], x6[r], t66[r])));
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t66[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
				let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t70[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `px_insert`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48841945a05f40a5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	x5 = 0u32;
	let t0 = i6014be497089977a(l, lid0, live, x1);
	let t1: R<1> = R([t0[0]]);
	let t2 = x0 + cat_w(t1, Z1);
	x6 = lda_u32(t2, live);
	let mut t3 = live;
	loop {
		let t4 = splat(x5);
		let t5: R<1> = R([vcltq_u32(t4[0], x6[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7: R<1>;
		let t8 = bits(&t3);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], x5, 0u32);
				t11[j] = t13;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			let t14 = splat(x5);
			t7 = i7eaadaf05cc83777(l, lid0, t3, x0, x1, t14, 0u32);
		}
		let t15: R<1> = R([vcneq_u32(t7[0], x2[0])]);
		let t16: R<1> = R([vandq_u32(t3[0], t15[0])]);
		if any(&t16) {
			t6 = R([vorrq_u32(t6[0], t16[0])]);
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t17) {
			let t18: R<1>;
			let t19 = bits(&t17);
			if t19.count_ones() <= 2 {
				let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t22 = [0u32; 8];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], x5, 1u32);
					t22[j] = t24;
				}
				t18 = core::mem::transmute::<[u32; 8], R<1>>(t22);
			} else {
				let t25 = splat(x5);
				t18 = i7eaadaf05cc83777(l, lid0, t17, x0, x1, t25, 1u32);
			}
			x7 = t18;
			let t26: R<1>;
			let t27 = bits(&t17);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t30 = [0u32; 8];
				let mut t31 = t27;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], x5, 2u32);
					t30[j] = t32;
				}
				t26 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			} else {
				let t33 = splat(x5);
				t26 = i7eaadaf05cc83777(l, lid0, t17, x0, x1, t33, 2u32);
			}
			x8 = t26;
			let t34: R<1>;
			let t35 = bits(&t17);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t37 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t38 = [0u32; 8];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8, t37[j], x5, 3u32);
					t38[j] = t40;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				let t41 = splat(x5);
				t34 = i7eaadaf05cc83777(l, lid0, t17, x0, x1, t41, 3u32);
			}
			let t42: R<1>;
			let t43 = bits(&t17);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t48 = [0u32; 8];
				let mut t49 = t43;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ifa8853ba4c459586(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], t46[j], t47[j]);
					t48[j] = t50;
				}
				t42 = core::mem::transmute::<[u32; 8], R<1>>(t48);
			} else {
				t42 = i86ffbeee3bdf5b02(l, lid0, t17, x3, x4, x2, x7);
			}
			let t51 = splat(1u32);
			let t52: R<1> = R([vsubq_u32(x8[0], t51[0])]);
			let t53: R<1> = R([vandq_u32(t42[0], t52[0])]);
			let t54 = splat(536870911u32);
			let t55: R<1> = R([vandq_u32(t53[0], t54[0])]);
			let t56 = splat(4u32);
			let t57: R<1> = R([vmulq_u32(t56[0], t55[0])]);
			x9 = R([vaddq_u32(t34[0], t57[0])]);
			let t58: R<1> = R([x9[0]]);
			let t59 = x0 + cat_w(t58, Z1);
			let t60: R<1> = R([vaddq_u32(x4[0], t51[0])]);
			x10 = ie38ad06321b9039b(l, lid0, t17, t59, t60);
			let t61: R<1>;
			let t62 = bits(&t17);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t65 = [0u32; 8];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], x5, 4u32);
					t65[j] = t67;
				}
				t61 = core::mem::transmute::<[u32; 8], R<1>>(t65);
			} else {
				let t68 = splat(x5);
				t61 = i7eaadaf05cc83777(l, lid0, t17, x0, x1, t68, 4u32);
			}
			let t69: R<1> = R([vmulq_u32(t56[0], x4[0])]);
			let t70: R<1> = R([vaddq_u32(t61[0], t69[0])]);
			let t71: R<1> = R([t70[0]]);
			let t72 = x0 + cat_w(t71, Z1);
			sta_u32(t72, t17, x10);
		}
		let t73: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t74 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `sk_share`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i488fb76ad6429a6c(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) > (40u32)) {
		t0 = 0u64;
	} else {
		t0 = 1u64.wrapping_shl((40u32.wrapping_sub(x0) as u64) as u32);
	}
	res = t0;
	return res;
}

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48a411dc0a9644e7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 24]; 8] {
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
	x2_8 = i4ce8cec11fe88405(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(40u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(40u64 as u64 as usize));
	x2_12 = i1144b816ec9d5567(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `cd_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48d9789a765007c4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(320u64);
	res = lda_u32(t0, live);
	return res;
}

/// `atom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i491930a5d542dba6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 56);
	let t3 = Z1;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i832571e07e236597(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6: R<1> = R([vcneq_u32(t5[0], t3[0])]);
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vcneq_u32(x5[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		t4 = R([vandq_u32(t4[0], t9[0])]);
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12: R<1> = R([vcltq_u32(t11[0], x5[0])]);
			t10 = R([vandq_u32(t10[0], t12[0])]);
			if !any(&t10) { break; }
			let t13: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t14 = splat(255u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t17 = splat(8u32);
			let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
			let t19: R<1> = R([t15[0]]);
			let t20: R<1> = R([t18[0]]);
			let t21 = shlv64(cat_w(t19, Z1), t20);
			let t22 = x2 | t21;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t22[r], x2[r])));
			let t23: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t24 = splat(7u32);
			let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t10[0], t25[0])]);
			{
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let mut t31 = [0u32; 16];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t29[8 + j] as u64) << 32 | t29[j] as u64, (t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[8 + j] = (t34 >> 32) as u32;
					}
					t27 = core::mem::transmute::<[u32; 16], R<2>>(t31);
				} else {
					t27 = i611fd4470fc4c518(l, lid0, t26, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t27[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t0[r], x2[r])));
			}
			let t35: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = R([vsubq_u32(x6[0], t35[0])]);
		}
	}
	let t38: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
	let t39: R<1> = R([vcneq_u32(t38[0], t3[0])]);
	let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t41: R<2>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t44 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t43[8 + j] as u64) << 32 | t43[j] as u64, (t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 16], R<2>>(t45);
		} else {
			t41 = i611fd4470fc4c518(l, lid0, t40, x1, x2);
		}
		x1 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t41[r], x1[r])));
	}
	let t49 = cat_w(lo(x6), Z1);
	res = i611fd4470fc4c518(l, lid0, live, x1, t49);
	return res;
}

/// `sk_end_few`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4923f20d84116f98(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & splat64((!4096i64.wrapping_sub(1i64)) as u64);
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = ib7c24f594b631e17(l, lid0, live, x1);
	x6 = ib7c24f594b631e17(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let t0 = ge64s(splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x3);
		let t1: R<1> = R([vandq_u32(x5[0], t0[0])]);
		let t2 = splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
		let t3 = lt64s(t2, splat64(4096i64 as u64));
		x5 = R([vandq_u32(t1[0], t3[0])]);
		let t4: R<1> = R([vandq_u32(live[0], x6[0])]);
		let mut t5: R<1> = x6;
		if any(&t4) {
			let t6: R<1>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t11 = i0811a12302195364(l, lid0, splat(u32::MAX), t10);
					t8[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
			} else {
				let t12: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t13 = i0811a12302195364(l, lid0, t4, t12);
				t6 = splat(if t13 { u32::MAX } else { 0 });
			}
			t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
		}
		x6 = t5;
		let t14 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t15: R<1> = R([vandq_u32(live[0], x5[0])]);
	if any(&t15) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			if any(&t15) { (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32); }
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
		let t18 = bits(&t15);
		if t18 != 0 { let j = 31 - t18.leading_zeros() as usize; (x0.wrapping_add(24usize) as *mut i64).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64); }
		if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64); }
		if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64); }
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t19: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t19 = 1u32;
			} else {
				t19 = 0u32;
			}
			if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t19 as u64)); }
			let t20 = splat64((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
			let t21: R<1> = R([t20[0]]);
			let t22 = splat((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			let t23 = words1(t21);
			stj_u32(t15, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
			if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64))); }
			let t24 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t25: R<1>;
		let t26 = bits(&t15);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i6872a027d986fbe8(l, lid0, splat(u32::MAX), x0, ((t27[8 + j] as u64) << 32 | t27[j] as u64) as i64, x2);
				t28[j] = if t30 { u32::MAX } else { 0 };
			}
			t25 = core::mem::transmute::<[u32; 8], R<1>>(t28);
		} else {
			t25 = i100fd5a2e5555371(l, lid0, t15, x0, x1, x2);
		}
		if any(&t15) { (x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64); }
		if any(&t15) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64); }
	}
	let t31: R<1> = R([vbicq_u32(live[0], x5[0])]);
	if any(&t31) {
		let t32: R<1> = R([vandq_u32(t31[0], x6[0])]);
		if any(&t32) {
			let t33 = bits(&t32);
			if t33.count_ones() <= 2 {
				let mut t34 = t33;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					i81cd153d6211179d(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i81cd153d6211179d(l, lid0, t32, x0);
			}
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t35 = bits(&t32);
				if t35.count_ones() <= 2 {
					let mut t36 = t35;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t38: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i35b2ba8b658743f1(l, lid0, splat(u32::MAX), x0, t37, t38);
					}
				} else {
					let t39: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t40: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i35b2ba8b658743f1(l, lid0, t32, x0, t39, t40);
				}
				let t41 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t42: R<1>;
			let t43 = bits(&t32);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t45 = [0u32; 8];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = id4f92de0a7d7b1fd(l, lid0, splat(u32::MAX), x0, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, x2);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t42 = core::mem::transmute::<[u32; 8], R<1>>(t45);
			} else {
				t42 = i01c8bcdbaa983924(l, lid0, t32, x0, x1, x2);
			}
		}
		let t48: R<1> = R([vbicq_u32(t31[0], x6[0])]);
		if any(&t48) {
			let t49 = bits(&t48);
			if t49.count_ones() <= 2 {
				let mut t50 = t49;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					i799eab891560be4c(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i799eab891560be4c(l, lid0, t48, x0);
			}
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let mut t52 = t51;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t54: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, t53, t54);
					}
				} else {
					let t55: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t56: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i5762d2261d77eb42(l, lid0, t48, x0, t55, t56);
				}
				let t57 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t58 = bits(&t48);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64, x2);
				}
			} else {
				i14f3a14b315b983d(l, lid0, t48, x0, x1, x2);
			}
			let t61 = bits(&t48);
			if t61.count_ones() <= 2 {
				let mut t62 = t61;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					id69a61805849c379(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				id69a61805849c379(l, lid0, t48, x0);
			}
		}
	}
}

/// `ukl_sg_min_native`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4932fbab06ffa229(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x0);
	let mut t2: u32 = u32::MAX;
	for j in 0..8 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.min(x); } }
	res = t2 as u32;
	return res;
}

/// `row_blob`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4936331689d024a7(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: R<1>, x4: u32, x5: &mut [R<1>; 3]) -> R<1> {
	let mut x6: [R<2>; 4] = [Z2; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat64(x2 as usize as u64);
		let t1 = splat(x4.wrapping_add(x7));
		let t2 = ida10d64194e4ab8c(l, lid0, live, t0, x3, t1);
		let t3 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t3] = R(core::array::from_fn(|r| vbslq_u32(live[0], t2[r], x6[t3][r])));
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t5 = splat64(arg0 as usize as u64);
	let t6 = splat(x1);
	res = ic274fbf89c80876c(l, lid0, live, t5, t6, &mut x6, &mut (*x5));
	return res;
}

/// `ix_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4946f0cb5c58bb96(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x8, mut x9, mut x11, mut x14, mut x15] = [Z1; 8];
	let [mut x6, mut x7, mut x12, mut x13] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t1, 120);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t3x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t3x.as_ptr().add(0))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t4, 120);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(8 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(8 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t7: R<1> = R([vcneq_u32(x3[0], x4[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9: R<1> = R([vcltq_u32(x3[0], x4[0])]);
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t10, 120);
		let t12: R<1> = R([vcgeq_u32(x3[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		if any(&t13) {
			let t14 = ix_on(t13, t0);
			let t15 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t14, 120);
			let t16 = ix_on(t13, t0);
			let t17 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t16, 120);
			let t18: R<1> = R([vsubq_u32(x3[0], t17[0])]);
			let t19: R<1>;
			let t20 = bits(&t13);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 16]>(t15);
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t18);
				let mut t23 = [0u32; 8];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i45ced1c6e7bab206(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					t23[j] = t25;
				}
				t19 = core::mem::transmute::<[u32; 8], R<1>>(t23);
			} else {
				t19 = i501176d0a0a78123(l, lid0, t13, t15, t18);
			}
			x5 = t19;
			let t26 = ix_on(t13, t0);
			let t27 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t26, 120);
			let mut t28x = [0u32; 8];
			let mut t28y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t28x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t28y.as_mut_ptr().add(8 * r), t27[r]); }
			for j in 0..8 { t28x[j] = (t28x[j] as u32).checked_rem(t28y[j] as u32).unwrap_or(0) as u32; }
			let t29: R<1> = R([vld1q_u32(t28x.as_ptr().add(0))]);
			x6 = i04883dcafdbfbc6c(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t29, x5);
			let t30 = ix_on(t13, t0);
			let t31 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t30, 120);
			let mut t32x = [0u32; 8];
			let mut t32y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t32x.as_mut_ptr().add(8 * r), x2[r]); vst1q_u32(t32y.as_mut_ptr().add(8 * r), t31[r]); }
			for j in 0..8 { t32x[j] = (t32x[j] as u32).checked_rem(t32y[j] as u32).unwrap_or(0) as u32; }
			let t33: R<1> = R([vld1q_u32(t32x.as_ptr().add(0))]);
			x7 = i04883dcafdbfbc6c(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t33, x5);
			let t34 = ne64(x6, x7);
			let mut t35 = Z1;
			let t36: R<1> = R([vandq_u32(t13[0], t34[0])]);
			let t37: R<1> = R([vbicq_u32(t13[0], t34[0])]);
			{
				let t38 = lt64s(x6, x7);
				let t39: R<1> = R([vshrq_n_u32::<31>(t38[0])]);
				t35 = R([vbslq_u32(t36[0], t39[0], t35[0])]);
			}
			{
				let t40: R<1> = R([vcltq_u32(x1[0], x2[0])]);
				let t41: R<1> = R([vshrq_n_u32::<31>(t40[0])]);
				t35 = R([vbslq_u32(t37[0], t41[0], t35[0])]);
			}
			let t42: R<1> = R([vtstq_u32(t35[0], t35[0])]);
			res = R([vbslq_u32(t13[0], t42[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t43 = ix_on(live, t0);
			let t44 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t43, 120);
			let t45: R<1> = R([vcgeq_u32(x3[0], t44[0])]);
			let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
			if any(&t46) {
				let t47 = ix_on(t46, t0);
				let t48 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t47, 120);
				let t49 = splat(120u32);
				let t50: R<1> = R([vmulq_u32(x3[0], t49[0])]);
				x8 = R([vaddq_u32(t48[0], t50[0])]);
				let t51 = ix_on(t46, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t51, 120);
				let t53 = Z1;
				let t54: R<1> = R([vaddq_u32(x8[0], t53[0])]);
				let t55: R<1> = R([t54[0]]);
				let t56 = t52 + cat_w(t55, Z1);
				x9 = lda_u32(t56, t46);
				x10 = 0u32;
				let mut t57 = t46;
				loop {
					let t58 = splat(x10);
					let t59: R<1> = R([vcltq_u32(t58[0], x9[0])]);
					t57 = R([vandq_u32(t57[0], t59[0])]);
					if !any(&t57) { break; }
					let t60 = ix_on(t57, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 120);
					let t62: R<1> = R([x8[0]]);
					let t63 = t61 + cat_w(t62, Z1);
					let t64 = t63 + splat64(8u64);
					let t65 = t64 + splat64(2u32.wrapping_mul(x10) as u64);
					x11 = lda_u16(t65, t57);
					let t66 = ix_on(t57, t0);
					let t67 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t66, 120);
					let mut t68x = [0u32; 8];
					let mut t68y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t68x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t68y.as_mut_ptr().add(8 * r), t67[r]); }
					for j in 0..8 { t68x[j] = (t68x[j] as u32).checked_rem(t68y[j] as u32).unwrap_or(0) as u32; }
					let t69: R<1> = R([vld1q_u32(t68x.as_ptr().add(0))]);
					x12 = i04883dcafdbfbc6c(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t69, x11);
					let t70 = ix_on(t57, t0);
					let t71 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t70, 120);
					let mut t72x = [0u32; 8];
					let mut t72y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t72x.as_mut_ptr().add(8 * r), x2[r]); vst1q_u32(t72y.as_mut_ptr().add(8 * r), t71[r]); }
					for j in 0..8 { t72x[j] = (t72x[j] as u32).checked_rem(t72y[j] as u32).unwrap_or(0) as u32; }
					let t73: R<1> = R([vld1q_u32(t72x.as_ptr().add(0))]);
					x13 = i04883dcafdbfbc6c(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t73, x11);
					let t74 = ne64(x12, x13);
					let t75: R<1> = R([vandq_u32(t57[0], t74[0])]);
					{
						let t76 = lt64s(x12, x13);
						res = R([vbslq_u32(t75[0], t76[0], res[0])]);
						live = R([vbicq_u32(live[0], t75[0])]);
					}
					let t77: R<1> = R([vandq_u32(t57[0], live[0])]);
					let t78 = x10;
					x10 = x10.wrapping_add(1u32);
					t57 = R([vandq_u32(t57[0], live[0])]);
				}
				let t79: R<1> = R([vandq_u32(t46[0], live[0])]);
				if any(&t79) {
					let t80: R<1> = R([vcltq_u32(x1[0], x2[0])]);
					res = R([vbslq_u32(t79[0], t80[0], res[0])]);
					live = R([vbicq_u32(live[0], t79[0])]);
				}
			}
			if any(&live) {
				let t81 = ix_on(live, t0);
				let t82 = ld_u64(x0b as *const u8, t81, 120);
				let t83 = ix_on(live, t0);
				let t84 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 120);
				let t85 = splat(8u32);
				let t86: R<1> = R([vmulq_u32(t85[0], x1[0])]);
				let t87: R<1> = R([vaddq_u32(t84[0], t86[0])]);
				let t88: R<1> = R([t87[0]]);
				let t89 = t82 + cat_w(t88, Z1);
				let t90 = lda_u64(t89, live);
				let t91: R<1> = R([t90[0]]);
				let t92 = ix_on(live, t0);
				let t93 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t92, 120);
				x14 = R([vandq_u32(t91[0], t93[0])]);
				let t94 = ix_on(live, t0);
				let t95 = ld_u64(x0b as *const u8, t94, 120);
				let t96 = ix_on(live, t0);
				let t97 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t96, 120);
				let t98: R<1> = R([vmulq_u32(t85[0], x2[0])]);
				let t99: R<1> = R([vaddq_u32(t97[0], t98[0])]);
				let t100: R<1> = R([t99[0]]);
				let t101 = t95 + cat_w(t100, Z1);
				let t102 = lda_u64(t101, live);
				let t103: R<1> = R([t102[0]]);
				let t104 = ix_on(live, t0);
				let t105 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t104, 120);
				x15 = R([vandq_u32(t103[0], t105[0])]);
				let t106: R<1> = R([vcneq_u32(x14[0], x15[0])]);
				let t107: R<1> = R([vandq_u32(live[0], t106[0])]);
				{
					let t108: R<1> = R([vcltq_u32(x14[0], x15[0])]);
					res = R([vbslq_u32(t107[0], t108[0], res[0])]);
					live = R([vbicq_u32(live[0], t107[0])]);
				}
				if any(&live) {
					let t109: R<1> = R([vcltq_u32(x1[0], x2[0])]);
					res = R([vbslq_u32(live[0], t109[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `delta_unfold`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i494f05c6933cbcdb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = x0 + splat64(2u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i6f740536c8e71488(l, lid0, t1, t2, t3);
	}
}

/// `wave_map_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i496d369d5d4343ca(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ch_recursive`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49741f01ca5eea04(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	x4 = i60a2dbc96efbf7d7(l, lid0, live, x0, x2, x3);
	res = i5e79a6bc5ac8e27c(l, lid0, live, x0, x1, x2, x4, x4);
	return res;
}

/// `choice_bytes`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49a101448e8aa1ce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u64 {
    let a0: u32 = (x0 as *const u32).read_unaligned();
    let a1: u64 = (x0.wrapping_add(48usize) as *const u64).read_unaligned();
    let a2: u64 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0: u64;
	if ((a0) == (0u32)) {
		t0 = 0u64;
	} else {
		t0 = 8u64.wrapping_mul(a1.wrapping_add(a2));
	}
	res = t0;
	return res;
}

/// `chains_count_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49b9bc60d0ff60ed(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i66cbcdea38c251b5(l, lid0, live, arg0, x2);
	return res;
}

/// `wave_join_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49d6fbe3f59a0b70(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i2c55cc5cea730e3f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2c55cc5cea730e3f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_pscan_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a0d388e267783c3(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `ch_counted`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a13cdeecdf789cf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	let t0 = ic077ab10d12695df(l, lid0, live, x0, x3);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	x4 = 0i32 != 0;
	x5 = 0u32;
	't1: loop {
		if !(x5 < x1) { break; }
		't2: {
			let t3 = ic077ab10d12695df(l, lid0, live, x0, x5);
			let mut t4: bool = !t3;
			if !t4 {
				let t5 = i60a2dbc96efbf7d7(l, lid0, live, x0, x2, x5);
				let t6 = i60a2dbc96efbf7d7(l, lid0, live, x0, x2, x3);
				t4 = t5 != t6;
			}
			if t4 {
				break 't2;
			}
			let t7 = id35bf2747be6f847(l, lid0, live, x0, x5);
			if ((((t7) & (2u32))) != (0u32)) {
				res = 0i32 != 0;
				return res;
			}
			let t8 = id35bf2747be6f847(l, lid0, live, x0, x5);
			if ((((t8) & (1u32))) != (0u32)) {
				x4 = 1i32 != 0;
			}
		}
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `clif_bloom_mask`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a2018214846db0e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<2> {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x13: u64 = 0;
	let mut x18: u64 = 0;
	let mut x23: u64 = 0;
	let mut x28: u64 = 0;
	let [mut x3, mut x6, mut x7, mut x11, mut x12, mut x16, mut x17, mut x21, mut x22, mut x26, mut x27] = [Z1; 11];
	let [mut x4, mut x9, mut x10, mut x14, mut x15, mut x19, mut x20, mut x24, mut x25, mut x29, mut x30] = [Z2; 11];
	let mut live = k;
	let mut res = Z2;
	x3 = Z1;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = 0u64;
	let t0 = shr64(x4, 0u64 as u32);
	x6 = R([t0[0]]);
	let t1 = splat(63u32);
	x7 = R([vandq_u32(x6[0], t1[0])]);
	x8 = 1u64;
	let t2: R<1> = R([vandq_u32(x7[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	x9 = shlv64(splat64(x8), t3);
	x10 = splat64(x5) | x9;
	let t4 = shr64(x4, 6u64 as u32);
	x11 = R([t4[0]]);
	x12 = R([vandq_u32(x11[0], t1[0])]);
	x13 = 1u64;
	let t5: R<1> = R([vandq_u32(x12[0], t1[0])]);
	let t6: R<1> = R([t5[0]]);
	x14 = shlv64(splat64(x13), t6);
	x15 = x10 | x14;
	let t7 = shr64(x4, 12u64 as u32);
	x16 = R([t7[0]]);
	x17 = R([vandq_u32(x16[0], t1[0])]);
	x18 = 1u64;
	let t8: R<1> = R([vandq_u32(x17[0], t1[0])]);
	let t9: R<1> = R([t8[0]]);
	x19 = shlv64(splat64(x18), t9);
	x20 = x15 | x19;
	let t10 = shr64(x4, 18u64 as u32);
	x21 = R([t10[0]]);
	x22 = R([vandq_u32(x21[0], t1[0])]);
	x23 = 1u64;
	let t11: R<1> = R([vandq_u32(x22[0], t1[0])]);
	let t12: R<1> = R([t11[0]]);
	x24 = shlv64(splat64(x23), t12);
	x25 = x20 | x24;
	let t13 = shr64(x4, 24u64 as u32);
	x26 = R([t13[0]]);
	x27 = R([vandq_u32(x26[0], t1[0])]);
	x28 = 1u64;
	let t14: R<1> = R([vandq_u32(x27[0], t1[0])]);
	let t15: R<1> = R([t14[0]]);
	x29 = shlv64(splat64(x28), t15);
	x30 = x25 | x29;
	res = x30;
	return res;
}

/// `wv_count_before`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a3afad5759e240a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x1 as usize as u64);
	x6 = i5fc9e3d704c246fd(l, lid0, live, t0, x5, 2u32);
	x7 = ib6b6333bebca9e92(l, lid0, live, arg0, x2, x3, x4, x6);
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
		let t8 = ie66e47c31f67939d(l, lid0, t5, t7, x6, x7, x4);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t8[r], t3[r])));
	}
	res = t3;
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a4e9e8fee5c616e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: u32, x3: R<1>) -> R<2> {
	let [mut x4, mut x5] = [Z1; 2];
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = i52e2ee69e4207cd0(l, lid0, live, x0, &mut (*x1), x2);
	let t0: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = 1u32.wrapping_add(x2);
	x5 = i3a77205150eec9cd(l, lid0, live, x0, &mut (*x1), t1, t0);
	x6 = i021962cfc8765814(l, lid0, live, x4);
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t3[0], x4[0])]);
	let t5 = ia7725bb0e3ff11f9(l, lid0, live, x0, &mut (*x1), x5, t4, 8u32);
	x7 = t5 & x6;
	let t6 = eq64(x7, x6);
	let mut t7 = Z2;
	let t8: R<1> = R([vandq_u32(live[0], t6[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t6[0])]);
	if any(&t8) {
		let t10 = x2.wrapping_add(1u32);
		let t11 = i538cfcccd179dc19(l, lid0, t8, x0, &mut (*x1), t10, x3);
		t7 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t11[r], t7[r])));
	}
	{
		t7 = R(core::array::from_fn(|r| vbslq_u32(t9[0], x7[r], t7[r])));
	}
	res = t7;
	return res;
}

/// `wave_semi_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a55b97627a9cbaa(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_proposer`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a5d9a0cc1b11257(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x9] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i314fa0ea564b481c(l, lid0, live, x0b, x0i, x1);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = Z1;
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t1[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = splat(12u32);
	let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t4 + cat_w(t7, Z1);
	let t9 = lda_u32(t8, live);
	let t10 = splat(33423360u32);
	let t11: R<1> = R([vandq_u32(t9[0], t10[0])]);
	x4 = R([vshlq_u32(t11[0], vnegq_s32(vdupq_n_s32((17u32 & 31) as i32)))]);
	let t12 = splat(4294967295u32);
	x5 = t12;
	x6 = x1;
	let t13 = ix_on(live, t2);
	let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 120);
	let t15 = ie3f59bb709e17b41(l, lid0, live, t14, x1);
	let t16 = splat(2u32);
	let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vceqq_u32(x4[0], t1[0])]);
	let t19: R<1> = R([vorrq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([vbicq_u32(live[0], t19[0])]);
	let mut t21: R<1> = t19;
	if any(&t20) {
		let t22: R<1>;
		let t23 = bits(&t20);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t25 = [0u32; 8];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i85c8ae30e04ece25(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t24[j]);
				t25[j] = vgetq_lane_u32::<0>(t27[0]);
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t22 = i926d94261c8cd1e9(l, lid0, t20, x0b, x0i, x1);
		}
		t21 = R([vbslq_u32(t20[0], t22[0], t21[0])]);
	}
	let t28: R<1> = R([vandq_u32(live[0], t21[0])]);
	{
		res = R([vbslq_u32(t28[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t28[0])]);
	}
	if any(&live) {
		let t29 = ix_on(live, t2);
		let t30 = ld_u64(x0b as *const u8, t29, 120);
		let t31 = ix_on(live, t2);
		let t32 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t31, 120);
		let t33 = ix_on(live, t2);
		let t34 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 120);
		let t35 = ix_on(live, t2);
		let t36 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t35, 120);
		let t37 = ix_on(live, t2);
		let t38 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t37, 120);
		let t39 = ix_on(live, t2);
		let t40 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t39, 120);
		let t41: R<1>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j]);
				t45[j] = t47;
			}
			t41 = core::mem::transmute::<[u32; 8], R<1>>(t45);
		} else {
			t41 = iad5df55d7c5124bd(l, lid0, live, t40, x1);
		}
		let t48 = i1a56240d19f65836(l, lid0, live, t30, t32, t34, t36, t38, x0b.wrapping_add(40u64 as usize), x0i, t41, t12, t1, t1, t1, t12);
		x8 = 0u32;
		let mut t49 = live;
		loop {
			let t50: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x8 & 31) as i32)))]);
			let t51: R<1> = R([vcneq_u32(t50[0], t1[0])]);
			let t52: R<1> = R([vandq_u32(vdupq_n_u32(if x8 < 8u32 { u32::MAX } else { 0 }), t51[0])]);
			t49 = R([vandq_u32(t49[0], t52[0])]);
			if !any(&t49) { break; }
			let mut t53 = Z1;
			let t54 = ix_on(t49, t2);
			let t55 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t54, 120);
			let t56: R<1>;
			let t57 = bits(&t49);
			if t57.count_ones() <= 2 {
				let t58 = core::mem::transmute::<R<2>, [u32; 16]>(t55);
				let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t60 = [0u32; 8];
				let mut t61 = t57;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
					t60[j] = t62;
				}
				t56 = core::mem::transmute::<[u32; 8], R<1>>(t60);
			} else {
				t56 = i6b371e870e33c626(l, lid0, t49, t55, x6);
			}
			let t63 = splat(4u32);
			let t64: R<1> = R([vmulq_u32(t63[0], t56[0])]);
			let t65 = splat(8u32);
			let t66: R<1> = R([vaddq_u32(t65[0], t64[0])]);
			let t67: R<1> = R([vmulq_u32(t63[0], t66[0])]);
			let t68: R<1> = R([vaddq_u32(x6[0], t67[0])]);
			x6 = R([vbslq_u32(t49[0], t68[0], x6[0])]);
			let t69: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x8 & 31) as i32)))]);
			let t70 = splat(1u32);
			let t71: R<1> = R([vandq_u32(t69[0], t70[0])]);
			let t72: R<1> = R([vceqq_u32(t71[0], t1[0])]);
			let t73: R<1> = R([vbicq_u32(t49[0], t72[0])]);
			let mut t74: R<1> = t72;
			if any(&t73) {
				let t75: R<1>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i85c8ae30e04ece25(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t77[j]);
						t78[j] = vgetq_lane_u32::<0>(t80[0]);
					}
					t75 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					t75 = i926d94261c8cd1e9(l, lid0, t73, x0b, x0i, x6);
				}
				t74 = R([vbslq_u32(t73[0], t75[0], t74[0])]);
			}
			let t81: R<1> = R([vandq_u32(t49[0], t74[0])]);
			if any(&t81) {
				t53 = R([vorrq_u32(t53[0], t81[0])]);
			}
			let t82: R<1> = R([vbicq_u32(vandq_u32(t49[0], live[0]), t53[0])]);
			if any(&t82) {
				let t83: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0], t70[0])]);
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t82[0], t83[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				x9 = i314fa0ea564b481c(l, lid0, t82, t48.as_ptr() as *const u8, 0u32, x6);
				let t84: R<1> = R([vcltq_u32(x9[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t85: R<1> = R([vandq_u32(t82[0], t84[0])]);
				{
					(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t85[0], x9[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
					x5 = R([vbslq_u32(t85[0], x6[0], x5[0])]);
				}
			}
			let t86: R<1> = R([vandq_u32(t49[0], live[0])]);
			let t87 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		res = R([vbslq_u32(live[0], x5[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_stc_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a6f4be587adc416(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) {
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = 1i32 != 0;
	if t0 {
		t0 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) == 0u32;
	}
	if t0 {
		(x0.wrapping_add(x1 as usize) as *mut u64).write_unaligned(x2);
	} else {
		i61a0e71d612ff442(l, lid0, live, x0, x1, x2, 64u32);
	}
}

/// `wv_ours`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a909f4fdad951d0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = iota(x3);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2 as *const u8, t4, 1);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		res = R([vbslq_u32(t8[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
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
				let t13 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), 0u32);
				t11[j] = t13;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			let t14 = splat64(x2 as usize as u64);
			t9 = i5eb6b67aede8ef98(l, lid0, live, t14, t1, t2);
		}
		let t15 = ix_on(live, t9);
		let t16 = ld_u32(x2 as *const u8, t15, 1);
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(t16);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x0, t19[j], x4);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			let t23 = splat64(x0 as usize as u64);
			let t24 = splat(x4);
			t17 = ibc0c30cbf3bd0e8e(l, lid0, live, t23, t16, t24);
		}
		x6 = t17;
		let mut t25 = splat(if x5 == 6u32 { u32::MAX } else { 0 });
		if !(((x5) == (6u32))) {
			let t26: R<1>;
			let t27 = bits(&live);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t29 = [0u32; 8];
				let mut t30 = t27;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i5b939061065d5392(l, lid0, splat(u32::MAX), x0, t28[j]);
					t29[j] = t31;
				}
				t26 = core::mem::transmute::<[u32; 8], R<1>>(t29);
			} else {
				t26 = i31d1c5582f2ce772(l, lid0, live, x0, x6);
			}
			let t32 = splat(x5);
			t25 = R([vcneq_u32(t26[0], t32[0])]);
		}
		let t33: R<1> = R([vbicq_u32(live[0], t25[0])]);
		let mut t34: R<1> = t25;
		if any(&t33) {
			let t35: R<1>;
			let t36 = bits(&t33);
			if t36.count_ones() <= 2 {
				let mut t37 = [0u32; 8];
				let mut t38 = t36;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), 0u32);
					t37[j] = t39;
				}
				t35 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				let t40 = splat64(x2 as usize as u64);
				t35 = i5eb6b67aede8ef98(l, lid0, t33, t40, t1, t2);
			}
			let t41 = ix_on(t33, t35);
			let t42 = ld_u32(x2 as *const u8, t41, 1);
			let t43: R<1>;
			let t44 = bits(&t33);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t42);
				let mut t46 = [0u32; 8];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i0f0207200a8f3ad5(l, lid0, splat(u32::MAX), x0, x1, t45[j]);
					t46[j] = if t48 { u32::MAX } else { 0 };
				}
				t43 = core::mem::transmute::<[u32; 8], R<1>>(t46);
			} else {
				t43 = ied3eb9be7e6898dc(l, lid0, t33, x0, x1, t42);
			}
			let t49: R<1> = R([vmvnq_u32(t43[0])]);
			t34 = R([vbslq_u32(t33[0], t49[0], t34[0])]);
		}
		let t50: R<1> = R([vandq_u32(live[0], t34[0])]);
		{
			res = R([vbslq_u32(t50[0], t6[0], res[0])]);
			live = R([vbicq_u32(live[0], t50[0])]);
		}
		if any(&live) {
			res = R([vbslq_u32(live[0], x6[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wave_semi_write_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a95e9a6969dccb9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `intern_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b45caf064e54282(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ibd03912201acf7ca(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibd03912201acf7ca(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `shape_ix_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b513513f7fb3c00(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<2>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64(x3.wrapping_add(4u32) as u64);
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x5);
		let t3: R<1> = R([vcltq_u32(t2[0], x4[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = x0 + splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t5 = lda_u8(t4, t1);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		sta_u32(t6, t1, t5);
		let t7: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `is_delta`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b7806d9e7fd4f05(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(810440018u32);
	res = R([vceqq_u32(t1[0], t2[0])]);
	return res;
}

/// `k0_shape`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b7acbec9678ca9b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let [mut x4, mut x5, mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x15, mut x16, mut x17] = [Z1; 11];
	let [mut x8, mut x11, mut x12] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	x4 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x5 = ld_u32(x0b.wrapping_add(276u64 as usize) as *const u8, t2, 288);
	let mut t3 = live;
	let mut t4 = Z1;
	loop {
		let t5 = Z1;
		let t6: R<1> = R([vcgtq_u32(x5[0], t5[0])]);
		t3 = R([vandq_u32(vbicq_u32(t3[0], t4[0]), t6[0])]);
		if !any(&t3) { break; }
		let mut t7 = Z1;
		let t8 = ix_on(t3, t1);
		let t9 = ld_u64(x0b.wrapping_add(264u64 as usize) as *const u8, t8, 288);
		let t10 = ix_on(t3, t1);
		let t11 = ld_u32(x0b.wrapping_add(272u64 as usize) as *const u8, t10, 288);
		let t12: R<1>;
		let t13 = bits(&t3);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = iabd999a9a86e77a5(l, lid0, splat(u32::MAX), t14[j]);
				t15[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t15);
		} else {
			t12 = i2d4fed3c19337585(l, lid0, t3, t11);
		}
		let t18 = ix_on(t3, t1);
		let t19 = ld_u64(x0b.wrapping_add(264u64 as usize) as *const u8, t18, 288);
		let t20 = ix_on(t3, t1);
		let t21 = ld_u32(x0b.wrapping_add(272u64 as usize) as *const u8, t20, 288);
		let t22: R<1>;
		let t23 = bits(&t3);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(t21);
			let mut t26 = [0u32; 8];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i6fb247a44eee1e74(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j]);
				t26[j] = t28;
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t26);
		} else {
			t22 = i9b86b8192efd7a31(l, lid0, t3, t19, t21);
		}
		let t29 = splat(36u32);
		let t30: R<1> = R([vmulq_u32(t29[0], t22[0])]);
		let t31: R<1> = R([vaddq_u32(t12[0], t30[0])]);
		let t32 = splat(1u32);
		let t33: R<1> = R([vsubq_u32(x5[0], t32[0])]);
		let t34 = splat(2u32);
		let t35: R<1> = R([vmulq_u32(t34[0], t33[0])]);
		let t36: R<1> = R([vaddq_u32(t35[0], t5[0])]);
		let t37 = splat(4u32);
		let t38: R<1> = R([vmulq_u32(t37[0], t36[0])]);
		let t39: R<1> = R([vaddq_u32(t31[0], t38[0])]);
		let t40: R<1> = R([t39[0]]);
		let t41 = t9 + cat_w(t40, Z1);
		let t42 = lda_u32(t41, t3);
		let t43 = ix_on(t3, t1);
		let t44 = ld_u32(x0b.wrapping_add(280u64 as usize) as *const u8, t43, 288);
		let t45: R<1> = R([vcneq_u32(t42[0], t44[0])]);
		let t46: R<1> = R([vandq_u32(t3[0], t45[0])]);
		if any(&t46) {
			t4 = R([vorrq_u32(t4[0], t46[0])]);
		}
		let t47: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t3[0], live[0]), t4[0]), t7[0])]);
		if any(&t47) {
			let t48 = ix_on(t47, t1);
			let t49 = ld_u64(x0b.wrapping_add(264u64 as usize) as *const u8, t48, 288);
			let t50 = ix_on(t47, t1);
			let t51 = ld_u32(x0b.wrapping_add(272u64 as usize) as *const u8, t50, 288);
			let t52: R<1>;
			let t53 = bits(&t47);
			if t53.count_ones() <= 2 {
				let t54 = core::mem::transmute::<R<1>, [u32; 8]>(t51);
				let mut t55 = [0u32; 8];
				let mut t56 = t53;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = iabd999a9a86e77a5(l, lid0, splat(u32::MAX), t54[j]);
					t55[j] = t57;
				}
				t52 = core::mem::transmute::<[u32; 8], R<1>>(t55);
			} else {
				t52 = i2d4fed3c19337585(l, lid0, t47, t51);
			}
			let t58 = ix_on(t47, t1);
			let t59 = ld_u64(x0b.wrapping_add(264u64 as usize) as *const u8, t58, 288);
			let t60 = ix_on(t47, t1);
			let t61 = ld_u32(x0b.wrapping_add(272u64 as usize) as *const u8, t60, 288);
			let t62: R<1>;
			let t63 = bits(&t47);
			if t63.count_ones() <= 2 {
				let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t59);
				let t65 = core::mem::transmute::<R<1>, [u32; 8]>(t61);
				let mut t66 = [0u32; 8];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = i6fb247a44eee1e74(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j]);
					t66[j] = t68;
				}
				t62 = core::mem::transmute::<[u32; 8], R<1>>(t66);
			} else {
				t62 = i9b86b8192efd7a31(l, lid0, t47, t59, t61);
			}
			let t69: R<1> = R([vmulq_u32(t29[0], t62[0])]);
			let t70: R<1> = R([vaddq_u32(t52[0], t69[0])]);
			let t71: R<1> = R([vsubq_u32(x5[0], t32[0])]);
			let t72: R<1> = R([vmulq_u32(t34[0], t71[0])]);
			let t73: R<1> = R([vaddq_u32(t72[0], t32[0])]);
			let t74: R<1> = R([vmulq_u32(t37[0], t73[0])]);
			let t75: R<1> = R([vaddq_u32(t70[0], t74[0])]);
			let t76: R<1> = R([t75[0]]);
			let t77 = t49 + cat_w(t76, Z1);
			x6 = lda_u32(t77, t47);
			let t78: R<1>;
			let t79 = bits(&t47);
			if t79.count_ones() <= 2 {
				let t80 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t81 = [0u32; 8];
				let mut t82 = t79;
				while t82 != 0 {
					let j = t82.trailing_zeros() as usize;
					t82 &= t82 - 1;
					let t83 = i47859cfc8b9f7e9c(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t80[j]);
					t81[j] = vgetq_lane_u32::<0>(t83[0]);
				}
				t78 = core::mem::transmute::<[u32; 8], R<1>>(t81);
			} else {
				t78 = i512789404a0cbde1(l, lid0, t47, x0b, x0i, x6);
			}
			let t84: R<1> = R([vandq_u32(t47[0], t78[0])]);
			if any(&t84) {
				t7 = R([vorrq_u32(t7[0], t84[0])]);
			}
			let t85: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t47[0], live[0]), t4[0]), t7[0])]);
			if any(&t85) {
				let t86: R<1>;
				let t87 = bits(&t85);
				if t87.count_ones() <= 2 {
					let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t89 = [0u32; 8];
					let mut t90 = t87;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = id93b383fcb895123(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t88[j]);
						t89[j] = vgetq_lane_u32::<0>(t91[0]);
					}
					t86 = core::mem::transmute::<[u32; 8], R<1>>(t89);
				} else {
					let t92: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(288))]);
					let t93: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(288))]);
					let t94 = cat_w(lo(t92), lo(t93));
					let t95 = splat64(x0b as usize as u64) + t94;
					let t96 = cat_w(lo(t95), hi(t95));
					t86 = ib8c1577fa9db923f(l, lid0, t85, t96, x6);
				}
				let t97 = splat(21u32);
				let t98: R<1> = R([vceqq_u32(t86[0], t97[0])]);
				let t99: R<1> = R([vandq_u32(t85[0], t98[0])]);
				{
					x4 = R([vbslq_u32(t99[0], x6[0], x4[0])]);
				}
				t4 = R([vorrq_u32(t4[0], t85[0])]);
			}
		}
		let t100: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t4[0])]);
		let t101 = x5;
		x5 = R([vaddq_u32(x5[0], t100[0])]);
	}
	let t102: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let mut t103 = Z1;
	let t104: R<1> = R([vandq_u32(live[0], t102[0])]);
	let t105: R<1> = R([vbicq_u32(live[0], t102[0])]);
	{
		t103 = R([vbslq_u32(t104[0], t0[0], t103[0])]);
	}
	if any(&t105) {
		let t106: R<1>;
		let t107 = bits(&t105);
		if t107.count_ones() <= 2 {
			let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t109 = [0u32; 8];
			let mut t110 = t107;
			while t110 != 0 {
				let j = t110.trailing_zeros() as usize;
				t110 &= t110 - 1;
				let t111 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t108[j], 26u32);
				t109[j] = vgetq_lane_u32::<0>(t111[0]);
			}
			t106 = core::mem::transmute::<[u32; 8], R<1>>(t109);
		} else {
			let t112: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(288))]);
			let t113: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(288))]);
			let t114 = cat_w(lo(t112), lo(t113));
			let t115 = splat64(x0b as usize as u64) + t114;
			let t116 = cat_w(lo(t115), hi(t115));
			t106 = i37e09437ae8703eb(l, lid0, t105, t116, x4, 26u32);
		}
		t103 = R([vbslq_u32(t105[0], t106[0], t103[0])]);
	}
	x7 = t103;
	let t117: R<1> = R([vceqq_u32(x7[0], t0[0])]);
	let t118: R<1> = R([vandq_u32(live[0], t117[0])]);
	if any(&t118) {
		let mut t119 = t118;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t119[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t120 = splat(14u32);
			res = R([vbslq_u32(t119[0], t120[0], res[0])]);
			live = R([vbicq_u32(live[0], t119[0])]);
			t119 = R([vandq_u32(t119[0], live[0])]);
			if any(&t119) {
				let t121 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t119 = R([vandq_u32(t119[0], t121[0])]);
			}
			if !any(&t119) { break; }
		}
	}
	if any(&live) {
		let mut t122 = live;
		loop {
			x9 = ie87abd58219ff83a(l, lid0, t122, x0b, x0i, x7, &mut x8, &mut (*x3));
			let t123: R<1> = R([vcneq_u32(x9[0], t0[0])]);
			let t124: R<1> = R([vandq_u32(t122[0], t123[0])]);
			{
				res = R([vbslq_u32(t124[0], x9[0], res[0])]);
				live = R([vbicq_u32(live[0], t124[0])]);
			}
			t122 = R([vandq_u32(t122[0], live[0])]);
			if any(&t122) {
				let t125 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t122 = R([vandq_u32(t122[0], t125[0])]);
			}
			if !any(&t122) { break; }
		}
		if any(&live) {
			let t126 = Z1;
			x10 = t126;
			let t127 = splat64(0i64 as u64);
			x11 = t127;
			x12 = t127;
			let t128: R<1>;
			let t129 = bits(&live);
			if t129.count_ones() <= 2 {
				let t130 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t131 = [0u32; 8];
				let mut t132 = t129;
				while t132 != 0 {
					let j = t132.trailing_zeros() as usize;
					t132 &= t132 - 1;
					let t133 = i8b8f2f81eb506d91(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t130[j]);
					t131[j] = vgetq_lane_u32::<0>(t133[0]);
				}
				t128 = core::mem::transmute::<[u32; 8], R<1>>(t131);
			} else {
				let t134: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(288))]);
				let t135: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(288))]);
				let t136 = cat_w(lo(t134), lo(t135));
				let t137 = splat64(x0b as usize as u64) + t136;
				let t138 = cat_w(lo(t137), hi(t137));
				t128 = i48200f3fbc85d630(l, lid0, live, t138, x2);
			}
			x13 = t128;
			let mut t139 = live;
			loop {
				let t140: R<1> = R([vcneq_u32(x13[0], t0[0])]);
				t139 = R([vandq_u32(t139[0], t140[0])]);
				if !any(&t139) { break; }
				let mut t141 = Z1;
				let t142: R<1>;
				let t143 = bits(&t139);
				if t143.count_ones() <= 2 {
					let t144 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
					let mut t145 = [0u32; 8];
					let mut t146 = t143;
					while t146 != 0 {
						let j = t146.trailing_zeros() as usize;
						t146 &= t146 - 1;
						let t147 = ie2a2cba7e0a1fbb0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t144[j]);
						t145[j] = vgetq_lane_u32::<0>(t147[0]);
					}
					t142 = core::mem::transmute::<[u32; 8], R<1>>(t145);
				} else {
					let t148: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(288))]);
					let t149: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(288))]);
					let t150 = cat_w(lo(t148), lo(t149));
					let t151 = splat64(x0b as usize as u64) + t150;
					let t152 = cat_w(lo(t151), hi(t151));
					t142 = ic4129425cb16892e(l, lid0, t139, t152, x13);
				}
				let t153: R<1> = R([vmvnq_u32(t142[0])]);
				let t154: R<1> = R([vbicq_u32(t139[0], t153[0])]);
				let mut t155: R<1> = t153;
				if any(&t154) {
					let t156: R<1>;
					let t157 = bits(&t154);
					if t157.count_ones() <= 2 {
						let t158 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
						let mut t159 = [0u32; 8];
						let mut t160 = t157;
						while t160 != 0 {
							let j = t160.trailing_zeros() as usize;
							t160 &= t160 - 1;
							let t161 = i36459058a5d01fbd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t158[j]);
							t159[j] = vgetq_lane_u32::<0>(t161[0]);
						}
						t156 = core::mem::transmute::<[u32; 8], R<1>>(t159);
					} else {
						let t162: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(288))]);
						let t163: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(288))]);
						let t164 = cat_w(lo(t162), lo(t163));
						let t165 = splat64(x0b as usize as u64) + t164;
						let t166 = cat_w(lo(t165), hi(t165));
						t156 = ifafffa1b7f841489(l, lid0, t154, t166, x13);
					}
					let t167 = splat(12u32);
					let t168: R<1> = R([vcneq_u32(t156[0], t167[0])]);
					t155 = R([vbslq_u32(t154[0], t168[0], t155[0])]);
				}
				let t169: R<1> = R([vandq_u32(t139[0], t155[0])]);
				if any(&t169) {
					t141 = R([vorrq_u32(t141[0], t169[0])]);
				}
				let t170: R<1> = R([vbicq_u32(vandq_u32(t139[0], live[0]), t141[0])]);
				if any(&t170) {
					let t171: R<1>;
					let t172 = bits(&t170);
					if t172.count_ones() <= 2 {
						let t173 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
						let mut t174 = [0u32; 8];
						let mut t175 = t172;
						while t175 != 0 {
							let j = t175.trailing_zeros() as usize;
							t175 &= t175 - 1;
							let t176 = id93b383fcb895123(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t173[j]);
							t174[j] = vgetq_lane_u32::<0>(t176[0]);
						}
						t171 = core::mem::transmute::<[u32; 8], R<1>>(t174);
					} else {
						let t177: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(288))]);
						let t178: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(288))]);
						let t179 = cat_w(lo(t177), lo(t178));
						let t180 = splat64(x0b as usize as u64) + t179;
						let t181 = cat_w(lo(t180), hi(t180));
						t171 = ib8c1577fa9db923f(l, lid0, t170, t181, x13);
					}
					let t182 = splat(41u32);
					let t183: R<1> = R([vcneq_u32(t171[0], t182[0])]);
					let t184: R<1> = R([vandq_u32(t170[0], t183[0])]);
					if any(&t184) {
						let mut t185 = t184;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t185[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
							let t186 = splat(15u32);
							res = R([vbslq_u32(t185[0], t186[0], res[0])]);
							live = R([vbicq_u32(live[0], t185[0])]);
							t185 = R([vandq_u32(t185[0], live[0])]);
							if any(&t185) {
								let t187 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t185 = R([vandq_u32(t185[0], t187[0])]);
							}
							if !any(&t185) { break; }
						}
					}
					let t188: R<1> = R([vbicq_u32(vandq_u32(t170[0], live[0]), t141[0])]);
					if any(&t188) {
						let t189: R<1> = R([vceqq_u32(x10[0], t126[0])]);
						let t190: R<1> = R([vandq_u32(t188[0], t189[0])]);
						{
							let t191: R<2>;
							let t192 = bits(&t190);
							if t192.count_ones() <= 2 {
								let t193 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
								let mut t194 = [0u32; 16];
								let mut t195 = t192;
								while t195 != 0 {
									let j = t195.trailing_zeros() as usize;
									t195 &= t195 - 1;
									let t196 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t193[j]);
									let t197: u64 = t196 as u64;
									t194[j] = t197 as u32;
									t194[8 + j] = (t197 >> 32) as u32;
								}
								t191 = core::mem::transmute::<[u32; 16], R<2>>(t194);
							} else {
								let t198: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(288))]);
								let t199: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(288))]);
								let t200 = cat_w(lo(t198), lo(t199));
								let t201 = splat64(x0b as usize as u64) + t200;
								let t202 = cat_w(lo(t201), hi(t201));
								t191 = i2e36442fbb214c05(l, lid0, t190, t202, x13);
							}
							x11 = R(core::array::from_fn(|r| vbslq_u32(t190[0], t191[r], x11[r])));
						}
						let t203 = splat(1u32);
						let t204: R<1> = R([vceqq_u32(x10[0], t203[0])]);
						let t205: R<1> = R([vandq_u32(t188[0], t204[0])]);
						{
							let t206: R<2>;
							let t207 = bits(&t205);
							if t207.count_ones() <= 2 {
								let t208 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
								let mut t209 = [0u32; 16];
								let mut t210 = t207;
								while t210 != 0 {
									let j = t210.trailing_zeros() as usize;
									t210 &= t210 - 1;
									let t211 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t208[j]);
									let t212: u64 = t211 as u64;
									t209[j] = t212 as u32;
									t209[8 + j] = (t212 >> 32) as u32;
								}
								t206 = core::mem::transmute::<[u32; 16], R<2>>(t209);
							} else {
								let t213: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(288))]);
								let t214: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(288))]);
								let t215 = cat_w(lo(t213), lo(t214));
								let t216 = splat64(x0b as usize as u64) + t215;
								let t217 = cat_w(lo(t216), hi(t216));
								t206 = i2e36442fbb214c05(l, lid0, t205, t217, x13);
							}
							x12 = R(core::array::from_fn(|r| vbslq_u32(t205[0], t206[r], x12[r])));
						}
						let t218 = x10;
						x10 = R([vsubq_u32(x10[0], t188[0])]);
					}
				}
				let t219: R<1> = R([vandq_u32(t139[0], live[0])]);
				let t220: R<1>;
				let t221 = bits(&t219);
				if t221.count_ones() <= 2 {
					let t222 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let t223 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
					let mut t224 = [0u32; 8];
					let mut t225 = t221;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226 = i12baef0a07bfcedf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t222[j], t223[j]);
						t224[j] = vgetq_lane_u32::<0>(t226[0]);
					}
					t220 = core::mem::transmute::<[u32; 8], R<1>>(t224);
				} else {
					let t227: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(288))]);
					let t228: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(288))]);
					let t229 = cat_w(lo(t227), lo(t228));
					let t230 = splat64(x0b as usize as u64) + t229;
					let t231 = cat_w(lo(t230), hi(t230));
					t220 = iaac5add01b2a5aa3(l, lid0, t219, t231, x2, x13);
				}
				x13 = R([vbslq_u32(t219[0], t220[0], x13[0])]);
				t139 = R([vandq_u32(t139[0], live[0])]);
			}
			if any(&live) {
				let t232 = ix_on(live, t1);
				let t233 = ld_u64(x0b.wrapping_add(232u64 as usize) as *const u8, t232, 288);
				let t234 = eq64(x12, t233);
				let t235 = ix_on(live, t1);
				let t236 = ld_u64(x0b.wrapping_add(232u64 as usize) as *const u8, t235, 288);
				let t237 = ne64(t236, splat64(0i64 as u64));
				let t238: R<1> = R([vandq_u32(t234[0], t237[0])]);
				let t239 = splat(3u32);
				let t240: R<1> = R([vceqq_u32(x10[0], t239[0])]);
				x14 = R([vandq_u32(t238[0], t240[0])]);
				let t241 = ix_on(live, t1);
				let t242 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t241, 288);
				let t243 = eq64(x12, t242);
				let t244 = ix_on(live, t1);
				let t245 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t244, 288);
				let t246 = ne64(t245, splat64(0i64 as u64));
				x15 = R([vandq_u32(t243[0], t246[0])]);
				let t247: R<1> = R([vcltq_u32(x10[0], t239[0])]);
				let t248: R<1> = R([vorrq_u32(x14[0], x15[0])]);
				let t249: R<1> = R([vmvnq_u32(t248[0])]);
				let t250: R<1> = R([vorrq_u32(t247[0], t249[0])]);
				let t251: R<1> = R([vandq_u32(live[0], t250[0])]);
				if any(&t251) {
					let mut t252 = t251;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t252[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t253 = splat(15u32);
						res = R([vbslq_u32(t252[0], t253[0], res[0])]);
						live = R([vbicq_u32(live[0], t252[0])]);
						t252 = R([vandq_u32(t252[0], live[0])]);
						if any(&t252) {
							let t254 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t252 = R([vandq_u32(t252[0], t254[0])]);
						}
						if !any(&t252) { break; }
					}
				}
				if any(&live) {
					x16 = R([vbslq_u32(live[0], t126[0], x16[0])]);
					let t255: R<1>;
					let t256 = bits(&live);
					if t256.count_ones() <= 2 {
						let t257 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t258 = [0u32; 8];
						let mut t259 = t256;
						while t259 != 0 {
							let j = t259.trailing_zeros() as usize;
							t259 &= t259 - 1;
							let t260 = i8b8f2f81eb506d91(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t257[j]);
							t258[j] = vgetq_lane_u32::<0>(t260[0]);
						}
						t255 = core::mem::transmute::<[u32; 8], R<1>>(t258);
					} else {
						let t261: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(288))]);
						let t262: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(288))]);
						let t263 = cat_w(lo(t261), lo(t262));
						let t264 = splat64(x0b as usize as u64) + t263;
						let t265 = cat_w(lo(t264), hi(t264));
						t255 = i48200f3fbc85d630(l, lid0, live, t265, x2);
					}
					x17 = R([vbslq_u32(live[0], t255[0], x17[0])]);
					let mut t266 = live;
					loop {
						let t267: R<1> = R([vcneq_u32(x17[0], t0[0])]);
						t266 = R([vandq_u32(t266[0], t267[0])]);
						if !any(&t266) { break; }
						let mut t268 = Z1;
						let t269: R<1>;
						let t270 = bits(&t266);
						if t270.count_ones() <= 2 {
							let t271 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
							let mut t272 = [0u32; 8];
							let mut t273 = t270;
							while t273 != 0 {
								let j = t273.trailing_zeros() as usize;
								t273 &= t273 - 1;
								let t274 = ie2a2cba7e0a1fbb0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t271[j]);
								t272[j] = vgetq_lane_u32::<0>(t274[0]);
							}
							t269 = core::mem::transmute::<[u32; 8], R<1>>(t272);
						} else {
							let t275: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(288))]);
							let t276: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(288))]);
							let t277 = cat_w(lo(t275), lo(t276));
							let t278 = splat64(x0b as usize as u64) + t277;
							let t279 = cat_w(lo(t278), hi(t278));
							t269 = ic4129425cb16892e(l, lid0, t266, t279, x17);
						}
						let t280: R<1> = R([vmvnq_u32(t269[0])]);
						let t281: R<1> = R([vbicq_u32(t266[0], t280[0])]);
						let mut t282: R<1> = t280;
						if any(&t281) {
							let t283: R<1>;
							let t284 = bits(&t281);
							if t284.count_ones() <= 2 {
								let t285 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
								let mut t286 = [0u32; 8];
								let mut t287 = t284;
								while t287 != 0 {
									let j = t287.trailing_zeros() as usize;
									t287 &= t287 - 1;
									let t288 = i36459058a5d01fbd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t285[j]);
									t286[j] = vgetq_lane_u32::<0>(t288[0]);
								}
								t283 = core::mem::transmute::<[u32; 8], R<1>>(t286);
							} else {
								let t289: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(288))]);
								let t290: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(288))]);
								let t291 = cat_w(lo(t289), lo(t290));
								let t292 = splat64(x0b as usize as u64) + t291;
								let t293 = cat_w(lo(t292), hi(t292));
								t283 = ifafffa1b7f841489(l, lid0, t281, t293, x17);
							}
							let t294 = splat(12u32);
							let t295: R<1> = R([vcneq_u32(t283[0], t294[0])]);
							t282 = R([vbslq_u32(t281[0], t295[0], t282[0])]);
						}
						let t296: R<1> = R([vandq_u32(t266[0], t282[0])]);
						if any(&t296) {
							t268 = R([vorrq_u32(t268[0], t296[0])]);
						}
						let t297: R<1> = R([vbicq_u32(vandq_u32(t266[0], live[0]), t268[0])]);
						if any(&t297) {
							let t298 = splat(2u32);
							let t299: R<1> = R([vcgeq_u32(x16[0], t298[0])]);
							let t300: R<1> = R([vandq_u32(t297[0], t299[0])]);
							if any(&t300) {
								let t301 = ix_on(t300, t1);
								let t302 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t301, 288);
								let t303: R<2>;
								let t304 = bits(&t300);
								if t304.count_ones() <= 2 {
									let t305 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
									let mut t306 = [0u32; 16];
									let mut t307 = t304;
									while t307 != 0 {
										let j = t307.trailing_zeros() as usize;
										t307 &= t307 - 1;
										let t308 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t305[j]);
										let t309: u64 = t308 as u64;
										t306[j] = t309 as u32;
										t306[8 + j] = (t309 >> 32) as u32;
									}
									t303 = core::mem::transmute::<[u32; 16], R<2>>(t306);
								} else {
									let t310: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(288))]);
									let t311: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(288))]);
									let t312 = cat_w(lo(t310), lo(t311));
									let t313 = splat64(x0b as usize as u64) + t312;
									let t314 = cat_w(lo(t313), hi(t313));
									t303 = i2e36442fbb214c05(l, lid0, t300, t314, x17);
								}
								let t315 = cat_w(lo(x2), Z1);
								id3fd4ead39d0f9ab(l, lid0, t300, x1b, x1i, 8u32, t302, x8, x11, x12, t303, t315);
							}
							let t316 = x16;
							x16 = R([vsubq_u32(x16[0], t297[0])]);
						}
						let t317: R<1> = R([vandq_u32(t266[0], live[0])]);
						let t318: R<1>;
						let t319 = bits(&t317);
						if t319.count_ones() <= 2 {
							let t320 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
							let t321 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
							let mut t322 = [0u32; 8];
							let mut t323 = t319;
							while t323 != 0 {
								let j = t323.trailing_zeros() as usize;
								t323 &= t323 - 1;
								let t324 = i12baef0a07bfcedf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t320[j], t321[j]);
								t322[j] = vgetq_lane_u32::<0>(t324[0]);
							}
							t318 = core::mem::transmute::<[u32; 8], R<1>>(t322);
						} else {
							let t325: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(288))]);
							let t326: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(288))]);
							let t327 = cat_w(lo(t325), lo(t326));
							let t328 = splat64(x0b as usize as u64) + t327;
							let t329 = cat_w(lo(t328), hi(t328));
							t318 = iaac5add01b2a5aa3(l, lid0, t317, t329, x2, x17);
						}
						x17 = R([vbslq_u32(t317[0], t318[0], x17[0])]);
					}
					res = R([vbslq_u32(live[0], t0[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bbae0682ccf7f5b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 120);
	let t5 = i8606449c724b172b(l, lid0, live, t2, t4);
	let t6 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = R([vsubq_u32(t11[0], t13[0])]);
		let t14: R<1>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 8];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t14 = i509417f24d424a76(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t21: R<1> = R([vcltq_u32(x1[0], t20[0])]);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t22, 120);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25: R<1> = R([vceqq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vorrq_u32(t21[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t7[0], t26[0])]);
		if any(&t27) {
			let t28: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t27[0], t28[0], (*x3)[0])]);
			let mut t29 = Z1;
			let t30: R<1> = R([vandq_u32(t27[0], (*x3)[0])]);
			let t31: R<1> = R([vbicq_u32(t27[0], (*x3)[0])]);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<1>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t35);
					let mut t39 = [0u32; 8];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = core::mem::transmute::<[u32; 8], R<1>>(t39);
				} else {
					t36 = i802454d4e888592b(l, lid0, t30, t35);
				}
				let t42: R<1> = R([vaddq_u32(t36[0], x1[0])]);
				let t43: R<1> = R([vsubq_u32(t42[0], x6[0])]);
				let t44: R<2>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 16]>(t33);
					let t47 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[8 + j] = vgetq_lane_u32::<0>(t50[1]);
					}
					t44 = core::mem::transmute::<[u32; 16], R<2>>(t48);
				} else {
					let t51 = splat(1u32);
					t44 = i8662c43f4e55a1aa(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<1> = R([t44[0]]);
				t29 = R([vbslq_u32(t30[0], t52[0], t29[0])]);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55: R<1> = R([vaddq_u32(t54[0], x1[0])]);
				t29 = R([vbslq_u32(t31[0], t55[0], t29[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t27[0], t29[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t56 = core::mem::transmute::<R<1>, [u32; 8]>(t27);
			for j in 0..8 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t27[0])]);
		}
		let t57: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t57) {
			let t58: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t58[0])]);
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 120);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = i8606449c724b172b(l, lid0, t57, t60, t62);
			let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t57);
			for j in 0..8 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `wv_xoutputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bc7562f276c350e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let [mut x5, mut x6, mut x7, mut x8] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	x5 = ie3f59bb709e17b41(l, lid0, live, t2, x2);
	let t3 = Z1;
	x7 = t3;
	let t4 = splat(2u32);
	let t5: R<1> = R([vceqq_u32(x5[0], t4[0])]);
	let mut t6 = Z1;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t7) {
		let t9 = i610f6054551accbd(l, lid0, t7, x0b, x0i, x2, &mut x6, &mut x7);
		t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
	}
	{
		let t10 = splat(4294967295u32);
		t6 = R([vbslq_u32(t8[0], t10[0], t6[0])]);
	}
	x8 = t6;
	let t11 = splat(4294967295u32);
	let t12: R<1> = R([vcneq_u32(x8[0], t11[0])]);
	let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
	if any(&t13) {
		let t14 = id38850bd0c10e704(l, lid0, t13, x0b, x0i, x2, x8, x3, x4);
		res = R([vbslq_u32(t13[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], t13[0])]);
	}
	if any(&live) {
		let t15 = splat(1u32);
		let t16: R<1> = R([vceqq_u32(x5[0], t15[0])]);
		let t17: R<1> = R([vceqq_u32(x5[0], t4[0])]);
		let t18: R<1> = R([vorrq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = i7766463478d1718b(l, lid0, t19, x0b, x0i, x2, 0i32 != 0, x3, x4);
			res = R([vbslq_u32(t19[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t21 = splat(7u32);
			let t22: R<1> = R([vceqq_u32(x5[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
			if any(&t23) {
				let t24 = ib8290d64940394ee(l, lid0, t23, x0b, x0i, x1, x2);
				let mut t25 = Z1;
				let t26: R<1> = R([vandq_u32(t23[0], t24[0])]);
				let t27: R<1> = R([vbicq_u32(t23[0], t24[0])]);
				{
					t25 = R([vbslq_u32(t26[0], t15[0], t25[0])]);
				}
				{
					t25 = R([vbslq_u32(t27[0], t3[0], t25[0])]);
				}
				x6 = R([vbslq_u32(t23[0], t25[0], x6[0])]);
			}
			let t28: R<1> = R([vbicq_u32(live[0], t22[0])]);
			if any(&t28) {
				let t29 = splat(4u32);
				let t30: R<1> = R([vceqq_u32(x5[0], t29[0])]);
				let t31: R<1> = R([vandq_u32(t28[0], t30[0])]);
				let mut t32: R<1> = t30;
				if any(&t31) {
					let t33 = ix_on(t31, t0);
					let t34 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t33, 120);
					let t35: R<1>;
					let t36 = bits(&t31);
					if t36.count_ones() <= 2 {
						let t37 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
						let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t39 = [0u32; 8];
						let mut t40 = t36;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j]);
							t39[j] = t41;
						}
						t35 = core::mem::transmute::<[u32; 8], R<1>>(t39);
					} else {
						t35 = i4e7f85ed6c92bde8(l, lid0, t31, t34, x2);
					}
					let t42: R<1> = R([vceqq_u32(t35[0], t29[0])]);
					t32 = R([vbslq_u32(t31[0], t42[0], t32[0])]);
				}
				let t43: R<1> = R([vandq_u32(t28[0], t32[0])]);
				if any(&t43) {
					let t44 = i3261f892e737e75e(l, lid0, t43, x0b, x0i, x2, 0u32);
					let t45: R<1> = R([vmvnq_u32(t44[0])]);
					let t46: R<1> = R([vandq_u32(t43[0], t45[0])]);
					let mut t47: R<1> = t45;
					if any(&t46) {
						let t48 = i3261f892e737e75e(l, lid0, t46, x0b, x0i, x2, 1u32);
						let t49: R<1> = R([vmvnq_u32(t48[0])]);
						t47 = R([vbslq_u32(t46[0], t49[0], t47[0])]);
					}
					let mut t50 = Z1;
					let t51: R<1> = R([vandq_u32(t43[0], t47[0])]);
					let t52: R<1> = R([vbicq_u32(t43[0], t47[0])]);
					{
						t50 = R([vbslq_u32(t51[0], t15[0], t50[0])]);
					}
					{
						t50 = R([vbslq_u32(t52[0], t3[0], t50[0])]);
					}
					x6 = R([vbslq_u32(t43[0], t50[0], x6[0])]);
				}
				let t53: R<1> = R([vbicq_u32(t28[0], t32[0])]);
				if any(&t53) {
					let t54 = splat(3u32);
					let t55: R<1> = R([vceqq_u32(x5[0], t54[0])]);
					let t56: R<1> = R([vceqq_u32(x5[0], t29[0])]);
					let t57: R<1> = R([vorrq_u32(t55[0], t56[0])]);
					let t58: R<1> = R([vandq_u32(t53[0], t57[0])]);
					if any(&t58) {
						let t59 = splat64(0u64);
						let t60 = i7766463478d1718b(l, lid0, t58, x0b, x0i, x2, 1i32 != 0, t59, t3);
						let t61: R<1> = R([vcgtq_u32(t60[0], t3[0])]);
						let t62 = ix_on(t58, t0);
						let t63 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t62, 120);
						let t64: R<1>;
						let t65 = bits(&t58);
						if t65.count_ones() <= 2 {
							let t66 = core::mem::transmute::<R<2>, [u32; 16]>(t63);
							let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
							let mut t68 = [0u32; 8];
							let mut t69 = t65;
							while t69 != 0 {
								let j = t69.trailing_zeros() as usize;
								t69 &= t69 - 1;
								let t70 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j]);
								t68[j] = if t70 { u32::MAX } else { 0 };
							}
							t64 = core::mem::transmute::<[u32; 8], R<1>>(t68);
						} else {
							t64 = i9b718872bf565273(l, lid0, t58, t63, x2);
						}
						let t71: R<1> = R([vshrq_n_u32::<31>(t61[0])]);
						let t72: R<1> = R([vshrq_n_u32::<31>(t64[0])]);
						let t73: R<1> = R([vcneq_u32(t71[0], t72[0])]);
						let mut t74 = Z1;
						let t75: R<1> = R([vandq_u32(t58[0], t73[0])]);
						let t76: R<1> = R([vbicq_u32(t58[0], t73[0])]);
						{
							t74 = R([vbslq_u32(t75[0], t15[0], t74[0])]);
						}
						{
							t74 = R([vbslq_u32(t76[0], t3[0], t74[0])]);
						}
						x6 = R([vbslq_u32(t58[0], t74[0], x6[0])]);
					}
					let t77: R<1> = R([vbicq_u32(t53[0], t57[0])]);
					if any(&t77) {
						let t78 = ix_on(t77, t0);
						let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 120);
						let t80: R<1>;
						let t81 = bits(&t77);
						if t81.count_ones() <= 2 {
							let t82 = core::mem::transmute::<R<2>, [u32; 16]>(t79);
							let t83 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
							let mut t84 = [0u32; 8];
							let mut t85 = t81;
							while t85 != 0 {
								let j = t85.trailing_zeros() as usize;
								t85 &= t85 - 1;
								let t86 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), ((t82[8 + j] as u64) << 32 | t82[j] as u64) as usize as *const u8, t83[j]);
								t84[j] = t86;
							}
							t80 = core::mem::transmute::<[u32; 8], R<1>>(t84);
						} else {
							t80 = i1501218a68f73c85(l, lid0, t77, t79, x2);
						}
						let t87: R<1>;
						let t88 = bits(&t77);
						if t88.count_ones() <= 2 {
							let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
							let mut t90 = [0u32; 8];
							let mut t91 = t88;
							while t91 != 0 {
								let j = t91.trailing_zeros() as usize;
								t91 &= t91 - 1;
								let t92 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t89[j], 0u32);
								t90[j] = t92;
							}
							t87 = core::mem::transmute::<[u32; 8], R<1>>(t90);
						} else {
							t87 = i76407ef7fb0397e1(l, lid0, t77, x2, t3);
						}
						let t93 = ie232e1752731a2fa(l, lid0, t77, x0b, x0i, t87);
						let t94: R<1>;
						let t95 = bits(&t77);
						if t95.count_ones() <= 2 {
							let t96 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
							let mut t97 = [0u32; 8];
							let mut t98 = t95;
							while t98 != 0 {
								let j = t98.trailing_zeros() as usize;
								t98 &= t98 - 1;
								let t99 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t96[j], 1u32);
								t97[j] = t99;
							}
							t94 = core::mem::transmute::<[u32; 8], R<1>>(t97);
						} else {
							t94 = i76407ef7fb0397e1(l, lid0, t77, x2, t15);
						}
						let t100 = ie232e1752731a2fa(l, lid0, t77, x0b, x0i, t94);
						let t101: R<1>;
						let t102 = bits(&t77);
						if t102.count_ones() <= 2 {
							let t103 = core::mem::transmute::<R<1>, [u32; 8]>(t80);
							let t104 = core::mem::transmute::<R<2>, [u32; 16]>(t93);
							let t105 = core::mem::transmute::<R<2>, [u32; 16]>(t100);
							let mut t106 = [0u32; 8];
							let mut t107 = t102;
							while t107 != 0 {
								let j = t107.trailing_zeros() as usize;
								t107 &= t107 - 1;
								let t108 = i8228aa2bb06dde08(l, lid0, splat(u32::MAX), t103[j], ((t104[8 + j] as u64) << 32 | t104[j] as u64) as i64, ((t105[8 + j] as u64) << 32 | t105[j] as u64) as i64);
								t106[j] = if t108 { u32::MAX } else { 0 };
							}
							t101 = core::mem::transmute::<[u32; 8], R<1>>(t106);
						} else {
							t101 = i567d57b89b0971a2(l, lid0, t77, t80, t93, t100);
						}
						let mut t109 = Z1;
						let t110: R<1> = R([vandq_u32(t77[0], t101[0])]);
						let t111: R<1> = R([vbicq_u32(t77[0], t101[0])]);
						{
							t109 = R([vbslq_u32(t110[0], t15[0], t109[0])]);
						}
						{
							t109 = R([vbslq_u32(t111[0], t3[0], t109[0])]);
						}
						x6 = R([vbslq_u32(t77[0], t109[0], x6[0])]);
					}
				}
			}
			let t112: R<1> = R([vceqq_u32(x6[0], t15[0])]);
			let t113 = ne64(x3, splat64(0u64));
			let t114: R<1> = R([vandq_u32(t112[0], t113[0])]);
			let t115: R<1> = R([vandq_u32(live[0], t114[0])]);
			if any(&t115) {
				let t116 = ix_on(t115, t0);
				let t117 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t116, 120);
				let t118 = ix_on(t115, t0);
				let t119 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t118, 120);
				let t120 = bits(&t115);
				if t120.count_ones() <= 2 {
					let t121 = core::mem::transmute::<R<2>, [u32; 16]>(t117);
					let t122 = core::mem::transmute::<R<1>, [u32; 8]>(t119);
					let t123 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
					let t124 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t125 = t120;
					while t125 != 0 {
						let j = t125.trailing_zeros() as usize;
						t125 &= t125 - 1;
						i98747490a51aa722(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, t122[j], ((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], 1i32, 4294967295u32, 0u32);
					}
				} else {
					let t126 = splat(1i32 as u32);
					i69f38b0511cbefe1(l, lid0, t115, t117, t119, x3, x4, t126, t11, t3);
				}
			}
			res = R([vbslq_u32(live[0], x6[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `enc_b`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bda06a182ca5440(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: bool) -> i64 {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x3;
	if t0 {
		t0 = a0 == 0u32;
	}
	let t1: i64;
	if t0 {
		t1 = i65e9edabd4d55458(l, lid0, live, x0, a1.wrapping_add(x2), 0u32);
	} else {
		t1 = 0i64;
	}
	res = t1;
	return res;
}

