//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_retract_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i534e0fc25b3b7e31(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iabf9c24c955fa955(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iabf9c24c955fa955(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_is_test`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i535375b3349342fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>, x7: R<1>, x8: R<1>, x9: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x16: u32 = 0;
	let [mut x14, mut x15, mut x17, mut x18, mut x20] = [Z1; 5];
	let [mut x10, mut x11, mut x12, mut x13, mut x19] = [Z2; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x10 = i28f2cc2fe7408237(l, lid0, live, x0, x6);
	x11 = ia88efc4e3f2d8073(l, lid0, live, x0, x6);
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(4u32);
	x12 = ie66e47c31f67939d(l, lid0, live, t0, t1, x6, t2);
	let t3 = splat(5u32);
	x13 = ie66e47c31f67939d(l, lid0, live, t0, t1, x6, t3);
	x14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x15 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x16 = 0u32;
	x17 = i1a5493a2aded57ce(l, lid0, live, x0, x4, x5, x10, x11);
	let mut t4 = live;
	loop {
		let t5 = splat(x16);
		let t6: R<1> = R([vcltq_u32(t5[0], x17[0])]);
		t4 = R([vandq_u32(t4[0], t6[0])]);
		if !any(&t4) { break; }
		let t7 = splat(x16);
		x18 = i5df711292f71c72e(l, lid0, t4, x0, x4, x5, x10, x11, t7);
		let t8 = splat(4294967295u32);
		let t9: R<1> = R([vceqq_u32(x18[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(t4[0], t9[0])]);
		{
			let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t10[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t12: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t12) {
			let t13 = cat_w(lo(x18), Z1);
			x20 = ic528e7dee18a5e47(l, lid0, t12, x0, x4, t13, &mut x19);
			let t14 = Z1;
			let t15: R<1> = R([vceqq_u32(x20[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(t12[0], t15[0])]);
			{
				let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t16[0], t17[0], res[0])]);
				live = R([vbicq_u32(live[0], t16[0])]);
			}
			let t18: R<1> = R([vandq_u32(t12[0], live[0])]);
			if any(&t18) {
				let t19 = splat(1u32);
				let t20: R<1> = R([vceqq_u32(x20[0], t19[0])]);
				let t21: R<1> = R([vandq_u32(t18[0], t20[0])]);
				let mut t22: R<1> = t20;
				if any(&t21) {
					let t23: R<1>;
					let t24 = bits(&t21);
					if t24.count_ones() <= 2 {
						let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
						let t27 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
						let mut t28 = [0u32; 8];
						let mut t29 = t24;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							let t30 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t25[j], t26[j], ((t27[8 + j] as u64) << 32 | t27[j] as u64) as i64);
							t28[j] = t30;
						}
						t23 = core::mem::transmute::<[u32; 8], R<1>>(t28);
					} else {
						t23 = i942dc814623c258a(l, lid0, t21, x1, x2, x3, x19);
					}
					let t31: R<1> = R([vceqq_u32(t23[0], t8[0])]);
					t22 = R([vbslq_u32(t21[0], t31[0], t22[0])]);
				}
				let t32: R<1> = R([vandq_u32(t18[0], t22[0])]);
				{
					let t33 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x14 = R([vbslq_u32(t32[0], t33[0], x14[0])]);
				}
				let t34 = splat(6u32);
				let t35: R<1> = R([vceqq_u32(x20[0], t34[0])]);
				let t36: R<1> = R([vandq_u32(t18[0], t35[0])]);
				{
					let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x15 = R([vbslq_u32(t36[0], t37[0], x15[0])]);
				}
			}
		}
		let t38: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t39 = x16;
		x16 = x16.wrapping_add(1u32);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	if any(&live) {
		let t40: R<1> = R([vandq_u32(live[0], x14[0])]);
		{
			let t41 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t40[0], t41[0], res[0])]);
			live = R([vbicq_u32(live[0], t40[0])]);
		}
		if any(&live) {
			let t42: R<2>;
			let t43 = bits(&live);
			if t43.count_ones() <= 2 {
				let mut t44 = [0u32; 16];
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 23u32);
					let t47: u64 = t46 as u64;
					t44[j] = t47 as u32;
					t44[8 + j] = (t47 >> 32) as u32;
				}
				t42 = core::mem::transmute::<[u32; 16], R<2>>(t44);
			} else {
				let t48 = i33c18fc931fb820f(l, lid0, live, x1, 23u32);
				t42 = splat64(t48 as u64);
			}
			let t49 = eq64(x12, t42);
			let t50: R<1> = R([vandq_u32(live[0], t49[0])]);
			{
				let t51: R<1> = R([vmvnq_u32(x15[0])]);
				res = R([vbslq_u32(t50[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], t50[0])]);
			}
			if any(&live) {
				let t52: R<2>;
				let t53 = bits(&live);
				if t53.count_ones() <= 2 {
					let mut t54 = [0u32; 16];
					let mut t55 = t53;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 22u32);
						let t57: u64 = t56 as u64;
						t54[j] = t57 as u32;
						t54[8 + j] = (t57 >> 32) as u32;
					}
					t52 = core::mem::transmute::<[u32; 16], R<2>>(t54);
				} else {
					let t58 = i33c18fc931fb820f(l, lid0, live, x1, 22u32);
					t52 = splat64(t58 as u64);
				}
				let t59 = eq64(x12, t52);
				let t60: R<1> = R([vbicq_u32(live[0], t59[0])]);
				let mut t61: R<1> = t59;
				if any(&t60) {
					let t62: R<1> = R([vmvnq_u32(x7[0])]);
					let t63: R<1> = R([vandq_u32(x15[0], t62[0])]);
					let t64: R<1> = R([vmvnq_u32(x8[0])]);
					let t65: R<1> = R([vandq_u32(t63[0], t64[0])]);
					let t66: R<1> = R([vbicq_u32(t60[0], t65[0])]);
					let mut t67: R<1> = t65;
					if any(&t66) {
						let t68: R<1> = R([vmvnq_u32(x7[0])]);
						let t69: R<1> = R([vandq_u32(t66[0], t68[0])]);
						let mut t70: R<1> = t68;
						if any(&t69) {
							let t71 = eq64(x13, x9);
							let t72: R<1> = R([vbicq_u32(t69[0], t71[0])]);
							let mut t73: R<1> = t71;
							if any(&t72) {
								let t74 = i754acf1eb9c44677(l, lid0, t72, x0, x13);
								t73 = R([vbslq_u32(t72[0], t74[0], t73[0])]);
							}
							t70 = R([vbslq_u32(t69[0], t73[0], t70[0])]);
						}
						t67 = R([vbslq_u32(t66[0], t70[0], t67[0])]);
					}
					let t75: R<1> = R([vmvnq_u32(t67[0])]);
					t61 = R([vbslq_u32(t60[0], t75[0], t61[0])]);
				}
				res = R([vbslq_u32(live[0], t61[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `ic_lower_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5383e6322176828e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<1> {
	let [mut x2, mut x3, mut x4] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = i2e9b44fd035b876b(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x4 = R([vshlq_u32(t2[0], vdupq_n_s32(-1))]);
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 16], R<2>>(t7);
		} else {
			t3 = i2cab3e7538638aa3(l, lid0, t0, x0, x4);
		}
		let t11 = lt64s(t3, x1);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(1u32);
			let t14: R<1> = R([vaddq_u32(x4[0], t13[0])]);
			x2 = R([vbslq_u32(t12[0], t14[0], x2[0])]);
		}
		let t15: R<1> = R([vbicq_u32(t0[0], t11[0])]);
		{
			x3 = R([vbslq_u32(t15[0], x4[0], x3[0])]);
		}
	}
	res = x2;
	return res;
}

/// `pl_kf`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5391153c96c81272(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> [u8; 40] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
    let a2: u64 = (x1.wrapping_add(16usize) as *const u64).read_unaligned();
    let a3: u64 = (x1.wrapping_add(24usize) as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(32usize) as *const u64).read_unaligned();
    let a5: u64 = (x1.wrapping_add(40usize) as *const u64).read_unaligned();
    let a6: u64 = (x1.wrapping_add(48usize) as *const u64).read_unaligned();
    let a7: u64 = (x1.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut live = k;
	let mut res: [u8; 40] = [0u8; 40];
	if !any(&live) { return res; }
	x2_0 = arg0;
	x2_8 = if6753cef51633a2d(l, lid0, live, a0);
	x2_12 = if6753cef51633a2d(l, lid0, live, a1);
	x2_16 = if6753cef51633a2d(l, lid0, live, a2);
	x2_20 = if6753cef51633a2d(l, lid0, live, a3);
	x2_24 = if6753cef51633a2d(l, lid0, live, a4);
	x2_28 = if6753cef51633a2d(l, lid0, live, a5);
	x2_32 = if6753cef51633a2d(l, lid0, live, a6);
	x2_36 = if6753cef51633a2d(l, lid0, live, a7);
	let mut t0 = [0u8; 40];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	res = (t0.as_ptr() as *const [u8; 40]).read_unaligned();
	return res;
}

/// `wave_head_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5391d1c7606c4710(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
				let t33 = i556270d6317fc0ac(l, lid0, live, arg1, t31, t32, 5u32, x19, 2u32);
				let t34 = splat(x19.wrapping_mul(8u32));
				let t35: R<1> = R([vaddq_u32(t34[0], x21[0])]);
				let t36 = splat64(x14 as usize as u64);
				x26 = i34384edc517d1117(l, lid0, live, t36, t35);
				let t37 = i1dfa2587f22159a6(l, lid0, live, x11, x14, x15, t0, x18);
				let t38 = splat(4294967295u32);
				let t39: R<1> = R([vcneq_u32(t37[0], t38[0])]);
				let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
				if any(&t40) {
					x27 = i42fbc957328efd9a(l, lid0, t40, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, x16, x10, x18, x19);
					let t41: R<1> = R([vceqq_u32(x27[0], t38[0])]);
					let t42: R<1> = R([vandq_u32(t40[0], t41[0])]);
					{
						live = R([vbicq_u32(live[0], t42[0])]);
					}
					let t43: R<1> = R([vandq_u32(t40[0], live[0])]);
					if any(&t43) {
						let t44 = splat(4u32);
						let t45: R<1> = R([vmulq_u32(t44[0], x27[0])]);
						let t46 = splat(2u32);
						let t47: R<1> = R([vaddq_u32(t45[0], t46[0])]);
						let t48: R<1> = R([vmulq_u32(t44[0], t47[0])]);
						let t49 = splat(384u32);
						let t50: R<1> = R([vaddq_u32(t49[0], t48[0])]);
						let t51 = ix_on(t43, t50);
						let t52 = ld_u32(x16 as *const u8, t51, 1);
						x28 = cat_w(lo(t52), Z1);
						let t53: R<1> = R([vmulq_u32(t44[0], x27[0])]);
						let t54 = splat(1u32);
						let t55: R<1> = R([vaddq_u32(t53[0], t54[0])]);
						let t56: R<1> = R([vmulq_u32(t44[0], t55[0])]);
						let t57: R<1> = R([vaddq_u32(t49[0], t56[0])]);
						let t58 = ix_on(t43, t57);
						let t59 = ld_u32(x16 as *const u8, t58, 1);
						let t60 = sx64(t59);
						x29 = x28 + t60;
						let t61: R<1> = R([vcneq_u32(x23[0], t29[0])]);
						let t62 = splat(268435454u32);
						let t63: R<1> = R([vcneq_u32(x23[0], t62[0])]);
						let t64: R<1> = R([vandq_u32(t61[0], t63[0])]);
						let t65: R<1> = R([vandq_u32(t43[0], t64[0])]);
						if any(&t65) {
							let t66 = splat(5u32);
							let t67: R<1> = R([vaddq_u32(t66[0], x21[0])]);
							let t68 = ix_on(t65, t67);
							let t69 = arg1 as *const u32;
							let mut t70 = Z1;
							let t71 = words1(t68);
							t70 = ldj_u32(|j| t69.add(t71[j] as usize) as *const u8);
							let t72: R<2>;
							let t73 = bits(&t65);
							if t73.count_ones() <= 2 {
								let t74 = core::mem::transmute::<R<1>, [u32; 8]>(t70);
								let mut t75 = [0u32; 16];
								let mut t76 = t73;
								while t76 != 0 {
									let j = t76.trailing_zeros() as usize;
									t76 &= t76 - 1;
									let t77 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t74[j]);
									let t78: u64 = t77 as usize as u64;
									t75[j] = t78 as u32;
									t75[8 + j] = (t78 >> 32) as u32;
								}
								t72 = core::mem::transmute::<[u32; 16], R<2>>(t75);
							} else {
								let t79 = splat64(arg0 as usize as u64);
								t72 = i46ba30499d95dd4a(l, lid0, t65, t79, t70);
							}
							x30 = t72;
							let t80 = addrs_w(x30, t65);
							x31 = 0u32;
							let mut t81 = t65;
							loop {
								let t82 = splat(x31);
								let t83: R<1> = R([vcltq_u32(t82[0], x24[0])]);
								t81 = R([vandq_u32(t81[0], t83[0])]);
								if !any(&t81) { break; }
								let t84 = id1dfcf1e31323906(l, lid0, t81, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, t0, x22, x31);
								let t85 = bits(&t81);
								if t85.count_ones() <= 2 {
									let t86 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
									let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t88 = core::mem::transmute::<R<2>, [u32; 16]>(t84);
									let mut t89 = t85;
									while t89 != 0 {
										let j = t89.trailing_zeros() as usize;
										t89 &= t89 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t87[j], x31, ((t88[8 + j] as u64) << 32 | t88[j] as u64) as i64);
									}
								} else {
									let t90 = splat(x31);
									ieada0311f9031904(l, lid0, t81, x30, x23, t90, t84);
								}
								let t91: R<1> = R([vandq_u32(t81[0], live[0])]);
								let t92 = x31;
								x31 = x31.wrapping_add(1u32);
							}
							let t93: R<1> = R([vandq_u32(t65[0], x26[0])]);
							if any(&t93) {
								let t94 = i1d33e4773952f759(l, lid0, t93, arg0, x11, x14, t33.as_ptr(), x15, x10);
								let t95 = bits(&t93);
								if t95.count_ones() <= 2 {
									let t96 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
									let t97 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t99 = core::mem::transmute::<R<2>, [u32; 16]>(t94);
									let mut t100 = t95;
									while t100 != 0 {
										let j = t100.trailing_zeros() as usize;
										t100 &= t100 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j], t98[j], ((t99[8 + j] as u64) << 32 | t99[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t93, x30, x23, x24, t94);
								}
							}
							let t101 = eq64(x28, splat64(0i64 as u64));
							let mut t102 = Z1;
							let t103: R<1> = R([vandq_u32(t65[0], t101[0])]);
							let t104: R<1> = R([vbicq_u32(t65[0], t101[0])]);
							{
								let t105 = splat(1i32 as u32);
								t102 = R([vbslq_u32(t103[0], t105[0], t102[0])]);
							}
							{
								let t106 = splat((-1i32) as u32);
								t102 = R([vbslq_u32(t104[0], t106[0], t102[0])]);
							}
							iaee5656c67a2d849(l, lid0, t65, x30, x23, t102);
						}
						let t107: R<1> = R([vmulq_u32(t44[0], x27[0])]);
						let t108: R<1> = R([vaddq_u32(t107[0], t12[0])]);
						let t109: R<1> = R([vmulq_u32(t44[0], t108[0])]);
						let t110: R<1> = R([vaddq_u32(t49[0], t109[0])]);
						let t111 = ix_on(t43, t110);
						x32 = ld_u32(x16 as *const u8, t111, 1);
						let t112 = eq64(x28, x29);
						let t113: R<1> = R([vceqq_u32(x32[0], t29[0])]);
						let t114: R<1> = R([vorrq_u32(t112[0], t113[0])]);
						let t115: R<1> = R([vandq_u32(t43[0], t114[0])]);
						{
							live = R([vbicq_u32(live[0], t115[0])]);
						}
						let t116: R<1> = R([vandq_u32(t43[0], live[0])]);
						if any(&t116) {
							let t117: R<1>;
							let t118 = bits(&t116);
							if t118.count_ones() <= 2 {
								let mut t119 = [0u32; 8];
								let mut t120 = t118;
								while t120 != 0 {
									let j = t120.trailing_zeros() as usize;
									t120 &= t120 - 1;
									let t121 = i40475e6f4363a50f(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x18);
									t119[j] = vgetq_lane_u32::<0>(t121[0]);
								}
								t117 = core::mem::transmute::<[u32; 8], R<1>>(t119);
							} else {
								t117 = if32fd5c7eb1b1666(l, lid0, t116, x11, x14, x15, x10, x18);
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
									let t133 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t130[j]);
									let t134: u64 = t133 as usize as u64;
									t131[j] = t134 as u32;
									t131[8 + j] = (t134 >> 32) as u32;
								}
								t128 = core::mem::transmute::<[u32; 16], R<2>>(t131);
							} else {
								let t135 = splat64(arg0 as usize as u64);
								t128 = i46ba30499d95dd4a(l, lid0, t116, t135, t126);
							}
							x33 = t128;
							let t136 = addrs_w(x33, t116);
							let t137 = lt64s(splat64(0i64 as u64), x28);
							let t138: R<1> = R([vandq_u32(t116[0], t137[0])]);
							if any(&t138) {
								x34 = 0u32;
								let mut t139 = t138;
								loop {
									let t140 = splat(x34);
									let t141: R<1> = R([vcltq_u32(t140[0], x24[0])]);
									t139 = R([vandq_u32(t139[0], t141[0])]);
									if !any(&t139) { break; }
									let t142 = id1dfcf1e31323906(l, lid0, t139, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, t0, x22, x34);
									let t143 = bits(&t139);
									if t143.count_ones() <= 2 {
										let t144 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
										let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
										let t146 = core::mem::transmute::<R<2>, [u32; 16]>(t142);
										let mut t147 = t143;
										while t147 != 0 {
											let j = t147.trailing_zeros() as usize;
											t147 &= t147 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t144[8 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j], x34, ((t146[8 + j] as u64) << 32 | t146[j] as u64) as i64);
										}
									} else {
										let t148 = splat(x34);
										ieada0311f9031904(l, lid0, t139, x33, x32, t148, t142);
									}
									let t149: R<1> = R([vandq_u32(t139[0], live[0])]);
									let t150 = x34;
									x34 = x34.wrapping_add(1u32);
								}
								let t151 = bits(&t138);
								if t151.count_ones() <= 2 {
									let t152 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
									let t153 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
									let t154 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t155 = core::mem::transmute::<R<2>, [u32; 16]>(x28);
									let mut t156 = t151;
									while t156 != 0 {
										let j = t156.trailing_zeros() as usize;
										t156 &= t156 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t152[8 + j] as u64) << 32 | t152[j] as u64) as usize as *const u8, t153[j], t154[j], ((t155[8 + j] as u64) << 32 | t155[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t138, x33, x32, x24, x28);
								}
								let t157 = splat((-1i32) as u32);
								iaee5656c67a2d849(l, lid0, t138, x33, x32, t157);
								let t158 = x32;
								x32 = R([vsubq_u32(x32[0], t138[0])]);
							}
							let t159 = lt64s(splat64(0i64 as u64), x29);
							let t160: R<1> = R([vandq_u32(t116[0], t159[0])]);
							if any(&t160) {
								x35 = 0u32;
								let mut t161 = t160;
								loop {
									let t162 = splat(x35);
									let t163: R<1> = R([vcltq_u32(t162[0], x24[0])]);
									t161 = R([vandq_u32(t161[0], t163[0])]);
									if !any(&t161) { break; }
									let t164 = id1dfcf1e31323906(l, lid0, t161, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, t0, x22, x35);
									let t165 = bits(&t161);
									if t165.count_ones() <= 2 {
										let t166 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
										let t167 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
										let t168 = core::mem::transmute::<R<2>, [u32; 16]>(t164);
										let mut t169 = t165;
										while t169 != 0 {
											let j = t169.trailing_zeros() as usize;
											t169 &= t169 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t166[8 + j] as u64) << 32 | t166[j] as u64) as usize as *const u8, t167[j], x35, ((t168[8 + j] as u64) << 32 | t168[j] as u64) as i64);
										}
									} else {
										let t170 = splat(x35);
										ieada0311f9031904(l, lid0, t161, x33, x32, t170, t164);
									}
									let t171: R<1> = R([vandq_u32(t161[0], live[0])]);
									let t172 = x35;
									x35 = x35.wrapping_add(1u32);
								}
								let t173 = bits(&t160);
								if t173.count_ones() <= 2 {
									let t174 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
									let t175 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
									let t176 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t177 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
									let mut t178 = t173;
									while t178 != 0 {
										let j = t178.trailing_zeros() as usize;
										t178 &= t178 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t174[8 + j] as u64) << 32 | t174[j] as u64) as usize as *const u8, t175[j], t176[j], ((t177[8 + j] as u64) << 32 | t177[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t160, x33, x32, x24, x29);
								}
								let t179 = splat(1i32 as u32);
								iaee5656c67a2d849(l, lid0, t160, x33, x32, t179);
							}
							live = R([vbicq_u32(live[0], t116[0])]);
						}
					}
				}
				if any(&live) {
					let t180: R<1> = R([vceqq_u32(x23[0], t29[0])]);
					let t181: R<1> = R([vandq_u32(live[0], t180[0])]);
					{
						live = R([vbicq_u32(live[0], t181[0])]);
					}
					if any(&live) {
						let t182 = splat64(x15 as usize as u64);
						let t183 = splat(2u32);
						let t184 = i5eb6b67aede8ef98(l, lid0, live, t182, t0, t183);
						let t185 = ix_on(live, t184);
						x36 = ld_u32(x15 as *const u8, t185, 1);
						let t186 = i3c9670dfa41a49a7(l, lid0, live, x11, x14, x15, t0, x18, x19);
						x37 = ib9f607ab8dcdbc42(l, lid0, live, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, x16, t0, x22, t186, x18, x19);
						let t187 = splat(if (t33.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
						x38 = R([vandq_u32(x26[0], t187[0])]);
						let t188: R<1> = R([vandq_u32(live[0], x38[0])]);
						if any(&t188) {
							let t189 = i8a16fafe44a52356(l, lid0, t188, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, t0, x22, x39.as_mut_ptr() as *const u8, 0u32);
						}
						let t190 = splat(0i32 as u32);
						let t191: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x36[0]), vreinterpretq_s32_u32(t190[0]))]);
						let t192: R<1> = R([vandq_u32(live[0], t191[0])]);
						if any(&t192) {
							let t193: R<2>;
							let t194 = bits(&t192);
							if t194.count_ones() <= 2 {
								let mut t195 = [0u32; 16];
								let mut t196 = t194;
								while t196 != 0 {
									let j = t196.trailing_zeros() as usize;
									t196 &= t196 - 1;
									let t197 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t198: u64 = t197 as usize as u64;
									t195[j] = t198 as u32;
									t195[8 + j] = (t198 >> 32) as u32;
								}
								t193 = core::mem::transmute::<[u32; 16], R<2>>(t195);
							} else {
								let t199 = i23fa898e87babca6(l, lid0, t192, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t193 = splat64(t199 as usize as u64);
							}
							x40 = t193;
							let t200 = addrs_w(x40, t192);
							x41 = ia830ca895ab50ba2(l, lid0, t192, arg0, x14, x16, x37, x24, x20);
							let t201 = splat(8u32);
							let t202: R<1> = R([vmulq_u32(t201[0], x23[0])]);
							let t203: R<1> = R([vaddq_u32(t202[0], t23[0])]);
							let t204 = splat(4u32);
							let t205: R<1> = R([vmulq_u32(t204[0], t203[0])]);
							let t206 = splat(480u32);
							let t207: R<1> = R([vaddq_u32(t206[0], t205[0])]);
							let t208: R<1> = R([t207[0]]);
							let t209 = x40 + cat_w(t208, Z1);
							sta_u32(t209, t192, x20);
							let t210: R<1> = R([vmulq_u32(t201[0], x23[0])]);
							let t211 = splat(1u32);
							let t212: R<1> = R([vaddq_u32(t210[0], t211[0])]);
							let t213: R<1> = R([vmulq_u32(t204[0], t212[0])]);
							let t214: R<1> = R([vaddq_u32(t206[0], t213[0])]);
							let t215: R<1> = R([t214[0]]);
							let t216 = x40 + cat_w(t215, Z1);
							sta_u32(t216, t192, x41);
							let t217: R<1> = R([vmulq_u32(t201[0], x23[0])]);
							let t218: R<1> = R([vaddq_u32(t217[0], t183[0])]);
							let t219: R<1> = R([vmulq_u32(t204[0], t218[0])]);
							let t220: R<1> = R([vaddq_u32(t206[0], t219[0])]);
							let t221: R<1> = R([t220[0]]);
							let t222 = x40 + cat_w(t221, Z1);
							sta_u32(t222, t192, t23);
							let t223: R<1> = R([vmulq_u32(t201[0], x23[0])]);
							let t224: R<1> = R([vaddq_u32(t223[0], t12[0])]);
							let t225: R<1> = R([vmulq_u32(t204[0], t224[0])]);
							let t226: R<1> = R([vaddq_u32(t206[0], t225[0])]);
							let t227: R<1> = R([t226[0]]);
							let t228 = x40 + cat_w(t227, Z1);
							sta_u32(t228, t192, t29);
							let mut t229 = Z1;
							let t230: R<1> = R([vandq_u32(t192[0], x38[0])]);
							let t231: R<1> = R([vbicq_u32(t192[0], x38[0])]);
							if any(&t230) {
								let t232: R<1>;
								let t233 = bits(&t230);
								if t233.count_ones() <= 2 {
									let t234 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
									let mut t235 = [0u32; 8];
									let mut t236 = t233;
									while t236 != 0 {
										let j = t236.trailing_zeros() as usize;
										t236 &= t236 - 1;
										let t237 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t234[j], 2u32);
										t235[j] = t237;
									}
									t232 = core::mem::transmute::<[u32; 8], R<1>>(t235);
								} else {
									let t238 = splat64(x14 as usize as u64);
									t232 = i5fc9e3d704c246fd(l, lid0, t230, t238, x20, 2u32);
								}
								let t239: R<1>;
								let t240 = bits(&t230);
								if t240.count_ones() <= 2 {
									let t241 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
									let mut t242 = [0u32; 8];
									let mut t243 = t240;
									while t243 != 0 {
										let j = t243.trailing_zeros() as usize;
										t243 &= t243 - 1;
										let t244 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t241[j], 1u32);
										t242[j] = t244;
									}
									t239 = core::mem::transmute::<[u32; 8], R<1>>(t242);
								} else {
									let t245 = splat64(x14 as usize as u64);
									t239 = i5fc9e3d704c246fd(l, lid0, t230, t245, x20, 1u32);
								}
								let t246: R<1> = R([vsubq_u32(t239[0], t211[0])]);
								let t247 = splat64(arg0 as usize as u64);
								let t248 = i726eb9c947aab882(l, lid0, t230, t247, t232, x41, t246);
								let t249: R<1> = R([t248[0]]);
								t229 = R([vbslq_u32(t230[0], t249[0], t229[0])]);
							}
							{
								t229 = R([vbslq_u32(t231[0], t23[0], t229[0])]);
							}
							let t250: R<1> = R([vmulq_u32(t201[0], x23[0])]);
							let t251: R<1> = R([vaddq_u32(t250[0], t204[0])]);
							let t252: R<1> = R([vmulq_u32(t204[0], t251[0])]);
							let t253: R<1> = R([vaddq_u32(t206[0], t252[0])]);
							let t254: R<1> = R([t253[0]]);
							let t255 = x40 + cat_w(t254, Z1);
							sta_u32(t255, t192, t229);
							let mut t256 = Z1;
							let t257: R<1> = R([vandq_u32(t192[0], x38[0])]);
							let t258: R<1> = R([vbicq_u32(t192[0], x38[0])]);
							{
								t256 = R([vbslq_u32(t257[0], t211[0], t256[0])]);
							}
							{
								t256 = R([vbslq_u32(t258[0], t23[0], t256[0])]);
							}
							let t259: R<1> = R([vmulq_u32(t201[0], x23[0])]);
							let t260 = splat(5u32);
							let t261: R<1> = R([vaddq_u32(t259[0], t260[0])]);
							let t262: R<1> = R([vmulq_u32(t204[0], t261[0])]);
							let t263: R<1> = R([vaddq_u32(t206[0], t262[0])]);
							let t264: R<1> = R([t263[0]]);
							let t265 = x40 + cat_w(t264, Z1);
							sta_u32(t265, t192, t256);
							let t266: R<1> = R([vmulq_u32(t201[0], x23[0])]);
							let t267: R<1> = R([vaddq_u32(t266[0], t16[0])]);
							let t268: R<1> = R([vmulq_u32(t204[0], t267[0])]);
							let t269: R<1> = R([vaddq_u32(t206[0], t268[0])]);
							let t270: R<1> = R([t269[0]]);
							let t271 = x40 + cat_w(t270, Z1);
							sta_u32(t271, t192, t23);
							let t272: R<1> = R([vmulq_u32(t201[0], x23[0])]);
							let t273 = splat(7u32);
							let t274: R<1> = R([vaddq_u32(t272[0], t273[0])]);
							let t275: R<1> = R([vmulq_u32(t204[0], t274[0])]);
							let t276: R<1> = R([vaddq_u32(t206[0], t275[0])]);
							let t277: R<1> = R([t276[0]]);
							let t278 = x40 + cat_w(t277, Z1);
							sta_u32(t278, t192, t23);
							let t279: R<1> = R([vandq_u32(t192[0], x38[0])]);
							if any(&t279) {
								let t280: R<2>;
								let t281 = bits(&t279);
								if t281.count_ones() <= 2 {
									let mut t282 = [0u32; 16];
									let mut t283 = t281;
									while t283 != 0 {
										let j = t283.trailing_zeros() as usize;
										t283 &= t283 - 1;
										let t284 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t285: u64 = t284 as usize as u64;
										t282[j] = t285 as u32;
										t282[8 + j] = (t285 >> 32) as u32;
									}
									t280 = core::mem::transmute::<[u32; 16], R<2>>(t282);
								} else {
									let t286 = i23fa898e87babca6(l, lid0, t279, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t280 = splat64(t286 as usize as u64);
								}
								let t287: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t288 = splat(2147483648u32);
								let t289: R<1> = R([vorrq_u32(t288[0], t287[0])]);
								let t290: R<1> = R([vaddq_u32(x23[0], t211[0])]);
								let t291: R<1> = R([vorrq_u32(t289[0], t290[0])]);
								let t292 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								i916126a5d765941f(l, lid0, t279, arg0, x14, t33.as_ptr(), t280, x21, x39.as_mut_ptr() as *const u8, 0u32, x24, t292, t291);
							}
							live = R([vbicq_u32(live[0], t192[0])]);
						}
						if any(&live) {
							let t293 = splat(5u32);
							let t294: R<1> = R([vaddq_u32(t293[0], x21[0])]);
							let t295 = ix_on(live, t294);
							let t296 = arg1 as *const u32;
							let mut t297 = Z1;
							let t298 = words1(t295);
							t297 = ldj_u32(|j| t296.add(t298[j] as usize) as *const u8);
							let t299 = splat64(arg0 as usize as u64);
							x42 = i46ba30499d95dd4a(l, lid0, live, t299, t297);
							let t300 = addrs_w(x42, live);
							x43 = 0u32;
							let mut t301 = live;
							loop {
								let t302 = splat(x43);
								let t303: R<1> = R([vcltq_u32(t302[0], x24[0])]);
								t301 = R([vandq_u32(t301[0], t303[0])]);
								if !any(&t301) { break; }
								let t304 = id1dfcf1e31323906(l, lid0, t301, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, t0, x22, x43);
								let t305 = bits(&t301);
								if t305.count_ones() <= 2 {
									let t306 = core::mem::transmute::<R<2>, [u32; 16]>(x42);
									let t307 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t308 = core::mem::transmute::<R<2>, [u32; 16]>(t304);
									let mut t309 = t305;
									while t309 != 0 {
										let j = t309.trailing_zeros() as usize;
										t309 &= t309 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t306[8 + j] as u64) << 32 | t306[j] as u64) as usize as *const u8, t307[j], x43, ((t308[8 + j] as u64) << 32 | t308[j] as u64) as i64);
									}
								} else {
									let t310 = splat(x43);
									ieada0311f9031904(l, lid0, t301, x42, x23, t310, t304);
								}
								let t311: R<1> = R([vandq_u32(t301[0], live[0])]);
								let t312 = x43;
								x43 = x43.wrapping_add(1u32);
							}
							let t313: R<1> = R([vandq_u32(live[0], x26[0])]);
							if any(&t313) {
								let t314 = splat(4u32);
								let t315: R<1> = R([vmulq_u32(t314[0], x37[0])]);
								let t316: R<1> = R([vaddq_u32(t315[0], t183[0])]);
								let t317: R<1> = R([vmulq_u32(t314[0], t316[0])]);
								let t318 = splat(384u32);
								let t319: R<1> = R([vaddq_u32(t318[0], t317[0])]);
								let t320 = ix_on(t313, t319);
								let t321 = ld_u32(x16 as *const u8, t320, 1);
								let t322: R<1> = R([vsubq_u32(t38[0], t321[0])]);
								let t323 = bits(&t313);
								if t323.count_ones() <= 2 {
									let t324 = core::mem::transmute::<R<2>, [u32; 16]>(x42);
									let t325 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t326 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t327 = core::mem::transmute::<R<1>, [u32; 8]>(t322);
									let mut t328 = t323;
									while t328 != 0 {
										let j = t328.trailing_zeros() as usize;
										t328 &= t328 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t324[8 + j] as u64) << 32 | t324[j] as u64) as usize as *const u8, t325[j], t326[j], ((t327[j] as usize).wrapping_mul(1) as u64) as i64);
									}
								} else {
									let t329 = cat_w(lo(t322), Z1);
									ieada0311f9031904(l, lid0, t313, x42, x23, x24, t329);
								}
							}
							iaee5656c67a2d849(l, lid0, live, x42, x23, x36);
							let t330: R<1> = R([vandq_u32(live[0], x38[0])]);
							if any(&t330) {
								let t331: R<2>;
								let t332 = bits(&t330);
								if t332.count_ones() <= 2 {
									let mut t333 = [0u32; 16];
									let mut t334 = t332;
									while t334 != 0 {
										let j = t334.trailing_zeros() as usize;
										t334 &= t334 - 1;
										let t335 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t336: u64 = t335 as usize as u64;
										t333[j] = t336 as u32;
										t333[8 + j] = (t336 >> 32) as u32;
									}
									t331 = core::mem::transmute::<[u32; 16], R<2>>(t333);
								} else {
									let t337 = i23fa898e87babca6(l, lid0, t330, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t331 = splat64(t337 as usize as u64);
								}
								let t338 = ia830ca895ab50ba2(l, lid0, t330, arg0, x14, x16, x37, x24, x20);
								let t339: R<1> = R([vcneq_u32(t338[0], t38[0])]);
								let t340: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t341 = splat(1u32);
								let t342: R<1> = R([vaddq_u32(x23[0], t341[0])]);
								let t343: R<1> = R([vorrq_u32(t340[0], t342[0])]);
								i916126a5d765941f(l, lid0, t330, arg0, x14, t33.as_ptr(), t331, x21, x39.as_mut_ptr() as *const u8, 0u32, x24, t339, t343);
							}
							let t344: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x36[0]), vreinterpretq_s32_u32(t190[0]))]);
							let t345: R<1> = R([vandq_u32(x38[0], t344[0])]);
							let t346: R<1> = R([vandq_u32(live[0], t345[0])]);
							{
								let t347: R<2>;
								let t348 = bits(&t346);
								if t348.count_ones() <= 2 {
									let mut t349 = [0u32; 16];
									let mut t350 = t348;
									while t350 != 0 {
										let j = t350.trailing_zeros() as usize;
										t350 &= t350 - 1;
										let t351 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t352: u64 = t351 as usize as u64;
										t349[j] = t352 as u32;
										t349[8 + j] = (t352 >> 32) as u32;
									}
									t347 = core::mem::transmute::<[u32; 16], R<2>>(t349);
								} else {
									let t353 = i23fa898e87babca6(l, lid0, t346, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t347 = splat64(t353 as usize as u64);
								}
								let t354: R<2>;
								let t355 = bits(&t346);
								if t355.count_ones() <= 2 {
									let mut t356 = [0u32; 16];
									let mut t357 = t355;
									while t357 != 0 {
										let j = t357.trailing_zeros() as usize;
										t357 &= t357 - 1;
										let t358 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t359: u64 = t358 as usize as u64;
										t356[j] = t359 as u32;
										t356[8 + j] = (t359 >> 32) as u32;
									}
									t354 = core::mem::transmute::<[u32; 16], R<2>>(t356);
								} else {
									let t360 = i23fa898e87babca6(l, lid0, t346, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t354 = splat64(t360 as usize as u64);
								}
								let t361 = t354 + splat64(360u64);
								let t362 = lda_u32(t361, t346);
								i48841945a05f40a5(l, lid0, t346, t347, t362, x21, x42, x23);
							}
						}
					}
				}
			}
		}
	}
}

