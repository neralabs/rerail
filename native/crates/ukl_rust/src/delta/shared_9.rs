//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_passes_again_inner`.
pub(super) unsafe fn i81396575bfa7cfdb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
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
						let t7: R<2>;
						let t8 = bits(&live);
						let mut t9 = [0u32; 8];
						let mut t10 = t8;
						while t10 != 0 {
							let j = t10.trailing_zeros() as usize;
							t10 &= t10 - 1;
							let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
							t9[j] = if t11 { u32::MAX } else { 0 };
						}
						t7 = regs2(t9);
						t6 = t7;
					}
					let t12 = t6 & live;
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
					let t15: R<2>;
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
						let t23 = i97d148de0d1de846(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = regs2(t17);
					x10 = t15;
					let mut t24 = Z2;
					let t25 = live & x10;
					let t26 = live & !x10;
					{
						let t27 = splat(1u32);
						t24 = bsl_r(t25, t27, t24);
					}
					{
						t24 = bsl_r(t26, t1, t24);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
					}
					let t29 = x10 & live;
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z2;
					let t31 = live & x10;
					let t32 = live & !x10;
					if any(&t31) {
						let t33: R<2>;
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
								let t41 = ife29c4a7723c79a5(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ife29c4a7723c79a5(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = bsl_r(t31, t33, t30);
					}
					{
						t30 = bsl_r(t32, t1, t30);
					}
					let t47 = bits(&live);
					let t48 = words2(t30);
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

/// `ord_passes`.
pub(super) unsafe fn i81a1ec6efbb41758(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 64u64;
	loop {
		if !(x2 < (x0 as u64)) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		x2 = x2.wrapping_mul(16u64);
	}
	res = x1;
	return res;
}

/// `k0_pass_keep_items_inner`.
pub(super) unsafe fn i81b8309fc1e46c3a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i2dbcbc73de655b8f(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i3acc2bfc51a32756(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3acc2bfc51a32756(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `k0_walk`.
pub(super) unsafe fn i81bffbbb6c707656(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x4: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22] = [Z2; 16];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i26389103b56b3f6b(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t4, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t5 = splat(4u32);
			res = bsl_r(t4, t5, res);
			live = live & !t4;
			t4 = t4 & live;
			if any(&t4) {
				let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t4 = t4 & t6;
			}
			if !any(&t4) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = Z2;
		x6 = t8;
		x7 = i3dfff2813db6595d(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10 = cne_r(x7, t7);
			t9 = t9 & t10;
			if !any(&t9) { break; }
			let t11 = i9171fdd4555ea32a(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13 = ceq_r(t11, t12);
			let t14 = t9 & t13;
			{
				let t15 = ceq_r(x6, t8);
				let mut t16 = Z2;
				let t17 = t14 & t15;
				let t18 = t14 & !t15;
				{
					t16 = bsl_r(t17, x7, t16);
				}
				{
					t16 = bsl_r(t18, x5, t16);
				}
				x5 = bsl_r(t14, t16, x5);
				let t19 = x6;
				x6 = x6 - t14;
			}
			let t20 = t9 & live;
			x7 = i6626f76e0bd068db(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22 = cne_r(x6, t21);
		let t23 = live & t22;
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t24, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				let t25 = splat(5u32);
				res = bsl_r(t24, t25, res);
				live = live & !t24;
				t24 = t24 & live;
				if any(&t24) {
					let t26 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t24 = t24 & t26;
				}
				if !any(&t24) { break; }
			}
		}
		if any(&live) {
			let t27 = ic314471a03fce3c3(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28 = cne_r(t27, t7);
			let t29 = live & t28;
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t30, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					let t31 = splat(6u32);
					res = bsl_r(t30, t31, res);
					live = live & !t30;
					t30 = t30 & live;
					if any(&t30) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t30 = t30 & t32;
					}
					if !any(&t30) { break; }
				}
			}
			if any(&live) {
				let t33 = ic314471a03fce3c3(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34 = cne_r(t33, t7);
				let t35 = live & t34;
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t36, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t37 = splat(7u32);
						res = bsl_r(t36, t37, res);
						live = live & !t36;
						t36 = t36 & live;
						if any(&t36) {
							let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t36 = t36 & t38;
						}
						if !any(&t36) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = i17938a99af836020(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40 = cne_r(x9, t7);
						let t41 = t39 & t40;
						{
							res = bsl_r(t41, x9, res);
							live = live & !t41;
						}
						t39 = t39 & live;
						if any(&t39) {
							let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t39 = t39 & t42;
						}
						if !any(&t39) { break; }
					}
					if any(&live) {
						let t43 = bits(&live);
						if t43.count_ones() <= 2 {
							let t44 = words4((*x0)[21]);
							let t45 = words2(x2);
							let t46 = words4(x8);
							let mut t47 = t43;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								i2184758160227e3e(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 0u32, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, ((t45[j] as usize).wrapping_mul(1) as u64) as i64, ((t46[8 + j] as u64) << 32 | t46[j] as u64) as i64, 0i64, 0i64, 0i64);
							}
						} else {
							let t48 = cat_w(lo(x2), Z2);
							let t49 = splat64(0i64 as u64);
							ifba7792ff4535f2b(l, lid0, live, x1b, x1i, 0u32, (*x0)[21], t48, x8, 0i64, t49, t49);
						}
						x10 = ic314471a03fce3c3(l, lid0, live, &mut (*x0), x5, 30u32);
						let t50 = cne_r(x10, t7);
						let t51 = live & t50;
						if any(&t51) {
							let mut t52 = t51;
							loop {
								let t53 = splat((-1i32) as u32);
								x11 = icddc86cda5e51b88(l, lid0, t52, &mut (*x0), x1b, x1i, x2, t53, x10, &mut (*x3));
								let t54 = cne_r(x11, t7);
								let t55 = t52 & t54;
								{
									res = bsl_r(t55, x11, res);
									live = live & !t55;
								}
								t52 = t52 & live;
								if any(&t52) {
									let t56 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t52 = t52 & t56;
								}
								if !any(&t52) { break; }
							}
						}
						if any(&live) {
							x12 = ic314471a03fce3c3(l, lid0, live, &mut (*x0), x2, 27u32);
							let t57 = ceq_r(x12, t7);
							let t58 = live & t57;
							{
								res = bsl_r(t58, t7, res);
								live = live & !t58;
							}
							if any(&live) {
								let t59 = i26389103b56b3f6b(l, lid0, live, &mut (*x0), x12);
								let t60 = splat(23u32);
								let t61 = cne_r(t59, t60);
								let t62 = live & t61;
								if any(&t62) {
									let mut t63 = t62;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t63, x12, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
										let t64 = splat(8u32);
										res = bsl_r(t63, t64, res);
										live = live & !t63;
										t63 = t63 & live;
										if any(&t63) {
											let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t63 = t63 & t65;
										}
										if !any(&t63) { break; }
									}
								}
								if any(&live) {
									x13 = splat(0i32 as u32);
									x14 = i3dfff2813db6595d(l, lid0, live, &mut (*x0), x12);
									let mut t66 = live;
									loop {
										let t67 = cne_r(x14, t7);
										t66 = t66 & t67;
										if !any(&t66) { break; }
										let mut t68 = Z2;
										let t69 = i8e84bd9ea86c3364(l, lid0, t66, &mut (*x0), x14);
										let t70 = !t69;
										let t71 = t66 & t70;
										if any(&t71) {
											t68 = t68 | t71;
										}
										let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t66[r], live[r]), t68[r])));
										if any(&t72) {
											x15 = i26389103b56b3f6b(l, lid0, t72, &mut (*x0), x14);
											let t73 = splat(25u32);
											let t74 = ceq_r(x15, t73);
											let t75 = t72 & t74;
											if any(&t75) {
												let mut t76 = t75;
												loop {
													let t77 = (*x0)[22];
													x16 = i6be55d210384cf7b(l, lid0, t76, &mut (*x0), x1b, x1i, x2, x13, t77, x14, &mut (*x3));
													let t78 = cne_r(x16, t7);
													let t79 = t76 & t78;
													{
														res = bsl_r(t79, x16, res);
														live = live & !t79;
													}
													t76 = t76 & live;
													if any(&t76) {
														let t80 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t76 = t76 & t80;
													}
													if !any(&t76) { break; }
												}
											}
											let t81 = t72 & !t74;
											if any(&t81) {
												let t82 = splat(26u32);
												let t83 = ceq_r(x15, t82);
												let t84 = t81 & t83;
												if any(&t84) {
													x17 = ic314471a03fce3c3(l, lid0, t84, &mut (*x0), x14, 33u32);
													let t85 = ceq_r(x17, t7);
													let t86 = t84 & t85;
													if any(&t86) {
														let mut t87 = t86;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t87, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t88 = splat(9u32);
															res = bsl_r(t87, t88, res);
															live = live & !t87;
															t87 = t87 & live;
															if any(&t87) {
																let t89 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t87 = t87 & t89;
															}
															if !any(&t87) { break; }
														}
													}
													let t90: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t84[r], live[r]), t68[r])));
													if any(&t90) {
														let t91 = i26389103b56b3f6b(l, lid0, t90, &mut (*x0), x17);
														let t92 = cne_r(t91, t73);
														let t93 = t90 & t92;
														if any(&t93) {
															let mut t94 = t93;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t94, x17, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t95 = splat(10u32);
																res = bsl_r(t94, t95, res);
																live = live & !t94;
																t94 = t94 & live;
																if any(&t94) {
																	let t96 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t94 = t94 & t96;
																}
																if !any(&t94) { break; }
															}
														}
														let t97: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t90[r], live[r]), t68[r])));
														if any(&t97) {
															let mut t98 = t97;
															loop {
																let t99 = (*x0)[23];
																x18 = i6be55d210384cf7b(l, lid0, t98, &mut (*x0), x1b, x1i, x2, x13, t99, x17, &mut (*x3));
																let t100 = cne_r(x18, t7);
																let t101 = t98 & t100;
																{
																	res = bsl_r(t101, x18, res);
																	live = live & !t101;
																}
																t98 = t98 & live;
																if any(&t98) {
																	let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t98 = t98 & t102;
																}
																if !any(&t98) { break; }
															}
														}
													}
												}
												let t103 = t81 & !t83;
												if any(&t103) {
													let t104 = splat(27u32);
													let t105 = ceq_r(x15, t104);
													let t106 = t103 & t105;
													if any(&t106) {
														x19 = ic314471a03fce3c3(l, lid0, t106, &mut (*x0), x14, 35u32);
														let t107 = ceq_r(x19, t7);
														let t108 = t106 & t107;
														if any(&t108) {
															let mut t109 = t108;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t109, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t110 = splat(11u32);
																res = bsl_r(t109, t110, res);
																live = live & !t109;
																t109 = t109 & live;
																if any(&t109) {
																	let t111 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t109 = t109 & t111;
																}
																if !any(&t109) { break; }
															}
														}
														let t112: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t106[r], live[r]), t68[r])));
														if any(&t112) {
															let t113 = sx64(x13);
															let t114 = i232802f0db455027(l, lid0, t112, &mut (*x0), x19);
															let t115 = bits(&t112);
															if t115.count_ones() <= 2 {
																let t116 = words4((*x0)[21]);
																let t117 = words2(x2);
																let t118 = words4(t113);
																let t119 = words4((*x0)[24]);
																let t120 = words4(t114);
																let mut t121 = t115;
																while t121 != 0 {
																	let j = t121.trailing_zeros() as usize;
																	t121 &= t121 - 1;
																	i2184758160227e3e(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 1u32, ((t116[8 + j] as u64) << 32 | t116[j] as u64) as i64, ((t117[j] as usize).wrapping_mul(1) as u64) as i64, ((t118[8 + j] as u64) << 32 | t118[j] as u64) as i64, (-1i32) as i64, ((t119[8 + j] as u64) << 32 | t119[j] as u64) as i64, ((t120[8 + j] as u64) << 32 | t120[j] as u64) as i64);
																}
															} else {
																let t122 = cat_w(lo(x2), Z2);
																ifba7792ff4535f2b(l, lid0, t112, x1b, x1i, 1u32, (*x0)[21], t122, t113, (-1i32) as i64, (*x0)[24], t114);
															}
															x20 = 0u32;
															let mut t123 = t112;
															loop {
																let t124 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
																t123 = t123 & t124;
																if !any(&t123) { break; }
																let t125: u32;
																if ((x20) == (0u32)) {
																	t125 = 34u32;
																} else {
																	t125 = 36u32;
																}
																x21 = ic314471a03fce3c3(l, lid0, t123, &mut (*x0), x14, t125);
																let t126 = ceq_r(x21, t7);
																let t127 = t123 & t126;
																if any(&t127) {
																	let mut t128 = t127;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t128, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																		let t129 = splat(12u32);
																		res = bsl_r(t128, t129, res);
																		live = live & !t128;
																		t128 = t128 & live;
																		if any(&t128) {
																			let t130 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t128 = t128 & t130;
																		}
																		if !any(&t128) { break; }
																	}
																}
																let t131 = t123 & live;
																if any(&t131) {
																	let t132 = sx64(x13);
																	let t133 = bits(&t131);
																	if t133.count_ones() <= 2 {
																		let t134 = words4((*x0)[21]);
																		let t135 = words2(x2);
																		let t136 = words4(t132);
																		let t137 = words2(x21);
																		let mut t138 = t133;
																		while t138 != 0 {
																			let j = t138.trailing_zeros() as usize;
																			t138 &= t138 - 1;
																			i2184758160227e3e(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 2u32, ((t134[8 + j] as u64) << 32 | t134[j] as u64) as i64, ((t135[j] as usize).wrapping_mul(1) as u64) as i64, ((t136[8 + j] as u64) << 32 | t136[j] as u64) as i64, (-1i32) as i64, x20 as i64, ((t137[j] as usize).wrapping_mul(1) as u64) as i64);
																		}
																	} else {
																		let t139 = cat_w(lo(x2), Z2);
																		let t140 = splat64((x20 as i64) as u64);
																		let t141 = cat_w(lo(x21), Z2);
																		ifba7792ff4535f2b(l, lid0, t131, x1b, x1i, 2u32, (*x0)[21], t139, t132, (-1i32) as i64, t140, t141);
																	}
																	let mut t142 = t131;
																	loop {
																		x22 = i0f28e195c21d3199(l, lid0, t142, &mut (*x0), x1b, x1i, x21, &mut (*x3));
																		let t143 = cne_r(x22, t7);
																		let t144 = t142 & t143;
																		{
																			res = bsl_r(t144, x22, res);
																			live = live & !t144;
																		}
																		t142 = t142 & live;
																		if any(&t142) {
																			let t145 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t142 = t142 & t145;
																		}
																		if !any(&t142) { break; }
																	}
																}
																let t146 = t123 & live;
																let t147 = x20;
																x20 = x20.wrapping_add(1u32);
																t123 = t123 & live;
															}
														}
													}
													let t148 = t103 & !t105;
													if any(&t148) {
														let mut t149 = t148;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t149, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t150 = splat(13u32);
															res = bsl_r(t149, t150, res);
															live = live & !t149;
															t149 = t149 & live;
															if any(&t149) {
																let t151 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t149 = t149 & t151;
															}
															if !any(&t149) { break; }
														}
													}
												}
											}
											let t152: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t72[r], live[r]), t68[r])));
											if any(&t152) {
												let t153 = x13;
												x13 = x13 - t152;
											}
										}
										let t154 = t66 & live;
										let t155 = i6626f76e0bd068db(l, lid0, t154, &mut (*x0), x12, x14);
										x14 = bsl_r(t154, t155, x14);
										t66 = t66 & live;
									}
									if any(&live) {
										res = bsl_r(live, t7, res);
										live = live & !live;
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

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i81d4b4ae07135b6b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = iac9fa283c5a82b22(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `consolidate_passes_again_inner`.
pub(super) unsafe fn i81d8fe884fea9325(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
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
						let t7: R<2>;
						let t8 = bits(&live);
						let mut t9 = [0u32; 8];
						let mut t10 = t8;
						while t10 != 0 {
							let j = t10.trailing_zeros() as usize;
							t10 &= t10 - 1;
							let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
							t9[j] = if t11 { u32::MAX } else { 0 };
						}
						t7 = regs2(t9);
						t6 = t7;
					}
					let t12 = t6 & live;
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
					let t15: R<2>;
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
						let t23 = i5dc72bf57abba578(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = regs2(t17);
					x10 = t15;
					let mut t24 = Z2;
					let t25 = live & x10;
					let t26 = live & !x10;
					{
						let t27 = splat(1u32);
						t24 = bsl_r(t25, t27, t24);
					}
					{
						t24 = bsl_r(t26, t1, t24);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
					}
					let t29 = x10 & live;
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z2;
					let t31 = live & x10;
					let t32 = live & !x10;
					if any(&t31) {
						let t33: R<2>;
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
								let t41 = ia65343ff4ace0611(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ia65343ff4ace0611(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = bsl_r(t31, t33, t30);
					}
					{
						t30 = bsl_r(t32, t1, t30);
					}
					let t47 = bits(&live);
					let t48 = words2(t30);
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

/// `state_get`.
#[inline]
pub(super) unsafe fn i82205ec7756e7dbc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i5984d4a02426a112(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i35b4a58f6f30de0d(l, lid0, live, t1, t0);
	res = i299938804ea98cac(l, lid0, live, t2.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `own_hash`.
pub(super) unsafe fn i8264dab0465bc107(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<4> {
	let mut x6: u32 = 0;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = splat64(2611923443488327891u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x3 + splat64((x6 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5: R<4>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = words2(x1);
			let t8 = words2(x2);
			let t9 = words2(t4);
			let mut t10 = [0u32; 16];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), x0, t7[j], t8[j], t9[j]);
				t10[j] = vgetq_lane_u32::<0>(t12[0]);
				t10[8 + j] = vgetq_lane_u32::<0>(t12[2]);
			}
			t5 = regs4(t10);
		} else {
			t5 = i1ece14676a3f0859(l, lid0, t0, x0, x1, x2, t4);
		}
		let t13: R<4>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = words4(x5);
			let t16 = words4(t5);
			let mut t17 = [0u32; 16];
			let mut t18 = t14;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i643aab572f1ef094(l, lid0, splat(u32::MAX), x0, 0u32, (t15[8 + j] as u64) << 32 | t15[j] as u64, (t16[8 + j] as u64) << 32 | t16[j] as u64);
				let t20: u64 = t19;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t13 = regs4(t17);
		} else {
			let t21 = splat64(x0 as usize as u64);
			t13 = icc0936314fd6ce59(l, lid0, t0, t21, 0u32, x5, t5);
		}
		x5 = bsl_w(t0, t13, x5);
		let t22 = t0 & live;
		let t23 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `clif_rel_group`.
pub(super) unsafe fn i82925803626c495e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<4>) -> R<4> {
	let mut x4: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z2; 24];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z4; 7];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = 0u32;
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = lo(x3);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = x10 * t2;
	let t3 = splat(x12);
	x14 = t3 + x13;
	x15 = x5;
	let t4 = splat(120u32);
	x16 = x15 * t4;
	x7 = x14 + x16;
	let t5 = splat(36u32);
	let t6 = x7 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z2);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
	let t10 = splat(0i32 as u32);
	let t11 = cne_r(x19, t10);
	let t12 = live & t11;
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = bsl_w(t12, t13, x8);
	}
	let t14 = live & !t11;
	{
		let t15 = splat(24u32);
		let t16 = x7 + t15;
		let t17: R<2> = lo(t16);
		let t18 = x0 + cat_w(t17, Z2);
		x22 = lda_u32(t18, t14);
		x23 = x6 & x22;
		let t19 = splat(32u32);
		let t20 = x7 + t19;
		let t21: R<2> = lo(t20);
		let t22 = x0 + cat_w(t21, Z2);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = x7 + t19;
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = x26 & t23;
		let t24 = splat(4u32);
		x28 = x25 * t24;
		x29 = x27 + x28;
		let t25: R<2>;
		if ((2u32) < (32u32)) {
			t25 = R(core::array::from_fn(|r| vshlq_u32(x23[r], vdupq_n_s32((2u32 & 31) as i32))));
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = x29 + x30;
		let t26: R<2> = lo(x31);
		let t27 = x0 + cat_w(t26, Z2);
		x32 = lda_u32(t27, t14);
		let t28 = x31 + t24;
		let t29: R<2> = lo(t28);
		let t30 = x0 + cat_w(t29, Z2);
		x33 = lda_u32(t30, t14);
		x34 = x33 - x32;
		x35 = cat_w(lo(x32), Z2);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z2);
		x38 = x36 | x37;
		x39 = x38;
		x8 = bsl_w(t14, x39, x8);
	}
	res = x8;
	return res;
}

/// `sk_hash`.
#[inline]
pub(super) unsafe fn i82d5e9f9a24ae36f(l: &Launch, lid0: u32, k: R<2>, x0: i64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i8e2182a05471c889(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0 as u64);
	return res;
}

/// `k0_item`.
pub(super) unsafe fn i82e929a1f07df0ac(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<2>, x4b: *const u8, x4i: u32, x5: &mut R<2>) -> R<2> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ib13af61765e5a2b3(l, lid0, live, arg0, arg2);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	let t0 = ia4ac07dfdbc72a06(l, lid0, live, x9);
	let t1 = i1bb0b02f9dad0f9f(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3 = t2 * x3;
	let t4 = Z2;
	let t5 = t3 + t4;
	let t6 = splat(4u32);
	let t7 = t6 * t5;
	let t8 = splat(t0.wrapping_add(32u32.wrapping_mul(t1)));
	let t9 = t8 + t7;
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, t11, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t12 = i13e9e7af796cee5f(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t13 = words2(live);
	for j in 0..8 { if t13[j] != 0 { core::ptr::copy(((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t14 = i0f38248479890c42(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t15 = iota(x4i);
	let t16 = words2(t15);
	stj_u64(live, t14, |j| (x4b.wrapping_add(168u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat64(((x6.wrapping_add(384usize) as *const u32).read_unaligned() as i64) as u64);
	let t18 = words2(t15);
	stj_u64(live, t17, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	let t19 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	let t20 = words2(t15);
	stj_u64(live, t19, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t20[j] as usize * 200));
	let t21 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	let t22 = words2(t15);
	stj_u64(live, t21, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t22[j] as usize * 200));
	let t23 = ia4ac07dfdbc72a06(l, lid0, live, x9);
	let t24 = i1bb0b02f9dad0f9f(l, lid0, live, x6, x9);
	let t25 = t2 * x3;
	let t26 = splat(1u32);
	let t27 = t25 + t26;
	let t28 = t6 * t27;
	let t29 = splat(t23.wrapping_add(32u32.wrapping_mul(t24)));
	let t30 = t29 + t28;
	let t31 = ix_on(live, t30);
	res = ld_u32(x6 as *const u8, t31, 1);
	return res;
}

/// `clif_t_hop`.
pub(super) unsafe fn i82fb0a6a0a57f8c2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
	let t3 = i5e81ecd502428075(l, lid0, live, t0, t2);
	let t4 = x1 + splat64((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t5 = lda_u32(t4, live);
	let t6 = if09668606600aa7b(l, lid0, live, t3, t5);
	let t7 = x2 + t1;
	res = i5e81ecd502428075(l, lid0, live, t6, t7);
	return res;
}

/// `clif_f16_start`.
pub(super) unsafe fn i83c91bf0d058a1d6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8761ef5d4acfda15(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `ix_of`.
pub(super) unsafe fn i83e8c673a57686ba(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 200] {
	let mut x2 = [0u8; 200];
	let mut live = k;
	let mut res: [u8; 200] = [0u8; 200];
	if !any(&live) { return res; }
	let t0 = id9d23cc5afbd9b0a(l, lid0, live, x0);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x2.as_mut_ptr() as *const u8) as *mut u8, 184); }
	let t1 = ib9507f17ac7b4be4(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(t1);
	let t2 = iab27b13fd62717fc(l, lid0, live, x1, ((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(188usize) as *mut u32).write_unaligned(t2);
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u32).write_unaligned((x1.wrapping_add((((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *const u32).read_unaligned().wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(196usize) as *mut u32).write_unaligned(1u32);
	loop {
		if !(((x2.as_mut_ptr() as *const u8).wrapping_add(196usize) as *const u32).read_unaligned() < ((x2.as_mut_ptr() as *const u8).wrapping_add(188usize) as *const u32).read_unaligned()) { break; }
		((x2.as_mut_ptr() as *const u8).wrapping_add(196usize) as *mut u32).write_unaligned(((x2.as_mut_ptr() as *const u8).wrapping_add(196usize) as *const u32).read_unaligned().wrapping_mul(2u32));
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 200]).read_unaligned();
	return res;
}

/// `merge_sort_items_inner`.
pub(super) unsafe fn i840bf9045136cdfa(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i2dbcbc73de655b8f(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i76272e89048b5a99(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i76272e89048b5a99(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `clif_f16_number`.
pub(super) unsafe fn i84342b91e35797ad(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = i27659de0b5698625(l, lid0, live, x0, &mut (*x1), 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = x2 & t2;
	let t4 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), t1, t3, 1u32);
	x3 = lo(t4);
	x4 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x3, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = ia506212ae8d56a3e(l, lid0, live, x0, &mut (*x1), 0u32, x2);
		x5 = lo(t7);
		let t8 = x3 - x4;
		let t9 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 80u32);
		let t10 = t8 * t9;
		let t11 = x4 + t10;
		let t12 = t11 + x5;
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `text_it`.
pub(super) unsafe fn i84e508317d5a7390(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 40]; 8] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 32);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 32);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 32);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 32);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 32);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 32);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 8];
	let t9 = words2(x1_0);
	let t10 = words2(x1_4);
	let t11 = words2(x1_8);
	let t12 = words2(x1_12);
	let t13 = words2(x1_16);
	let t14 = words2(x1_20);
	let t15 = words2(x1_24);
	for j in 0..8 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..8 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `sk_label_add`.
pub(super) unsafe fn i85173e0093e400bd(l: &Launch, lid0: u32, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i19fcaa672e9c3893(l, lid0, splat(u32::MAX), x1);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64;
	if t1 {
		let t2 = if1e07663626b592f(l, lid0, splat(u32::MAX), x0, x1);
		t1 = (x0.wrapping_add(18768usize).wrapping_add((t2 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() == (-1i64);
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	icb9bd5c53a915464(l, lid0, splat(u32::MAX), x0);
	x3 = if1e07663626b592f(l, lid0, splat(u32::MAX), x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	} else {
		if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (0i64)) {
			let t4 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
			(x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64));
		}
	}
	x4 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2 as i64));
	res = 1i32 != 0;
	return res;
}

/// `atoms_end`.
pub(super) unsafe fn i85189773dee835a0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ib161abb0e61ee47a(l, lid0, live, x0, 64u32, 8u32);
	let t1 = splat(8u32);
	let t2 = t1 * x1;
	let t3 = splat(t0);
	let t4 = t3 + t2;
	let t5 = ix_on(live, t4);
	res = ld_u32(a0 as *const u8, t5, 1);
	return res;
}

/// `desc_row`.
pub(super) unsafe fn i851c09288cf0ff52(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z2;
	x5 = x2;
	loop {
		let t4 = clt_r(x4, x5);
		let t5 = t4 & live;
		if !any(&t5) { break; }
		let t6 = x4 + x5;
		x6 = R(core::array::from_fn(|r| vshlq_u32(t6[r], vdupq_n_s32(-1))));
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x6[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x6[r])));
		let t9 = cat_w(t7, t8);
		let t10 = x3 + t9;
		let t11 = lda_u32(t10, live);
		let t12 = clt_r(t11, x1);
		let t13 = t12 & live;
		if any(&t13) {
			let t14 = splat(1u32);
			x4 = x6 + t14;
		} else {
			x5 = x6;
		}
	}
	let t15 = clt_r(x4, x2);
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
	let t17: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
	let t18 = cat_w(t16, t17);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21 = ceq_r(t20, x1);
	let t22 = t15 & t21;
	let mut t23 = Z4;
	let t24 = live & t22;
	let t25 = live & !t22;
	{
		let t26: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t28 = cat_w(t26, t27);
		let t29 = x3 + t28;
		t23 = bsl_w(t24, t29, t23);
	}
	{
		let t30 = splat64(0u64);
		t23 = bsl_w(t25, t30, t23);
	}
	res = t23;
	return res;
}

/// `layer_kills_n`.
#[inline]
pub(super) unsafe fn i8546fc99ad1db293(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i75e0822080ef6781(l, lid0, live, a0);
	let t1 = i155e2e3d3c310fd2(l, lid0, live, a0);
	res = t0.wrapping_sub(t1);
	return res;
}

/// `scan_marked`.
pub(super) unsafe fn i85534e162483080e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, mut x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2u32);
	let t1 = x2 + t0;
	let t2 = clt_r(x3, t1);
	let t3 = live & t2;
	{
		let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = x2 + t0;
		x3 = x3 - t5;
		let t6: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(-1))));
		let t7: R<4>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia48b4985d15e3109(l, lid0, splat(u32::MAX), x0, t9[j]);
				let t13: u64 = t12;
				t10[j] = t13 as u32;
				t10[8 + j] = (t13 >> 32) as u32;
			}
			t7 = regs4(t10);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t7 = i353a211a8494d5a8(l, lid0, live, t14, t6);
		}
		let t15: R<2> = lo(t7);
		let t16: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(1u32))));
		let t17 = splat(4u32);
		let t18 = t17 * t16;
		let t19 = t15 + t18;
		let t20 = ix_on(live, t19);
		x4 = ld_u32(x1 as *const u8, t20, 1);
		let t21: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(1u32))));
		let t22 = splat(1u32);
		let t23 = ceq_r(t21, t22);
		let mut t24 = Z2;
		let t25 = live & t23;
		let t26 = live & !t23;
		{
			let t27 = splat(4294967295u32);
			let t28 = ceq_r(x4, t27);
			let t29: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t28[r])));
			t24 = bsl_r(t25, t29, t24);
		}
		{
			let t30 = splat(4294967295u32);
			let t31 = ceq_r(x4, t30);
			let t32 = splat(4294967294u32);
			let t33 = ceq_r(x4, t32);
			let t34 = t31 | t33;
			let t35: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t34[r])));
			t24 = bsl_r(t26, t35, t24);
		}
		let t36 = tst_r(t24, t24);
		res = bsl_r(live, t36, res);
		live = live & !live;
	}
	res
}

