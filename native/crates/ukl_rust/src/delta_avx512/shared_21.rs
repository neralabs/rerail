//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `change_rows_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i679d4f36288c7fd6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ifa758b5c08dc570e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ifa758b5c08dc570e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_head_settle_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67c573d4c0d688b5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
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
	let mut x22: u32 = 0;
	let [mut x19, mut x20, mut x21, mut x23, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31] = [Z1; 10];
	let [mut x24, mut x25, mut x32] = [Z2; 3];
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
		let t16 = splat(1610612737u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			x17 = (arg2 as *const u32).read_unaligned();
			x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			let t19 = splat64(x15 as usize as u64);
			let t20 = Z1;
			let t21 = i5eb6b67aede8ef98(l, lid0, live, t19, t0, t20);
			let t22 = ix_on(live, t21);
			let t23 = ld_u32(x15 as *const u8, t22, 1);
			let t24 = splat64(x11 as usize as u64);
			let t25 = splat(x17);
			x19 = iec8b658c75863f83(l, lid0, live, t24, t23, t25);
			x20 = i5edbeee4f68fe844(l, lid0, live, x11, x14, x15, t0, x17);
			x21 = i89467fc391a1afe0(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = ie9b6294900e29a40(l, lid0, live, arg1, t26, t27, 5u32, x18, 2u32, t28);
			let t30 = splat(4294967295u32);
			let t31: R<1> = R([vcneq_u32(x20[0], t30[0])]);
			let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
			if any(&t32) {
				x23 = iad1c7a03b1290dd2(l, lid0, t32, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, x16, t0, x19, x21, x17, x18);
				let t33: R<1>;
				let t34 = bits(&t32);
				if t34.count_ones() <= 2 {
					let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let mut t36 = [0u32; 16];
					let mut t37 = t34;
					while t37 != 0 {
						let j = t37.trailing_zeros() as usize;
						t37 &= t37 - 1;
						let t38 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t35[j]);
						t36[j] = t38;
					}
					t33 = core::mem::transmute::<[u32; 16], R<1>>(t36);
				} else {
					let t39 = splat64(x11 as usize as u64);
					t33 = i6b371e870e33c626(l, lid0, t32, t39, x19);
				}
				x24 = i0df9678335334baa(l, lid0, t32, arg0, x14, x16, x23, t33, x20);
				let t40 = splat(4u32);
				let t41: R<1> = R([vmulq_u32(t40[0], x23[0])]);
				let t42 = splat(1u32);
				let t43: R<1> = R([vaddq_u32(t41[0], t42[0])]);
				let t44: R<1> = R([vmulq_u32(t40[0], t43[0])]);
				let t45 = splat(384u32);
				let t46: R<1> = R([vaddq_u32(t45[0], t44[0])]);
				let t47 = ix_on(t32, t46);
				let t48 = ld_u32(x16 as *const u8, t47, 1);
				let t49 = sx64(t48);
				x25 = x24 + t49;
				let t50 = lt64s(x25, splat64(0i64 as u64));
				let t51: R<1> = R([vandq_u32(t32[0], t50[0])]);
				if any(&t51) {
					let t52: R<2>;
					let t53 = bits(&t51);
					if t53.count_ones() <= 2 {
						let mut t54 = [0u32; 32];
						let mut t55 = t53;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							let t56 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t57: u64 = t56 as usize as u64;
							t54[j] = t57 as u32;
							t54[16 + j] = (t57 >> 32) as u32;
						}
						t52 = core::mem::transmute::<[u32; 32], R<2>>(t54);
					} else {
						let t58 = i23fa898e87babca6(l, lid0, t51, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t52 = splat64(t58 as usize as u64);
					}
					i0d994228bff00758(l, lid0, t51, t52, arg5, 3u32);
					live = R([vbicq_u32(live[0], t51[0])]);
				}
				let t59: R<1> = R([vandq_u32(t32[0], live[0])]);
				if any(&t59) {
					let t60: R<1> = R([x24[0]]);
					let t61: R<1> = R([vmulq_u32(t40[0], x23[0])]);
					let t62 = splat(2u32);
					let t63: R<1> = R([vaddq_u32(t61[0], t62[0])]);
					let t64: R<1> = R([vmulq_u32(t40[0], t63[0])]);
					let t65: R<1> = R([vaddq_u32(t45[0], t64[0])]);
					let t66 = words1(t65);
					stj_u32(t59, t60, |j| (x16 as *mut u8).add(t66[j] as usize * 1));
					let t67 = eq64(x24, splat64(0i64 as u64));
					let t68 = eq64(x25, splat64(0i64 as u64));
					let t69: R<1> = R([vshrq_n_u32::<31>(t67[0])]);
					let t70: R<1> = R([vshrq_n_u32::<31>(t68[0])]);
					let t71: R<1> = R([vceqq_u32(t69[0], t70[0])]);
					let t72: R<1> = R([vandq_u32(t59[0], t71[0])]);
					{
						let t73: R<1>;
						let t74 = bits(&t72);
						if t74.count_ones() <= 2 {
							let mut t75 = [0u32; 16];
							let mut t76 = t74;
							while t76 != 0 {
								let j = t76.trailing_zeros() as usize;
								t76 &= t76 - 1;
								let t77 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
								t75[j] = t77;
							}
							t73 = core::mem::transmute::<[u32; 16], R<1>>(t75);
						} else {
							let t78 = splat64(x15 as usize as u64);
							t73 = i5eb6b67aede8ef98(l, lid0, t72, t78, t0, t12);
						}
						let t79 = splat(1879048190u32);
						let t80 = words1(t73);
						stj_u32(t72, t79, |j| (x15 as *mut u8).add(t80[j] as usize * 1));
					}
				}
			}
			let t81: R<1> = R([vbicq_u32(live[0], t31[0])]);
			if any(&t81) {
				let t82: R<1>;
				let t83 = bits(&t81);
				if t83.count_ones() <= 2 {
					let mut t84 = [0u32; 16];
					let mut t85 = t83;
					while t85 != 0 {
						let j = t85.trailing_zeros() as usize;
						t85 &= t85 - 1;
						let t86 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 2u32);
						t84[j] = t86;
					}
					t82 = core::mem::transmute::<[u32; 16], R<1>>(t84);
				} else {
					let t87 = splat64(x15 as usize as u64);
					let t88 = splat(2u32);
					t82 = i5eb6b67aede8ef98(l, lid0, t81, t87, t0, t88);
				}
				let t89 = ix_on(t81, t82);
				let t90 = ld_u32(x15 as *const u8, t89, 1);
				let t91 = splat(0i32 as u32);
				let t92: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t90[0]), vreinterpretq_s32_u32(t91[0]))]);
				let t93: R<1> = R([vandq_u32(t81[0], t92[0])]);
				let mut t94: R<1> = t92;
				if any(&t93) {
					let t95: R<1>;
					let t96 = bits(&t93);
					if t96.count_ones() <= 2 {
						let mut t97 = [0u32; 16];
						let mut t98 = t96;
						while t98 != 0 {
							let j = t98.trailing_zeros() as usize;
							t98 &= t98 - 1;
							let t99 = i2aeafa8ebf8d091d(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x17);
							t97[j] = vgetq_lane_u32::<0>(t99[0]);
						}
						t95 = core::mem::transmute::<[u32; 16], R<1>>(t97);
					} else {
						t95 = i047f81433028186d(l, lid0, t93, x11, x14, x15, t0, x17);
					}
					let t100: R<1> = R([vcneq_u32(t95[0], t30[0])]);
					t94 = R([vbslq_u32(t93[0], t100[0], t94[0])]);
				}
				let t101: R<1> = R([vandq_u32(t81[0], t94[0])]);
				if any(&t101) {
					let t102: R<1>;
					let t103 = bits(&t101);
					if t103.count_ones() <= 2 {
						let mut t104 = [0u32; 16];
						let mut t105 = t103;
						while t105 != 0 {
							let j = t105.trailing_zeros() as usize;
							t105 &= t105 - 1;
							let t106 = i2aeafa8ebf8d091d(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x17);
							t104[j] = vgetq_lane_u32::<0>(t106[0]);
						}
						t102 = core::mem::transmute::<[u32; 16], R<1>>(t104);
					} else {
						t102 = i047f81433028186d(l, lid0, t101, x11, x14, x15, t0, x17);
					}
					x26 = t102;
					let t107 = splat(2147483647u32);
					x27 = R([vandq_u32(x21[0], t107[0])]);
					let t108 = iad1c7a03b1290dd2(l, lid0, t101, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, x16, t0, x19, x27, x17, x18);
					x28 = R([vcneq_u32(t108[0], t30[0])]);
					x29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t109 = splat(x18.wrapping_mul(8u32));
					let t110: R<1> = R([vaddq_u32(t109[0], x27[0])]);
					let t111: R<1>;
					let t112 = bits(&t101);
					if t112.count_ones() <= 2 {
						let t113 = core::mem::transmute::<R<1>, [u32; 16]>(t110);
						let mut t114 = [0u32; 16];
						let mut t115 = t112;
						while t115 != 0 {
							let j = t115.trailing_zeros() as usize;
							t115 &= t115 - 1;
							let t116 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t113[j]);
							t114[j] = if t116 { u32::MAX } else { 0 };
						}
						t111 = core::mem::transmute::<[u32; 16], R<1>>(t114);
					} else {
						let t117 = splat64(x14 as usize as u64);
						t111 = i34384edc517d1117(l, lid0, t101, t117, t110);
					}
					let t118: R<1> = R([vandq_u32(t101[0], t111[0])]);
					let mut t119: R<1> = t111;
					if any(&t118) {
						let t120 = splat(if (t29.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
						t119 = R([vbslq_u32(t118[0], t120[0], t119[0])]);
					}
					let t121: R<1> = R([vandq_u32(t101[0], t119[0])]);
					if any(&t121) {
						x30 = iad1c7a03b1290dd2(l, lid0, t121, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, x16, t0, x19, x21, x17, x18);
						let t122: R<1>;
						let t123 = bits(&t121);
						if t123.count_ones() <= 2 {
							let t124 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
							let mut t125 = [0u32; 16];
							let mut t126 = t123;
							while t126 != 0 {
								let j = t126.trailing_zeros() as usize;
								t126 &= t126 - 1;
								let t127 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t124[j]);
								t125[j] = t127;
							}
							t122 = core::mem::transmute::<[u32; 16], R<1>>(t125);
						} else {
							let t128 = splat64(x11 as usize as u64);
							t122 = i6b371e870e33c626(l, lid0, t121, t128, x19);
						}
						x31 = if8c6758c339f62da(l, lid0, t121, arg0, x14, x16, x30, t122, x26);
						let t129 = splat(4u32);
						let t130: R<1> = R([vmulq_u32(t129[0], x30[0])]);
						let t131 = splat(2u32);
						let t132: R<1> = R([vaddq_u32(t130[0], t131[0])]);
						let t133: R<1> = R([vmulq_u32(t129[0], t132[0])]);
						let t134 = splat(384u32);
						let t135: R<1> = R([vaddq_u32(t134[0], t133[0])]);
						let t136 = ix_on(t121, t135);
						let t137 = ld_u32(x16 as *const u8, t136, 1);
						let t138: R<1> = R([vsubq_u32(t30[0], t137[0])]);
						x32 = cat_w(lo(t138), Z1);
						let t139: R<1> = R([vceqq_u32(x31[0], t30[0])]);
						let t140: R<1> = R([vbicq_u32(t121[0], t139[0])]);
						let mut t141: R<1> = t139;
						if any(&t140) {
							let t142: R<1>;
							let t143 = bits(&t140);
							if t143.count_ones() <= 2 {
								let t144 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
								let mut t145 = [0u32; 16];
								let mut t146 = t143;
								while t146 != 0 {
									let j = t146.trailing_zeros() as usize;
									t146 &= t146 - 1;
									let t147 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t144[j], 2u32);
									t145[j] = t147;
								}
								t142 = core::mem::transmute::<[u32; 16], R<1>>(t145);
							} else {
								let t148 = splat64(x14 as usize as u64);
								t142 = i5fc9e3d704c246fd(l, lid0, t140, t148, x26, 2u32);
							}
							let t149: R<1>;
							let t150 = bits(&t140);
							if t150.count_ones() <= 2 {
								let t151 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
								let mut t152 = [0u32; 16];
								let mut t153 = t150;
								while t153 != 0 {
									let j = t153.trailing_zeros() as usize;
									t153 &= t153 - 1;
									let t154 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t151[j], 1u32);
									t152[j] = t154;
								}
								t149 = core::mem::transmute::<[u32; 16], R<1>>(t152);
							} else {
								let t155 = splat64(x14 as usize as u64);
								t149 = i5fc9e3d704c246fd(l, lid0, t140, t155, x26, 1u32);
							}
							let t156 = splat(1u32);
							let t157: R<1> = R([vsubq_u32(t149[0], t156[0])]);
							let t158 = splat64(arg0 as usize as u64);
							let t159 = ida951a5a039503cf(l, lid0, t140, t158, t142, x31, t157);
							let t160 = lt64s(t159, x32);
							t141 = R([vbslq_u32(t140[0], t160[0], t141[0])]);
						}
						x29 = R([vbslq_u32(t121[0], t141[0], x29[0])]);
					}
					let t161: R<1> = R([vorrq_u32(x28[0], x29[0])]);
					let t162: R<1> = R([vandq_u32(t101[0], t161[0])]);
					{
						let t163: R<1>;
						let t164 = bits(&t162);
						if t164.count_ones() <= 2 {
							let mut t165 = [0u32; 16];
							let mut t166 = t164;
							while t166 != 0 {
								let j = t166.trailing_zeros() as usize;
								t166 &= t166 - 1;
								let t167 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
								t165[j] = t167;
							}
							t163 = core::mem::transmute::<[u32; 16], R<1>>(t165);
						} else {
							let t168 = splat64(x15 as usize as u64);
							t163 = i5eb6b67aede8ef98(l, lid0, t162, t168, t0, t12);
						}
						let t169 = splat(1879048191u32);
						let t170 = words1(t163);
						stj_u32(t162, t169, |j| (x15 as *mut u8).add(t170[j] as usize * 1));
					}
				}
			}
		}
	}
}

