//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_count_items_inner`.
pub(super) unsafe fn i559423fc76783a16(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					id0cf9d0055c9bfeb(l, lid0, arg0);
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
							let t24 = i302237a936e4d3b5(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i302237a936e4d3b5(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_xpasses_items_inner`.
pub(super) unsafe fn i55a69e89189c4532(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					id0cf9d0055c9bfeb(l, lid0, arg0);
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
							let t24 = i292f2867ba5a8d32(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i292f2867ba5a8d32(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_sg_inclusive_sum_ref`.
pub(super) unsafe fn i55f9ebaafbad9858(l: &Launch, lid0: u32, k: R<2>, mut x0: R<2>, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = 1u32;
	loop {
		if !(x2 < 8u32) { break; }
		x3 = if6a0d53e184e9146(l, lid0, live, x0, x2);
		let t0 = splat(x2);
		let t1 = cge_r(x1, t0);
		let t2 = live & t1;
		{
			let t3 = x0 + x3;
			x0 = bsl_r(t2, t3, x0);
		}
		x2 = x2.wrapping_shl(1u32 as u32);
	}
	res = x0;
	return res;
}

/// `fx_checked_here`.
pub(super) unsafe fn i5652e55e6369bad7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(5u32);
	let t3 = t1 + t2;
	let t4 = splat(4u32);
	let t5 = t4 * t3;
	let t6 = splat(448u32);
	let t7 = t6 + t5;
	let t8 = ix_on(live, t7);
	x2 = ld_u32(a0 as *const u8, t8, 1);
	let mut t9: bool = a1 == 4u32;
	if t9 {
		t9 = a2 == 1u32;
	}
	if t9 {
		let t10 = splat(1u32);
		let t11 = ceq_r(x2, t10);
		let t12 = t0 * x1;
		let t13 = t12 + t4;
		let t14 = t4 * t13;
		let t15 = t6 + t14;
		let t16 = ix_on(live, t15);
		let t17 = ld_u32(a0 as *const u8, t16, 1);
		let t18 = splat(a3);
		let t19 = ceq_r(t17, t18);
		res = t11 & t19;
		return res;
	}
	if ((a1) == (4u32)) {
		let t20 = splat(3u32);
		res = ceq_r(x2, t20);
		return res;
	}
	let t21 = Z2;
	res = ceq_r(x2, t21);
	return res;
}

/// `wave_source_scan_inner`.
pub(super) unsafe fn i56a36e2422192bde(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = ib088d4c63183690b(l, lid0, live, x12);
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = i6c8d9ff3a92adc0d(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = i42df9b8a8d868343(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (1u32)) {
					break 't12;
				}
				let t14 = i9568d7140582a59f(l, lid0, live, x11, x12, x19, x18);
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
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t17 = ib088d4c63183690b(l, lid0, live, t18);
		}
		x21 = t17;
		let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x22 = ib088d4c63183690b(l, lid0, live, t19);
		let t20: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x21.wrapping_add(x14))) as u64;
		let t21 = i8e0c80718530827d(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = i8e0c80718530827d(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		x23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't24: loop {
			if !(x28 < x13) { break; }
			't25: {
				let t26 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t26 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (1u32)) {
					break 't25;
				}
				let t27 = i9568d7140582a59f(l, lid0, live, x11, x12, x28, x18);
				if t27 {
					let t28 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t28 as u64) as usize) as *mut u32).write_unaligned(268435456u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t29 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(268435456u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t30 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t31: bool = 1u32 == 1u32;
		if !t31 {
			t31 = 1u32 == 2u32;
		}
		let mut t32: bool = t31;
		if !t32 {
			t32 = 1u32 == 3u32;
		}
		if t32 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
			if ((1u32) != (3u32)) {
				(x25.wrapping_add(328usize) as *mut u64).write_unaligned((x25.wrapping_add(328usize) as *const u64).read_unaligned().wrapping_add(x14 as u64));
			}
		}
	}
}

/// `span_set`.
pub(super) unsafe fn i56bee6919b727b41(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: u32) {
	let mut x5 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!x4.wrapping_sub(1u32));
	let t1 = x1 & t0;
	x5 = cat_w(lo(t1), Z2);
	let t2 = Z2;
	let t3 = ceq_r(x3, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = splat(0i32 as u32);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t8: R<2> = lo(x2);
		let t9 = cat_w(t8, Z2) - x5;
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat(t10 as u32);
		let t12 = splat((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[2]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		vst1q_u32(t13xl.as_mut_ptr().add(4), t9[1]); vst1q_u32(t13xh.as_mut_ptr().add(4), t9[3]); vst1q_u32(t13yl.as_mut_ptr().add(4), t11[1]); vst1q_u32(t13yh.as_mut_ptr().add(4), t12[1]);
		for j in 0..8 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: R<2> = R([vld1q_u32(t13xl.as_ptr().add(0)), vld1q_u32(t13xl.as_ptr().add(4))]);
		let t15: R<2> = R([vld1q_u32(t13xh.as_ptr().add(0)), vld1q_u32(t13xh.as_ptr().add(4))]);
		let t16 = cat_w(t14, t15);
		let t17: R<2> = lo(t16);
		t4 = bsl_r(t6, t17, t4);
	}
	let t18 = words2(x1);
	stj_u32(live, t4, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
	let t19 = splat(4u32);
	let t20 = x1 + t19;
	let t21 = words2(t20);
	stj_u32(live, x3, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
}

/// `consolidate_count_inner`.
pub(super) unsafe fn i56db23e554638af7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x16_0: *const u8 = core::ptr::null();
	let mut x16_24: u32 = 0;
	let mut x16_28: u32 = 0;
	let mut x16_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let mut x22 = Z2;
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
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i967e50dd4d3dab34(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	x15_36 = (t15.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, x15_36);
	x16_0 = (t17.as_ptr() as *const *const u8).read_unaligned();
	x16_24 = (t17.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x16_28 = (t17.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x16_32 = (t17.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		x21 = x9.wrapping_add(x13.wrapping_mul(64u32).wrapping_add(x20));
		let t18 = iota(x9.wrapping_add(x20));
		let t19 = splat(64u32);
		let t20 = clt_r(t18, t19);
		let t21 = iota(x21);
		let t22 = splat(x15_36);
		let t23 = clt_r(t21, t22);
		let t24 = t20 & t23;
		let mut t25 = Z2;
		let t26 = !t24;
		if any(&t24) {
			let t27: R<2>;
			if (4u32) == 4u32 && ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
				let t28 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(4 * r))));
			} else {
				let mut t29 = Z2;
				if ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
					let t30 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
					let t31 = (4u32 as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x21.wrapping_mul(4u32).wrapping_add(x16_24)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t33 = ix_on(t24, t32);
					t29 = ld_u32(x16_0 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			t25 = bsl_r(t24, t27, t25);
		}
		{
			let t34 = splat(0i32 as u32);
			t25 = bsl_r(t26, t34, t25);
		}
		x22 = t25;
		let t35 = splat(0i32 as u32);
		let t36 = cne_r(x22, t35);
		let mut t37 = Z2;
		let t38 = !t36;
		{
			let t39 = splat(1u32);
			t37 = bsl_r(t36, t39, t37);
		}
		{
			let t40 = Z2;
			t37 = bsl_r(t38, t40, t37);
		}
		let t41 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t37, x9, x10, arg8);
		x18 = x18.wrapping_add(t41);
		let t42: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t35[r]))));
		let mut t43 = Z2;
		let t44 = !t42;
		{
			let t45 = splat(1u32);
			t43 = bsl_r(t42, t45, t43);
		}
		{
			let t46 = Z2;
			t43 = bsl_r(t44, t46, t43);
		}
		let t47 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t43, x9, x10, arg8);
		x19 = x19.wrapping_add(t47);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t48 = iota(x9);
		let t49 = Z2;
		let t50 = ceq_r(t48, t49);
		let t51 = live & t50;
		{
			if any(&t51) { (x16_0.wrapping_add((x16_28.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x18); }
			if any(&t51) { (x16_0.wrapping_add((x16_32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x19); }
		}
	}
}

/// `k0_put`.
pub(super) unsafe fn i571f21e067fb231a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: R<4>, x3: R<4>, x4: R<4>, x5: i64, x6: R<4>, x7: R<4>) {
	let mut x8 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(128u64 as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t2, t2);
	let t8 = t7 & t6;
	let t9 = live & t8;
	if any(&t9) {
		let t10: R<2>;
		let t11 = bits(&t9);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 8];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i8b682643190d5eea(l, lid0, splat(u32::MAX), x1);
				t12[j] = t14;
			}
			t10 = regs2(t12);
		} else {
			let t15 = i8b682643190d5eea(l, lid0, t9, x1);
			t10 = splat(t15);
		}
		x8 = t10;
		let t16 = ix_on(t9, t0);
		let t17 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t16, 136);
		let t18 = ix_on(t9, t0);
		let t19 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 136);
		let t20 = bits(&t9);
		if t20.count_ones() <= 2 {
			let t21 = words4(t17);
			let t22 = words2(t19);
			let t23 = words4(x2);
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j], 0u32, ((t23[8 + j] as u64) << 32 | t23[j] as u64) as i64);
			}
		} else {
			let t25 = Z2;
			i7c9459bd73b0d288(l, lid0, t9, t17, t19, t25, x2);
		}
		let t26 = ix_on(t9, t0);
		let t27 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t26, 136);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 136);
		let t30 = bits(&t9);
		if t30.count_ones() <= 2 {
			let t31 = words4(t27);
			let t32 = words2(t29);
			let t33 = words4(x3);
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j], 1u32, ((t33[8 + j] as u64) << 32 | t33[j] as u64) as i64);
			}
		} else {
			let t35 = splat(1u32);
			i7c9459bd73b0d288(l, lid0, t9, t27, t29, t35, x3);
		}
		let t36 = splat(2u32);
		let t37 = cgt_r(x8, t36);
		let t38 = t37 & t9;
		if any(&t38) {
			let t39 = ix_on(t9, t0);
			let t40 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t39, 136);
			let t41 = ix_on(t9, t0);
			let t42 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t41, 136);
			let t43 = bits(&t9);
			if t43.count_ones() <= 2 {
				let t44 = words4(t40);
				let t45 = words2(t42);
				let t46 = words4(x4);
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 2u32, ((t46[8 + j] as u64) << 32 | t46[j] as u64) as i64);
				}
			} else {
				i7c9459bd73b0d288(l, lid0, t9, t40, t42, t36, x4);
			}
		}
		let t48 = splat(3u32);
		let t49 = cgt_r(x8, t48);
		let t50 = t49 & t9;
		if any(&t50) {
			let t51 = ix_on(t9, t0);
			let t52 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t51, 136);
			let t53 = ix_on(t9, t0);
			let t54 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t53, 136);
			let t55 = bits(&t9);
			if t55.count_ones() <= 2 {
				let t56 = words4(t52);
				let t57 = words2(t54);
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 3u32, x5);
				}
			} else {
				let t59 = splat64(x5 as u64);
				i7c9459bd73b0d288(l, lid0, t9, t52, t54, t48, t59);
			}
			let t60 = ix_on(t9, t0);
			let t61 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t60, 136);
			let t62 = ix_on(t9, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t62, 136);
			let t64 = bits(&t9);
			if t64.count_ones() <= 2 {
				let t65 = words4(t61);
				let t66 = words2(t63);
				let t67 = words4(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 4u32, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as i64);
				}
			} else {
				let t69 = splat(4u32);
				i7c9459bd73b0d288(l, lid0, t9, t61, t63, t69, x6);
			}
			let t70 = ix_on(t9, t0);
			let t71 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t70, 136);
			let t72 = ix_on(t9, t0);
			let t73 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t72, 136);
			let t74 = bits(&t9);
			if t74.count_ones() <= 2 {
				let t75 = words4(t71);
				let t76 = words2(t73);
				let t77 = words4(x7);
				let mut t78 = t74;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], 5u32, ((t77[8 + j] as u64) << 32 | t77[j] as u64) as i64);
				}
			} else {
				let t79 = splat(5u32);
				i7c9459bd73b0d288(l, lid0, t9, t71, t73, t79, x7);
			}
		}
		let t80 = ix_on(t9, t0);
		let t81 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t80, 136);
		let t82 = ix_on(t9, t0);
		let t83 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t82, 136);
		let t84 = ix_on(t9, t0);
		let t85 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t84, 136);
		ibb48788fdacf9211(l, lid0, t9, t81, t83, t85);
		let t86 = ix_on(t9, t0);
		let t87 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t86, 136);
		let t88 = t87;
		let t89 = splat(1u32);
		let t90 = t87 + t89;
		let t91 = words2(t0);
		stj_u32(t9, t90, |j| (x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t91[j] as usize * 136));
	}
	let t92 = ix_on(live, t0);
	let t93 = ld_u32(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t92, 136);
	let t94 = t93;
	let t95 = splat(1u32);
	let t96 = t93 + t95;
	let t97 = words2(t0);
	stj_u32(live, t96, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t97[j] as usize * 136));
}