/// `sk_clear_form`.
pub(super) unsafe fn i8658ba6f8ff7fb00(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0: u32;
	if (((x3).wrapping_sub(x2)) >= (2u32)) {
		t0 = (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as u32;
	} else {
		t0 = 4294967295u32;
	}
	x6 = t0;
	if ((x6) == (1u32)) {
		x7 = x4;
		loop {
			let t1 = iota(x7);
			let t2 = splat(4096u32);
			let t3 = clt_r(t1, t2);
			if !all(&t3) { break; }
			let t4 = Z2;
			let t5 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			vst1q_u32(t5.add(0), t4[0]);
			vst1q_u32(t5.add(4), t4[1]);
			x7 = x7.wrapping_add(x5);
		}
		let mut t6 = live;
		loop {
			let t7 = iota(x7);
			let t8 = splat(4096u32);
			let t9 = clt_r(t7, t8);
			t6 = t6 & t9;
			if !any(&t6) { break; }
			let t10 = Z2;
			let t11 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			if all(&t6) {
				vst1q_u32(t11.add(0), t10[0]);
				vst1q_u32(t11.add(4), t10[1]);
			} else {
				stj_u32(t6, t10, |j| t11.add(j) as *mut u8);
			}
			let t12 = t6 & live;
			x7 = x7.wrapping_add(x5);
		}
	}
	if ((x6) == (3u32)) {
		x8 = x4;
		loop {
			let t13 = iota(x8);
			let t14 = splat(8192u32);
			let t15 = clt_r(t13, t14);
			if !all(&t15) { break; }
			let t16 = Z2;
			let t17 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			vst1q_u32(t17.add(0), t16[0]);
			vst1q_u32(t17.add(4), t16[1]);
			x8 = x8.wrapping_add(x5);
		}
		let mut t18 = live;
		loop {
			let t19 = iota(x8);
			let t20 = splat(8192u32);
			let t21 = clt_r(t19, t20);
			t18 = t18 & t21;
			if !any(&t18) { break; }
			let t22 = Z2;
			let t23 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			if all(&t18) {
				vst1q_u32(t23.add(0), t22[0]);
				vst1q_u32(t23.add(4), t22[1]);
			} else {
				stj_u32(t18, t22, |j| t23.add(j) as *mut u8);
			}
			let t24 = t18 & live;
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `clif_rel_get`.
pub(super) unsafe fn i86f245fc0d0797d7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z2; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z2;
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
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = live & t5;
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		let mut t7 = t6;
		let mut t8 = Z2;
		loop {
			let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			t7 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t7[r], t8[r]), t9[r])));
			if !any(&t7) { break; }
			let mut t10 = Z2;
			let t11 = splat(8u32);
			let t12 = x10 + t11;
			let t13: R<2> = lo(t12);
			let t14 = x0 + cat_w(t13, Z2);
			x17 = lda_u32(t14, t7);
			let t15 = splat(144u32);
			let t16 = x10 + t15;
			let t17: R<2> = lo(t16);
			let t18 = x0 + cat_w(t17, Z2);
			x13 = lda_u64(t18, t7);
			let t19 = clt_r(x6, x17);
			x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t19[r])));
			let t20 = ne64(x13, splat64(0u64));
			x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t20[r])));
			let t21 = x18 & x19;
			x20 = R(core::array::from_fn(|r| vandq_u32(t21[r], vdupq_n_u32(255))));
			let t22 = cne_r(x20, t4);
			let t23 = t7 & t22;
			if any(&t23) {
				let t24 = splat(4u32);
				let t25 = x10 + t24;
				let t26: R<2> = lo(t25);
				let t27 = x0 + cat_w(t26, Z2);
				x21 = lda_u32(t27, t23);
				let t28 = splat(64u32);
				x22 = x21 & t28;
				let t29 = cne_r(x22, t0);
				let mut t30 = Z2;
				let t31 = t23 & t29;
				let t32 = t23 & !t29;
				{
					let t33 = splat(x8);
					t30 = bsl_r(t31, t33, t30);
				}
				{
					t30 = bsl_r(t32, x10, t30);
				}
				x23 = t30;
				let t34: R<2> = lo(x13);
				x24 = x23 + t34;
				let t35 = splat(152u32);
				let t36 = x10 + t35;
				let t37: R<2> = lo(t36);
				let t38 = x0 + cat_w(t37, Z2);
				x25 = lda_u64(t38, t23);
				let t39 = splat(160u32);
				let t40 = x10 + t39;
				let t41: R<2> = lo(t40);
				let t42 = x0 + cat_w(t41, Z2);
				x26 = lda_u32(t42, t23);
				let t43 = ne64(x25, splat64(0u64));
				x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t43[r])));
				let t44 = clt_r(x6, x26);
				x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t44[r])));
				let t45 = x27 & x28;
				x29 = R(core::array::from_fn(|r| vandq_u32(t45[r], vdupq_n_u32(255))));
				let t46: R<2> = lo(x25);
				x30 = x10 + t46;
				let t47 = cne_r(x29, t4);
				let mut t48 = Z2;
				let t49 = t23 & t47;
				let t50 = t23 & !t47;
				{
					t48 = bsl_r(t49, x30, t48);
				}
				{
					t48 = bsl_r(t50, x24, t48);
				}
				x31 = t48;
				x32 = x31;
				x10 = bsl_r(t23, x32, x10);
				t10 = t10 | t23;
			}
			let t51 = t7 & !t22;
			if any(&t51) {
				x33 = x10;
				x34 = x17;
				x11 = bsl_r(t51, x33, x11);
				x12 = bsl_r(t51, x34, x12);
				t8 = t8 | t51;
			}
		}
		x35 = x6 - x12;
		let t52 = splat(40u32);
		x36 = x11 + t52;
		let t53: R<4>;
		let t54 = bits(&t6);
		if t54.count_ones() <= 2 {
			let t55 = words4(x0);
			let t56 = words2(x36);
			let t57 = words2(x35);
			let t58 = words2(x7);
			let mut t59 = [0u32; 16];
			let mut t60 = t54;
			while t60 != 0 {
				let j = t60.trailing_zeros() as usize;
				t60 &= t60 - 1;
				let t61 = i6480e056465cad7e(l, lid0, splat(u32::MAX), ((t55[8 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, t56[j], t57[j], t58[j]);
				t59[j] = vgetq_lane_u32::<0>(t61[0]);
				t59[8 + j] = vgetq_lane_u32::<0>(t61[2]);
			}
			t53 = regs4(t59);
		} else {
			t53 = id99151583d553e8f(l, lid0, t6, x0, x36, x35, x7);
		}
		x37 = t53;
		x38 = x37;
		x9 = bsl_w(t6, x38, x9);
	}
	let t62 = live & !t5;
	if any(&t62) {
		let t63 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t63, t62);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u32);
		let t64: R<4>;
		let t65 = bits(&t62);
		if t65.count_ones() <= 2 {
			let t66 = words4(x0);
			let t67 = words2(x40);
			let t68 = words2(x7);
			let mut t69 = [0u32; 16];
			let mut t70 = t65;
			while t70 != 0 {
				let j = t70.trailing_zeros() as usize;
				t70 &= t70 - 1;
				let t71 = i6480e056465cad7e(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, x41, t67[j], t68[j]);
				t69[j] = vgetq_lane_u32::<0>(t71[0]);
				t69[8 + j] = vgetq_lane_u32::<0>(t71[2]);
			}
			t64 = regs4(t69);
		} else {
			let t72 = splat(x41);
			t64 = id99151583d553e8f(l, lid0, t62, x0, t72, x40, x7);
		}
		x42 = t64;
		x43 = x42;
		x9 = bsl_w(t62, x43, x9);
	}
	res = x9;
	return res;
}