/// `po_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67cf3007d69798b8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: u32, x3: R<2>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let t0 = splat(x2);
	x5 = iaaf37e9fb59020a7(l, lid0, live, x0, x1b, x1i, t0);
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3: R<1> = R([vcltq_u32(t2[0], x5[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		x6 = splat64(0i64 as u64);
		let t4 = splat(x2);
		let t5 = ieaef541e9b24163f(l, lid0, t1, x0, x1b, x1i, t4, x4, &mut x6);
		let t6 = splat(1u32);
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8 = eq64(x6, x3);
		let t9: R<1> = R([vandq_u32(t7[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(t1[0], t9[0])]);
		{
			let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t10[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t12: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t13 = x4;
		x4 = x4.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_pcol`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67e485777fad1ad7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
    let a0: u32 = (x0.wrapping_add(100usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(116usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<1>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let mut t3 = [0u32; 16];
			let mut t4 = t2;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), a1, a0);
				t3[j] = t5;
			}
			t1 = core::mem::transmute::<[u32; 16], R<1>>(t3);
		} else {
			let t6 = iab2b78b9b400bc01(l, lid0, t0, a1, a0);
			t1 = splat(t6);
		}
		let t7 = splat(x2);
		let t8: R<1> = R([vcltq_u32(t7[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t8[0])]);
		if !any(&t0) { break; }
		let t9: R<1>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 16];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), a0, x2);
				t11[j] = t13;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			let t14 = ifc74e0efb45e3bd0(l, lid0, t0, a0, x2);
			t9 = splat(t14);
		}
		x3 = t9;
		let t15 = splat(4u32);
		let t16: R<1> = R([vaddq_u32(x3[0], t15[0])]);
		let t17 = ix_on(t0, t16);
		x4 = ld_u32(a1 as *const u8, t17, 1);
		let t18 = ix_on(t0, x3);
		let t19 = ld_u32(a1 as *const u8, t18, 1);
		let t20 = splat(2u32);
		let t21: R<1> = R([vceqq_u32(t19[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(t0[0], t21[0])]);
		let mut t23: R<1> = t21;
		if any(&t22) {
			let t24 = splat(255u32);
			let t25: R<1> = R([vandq_u32(x4[0], t24[0])]);
			let t26 = splat(a2);
			let t27: R<1> = R([vceqq_u32(t25[0], t26[0])]);
			t23 = R([vbslq_u32(t22[0], t27[0], t23[0])]);
		}
		let t28: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
		let t29 = splat(255u32);
		let t30: R<1> = R([vandq_u32(t28[0], t29[0])]);
		let t31 = splat(x1);
		let t32: R<1> = R([vceqq_u32(t30[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(t23[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(t0[0], t33[0])]);
		{
			let t35 = splat(x2);
			res = R([vbslq_u32(t34[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		let t36: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t37 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t38 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t38[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_add64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67e7875b22669271(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>) {
	let mut x3 = Z1;
	let mut live = k;
	let t0 = x0 + splat64(x1 as u64);
	x3 = i0ea53484ad1218db(l, lid0, live, t0, x2);
	let t1: R<1> = R([vaddq_u32(x3[0], x2[0])]);
	let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = x0 + splat64(x1 as u64);
		let t5 = t4 + splat64(4u64);
		let t6 = splat(1u32);
		let t7 = i0ea53484ad1218db(l, lid0, t3, t5, t6);
	}
}

/// `consolidate_places_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68446ea52726e040(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ifef4c22690b11ebe(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ifef4c22690b11ebe(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `cache_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i684614cb21dd3235(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: *const u8) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = icdebbcf750390b4c(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = i6a300a9cb5326aca(l, lid0, live, x0);
	let t0 = i20fdf11b68c7cc01(l, lid0, live, x1, x2, x3);
	let t1 = splat(x4.wrapping_sub(1u32));
	x6 = R([vandq_u32(t0[0], t1[0])]);
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x6[0])]);
		let t6 = splat(x5);
		let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
		let t8 = ix_on(t2, t7);
		x7 = ld_u32(x0 as *const u8, t8, 1);
		let t9 = Z1;
		let t10: R<1> = R([vceqq_u32(x7[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(t2[0], t10[0])]);
		{
			let t12 = splat(4294967295u32);
			res = R([vbslq_u32(t11[0], t12[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		let t13: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t13) {
			let t14: R<1>;
			let t15 = bits(&t13);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t18 = [0u32; 16];
				let mut t19 = t15;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i811c2976aac694ba(l, lid0, splat(u32::MAX), x0, t16[j], t17[j], x2, x3);
					t18[j] = if t20 { u32::MAX } else { 0 };
				}
				t14 = core::mem::transmute::<[u32; 16], R<1>>(t18);
			} else {
				t14 = i4aee66f32cfedb3e(l, lid0, t13, x0, x7, x1, x2, x3);
			}
			let t21: R<1> = R([vandq_u32(t13[0], t14[0])]);
			{
				res = R([vbslq_u32(t21[0], x7[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
		}
		let t22: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t23 = splat(1u32);
		let t24: R<1> = R([vaddq_u32(x6[0], t23[0])]);
		let t25 = splat(x4.wrapping_sub(1u32));
		x6 = R([vandq_u32(t24[0], t25[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	res
}

/// `sk_page_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6872a027d986fbe8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = i59dd0bb06de017a5(l, lid0, live, x0, x1);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	if ((x4) == (0u64)) {
		let t0 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	res = 1i32 != 0;
	return res;
}

/// `rl_cell`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i689666e227234cb2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let mut x7: [R<2>; 4] = [Z2; 4];
	let mut x9: [R<1>; 3] = [Z1; 3];
	let mut x8: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = i7c5854f00846a4b7(l, lid0, live, x1, x2, x5);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x6[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = icd5fe074ae1bba0d(l, lid0, t2, x0, x3, x4, x6);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = splat(11u32.wrapping_add(x8));
			let t5 = icd5fe074ae1bba0d(l, lid0, live, x0, x3, x4, t4);
			let t6 = x8 as usize;
			x7[t6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t5[r], x7[t6][r])));
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8: R<1>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 6u32);
				t12[j] = t14;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			t8 = i5fc9e3d704c246fd(l, lid0, live, x1, x2, 6u32);
		}
		let t15 = ie83a341580b95632(l, lid0, live, x0, t8, &mut x7, &mut x9);
		let t16: R<1> = R([vmvnq_u32(t15[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		{
			let t18 = splat64(0i64 as u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t17[0], t18[r], res[r])));
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t19: R<2>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x9[0]);
				let mut t23 = [0u32; 32];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i23fa898e87babca6(l, lid0, splat(u32::MAX), ((t21[16 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					let t26: u64 = t25 as usize as u64;
					t23[j] = t26 as u32;
					t23[16 + j] = (t26 >> 32) as u32;
				}
				t19 = core::mem::transmute::<[u32; 32], R<2>>(t23);
			} else {
				t19 = i9323889c22cc6d2a(l, lid0, live, x0, x9[0]);
			}
			let t27 = splat(324u32);
			let t28: R<1> = R([vaddq_u32(x9[1][0], t27[0])]);
			let t29: R<1> = R([t28[0]]);
			let t30 = t19 + cat_w(t29, Z1);
			let t31 = lda_u32(t30, live);
			let t32 = cat_w(lo(t31), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t32[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ch_list_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68a0a3359dc84a1c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	if ((x2) == (0u32)) {
		res = 0u32;
		return res;
	}
	if ((x2) == (2u32)) {
		res = 3u32;
		return res;
	}
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(16u32)) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
		t0 = 1u32;
	} else {
		t0 = 2u32;
	}
	res = t0;
	return res;
}

/// `wave_head_write_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68c5bfd9c0ca28a9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68df48e811410073(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 120);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 120);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 120);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = id36e5d02160d4ab6(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 120);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 120);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t28 = [0u32; 32];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[16 + j] = vgetq_lane_u32::<0>(t30[1]);
			}
			t22 = core::mem::transmute::<[u32; 32], R<2>>(t28);
		} else {
			t22 = ic3bf9e2590c16834(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t22[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `wv_xval`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6982d1842ef7f8e7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(a0 as *const u8, t0, 1);
	let t2 = splat(2u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = splat(4u32);
		let t8: R<1> = R([vaddq_u32(x1[0], t7[0])]);
		let t9 = ix_on(t5, t8);
		let t10 = ld_u32(a0 as *const u8, t9, 1);
		let t11 = i238841eeb165bd8b(l, lid0, t5, x0, t10);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], t4[r])));
	}
	if any(&t6) {
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t15 = [0u32; 32];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), a0, t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[16 + j] = (t18 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t15);
		} else {
			let t19 = splat64(a0 as usize as u64);
			t12 = i6b87902b078cd66c(l, lid0, t6, t19, x1);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t12[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `ic_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69b7e33750a67faf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u32 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(4usize) as *const u32).read_unaligned();
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	x5 = (x0.wrapping_add(24usize) as *const i64).read_unaligned();
	if ((x2) == (0u32)) {
		res = x5;
		return res;
	}
	if ((x2) == (1u32)) {
		let t0 = i9f64ced9b7cb9384(l, lid0, live, x0);
		let t1 = i889334a4d0167dda(l, lid0, live, x3);
		let t2 = i8c3f977d400ef2df(l, lid0, live, t0, (x1 as u64).wrapping_mul(x3 as u64), t1);
		res = x5.wrapping_add(t2 as i64);
		return res;
	}
	if ((x2) == (2u32)) {
		x6 = 0u32;
		x7 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
		loop {
			if !(x7.wrapping_sub(x6) > 1u32) { break; }
			x8 = x6.wrapping_add(x7).checked_div(2u32).unwrap_or(0);
			let t3 = i17b04bd68410dd2f(l, lid0, live, x0, x8);
			if ((t3) <= (x1)) {
				x6 = x8;
			} else {
				x7 = x8;
			}
		}
		let t4 = i9f64ced9b7cb9384(l, lid0, live, x0);
		let t5 = i889334a4d0167dda(l, lid0, live, x3);
		let t6 = i8c3f977d400ef2df(l, lid0, live, t4, (x6 as u64).wrapping_mul(x3 as u64), t5);
		res = x5.wrapping_add(t6 as i64);
		return res;
	}
	if ((x2) == (3u32)) {
		let t7: u64;
		if ((x3) == (0u32)) {
			t7 = 0u64;
		} else {
			let t8 = i9f64ced9b7cb9384(l, lid0, live, x0);
			let t9 = i889334a4d0167dda(l, lid0, live, x3);
			t7 = i8c3f977d400ef2df(l, lid0, live, t8, (x1 as u64).wrapping_mul(x3 as u64), t9);
		}
		x9 = t7;
		let t10 = ib8e16e74bc527b71(l, lid0, live, x1, (x0.wrapping_add(32usize) as *const i64).read_unaligned());
		res = x5.wrapping_add(t10).wrapping_add((x0.wrapping_add(40usize) as *const i64).read_unaligned()).wrapping_add(x9 as i64);
		return res;
	}
	if ((x2) == (4u32)) {
		x10 = ibe3b12774145c74b(l, lid0, live, x0);
		x11 = x1.wrapping_shr(7u32 as u32);
		let t11 = i0923fb02808295b1(l, lid0, live, (x0.wrapping_add(16usize) as *const u32).read_unaligned() as u64, x3);
		x12 = t11.wrapping_mul(64u64);
		let t12 = i889334a4d0167dda(l, lid0, live, x3);
		x13 = i8c3f977d400ef2df(l, lid0, live, x10, (x11 as u64).wrapping_mul(x3 as u64), t12);
		let t13 = i889334a4d0167dda(l, lid0, live, x4);
		x14 = i8c3f977d400ef2df(l, lid0, live, x10, x12.wrapping_add((x11 as u64).wrapping_mul(x4 as u64)), t13);
		x15 = (x14 & 127u64) as u32;
		let t14 = i9f64ced9b7cb9384(l, lid0, live, x0);
		let t15 = i889334a4d0167dda(l, lid0, live, x15);
		let t16: u64 = x14.wrapping_shr(7u64 as u32).wrapping_add(((x1 & 127u32) as u64).wrapping_mul(x15 as u64));
		x16 = i8c3f977d400ef2df(l, lid0, live, t14, t16, t15);
		res = x5.wrapping_add(x13 as i64).wrapping_add(x16 as i64);
		return res;
	}
	let t17 = i9f64ced9b7cb9384(l, lid0, live, x0);
	let t18 = i889334a4d0167dda(l, lid0, live, x4);
	x17 = i8c3f977d400ef2df(l, lid0, live, t17, (x1 as u64).wrapping_mul(x4 as u64), t18);
	let t19 = ibe3b12774145c74b(l, lid0, live, x0);
	let t20 = i889334a4d0167dda(l, lid0, live, x3);
	let t21 = i8c3f977d400ef2df(l, lid0, live, t19, x17.wrapping_mul(x3 as u64), t20);
	res = x5.wrapping_add(t21 as i64);
	return res;
}

/// `merge_encwords_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69c173de3e69ea86(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iec852aafa9026806(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iec852aafa9026806(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_passes_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69d3a52ba53042f5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let [mut x12_16, mut x12_20] = [Z1; 2];
	let mut x12_0 = Z2;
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
		let t11 = id6527c2488aacb83(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		let t20 = ix_on(live, t13);
		x12_20 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20) as *const u8, t20, 64);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t13);
		let t22 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t21, 48);
		iefd01ea829a2bbf3(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x12_0, 12u32, x12_0, x12_16, x12_20, t22, x10);
	}
}

/// `work_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69f60da5feb217b2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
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
	let t0 = i90a502af94061c4f(l, lid0, live, 560u32);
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
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_60 = x3;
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

/// `consolidate_sketch_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a3237ef549b8446(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5d9598925ef083d8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5d9598925ef083d8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_pick`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a3b36628f030456(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 64] {
    let a0: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a2: i64 = (x0 as *const i64).read_unaligned();
    let a3: u64 = (x0.wrapping_add(200usize) as *const u64).read_unaligned();
    let a4: u64 = (x0.wrapping_add(208usize) as *const u64).read_unaligned();
    let a5: u64 = (x0.wrapping_add(216usize) as *const u64).read_unaligned();
    let a6: u64 = (x0.wrapping_add(224usize) as *const u64).read_unaligned();
    let a7: u64 = (x0.wrapping_add(192usize) as *const u64).read_unaligned();
    let a8: u64 = (x0.wrapping_add(232usize) as *const u64).read_unaligned();
    let a9: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
    let a10: u32 = (x0.wrapping_add(168usize) as *const u32).read_unaligned();
    let a11: u32 = (x0.wrapping_add(172usize) as *const u32).read_unaligned();
    let a12: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a13: u32 = (x0.wrapping_add(164usize) as *const u32).read_unaligned();
    let a14: u32 = (x0.wrapping_add(80usize) as *const u32).read_unaligned();
    let a15: u32 = (x0.wrapping_add(176usize) as *const u32).read_unaligned();
    let a16: i64 = (x0.wrapping_add(24usize) as *const i64).read_unaligned();
    let a17: i64 = (x0.wrapping_add(32usize) as *const i64).read_unaligned();
    let a18: i64 = (x0.wrapping_add(184usize) as *const i64).read_unaligned();
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut x1_16: u32 = 0;
	let mut x1_20: u32 = 0;
	let mut x1_24: i64 = 0;
	let mut x1_32: i64 = 0;
	let mut x1_40: i64 = 0;
	let mut x1_48: u64 = 0;
	let mut x1_56: u64 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	if a0 {
		res = (x0.wrapping_add(96usize) as *const [u8; 64]).read_unaligned();
		return res;
	}
	let t0 = id5b56aa1e377c4f9(l, lid0, live, a1, a2);
	x1_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x1_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x1_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x1_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x1_16 = (t0.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
	x1_20 = (t0.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
	x1_24 = (t0.as_ptr().wrapping_add(24) as *const i64).read_unaligned();
	x1_32 = (t0.as_ptr().wrapping_add(32) as *const i64).read_unaligned();
	x1_40 = (t0.as_ptr().wrapping_add(40) as *const i64).read_unaligned();
	x1_48 = (t0.as_ptr().wrapping_add(48) as *const u64).read_unaligned();
	x1_56 = (t0.as_ptr().wrapping_add(56) as *const u64).read_unaligned();
	x2 = a3.wrapping_add(a4);
	x3 = a5.wrapping_add(a6);
	x4 = a7;
	let t1: u64;
	if ((x2) < (x4)) {
		t1 = x2;
	} else {
		t1 = x4;
	}
	x4 = t1;
	let t2: u64;
	if ((a8) < (x4)) {
		t2 = a8;
	} else {
		t2 = x4;
	}
	x4 = t2;
	let mut t3: bool = a9 == x3;
	if t3 {
		t3 = a9 < x4;
	}
	if t3 {
		x1_0 = 4u32;
		x1_4 = a10;
		x1_8 = a11;
		x1_12 = a1.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
		x1_48 = a5;
		x1_56 = a6;
		let mut t4 = [0u8; 64];
		(t4.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
		(t4.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
		(t4.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
		(t4.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
		(t4.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
		(t4.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
		(t4.as_mut_ptr().add(24) as *mut i64).write_unaligned(x1_24);
		(t4.as_mut_ptr().add(32) as *mut i64).write_unaligned(x1_32);
		(t4.as_mut_ptr().add(40) as *mut i64).write_unaligned(x1_40);
		(t4.as_mut_ptr().add(48) as *mut u64).write_unaligned(x1_48);
		(t4.as_mut_ptr().add(56) as *mut u64).write_unaligned(x1_56);
		res = (t4.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	if ((a9) == (x2)) {
		x1_0 = 2u32;
		x1_4 = a12;
		x1_8 = a13;
		x1_12 = a14;
		x1_48 = a3;
		x1_56 = a4;
		let mut t5 = [0u8; 64];
		(t5.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
		(t5.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
		(t5.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
		(t5.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
		(t5.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
		(t5.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
		(t5.as_mut_ptr().add(24) as *mut i64).write_unaligned(x1_24);
		(t5.as_mut_ptr().add(32) as *mut i64).write_unaligned(x1_32);
		(t5.as_mut_ptr().add(40) as *mut i64).write_unaligned(x1_40);
		(t5.as_mut_ptr().add(48) as *mut u64).write_unaligned(x1_48);
		(t5.as_mut_ptr().add(56) as *mut u64).write_unaligned(x1_56);
		res = (t5.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	let mut t6: bool = a9 == a8;
	if t6 {
		t6 = a8 < a7;
	}
	if t6 {
		x1_0 = 3u32;
		x1_4 = a15;
		x1_24 = a16;
		x1_32 = a17;
		x1_40 = a18;
		x1_48 = a8;
		let mut t7 = [0u8; 64];
		(t7.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
		(t7.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
		(t7.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
		(t7.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
		(t7.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
		(t7.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
		(t7.as_mut_ptr().add(24) as *mut i64).write_unaligned(x1_24);
		(t7.as_mut_ptr().add(32) as *mut i64).write_unaligned(x1_32);
		(t7.as_mut_ptr().add(40) as *mut i64).write_unaligned(x1_40);
		(t7.as_mut_ptr().add(48) as *mut u64).write_unaligned(x1_48);
		(t7.as_mut_ptr().add(56) as *mut u64).write_unaligned(x1_56);
		res = (t7.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	x1_0 = 1u32;
	x1_4 = a12;
	x1_48 = a7;
	let mut t8 = [0u8; 64];
	(t8.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t8.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	(t8.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t8.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	(t8.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
	(t8.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
	(t8.as_mut_ptr().add(24) as *mut i64).write_unaligned(x1_24);
	(t8.as_mut_ptr().add(32) as *mut i64).write_unaligned(x1_32);
	(t8.as_mut_ptr().add(40) as *mut i64).write_unaligned(x1_40);
	(t8.as_mut_ptr().add(48) as *mut u64).write_unaligned(x1_48);
	(t8.as_mut_ptr().add(56) as *mut u64).write_unaligned(x1_56);
	res = (t8.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `square_map_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a40d93fb5eb7b32(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i05c4c0f8f1915e02(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i05c4c0f8f1915e02(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `anti_rows_anti_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a783b4aea565965(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i361983a813197899(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i361983a813197899(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_mix`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a7b18f3f38f0fb7(l: &Launch, lid0: u32, k: R<1>, mut x0: R<1>, x1: R<2>) -> R<1> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z1;
	x2 = x1;
	let t0: R<1> = R([x2[0]]);
	let t1: R<1> = R([veorq_u32(x0[0], t0[0])]);
	let t2 = splat(2246822519u32);
	x0 = R([vmulq_u32(t1[0], t2[0])]);
	let t3 = shr64(x2, 32u64 as u32);
	let t4: R<1> = R([t3[0]]);
	let t5: R<1> = R([veorq_u32(x0[0], t4[0])]);
	let t6 = splat(3266489917u32);
	res = R([vmulq_u32(t5[0], t6[0])]);
	return res;
}

/// `ranged_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a907a1fd05b018b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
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
	let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
	if any(&t18) {
		let t19 = splat(64u32);
		let t20: R<1> = R([vmulq_u32(x5[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x4 + cat_w(t21, Z1);
		let t23: R<2>;
		let t24 = bits(&t18);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<2>, [u32; 32]>(t22);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t27 = [0u32; 32];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t25[16 + j] as u64) << 32 | t25[j] as u64) as u64 as usize as *const u8, t26[j]);
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[16 + j] = (t30 >> 32) as u32;
			}
			t23 = core::mem::transmute::<[u32; 32], R<2>>(t27);
		} else {
			t23 = icfc42eae69312c46(l, lid0, t18, t22, x6);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t18[0], t23[r], res[r])));
		live = R([vbicq_u32(live[0], t18[0])]);
	}
	if any(&live) {
		let t31 = splat(2u32);
		let t32: R<1> = R([vmulq_u32(t31[0], x5[0])]);
		let t33 = splat(64u32);
		let t34: R<1> = R([vmulq_u32(t32[0], t33[0])]);
		let t35: R<1> = R([t34[0]]);
		let t36 = x4 + cat_w(t35, Z1);
		let t37: R<2>;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t36);
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t41 = [0u32; 32];
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t39[16 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8, t40[j]);
				let t44: u64 = t43 as u64;
				t41[j] = t44 as u32;
				t41[16 + j] = (t44 >> 32) as u32;
			}
			t37 = core::mem::transmute::<[u32; 32], R<2>>(t41);
		} else {
			t37 = icfc42eae69312c46(l, lid0, live, t36, x6);
		}
		x7 = t37;
		let t45: R<1> = R([vmulq_u32(t31[0], x5[0])]);
		let t46: R<1> = R([vaddq_u32(t45[0], t16[0])]);
		let t47: R<1> = R([vmulq_u32(t46[0], t33[0])]);
		let t48: R<1> = R([t47[0]]);
		let t49 = x4 + cat_w(t48, Z1);
		let t50: R<2>;
		let t51 = bits(&live);
		if t51.count_ones() <= 2 {
			let t52 = core::mem::transmute::<R<2>, [u32; 32]>(t49);
			let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t54 = [0u32; 32];
			let mut t55 = t51;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t52[16 + j] as u64) << 32 | t52[j] as u64) as u64 as usize as *const u8, t53[j]);
				let t57: u64 = t56 as u64;
				t54[j] = t57 as u32;
				t54[16 + j] = (t57 >> 32) as u32;
			}
			t50 = core::mem::transmute::<[u32; 32], R<2>>(t54);
		} else {
			t50 = icfc42eae69312c46(l, lid0, live, t49, x6);
		}
		x8 = t50;
		let t58 = x3 + splat64(4u64);
		let t59: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
		let t60 = ldj_u32(|j| (t59[j] as *const u8) as *const u8);
		let t61: R<1> = R([t60[0]]);
		let t62 = shlv64(x7, t61);
		let t63 = t62 | x8;
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t63[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `kill_place_pass`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a932a09aea4f183(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: u32) {
	let [mut x8, mut x9] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i869658fcd4733343(l, lid0, live, x1, x2, x4, x5);
	x9 = ib1f0ea6a60d20ef6(l, lid0, live, x1, x2, x4, x5);
	let t0: R<1> = R([vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t1: R<1> = R([vaddq_u32(x8[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x3 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = x1 + splat64(x2 as u64);
	let t6 = lda_u32(t5, live);
	let t7 = icaddf96784b4e1cc(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t4);
}

/// `ranged_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ad52e982079a00c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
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
		res = i1232130a5d5eea34(l, lid0, live, t22, x6);
		return res;
	}
	let t23 = splat(2u32);
	let t24: R<1> = R([vmulq_u32(t23[0], x5[0])]);
	let t25 = splat(64u32);
	let t26: R<1> = R([vmulq_u32(t24[0], t25[0])]);
	let t27: R<1> = R([t26[0]]);
	let t28 = x4 + cat_w(t27, Z1);
	x7 = i1232130a5d5eea34(l, lid0, live, t28, x6);
	let t29: R<1> = R([vmulq_u32(t23[0], x5[0])]);
	let t30: R<1> = R([vaddq_u32(t29[0], t16[0])]);
	let t31: R<1> = R([vmulq_u32(t30[0], t25[0])]);
	let t32: R<1> = R([t31[0]]);
	let t33 = x4 + cat_w(t32, Z1);
	x8 = i1232130a5d5eea34(l, lid0, live, t33, x6);
	let t34 = x3 + splat64(4u64);
	let t35: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
	let t36 = ldj_u32(|j| (t35[j] as *const u8) as *const u8);
	let t37: R<1> = R([t36[0]]);
	let t38 = shlv64(x7, t37);
	res = t38 | x8;
	return res;
}

/// `st_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b371e870e33c626(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	res = lda_u32(t3, live);
	return res;
}

/// `replace_rows_replace_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b687f5eeebac815(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15_0: u32 = 0;
	let mut x15_4: u32 = 0;
	let mut x15_8: u64 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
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
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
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
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u32).read_unaligned();
	x15_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u64).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	let mut t15 = [0u8; 32];
	(t15.as_mut_ptr().add(0) as *mut u32).write_unaligned(x15_0);
	(t15.as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4);
	(t15.as_mut_ptr().add(8) as *mut u64).write_unaligned(x15_8);
	(t15.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
	(t15.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
	(t15.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
	(t15.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	id7579e4370b2260c(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `col_val`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b87902b078cd66c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = splat(12u32);
	let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	let t9 = lda_u32(t8, live);
	let t10: R<1> = R([t9[0]]);
	let t11 = shl64(cat_w(t10, Z1), 32u64 as u32);
	let t12: R<1> = R([t4[0]]);
	res = cat_w(t12, Z1) | t11;
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b99e02ee02ffd4b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x8] = [Z1; 4];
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
	x4 = splat(t0);
	x5 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = i38b0c436c82b1aa7(l, lid0, t1, x2, &mut x6, &mut x7);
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
			let t11 = splat(x5);
			let t12: R<1> = R([vcgeq_u32(x4[0], t11[0])]);
			let t13: R<1> = R([vbicq_u32(t8[0], t12[0])]);
			let mut t14: R<1> = t12;
			if any(&t13) {
				let t15 = splat(x3);
				let t16: R<1> = R([vaddq_u32(t15[0], x4[0])]);
				let t17 = ix_on(t13, t16);
				let t18 = ld_u8(a1 as *const u8, t17, 1);
				let t19: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t20 = splat(255u32);
				let t21: R<1> = R([vandq_u32(t19[0], t20[0])]);
				let t22: R<1> = R([vcneq_u32(t18[0], t21[0])]);
				t14 = R([vbslq_u32(t13[0], t22[0], t14[0])]);
			}
			let t23: R<1> = R([vandq_u32(t8[0], t14[0])]);
			{
				let t24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t23[0], t24[0], res[0])]);
				live = R([vbicq_u32(live[0], t23[0])]);
			}
			let t25: R<1> = R([vandq_u32(t8[0], live[0])]);
			let t26 = x9;
			x9 = x9.wrapping_add(1u32);
			let t27 = x4;
			x4 = R([vsubq_u32(x4[0], t25[0])]);
			t8 = R([vandq_u32(t8[0], live[0])]);
		}
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(x8[0], t28[0])]);
		let t30 = splat(x5);
		let t31: R<1> = R([vceqq_u32(x4[0], t30[0])]);
		let t32: R<1> = R([vandq_u32(t29[0], t31[0])]);
		res = R([vbslq_u32(live[0], t32[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `atoms_set`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bb0d06247a0251e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(x1) as u64) as usize) as *mut u64).write_unaligned(x2 as u64);
}

/// `desc_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bcaf948819ca4a6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z1;
	x5 = x2;
	loop {
		let t4: R<1> = R([vcltq_u32(x4[0], x5[0])]);
		let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
		if !any(&t5) { break; }
		let t6: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		x6 = R([vshlq_u32(t6[0], vdupq_n_s32(-1))]);
		let t7: R<1> = R([vshlq_n_u32::<5>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<27>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x3 + t9;
		let t11 = lda_u32(t10, live);
		let t12: R<1> = R([vcltq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
		if any(&t13) {
			let t14 = splat(1u32);
			x4 = R([vaddq_u32(x6[0], t14[0])]);
		} else {
			x5 = x6;
		}
	}
	let t15: R<1> = R([vcltq_u32(x4[0], x2[0])]);
	let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
	let mut t17: R<1> = t15;
	if any(&t16) {
		let t18: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t19: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t20 = cat_w(t18, t19);
		let t21 = x3 + t20;
		let t22 = lda_u32(t21, t16);
		let t23: R<1> = R([vceqq_u32(t22[0], x1[0])]);
		t17 = R([vbslq_u32(t16[0], t23[0], t17[0])]);
	}
	let mut t24 = Z2;
	let t25: R<1> = R([vandq_u32(live[0], t17[0])]);
	let t26: R<1> = R([vbicq_u32(live[0], t17[0])]);
	{
		let t27: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t28: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t29 = cat_w(t27, t28);
		let t30 = x3 + t29;
		t24 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t30[r], t24[r])));
	}
	{
		let t31 = splat64(0u64);
		t24 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t31[r], t24[r])));
	}
	res = t24;
	return res;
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

/// `merge_xpasses_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bee82857adad9e9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15 = Z1;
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
		let t11 = id6527c2488aacb83(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		x15 = i6531413071c4047c(l, lid0, live, t21, 24u32, t22);
		let t23: R<1> = R([vcltq_u32(t0[0], x15[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = i951cd31b1ec4a04a(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			let t26 = ix_on(t24, t13);
			let t27 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t26, 64);
			let t28 = ix_on(t24, t13);
			let t29 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t28, 64);
			let t30 = ix_on(t24, t13);
			let t31 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 64);
			let t32 = ix_on(t24, t13);
			let t33 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t32, 64);
			let t34: R<1>;
			let t35 = bits(&t24);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 16];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t36);
			} else {
				t34 = iafa774092d0910a3(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			}
			let t40 = bits(&t24);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 32]>(t27);
				let t42 = core::mem::transmute::<R<2>, [u32; 32]>(t29);
				let t43 = core::mem::transmute::<R<1>, [u32; 16]>(t31);
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(t33);
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
				let mut t46 = t40;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					ic391731326a70e7b(l, lid0, t47, ((t41[16 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, 24u32, ((t42[16 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j], t45[j], x10.wrapping_add(j as u32));
				}
			} else {
				i6a932a09aea4f183(l, lid0, t24, t25.as_ptr() as *const u8, 0u32, t27, 24u32, t29, t31, t33, t34, x10);
			}
		}
		let t48: R<1> = R([vbicq_u32(live[0], t23[0])]);
		if any(&t48) {
			let t49 = i99f166f8ee1450ae(l, lid0, t48, t11.as_ptr() as *const u8, 0u32, x13);
			let t50 = i90ca076c0962a76e(l, lid0, t48, t19.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x13);
			let t51 = ix_on(t48, t13);
			let t52 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t13);
			let t54 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t53, 104);
			let t55 = ix_on(t48, t13);
			let t56 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 104);
			let t57 = ix_on(t48, t13);
			let t58 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 104);
			let t59 = i73380b2fb1bbd127(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t48, t13);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 216);
			let t62 = i73380b2fb1bbd127(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t63 = ix_on(t48, t13);
			let t64 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t63, 216);
			let t65: R<1> = R([vaddq_u32(t61[0], t64[0])]);
			let t66: R<1>;
			let t67 = bits(&t48);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 16];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t71 = ibb398414e703c345(l, lid0, splat(u32::MAX), t70);
					t68[j] = t71;
				}
				t66 = core::mem::transmute::<[u32; 16], R<1>>(t68);
			} else {
				t66 = iea67eccbc5506dda(l, lid0, t48, t16.as_ptr() as *const u8, 0u32);
			}
			let t72: R<1> = R([vmulq_u32(t65[0], t66[0])]);
			let t73: R<1> = R([vsubq_u32(t0[0], x15[0])]);
			i915f649c9967d055(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t72, t73);
		}
	}
}

/// `phase_encwords`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c36dac9d849e8e1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: u32) {
	let mut x14 = [[0u8; 32]; 16];
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15] = [Z1; 12];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z1;
	x3 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t2, 192);
	let t4 = ix_on(live, t1);
	let t5 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(60u64 as usize) as *const u8, t4, 192);
	let t6: R<1> = R([t5[0]]);
	let t7 = t3 + cat_w(t6, Z1);
	x4 = lda_u32(t7, live);
	let mut t8 = live;
	loop {
		let t9 = bits(&t8);
		if t9.count_ones() <= 2 {
			let mut t10 = t9;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut x3_j: u32 = t11[j];
				let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut x4_j: u32 = t12[j];
				let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut x5_j: u32 = t13[j];
				loop {
					if !(x4_j.wrapping_sub(x3_j) > 1u32) { break; }
					x5_j = x3_j.wrapping_add(x4_j).checked_div(2u32).unwrap_or(0);
					if ((((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(192))) as usize as u64)) as u64)).wrapping_add(80u64) as *const *const u8).read_unaligned().wrapping_add((((((((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(192))) as usize as u64)) as u64)).wrapping_add(80u64)).wrapping_add(60u64) as *const u32).read_unaligned()).wrapping_add(64u32)).wrapping_add((x5_j).wrapping_mul(32u32))).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) <= ((x2).wrapping_add(j as u32))) {
						x3_j = x5_j;
					} else {
						x4_j = x5_j;
					}
				}
				let mut t14 = words1(x3);
				t14[j] = x3_j as u32;
				x3 = regs1(t14);
				let mut t15 = words1(x4);
				t15[j] = x4_j as u32;
				x4 = regs1(t15);
				let mut t16 = words1(x5);
				t16[j] = x5_j as u32;
				x5 = regs1(t16);
			}
			break;
		}
		let t17: R<1> = R([vsubq_u32(x4[0], x3[0])]);
		let t18 = splat(1u32);
		let t19: R<1> = R([vcgtq_u32(t17[0], t18[0])]);
		t8 = R([vandq_u32(t8[0], t19[0])]);
		if !any(&t8) { break; }
		let t20: R<1> = R([vaddq_u32(x3[0], x4[0])]);
		x5 = R([vshlq_u32(t20[0], vdupq_n_s32(-1))]);
		let t21 = ix_on(t8, t1);
		let t22 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t21, 192);
		let t23 = ix_on(t8, t1);
		let t24 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(60u64 as usize) as *const u8, t23, 192);
		let t25 = splat(64u32);
		let t26: R<1> = R([vaddq_u32(t24[0], t25[0])]);
		let t27 = splat(32u32);
		let t28: R<1> = R([vmulq_u32(x5[0], t27[0])]);
		let t29: R<1> = R([vaddq_u32(t26[0], t28[0])]);
		let t30 = splat(8u32);
		let t31: R<1> = R([vaddq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([t31[0]]);
		let t33 = t22 + cat_w(t32, Z1);
		let t34 = lda_u32(t33, t8);
		let t35 = iota(x2);
		let t36: R<1> = R([vcleq_u32(t34[0], t35[0])]);
		let t37: R<1> = R([vandq_u32(t8[0], t36[0])]);
		{
			x3 = R([vbslq_u32(t37[0], x5[0], x3[0])]);
		}
		let t38: R<1> = R([vbicq_u32(t8[0], t36[0])]);
		{
			x4 = R([vbslq_u32(t38[0], x5[0], x4[0])]);
		}
	}
	let t39 = ix_on(live, t1);
	let t40 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(60u64 as usize) as *const u8, t39, 192);
	let t41 = splat(64u32);
	let t42: R<1> = R([vaddq_u32(t40[0], t41[0])]);
	let t43 = splat(32u32);
	let t44: R<1> = R([vmulq_u32(x3[0], t43[0])]);
	x6 = R([vaddq_u32(t42[0], t44[0])]);
	let t45 = ix_on(live, t1);
	let t46 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t45, 192);
	let t47: R<1> = R([x6[0]]);
	let t48 = t46 + cat_w(t47, Z1);
	x7 = lda_u32(t48, live);
	let t49 = ix_on(live, t1);
	let t50 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t49, 192);
	let t51 = splat(12u32);
	let t52: R<1> = R([vaddq_u32(x6[0], t51[0])]);
	let t53: R<1> = R([t52[0]]);
	let t54 = t50 + cat_w(t53, Z1);
	x8 = lda_u32(t54, live);
	let t55 = ix_on(live, t1);
	let t56 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t55, 192);
	let t57 = splat(16u32);
	let t58: R<1> = R([vaddq_u32(x6[0], t57[0])]);
	let t59: R<1> = R([t58[0]]);
	let t60 = t56 + cat_w(t59, Z1);
	x9 = lda_u32(t60, live);
	let t61 = ix_on(live, t1);
	let t62 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t61, 192);
	let t63 = splat(20u32);
	let t64: R<1> = R([vaddq_u32(x6[0], t63[0])]);
	let t65: R<1> = R([t64[0]]);
	let t66 = t62 + cat_w(t65, Z1);
	x10 = lda_u32(t66, live);
	let t67 = ix_on(live, t1);
	let t68 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t67, 192);
	let t69 = splat(24u32);
	let t70: R<1> = R([vaddq_u32(x6[0], t69[0])]);
	let t71: R<1> = R([t70[0]]);
	let t72 = t68 + cat_w(t71, Z1);
	x11 = lda_u32(t72, live);
	let t73 = ix_on(live, t1);
	let t74 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t73, 192);
	let t75 = splat(28u32);
	let t76: R<1> = R([vaddq_u32(x6[0], t75[0])]);
	let t77: R<1> = R([t76[0]]);
	let t78 = t74 + cat_w(t77, Z1);
	x12 = lda_u32(t78, live);
	let t79 = ix_on(live, t1);
	let t80 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t79, 192);
	let t81 = splat(8u32);
	let t82: R<1> = R([vaddq_u32(x6[0], t81[0])]);
	let t83: R<1> = R([t82[0]]);
	let t84 = t80 + cat_w(t83, Z1);
	let t85 = lda_u32(t84, live);
	let t86 = iota(x2);
	x13 = R([vsubq_u32(t86[0], t85[0])]);
	let t87 = splat(1u32);
	let t88: R<1> = R([vceqq_u32(x9[0], t87[0])]);
	let mut t89 = Z1;
	let t90: R<1> = R([vandq_u32(live[0], t88[0])]);
	let t91: R<1> = R([vbicq_u32(live[0], t88[0])]);
	{
		t89 = R([vbslq_u32(t90[0], t0[0], t89[0])]);
	}
	{
		t89 = R([vbslq_u32(t91[0], x10[0], t89[0])]);
	}
	let t92 = splat(2u32);
	let t93: R<1> = R([vceqq_u32(x9[0], t92[0])]);
	let mut t94 = Z1;
	let t95: R<1> = R([vandq_u32(live[0], t93[0])]);
	let t96: R<1> = R([vbicq_u32(live[0], t93[0])]);
	{
		t94 = R([vbslq_u32(t95[0], t0[0], t94[0])]);
	}
	{
		t94 = R([vbslq_u32(t96[0], x11[0], t94[0])]);
	}
	let t97 = i38c7001976501ebb(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t89, t94, x12);
	let t98 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t98[j] != 0 { core::ptr::copy(((t97.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 32); } }
	let t99: R<1> = R([vceqq_u32(x9[0], t87[0])]);
	let t100: R<1> = R([vandq_u32(live[0], t99[0])]);
	if any(&t100) {
		let t101 = i2a78c601d071267b(l, lid0, t100, x0b.wrapping_add(80u64 as usize), x0i, x10, x11);
		let t102 = core::mem::transmute::<R<1>, [u32; 16]>(t100);
		for j in 0..16 { if t102[j] != 0 { core::ptr::copy(((t101.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 32); } }
	}
	let t103: R<1> = R([vceqq_u32(x8[0], t0[0])]);
	let mut t104 = Z1;
	let t105: R<1> = R([vandq_u32(live[0], t103[0])]);
	let t106: R<1> = R([vbicq_u32(live[0], t103[0])]);
	{
		let t107 = splat(48u32);
		t104 = R([vbslq_u32(t105[0], t107[0], t104[0])]);
	}
	{
		let t108 = splat(56u32);
		t104 = R([vbslq_u32(t106[0], t108[0], t104[0])]);
	}
	let t109: R<1> = R([vaddq_u32(x7[0], t104[0])]);
	let t110 = splat64(x1 as usize as u64);
	x15 = i9b1c3f4b861184ea(l, lid0, live, t110, t109, 8u32);
	let t111: R<1> = R([vceqq_u32(x9[0], t92[0])]);
	let mut t112 = Z1;
	let t113: R<1> = R([vandq_u32(live[0], t111[0])]);
	let t114: R<1> = R([vbicq_u32(live[0], t111[0])]);
	{
		t112 = R([vbslq_u32(t113[0], x11[0], t112[0])]);
	}
	{
		t112 = R([vbslq_u32(t114[0], t0[0], t112[0])]);
	}
	let t115 = i6dbf3ca91fd21bd2(l, lid0, live, x0b, x0i, x1, x7, x14.as_mut_ptr() as *const u8, 0u32, x8, t112, x13);
	let t116: R<1> = R([vmulq_u32(t81[0], x13[0])]);
	let t117: R<1> = R([vaddq_u32(x15[0], t116[0])]);
	let t118 = words1(t117);
	stj_u64(live, t115, |j| (x1 as *mut u8).add(t118[j] as usize * 1));
}

/// `consolidate_passes_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c657faeab41b8e6(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_44);
	return res;
}