/// `wave_retract_write_items_n`.
#[inline]
pub(super) unsafe fn i572007173314cc42(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = id97af64fc56f8a79(l, lid0, live, t0);
	return res;
}

/// `ch_loc_col`.
#[inline]
pub(super) unsafe fn i573ef13bf854d876(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	let t1 = splat(255u32);
	res = t0 & t1;
	return res;
}

/// `ukl_atomic_max`.
#[inline]
pub(super) unsafe fn i574d8ee121029aee(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_max(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `st_op`.
#[inline]
pub(super) unsafe fn i57573a10148c7564(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	res = lda_u32(t1, live);
	return res;
}

/// `sk_rho`.
pub(super) unsafe fn i57e3d928ef3cb995(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = x0.wrapping_shl(8u64 as u32) | 128u64;
	x2 = 0u32;
	loop {
		if !((x1 & 9223372036854775808u64) == 0u64) { break; }
		x1 = x1.wrapping_shl(1u64 as u32);
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x2.wrapping_add(1u32);
	return res;
}

/// `intern_scan_items_n`.
#[inline]
pub(super) unsafe fn i57ef14194d3e33ab(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_xval`.
pub(super) unsafe fn i57f018030e67ae88(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(a0 as *const u8, t0, 1);
	let t2 = splat(2u32);
	let t3 = ceq_r(t1, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = splat(4u32);
		let t8 = x1 + t7;
		let t9 = ix_on(t5, t8);
		let t10 = ld_u32(a0 as *const u8, t9, 1);
		let t11 = ibd3d567dca148a06(l, lid0, t5, x0, t10);
		t4 = bsl_w(t5, t11, t4);
	}
	if any(&t6) {
		let t12: R<4>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = words2(x1);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), a0, t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[8 + j] = (t18 >> 32) as u32;
			}
			t12 = regs4(t15);
		} else {
			let t19 = splat64(a0 as usize as u64);
			t12 = i4cd05dd80ba711de(l, lid0, t6, t19, x1);
		}
		t4 = bsl_w(t6, t12, t4);
	}
	res = t4;
	return res;
}

/// `perm_span`.
pub(super) unsafe fn i581794477f5ef7a3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> [[u8; 8]; 8] {
	let [mut x4, mut x5_0, mut x5_4] = [Z2; 3];
	let [mut x2, mut x3] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	x2 = x0 + splat64(8u64);
	let t0 = addrs_w(x2, live);
	x3 = x0 + splat64(72u64);
	let t1 = addrs_w(x3, live);
	x4 = i47ada9de22539ade(l, lid0, live, x2, x1);
	let t2 = Z2;
	x5_0 = t2;
	x5_4 = t2;
	x5_0 = t2;
	x5_4 = t2;
	let t3 = ia91eaf7b013fae08(l, lid0, live, x2);
	let t4 = clt_r(x4, t3);
	let t5 = live & t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7: R<4>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words4(x2);
			let t10 = words2(x4);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t7 = regs4(t11);
		} else {
			t7 = i9429ea1a8ac414d9(l, lid0, t5, x2, x4);
		}
		let t15 = eq64(t7, x1);
		t6 = bsl_r(t5, t15, t6);
	}
	let t16 = live & t6;
	{
		let t17: R<4>;
		let t18 = bits(&t16);
		if t18.count_ones() <= 2 {
			let t19 = words4(x3);
			let t20 = words2(x4);
			let mut t21 = [0u32; 16];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				let t24: u64 = t23 as u64;
				t21[j] = t24 as u32;
				t21[8 + j] = (t24 >> 32) as u32;
			}
			t17 = regs4(t21);
		} else {
			t17 = i9429ea1a8ac414d9(l, lid0, t16, x3, x4);
		}
		let t25: R<2> = lo(t17);
		x5_0 = bsl_r(t16, t25, x5_0);
		let t26 = splat(1u32);
		let t27 = x4 + t26;
		let t28: R<4>;
		let t29 = bits(&t16);
		if t29.count_ones() <= 2 {
			let t30 = words4(x3);
			let t31 = words2(t27);
			let mut t32 = [0u32; 16];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j]);
				let t35: u64 = t34 as u64;
				t32[j] = t35 as u32;
				t32[8 + j] = (t35 >> 32) as u32;
			}
			t28 = regs4(t32);
		} else {
			t28 = i9429ea1a8ac414d9(l, lid0, t16, x3, t27);
		}
		let t36: R<2> = lo(t28);
		x5_4 = bsl_r(t16, t36, x5_4);
	}
	let mut t37 = [[0u8; 8]; 8];
	let t38 = words2(x5_0);
	let t39 = words2(x5_4);
	for j in 0..8 { (t37[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t38[j]); (t37[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t39[j]); }
	for j in 0..8 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `enc_stats`.
pub(super) unsafe fn i5818e9d9f297462b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 88] {
	let mut x2 = [0u8; 88];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut i64).write_unaligned((x0.wrapping_add((x1 as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add((x1.wrapping_add(16u32) as u64) as usize) as *const u64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *const u64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(40u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add((x1.wrapping_add(48u32) as u64) as usize) as *const u64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(60u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(64u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(72u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(80u32) as u64) as usize) as *const i64).read_unaligned());
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

/// `ch_lower`.
pub(super) unsafe fn i5832e7a63c44865f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x15: bool = false;
	let mut x28: u32 = 0;
	let mut x35: u32 = 0;
	let mut x47: u32 = 0;
	let mut x56: u32 = 0;
	let mut x67: u32 = 0;
	let mut x75: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x36, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x64, mut x65, mut x66, mut x68, mut x70, mut x71, mut x72, mut x73, mut x74, mut x76, mut x78, mut x79, mut x80, mut x81] = [Z2; 52];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x16, mut x17, mut x25, mut x26, mut x30, mut x37, mut x38, mut x39, mut x40, mut x49, mut x63, mut x69, mut x77] = [Z4; 18];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i387df36babf3e81f(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = Z2;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = iota(x2);
		let t8 = Z2;
		x5 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t8);
		let t9 = splat(1u32);
		x6 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t9);
		let t10 = splat(2u32);
		x7 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t10);
		x8 = i64a398ccb4b82f49(l, lid0, live, x0, x1, x5, x6);
		let t11: R<4>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 23u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t11 = regs4(t13);
		} else {
			let t17 = i2d811dd0d40d6ed8(l, lid0, live, x1, 23u32);
			t11 = splat64(t17 as u64);
		}
		x9 = t11;
		let t18: R<4>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 16];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 22u32);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t18 = regs4(t20);
		} else {
			let t24 = i2d811dd0d40d6ed8(l, lid0, live, x1, 22u32);
			t18 = splat64(t24 as u64);
		}
		x10 = t18;
		x11 = t1;
		x12 = t1;
		x13 = t8;
		x14 = t8;
		x15 = 1i32 != 0;
		let t25 = splat64(0i64 as u64);
		x16 = t25;
		x17 = t25;
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x18 = i2087cbf207946927(l, lid0, live, x0, x5, x6, t26, t25, t25);
		let mut t27 = live;
		loop {
			let t28 = cne_r(x18, t1);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			x16 = i13051206617fb895(l, lid0, t27, x0, x18);
			x17 = i01879d3765351561(l, lid0, t27, x0, x18);
			x15 = 0i32 != 0;
			let t29 = splat(a2);
			let t30 = splat(4u32);
			let t31 = ib22974c45b223b2c(l, lid0, t27, t5, t29, x18, t30);
			let t32 = ne64(t31, x9);
			let t33 = t27 & t32;
			{
				let t34 = x14;
				x14 = x14 - t33;
				let t35 = splat(x3);
				let t36 = ceq_r(x14, t35);
				let t37: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x3 > 0u32 { u32::MAX } else { 0 }), t36[r])));
				let t38 = t33 & t37;
				{
					x11 = bsl_r(t38, x18, x11);
					x12 = bsl_r(t38, x13, x12);
				}
			}
			let t39 = x13;
			x13 = x13 - t27;
			let t40 = t27 & live;
			let t41 = splat(if x15 { u32::MAX } else { 0 });
			x18 = i2087cbf207946927(l, lid0, t40, x0, x5, x6, t41, x16, x17);
		}
		let t42 = !x8;
		let t43 = x14 + t9;
		let t44 = splat(x3);
		let t45 = ceq_r(t44, t43);
		x19 = t42 & t45;
		let t46 = splat64(((-1i32) as i64) as u64);
		let t47 = splat64(((-1i32) as i64) as u64);
		x20 = i7e2e3edefcb88690(l, lid0, live, x0, x5, x6, t46, t47);
		let t48: R<2> = lo(x5);
		let t49 = x4 + t8;
		let t50 = words2(t49);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t50[j] as usize * 1));
		let t51: R<2> = lo(x6);
		let t52 = splat(4u32);
		let t53 = x4 + t52;
		let t54 = words2(t53);
		stj_u32(live, t51, |j| (x1 as *mut u8).add(t54[j] as usize * 1));
		let t55: R<2> = lo(x7);
		let t56 = splat(8u32);
		let t57 = x4 + t56;
		let t58 = words2(t57);
		stj_u32(live, t55, |j| (x1 as *mut u8).add(t58[j] as usize * 1));
		let t59 = i4f786ebe1298688c(l, lid0, live, x0, x5);
		let t60 = splat(12u32);
		let t61 = x4 + t60;
		let t62 = words2(t61);
		stj_u32(live, t59, |j| (x1 as *mut u8).add(t62[j] as usize * 1));
		let t63 = splat(16u32);
		let t64 = x4 + t63;
		let t65 = words2(t64);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t65[j] as usize * 1));
		let mut t66 = Z2;
		let t67 = live & x8;
		let t68 = live & !x8;
		{
			t66 = bsl_r(t67, t8, t66);
		}
		{
			let mut t69 = Z2;
			let t70 = t68 & x19;
			let t71 = t68 & !x19;
			{
				t69 = bsl_r(t70, t10, t69);
			}
			{
				t69 = bsl_r(t71, t9, t69);
			}
			t66 = bsl_r(t68, t69, t66);
		}
		let t72 = splat(20u32);
		let t73 = x4 + t72;
		let t74 = words2(t73);
		stj_u32(live, t66, |j| (x1 as *mut u8).add(t74[j] as usize * 1));
		let mut t75 = Z2;
		let t76 = live & x19;
		let t77 = live & !x19;
		{
			t75 = bsl_r(t76, t9, t75);
		}
		{
			t75 = bsl_r(t77, t8, t75);
		}
		let t78 = x13 + t75;
		let t79 = splat(24u32);
		let t80 = x4 + t79;
		let t81 = words2(t80);
		stj_u32(live, t78, |j| (x1 as *mut u8).add(t81[j] as usize * 1));
		let t82 = splat(28u32);
		let t83 = x4 + t82;
		let t84 = words2(t83);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85 = splat(32u32);
		let t86 = x4 + t85;
		let t87 = words2(t86);
		stj_u32(live, x20, |j| (x1 as *mut u8).add(t87[j] as usize * 1));
		let t88 = splat(36u32);
		let t89 = x4 + t88;
		let t90 = words2(t89);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91 = splat(40u32);
		let t92 = x4 + t91;
		let t93 = splat(x3);
		let t94 = words2(t92);
		stj_u32(live, t93, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95 = splat(44u32);
		let t96 = x4 + t95;
		let t97 = words2(t96);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
		x21 = t60;
		x22 = t8;
		x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x25 = t25;
		x26 = t25;
		let t98 = live & x19;
		if any(&t98) {
			let t99 = t52 * x21;
			let t100 = x4 + t99;
			let t101 = splat(7u32);
			let t102 = words2(t100);
			stj_u32(t98, t101, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
			let t103: R<2> = lo(x7);
			let t104 = x21 + t9;
			let t105 = t52 * t104;
			let t106 = x4 + t105;
			let t107 = words2(t106);
			stj_u32(t98, t103, |j| (x1 as *mut u8).add(t107[j] as usize * 1));
			let t108 = x21 + t10;
			let t109 = t52 * t108;
			let t110 = x4 + t109;
			let t111 = words2(t110);
			stj_u32(t98, x20, |j| (x1 as *mut u8).add(t111[j] as usize * 1));
			let t112 = splat(3u32);
			let t113 = x21 + t112;
			let t114 = t52 * t113;
			let t115 = x4 + t114;
			let t116 = splat(511u32);
			let t117 = words2(t115);
			stj_u32(t98, t116, |j| (x1 as *mut u8).add(t117[j] as usize * 1));
			let t118 = x21 + t52;
			let t119 = t52 * t118;
			let t120 = x4 + t119;
			let t121 = words2(t120);
			stj_u32(t98, t1, |j| (x1 as *mut u8).add(t121[j] as usize * 1));
			let t122 = splat(5u32);
			let t123 = x21 + t122;
			let t124 = t52 * t123;
			let t125 = x4 + t124;
			let t126 = words2(t125);
			stj_u32(t98, t1, |j| (x1 as *mut u8).add(t126[j] as usize * 1));
			let t127 = splat(6u32);
			let t128 = x21 + t127;
			let t129 = t52 * t128;
			let t130 = x4 + t129;
			let t131 = words2(t130);
			stj_u32(t98, t8, |j| (x1 as *mut u8).add(t131[j] as usize * 1));
			x27 = t8;
			x28 = 0u32;
			let mut t132 = t98;
			loop {
				let t133 = splat(x28);
				let t134 = clt_r(t133, x20);
				t132 = t132 & t134;
				if !any(&t132) { break; }
				let t135 = splat64(((-1i32) as i64) as u64);
				let t136 = splat64(((-1i32) as i64) as u64);
				let t137 = splat(x28);
				x29 = idfe127d95db6ea67(l, lid0, t132, x0, x5, x6, t135, t136, t137);
				let t138 = ceq_r(x29, t1);
				let t139 = t132 & t138;
				{
					res = bsl_r(t139, t56, res);
					live = live & !t139;
				}
				let t140 = t132 & live;
				if any(&t140) {
					let t141 = cat_w(lo(x29), Z2);
					x31 = i88dac21a3a11488f(l, lid0, t140, x0, x5, t141, &mut x30);
					x32 = t8;
					let t142 = x21 + t56;
					let t143 = splat(4u32.wrapping_mul(x28));
					x33 = t142 + t143;
					let t144 = t52 * x33;
					let t145 = x4 + t144;
					let t146 = words2(t145);
					stj_u32(t140, t8, |j| (x1 as *mut u8).add(t146[j] as usize * 1));
					let t147 = ceq_r(x31, t9);
					let t148 = t140 & t147;
					if any(&t148) {
						let t149: R<2>;
						let t150 = bits(&t148);
						if t150.count_ones() <= 2 {
							let t151 = words2(x4);
							let t152 = words2(x33);
							let t153 = words4(x30);
							let mut t154 = [0u32; 8];
							let mut t155 = t150;
							while t155 != 0 {
								let j = t155.trailing_zeros() as usize;
								t155 &= t155 - 1;
								let t156 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t151[j], t152[j], ((t153[8 + j] as u64) << 32 | t153[j] as u64) as i64);
								t154[j] = t156;
							}
							t149 = regs2(t154);
						} else {
							t149 = i54bcb1da4862f156(l, lid0, t148, x1, x4, x33, x30);
						}
						x34 = t149;
						let t157 = cne_r(x34, t1);
						let t158 = t148 & t157;
						if any(&t158) {
							x31 = bsl_r(t158, t112, x31);
							let t159 = x34 + t9;
							let t160 = t52 * t159;
							let t161 = x4 + t160;
							let t162 = ix_on(t158, t161);
							let t163 = ld_u32(x1 as *const u8, t162, 1);
							x32 = bsl_r(t158, t163, x32);
						}
						let t164 = t148 & !t157;
						{
							let t165: R<2>;
							let t166 = bits(&t164);
							if t166.count_ones() <= 2 {
								let mut t167 = [0u32; 8];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x28);
									t167[j] = t169;
								}
								t165 = regs2(t167);
							} else {
								let t170 = i1810c14a5cd977f1(l, lid0, t164, 0u32, 254u32, x28);
								t165 = splat(t170);
							}
							x32 = bsl_r(t164, t165, x32);
						}
					}
					let t171 = t140 & !t147;
					if any(&t171) {
						let t172 = ceq_r(x31, t127);
						let t173 = t171 & t172;
						{
							res = bsl_r(t173, t127, res);
							live = live & !t173;
						}
						let t174 = t171 & !t172;
						if any(&t174) {
							let t175 = ceq_r(x31, t8);
							let t176 = t174 & t175;
							{
								res = bsl_r(t176, t56, res);
								live = live & !t176;
							}
						}
					}
					let t177 = t140 & live;
					if any(&t177) {
						let t178 = ceq_r(x31, t52);
						let t179 = ceq_r(x31, t122);
						let t180 = t178 | t179;
						let t181 = t177 & t180;
						{
							let t182 = splat(1u32.wrapping_shl(x28 as u32));
							let t183 = x27 | t182;
							x27 = bsl_r(t181, t183, x27);
						}
						let t184 = t52 * x33;
						let t185 = x4 + t184;
						let t186 = words2(t185);
						stj_u32(t177, x31, |j| (x1 as *mut u8).add(t186[j] as usize * 1));
						let t187 = x33 + t9;
						let t188 = t52 * t187;
						let t189 = x4 + t188;
						let t190 = words2(t189);
						stj_u32(t177, x32, |j| (x1 as *mut u8).add(t190[j] as usize * 1));
						let t191: R<2> = lo(x30);
						let t192 = x33 + t10;
						let t193 = t52 * t192;
						let t194 = x4 + t193;
						let t195 = words2(t194);
						stj_u32(t177, t191, |j| (x1 as *mut u8).add(t195[j] as usize * 1));
						let t196 = shr64(x30, 32u64 as u32);
						let t197: R<2> = lo(t196);
						let t198 = x33 + t112;
						let t199 = t52 * t198;
						let t200 = x4 + t199;
						let t201 = words2(t200);
						stj_u32(t177, t197, |j| (x1 as *mut u8).add(t201[j] as usize * 1));
					}
				}
				let t202 = t132 & live;
				let t203 = x28;
				x28 = x28.wrapping_add(1u32);
				t132 = t132 & live;
			}
			let t204 = t98 & live;
			if any(&t204) {
				let t205 = x21 + t101;
				let t206 = t52 * t205;
				let t207 = x4 + t206;
				let t208 = words2(t207);
				stj_u32(t204, x27, |j| (x1 as *mut u8).add(t208[j] as usize * 1));
				let t209 = t52 * x20;
				let t210 = t56 + t209;
				let t211 = x21 + t210;
				x21 = bsl_r(t204, t211, x21);
				x22 = bsl_r(t204, t9, x22);
				let t212 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = bsl_r(t204, t212, x24);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t213 = live;
			loop {
				let t214 = splat(x35);
				let t215 = clt_r(t214, x13);
				t213 = t213 & t215;
				if !any(&t213) { break; }
				let t216 = cne_r(x11, t1);
				let t217: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t216[r])));
				let t218 = t213 & t217;
				{
					x36 = bsl_r(t218, x11, x36);
				}
				let t219 = t213 & !t217;
				if any(&t219) {
					let t220 = i2087cbf207946927(l, lid0, t219, x0, x5, x6, x23, x25, x26);
					x36 = bsl_r(t219, t220, x36);
					let t221 = ceq_r(x36, x11);
					let t222 = t219 & t221;
					if any(&t222) {
						let t223 = i13051206617fb895(l, lid0, t222, x0, x36);
						x25 = bsl_w(t222, t223, x25);
						let t224 = i01879d3765351561(l, lid0, t222, x0, x36);
						x26 = bsl_w(t222, t224, x26);
						let t225 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x23 = bsl_r(t222, t225, x23);
						let t226 = i2087cbf207946927(l, lid0, t222, x0, x5, x6, x23, x25, x26);
						x36 = bsl_r(t222, t226, x36);
					}
					let t227 = i13051206617fb895(l, lid0, t219, x0, x36);
					x25 = bsl_w(t219, t227, x25);
					let t228 = i01879d3765351561(l, lid0, t219, x0, x36);
					x26 = bsl_w(t219, t228, x26);
					let t229 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x23 = bsl_r(t219, t229, x23);
				}
				x37 = i13051206617fb895(l, lid0, t213, x0, x36);
				x38 = i01879d3765351561(l, lid0, t213, x0, x36);
				let t230 = splat(a2);
				x39 = ib22974c45b223b2c(l, lid0, t213, t5, t230, x36, t52);
				let t231 = splat(5u32);
				x40 = ib22974c45b223b2c(l, lid0, t213, t5, t230, x36, t231);
				x41 = i7e2e3edefcb88690(l, lid0, t213, x0, x5, x6, x37, x38);
				let t232 = cne_r(x11, t1);
				x42 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t232[r])));
				let t233 = ceq_r(x11, t1);
				let t234 = splat(if x35 == 0u32 { u32::MAX } else { 0 });
				let t235 = t233 | t234;
				let mut t236 = Z2;
				let t237 = t213 & t235;
				let t238 = t213 & !t235;
				{
					let t239 = splat(x35);
					t236 = bsl_r(t237, t239, t236);
				}
				{
					let t240 = splat(x35);
					let t241 = cgt_r(t240, x12);
					let mut t242 = Z2;
					let t243 = t238 & t241;
					let t244 = t238 & !t241;
					{
						t242 = bsl_r(t243, t9, t242);
					}
					{
						t242 = bsl_r(t244, t8, t242);
					}
					let t245 = splat(x35.wrapping_sub(1u32));
					let t246 = t245 + t242;
					t236 = bsl_r(t238, t246, t236);
				}
				x43 = t236;
				let t247 = ceq_r(x11, t1);
				let t248 = eq64(x39, x9);
				let t249 = t247 | t248;
				let mut t250 = Z2;
				let t251 = t213 & t249;
				let t252 = t213 & !t249;
				{
					t250 = bsl_r(t251, t8, t250);
				}
				{
					let mut t253 = Z2;
					let t254 = t252 & x42;
					let t255 = t252 & !x42;
					{
						t253 = bsl_r(t254, t10, t253);
					}
					{
						let t256 = clt_r(x43, x12);
						let mut t257 = Z2;
						let t258 = t255 & t256;
						let t259 = t255 & !t256;
						{
							t257 = bsl_r(t258, t52, t257);
						}
						{
							let t260 = splat(3u32);
							t257 = bsl_r(t259, t260, t257);
						}
						t253 = bsl_r(t255, t257, t253);
					}
					t250 = bsl_r(t252, t253, t250);
				}
				x44 = t250;
				x45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x47 = 0u32;
				let mut t261 = t213;
				loop {
					let t262 = splat(x47);
					let t263 = clt_r(t262, x41);
					t261 = t261 & t263;
					if !any(&t261) { break; }
					let t264 = splat(x47);
					x48 = idfe127d95db6ea67(l, lid0, t261, x0, x5, x6, x37, x38, t264);
					let t265 = ceq_r(x48, t1);
					let t266 = t261 & t265;
					{
						res = bsl_r(t266, t56, res);
						live = live & !t266;
					}
					let t267 = t261 & live;
					if any(&t267) {
						let t268 = cat_w(lo(x48), Z2);
						x50 = i88dac21a3a11488f(l, lid0, t267, x0, x5, t268, &mut x49);
						let t269 = ceq_r(x50, t8);
						let t270 = t267 & t269;
						{
							res = bsl_r(t270, t56, res);
							live = live & !t270;
						}
						let t271 = t267 & live;
						if any(&t271) {
							let t272 = ceq_r(x50, t9);
							let t273 = t271 & t272;
							let mut t274: R<2> = t272;
							if any(&t273) {
								let t275: R<2>;
								let t276 = bits(&t273);
								if t276.count_ones() <= 2 {
									let t277 = words2(x4);
									let t278 = words2(x21);
									let t279 = words4(x49);
									let mut t280 = [0u32; 8];
									let mut t281 = t276;
									while t281 != 0 {
										let j = t281.trailing_zeros() as usize;
										t281 &= t281 - 1;
										let t282 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t277[j], t278[j], ((t279[8 + j] as u64) << 32 | t279[j] as u64) as i64);
										t280[j] = t282;
									}
									t275 = regs2(t280);
								} else {
									t275 = i54bcb1da4862f156(l, lid0, t273, x1, x4, x21, x49);
								}
								let t283 = ceq_r(t275, t1);
								t274 = bsl_r(t273, t283, t274);
							}
							let t284 = t271 & t274;
							{
								let t285 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x45 = bsl_r(t284, t285, x45);
							}
							let t286 = splat(6u32);
							let t287 = ceq_r(x50, t286);
							let t288 = t271 & t287;
							{
								let t289 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x46 = bsl_r(t288, t289, x46);
							}
						}
					}
					let t290 = t261 & live;
					let t291 = x47;
					x47 = x47.wrapping_add(1u32);
					t261 = t261 & live;
				}
				let t292 = t213 & live;
				if any(&t292) {
					let t293 = eq64(x39, x9);
					let mut t294 = Z2;
					let t295 = t292 & t293;
					let t296 = t292 & !t293;
					{
						t294 = bsl_r(t295, t1, t294);
					}
					if any(&t296) {
						let t297: R<2>;
						let t298 = bits(&t296);
						if t298.count_ones() <= 2 {
							let t299 = words4(x40);
							let t300 = words2(x41);
							let mut t301 = [0u32; 8];
							let mut t302 = t298;
							while t302 != 0 {
								let j = t302.trailing_zeros() as usize;
								t302 &= t302 - 1;
								let t303 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t299[8 + j] as u64) << 32 | t299[j] as u64) as i64, t300[j]);
								t301[j] = t303;
							}
							t297 = regs2(t301);
						} else {
							t297 = ia7d0f0f6849ad5f8(l, lid0, t296, x1, x40, x41);
						}
						t294 = bsl_r(t296, t297, t294);
					}
					x51 = t294;
					x54 = t8;
					let t304 = eq64(x39, x9);
					let t305 = t292 & t304;
					if any(&t305) {
						x55 = t1;
						x56 = 0u32;
						let mut t306 = t305;
						loop {
							let t307 = ceq_r(x55, t1);
							let t308: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x56 < 6u32 { u32::MAX } else { 0 }), t307[r])));
							t306 = t306 & t308;
							if !any(&t306) { break; }
							let t309: R<4>;
							let t310 = bits(&t306);
							if t310.count_ones() <= 2 {
								let mut t311 = [0u32; 16];
								let mut t312 = t310;
								while t312 != 0 {
									let j = t312.trailing_zeros() as usize;
									t312 &= t312 - 1;
									let t313 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
									let t314: u64 = t313 as u64;
									t311[j] = t314 as u32;
									t311[8 + j] = (t314 >> 32) as u32;
								}
								t309 = regs4(t311);
							} else {
								let t315 = i2d811dd0d40d6ed8(l, lid0, t306, x1, 7u32.wrapping_add(x56));
								t309 = splat64(t315 as u64);
							}
							let t316 = ne64(t309, splat64(0i64 as u64));
							let t317 = t306 & t316;
							let mut t318: R<2> = t316;
							if any(&t317) {
								let t319: R<4>;
								let t320 = bits(&t317);
								if t320.count_ones() <= 2 {
									let mut t321 = [0u32; 16];
									let mut t322 = t320;
									while t322 != 0 {
										let j = t322.trailing_zeros() as usize;
										t322 &= t322 - 1;
										let t323 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
										let t324: u64 = t323 as u64;
										t321[j] = t324 as u32;
										t321[8 + j] = (t324 >> 32) as u32;
									}
									t319 = regs4(t321);
								} else {
									let t325 = i2d811dd0d40d6ed8(l, lid0, t317, x1, 7u32.wrapping_add(x56));
									t319 = splat64(t325 as u64);
								}
								let t326 = eq64(t319, x40);
								t318 = bsl_r(t317, t326, t318);
							}
							let t327 = t306 & t318;
							{
								let t328 = splat(x56);
								x55 = bsl_r(t327, t328, x55);
							}
							let t329 = t306 & live;
							let t330 = x56;
							x56 = x56.wrapping_add(1u32);
						}
						let t331 = ceq_r(x55, t1);
						let t332 = t305 & t331;
						{
							let t333 = splat(7u32);
							res = bsl_r(t332, t333, res);
							live = live & !t332;
						}
						let t334 = t305 & live;
						if any(&t334) {
							let t335 = x45 | x46;
							let t336 = t334 & t335;
							{
								res = bsl_r(t336, t231, res);
								live = live & !t336;
							}
							let t337 = t334 & live;
							if any(&t337) {
								x52 = bsl_r(t337, t231, x52);
								x53 = bsl_r(t337, x55, x53);
							}
						}
					}
					let t338 = t292 & !t304;
					if any(&t338) {
						let t339 = eq64(x39, x10);
						let t340 = t338 & t339;
						if any(&t340) {
							let t341 = !x42;
							let t342 = t341 & x45;
							let t343 = t340 & t342;
							{
								res = bsl_r(t343, t52, res);
								live = live & !t343;
							}
							let t344 = t340 & live;
							if any(&t344) {
								let mut t345 = Z2;
								let t346 = t344 & x42;
								let t347 = t344 & !x42;
								{
									t345 = bsl_r(t346, t9, t345);
								}
								{
									t345 = bsl_r(t347, t52, t345);
								}
								x52 = bsl_r(t344, t345, x52);
								let t348 = ceq_r(x51, t1);
								let mut t349 = Z2;
								let t350 = t344 & t348;
								let t351 = t344 & !t348;
								{
									let t352 = splat(255u32);
									t349 = bsl_r(t350, t352, t349);
								}
								{
									t349 = bsl_r(t351, x51, t349);
								}
								x53 = bsl_r(t344, t349, x53);
								x54 = bsl_r(t344, t9, x54);
							}
						}
						let t353 = t338 & !t339;
						if any(&t353) {
							let t354 = !x8;
							let t355 = x46 & t354;
							let t356 = !x19;
							let t357 = t355 & t356;
							let t358 = x45 | t357;
							let t359 = t353 & !t358;
							let mut t360: R<2> = t358;
							if any(&t359) {
								let t361 = !x8;
								let t362 = t359 & t361;
								let mut t363: R<2> = t361;
								if any(&t362) {
									let t364 = eq64(x40, x7);
									let t365 = t362 & !t364;
									let mut t366: R<2> = t364;
									if any(&t365) {
										let t367 = i716b424fdf467c2e(l, lid0, t365, x0, x40);
										t366 = bsl_r(t365, t367, t366);
									}
									t363 = bsl_r(t362, t366, t363);
								}
								t360 = bsl_r(t359, t363, t360);
							}
							x57 = t360;
							let t368 = x57 & x24;
							let t369 = x42 | t368;
							let mut t370 = Z2;
							let t371 = t353 & t369;
							let t372 = t353 & !t369;
							{
								t370 = bsl_r(t371, t9, t370);
							}
							{
								let mut t373 = Z2;
								let t374 = t372 & x57;
								let t375 = t372 & !x57;
								{
									t373 = bsl_r(t374, t10, t373);
								}
								{
									let t376 = splat(3u32);
									t373 = bsl_r(t375, t376, t373);
								}
								t370 = bsl_r(t372, t373, t370);
							}
							x52 = bsl_r(t353, t370, x52);
							let t377 = ceq_r(x51, t1);
							let mut t378 = Z2;
							let t379 = t353 & t377;
							let t380 = t353 & !t377;
							{
								let t381 = splat(255u32);
								t378 = bsl_r(t379, t381, t378);
							}
							{
								t378 = bsl_r(t380, x51, t378);
							}
							x53 = bsl_r(t353, t378, x53);
						}
					}
					let t382 = t292 & live;
					if any(&t382) {
						x58 = t1;
						x59 = splat(255u32);
						let t383 = ceq_r(x52, t9);
						let t384 = ceq_r(x52, t10);
						let t385 = t383 | t384;
						let t386 = t382 & t385;
						if any(&t386) {
							let t387 = ceq_r(x51, t1);
							let mut t388 = Z2;
							let t389 = t386 & t387;
							let t390 = t386 & !t387;
							{
								t388 = bsl_r(t389, t1, t388);
							}
							if any(&t390) {
								let t391: R<2>;
								let t392 = bits(&t390);
								if t392.count_ones() <= 2 {
									let t393 = words2(x51);
									let mut t394 = [0u32; 8];
									let mut t395 = t392;
									while t395 != 0 {
										let j = t395.trailing_zeros() as usize;
										t395 &= t395 - 1;
										let t396 = icf4397005e52595b(l, lid0, splat(u32::MAX), t393[j]);
										t394[j] = t396;
									}
									t391 = regs2(t394);
								} else {
									t391 = i85d1fdb37ae7eb81(l, lid0, t390, x51);
								}
								t388 = bsl_r(t390, t391, t388);
							}
							x60 = t388;
							x61 = t1;
							let t397 = cne_r(x60, t1);
							let t398 = t386 & t397;
							if any(&t398) {
								x62 = idfe127d95db6ea67(l, lid0, t398, x0, x5, x6, x37, x38, x60);
								let t399 = cne_r(x62, t1);
								let t400 = t398 & t399;
								let mut t401: R<2> = t399;
								if any(&t400) {
									let t402 = cat_w(lo(x62), Z2);
									let t403 = i88dac21a3a11488f(l, lid0, t400, x0, x5, t402, &mut x63);
									let t404 = ceq_r(t403, t9);
									t401 = bsl_r(t400, t404, t401);
								}
								let t405 = t398 & t401;
								if any(&t405) {
									let t406: R<2>;
									let t407 = bits(&t405);
									if t407.count_ones() <= 2 {
										let t408 = words2(x4);
										let t409 = words2(x21);
										let t410 = words4(x63);
										let mut t411 = [0u32; 8];
										let mut t412 = t407;
										while t412 != 0 {
											let j = t412.trailing_zeros() as usize;
											t412 &= t412 - 1;
											let t413 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t408[j], t409[j], ((t410[8 + j] as u64) << 32 | t410[j] as u64) as i64);
											t411[j] = t413;
										}
										t406 = regs2(t411);
									} else {
										t406 = i54bcb1da4862f156(l, lid0, t405, x1, x4, x21, x63);
									}
									x64 = t406;
									let t414 = cne_r(x64, t1);
									let t415 = t405 & t414;
									if any(&t415) {
										let t416 = x64 + t9;
										let t417 = t52 * t416;
										let t418 = x4 + t417;
										let t419 = ix_on(t415, t418);
										x65 = ld_u32(x1 as *const u8, t419, 1);
										let t420: R<2>;
										let t421 = bits(&t415);
										if t421.count_ones() <= 2 {
											let t422 = words2(x65);
											let mut t423 = [0u32; 8];
											let mut t424 = t421;
											while t424 != 0 {
												let j = t424.trailing_zeros() as usize;
												t424 &= t424 - 1;
												let t425 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t422[j]);
												t423[j] = t425;
											}
											t420 = regs2(t423);
										} else {
											t420 = i08a8dcbf66ebc119(l, lid0, t415, x65);
										}
										let t426 = splat(6u32);
										let t427 = clt_r(t420, t426);
										let t428 = t415 & t427;
										let mut t429: R<2> = t427;
										if any(&t428) {
											let t430: R<2>;
											let t431 = bits(&t428);
											if t431.count_ones() <= 2 {
												let t432 = words2(x65);
												let mut t433 = [0u32; 8];
												let mut t434 = t431;
												while t434 != 0 {
													let j = t434.trailing_zeros() as usize;
													t434 &= t434 - 1;
													let t435 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t432[j]);
													t433[j] = t435;
												}
												t430 = regs2(t433);
											} else {
												t430 = i573ef13bf854d876(l, lid0, t428, x65);
											}
											let t436: R<2>;
											let t437 = bits(&t428);
											if t437.count_ones() <= 2 {
												let t438 = words2(x65);
												let mut t439 = [0u32; 8];
												let mut t440 = t437;
												while t440 != 0 {
													let j = t440.trailing_zeros() as usize;
													t440 &= t440 - 1;
													let t441 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t438[j]);
													t439[j] = t441;
												}
												t436 = regs2(t439);
											} else {
												t436 = i08a8dcbf66ebc119(l, lid0, t428, x65);
											}
											let t442: R<2>;
											let t443 = bits(&t428);
											if t443.count_ones() <= 2 {
												let t444 = words2(t436);
												let mut t445 = [0u32; 8];
												let mut t446 = t443;
												while t446 != 0 {
													let j = t446.trailing_zeros() as usize;
													t446 &= t446 - 1;
													let t447 = icf4397005e52595b(l, lid0, splat(u32::MAX), t444[j]);
													t445[j] = t447;
												}
												t442 = regs2(t445);
											} else {
												t442 = i85d1fdb37ae7eb81(l, lid0, t428, t436);
											}
											let t448 = ceq_r(t430, t442);
											t429 = bsl_r(t428, t448, t429);
										}
										let t449 = t415 & t429;
										{
											x61 = bsl_r(t449, x65, x61);
										}
									}
								}
							}
							let t450 = cne_r(x61, t1);
							let t451 = t386 & t450;
							{
								let t452: R<2>;
								let t453 = bits(&t451);
								if t453.count_ones() <= 2 {
									let t454 = words2(x61);
									let mut t455 = [0u32; 8];
									let mut t456 = t453;
									while t456 != 0 {
										let j = t456.trailing_zeros() as usize;
										t456 &= t456 - 1;
										let t457 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t454[j]);
										t455[j] = t457;
									}
									t452 = regs2(t455);
								} else {
									t452 = ia483ae27748a776f(l, lid0, t451, x61);
								}
								x59 = bsl_r(t451, t452, x59);
							}
							let t458 = t386 & !t450;
							{
								let t459 = splat(6u32);
								let t460 = ceq_r(x51, t459);
								let t461 = x8 & t460;
								let t462 = !t461;
								let t463 = t462 | x42;
								let t464 = t458 & t463;
								{
									x58 = bsl_r(t464, x22, x58);
									x59 = bsl_r(t464, x22, x59);
									let t465 = x22;
									x22 = x22 - t464;
								}
							}
						}
						let t466 = t52 * x21;
						let t467 = x4 + t466;
						let t468 = words2(t467);
						stj_u32(t382, x52, |j| (x1 as *mut u8).add(t468[j] as usize * 1));
						let t469: R<2> = lo(x40);
						let t470 = x21 + t9;
						let t471 = t52 * t470;
						let t472 = x4 + t471;
						let t473 = words2(t472);
						stj_u32(t382, t469, |j| (x1 as *mut u8).add(t473[j] as usize * 1));
						let t474 = x21 + t10;
						let t475 = t52 * t474;
						let t476 = x4 + t475;
						let t477 = words2(t476);
						stj_u32(t382, x41, |j| (x1 as *mut u8).add(t477[j] as usize * 1));
						let t478: R<2> = R(core::array::from_fn(|r| vshlq_u32(x44[r], vdupq_n_s32((8u32 & 31) as i32))));
						let t479 = x53 | t478;
						let t480: R<2> = R(core::array::from_fn(|r| vshlq_u32(x54[r], vdupq_n_s32((16u32 & 31) as i32))));
						let t481 = t479 | t480;
						let t482 = splat(3u32);
						let t483 = x21 + t482;
						let t484 = t52 * t483;
						let t485 = x4 + t484;
						let t486 = words2(t485);
						stj_u32(t382, t481, |j| (x1 as *mut u8).add(t486[j] as usize * 1));
						let t487: R<2> = lo(x37);
						let t488 = x21 + t52;
						let t489 = t52 * t488;
						let t490 = x4 + t489;
						let t491 = words2(t490);
						stj_u32(t382, t487, |j| (x1 as *mut u8).add(t491[j] as usize * 1));
						let t492: R<2> = lo(x38);
						let t493 = x21 + t231;
						let t494 = t52 * t493;
						let t495 = x4 + t494;
						let t496 = words2(t495);
						stj_u32(t382, t492, |j| (x1 as *mut u8).add(t496[j] as usize * 1));
						let t497 = splat(6u32);
						let t498 = x21 + t497;
						let t499 = t52 * t498;
						let t500 = x4 + t499;
						let t501 = words2(t500);
						stj_u32(t382, x58, |j| (x1 as *mut u8).add(t501[j] as usize * 1));
						x66 = t8;
						x67 = 0u32;
						let mut t502 = t382;
						loop {
							let t503 = splat(x67);
							let t504 = clt_r(t503, x41);
							t502 = t502 & t504;
							if !any(&t502) { break; }
							let t505 = splat(x67);
							x68 = idfe127d95db6ea67(l, lid0, t502, x0, x5, x6, x37, x38, t505);
							let t506 = cat_w(lo(x68), Z2);
							x70 = i88dac21a3a11488f(l, lid0, t502, x0, x5, t506, &mut x69);
							x71 = t8;
							let t507 = x21 + t56;
							let t508 = splat(4u32.wrapping_mul(x67));
							x72 = t507 + t508;
							let t509 = t52 * x72;
							let t510 = x4 + t509;
							let t511 = words2(t510);
							stj_u32(t502, t8, |j| (x1 as *mut u8).add(t511[j] as usize * 1));
							let t512 = ceq_r(x70, t9);
							let t513 = t502 & t512;
							if any(&t513) {
								let t514: R<2>;
								let t515 = bits(&t513);
								if t515.count_ones() <= 2 {
									let t516 = words2(x4);
									let t517 = words2(x72);
									let t518 = words4(x69);
									let mut t519 = [0u32; 8];
									let mut t520 = t515;
									while t520 != 0 {
										let j = t520.trailing_zeros() as usize;
										t520 &= t520 - 1;
										let t521 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t516[j], t517[j], ((t518[8 + j] as u64) << 32 | t518[j] as u64) as i64);
										t519[j] = t521;
									}
									t514 = regs2(t519);
								} else {
									t514 = i54bcb1da4862f156(l, lid0, t513, x1, x4, x72, x69);
								}
								x73 = t514;
								let t522 = cne_r(x73, t1);
								let t523 = cge_r(x73, x21);
								let t524 = t522 & t523;
								let t525 = t513 & t524;
								if any(&t525) {
									x70 = bsl_r(t525, t482, x70);
									let t526 = x73 + t9;
									let t527 = t52 * t526;
									let t528 = x4 + t527;
									let t529 = ix_on(t525, t528);
									let t530 = ld_u32(x1 as *const u8, t529, 1);
									x71 = bsl_r(t525, t530, x71);
								}
								let t531 = t513 & !t524;
								if any(&t531) {
									let t532 = cne_r(x73, t1);
									let t533 = t531 & t532;
									if any(&t533) {
										x70 = bsl_r(t533, t10, x70);
										let t534 = x73 + t9;
										let t535 = t52 * t534;
										let t536 = x4 + t535;
										let t537 = ix_on(t533, t536);
										let t538 = ld_u32(x1 as *const u8, t537, 1);
										x71 = bsl_r(t533, t538, x71);
									}
									let t539 = t531 & !t532;
									{
										let t540 = cne_r(x51, t1);
										let t541 = x8 & t540;
										let t542 = splat(if x67 == 0u32 { u32::MAX } else { 0 });
										let t543 = t541 & t542;
										let t544 = t539 & t543;
										{
											let t545: R<2>;
											let t546 = bits(&t544);
											if t546.count_ones() <= 2 {
												let mut t547 = [0u32; 8];
												let mut t548 = t546;
												while t548 != 0 {
													let j = t548.trailing_zeros() as usize;
													t548 &= t548 - 1;
													let t549 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t547[j] = t549;
												}
												t545 = regs2(t547);
											} else {
												let t550 = i1810c14a5cd977f1(l, lid0, t544, 255u32, 255u32, 0u32);
												t545 = splat(t550);
											}
											x71 = bsl_r(t544, t545, x71);
										}
										let t551 = t539 & !t543;
										{
											let t552 = ceq_r(x51, t1);
											let mut t553 = Z2;
											let t554 = t551 & t552;
											let t555 = t551 & !t552;
											{
												let t556 = splat(254u32);
												t553 = bsl_r(t554, t556, t553);
											}
											{
												t553 = bsl_r(t555, x51, t553);
											}
											let t557: R<2>;
											let t558 = bits(&t551);
											if t558.count_ones() <= 2 {
												let t559 = words2(x59);
												let t560 = words2(t553);
												let mut t561 = [0u32; 8];
												let mut t562 = t558;
												while t562 != 0 {
													let j = t562.trailing_zeros() as usize;
													t562 &= t562 - 1;
													let t563 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t559[j], t560[j], x67);
													t561[j] = t563;
												}
												t557 = regs2(t561);
											} else {
												t557 = ice59b9c68fba87dd(l, lid0, t551, x59, t553, x67);
											}
											x71 = bsl_r(t551, t557, x71);
										}
									}
								}
							}
							let t564 = ceq_r(x70, t10);
							let t565 = ceq_r(x70, t52);
							let t566 = t564 | t565;
							let t567 = ceq_r(x70, t231);
							let t568 = t566 | t567;
							let t569 = t502 & t568;
							{
								let t570 = splat(1u32.wrapping_shl(x67 as u32));
								let t571 = x66 | t570;
								x66 = bsl_r(t569, t571, x66);
							}
							let t572 = t52 * x72;
							let t573 = x4 + t572;
							let t574 = words2(t573);
							stj_u32(t502, x70, |j| (x1 as *mut u8).add(t574[j] as usize * 1));
							let t575 = x72 + t9;
							let t576 = t52 * t575;
							let t577 = x4 + t576;
							let t578 = words2(t577);
							stj_u32(t502, x71, |j| (x1 as *mut u8).add(t578[j] as usize * 1));
							let t579: R<2> = lo(x69);
							let t580 = x72 + t10;
							let t581 = t52 * t580;
							let t582 = x4 + t581;
							let t583 = words2(t582);
							stj_u32(t502, t579, |j| (x1 as *mut u8).add(t583[j] as usize * 1));
							let t584 = shr64(x69, 32u64 as u32);
							let t585: R<2> = lo(t584);
							let t586 = x72 + t482;
							let t587 = t52 * t586;
							let t588 = x4 + t587;
							let t589 = words2(t588);
							stj_u32(t502, t585, |j| (x1 as *mut u8).add(t589[j] as usize * 1));
							let t590 = t502 & live;
							let t591 = x67;
							x67 = x67.wrapping_add(1u32);
						}
						let t592 = splat(7u32);
						let t593 = x21 + t592;
						let t594 = t52 * t593;
						let t595 = x4 + t594;
						let t596 = words2(t595);
						stj_u32(t382, x66, |j| (x1 as *mut u8).add(t596[j] as usize * 1));
						let t597 = t52 * x41;
						let t598 = t56 + t597;
						let t599 = x21 + t598;
						x21 = bsl_r(t382, t599, x21);
						let t600 = ne64(x39, x9);
						let t601 = t382 & t600;
						{
							let t602 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x24 = bsl_r(t601, t602, x24);
						}
					}
				}
				let t603 = t213 & live;
				let t604 = x35;
				x35 = x35.wrapping_add(1u32);
				t213 = t213 & live;
			}
			if any(&live) {
				let t605 = live & x19;
				if any(&t605) {
					let t606 = t52 * x21;
					let t607 = x4 + t606;
					let t608 = words2(t607);
					stj_u32(t605, t56, |j| (x1 as *mut u8).add(t608[j] as usize * 1));
					let t609: R<2> = lo(x7);
					let t610 = x21 + t9;
					let t611 = t52 * t610;
					let t612 = x4 + t611;
					let t613 = words2(t612);
					stj_u32(t605, t609, |j| (x1 as *mut u8).add(t613[j] as usize * 1));
					let t614 = x21 + t10;
					let t615 = t52 * t614;
					let t616 = x4 + t615;
					let t617 = words2(t616);
					stj_u32(t605, t8, |j| (x1 as *mut u8).add(t617[j] as usize * 1));
					let t618 = splat(3u32);
					let t619 = x21 + t618;
					let t620 = t52 * t619;
					let t621 = x4 + t620;
					let t622 = splat(255u32);
					let t623 = words2(t621);
					stj_u32(t605, t622, |j| (x1 as *mut u8).add(t623[j] as usize * 1));
					let t624 = x21 + t52;
					let t625 = t52 * t624;
					let t626 = x4 + t625;
					let t627 = words2(t626);
					stj_u32(t605, t1, |j| (x1 as *mut u8).add(t627[j] as usize * 1));
					let t628 = splat(5u32);
					let t629 = x21 + t628;
					let t630 = t52 * t629;
					let t631 = x4 + t630;
					let t632 = words2(t631);
					stj_u32(t605, t1, |j| (x1 as *mut u8).add(t632[j] as usize * 1));
					let t633 = splat(6u32);
					let t634 = x21 + t633;
					let t635 = t52 * t634;
					let t636 = x4 + t635;
					let t637 = words2(t636);
					stj_u32(t605, t1, |j| (x1 as *mut u8).add(t637[j] as usize * 1));
					let t638 = splat(7u32);
					let t639 = x21 + t638;
					let t640 = t52 * t639;
					let t641 = x4 + t640;
					let t642 = words2(t641);
					stj_u32(t605, t8, |j| (x1 as *mut u8).add(t642[j] as usize * 1));
					let t643 = x4 + t82;
					let t644 = words2(t643);
					stj_u32(t605, x22, |j| (x1 as *mut u8).add(t644[j] as usize * 1));
					res = bsl_r(t605, t8, res);
					live = live & !t605;
				}
				if any(&live) {
					let t645 = t52 * x21;
					let t646 = x4 + t645;
					let t647 = splat(6u32);
					let t648 = words2(t646);
					stj_u32(live, t647, |j| (x1 as *mut u8).add(t648[j] as usize * 1));
					let t649: R<2> = lo(x7);
					let t650 = x21 + t9;
					let t651 = t52 * t650;
					let t652 = x4 + t651;
					let t653 = words2(t652);
					stj_u32(live, t649, |j| (x1 as *mut u8).add(t653[j] as usize * 1));
					let t654 = x21 + t10;
					let t655 = t52 * t654;
					let t656 = x4 + t655;
					let t657 = words2(t656);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t657[j] as usize * 1));
					let t658 = splat(3u32);
					let t659 = x21 + t658;
					let t660 = t52 * t659;
					let t661 = x4 + t660;
					let t662 = splat(255u32);
					let t663 = words2(t661);
					stj_u32(live, t662, |j| (x1 as *mut u8).add(t663[j] as usize * 1));
					let t664 = x21 + t52;
					let t665 = t52 * t664;
					let t666 = x4 + t665;
					let t667 = words2(t666);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t667[j] as usize * 1));
					let t668 = splat(5u32);
					let t669 = x21 + t668;
					let t670 = t52 * t669;
					let t671 = x4 + t670;
					let t672 = words2(t671);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t672[j] as usize * 1));
					let t673 = x21 + t647;
					let t674 = t52 * t673;
					let t675 = x4 + t674;
					let t676 = words2(t675);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t676[j] as usize * 1));
					x74 = t8;
					x75 = 0u32;
					let mut t677 = live;
					loop {
						let t678 = splat(x75);
						let t679 = clt_r(t678, x20);
						t677 = t677 & t679;
						if !any(&t677) { break; }
						let t680 = splat64(((-1i32) as i64) as u64);
						let t681 = splat64(((-1i32) as i64) as u64);
						let t682 = splat(x75);
						x76 = idfe127d95db6ea67(l, lid0, t677, x0, x5, x6, t680, t681, t682);
						let t683 = ceq_r(x76, t1);
						let t684 = t677 & t683;
						{
							res = bsl_r(t684, t56, res);
							live = live & !t684;
						}
						let t685 = t677 & live;
						if any(&t685) {
							let t686 = cat_w(lo(x76), Z2);
							x78 = i88dac21a3a11488f(l, lid0, t685, x0, x5, t686, &mut x77);
							x79 = t8;
							let t687 = x21 + t56;
							let t688 = splat(4u32.wrapping_mul(x75));
							x80 = t687 + t688;
							let t689 = ceq_r(x78, t9);
							let t690 = t685 & t689;
							if any(&t690) {
								let t691: R<2>;
								let t692 = bits(&t690);
								if t692.count_ones() <= 2 {
									let t693 = words2(x4);
									let t694 = words2(x21);
									let t695 = words4(x77);
									let mut t696 = [0u32; 8];
									let mut t697 = t692;
									while t697 != 0 {
										let j = t697.trailing_zeros() as usize;
										t697 &= t697 - 1;
										let t698 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t693[j], t694[j], ((t695[8 + j] as u64) << 32 | t695[j] as u64) as i64);
										t696[j] = t698;
									}
									t691 = regs2(t696);
								} else {
									t691 = i54bcb1da4862f156(l, lid0, t690, x1, x4, x21, x77);
								}
								x81 = t691;
								let t699 = ceq_r(x81, t1);
								let t700 = t690 & t699;
								{
									res = bsl_r(t700, t647, res);
									live = live & !t700;
								}
								let t701 = t690 & live;
								if any(&t701) {
									x78 = bsl_r(t701, t10, x78);
									let t702 = x81 + t9;
									let t703 = t52 * t702;
									let t704 = x4 + t703;
									let t705 = ix_on(t701, t704);
									let t706 = ld_u32(x1 as *const u8, t705, 1);
									x79 = bsl_r(t701, t706, x79);
								}
							}
							let t707 = t685 & !t689;
							if any(&t707) {
								let t708 = ceq_r(x78, t647);
								let t709 = t707 & t708;
								{
									res = bsl_r(t709, t647, res);
									live = live & !t709;
								}
								let t710 = t707 & !t708;
								if any(&t710) {
									let t711 = ceq_r(x78, t8);
									let t712 = t710 & t711;
									{
										res = bsl_r(t712, t56, res);
										live = live & !t712;
									}
								}
							}
							let t713 = t685 & live;
							if any(&t713) {
								let t714 = splat(1u32.wrapping_shl(x75 as u32));
								let t715 = x74 | t714;
								x74 = bsl_r(t713, t715, x74);
								let t716 = t52 * x80;
								let t717 = x4 + t716;
								let t718 = words2(t717);
								stj_u32(t713, x78, |j| (x1 as *mut u8).add(t718[j] as usize * 1));
								let t719 = x80 + t9;
								let t720 = t52 * t719;
								let t721 = x4 + t720;
								let t722 = words2(t721);
								stj_u32(t713, x79, |j| (x1 as *mut u8).add(t722[j] as usize * 1));
								let t723: R<2> = lo(x77);
								let t724 = x80 + t10;
								let t725 = t52 * t724;
								let t726 = x4 + t725;
								let t727 = words2(t726);
								stj_u32(t713, t723, |j| (x1 as *mut u8).add(t727[j] as usize * 1));
								let t728 = shr64(x77, 32u64 as u32);
								let t729: R<2> = lo(t728);
								let t730 = x80 + t658;
								let t731 = t52 * t730;
								let t732 = x4 + t731;
								let t733 = words2(t732);
								stj_u32(t713, t729, |j| (x1 as *mut u8).add(t733[j] as usize * 1));
							}
						}
						let t734 = t677 & live;
						let t735 = x75;
						x75 = x75.wrapping_add(1u32);
						t677 = t677 & live;
					}
					if any(&live) {
						let t736 = splat(7u32);
						let t737 = x21 + t736;
						let t738 = t52 * t737;
						let t739 = x4 + t738;
						let t740 = words2(t739);
						stj_u32(live, x74, |j| (x1 as *mut u8).add(t740[j] as usize * 1));
						let t741 = x4 + t82;
						let t742 = words2(t741);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t742[j] as usize * 1));
						res = bsl_r(live, t8, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `bloom_x`.
pub(super) unsafe fn i5845be1e213cca04(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(24u64);
		let t2 = lda_u32(t1, t0);
		let t3 = splat(x2);
		let t4 = clt_r(t3, t2);
		t0 = t0 & t4;
		if !any(&t0) { break; }
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ic8b6703c8ebe9a0a(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, x2);
				t8[j] = t10;
			}
			t5 = regs2(t8);
		} else {
			t5 = ie9863a6d6cb49d5e(l, lid0, t0, x0, x2);
		}
		let t11 = splat(16u32);
		let t12 = ceq_r(t5, t11);
		let t13 = t0 & t12;
		let mut t14: R<2> = t12;
		if any(&t13) {
			let t15 = x1;
			x1 = x1 + t13;
			let t16 = Z2;
			let t17 = ceq_r(t15, t16);
			t14 = bsl_r(t13, t17, t14);
		}
		let t18 = t0 & t14;
		{
			let t19 = splat(x2);
			res = bsl_r(t18, t19, res);
			live = live & !t18;
		}
		let t20 = t0 & live;
		let t21 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = bsl_r(live, t22, res);
		live = live & !live;
	}
	res
}

/// `state_has`.
#[inline]
pub(super) unsafe fn i5864d3629d816a0a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i6e92e031d6484096(l, lid0, live, arg0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = cne_r(t0, t1);
	return res;
}

/// `enc_rel`.
pub(super) unsafe fn i587980bc3bd3c47b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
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
					let t6 = words4(x0);
					let mut x0_j: *const u8 = ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8;
					let t7 = words2(x1);
					let mut x1_j: u32 = t7[j];
					let t8 = words2(x2);
					let mut x2_j: u32 = t8[j];
					let t9 = words2(x3);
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
					let mut t13 = words2(x3);
					t13[j] = if x3_j { u32::MAX } else { 0 };
					x3 = regs2(t13);
				}
				break;
			}
			let t14 = splat(8u32);
			let t15 = clt_r(x1, t14);
			let mut t16 = Z2;
			let t17 = t3 & t15;
			let t18 = t3 & !t15;
			{
				t16 = bsl_r(t17, x1, t16);
			}
			{
				t16 = bsl_r(t18, t14, t16);
			}
			let t19 = splat(x4);
			let t20 = clt_r(t19, t16);
			t3 = t3 & t20;
			if !any(&t3) { break; }
			let t21 = x0 + splat64(48u32.wrapping_add(x4) as u64);
			let t22 = lda_u8(t21, t3);
			let t23 = ceq_r(t22, x2);
			let t24 = x3 | t23;
			x3 = bsl_r(t3, t24, x3);
			let t25 = t3 & live;
			let t26 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t27 = !x3;
		let mut t28 = Z2;
		let t29 = live & t27;
		let t30 = live & !t27;
		{
			let t31 = splat(2u32);
			t28 = bsl_r(t29, t31, t28);
		}
		{
			let t32 = x0 + splat64(48u64);
			let t33 = lda_u8(t32, t30);
			let t34 = ceq_r(t33, t0);
			let mut t35 = Z2;
			let t36 = t30 & t34;
			let t37 = t30 & !t34;
			{
				let t38 = splat(1u32);
				t35 = bsl_r(t36, t38, t35);
			}
			{
				t35 = bsl_r(t37, t0, t35);
			}
			t28 = bsl_r(t30, t35, t28);
		}
		res = bsl_r(live, t28, res);
		live = live & !live;
	}
	res
}

/// `consolidate_xpasses_more`.
pub(super) unsafe fn i58b21333c2fb6254(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i967e50dd4d3dab34(l, lid0, splat(u32::MAX), arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i09079509f58307b1(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = i506ec0c0a150216d(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = i506ec0c0a150216d(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t7 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t2.as_ptr());
	let t8: u32 = (t5.as_ptr() as *const u32).read_unaligned().wrapping_add((t6.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t7);
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t8);
	let mut t9: bool = x9;
	if !t9 {
		t9 = x10;
	}
	res = t9;
	return res;
}

/// `runs_row_digest`.
pub(super) unsafe fn i58ce394256808edd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = i61236e0dd72aa90f(l, lid0, live, x0);
	loop {
		let t0 = splat(x3);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = splat(x3);
		let t4 = i1c5ec8f209decd30(l, lid0, live, x0, x1, t3);
		let t5 = splat64(0u64);
		x2 = icc0936314fd6ce59(l, lid0, live, t5, 0u32, x2, t4);
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t7 = splat64(0u64);
	let t8 = splat64(24301u64);
	res = icc0936314fd6ce59(l, lid0, live, t7, 0u32, x2, t8);
	return res;
}

/// `member_kills`.
pub(super) unsafe fn i5908cac83b4beef2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if a0 {
		let t1 = iff4ebd37a1d09a7a(l, lid0, live, x0, x1b, x1i, x3);
		let t2 = splat(0i32 as u32);
		let t3: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t1[r]), vreinterpretq_s32_u32(t2[r]))));
		t0 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	} else {
		let t4 = ie6024811b42918d3(l, lid0, live, x0, x2, x3);
		t0 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t4[r])));
	}
	res = tst_r(t0, t0);
	return res;
}

/// `phase_sketch`.
pub(super) unsafe fn i5909a50d45ef9644(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
    let a0: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x17 = Z2;
	let mut live = splat(u32::MAX);
	x9 = x2.wrapping_add(((383u32 & (!63u32)) as u64) as usize).wrapping_add((x3.wrapping_mul(84352u32) as u64) as usize);
	x10 = 0u64 as u64 as usize as *const u8;
	x11 = 4294967295u32;
	x12 = 0u32;
	if ((a0) != (4294967295u32)) {
		x10 = if760e5411abc21d8(l, lid0, splat(u32::MAX), a1, a0);
		x13 = (x10.wrapping_add(336usize) as *const u64).read_unaligned() as u32;
		x14 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32), 1u32);
		let t0 = i73dce52077d13813(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32));
		let mut t1: bool = t0 > 8u32.wrapping_mul(x3);
		if t1 {
			let t2 = i73dce52077d13813(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			t1 = t2 > 0u32;
		}
		if t1 {
			x11 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)), 1u32);
			let t3 = i73dce52077d13813(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			x12 = x11.wrapping_add(t3);
		}
	}
	if ((x11) != (4294967295u32)) {
		i8658ba6f8ff7fb00(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x15 = ib9507f17ac7b4be4(l, lid0, splat(u32::MAX), x1);
	x16 = ieae8c45a690e4b58(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t4 = iota(x4);
		let t5 = Z2;
		let t6 = ceq_r(t4, t5);
		let t7 = live & t6;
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
				let t11: R<2>;
				let t12 = bits(&t7);
				let mut t13 = [0u32; 8];
				let mut t14 = t12;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = ie2e650408f56415c(l, lid0, x9, x10, x11, x12);
					t13[j] = if t15 { u32::MAX } else { 0 };
				}
				t11 = regs2(t13);
				t10 = !t11;
			}
			let t16 = t10 & t7;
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
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	let t19 = i84a6dbccb467aa3f(l, lid0, splat(u32::MAX), x0, x1);
	i0491c924fc509f51(l, lid0, x9, t19.as_ptr(), x3, x4, x5, arg8);
	ic2ec4ce368bb2599(l, lid0, x9, a1, a0, x1, x16, x3, x4, x5, arg8);
	x17 = iee8fcca0b7354292(l, lid0, x9, 0u64 as u64 as usize as *const u8, 0u32, x4, x5, arg8);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t20 = iota(x4);
		let t21 = Z2;
		let t22 = ceq_r(t20, t21);
		let t23 = live & t22;
		{
			let t24 = splat(8u32);
			let t25 = i9768c76b245be2e4(l, lid0, t23, arg5, 1u32, x17, t24);
			let t26 = bits(&t23);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t25)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x18 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x18) == (4294967295u32)) {
		return;
	}
	let t27 = iee8fcca0b7354292(l, lid0, x9, x1, x18, x4, x5, arg8);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t28 = iota(x4);
		let t29 = Z2;
		let t30 = ceq_r(t28, t29);
		let t31 = live & t30;
		{
			let t32: R<2>;
			let t33 = bits(&t31);
			let mut t34 = [0u32; 8];
			let mut t35 = t33;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x1, x15.wrapping_add(216u32), 1u32);
				t34[j] = t36;
			}
			t32 = regs2(t34);
			let t37 = splat(8u32.wrapping_mul(x3));
			let t38 = t32 + t37;
			let t39 = bits(&t31);
			let t40 = words2(t38);
			let t41 = words2(x17);
			let mut t42 = t39;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t40[j], x18, t41[j], 1u32);
			}
		}
	}
}

/// `sk_atomic_add`.
#[inline]
pub(super) unsafe fn i5913919535e29cd7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>, x1: R<2>) {
	let mut live = k;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x0i[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x0i[r])));
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = i53c6808f93654530(l, lid0, live, t4, x1);
}

/// `sha_block`.
pub(super) unsafe fn i5933b9d96239eb6e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: u32) {
	let mut x5 = [0u8; 256];
	let mut x6: [R<2>; 64] = [Z2; 64];
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x24: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z2; 18];
	let mut live = k;
	if !any(&live) { return; }
	if any(&live) { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 256); }
	((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(1116352408u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(1899447441u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(3049323471u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3921009573u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(961987163u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(1508970993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2453635748u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2870763221u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u32).write_unaligned(3624381080u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u32).write_unaligned(310598401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u32).write_unaligned(607225278u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(44) as *mut u32).write_unaligned(1426881987u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u32).write_unaligned(1925078388u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(52) as *mut u32).write_unaligned(2162078206u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u32).write_unaligned(2614888103u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(60) as *mut u32).write_unaligned(3248222580u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u32).write_unaligned(3835390401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(68) as *mut u32).write_unaligned(4022224774u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u32).write_unaligned(264347078u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(76) as *mut u32).write_unaligned(604807628u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(80) as *mut u32).write_unaligned(770255983u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(84) as *mut u32).write_unaligned(1249150122u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(88) as *mut u32).write_unaligned(1555081692u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(92) as *mut u32).write_unaligned(1996064986u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(96) as *mut u32).write_unaligned(2554220882u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(100) as *mut u32).write_unaligned(2821834349u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(104) as *mut u32).write_unaligned(2952996808u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(108) as *mut u32).write_unaligned(3210313671u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(112) as *mut u32).write_unaligned(3336571891u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(116) as *mut u32).write_unaligned(3584528711u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(120) as *mut u32).write_unaligned(113926993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(124) as *mut u32).write_unaligned(338241895u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u32).write_unaligned(666307205u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u32).write_unaligned(773529912u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(136) as *mut u32).write_unaligned(1294757372u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(140) as *mut u32).write_unaligned(1396182291u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u32).write_unaligned(1695183700u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u32).write_unaligned(1986661051u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(152) as *mut u32).write_unaligned(2177026350u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(156) as *mut u32).write_unaligned(2456956037u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(160) as *mut u32).write_unaligned(2730485921u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(164) as *mut u32).write_unaligned(2820302411u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(168) as *mut u32).write_unaligned(3259730800u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(172) as *mut u32).write_unaligned(3345764771u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(176) as *mut u32).write_unaligned(3516065817u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(180) as *mut u32).write_unaligned(3600352804u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(184) as *mut u32).write_unaligned(4094571909u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(188) as *mut u32).write_unaligned(275423344u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(192) as *mut u32).write_unaligned(430227734u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(196) as *mut u32).write_unaligned(506948616u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(200) as *mut u32).write_unaligned(659060556u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(204) as *mut u32).write_unaligned(883997877u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(208) as *mut u32).write_unaligned(958139571u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(212) as *mut u32).write_unaligned(1322822218u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(216) as *mut u32).write_unaligned(1537002063u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(220) as *mut u32).write_unaligned(1747873779u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(224) as *mut u32).write_unaligned(1955562222u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(228) as *mut u32).write_unaligned(2024104815u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(232) as *mut u32).write_unaligned(2227730452u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(236) as *mut u32).write_unaligned(2361852424u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(240) as *mut u32).write_unaligned(2428436474u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(244) as *mut u32).write_unaligned(2756734187u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(248) as *mut u32).write_unaligned(3204031479u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(252) as *mut u32).write_unaligned(3329325298u32);
	x7 = 0u32;
	loop {
		if !(x7 < 16u32) { break; }
		let t0 = Z2;
		x8 = t0;
		x9 = 0u32;
		loop {
			if !(x9 < 4u32) { break; }
			x10 = 64u32.wrapping_mul(x4).wrapping_add(4u32.wrapping_mul(x7)).wrapping_add(x9);
			let t1 = splat(x10);
			let t2 = clt_r(t1, x3);
			let t3 = live & t2;
			{
				let t4 = splat(x10);
				let t5 = x2 + t4;
				let t6: R<2> = lo(t5);
				let t7 = x1 + cat_w(t6, Z2);
				let t8 = lda_u8(t7, t3);
				x11 = bsl_r(t3, t8, x11);
			}
			let t9 = live & !t2;
			{
				let t10 = splat(x10);
				let t11 = ceq_r(t10, x3);
				let t12 = t9 & t11;
				{
					let t13 = splat(128u32);
					x11 = bsl_r(t12, t13, x11);
				}
				let t14 = t9 & !t11;
				{
					x11 = bsl_r(t14, t0, x11);
				}
			}
			let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x8[r], vdupq_n_s32((8u32 & 31) as i32))));
			x8 = t15 | x11;
			let t16 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t17 = (x7 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t17] = bsl_r(live, x8, x6[t17]);
		let t18 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t19 = splat(9u32);
	let t20 = x3 + t19;
	let t21 = splat(63u32);
	let t22 = t20 + t21;
	x12 = R(core::array::from_fn(|r| vshlq_u32(t22[r], vdupq_n_s32(-6))));
	let t23 = splat(x4.wrapping_add(1u32));
	let t24 = ceq_r(t23, x12);
	let t25 = live & t24;
	{
		let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((29u32 & 31) as i32)))));
		let t27 = 14u64.wrapping_mul(4u64) as usize / 4;
		x6[t27] = bsl_r(t25, t26, x6[t27]);
		let t28: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((3u32 & 31) as i32))));
		let t29 = 15u64.wrapping_mul(4u64) as usize / 4;
		x6[t29] = bsl_r(t25, t28, x6[t29]);
	}
	x13 = 16u32;
	loop {
		if !(x13 < 64u32) { break; }
		let t30 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t31 = ib41799186c05285a(l, lid0, live, x6[t30], 7u32);
		let t32 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t33 = ib41799186c05285a(l, lid0, live, x6[t32], 18u32);
		let t34 = t31 ^ t33;
		let t35 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t36: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[t35][r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
		x14 = t34 ^ t36;
		let t37 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t38 = ib41799186c05285a(l, lid0, live, x6[t37], 17u32);
		let t39 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t40 = ib41799186c05285a(l, lid0, live, x6[t39], 19u32);
		let t41 = t38 ^ t40;
		let t42 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t43: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[t42][r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
		x15 = t41 ^ t43;
		let t44 = (x13.wrapping_sub(16u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t45 = x6[t44] + x14;
		let t46 = (x13.wrapping_sub(7u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t47 = t45 + x6[t46];
		let t48 = t47 + x15;
		let t49 = (x13 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t49] = bsl_r(live, t48, x6[t49]);
		let t50 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	let t51 = iota(x0i);
	let t52 = ix_on(live, t51);
	x16 = ld_u32(x0b.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t52, 32);
	let t53 = ix_on(live, t51);
	x17 = ld_u32(x0b.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t53, 32);
	let t54 = ix_on(live, t51);
	x18 = ld_u32(x0b.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t54, 32);
	let t55 = ix_on(live, t51);
	x19 = ld_u32(x0b.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u8, t55, 32);
	let t56 = ix_on(live, t51);
	x20 = ld_u32(x0b.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u8, t56, 32);
	let t57 = ix_on(live, t51);
	x21 = ld_u32(x0b.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u8, t57, 32);
	let t58 = ix_on(live, t51);
	x22 = ld_u32(x0b.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u8, t58, 32);
	let t59 = ix_on(live, t51);
	x23 = ld_u32(x0b.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u8, t59, 32);
	x24 = 0u32;
	loop {
		if !(x24 < 64u32) { break; }
		let t60 = ib41799186c05285a(l, lid0, live, x20, 6u32);
		let t61 = ib41799186c05285a(l, lid0, live, x20, 11u32);
		let t62 = t60 ^ t61;
		let t63 = ib41799186c05285a(l, lid0, live, x20, 25u32);
		x25 = t62 ^ t63;
		let t64 = x20 & x21;
		let t65 = !x20;
		let t66 = t65 & x22;
		x26 = t64 ^ t66;
		let t67 = x23 + x25;
		let t68 = t67 + x26;
		let t69 = splat(((x5.as_mut_ptr() as *const u8).wrapping_add((x24 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t70 = t68 + t69;
		let t71 = (x24 as u64).wrapping_mul(4u64) as usize / 4;
		x27 = t70 + x6[t71];
		let t72 = ib41799186c05285a(l, lid0, live, x16, 2u32);
		let t73 = ib41799186c05285a(l, lid0, live, x16, 13u32);
		let t74 = t72 ^ t73;
		let t75 = ib41799186c05285a(l, lid0, live, x16, 22u32);
		x28 = t74 ^ t75;
		let t76 = x16 & x17;
		let t77 = x16 & x18;
		let t78 = t76 ^ t77;
		let t79 = x17 & x18;
		x29 = t78 ^ t79;
		x23 = x22;
		x22 = x21;
		x21 = x20;
		x20 = x19 + x27;
		x19 = x18;
		x18 = x17;
		x17 = x16;
		let t80 = x27 + x28;
		x16 = t80 + x29;
		let t81 = x24;
		x24 = x24.wrapping_add(1u32);
	}
	let t82 = ix_on(live, t51);
	let t83 = ld_u32(x0b.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t82, 32);
	let t84 = t83 + x16;
	let t85 = words2(t51);
	stj_u32(live, t84, |j| (x0b.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t85[j] as usize * 32));
	let t86 = ix_on(live, t51);
	let t87 = ld_u32(x0b.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t86, 32);
	let t88 = t87 + x17;
	let t89 = words2(t51);
	stj_u32(live, t88, |j| (x0b.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t89[j] as usize * 32));
	let t90 = ix_on(live, t51);
	let t91 = ld_u32(x0b.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t90, 32);
	let t92 = t91 + x18;
	let t93 = words2(t51);
	stj_u32(live, t92, |j| (x0b.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t93[j] as usize * 32));
	let t94 = ix_on(live, t51);
	let t95 = ld_u32(x0b.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u8, t94, 32);
	let t96 = t95 + x19;
	let t97 = words2(t51);
	stj_u32(live, t96, |j| (x0b.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u8).add(t97[j] as usize * 32));
	let t98 = ix_on(live, t51);
	let t99 = ld_u32(x0b.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u8, t98, 32);
	let t100 = t99 + x20;
	let t101 = words2(t51);
	stj_u32(live, t100, |j| (x0b.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u8).add(t101[j] as usize * 32));
	let t102 = ix_on(live, t51);
	let t103 = ld_u32(x0b.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u8, t102, 32);
	let t104 = t103 + x21;
	let t105 = words2(t51);
	stj_u32(live, t104, |j| (x0b.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u8).add(t105[j] as usize * 32));
	let t106 = ix_on(live, t51);
	let t107 = ld_u32(x0b.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u8, t106, 32);
	let t108 = t107 + x22;
	let t109 = words2(t51);
	stj_u32(live, t108, |j| (x0b.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u8).add(t109[j] as usize * 32));
	let t110 = ix_on(live, t51);
	let t111 = ld_u32(x0b.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u8, t110, 32);
	let t112 = t111 + x23;
	let t113 = words2(t51);
	stj_u32(live, t112, |j| (x0b.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u8).add(t113[j] as usize * 32));
}

/// `layer_get`.
pub(super) unsafe fn i594446d77c34e6b4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	i2dbb1acd05ccc691(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1 = x1 - t0;
		let t2 = splat64(a2 as usize as u64);
		res = i1c5ec8f209decd30(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = i67a59793b4c671ae(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<4>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6 = x1 - t5;
		let t7 = splat64(a4 as usize as u64);
		t4 = i80d994ca27dbd6c7(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9 = x1 - t8;
		let t10 = splat64(a4 as usize as u64);
		t4 = i65892bd76409583f(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `same_cols`.
pub(super) unsafe fn i595b1e5e251a40d0(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: R<2>, x3: *const u8, x4: R<2>, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 < x5 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat64(arg0 as usize as u64);
		let t3 = splat(x1);
		let t4 = splat(x6);
		let t5 = ia4c7ba2e38eb0621(l, lid0, t0, t2, t3, x2, t4);
		let t6: R<4>;
		let t7 = bits(&t0);
		if t7.count_ones() <= 2 {
			let t8 = words2(x4);
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x3, t8[j], x6);
				let t12: u64 = t11 as u64;
				t9[j] = t12 as u32;
				t9[8 + j] = (t12 >> 32) as u32;
			}
			t6 = regs4(t9);
		} else {
			let t13 = splat64(x3 as usize as u64);
			let t14 = splat(x6);
			t6 = i1c5ec8f209decd30(l, lid0, t0, t13, x4, t14);
		}
		let t15 = ne64(t5, t6);
		let t16 = t0 & t15;
		{
			let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t17, res);
			live = live & !t16;
		}
		let t18 = t0 & live;
		let t19 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t20 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t20, res);
		live = live & !live;
	}
	res
}

/// `rl_n`.
#[inline]
pub(super) unsafe fn i5970ec8cf571d498(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