/// `sk_label_put`.
pub(super) unsafe fn i86f4914f715e4109(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	icb9bd5c53a915464(l, lid0, live, x0);
	x3 = if1e07663626b592f(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		let t0 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x2 as i64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(x2.wrapping_mul(x2)));
}

/// `intern_head_items_n`.
#[inline]
pub(super) unsafe fn i871e3b167d203512(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i8761ef5d4acfda15(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = id5a932b1465afc85(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z2;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let mut t9 = [0u32; 8];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i05d8562f3c727123(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, 1u32);
				t9[j] = t11;
			}
			t5 = regs2(t9);
		} else {
			t5 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, 1u32);
		}
		let t12 = splat(1u32);
		let t13 = ceq_r(t5, t12);
		let t14 = t13 & live;
		if any(&t14) {
			let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t16: R<2>;
			let t17 = bits(&live);
			if t17.count_ones() <= 2 {
				let t18 = words4(x0);
				let t19 = words4(x1);
				let t20 = words2(t15);
				let mut t21 = [0u32; 8];
				let mut t22 = t17;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = iaeda6d3dce6dac8f(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, 2u32, t20[j]);
					t21[j] = t23;
				}
				t16 = regs2(t21);
			} else {
				t16 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 2u32, t15);
			}
			let t24 = splat(1023u32);
			let t25 = x5 & t24;
			let t26: R<4>;
			let t27 = bits(&live);
			if t27.count_ones() <= 2 {
				let t28 = words4(x0);
				let t29 = words4(x1);
				let t30 = words2(t16);
				let t31 = words2(t25);
				let mut t32 = [0u32; 16];
				let mut t33 = t27;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j], 8u32);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t26 = regs4(t32);
			} else {
				t26 = ic65a01c882b55ec6(l, lid0, live, x0, x1, t16, t25, 8u32);
			}
			x7 = t26;
			let t36 = splat(7u32);
			let t37 = t36 - x6;
			let t38 = t37 * t0;
			let t39: R<2> = lo(t38);
			let t40 = shrv64(splat64(!0u64), t39);
			x8 = t40 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t41 = x9 & splat64(9187201950435737471u64);
			let t42 = t41 + splat64(9187201950435737471u64);
			let t43 = t42 | x9;
			let t44 = !t43;
			x10 = t44 & splat64(9259542123273814144u64);
			let t45 = x10 & x8;
			let t46 = eq64(t45, splat64(0u64));
			let t47 = live & t46;
			if any(&t47) {
				let t48 = x7 & splat64(71777214294589695u64);
				let t49 = shr64(x7, 8u64 as u32);
				let t50 = t49 & splat64(71777214294589695u64);
				let t51 = t48 + t50;
				x7 = bsl_w(t47, t51, x7);
				let t52 = x7 & splat64(281470681808895u64);
				let t53 = shr64(x7, 16u64 as u32);
				let t54 = t53 & splat64(281470681808895u64);
				let t55 = t52 + t54;
				x7 = bsl_w(t47, t55, x7);
				let t56 = splat(4294967295u32);
				let t57 = lo(x7) & t56;
				let t58 = shr64(x7, 32u64 as u32);
				let t59 = cat_w(t57, Z2) + t58;
				x7 = bsl_w(t47, t59, x7);
				let t60 = x4 + x7;
				let t61: R<2> = lo(t60);
				res = bsl_r(t47, t61, res);
				live = live & !t47;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t12;
			let mut t62 = live;
			loop {
				let t63 = cle_r(x12, x2);
				t62 = t62 & t63;
				if !any(&t62) { break; }
				let t64: R<4>;
				let t65 = bits(&t62);
				if t65.count_ones() <= 2 {
					let t66 = words4(x0);
					let t67 = words4(x1);
					let t68 = words2(x12);
					let mut t69 = [0u32; 16];
					let mut t70 = t65;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i7403ab9df5a606ff(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, 1u32, t68[j]);
						t69[j] = vgetq_lane_u32::<0>(t71[0]);
						t69[8 + j] = vgetq_lane_u32::<0>(t71[2]);
					}
					t64 = regs4(t69);
				} else {
					t64 = ib08d0af99551e023(l, lid0, t62, x0, x1, 1u32, x12);
				}
				let t72 = x11 + t64;
				x11 = bsl_w(t62, t72, x11);
				let t73 = t62 & live;
				let t74 = x12 + t12;
				let t75 = x12;
				x12 = t74;
			}
			let t76: R<2> = lo(x11);
			res = bsl_r(live, t76, res);
			live = live & !live;
		}
	}
	res
}