/// `probe_of_cols`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53b596bd4f00ee45(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<2>, x5: R<1>) -> [[u8; 200]; 8] {
	let mut x6 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = i834f346c3d6670a6(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t3[j] as usize * 200));
	let t4 = words1(t2);
	stj_u64(live, x2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = words1(t2);
	stj_u32(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 200));
	let t7 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `plan_lines_fold_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53e22d09362bba67(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ia779ab8561298f47(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia779ab8561298f47(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53f67c9294f978b8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t0, 80);
	if7e9bece56f26c96(l, lid0, live, t1, 1u32);
	let t2 = ix_on(live, x0i);
	let t3 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t2, 80);
	let t4: R<1> = R([vtstq_u32(t3[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, x0i);
		let t7 = ld_u64(x0b as *const u8, t6, 80);
		let t8 = ix_on(t5, x0i);
		let t9 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t8, 80);
		let t10: R<1> = R([vsubq_u32(x1[0], t9[0])]);
		let t11: R<2>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let t14 = core::mem::transmute::<R<1>, [u32; 8]>(t10);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t16 = [0u32; 16];
			let mut t17 = t12;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t14[j], t15[j]);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<2>>(t16);
		} else {
			t11 = ida10d64194e4ab8c(l, lid0, t5, t7, t10, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t20 = ix_on(live, x0i);
		let t21 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t20, 80);
		let t22 = eq64(t21, splat64(0u64));
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let t24 = ix_on(t23, x0i);
			let t25 = ld_u64(x0b as *const u8, t24, 80);
			let t26: R<2>;
			let t27 = bits(&t23);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[1]);
				}
				t26 = core::mem::transmute::<[u32; 16], R<2>>(t31);
			} else {
				t26 = i8662c43f4e55a1aa(l, lid0, t23, t25, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t23[0], t26[r], res[r])));
			live = R([vbicq_u32(live[0], t23[0])]);
		}
		if any(&live) {
			let t34 = ix_on(live, x0i);
			let t35 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t34, 80);
			let t36 = splat(2u32);
			let t37: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			let mut t38 = Z2;
			let t39: R<1> = R([vandq_u32(live[0], t37[0])]);
			let t40: R<1> = R([vbicq_u32(live[0], t37[0])]);
			if any(&t39) {
				let t41 = ix_on(t39, x0i);
				let t42 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t41, 80);
				let t43 = ix_on(t39, x0i);
				let t44 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t43, 80);
				let t45: R<1> = R([vsubq_u32(x1[0], t44[0])]);
				let t46: R<2>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t42);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 16], R<2>>(t51);
				} else {
					t46 = i22e1dc45614ecf98(l, lid0, t39, t42, t45, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t46[r], t38[r])));
			}
			if any(&t40) {
				let t55 = ix_on(t40, x0i);
				let t56 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t55, 80);
				let t57 = ix_on(t40, x0i);
				let t58 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t57, 80);
				let t59: R<1> = R([vsubq_u32(x1[0], t58[0])]);
				let t60: R<2>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
					let t63 = core::mem::transmute::<R<1>, [u32; 8]>(t59);
					let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = core::mem::transmute::<[u32; 16], R<2>>(t65);
				} else {
					t60 = i87ee83fcd475e0d9(l, lid0, t40, t56, t59, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t60[r], t38[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `replace_rows_replace_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i540f5825014aee86(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	iaaea5377d71de5e3(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `merge_passes_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54276f517a439d46(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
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
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = i4464444c16b1aa87(l, lid0, arg0, t19, t20, x3, t21, t22);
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
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = i6a433352db224481(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i6a433352db224481(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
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
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `po_search`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i543b410bcbbd57c3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: *const u8, x4: R<1>, x5: *const u8) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x6, mut x8, mut x13, mut x14, mut x15, mut x19, mut x21, mut x22, mut x24, mut x25, mut x30, mut x31, mut x32, mut x33, mut x34, mut x36, mut x37, mut x38, mut x39] = [Z1; 19];
	let [mut x10, mut x11, mut x12, mut x16, mut x17, mut x18, mut x27, mut x28, mut x29, mut x35] = [Z2; 10];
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
		let t4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t3, 56);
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
			let t15 = if62a8a9720c34b2a(l, lid0, t12, x0, x1b, x1i, t14);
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
			let t47 = ibd463516643dd37b(l, lid0, live, x0, x1b, x1i, &mut x10, &mut x11, &mut x12);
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
						x20 = 0u32;
						let mut t92 = t87;
						loop {
							let t93 = splat(x20);
							let t94: R<1> = R([vcltq_u32(t93[0], x6[0])]);
							t92 = R([vandq_u32(t92[0], t94[0])]);
							if !any(&t92) { break; }
							let mut t95 = Z1;
							let t96 = splat(114688u32);
							let t97: R<1> = R([vaddq_u32(x4[0], t96[0])]);
							let t98 = splat(x20);
							let t99: R<1> = R([vaddq_u32(t97[0], t98[0])]);
							let t100 = ix_on(t92, t99);
							x21 = ld_u8(x3 as *const u8, t100, 1);
							let t101: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x20 & 31) as i32)))]);
							let t102: R<1> = R([vandq_u32(t101[0], t36[0])]);
							let t103: R<1> = R([vcneq_u32(t102[0], t0[0])]);
							let t104: R<1> = R([x21[0]]);
							let t105 = shrv64(x18, t104);
							let t106: R<1> = R([vandq_u32(t105[0], t36[0])]);
							let t107 = ne64(cat_w(t106, Z1), splat64(0u64));
							let t108: R<1> = R([vorrq_u32(t103[0], t107[0])]);
							let t109: R<1> = R([vandq_u32(t92[0], t108[0])]);
							if any(&t109) {
								t95 = R([vorrq_u32(t95[0], t109[0])]);
							}
							let t110: R<1> = R([vbicq_u32(vandq_u32(t92[0], live[0]), t95[0])]);
							if any(&t110) {
								let t111 = i13e48d629d437611(l, lid0, t110, x0, x1b, x1i, x21, x18, &mut x22);
								let t112: R<1> = R([vcneq_u32(t111[0], t0[0])]);
								let t113: R<1> = R([vandq_u32(t110[0], t112[0])]);
								{
									let t114 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
									x19 = R([vbslq_u32(t113[0], t114[0], x19[0])]);
								}
							}
							let t115: R<1> = R([vandq_u32(t92[0], live[0])]);
							let t116 = x20;
							x20 = x20.wrapping_add(1u32);
						}
						x23 = 0u32;
						let mut t117 = t87;
						loop {
							let t118 = splat(x23);
							let t119: R<1> = R([vcltq_u32(t118[0], x6[0])]);
							t117 = R([vandq_u32(t117[0], t119[0])]);
							if !any(&t117) { break; }
							let mut t120 = Z1;
							let t121 = splat(114688u32);
							let t122: R<1> = R([vaddq_u32(x4[0], t121[0])]);
							let t123 = splat(x23);
							let t124: R<1> = R([vaddq_u32(t122[0], t123[0])]);
							let t125 = ix_on(t117, t124);
							x24 = ld_u8(x3 as *const u8, t125, 1);
							let t126: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x23 & 31) as i32)))]);
							let t127: R<1> = R([vandq_u32(t126[0], t36[0])]);
							let t128: R<1> = R([vcneq_u32(t127[0], t0[0])]);
							let t129: R<1> = R([x24[0]]);
							let t130 = shrv64(x18, t129);
							let t131: R<1> = R([vandq_u32(t130[0], t36[0])]);
							let t132 = ne64(cat_w(t131, Z1), splat64(0u64));
							let t133: R<1> = R([vorrq_u32(t128[0], t132[0])]);
							let t134: R<1> = R([vandq_u32(t117[0], t133[0])]);
							if any(&t134) {
								t120 = R([vorrq_u32(t120[0], t134[0])]);
							}
							let t135: R<1> = R([vbicq_u32(vandq_u32(t117[0], live[0]), t120[0])]);
							if any(&t135) {
								let t136: R<1> = R([vandq_u32(t135[0], x19[0])]);
								let mut t137: R<1> = x19;
								if any(&t136) {
									let t138 = i13e48d629d437611(l, lid0, t136, x0, x1b, x1i, x24, x18, &mut x25);
									let t139: R<1> = R([vceqq_u32(t138[0], t0[0])]);
									t137 = R([vbslq_u32(t136[0], t139[0], t137[0])]);
								}
								let t140: R<1> = R([vandq_u32(t135[0], t137[0])]);
								if any(&t140) {
									t120 = R([vorrq_u32(t120[0], t140[0])]);
								}
								let t141: R<1> = R([vbicq_u32(vandq_u32(t135[0], live[0]), t120[0])]);
								if any(&t141) {
									let t142 = i3c15de4b829bf714(l, lid0, t141, x0, x1b, x1i, x24, x18);
									let t143 = iota(0u32);
									let t144 = ix_on(t141, t143);
									let t145 = ld_u32((t142.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t144, 32);
									let t146: R<1> = R([vceqq_u32(t145[0], t0[0])]);
									let t147: R<1> = R([vandq_u32(t141[0], t146[0])]);
									{
										let t148 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										res = R([vbslq_u32(t147[0], t148[0], res[0])]);
										live = R([vbicq_u32(live[0], t147[0])]);
									}
									let t149: R<1> = R([vbicq_u32(vandq_u32(t141[0], live[0]), t120[0])]);
									if any(&t149) {
										let t150: R<2>;
										let t151 = bits(&t149);
										if t151.count_ones() <= 2 {
											let mut t152 = [0u32; 16];
											let mut t153 = t151;
											while t153 != 0 {
												let j = t153.trailing_zeros() as usize;
												t153 &= t153 - 1;
												let t154: *const u8 = ((t142.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
												let t155 = ie35f1c841d0b9f65(l, lid0, splat(u32::MAX), t154);
												let t156: u64 = t155;
												t152[j] = t156 as u32;
												t152[8 + j] = (t156 >> 32) as u32;
											}
											t150 = core::mem::transmute::<[u32; 16], R<2>>(t152);
										} else {
											t150 = if4789d3d0b575e6e(l, lid0, t149, t142.as_ptr() as *const u8, 0u32);
										}
										let t157: R<2>;
										let t158 = bits(&t149);
										if t158.count_ones() <= 2 {
											let t159 = core::mem::transmute::<R<2>, [u32; 16]>(x17);
											let t160 = core::mem::transmute::<R<2>, [u32; 16]>(t150);
											let mut t161 = [0u32; 16];
											let mut t162 = t158;
											while t162 != 0 {
												let j = t162.trailing_zeros() as usize;
												t162 &= t162 - 1;
												let t163 = i1f49ad4760a86899(l, lid0, splat(u32::MAX), (t159[8 + j] as u64) << 32 | t159[j] as u64, (t160[8 + j] as u64) << 32 | t160[j] as u64);
												let t164: u64 = t163;
												t161[j] = t164 as u32;
												t161[8 + j] = (t164 >> 32) as u32;
											}
											t157 = core::mem::transmute::<[u32; 16], R<2>>(t161);
										} else {
											t157 = i08faa7ee0f53be57(l, lid0, t149, x17, t150);
										}
										let t165: R<2>;
										let t166 = bits(&t149);
										if t166.count_ones() <= 2 {
											let t167 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
											let t168 = core::mem::transmute::<R<2>, [u32; 16]>(t157);
											let mut t169 = [0u32; 16];
											let mut t170 = t166;
											while t170 != 0 {
												let j = t170.trailing_zeros() as usize;
												t170 &= t170 - 1;
												let t171 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t167[8 + j] as u64) << 32 | t167[j] as u64, (t168[8 + j] as u64) << 32 | t168[j] as u64);
												let t172: u64 = t171;
												t169[j] = t172 as u32;
												t169[8 + j] = (t172 >> 32) as u32;
											}
											t165 = core::mem::transmute::<[u32; 16], R<2>>(t169);
										} else {
											t165 = ifb0ed58d024ed8fa(l, lid0, t149, x16, t157);
										}
										x27 = t165;
										let t173 = ix_on(t149, t143);
										let t174 = ld_u64((t142.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t173, 32);
										let t175: R<2>;
										let t176 = bits(&t149);
										if t176.count_ones() <= 2 {
											let t177 = core::mem::transmute::<R<2>, [u32; 16]>(x17);
											let t178 = core::mem::transmute::<R<2>, [u32; 16]>(t174);
											let mut t179 = [0u32; 16];
											let mut t180 = t176;
											while t180 != 0 {
												let j = t180.trailing_zeros() as usize;
												t180 &= t180 - 1;
												let t181 = i1f49ad4760a86899(l, lid0, splat(u32::MAX), (t177[8 + j] as u64) << 32 | t177[j] as u64, (t178[8 + j] as u64) << 32 | t178[j] as u64);
												let t182: u64 = t181;
												t179[j] = t182 as u32;
												t179[8 + j] = (t182 >> 32) as u32;
											}
											t175 = core::mem::transmute::<[u32; 16], R<2>>(t179);
										} else {
											t175 = i08faa7ee0f53be57(l, lid0, t149, x17, t174);
										}
										x28 = t175;
										let t183: R<1> = R([x24[0]]);
										let t184 = shlv64(splat64(1u64), t183);
										x29 = x18 | t184;
										let t185 = ibd463516643dd37b(l, lid0, t149, x0, x1b, x1i, &mut x29, &mut x27, &mut x28);
										let t186: R<1> = R([vmvnq_u32(t185[0])]);
										let t187: R<1> = R([vandq_u32(t149[0], t186[0])]);
										{
											let t188 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											res = R([vbslq_u32(t187[0], t188[0], res[0])]);
											live = R([vbicq_u32(live[0], t187[0])]);
										}
										let t189: R<1> = R([vbicq_u32(vandq_u32(t149[0], live[0]), t120[0])]);
										if any(&t189) {
											let t190: R<1>;
											let t191 = bits(&t189);
											if t191.count_ones() <= 2 {
												let t192 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
												let t193 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
												let t194 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
												let mut t195 = [0u32; 8];
												let mut t196 = t191;
												while t196 != 0 {
													let j = t196.trailing_zeros() as usize;
													t196 &= t196 - 1;
													let t197 = i9768bd297959f993(l, lid0, splat(u32::MAX), x3, t192[j], t193[j], (t194[8 + j] as u64) << 32 | t194[j] as u64);
													t195[j] = t197;
												}
												t190 = core::mem::transmute::<[u32; 8], R<1>>(t195);
											} else {
												t190 = i3f46e71fc505f031(l, lid0, t189, x3, x4, x6, x29);
											}
											x30 = t190;
											let t198: R<1> = R([vmulq_u32(t59[0], x30[0])]);
											x31 = R([vaddq_u32(x4[0], t198[0])]);
											let t199 = ix_on(t189, x31);
											let t200 = ld_u64(x3 as *const u8, t199, 1);
											let t201 = lt64(x27, t200);
											let t202: R<1> = R([vandq_u32(t189[0], t201[0])]);
											{
												let t203 = words1(x31);
												stj_u64(t202, x27, |j| (x3 as *mut u8).add(t203[j] as usize * 1));
												let t204: R<1> = R([vaddq_u32(x31[0], t65[0])]);
												let t205 = words1(t204);
												stj_u64(t202, x28, |j| (x3 as *mut u8).add(t205[j] as usize * 1));
												let t206: R<1> = R([vaddq_u32(x31[0], t70[0])]);
												let t207 = words1(t206);
												stj_u64(t202, x29, |j| (x3 as *mut u8).add(t207[j] as usize * 1));
												let t208 = splat(x23.wrapping_shl(16u32 as u32));
												let t209: R<1> = R([vorrq_u32(x14[0], t208[0])]);
												let t210: R<1> = R([vaddq_u32(x4[0], t73[0])]);
												let t211: R<1> = R([vmulq_u32(t75[0], x30[0])]);
												let t212: R<1> = R([vaddq_u32(t210[0], t211[0])]);
												let t213 = words1(t212);
												stj_u32(t202, t209, |j| (x3 as *mut u8).add(t213[j] as usize * 1));
											}
										}
									}
								}
							}
							let t214: R<1> = R([vandq_u32(t117[0], live[0])]);
							let t215 = x23;
							x23 = x23.wrapping_add(1u32);
							t117 = R([vandq_u32(t117[0], live[0])]);
						}
					}
					let t216: R<1> = R([vandq_u32(t80[0], live[0])]);
					let t217 = x14;
					x14 = R([vsubq_u32(x14[0], t216[0])]);
					t80 = R([vandq_u32(t80[0], live[0])]);
				}
				if any(&live) {
					x32 = R([vsubq_u32(x8[0], t36[0])]);
					let t218: R<1> = R([vmulq_u32(t59[0], x32[0])]);
					let t219: R<1> = R([vaddq_u32(x4[0], t218[0])]);
					let t220 = ix_on(live, t219);
					let t221 = ld_u64(x3 as *const u8, t220, 1);
					let t222 = eq64(t221, splat64(18446744073709551615u64));
					let t223: R<1> = R([vandq_u32(live[0], t222[0])]);
					{
						let t224 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t223[0], t224[0], res[0])]);
						live = R([vbicq_u32(live[0], t223[0])]);
					}
					if any(&live) {
						x33 = R([vbslq_u32(live[0], t0[0], x33[0])]);
						x34 = R([vbslq_u32(live[0], x32[0], x34[0])]);
						let mut t225 = live;
						loop {
							let t226 = bits(&t225);
							if t226.count_ones() <= 2 {
								let mut t227 = t226;
								while t227 != 0 {
									let j = t227.trailing_zeros() as usize;
									t227 &= t227 - 1;
									let t228 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let mut x4_j: u32 = t228[j];
									let t229 = core::mem::transmute::<R<1>, [u32; 8]>(x33);
									let mut x33_j: u32 = t229[j];
									let t230 = core::mem::transmute::<R<1>, [u32; 8]>(x34);
									let mut x34_j: u32 = t230[j];
									loop {
										if !((x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x34_j)) as u64) as usize) as *const u32).read_unaligned() != 4294967295u32) { break; }
										let t231 = x33_j;
										x33_j = x33_j.wrapping_add(1u32);
										x34_j = (x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x34_j)) as u64) as usize) as *const u32).read_unaligned() & 65535u32;
									}
									let mut t232 = words1(x33);
									t232[j] = x33_j as u32;
									x33 = regs1(t232);
									let mut t233 = words1(x34);
									t233[j] = x34_j as u32;
									x34 = regs1(t233);
								}
								break;
							}
							let t234: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t235: R<1> = R([vmulq_u32(t75[0], x34[0])]);
							let t236: R<1> = R([vaddq_u32(t234[0], t235[0])]);
							let t237 = ix_on(t225, t236);
							let t238 = ld_u32(x3 as *const u8, t237, 1);
							let t239: R<1> = R([vcneq_u32(t238[0], t78[0])]);
							t225 = R([vandq_u32(t225[0], t239[0])]);
							if !any(&t225) { break; }
							let t240 = x33;
							x33 = R([vsubq_u32(x33[0], t225[0])]);
							let t241: R<1> = R([vandq_u32(t225[0], live[0])]);
							if any(&t241) {
								let t242: R<1> = R([vaddq_u32(x4[0], t73[0])]);
								let t243: R<1> = R([vmulq_u32(t75[0], x34[0])]);
								let t244: R<1> = R([vaddq_u32(t242[0], t243[0])]);
								let t245 = ix_on(t241, t244);
								let t246 = ld_u32(x3 as *const u8, t245, 1);
								let t247 = splat(65535u32);
								x34 = R([vandq_u32(t246[0], t247[0])]);
							}
						}
						x35 = R(core::array::from_fn(|r| vbslq_u32(live[0], t46[r], x35[r])));
						x36 = R([vbslq_u32(live[0], x33[0], x36[0])]);
						x37 = R([vbslq_u32(live[0], x32[0], x37[0])]);
						let mut t248 = live;
						loop {
							let t249: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t250: R<1> = R([vmulq_u32(t75[0], x37[0])]);
							let t251: R<1> = R([vaddq_u32(t249[0], t250[0])]);
							let t252 = ix_on(t248, t251);
							let t253 = ld_u32(x3 as *const u8, t252, 1);
							let t254: R<1> = R([vcneq_u32(t253[0], t78[0])]);
							t248 = R([vandq_u32(t248[0], t254[0])]);
							if !any(&t248) { break; }
							let t255 = splat(114688u32);
							let t256: R<1> = R([vaddq_u32(x4[0], t255[0])]);
							let t257: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t258: R<1> = R([vmulq_u32(t75[0], x37[0])]);
							let t259: R<1> = R([vaddq_u32(t257[0], t258[0])]);
							let t260 = ix_on(t248, t259);
							let t261 = ld_u32(x3 as *const u8, t260, 1);
							let t262: R<1> = R([vshlq_u32(t261[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
							let t263: R<1> = R([vaddq_u32(t256[0], t262[0])]);
							let t264 = ix_on(t248, t263);
							x38 = ld_u8(x3 as *const u8, t264, 1);
							let t265: R<1> = R([vsubq_u32(x36[0], t36[0])]);
							let t266 = x36;
							x36 = t265;
							let t267: R<1> = R([vandq_u32(x38[0], vdupq_n_u32(255))]);
							let t268 = iota(x1i);
							let t269 = ix_on(t248, t268);
							let t270 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t269, 56);
							let t271: R<1> = R([vaddq_u32(t270[0], t59[0])]);
							let t272: R<1> = R([vaddq_u32(t271[0], x36[0])]);
							let t273 = words1(t272);
							stj_u8(t248, t267, |j| (x5 as *mut u8).add(t273[j] as usize * 1));
							let t274: R<1> = R([x38[0]]);
							let t275 = shlv64(splat64(1u64), t274);
							let t276 = x35 | t275;
							x35 = R(core::array::from_fn(|r| vbslq_u32(t248[0], t276[r], x35[r])));
							let t277: R<1> = R([vandq_u32(t248[0], live[0])]);
							if any(&t277) {
								let t278: R<1> = R([vaddq_u32(x4[0], t73[0])]);
								let t279: R<1> = R([vmulq_u32(t75[0], x37[0])]);
								let t280: R<1> = R([vaddq_u32(t278[0], t279[0])]);
								let t281 = ix_on(t277, t280);
								let t282 = ld_u32(x3 as *const u8, t281, 1);
								let t283 = splat(65535u32);
								x37 = R([vandq_u32(t282[0], t283[0])]);
							}
						}
						x39 = R([vbslq_u32(live[0], x33[0], x39[0])]);
						x40 = 0u32;
						loop {
							if !(x40 < 64u32) { break; }
							let t284 = shr64(x35, (x40 as u64) as u32);
							let t285: R<1> = R([vandq_u32(t284[0], t36[0])]);
							let t286 = eq64(cat_w(t285, Z1), splat64(0u64));
							let t287: R<1> = R([vandq_u32(live[0], t286[0])]);
							if any(&t287) {
								let t288 = iota(x1i);
								let t289 = ix_on(t287, t288);
								let t290 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t289, 56);
								let t291: R<1> = R([vaddq_u32(t290[0], t59[0])]);
								let t292: R<1> = R([vaddq_u32(t291[0], x39[0])]);
								let t293 = splat((x40 as u8) as u32);
								let t294 = words1(t292);
								stj_u8(t287, t293, |j| (x5 as *mut u8).add(t294[j] as usize * 1));
								let t295 = x39;
								x39 = R([vsubq_u32(x39[0], t287[0])]);
							}
							let t296 = x40;
							x40 = x40.wrapping_add(1u32);
						}
						let t297 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(live[0], t297[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `src_place_pass`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5486a958fb096564(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: u32) {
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
	let t7 = i837e3013d42d3bd0(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t4);
}

/// `ch_single`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54be9a21585681d9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x5: bool = false;
	let [mut x4, mut x6, mut x10, mut x11] = [Z1; 4];
	let [mut x7, mut x8, mut x9, mut x12] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x5 = 1i32 != 0;
	x6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat64(0i64 as u64);
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = icca1fcad25473cfd(l, lid0, live, x0, x2, x3, 1i32 != 0, t0, t0);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x10[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let mut t4 = Z1;
		x7 = i28f2cc2fe7408237(l, lid0, t1, x0, x10);
		x8 = ia88efc4e3f2d8073(l, lid0, t1, x0, x10);
		x5 = 0i32 != 0;
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = splat(4u32);
		let t8 = ie66e47c31f67939d(l, lid0, t1, t5, t6, x10, t7);
		let t9: R<2>;
		let t10 = bits(&t1);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 16];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 23u32);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 16], R<2>>(t11);
		} else {
			let t15 = i33c18fc931fb820f(l, lid0, t1, x1, 23u32);
			t9 = splat64(t15 as u64);
		}
		let t16 = eq64(t8, t9);
		let t17: R<1> = R([vandq_u32(t1[0], t16[0])]);
		if any(&t17) {
			t4 = R([vorrq_u32(t4[0], t17[0])]);
		}
		let t18: R<1> = R([vbicq_u32(vandq_u32(t1[0], live[0]), t4[0])]);
		if any(&t18) {
			let t19 = splat(5u32);
			let t20 = ie66e47c31f67939d(l, lid0, t18, t5, t6, x10, t19);
			let t21 = i1a5493a2aded57ce(l, lid0, t18, x0, x2, x3, x7, x8);
			let t22: R<1>;
			let t23 = bits(&t18);
			if t23.count_ones() <= 2 {
				let t24 = core::mem::transmute::<R<2>, [u32; 16]>(t20);
				let t25 = core::mem::transmute::<R<1>, [u32; 8]>(t21);
				let mut t26 = [0u32; 8];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t24[8 + j] as u64) << 32 | t24[j] as u64) as i64, t25[j]);
					t26[j] = t28;
				}
				t22 = core::mem::transmute::<[u32; 8], R<1>>(t26);
			} else {
				let t29 = splat64(x1 as usize as u64);
				t22 = if1a36b5535dd44a3(l, lid0, t18, t29, t20, t21);
			}
			let t30: R<1> = R([vceqq_u32(t22[0], t2[0])]);
			let t31: R<1> = R([vandq_u32(t18[0], t30[0])]);
			{
				let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t31[0], t32[0], res[0])]);
				live = R([vbicq_u32(live[0], t31[0])]);
			}
			let t33: R<1> = R([vbicq_u32(vandq_u32(t18[0], live[0]), t4[0])]);
			if any(&t33) {
				let t34 = Z1;
				x11 = i5df711292f71c72e(l, lid0, t33, x0, x2, x3, x7, x8, t34);
				let t35: R<1> = R([vceqq_u32(x11[0], t2[0])]);
				let t36: R<1> = R([vandq_u32(t33[0], t35[0])]);
				{
					let t37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t36[0], t37[0], res[0])]);
					live = R([vbicq_u32(live[0], t36[0])]);
				}
				let t38: R<1> = R([vbicq_u32(vandq_u32(t33[0], live[0]), t4[0])]);
				if any(&t38) {
					let t39 = cat_w(lo(x11), Z1);
					let t40 = ic528e7dee18a5e47(l, lid0, t38, x0, x2, t39, &mut x12);
					let t41 = splat(1u32);
					let t42: R<1> = R([vcneq_u32(t40[0], t41[0])]);
					let t43: R<1> = R([vandq_u32(t38[0], t42[0])]);
					{
						let t44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t43[0], t44[0], res[0])]);
						live = R([vbicq_u32(live[0], t43[0])]);
					}
					let t45: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t4[0])]);
					if any(&t45) {
						let t46 = ne64(x9, x12);
						let t47: R<1> = R([vandq_u32(x6[0], t46[0])]);
						let t48: R<1> = R([vandq_u32(t45[0], t47[0])]);
						{
							let t49 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = R([vbslq_u32(t48[0], t49[0], res[0])]);
							live = R([vbicq_u32(live[0], t48[0])]);
						}
						let t50: R<1> = R([vbicq_u32(vandq_u32(t45[0], live[0]), t4[0])]);
						if any(&t50) {
							let t51 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x4 = R([vbslq_u32(t50[0], t51[0], x4[0])]);
							let t52 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x6 = R([vbslq_u32(t50[0], t52[0], x6[0])]);
							x9 = R(core::array::from_fn(|r| vbslq_u32(t50[0], x12[r], x9[r])));
						}
					}
				}
			}
		}
		let t53: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t54 = icca1fcad25473cfd(l, lid0, t53, x0, x2, x3, x5, x7, x8);
		x10 = R([vbslq_u32(t53[0], t54[0], x10[0])]);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x4[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `member_kills_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54e2521cc0e44927(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t7, 80);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11: R<1> = R([vsubq_u32(t8[0], t10[0])]);
		t4 = R([vbslq_u32(t5[0], t11[0], t4[0])]);
	}
	if any(&t6) {
		let t12 = ix_on(t6, t0);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 80);
		let t14: R<1>;
		let t15 = bits(&t6);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i33913ec16f0e851f(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
		} else {
			t14 = i4ea0ba58beddf592(l, lid0, t6, t13);
		}
		let t20 = ix_on(t6, t0);
		let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 80);
		let t22: R<1>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 16]>(t21);
			let mut t25 = [0u32; 8];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8);
				t25[j] = t27;
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t22 = i802454d4e888592b(l, lid0, t6, t21);
		}
		let t28: R<1> = R([vsubq_u32(t14[0], t22[0])]);
		t4 = R([vbslq_u32(t6[0], t28[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `claim`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54fb8c1b97ac96db(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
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
		let t2: R<1> = R([vaddq_u32(x5[0], x3[0])]);
		let t3 = splat(1u32);
		let t4: R<1> = R([vsubq_u32(t2[0], t3[0])]);
		let t5: R<1> = R([vsubq_u32(x3[0], t3[0])]);
		let t6: R<1> = R([vmvnq_u32(t5[0])]);
		x6 = R([vandq_u32(t4[0], t6[0])]);
		let t7: R<1> = R([x6[0]]);
		let t8: R<1> = R([x2[0]]);
		let t9 = cat_w(t7, Z1) + cat_w(t8, Z1);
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
			let t15: R<1> = R([vaddq_u32(x6[0], x2[0])]);
			let t16 = splat64(x4 as usize as u64);
			x7 = ifa235788f3a6c942(l, lid0, t14, t16, x5, t15);
			let t17: R<1> = R([vceqq_u32(x7[0], x5[0])]);
			let t18: R<1> = R([vandq_u32(t14[0], t17[0])]);
			{
				res = R([vbslq_u32(t18[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], t18[0])]);
			}
			let t19: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t19) {
				x5 = x7;
			}
		}
		let t20: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `po_key_order`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i552d74c646e1f3d0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 64u32) { break; }
		let t0 = splat(24u32);
		let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
		let t2 = splat(x2);
		let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
		let t4 = splat((x2 as u8) as u32);
		let t5 = words1(t3);
		stj_u8(live, t4, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
		let t6 = splat(88u32);
		let t7: R<1> = R([vaddq_u32(x1[0], t6[0])]);
		let t8 = splat(x2);
		let t9: R<1> = R([vaddq_u32(t7[0], t8[0])]);
		let t10 = splat(0u8 as u32);
		let t11 = words1(t9);
		stj_u8(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
		let t12 = splat(152u32);
		let t13: R<1> = R([vaddq_u32(x1[0], t12[0])]);
		let t14 = splat(4u32.wrapping_mul(x2));
		let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
		let t16 = Z1;
		let t17 = words1(t15);
		stj_u32(live, t16, |j| (x0 as *mut u8).add(t17[j] as usize * 1));
		let t18 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `wv_map_set`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5556d2dd1baf57cb(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<1>, x5: &mut [R<2>; 16], x6: R<1>, x7: R<1>, x8: R<1>) {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x10, mut x13, mut x14] = [Z1; 3];
	let mut x12 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x9 = (a0.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i799ee5f73faa8141(l, lid0, live, x4, &mut (*x5), x6);
	let t1 = splat(x9);
	x10 = R([vandq_u32(t0[0], t1[0])]);
	x11 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x11 <= x9 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let mut t4 = Z1;
		let t5 = x3 + splat64(328u64);
		let t6 = splat(4u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x10[0])]);
		let t8: R<1> = R([t7[0]]);
		x12 = t5 + cat_w(t8, Z1);
		let t9 = addrs_w(x12, t2);
		let t10: R<1> = R([vandq_u32(x7[0], t2[0])]);
		if any(&t10) {
			let t11: R<1>;
			let t12 = bits(&t2);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
				let mut t14 = [0u32; 8];
				let mut t15 = t12;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
					t14[j] = t16;
				}
				t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
			} else {
				t11 = i37864869d0862691(l, lid0, t2, x12);
			}
			x13 = t11;
			let t17: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t18 = splat(7u32);
			let t19: R<1> = R([vandq_u32(t17[0], t18[0])]);
			let t20: R<1> = R([vceqq_u32(t19[0], x4[0])]);
			let t21: R<1> = R([vandq_u32(t2[0], t20[0])]);
			let mut t22: R<1> = t20;
			if any(&t21) {
				let t23 = splat64(arg0 as usize as u64);
				let t24 = splat64(x1 as usize as u64);
				let t25 = i8262c88851a82d87(l, lid0, t21, t23, t24, x2, x4, x13, &mut (*x5), x6);
				t22 = R([vbslq_u32(t21[0], t25[0], t22[0])]);
			}
			let t26: R<1> = R([vandq_u32(t2[0], t22[0])]);
			if any(&t26) {
				let t27 = bits(&t26);
				if t27.count_ones() <= 2 {
					let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
					let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let mut t30 = t27;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						i71baa845be572bd0(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j]);
					}
				} else {
					icd6747b5aa9dac9c(l, lid0, t26, x12, x8);
				}
				live = R([vbicq_u32(live[0], t26[0])]);
			}
		} else {
			let t31 = Z1;
			x14 = ifa235788f3a6c942(l, lid0, t2, x12, t31, x8);
			let t32 = splat(4294967295u32);
			let t33: R<1> = R([vceqq_u32(x14[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t2[0], t33[0])]);
			if any(&t34) {
				t4 = R([vorrq_u32(t4[0], t34[0])]);
			}
			let t35: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t4[0])]);
			if any(&t35) {
				let t36: R<1> = R([vceqq_u32(x14[0], t31[0])]);
				let t37: R<1> = R([vandq_u32(t35[0], t36[0])]);
				{
					live = R([vbicq_u32(live[0], t37[0])]);
				}
			}
		}
		let t38: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t4[0])]);
		if any(&t38) {
			let t39 = splat(1u32);
			let t40: R<1> = R([vaddq_u32(x10[0], t39[0])]);
			let t41 = splat(x9);
			let t42: R<1> = R([vandq_u32(t40[0], t41[0])]);
			x10 = R([vbslq_u32(t38[0], t42[0], x10[0])]);
		}
		let t43: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t44 = x11;
		x11 = x11.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
}