/// `rel_claim_rows`.
pub(super) unsafe fn i8774b4ff6bf19442(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	x5 = x3 + t0;
	let t1 = splat(8u32);
	let t2 = x5 + t1;
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat(20u32);
	let t5 = x5 + t4;
	let t6 = ix_on(live, t5);
	x7 = ld_u32(x0 as *const u8, t6, 1);
	let t7 = splat(24u32);
	let t8 = x5 + t7;
	x8 = i958261177daa9237(l, lid0, live, x0, t8, 8u32);
	let t9 = splat(12u32);
	let t10 = x5 + t9;
	let t11 = ix_on(live, t10);
	x9 = ld_u32(x0 as *const u8, t11, 1);
	let mut t12 = live;
	loop {
		let t13: R<4>;
		let t14 = bits(&t12);
		if t14.count_ones() <= 2 {
			let t15 = words2(x9);
			let t16 = words2(x6);
			let mut t17 = [0u32; 16];
			let mut t18 = t14;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = icf1c6ce9c599e276(l, lid0, splat(u32::MAX), t15[j], t16[j]);
				let t20: u64 = t19;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t13 = regs4(t17);
		} else {
			t13 = ic32376666e416898(l, lid0, t12, x9, x6);
		}
		let t21: R<2> = lo(x4);
		let t22 = lt64(t13, cat_w(t21, Z2));
		t12 = t12 & t22;
		if !any(&t12) { break; }
		let t23: R<4>;
		let t24 = bits(&t12);
		if t24.count_ones() <= 2 {
			let t25 = words2(x9);
			let t26 = words2(x6);
			let mut t27 = [0u32; 16];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = iee58707c3c356a0e(l, lid0, splat(u32::MAX), t25[j], t26[j]);
				let t30: u64 = t29;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t23 = regs4(t27);
		} else {
			t23 = i7854d5b16008f027(l, lid0, t12, x9, x6);
		}
		x10 = lo(t23);
		x11 = 0u32;
		let mut t31 = t12;
		loop {
			let t32 = splat(x11);
			let t33 = clt_r(t32, x7);
			t31 = t31 & t33;
			if !any(&t31) { break; }
			let t34 = splat(x11.wrapping_mul(776u32));
			x12 = x8 + t34;
			let t35 = Z2;
			let t36 = x12 + t35;
			let t37 = ix_on(t31, t36);
			let t38 = ld_u32(x0 as *const u8, t37, 1);
			x13 = x10 * t38;
			let t39 = splat(16384u32);
			let t40 = cge_r(x13, t39);
			let mut t41 = Z2;
			let t42 = t31 & t40;
			let t43 = t31 & !t40;
			{
				t41 = bsl_r(t42, t39, t41);
			}
			{
				let t44 = splat(64u32);
				t41 = bsl_r(t43, t44, t41);
			}
			x14 = i9768c76b245be2e4(l, lid0, t31, arg5, x2, x13, t41);
			let t45 = splat(4294967295u32);
			let t46 = ceq_r(x14, t45);
			let t47 = t31 & t46;
			{
				let t48 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t47, t48, res);
				live = live & !t47;
			}
			let t49 = t31 & live;
			if any(&t49) {
				let t50: R<2> = lo(x14);
				let t51: R<2> = lo(x12);
				let t52 = cat_w(t50, Z2) - cat_w(t51, Z2);
				let t53 = x12 + t1;
				let t54 = t1 * x9;
				let t55 = t53 + t54;
				let t56 = words2(t55);
				stj_u64(t49, t52, |j| (x0 as *mut u8).add(t56[j] as usize * 1));
			}
			let t57 = t31 & live;
			let t58 = x11;
			x11 = x11.wrapping_add(1u32);
			t31 = t31 & live;
		}
		let t59 = t12 & live;
		if any(&t59) {
			let t60 = splat(1u32);
			let t61 = x9 + t60;
			let t62 = x5 + t9;
			let t63 = words2(t62);
			stj_u32(t59, t61, |j| (x0 as *mut u8).add(t63[j] as usize * 1));
			let t64 = x9 + t60;
			let t65: R<4>;
			let t66 = bits(&t59);
			if t66.count_ones() <= 2 {
				let t67 = words2(t64);
				let t68 = words2(x6);
				let mut t69 = [0u32; 16];
				let mut t70 = t66;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					let t71 = icf1c6ce9c599e276(l, lid0, splat(u32::MAX), t67[j], t68[j]);
					let t72: u64 = t71;
					t69[j] = t72 as u32;
					t69[8 + j] = (t72 >> 32) as u32;
				}
				t65 = regs4(t69);
			} else {
				t65 = ic32376666e416898(l, lid0, t59, t64, x6);
			}
			let t73: R<2> = lo(t65);
			let t74 = splat(4u32);
			let t75 = x5 + t74;
			let t76 = words2(t75);
			stj_u32(t59, t73, |j| (x0 as *mut u8).add(t76[j] as usize * 1));
		}
		let t77 = t12 & live;
		let t78 = splat(1u32);
		let t79 = x9 + t78;
		let t80 = x9;
		x9 = t79;
		t12 = t12 & live;
	}
	if any(&live) {
		let t81 = Z2;
		let t82 = x5 + t81;
		let t83 = ix_on(live, t82);
		let t84 = ld_u32(x0 as *const u8, t83, 1);
		let t85 = t84 + x4;
		let t86 = words2(t82);
		stj_u32(live, t85, |j| (x0 as *mut u8).add(t86[j] as usize * 1));
		let t87 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t87, res);
		live = live & !live;
	}
	res
}

/// `atoms_end`.
#[inline]
pub(super) unsafe fn i8789064763663711(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ib161abb0e61ee47a(l, lid0, live, x0, 64u32, 8u32);
	res = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `ix_less`.
pub(super) unsafe fn i87952a2fbb15fc6b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	let t3 = cne_r(x3, x4);
	let t4 = live & t3;
	{
		let t5 = clt_r(x3, x4);
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = splat(8u32);
		let t7 = t6 * x1;
		let t8 = splat(a2);
		let t9 = t8 + t7;
		let t10 = ix_on(live, t9);
		let t11 = ld_u64(a1 as *const u8, t10, 1);
		let t12: R<2> = lo(t11);
		let t13 = splat(a3);
		x5 = t12 & t13;
		let t14 = t6 * x2;
		let t15 = t8 + t14;
		let t16 = ix_on(live, t15);
		let t17 = ld_u64(a1 as *const u8, t16, 1);
		let t18: R<2> = lo(t17);
		x6 = t18 & t13;
		let t19 = cne_r(x5, x6);
		let t20 = live & t19;
		{
			let t21 = clt_r(x5, x6);
			res = bsl_r(t20, t21, res);
			live = live & !t20;
		}
		if any(&live) {
			let t22 = clt_r(x1, x2);
			res = bsl_r(live, t22, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_sort_items`.
pub(super) unsafe fn i87c56e5e4d20cdae(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add(((x1) as u64) as usize) as *const u32).read_unaligned()) < (x2)) {
		t0 = x2;
	} else {
		t0 = 0u32;
	}
	res = t0;
	return res;
}

/// `rr_sym_value`.
pub(super) unsafe fn i880265c9929fb93b(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i3d1da6b21d3d2044(l, lid0, live, &mut (*x0), x1);
	let t1 = t0 + splat64(4u64);
	let t2 = (*x0)[2] + t1;
	res = lda_u32(t2, live);
	return res;
}

/// `phase_segments`.
pub(super) unsafe fn i888ce38da5ee4204(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ice860f928a9372d0(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 12u32, (x1.wrapping_add(16usize) as *const u32).read_unaligned(), (x1.wrapping_add(20usize) as *const u32).read_unaligned());
	let t0 = iota(x2);
	let t1 = Z2;
	let t2 = cgt_r(t0, t1);
	let t3 = live & t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		if (4u32) == 4u32 && ((x2.wrapping_sub(1u32).wrapping_mul(4u32).wrapping_add(x3)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
			let t6 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x2.wrapping_sub(1u32).wrapping_mul(4u32).wrapping_add(x3) as usize) * 1);
			t5 = R(core::array::from_fn(|r| vld1q_u32((t6 as *const u32).add(4 * r))));
		} else {
			let mut t7 = Z2;
			if ((x2.wrapping_sub(1u32).wrapping_mul(4u32).wrapping_add(x3)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t8 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x2.wrapping_sub(1u32).wrapping_mul(4u32).wrapping_add(x3) as usize) * 1);
				let t9 = (4u32 as usize) * 1;
				t7 = ldj_u32(|j| t8.add(j * t9) as *const u8);
			} else {
				let t10: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_sub(1u32).wrapping_mul(4u32).wrapping_add(x3)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
				let t11 = ix_on(t3, t10);
				t7 = ld_u32((x1 as *const *const u8).read_unaligned() as *const u8, t11, 1);
			}
			t5 = t7;
		}
		let t12: R<2>;
		if (4u32) == 4u32 && ((x2.wrapping_mul(4u32).wrapping_add(x3)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
			let t13 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x2.wrapping_mul(4u32).wrapping_add(x3) as usize) * 1);
			t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(4 * r))));
		} else {
			let mut t14 = Z2;
			if ((x2.wrapping_mul(4u32).wrapping_add(x3)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t15 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x2.wrapping_mul(4u32).wrapping_add(x3) as usize) * 1);
				let t16 = (4u32 as usize) * 1;
				t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
			} else {
				let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32).wrapping_add(x3)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
				let t18 = ix_on(t3, t17);
				t14 = ld_u32((x1 as *const *const u8).read_unaligned() as *const u8, t18, 1);
			}
			t12 = t14;
		}
		let t19 = i45ce5108cd8cfa11(l, lid0, t3, x0, t5, t12);
		let t20 = splat(0i32 as u32);
		let t21 = ceq_r(t19, t20);
		t4 = bsl_r(t3, t21, t4);
	}
	let t22 = live & t4;
	if any(&t22) {
		let t23 = splat(0i32 as u32);
		let t24: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t25 = words2(t24);
		stj_u32(t22, t23, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t25[j] as usize * 1));
		live = live & !t22;
	}
	if any(&live) {
		let t26 = splat(0i32 as u32);
		x4 = t26;
		x5 = x2;
		let mut t27 = live;
		loop {
			let t28 = iota(x5);
			let t29 = splat(a0);
			let t30 = clt_r(t28, t29);
			let t31 = t27 & t30;
			let mut t32: R<2> = t30;
			if any(&t31) {
				let t33 = ceq_r(t28, t0);
				let t34 = t31 & !t33;
				let mut t35: R<2> = t33;
				if any(&t34) {
					let t36: R<2>;
					if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x3)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t34) {
						let t37 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x3) as usize) * 1);
						t36 = R(core::array::from_fn(|r| vld1q_u32((t37 as *const u32).add(4 * r))));
					} else {
						let mut t38 = Z2;
						if ((x5.wrapping_mul(4u32).wrapping_add(x3)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t34) {
							let t39 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x3) as usize) * 1);
							let t40 = (4u32 as usize) * 1;
							t38 = ldj_u32(|j| t39.add(j * t40) as *const u8);
						} else {
							let t41: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x3)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
							let t42 = ix_on(t34, t41);
							t38 = ld_u32((x1 as *const *const u8).read_unaligned() as *const u8, t42, 1);
						}
						t36 = t38;
					}
					let t43: R<2>;
					if (4u32) == 4u32 && ((x2.wrapping_mul(4u32).wrapping_add(x3)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t34) {
						let t44 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x2.wrapping_mul(4u32).wrapping_add(x3) as usize) * 1);
						t43 = R(core::array::from_fn(|r| vld1q_u32((t44 as *const u32).add(4 * r))));
					} else {
						let mut t45 = Z2;
						if ((x2.wrapping_mul(4u32).wrapping_add(x3)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t34) {
							let t46 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x2.wrapping_mul(4u32).wrapping_add(x3) as usize) * 1);
							let t47 = (4u32 as usize) * 1;
							t45 = ldj_u32(|j| t46.add(j * t47) as *const u8);
						} else {
							let t48: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32).wrapping_add(x3)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
							let t49 = ix_on(t34, t48);
							t45 = ld_u32((x1 as *const *const u8).read_unaligned() as *const u8, t49, 1);
						}
						t43 = t45;
					}
					let t50 = i45ce5108cd8cfa11(l, lid0, t34, x0, t36, t43);
					let t51 = ceq_r(t50, t26);
					t35 = bsl_r(t34, t51, t35);
				}
				t32 = bsl_r(t31, t35, t32);
			}
			t27 = t27 & t32;
			if !any(&t27) { break; }
			let t52: R<2>;
			if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x3)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t27) {
				let t53 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x3) as usize) * 1);
				t52 = R(core::array::from_fn(|r| vld1q_u32((t53 as *const u32).add(4 * r))));
			} else {
				let mut t54 = Z2;
				if ((x5.wrapping_mul(4u32).wrapping_add(x3)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t27) {
					let t55 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x3) as usize) * 1);
					let t56 = (4u32 as usize) * 1;
					t54 = ldj_u32(|j| t55.add(j * t56) as *const u8);
				} else {
					let t57: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x3)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t58 = ix_on(t27, t57);
					t54 = ld_u32((x1 as *const *const u8).read_unaligned() as *const u8, t58, 1);
				}
				t52 = t54;
			}
			let t59: R<2>;
			let t60 = bits(&t27);
			if t60.count_ones() <= 2 {
				let t61 = words2(t52);
				let mut t62 = [0u32; 8];
				let mut t63 = t60;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = idd5462b4c34a1d04(l, lid0, splat(u32::MAX), x0, t61[j]);
					t62[j] = vgetq_lane_u32::<0>(t64[0]);
				}
				t59 = regs2(t62);
			} else {
				t59 = i081f00716b94061d(l, lid0, t27, x0, t52);
			}
			let t65 = x4 + t59;
			x4 = bsl_r(t27, t65, x4);
			let t66 = t27 & live;
			x5 = x5.wrapping_add(1u32);
		}
		let t67 = splat((-1i32) as u32);
		let t68: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t67[r]))));
		let t69 = splat(1i32 as u32);
		let t70: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t69[r]))));
		let t71 = t68 | t70;
		let t72 = live & t71;
		{
			i6e6ec539398cf4ef(l, lid0, t72, x1, 1u32);
		}
		let t73 = splat((-1i32) as u32);
		let t74: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t73[r]))));
		let mut t75 = Z2;
		let t76 = live & t74;
		let t77 = live & !t74;
		{
			let t78 = splat((-1i32) as u32);
			t75 = bsl_r(t76, t78, t75);
		}
		{
			let t79: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t69[r]))));
			let mut t80 = Z2;
			let t81 = t77 & t79;
			let t82 = t77 & !t79;
			{
				t80 = bsl_r(t81, t69, t80);
			}
			{
				t80 = bsl_r(t82, x4, t80);
			}
			t75 = bsl_r(t77, t80, t75);
		}
		let t83: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t84 = words2(t83);
		stj_u32(live, t75, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t84[j] as usize * 1));
	}
}

/// `merge_place_items_n`.
pub(super) unsafe fn i88cd15e9a8b2d6db(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i4c1727501ae4e403(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, x6_36);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `consolidate_ranks_inner`.
pub(super) unsafe fn i89148e31ed327d7d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = i4c1727501ae4e403(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia6023b791ea6df9c(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i7f1f214cc5ebc00d(l, lid0, live, t11.as_ptr());
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u32((t15.as_ptr() as *const u8) as *const u8, t17, 184);
		let t19 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t20 = splat(t19);
		let t21 = t18 * t20;
		let t22 = ic7a7950f2e7b8bd6(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), t21);
		let t23 = splat(((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned());
		let t24 = clt_r(t0, t23);
		let t25 = live & t24;
		if any(&t25) {
			i3049d1bd4b649737(l, lid0, t25, t11.as_ptr(), t13.as_ptr(), t22.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t26 = i09079509f58307b1(l, lid0, live, t13.as_ptr());
		let t27 = splat(t26);
		let t28 = clt_r(t0, t27);
		let t29 = live & t28;
		if any(&t29) {
			let t30 = id589ca3b593926d4(l, lid0, t29, t13.as_ptr());
			let t31: R<2>;
			let t32 = bits(&t29);
			if t32.count_ones() <= 2 {
				let mut t33 = [0u32; 8];
				let mut t34 = t32;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i09079509f58307b1(l, lid0, splat(u32::MAX), t13.as_ptr());
					t33[j] = t35;
				}
				t31 = regs2(t33);
			} else {
				let t36 = i09079509f58307b1(l, lid0, t29, t13.as_ptr());
				t31 = splat(t36);
			}
			let t37: R<2>;
			let t38 = bits(&t29);
			if t38.count_ones() <= 2 {
				let t39 = words2(t31);
				let mut t40 = [0u32; 8];
				let mut t41 = t38;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i60602e4611bc1d82(l, lid0, t30.as_ptr(), t39[j], x10.wrapping_add(j as u32));
					t40[j] = t42;
				}
				t37 = regs2(t40);
			} else {
				t37 = i71f178a47eaed4f8(l, lid0, t29, t30.as_ptr(), t31, x10);
			}
			let t43 = splat(4u32);
			let t44 = t43 * t37;
			let t45 = splat((t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned());
			let t46 = t45 + t44;
			let t47 = words2(t46);
			stj_u32(t29, t0, |j| ((t13.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t47[j] as usize * 1));
		}
		let t48 = i7f1f214cc5ebc00d(l, lid0, live, t11.as_ptr());
		let t49 = ix_on(live, t16);
		let t50 = ld_u32((t48.as_ptr() as *const u8) as *const u8, t49, 184);
		let t51 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t52 = splat(t51);
		let t53 = t50 * t52;
		let t54 = clt_r(t0, t53);
		let t55 = live & t54;
		if any(&t55) {
			let t56 = ix_on(t55, t16);
			let t57 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t56, 40);
			let t58 = ix_on(t55, t16);
			let t59 = ld_u32((t22.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t58, 40);
			let t60 = i226ea8f45de36e2d(l, lid0, t55, t11.as_ptr(), x13);
			let t61 = ibceab667c14e2703(l, lid0, t55, t22.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32);
			let t62 = i7f1f214cc5ebc00d(l, lid0, t55, t11.as_ptr());
			let t63 = ix_on(t55, t16);
			let t64 = ld_u32((t62.as_ptr() as *const u8) as *const u8, t63, 184);
			let t65: R<2>;
			let t66 = bits(&t55);
			if t66.count_ones() <= 2 {
				let mut t67 = [0u32; 8];
				let mut t68 = t66;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					let t69 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t13.as_ptr());
					t67[j] = t69;
				}
				t65 = regs2(t67);
			} else {
				let t70 = i5530df9743aa1ba0(l, lid0, t55, t13.as_ptr());
				t65 = splat(t70);
			}
			let t71 = t64 * t65;
			let t72: R<2>;
			let t73 = bits(&t55);
			if t73.count_ones() <= 2 {
				let t74 = words2(t71);
				let mut t75 = [0u32; 8];
				let mut t76 = t73;
				while t76 != 0 {
					let j = t76.trailing_zeros() as usize;
					t76 &= t76 - 1;
					let t77: *const u8 = ((t61.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t78 = ibed7edf0f97bcfae(l, lid0, t77, t74[j], x10.wrapping_add(j as u32));
					t75[j] = t78;
				}
				t72 = regs2(t75);
			} else {
				t72 = i1f60524bc1de4293(l, lid0, t55, t61.as_ptr() as *const u8, 0u32, t71, x10);
			}
			let t79 = splat(4u32);
			let t80 = t79 * t72;
			let t81 = t59 + t80;
			let t82: R<2> = lo(t81);
			let t83 = t57 + cat_w(t82, Z2);
			sta_u32(t83, t55, t0);
		}
	}
}

/// `intern_head_inner`.
pub(super) unsafe fn i89b98bbb44559823(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x11_16: u64 = 0;
	let mut x11_24: u64 = 0;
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
		x11_24 = (arg2.wrapping_add(24) as *const u64).read_unaligned();
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = t11.wrapping_add(x11_16 as usize);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i5196d35fae160f92(l, lid0, live, x12, 24u64);
		x16 = (x12.wrapping_add(36usize) as *const u8).read_unaligned() as u32;
		x17 = (x12.wrapping_add(37usize) as *const u8).read_unaligned() as u32;
		x18 = (x12.wrapping_add(38usize) as *const u8).read_unaligned() as u32;
		x19 = ((x16 | x17.wrapping_shl(4u32 as u32)) | x18.wrapping_shl(8u32 as u32)) | ((x12.wrapping_add(10usize) as *const u8).read_unaligned() as u32).wrapping_shl(12u32 as u32);
		x20 = 0u32;
		loop {
			if !(x20 < 4u32) { break; }
			x19 = x19 | ((x12.wrapping_add((32u32.wrapping_add(x20) as u64) as usize) as *const u8).read_unaligned() as u32).wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(x20)) as u32);
			let t12 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = i5196d35fae160f92(l, lid0, live, x12, 84u64);
		x22 = 0u32;
		loop {
			if !(x22 < 34u32) { break; }
			(x14.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t13 = x22;
			x22 = x22.wrapping_add(1u32);
		}
		(x14.wrapping_add(356usize) as *mut u32).write_unaligned(x15);
		(x14.wrapping_add(364usize) as *mut u32).write_unaligned(16u32);
		(x14.wrapping_add(368usize) as *mut u32).write_unaligned(x19);
		let t14 = i5196d35fae160f92(l, lid0, live, x12, 44u64);
		(x14.wrapping_add(372usize) as *mut u32).write_unaligned(t14);
		(x14.wrapping_add(376usize) as *mut u32).write_unaligned(1u32);
		(x14.wrapping_add(380usize) as *mut u32).write_unaligned(1u32.wrapping_add(x16));
		(x14.wrapping_add(384usize) as *mut u32).write_unaligned(1u32.wrapping_add(x16).wrapping_add(x17));
		(x14.wrapping_add(388usize) as *mut u32).write_unaligned(1u32.wrapping_add(x16).wrapping_add(x17).wrapping_add(x18));
		let t15 = i5196d35fae160f92(l, lid0, live, x12, 40u64);
		(x14.wrapping_add(392usize) as *mut u32).write_unaligned(t15);
		x23 = 0u32;
		loop {
			if !(x23 < 8u32) { break; }
			let t16 = i5196d35fae160f92(l, lid0, live, x12, 48u32.wrapping_add(4u32.wrapping_mul(x23)) as u64);
			(x14.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(11u32.wrapping_add(x23))) as u64) as usize) as *mut u32).write_unaligned(t16);
			let t17 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		(x14.wrapping_add(428usize) as *mut u32).write_unaligned(255u32);
		(x14.wrapping_add(432usize) as *mut u32).write_unaligned(14641u32);
		let t18 = i5196d35fae160f92(l, lid0, live, x12, 16u64);
		(x14.wrapping_add(444usize) as *mut u32).write_unaligned(t18);
		let t19 = i5196d35fae160f92(l, lid0, live, x12, 80u64);
		(x14.wrapping_add(448usize) as *mut u32).write_unaligned(t19);
		let t20 = i5196d35fae160f92(l, lid0, live, x12, 12u64);
		(x14.wrapping_add(452usize) as *mut u32).write_unaligned(t20.wrapping_add(1u32));
		let t21: u32;
		if ((x11_24) > (((x21) as u64))) {
			t21 = x21.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
		} else {
			t21 = 0u32;
		}
		(x14.wrapping_add(472usize) as *mut u32).write_unaligned(t21);
		x24 = (x13.wrapping_add(320usize) as *const u32).read_unaligned();
		x25 = (x13.wrapping_add(324usize) as *const u32).read_unaligned();
		x26 = 0u32;
		loop {
			if !(x26 < x24.wrapping_add(x25)) { break; }
			(x14.wrapping_add((488u32.wrapping_add(x26) as u64) as usize) as *mut u8).write_unaligned((x13.wrapping_add((328u32.wrapping_add(x26) as u64) as usize) as *const u8).read_unaligned());
			let t22 = x26;
			x26 = x26.wrapping_add(1u32);
		}
		(x14.wrapping_add(344usize) as *mut u32).write_unaligned(x24);
		(x14.wrapping_add(348usize) as *mut u32).write_unaligned(x25);
		(x14.wrapping_add(328usize) as *mut u64).write_unaligned(x15 as u64);
		(x14.wrapping_add(320usize) as *mut u64).write_unaligned((488u32.wrapping_add(x24.wrapping_add(x25).wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32)) as u64).wrapping_add(8u64.wrapping_mul(x15 as u64)).wrapping_sub(320u64));
	}
}

/// `rel_open`.
pub(super) unsafe fn i8a5a805716a06496(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32, x3: R<2>, x4: u32, x5: bool) -> R<2> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = x3 + t0;
	let t2 = ix_on(live, t1);
	x6 = ld_u32(x0 as *const u8, t2, 1);
	let t3 = splat(1u32);
	let t4 = cgt_r(x6, t3);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		t5 = bsl_r(t6, x6, t5);
	}
	{
		t5 = bsl_r(t7, t3, t5);
	}
	x7 = t5;
	let t8: u32;
	if ((x4) > (16u32)) {
		t8 = x4;
	} else {
		t8 = 16u32;
	}
	x8 = t8;
	let t9 = splat(16u32);
	let t10 = t9 * x7;
	let t11 = splat(8u32);
	x9 = i9768c76b245be2e4(l, lid0, live, arg5, x2, t10, t11);
	x10 = i8eac44cf4742a1ab(l, lid0, live, arg5, x2, 120u32.wrapping_mul(x8), 8u32);
	let t12 = splat(4294967295u32);
	let t13 = ceq_r(x9, t12);
	let t14 = ceq_r(x10, t12);
	let t15 = t13 | t14;
	let t16 = live & t15;
	{
		let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t16, t17, res);
		live = live & !t16;
	}
	if any(&live) {
		x11 = 0u32;
		let mut t18 = live;
		loop {
			let t19 = splat(x11);
			let t20 = clt_r(t19, x6);
			t18 = t18 & t20;
			if !any(&t18) { break; }
			let t21 = splat(16u32.wrapping_mul(x11));
			let t22 = x9 + t21;
			let t23 = splat64(9223372036854775807i64 as u64);
			let t24 = words2(t22);
			stj_u64(t18, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
			let t25 = splat(16u32.wrapping_mul(x11));
			let t26 = x9 + t25;
			let t27 = t26 + t11;
			let t28 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			let t29 = words2(t27);
			stj_u64(t18, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
			let t30 = t18 & live;
			let t31 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			if !(x12 < 120u32.wrapping_mul(x8)) { break; }
			let t32 = splat(x12);
			let t33 = x10 + t32;
			let t34 = splat64(0u64);
			let t35 = words2(t33);
			stj_u64(live, t34, |j| (x0 as *mut u8).add(t35[j] as usize * 1));
			x12 = x12.wrapping_add(8u32);
		}
		let t36 = splat(120u32);
		let t37 = x3 + t36;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = words2(t37);
			let t40 = words2(x9);
			let t41 = words2(x6);
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t39[j], t40[j], t41[j], 8u32);
			}
		} else {
			i56bee6919b727b41(l, lid0, live, x0, t37, x9, x6, 8u32);
		}
		let t43 = splat(112u32);
		let t44 = x3 + t43;
		let t45 = bits(&live);
		if t45.count_ones() <= 2 {
			let t46 = words2(t44);
			let t47 = words2(x10);
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t46[j], t47[j], x8, 8u32);
			}
		} else {
			let t49 = splat(x8);
			i56bee6919b727b41(l, lid0, live, x0, t44, x10, t49, 8u32);
		}
		if x5 {
			let t50 = t11 * x7;
			x13 = i9768c76b245be2e4(l, lid0, live, arg5, x2, t50, t11);
			let t51 = ceq_r(x13, t12);
			let t52 = live & t51;
			{
				let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t52, t53, res);
				live = live & !t52;
			}
			if any(&live) {
				x14 = 0u32;
				let mut t54 = live;
				loop {
					let t55 = splat(x14);
					let t56 = clt_r(t55, x7);
					t54 = t54 & t56;
					if !any(&t54) { break; }
					let t57 = splat(8u32.wrapping_mul(x14));
					let t58 = x13 + t57;
					let t59 = splat64(0u64);
					let t60 = words2(t58);
					stj_u64(t54, t59, |j| (x0 as *mut u8).add(t60[j] as usize * 1));
					let t61 = t54 & live;
					let t62 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t63 = splat(216u32);
				let t64 = x3 + t63;
				let t65 = t11 * x6;
				let t66 = bits(&live);
				if t66.count_ones() <= 2 {
					let t67 = words2(t64);
					let t68 = words2(x13);
					let t69 = words2(t65);
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t67[j], t68[j], t69[j], 1u32);
					}
				} else {
					i56bee6919b727b41(l, lid0, live, x0, t64, x13, t65, 1u32);
				}
			}
		}
		if any(&live) {
			let t71 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t71, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_wide_grid`.
pub(super) unsafe fn i8a5db54fa690bdfb(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	x2 = i17446045e25d06db(l, lid0, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < (x1.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add((arg5.wrapping_add((x4.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(137u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add((x1.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `sk_atomic_add`.
#[inline]
pub(super) unsafe fn i8a7bcc05fe540ca0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>, x1: R<2>) {
	let mut live = k;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x0i[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x0i[r])));
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = i1e5b5188ef48fa5e(l, lid0, live, t4, x1);
}

/// `sk_unzigzag`.
#[inline]
pub(super) unsafe fn i8b094cc3a77ea835(l: &Launch, lid0: u32, x0: u64) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_shr(1u64 as u32) as i64) ^ ((x0 & 1u64) as i64).wrapping_neg();
	return res;
}

/// `cache_hash`.
pub(super) unsafe fn i8b0e142c3b13ecea(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32, x2: *const u8) -> u32 {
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

/// `k_arity`.
pub(super) unsafe fn i8b682643190d5eea(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1 = [0u8; 32];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x1.as_mut_ptr() as *const u8) as *mut u8, 0, 32); }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2u32);
	res = ((x1.as_mut_ptr() as *const u8).wrapping_add((x0 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_column`.
pub(super) unsafe fn i8c4b0bf47ab15e17(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32, x3: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 40u32);
	let t1 = x3 * t0;
	let t2 = i81d4b4ae07135b6b(l, lid0, live, x0, x1, 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 4u32);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	let t6 = splat(1024u32);
	x5 = if09668606600aa7b(l, lid0, live, t5, t6);
	let t7 = i81d4b4ae07135b6b(l, lid0, live, x0, x1, x2);
	let t8 = x5 * t7;
	res = x4 + t8;
	return res;
}