/// `fx_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i556270d6317fc0ac(l: &Launch, lid0: u32, k: R<1>, arg1: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> [u8; 48] {
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: *const u8 = core::ptr::null();
	let mut x6_16: *const u8 = core::ptr::null();
	let mut x6_24: u32 = 0;
	let mut x6_28: u32 = 0;
	let mut x6_32: u32 = 0;
	let mut x6_36: u32 = 0;
	let mut x6_40: u32 = 0;
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x6_0 = arg1;
	x6_8 = x1;
	x6_16 = x2;
	x6_24 = x3;
	x6_28 = x4;
	x6_32 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x6_36 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x6_40 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x6_44 = x5;
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t0.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x6_8);
	(t0.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x6_16);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x6_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x6_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x6_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x6_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x6_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x6_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `chains_place_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55d439645b31f153(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x13, mut x14, mut x15, mut x18] = [Z1; 4];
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
		let t11 = ib596f4aa5a019139(l, lid0, live, arg0, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32))]);
		let t12 = ix_on(live, x13);
		x14 = ld_u32(x12 as *const u8, t12, 1);
		let t13 = splat(4u32);
		let t14: R<1> = R([vaddq_u32(x13[0], t13[0])]);
		let t15 = ix_on(live, t14);
		x15 = ld_u32(x12 as *const u8, t15, 1);
		x16 = (x12.wrapping_add(488usize) as *const u32).read_unaligned();
		x17 = 0u32;
		let mut t16 = live;
		loop {
			let t17 = splat(x17);
			let t18: R<1> = R([vcltq_u32(t17[0], x15[0])]);
			t16 = R([vandq_u32(t16[0], t18[0])]);
			if !any(&t16) { break; }
			let t19 = splat(x17);
			let t20: R<1> = R([vaddq_u32(x14[0], t19[0])]);
			let t21: R<1> = R([vmulq_u32(t13[0], t20[0])]);
			let t22 = splat(x16);
			let t23: R<1> = R([vaddq_u32(t22[0], t21[0])]);
			let t24 = ix_on(t16, t23);
			let t25 = ld_u32(x12 as *const u8, t24, 1);
			let t26 = splat(x17);
			let t27 = Z1;
			x18 = i3b0166fdcb9861f2(l, lid0, t16, t11.as_ptr(), x12, t0, t26, t25, 0u64 as u64 as usize as *const u8, t27, 0i32 != 0);
			let t28: R<1> = R([vcneq_u32(x18[0], t27[0])]);
			let t29: R<1> = R([vandq_u32(t16[0], t28[0])]);
			if any(&t29) {
				let t30 = splat(12u32);
				let t31: R<1> = R([vaddq_u32(x13[0], t30[0])]);
				let t32 = words1(t31);
				stj_u32(t29, x18, |j| (x12 as *mut u8).add(t32[j] as usize * 1));
				live = R([vbicq_u32(live[0], t29[0])]);
			}
			let t33: R<1> = R([vandq_u32(t16[0], live[0])]);
			let t34 = x17;
			x17 = x17.wrapping_add(1u32);
			t16 = R([vandq_u32(t16[0], live[0])]);
		}
	}
}

