//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `kill_rank`.
pub(super) unsafe fn i8e4fe1c72b7f27c6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = t0 & t1;
	let t2 = splat(64u32);
	let t3 = x3 + t2;
	let t4 = clt_r(t3, x1);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = x3 + t2;
		t5 = bsl_r(t6, t8, t5);
	}
	{
		t5 = bsl_r(t7, x1, t5);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10 = clt_r(x6, x4);
		t9 = t9 & t10;
		if !any(&t9) { break; }
		let t11 = cne_r(x6, t0);
		let t12 = t9 & t11;
		let mut t13: R<2> = t11;
		if any(&t12) {
			let t14: R<2>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = words2(x6);
				let mut t17 = [0u32; 8];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t16[j], x2.wrapping_add(j as u32));
					t17[j] = if t19 { u32::MAX } else { 0 };
				}
				t14 = regs2(t17);
			} else {
				t14 = i242d02716d9b09dc(l, lid0, t12, x0b, x0i, x6, t0);
			}
			t13 = bsl_r(t12, t14, t13);
		}
		let mut t20 = Z2;
		let t21 = t9 & t13;
		let t22 = t9 & !t13;
		{
			let t23 = splat(1u32);
			t20 = bsl_r(t21, t23, t20);
		}
		{
			let t24 = Z2;
			t20 = bsl_r(t22, t24, t20);
		}
		let t25 = x5 + t20;
		x5 = bsl_r(t9, t25, x5);
		let t26 = t9 & live;
		let t27 = splat(1u32);
		let t28 = x6 + t27;
		let t29 = x6;
		x6 = t28;
	}
	res = x5;
	return res;
}

/// `drop_parts_header_items_n`.
#[inline]
pub(super) unsafe fn i8e80a719c2a1b05b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `delta_unfold`.
#[inline]
pub(super) unsafe fn i8e87dac208265c16(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = x0 + splat64(2u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i1e5b5188ef48fa5e(l, lid0, t1, t2, t3);
	}
}

/// `enc_put`.
pub(super) unsafe fn i8ea6fdb270f5556f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32, arg5: *const u8) -> R<2> {
    let a0: u32 = (x3 as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a3: u32 = (x3.wrapping_add(8usize) as *const u32).read_unaligned();
    let a4: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a5: i64 = (x3.wrapping_add(24usize) as *const i64).read_unaligned();
    let a6: i64 = (x3.wrapping_add(32usize) as *const i64).read_unaligned();
    let a7: i64 = (x3.wrapping_add(40usize) as *const i64).read_unaligned();
    let a8: u64 = (x3.wrapping_add(48usize) as *const u64).read_unaligned();
    let a9: u64 = (x3.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	(x0.wrapping_add((x2.wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned(a0);
	(x0.wrapping_add((x2.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(a1);
	(x0.wrapping_add((x2.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(a2);
	(x0.wrapping_add((x2.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(a3);
	(x0.wrapping_add((x2.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(a4);
	(x0.wrapping_add((x2.wrapping_add(16u32).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut i64).write_unaligned(a5);
	(x0.wrapping_add((x2.wrapping_add(32u32) as u64) as usize) as *mut i64).write_unaligned(a6);
	(x0.wrapping_add((x2.wrapping_add(40u32) as u64) as usize) as *mut i64).write_unaligned(a7);
	i44cba45c1a449cc7(l, lid0, live, x0, x2.wrapping_add(48u32), 0u32, 0u32, 8u32);
	i44cba45c1a449cc7(l, lid0, live, x0, x2.wrapping_add(56u32), 0u32, 0u32, 8u32);
	if ((a0) == (0u32)) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x9 = a8 as u32;
	x10 = a9 as u32;
	x11 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 8u32.wrapping_mul(x9.wrapping_add(x10)), 8u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x11, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = bits(&live);
		if t4.count_ones() <= 2 {
			let t5 = words2(x11);
			let mut t6 = t4;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, x2.wrapping_add(48u32), t5[j], x9, 8u32);
			}
		} else {
			let t7 = splat(x2.wrapping_add(48u32));
			let t8 = splat(x9);
			i56bee6919b727b41(l, lid0, live, x0, t7, x11, t8, 8u32);
		}
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let mut t10 = t9;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, x2, x9, 0u32, x4, x5, x6, x7);
			}
		} else {
			i4e0b5e16c8068612(l, lid0, live, x1, x2, x9, 0u32, x4, x5, x6, x7);
		}
		if ((x10) == (0u32)) {
			let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t11, res);
			live = live & !live;
		}
		if any(&live) {
			let t12 = splat(8u32.wrapping_mul(x9));
			let t13 = x11 + t12;
			let t14 = bits(&live);
			if t14.count_ones() <= 2 {
				let t15 = words2(t13);
				let mut t16 = t14;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, x2.wrapping_add(56u32), t15[j], x10, 8u32);
				}
			} else {
				let t17 = splat(x2.wrapping_add(56u32));
				let t18 = splat(x10);
				i56bee6919b727b41(l, lid0, live, x0, t17, t13, t18, 8u32);
			}
			let t19 = bits(&live);
			if t19.count_ones() <= 2 {
				let mut t20 = t19;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, x2, x10, 1u32, x4, x5, x6, x7);
				}
			} else {
				i4e0b5e16c8068612(l, lid0, live, x1, x2, x10, 1u32, x4, x5, x6, x7);
			}
			let t21 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t21, res);
			live = live & !live;
		}
	}
	res
}

/// `claim`.
pub(super) unsafe fn i8eac44cf4742a1ab(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(x3);
		let t3 = x5 + t2;
		let t4 = splat(1u32);
		let t5 = t3 - t4;
		let t6 = splat(!x3.wrapping_sub(1u32));
		x6 = t5 & t6;
		let t7: R<2> = lo(x6);
		let t8 = splat64(((x2 as u64) as usize as *const u8) as usize as u64) + cat_w(t7, Z2);
		let t9 = cat_w(lo(t8), hi(t8));
		let t10 = i232d6db3e563b71e(l, lid0, t0, arg5, x1, t9);
		let t11 = !t10;
		let t12 = t0 & t11;
		{
			let t13 = splat(4294967295u32);
			res = bsl_r(t12, t13, res);
			live = live & !t12;
		}
		let t14 = t0 & live;
		if any(&t14) {
			let t15 = splat(x2);
			let t16 = x6 + t15;
			let t17 = splat64(x4 as usize as u64);
			x7 = ife9d57c6dc79fc4e(l, lid0, t14, t17, x5, t16);
			let t18 = ceq_r(x7, x5);
			let t19 = t14 & t18;
			{
				res = bsl_r(t19, x6, res);
				live = live & !t19;
			}
			let t20 = t14 & live;
			if any(&t20) {
				x5 = x7;
			}
		}
		let t21 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `layer_entries`.
pub(super) unsafe fn i8eb4362199b4fe16(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = 0u32;
	} else {
		t0 = (a1.wrapping_add(36usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `change_rows_change_items_inner`.
pub(super) unsafe fn i8ec929c5516278a0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ie526d3dee86cc62b(l, lid0, arg0);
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
							let t24 = i3beb80533c0f0d14(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3beb80533c0f0d14(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_choice`.
#[inline]
pub(super) unsafe fn i8ed4cd35410265be(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	let t0 = i5818e9d9f297462b(l, lid0, live, x0, x1);
	let t1 = ib4940f469f105292(l, lid0, live, t0.as_ptr(), 4294967295u32);
	let t2 = i3e465b6921b1ab87(l, lid0, live, t1.as_ptr());
	res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `phase_ixoffs`.
pub(super) unsafe fn i8ed4fdab4c5b9d61(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(228usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(220usize) as *const u32).read_unaligned();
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
	x7 = i7742afe5b101574c(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = i484e05a42db164fa(l, lid0, splat(u32::MAX), x0, x2, x5);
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
	let t1 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(32u32), 4u32);
	(x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *mut u32).write_unaligned(x8);
}

/// `wv_next`.
pub(super) unsafe fn i8ed70644e567f219(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2u32);
	let t1 = ceq_r(x1, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3: R<2>;
		let t4 = bits(&t2);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x2);
			let t7 = words2(x3);
			let mut t8 = [0u32; 8];
			let mut t9 = t4;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j], t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t3 = regs2(t8);
		} else {
			t3 = ib76dbaa90689c1a3(l, lid0, t2, x0, x2, x3);
		}
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t11 = splat(3u32);
		let t12 = ceq_r(x1, t11);
		let t13 = live & t12;
		if any(&t13) {
			let t14 = splat(1u32);
			let t15 = x3 + t14;
			let t16: R<2>;
			let t17 = bits(&t13);
			if t17.count_ones() <= 2 {
				let t18 = words4(x0);
				let mut t19 = [0u32; 8];
				let mut t20 = t17;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i920e942b95977ca7(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8);
					t19[j] = t21;
				}
				t16 = regs2(t19);
			} else {
				t16 = i8f20f1e01d651a90(l, lid0, t13, x0);
			}
			let t22 = clt_r(t15, t16);
			let mut t23 = Z2;
			let t24 = t13 & t22;
			let t25 = t13 & !t22;
			{
				let t26 = x3 + t14;
				t23 = bsl_r(t24, t26, t23);
			}
			{
				let t27 = splat(4294967295u32);
				t23 = bsl_r(t25, t27, t23);
			}
			res = bsl_r(t13, t23, res);
			live = live & !t13;
		}
		if any(&live) {
			let t28 = splat(4294967295u32);
			res = bsl_r(live, t28, res);
			live = live & !live;
		}
	}
	res
}

/// `rr_nodes`.
#[inline]
pub(super) unsafe fn i8f20f1e01d651a90(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(32u64);
	let t1 = t0 + splat64(1u64.wrapping_mul(4u64));
	res = lda_u32(t1, live);
	return res;
}

/// `own_live`.
pub(super) unsafe fn i8f21f7a4087aa8cf(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i97aba4e36655b56f(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = ib1e2701c2bff8491(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ief9a5e5d927dcf60(l, lid0, t4, x0, x6);
			let t7 = i33345a86d4d350b1(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t14, res);
			live = live & !live;
		}
	}
	res
}

/// `ic_mask`.
pub(super) unsafe fn i8f3062660cf2841b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = Z2;
	let t1 = ceq_r(x0, t0);
	let mut t2 = Z4;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat64(0u64);
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = splat(64u32);
		let t7 = cge_r(x0, t6);
		let mut t8 = Z4;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			let t11 = splat64(!0u64);
			t8 = bsl_w(t9, t11, t8);
		}
		{
			let t12: R<2> = lo(x0);
			let t13 = shlv64(splat64(1u64), t12);
			let t14 = t13 - splat64(1u64);
			t8 = bsl_w(t10, t14, t8);
		}
		t2 = bsl_w(t4, t8, t2);
	}
	res = t2;
	return res;
}

/// `rr_text`.
pub(super) unsafe fn i8f41fb9dc06e62e3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z2;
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
	let t7 = x0 + splat64(32u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_8 = i83c91bf0d058a1d6(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(32u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = i7f37d605964808df(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = words4(x2_0);
	let t16 = words2(x2_8);
	let t17 = words2(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `house_header_items_n`.
#[inline]
pub(super) unsafe fn i8fbfa98e84f40bab(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `bloom_word_at`.
pub(super) unsafe fn i90030c83b6b4079c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0x = [0u32; 8];
	let mut t0y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t0x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t0y.as_mut_ptr().add(4 * r), x2[r]); }
	for j in 0..8 { t0x[j] = (t0x[j] as u32).checked_div(t0y[j] as u32).unwrap_or(0) as u32; }
	let t1: R<2> = R([vld1q_u32(t0x.as_ptr().add(0)), vld1q_u32(t0x.as_ptr().add(4))]);
	let t2 = i5845be1e213cca04(l, lid0, live, x1, t1);
	let t3 = splat(8u32);
	let t4 = t3 * t2;
	let t5 = splat(400u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0 as *const u8, t7, 1);
	x4 = lo(t8);
	let t9 = splat64(x0 as usize as u64);
	let t10 = i1c43e472eaa43ec5(l, lid0, live, t9, x4, 8u32);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), x2[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_rem(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<2> = R([vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4))]);
	let t13 = t3 * t12;
	res = t10 + t13;
	return res;
}

/// `order_passes_again_inner`.
pub(super) unsafe fn i90568f5ea64dd352(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t23 = i4756511ec015e010(l, lid0, arg0, t19, t20, x3, t21, t22);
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
								let t41 = ie3a42947ca1a5272(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ie3a42947ca1a5272(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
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

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i906d9f21d758e53b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 29], x2: u32, x3: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = i65c908e235b0a876(l, lid0, live, x0, &mut (*x1), x2);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = 1u32.wrapping_add(x2);
	x5 = i6ca8f52b0f39e9cf(l, lid0, live, x0, &mut (*x1), t1, t0);
	x6 = icaf6156530ff21ea(l, lid0, live, x4);
	let t2 = splat(1023u32);
	let t3 = x3 & t2;
	let t4 = t3 * x4;
	let t5 = i035c2bb6027f1192(l, lid0, live, x0, &mut (*x1), x5, t4, 8u32);
	x7 = t5 & x6;
	let t6 = eq64(x7, x6);
	let mut t7 = Z4;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10 = x2.wrapping_add(1u32);
		let t11 = i1b3cff516b59fb39(l, lid0, t8, x0, &mut (*x1), t10, x3);
		t7 = bsl_w(t8, t11, t7);
	}
	{
		t7 = bsl_w(t9, x7, t7);
	}
	res = t7;
	return res;
}

/// `merge_open_items_inner`.
pub(super) unsafe fn i906e547c494d9d9a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ie526d3dee86cc62b(l, lid0, arg0);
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
							let t24 = i4c4ae921d2e5a9dc(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4c4ae921d2e5a9dc(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `parts_seal`.
pub(super) unsafe fn i907c2facb54ef97c(l: &Launch, lid0: u32, x0: *const u8, mut x1: R<2>, x2: u32, x3: u32, arg8: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x19, mut x20_0, mut x20_4] = [Z2; 10];
	let [mut x13, mut x14, mut x18] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = ie582e0d07ffefe09(l, lid0, splat(u32::MAX), x1, x2, arg8);
	x1 = splat(t0);
	let t1 = splat(1u32);
	x5 = t1;
	let mut t2 = live;
	loop {
		let t3 = bits(&t2);
		if t3.count_ones() <= 2 {
			let mut t4 = t3;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = words2(x1);
				let mut x1_j: u32 = t5[j];
				let t6 = words2(x5);
				let mut x5_j: u32 = t6[j];
				loop {
					if !(x5_j < x1_j) { break; }
					x5_j = x5_j.wrapping_shl(1u32 as u32);
				}
				let mut t7 = words2(x5);
				t7[j] = x5_j as u32;
				x5 = regs2(t7);
			}
			break;
		}
		let t8 = clt_r(x5, x1);
		t2 = t2 & t8;
		if !any(&t2) { break; }
		let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32((1u32 & 31) as i32))));
		x5 = bsl_r(t2, t9, x5);
	}
	x6 = 2u32;
	let mut t10 = live;
	loop {
		let t11 = splat(x6);
		let t12 = cle_r(t11, x5);
		t10 = t10 & t12;
		if !any(&t10) { break; }
		let mut t13 = Z2;
		x7 = x6.wrapping_shr(1u32 as u32);
		't14: loop {
			if !(x7 > 0u32) { break; }
			let t15 = iota(x2);
			x8 = bsl_r(t10, t15, x8);
			let mut t16 = t10;
			loop {
				let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32(-1))));
				let t18 = clt_r(x8, t17);
				t16 = t16 & t18;
				if !any(&t16) { break; }
				let mut t19 = Z2;
				let t20 = splat(x7);
				let mut t21x = [0u32; 8];
				let mut t21y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t21x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(4 * r), t20[r]); }
				for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_div(t21y[j] as u32).unwrap_or(0) as u32; }
				x9 = R([vld1q_u32(t21x.as_ptr().add(0)), vld1q_u32(t21x.as_ptr().add(4))]);
				let t22 = splat(x7);
				let mut t23x = [0u32; 8];
				let mut t23y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t23x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t23y.as_mut_ptr().add(4 * r), t22[r]); }
				for j in 0..8 { t23x[j] = (t23x[j] as u32).checked_rem(t23y[j] as u32).unwrap_or(0) as u32; }
				x10 = R([vld1q_u32(t23x.as_ptr().add(0)), vld1q_u32(t23x.as_ptr().add(4))]);
				let t24: R<2>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t25 = splat(x6);
					let t26 = x9 * t25;
					t24 = t26 + x10;
				} else {
					let t27 = splat(2u32);
					let t28 = x9 * t27;
					let t29 = splat(x7);
					let t30 = t28 * t29;
					t24 = t30 + x10;
				}
				x11 = t24;
				let t31: R<2>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t32 = splat(x6);
					let t33 = x9 * t32;
					let t34 = splat(x6);
					let t35 = t33 + t34;
					let t36 = t35 - t1;
					t31 = t36 - x10;
				} else {
					let t37 = splat(x7);
					t31 = x11 + t37;
				}
				x12 = t31;
				let t38 = cge_r(x12, x1);
				let t39 = t16 & t38;
				if any(&t39) {
					t19 = t19 | t39;
				}
				let t40: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t16[r], live[r]), t19[r])));
				if any(&t40) {
					let t41 = splat(8u32);
					let t42 = t41 * x11;
					let t43 = splat(336u32);
					let t44 = t43 + t42;
					let t45 = ix_on(t40, t44);
					x13 = ld_u64(x0 as *const u8, t45, 1);
					let t46 = t41 * x12;
					let t47 = t43 + t46;
					let t48 = ix_on(t40, t47);
					x14 = ld_u64(x0 as *const u8, t48, 1);
					let t49 = lt64s(x14, x13);
					let t50 = t40 & t49;
					{
						let t51 = t41 * x11;
						let t52 = t43 + t51;
						let t53 = words2(t52);
						stj_u64(t50, x14, |j| (x0 as *mut u8).add(t53[j] as usize * 1));
						let t54 = t41 * x12;
						let t55 = t43 + t54;
						let t56 = words2(t55);
						stj_u64(t50, x13, |j| (x0 as *mut u8).add(t56[j] as usize * 1));
					}
				}
				let t57 = t16 & live;
				let t58 = splat(x3);
				let t59 = x8 + t58;
				x8 = bsl_r(t57, t59, x8);
			}
			i33c4e8cd5e2c45f5(l, lid0, t10);
			x7 = x7.wrapping_shr(1u32 as u32);
		}
		let t60 = t10 & live;
		x6 = x6.wrapping_shl(1u32 as u32);
	}
	let t61 = Z2;
	x15 = t61;
	x16 = 0u32;
	let mut t62 = live;
	loop {
		let t63 = splat(x16);
		let t64 = clt_r(t63, x1);
		t62 = t62 & t64;
		if !any(&t62) { break; }
		x17 = x2.wrapping_add(x16);
		let t65 = iota(x17);
		let t66 = clt_r(t65, x1);
		let mut t67 = Z4;
		let t68 = t62 & t66;
		let t69 = t62 & !t66;
		if any(&t68) {
			let t70: R<4>;
			if (8u32) == 8u32 && ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
				let t71 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t72 = vld2q_u32((t71 as *const u32).add(0));
				let t73 = vld2q_u32((t71 as *const u32).add(8));
				t70 = R([t72.0, t73.0, t72.1, t73.1]);
			} else {
				let mut t74 = Z4;
				if ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
					let t75 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
					let t76 = (8u32 as usize) * 1;
					t74 = ldj_u64(|j| t75.add(j * t76) as *const u8);
				} else {
					let t77: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x17.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
					let t78 = ix_on(t68, t77);
					t74 = ld_u64(x0 as *const u8, t78, 1);
				}
				t70 = t74;
			}
			t67 = bsl_w(t68, t70, t67);
		}
		{
			let t79 = splat64(0i64 as u64);
			t67 = bsl_w(t69, t79, t67);
		}
		x18 = t67;
		let t80 = clt_r(t65, x1);
		let t81: R<4>;
		if (8u32) == 8u32 && ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
			let t82 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t83 = vld2q_u32((t82 as *const u32).add(0));
			let t84 = vld2q_u32((t82 as *const u32).add(8));
			t81 = R([t83.0, t84.0, t83.1, t84.1]);
		} else {
			let mut t85 = Z4;
			if ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
				let t86 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t87 = (8u32 as usize) * 1;
				t85 = ldj_u64(|j| t86.add(j * t87) as *const u8);
			} else {
				let t88: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
				let t89 = ix_on(t62, t88);
				t85 = ld_u64(x0 as *const u8, t89, 1);
			}
			t81 = t85;
		}
		let t90 = ne64(t81, x18);
		let t91 = ceq_r(t65, t61);
		let t92 = t91 | t90;
		x19 = t80 & t92;
		let mut t93 = Z2;
		let t94 = t62 & x19;
		let t95 = t62 & !x19;
		{
			t93 = bsl_r(t94, t1, t93);
		}
		{
			t93 = bsl_r(t95, t61, t93);
		}
		let t96 = i0f499d605d2cc203(l, lid0, t62, t93, x2, x3, arg8);
		let t97 = iota(0u32);
		let t98 = ix_on(t62, t97);
		x20_0 = ld_u32((t96.as_ptr() as *const u8) as *const u8, t98, 8);
		let t99 = ix_on(t62, t97);
		x20_4 = ld_u32((t96.as_ptr() as *const u8).wrapping_add(4) as *const u8, t99, 8);
		i33c4e8cd5e2c45f5(l, lid0, t62);
		let t100 = t62 & x19;
		{
			let t101 = x15 + x20_0;
			let t102 = splat(8u32);
			let t103 = t102 * t101;
			let t104 = splat(336u32);
			let t105 = t104 + t103;
			let t106 = words2(t105);
			stj_u64(t100, x18, |j| (x0 as *mut u8).add(t106[j] as usize * 1));
		}
		let t107 = x15 + x20_4;
		x15 = bsl_r(t62, t107, x15);
		i33c4e8cd5e2c45f5(l, lid0, t62);
		let t108 = t62 & live;
		x16 = x16.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
	} else {
		let t109 = iota(x2);
		let t110 = ceq_r(t109, t61);
		let t111 = live & t110;
		{
			let t112 = splat(8u32);
			let t113 = t112 * x15;
			let t114 = splat(16u32);
			let t115 = t114 + t113;
			let t116 = words2(t115);
			let t117 = bits(&t111);
			if t117 != 0 { let j = 31 - t117.leading_zeros() as usize; (x0.wrapping_add(320usize) as *mut u64).write_unaligned((t116[j] as usize).wrapping_mul(1) as u64); }
			let t118 = words2(x15);
			let t119 = bits(&t111);
			if t119 != 0 { let j = 31 - t119.leading_zeros() as usize; (x0.wrapping_add(328usize) as *mut u64).write_unaligned((t118[j] as usize).wrapping_mul(1) as u64); }
		}
	}
	res = x15;
	return res;
}

/// `wv_key_hash`.
pub(super) unsafe fn i9092d42e56992cec(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: &mut [R<4>; 16], x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x3 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2654435769u32);
	x3 = t0 ^ x0;
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3 = clt_r(t2, x2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = (x4 as u64).wrapping_mul(8u64) as usize / 8;
		x5 = (*x1)[t4];
		let t5: R<2> = lo(x5);
		let t6 = x3 ^ t5;
		let t7 = splat(2246822519u32);
		let t8 = t6 * t7;
		x3 = bsl_r(t1, t8, x3);
		let t9 = shr64(x5, 32u64 as u32);
		let t10: R<2> = lo(t9);
		let t11 = x3 ^ t10;
		let t12 = splat(3266489917u32);
		let t13 = t11 * t12;
		x3 = bsl_r(t1, t13, x3);
		let t14 = t1 & live;
		let t15 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x3 ^ t16;
	return res;
}

/// `consolidate_encsum_items_n`.
pub(super) unsafe fn i90b50608b272300f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_96: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_96 = (t5.as_ptr().wrapping_add(96) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_96).wrapping_mul(6u32);
	}
	res = t7;
	return res;
}

/// `layer_kills_n`.
pub(super) unsafe fn i90ec3571dd8c45c9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = 0u32;
	} else {
		let t1 = i75e0822080ef6781(l, lid0, live, a1);
		let t2 = i155e2e3d3c310fd2(l, lid0, live, a1);
		t0 = t1.wrapping_sub(t2);
	}
	res = t0;
	return res;
}

/// `consolidate_seal_inner`.
pub(super) unsafe fn i90f1291b5782bbe2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = idd32b09375fe1f49(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i8011cc25480912c7(l, lid0, live, t12, (t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t14: bool = 1i32 != 0;
		if t14 {
			t14 = ((t11.as_ptr().wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(340usize) as *const u32).read_unaligned() != 0u32;
		}
		if t14 {
			i6e6ec539398cf4ef(l, lid0, live, t13.as_ptr(), 5u32);
		}
		let t15 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t15) {
			i54bfba3838f86ed2(l, lid0, live, t11.as_ptr(), x13);
		}
		let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		ie694459689eb8cf9(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t16);
		let t17 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t17) {
			(arg5.wrapping_add(93u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x13.wrapping_add(320usize) as *const u64).read_unaligned() as u32);
		}
		let t18 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if t18 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

/// `ranged_get`.
pub(super) unsafe fn i91acf286741762a4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let [mut x5, mut x6] = [Z2; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 4u32);
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = splat(24u32);
	let t5 = x2 * t4;
	let t6: R<2> = lo(t5);
	x3 = t3 + cat_w(t6, Z2);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i1c43e472eaa43ec5(l, lid0, live, x3, t8, 8u32);
	let t10: R<2> = lo(t9);
	x4 = x3 + cat_w(t10, Z2);
	let t11 = addrs_w(x4, live);
	x5 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
	let t12 = splat(4095u32);
	x6 = x1 & t12;
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17 = ceq_r(t15, t16);
	let t18 = t17 & live;
	if any(&t18) {
		let t19 = splat(64u32);
		let t20 = x5 * t19;
		let t21: R<2> = lo(t20);
		let t22 = x4 + cat_w(t21, Z2);
		res = i9429ea1a8ac414d9(l, lid0, live, t22, x6);
		return res;
	}
	let t23 = splat(2u32);
	let t24 = t23 * x5;
	let t25 = splat(64u32);
	let t26 = t24 * t25;
	let t27: R<2> = lo(t26);
	let t28 = x4 + cat_w(t27, Z2);
	x7 = i9429ea1a8ac414d9(l, lid0, live, t28, x6);
	let t29 = t23 * x5;
	let t30 = t29 + t16;
	let t31 = t30 * t25;
	let t32: R<2> = lo(t31);
	let t33 = x4 + cat_w(t32, Z2);
	x8 = i9429ea1a8ac414d9(l, lid0, live, t33, x6);
	let t34 = x3 + splat64(4u64);
	let t35: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
	let t36 = ldj_u32(|j| (t35[j] as *const u8) as *const u8);
	let t37: R<2> = lo(t36);
	let t38 = shlv64(x7, t37);
	res = t38 | x8;
	return res;
}

/// `po_kind`.
pub(super) unsafe fn i91ad421d7d10935b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 64);
	let t5 = i872f4f810860ad31(l, lid0, live, x0, t2, t4, x2);
	let t6 = splat64(a0 as usize as u64);
	let t7 = splat(a1);
	let t8 = splat(4u32);
	res = ib22974c45b223b2c(l, lid0, live, t6, t7, t5, t8);
	return res;
}

/// `ukl_popcount64`.
#[inline]
pub(super) unsafe fn i91cfb0dcbc0b2d23(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).count_ones() as u64) as u32;
	return res;
}

/// `ch_is_test`.
pub(super) unsafe fn i91e9beef720d8ef2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<4>, x6: R<2>, x7: R<2>, x8: R<2>, x9: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x16: u32 = 0;
	let [mut x14, mut x15, mut x17, mut x18, mut x20] = [Z2; 5];
	let [mut x10, mut x11, mut x12, mut x13, mut x19] = [Z4; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x10 = i13051206617fb895(l, lid0, live, x0, x6);
	x11 = i01879d3765351561(l, lid0, live, x0, x6);
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(4u32);
	x12 = ib22974c45b223b2c(l, lid0, live, t0, t1, x6, t2);
	let t3 = splat(5u32);
	x13 = ib22974c45b223b2c(l, lid0, live, t0, t1, x6, t3);
	x14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x15 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x16 = 0u32;
	x17 = i0c81ca542bd82f83(l, lid0, live, x0, x4, x5, x10, x11);
	let mut t4 = live;
	loop {
		let t5 = splat(x16);
		let t6 = clt_r(t5, x17);
		t4 = t4 & t6;
		if !any(&t4) { break; }
		let t7 = splat(x16);
		x18 = i56ad833411b3f4b2(l, lid0, t4, x0, x4, x5, x10, x11, t7);
		let t8 = splat(4294967295u32);
		let t9 = ceq_r(x18, t8);
		let t10 = t4 & t9;
		{
			let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t4 & live;
		if any(&t12) {
			let t13 = cat_w(lo(x18), Z2);
			x20 = iff197201f43448af(l, lid0, t12, x0, x4, t13, &mut x19);
			let t14 = Z2;
			let t15 = ceq_r(x20, t14);
			let t16 = t12 & t15;
			{
				let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t16, t17, res);
				live = live & !t16;
			}
			let t18 = t12 & live;
			if any(&t18) {
				let t19 = splat(1u32);
				let t20 = ceq_r(x20, t19);
				let t21 = t18 & t20;
				let mut t22: R<2> = t20;
				if any(&t21) {
					let t23: R<2>;
					let t24 = bits(&t21);
					if t24.count_ones() <= 2 {
						let t25 = words2(x2);
						let t26 = words2(x3);
						let t27 = words4(x19);
						let mut t28 = [0u32; 8];
						let mut t29 = t24;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							let t30 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t25[j], t26[j], ((t27[8 + j] as u64) << 32 | t27[j] as u64) as i64);
							t28[j] = t30;
						}
						t23 = regs2(t28);
					} else {
						t23 = i54bcb1da4862f156(l, lid0, t21, x1, x2, x3, x19);
					}
					let t31 = ceq_r(t23, t8);
					t22 = bsl_r(t21, t31, t22);
				}
				let t32 = t18 & t22;
				{
					let t33 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x14 = bsl_r(t32, t33, x14);
				}
				let t34 = splat(6u32);
				let t35 = ceq_r(x20, t34);
				let t36 = t18 & t35;
				{
					let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x15 = bsl_r(t36, t37, x15);
				}
			}
		}
		let t38 = t4 & live;
		let t39 = x16;
		x16 = x16.wrapping_add(1u32);
		t4 = t4 & live;
	}
	if any(&live) {
		let t40 = live & x14;
		{
			let t41 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t40, t41, res);
			live = live & !t40;
		}
		if any(&live) {
			let t42: R<4>;
			let t43 = bits(&live);
			if t43.count_ones() <= 2 {
				let mut t44 = [0u32; 16];
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 26u32);
					let t47: u64 = t46 as u64;
					t44[j] = t47 as u32;
					t44[8 + j] = (t47 >> 32) as u32;
				}
				t42 = regs4(t44);
			} else {
				let t48 = i2d811dd0d40d6ed8(l, lid0, live, x1, 26u32);
				t42 = splat64(t48 as u64);
			}
			let t49 = eq64(x12, t42);
			let t50 = live & t49;
			{
				let t51 = !x15;
				res = bsl_r(t50, t51, res);
				live = live & !t50;
			}
			if any(&live) {
				let t52: R<4>;
				let t53 = bits(&live);
				if t53.count_ones() <= 2 {
					let mut t54 = [0u32; 16];
					let mut t55 = t53;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 25u32);
						let t57: u64 = t56 as u64;
						t54[j] = t57 as u32;
						t54[8 + j] = (t57 >> 32) as u32;
					}
					t52 = regs4(t54);
				} else {
					let t58 = i2d811dd0d40d6ed8(l, lid0, live, x1, 25u32);
					t52 = splat64(t58 as u64);
				}
				let t59 = eq64(x12, t52);
				let t60 = live & !t59;
				let mut t61: R<2> = t59;
				if any(&t60) {
					let t62 = !x7;
					let t63 = x15 & t62;
					let t64 = !x8;
					let t65 = t63 & t64;
					let t66 = t60 & !t65;
					let mut t67: R<2> = t65;
					if any(&t66) {
						let t68 = !x7;
						let t69 = t66 & t68;
						let mut t70: R<2> = t68;
						if any(&t69) {
							let t71 = eq64(x13, x9);
							let t72 = t69 & !t71;
							let mut t73: R<2> = t71;
							if any(&t72) {
								let t74 = i716b424fdf467c2e(l, lid0, t72, x0, x13);
								t73 = bsl_r(t72, t74, t73);
							}
							t70 = bsl_r(t69, t73, t70);
						}
						t67 = bsl_r(t66, t70, t67);
					}
					let t75 = !t67;
					t61 = bsl_r(t60, t75, t61);
				}
				res = bsl_r(live, t61, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `merge_enckeys_items_inner`.
pub(super) unsafe fn i920de29881e68284(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ie526d3dee86cc62b(l, lid0, arg0);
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
							let t24 = id0b6469bcced0963(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id0b6469bcced0963(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_nodes`.
#[inline]
pub(super) unsafe fn i920e942b95977ca7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(32usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_outputs`.
pub(super) unsafe fn i924b4bc8ae4847fb(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<2>, x10: u32, x11: R<4>, x12: R<2>) -> R<2> {
	let mut x14: u32 = 0;
	let [mut x13, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x24, mut x25, mut x26] = [Z2; 10];
	let [mut x15, mut x18, mut x23] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = i57573a10148c7564(l, lid0, live, t0, x9);
	let t2 = i9bf1d2051ef4eca5(l, lid0, live, t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5 = t4 & t3;
		if any(&t5) {
			let t6 = bits(&t3);
			if t6.count_ones() <= 2 {
				let t7 = words4(x11);
				let t8 = words2(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z2;
				i3256699002eb6545(l, lid0, t3, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = bsl_r(t3, t15, res);
		live = live & !t3;
	}
	if any(&live) {
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t18[j] = t20;
			}
			t16 = regs2(t18);
		} else {
			let t21 = splat64(x7 as usize as u64);
			let t22 = iota(x8);
			let t23 = Z2;
			t16 = i3440cf059c1b5924(l, lid0, live, t21, t22, t23);
		}
		let t24 = ix_on(live, t16);
		let t25 = ld_u32(x7 as *const u8, t24, 1);
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = words2(t25);
			let mut t29 = [0u32; 8];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = ic9e63fa5ddec24e2(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = regs2(t29);
		} else {
			t26 = i5ea6efd146c1e7fe(l, lid0, live, x1, t25);
		}
		let t32 = Z2;
		let t33 = cne_r(t26, t32);
		let t34 = live & t33;
		if any(&t34) {
			let t35 = splat64(x4 as usize as u64);
			let t36 = iota(x8);
			let t37 = ic10f40986f653ef1(l, lid0, t34, arg0, x1, t35, x7, t36, x6);
			let t38 = if0ace67cc1bc5230(l, lid0, t34, t37.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = bsl_r(t34, t38, res);
			live = live & !t34;
		}
		if any(&live) {
			let t39: R<2>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let mut t41 = [0u32; 8];
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t41[j] = t43;
				}
				t39 = regs2(t41);
			} else {
				let t44 = splat64(x7 as usize as u64);
				let t45 = iota(x8);
				let t46 = splat(1u32);
				t39 = i3440cf059c1b5924(l, lid0, live, t44, t45, t46);
			}
			let t47 = ix_on(live, t39);
			x13 = ld_u32(x7 as *const u8, t47, 1);
			let t48 = iddf31b00df11b380(l, lid0, live, arg0, x2, x13, x3);
			let t49: R<4>;
			let t50 = bits(&live);
			if t50.count_ones() <= 2 {
				let t51 = words2(x13);
				let mut t52 = [0u32; 16];
				let mut t53 = t50;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[8 + j] = (t55 >> 32) as u32;
				}
				t49 = regs4(t52);
			} else {
				t49 = i0f38248479890c42(l, lid0, live, x2, x13);
			}
			x15 = t49;
			x16 = t32;
			let mut t56: bool = x10 == 1u32;
			if !t56 {
				t56 = x10 == 2u32;
			}
			if t56 {
				let t57: R<2>;
				let t58 = bits(&live);
				if t58.count_ones() <= 2 {
					let t59 = words2(x9);
					let mut t60 = [0u32; 8];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t59[j]);
						t60[j] = t62;
					}
					t57 = regs2(t60);
				} else {
					let t63 = splat64(x1 as usize as u64);
					t57 = ic0feac778f5355a9(l, lid0, live, t63, x9);
				}
				x17 = t57;
				let t64: R<4>;
				let t65 = bits(&live);
				if t65.count_ones() <= 2 {
					let t66 = words4(x15);
					let t67 = words2(x9);
					let mut t68 = [0u32; 16];
					let mut t69 = t65;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t71 = i1d307324dcf4171d(l, lid0, x1, t70, ((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t67[j]);
						t68[j] = vgetq_lane_u32::<0>(t71[0]);
						t68[8 + j] = vgetq_lane_u32::<0>(t71[2]);
					}
					t64 = regs4(t68);
				} else {
					let t72 = iota(0u32);
					let t73: R<2> = R(core::array::from_fn(|r| vmulq_u32(t72[r], vdupq_n_u32(168))));
					let t74: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t72[r], vdupq_n_u32(168))));
					let t75 = cat_w(lo(t73), lo(t74));
					let t76 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t75;
					let t77 = cat_w(lo(t76), hi(t76));
					t64 = i16609a38401722cc(l, lid0, live, x1, t77, x15, x7, x8, x9);
				}
				x18 = t64;
				x19 = lo(x18);
				let t78 = shr64(x18, 32u64 as u32);
				x20 = lo(t78);
				let t79: R<2>;
				let t80 = bits(&live);
				if t80.count_ones() <= 2 {
					let t81 = words2(x20);
					let t82 = words2(x19);
					let mut t83 = [0u32; 8];
					let mut t84 = t80;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t86 = i4f3a1ee378bc4d7b(l, lid0, splat(u32::MAX), t85, t81[j], t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t86[0]);
					}
					t79 = regs2(t83);
				} else {
					let t87 = iota(0u32);
					let t88: R<2> = R(core::array::from_fn(|r| vmulq_u32(t87[r], vdupq_n_u32(168))));
					let t89: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t87[r], vdupq_n_u32(168))));
					let t90 = cat_w(lo(t88), lo(t89));
					let t91 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t90;
					let t92 = cat_w(lo(t91), hi(t91));
					t79 = i51f2c41b8f3cb64b(l, lid0, live, t92, x20, x19);
				}
				x21 = t79;
				let mut t93 = live;
				loop {
					let t94 = splat(4294967295u32);
					let t95 = cne_r(x21, t94);
					t93 = t93 & t95;
					if !any(&t93) { break; }
					let t96: R<2>;
					let t97 = bits(&t93);
					if t97.count_ones() <= 2 {
						let t98 = words4(x15);
						let t99 = words2(x9);
						let t100 = words2(x21);
						let mut t101 = [0u32; 8];
						let mut t102 = t97;
						while t102 != 0 {
							let j = t102.trailing_zeros() as usize;
							t102 &= t102 - 1;
							let t103: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t104 = i3dde444c80859b41(l, lid0, x1, t103, ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t99[j], t100[j]);
							t101[j] = vgetq_lane_u32::<0>(t104[0]);
						}
						t96 = regs2(t101);
					} else {
						let t105 = iota(0u32);
						let t106: R<2> = R(core::array::from_fn(|r| vmulq_u32(t105[r], vdupq_n_u32(168))));
						let t107: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t105[r], vdupq_n_u32(168))));
						let t108 = cat_w(lo(t106), lo(t107));
						let t109 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t108;
						let t110 = cat_w(lo(t109), hi(t109));
						t96 = i0541d077dd72c9bb(l, lid0, t93, x1, t110, x15, x7, x8, x9, x21);
					}
					let t111 = t93 & t96;
					{
						let t112 = ne64(x11, splat64(0u64));
						let t113 = t112 & t111;
						if any(&t113) {
							let t114 = x12 + x16;
							let t115 = bits(&t111);
							if t115.count_ones() <= 2 {
								let t116 = words4(x11);
								let t117 = words2(t114);
								let t118 = words2(x17);
								let t119 = words2(x21);
								let mut t120 = t115;
								while t120 != 0 {
									let j = t120.trailing_zeros() as usize;
									t120 &= t120 - 1;
									i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t116[8 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8, t117[j], 1i32, t118[j], t119[j]);
								}
							} else {
								let t121 = splat64(x7 as usize as u64);
								let t122 = iota(x8);
								let t123 = splat(1i32 as u32);
								i3256699002eb6545(l, lid0, t111, t121, t122, x11, t114, t123, x17, x21);
							}
						}
						let t124 = x16;
						x16 = x16 - t111;
					}
					let t125 = t93 & live;
					let t126: R<2>;
					let t127 = bits(&t125);
					if t127.count_ones() <= 2 {
						let t128 = words2(x20);
						let t129 = words2(x19);
						let t130 = words2(x21);
						let mut t131 = [0u32; 8];
						let mut t132 = t127;
						while t132 != 0 {
							let j = t132.trailing_zeros() as usize;
							t132 &= t132 - 1;
							let t133: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t134 = i7ee05278b78f67fe(l, lid0, splat(u32::MAX), t133, t128[j], t129[j], t130[j]);
							t131[j] = vgetq_lane_u32::<0>(t134[0]);
						}
						t126 = regs2(t131);
					} else {
						let t135 = iota(0u32);
						let t136: R<2> = R(core::array::from_fn(|r| vmulq_u32(t135[r], vdupq_n_u32(168))));
						let t137: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t135[r], vdupq_n_u32(168))));
						let t138 = cat_w(lo(t136), lo(t137));
						let t139 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t138;
						let t140 = cat_w(lo(t139), hi(t139));
						t126 = i8ed70644e567f219(l, lid0, t125, t140, x20, x19, x21);
					}
					x21 = t126;
				}
				res = bsl_r(live, x16, res);
				live = live & !live;
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t141: R<4>;
					let t142 = bits(&live);
					if t142.count_ones() <= 2 {
						let t143 = words4(x15);
						let t144 = words2(x9);
						let mut t145 = [0u32; 16];
						let mut t146 = t142;
						while t146 != 0 {
							let j = t146.trailing_zeros() as usize;
							t146 &= t146 - 1;
							let t147: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t148 = i1d307324dcf4171d(l, lid0, x1, t147, ((t143[8 + j] as u64) << 32 | t143[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t144[j]);
							t145[j] = vgetq_lane_u32::<0>(t148[0]);
							t145[8 + j] = vgetq_lane_u32::<0>(t148[2]);
						}
						t141 = regs4(t145);
					} else {
						let t149 = iota(0u32);
						let t150: R<2> = R(core::array::from_fn(|r| vmulq_u32(t149[r], vdupq_n_u32(168))));
						let t151: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t149[r], vdupq_n_u32(168))));
						let t152 = cat_w(lo(t150), lo(t151));
						let t153 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t152;
						let t154 = cat_w(lo(t153), hi(t153));
						t141 = i16609a38401722cc(l, lid0, live, x1, t154, x15, x7, x8, x9);
					}
					x23 = t141;
					x24 = lo(x23);
					let t155 = shr64(x23, 32u64 as u32);
					x25 = lo(t155);
					let t156: R<2>;
					let t157 = bits(&live);
					if t157.count_ones() <= 2 {
						let t158 = words2(x25);
						let t159 = words2(x24);
						let mut t160 = [0u32; 8];
						let mut t161 = t157;
						while t161 != 0 {
							let j = t161.trailing_zeros() as usize;
							t161 &= t161 - 1;
							let t162: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t163 = i4f3a1ee378bc4d7b(l, lid0, splat(u32::MAX), t162, t158[j], t159[j]);
							t160[j] = vgetq_lane_u32::<0>(t163[0]);
						}
						t156 = regs2(t160);
					} else {
						let t164 = iota(0u32);
						let t165: R<2> = R(core::array::from_fn(|r| vmulq_u32(t164[r], vdupq_n_u32(168))));
						let t166: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t164[r], vdupq_n_u32(168))));
						let t167 = cat_w(lo(t165), lo(t166));
						let t168 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t167;
						let t169 = cat_w(lo(t168), hi(t168));
						t156 = i51f2c41b8f3cb64b(l, lid0, live, t169, x25, x24);
					}
					x26 = t156;
					let mut t170 = live;
					let mut t171 = Z2;
					loop {
						let t172 = splat(4294967295u32);
						let t173 = cne_r(x26, t172);
						t170 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t170[r], t171[r]), t173[r])));
						if !any(&t170) { break; }
						let t174: R<2>;
						let t175 = bits(&t170);
						if t175.count_ones() <= 2 {
							let t176 = words4(x15);
							let t177 = words2(x9);
							let t178 = words2(x26);
							let mut t179 = [0u32; 8];
							let mut t180 = t175;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t182 = i3dde444c80859b41(l, lid0, x1, t181, ((t176[8 + j] as u64) << 32 | t176[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t177[j], t178[j]);
								t179[j] = vgetq_lane_u32::<0>(t182[0]);
							}
							t174 = regs2(t179);
						} else {
							let t183 = iota(0u32);
							let t184: R<2> = R(core::array::from_fn(|r| vmulq_u32(t183[r], vdupq_n_u32(168))));
							let t185: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t183[r], vdupq_n_u32(168))));
							let t186 = cat_w(lo(t184), lo(t185));
							let t187 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t186;
							let t188 = cat_w(lo(t187), hi(t187));
							t174 = i0541d077dd72c9bb(l, lid0, t170, x1, t188, x15, x7, x8, x9, x26);
						}
						let t189 = t170 & t174;
						if any(&t189) {
							let t190 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = bsl_r(t189, t190, x22);
							t171 = t171 | t189;
						}
						let t191: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t170[r], live[r]), t171[r])));
						let t192: R<2>;
						let t193 = bits(&t191);
						if t193.count_ones() <= 2 {
							let t194 = words2(x25);
							let t195 = words2(x24);
							let t196 = words2(x26);
							let mut t197 = [0u32; 8];
							let mut t198 = t193;
							while t198 != 0 {
								let j = t198.trailing_zeros() as usize;
								t198 &= t198 - 1;
								let t199: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t200 = i7ee05278b78f67fe(l, lid0, splat(u32::MAX), t199, t194[j], t195[j], t196[j]);
								t197[j] = vgetq_lane_u32::<0>(t200[0]);
							}
							t192 = regs2(t197);
						} else {
							let t201 = iota(0u32);
							let t202: R<2> = R(core::array::from_fn(|r| vmulq_u32(t201[r], vdupq_n_u32(168))));
							let t203: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t201[r], vdupq_n_u32(168))));
							let t204 = cat_w(lo(t202), lo(t203));
							let t205 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t204;
							let t206 = cat_w(lo(t205), hi(t205));
							t192 = i8ed70644e567f219(l, lid0, t191, t206, x25, x24, x26);
						}
						x26 = t192;
					}
					let t207: R<2>;
					let t208 = bits(&live);
					if t208.count_ones() <= 2 {
						let t209 = words2(x9);
						let mut t210 = [0u32; 8];
						let mut t211 = t208;
						while t211 != 0 {
							let j = t211.trailing_zeros() as usize;
							t211 &= t211 - 1;
							let t212 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), x1, t209[j]);
							t210[j] = if t212 { u32::MAX } else { 0 };
						}
						t207 = regs2(t210);
					} else {
						let t213 = splat64(x1 as usize as u64);
						t207 = i263e13c2604cb973(l, lid0, live, t213, x9);
					}
					let t214: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x22[r])));
					let t215: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t207[r])));
					let t216 = cne_r(t214, t215);
					let mut t217 = Z2;
					let t218 = live & t216;
					let t219 = live & !t216;
					{
						let t220 = splat(1u32);
						t217 = bsl_r(t218, t220, t217);
					}
					{
						t217 = bsl_r(t219, t32, t217);
					}
					x16 = t217;
				} else {
					let t221: R<2>;
					let t222 = bits(&live);
					if t222.count_ones() <= 2 {
						let t223 = words4(x15);
						let t224 = words2(x9);
						let mut t225 = [0u32; 8];
						let mut t226 = t222;
						while t226 != 0 {
							let j = t226.trailing_zeros() as usize;
							t226 &= t226 - 1;
							let t227: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t228 = ice771fcb7c81a1e2(l, lid0, x1, t227, ((t223[8 + j] as u64) << 32 | t223[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t224[j]);
							t225[j] = vgetq_lane_u32::<0>(t228[0]);
						}
						t221 = regs2(t225);
					} else {
						let t229 = iota(0u32);
						let t230: R<2> = R(core::array::from_fn(|r| vmulq_u32(t229[r], vdupq_n_u32(168))));
						let t231: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t229[r], vdupq_n_u32(168))));
						let t232 = cat_w(lo(t230), lo(t231));
						let t233 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t232;
						let t234 = cat_w(lo(t233), hi(t233));
						t221 = i6bc203a7915a90af(l, lid0, live, x1, t234, x15, x7, x8, x9);
					}
					let mut t235 = Z2;
					let t236 = live & t221;
					let t237 = live & !t221;
					{
						let t238 = splat(1u32);
						t235 = bsl_r(t236, t238, t235);
					}
					{
						t235 = bsl_r(t237, t32, t235);
					}
					x16 = t235;
				}
				let t239 = splat(1u32);
				let t240 = ceq_r(x16, t239);
				let t241 = ne64(x11, splat64(0u64));
				let t242 = t240 & t241;
				let t243 = live & t242;
				{
					let t244 = bits(&t243);
					if t244.count_ones() <= 2 {
						let t245 = words4(x11);
						let t246 = words2(x12);
						let mut t247 = t244;
						while t247 != 0 {
							let j = t247.trailing_zeros() as usize;
							t247 &= t247 - 1;
							i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t245[8 + j] as u64) << 32 | t245[j] as u64) as usize as *const u8, t246[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t248 = splat64(x7 as usize as u64);
						let t249 = iota(x8);
						let t250 = splat(1i32 as u32);
						let t251 = splat(4294967295u32);
						i3256699002eb6545(l, lid0, t243, t248, t249, x11, x12, t250, t251, t32);
					}
				}
				res = bsl_r(live, x16, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `wv_doc`.
pub(super) unsafe fn i92966c271da297b0(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8) -> [u8; 168] {
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(1u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x1 as *const u8, t7, 1);
	let t9: R<2> = lo(t8);
	let t10 = splat64(arg0 as usize as u64);
	let t11 = i09ae6b003498f218(l, lid0, live, t10, t9);
	let t12 = t0 * x2;
	let t13 = splat(4u32);
	let t14 = t12 + t13;
	let t15 = t0 * t14;
	let t16 = t5 + t15;
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x1 as *const u8, t17, 1);
	let t19 = t0 * x2;
	let t20 = splat(2u32);
	let t21 = t19 + t20;
	let t22 = t0 * t21;
	let t23 = t5 + t22;
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x1 as *const u8, t24, 1);
	let t26: R<2> = lo(t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = i09ae6b003498f218(l, lid0, live, t27, t26);
	let t29 = t0 * x2;
	let t30 = splat(6u32);
	let t31 = t29 + t30;
	let t32 = t0 * t31;
	let t33 = t5 + t32;
	let t34 = ix_on(live, t33);
	let t35 = ld_u64(x1 as *const u8, t34, 1);
	let t36 = t0 * x2;
	let t37 = splat(7u32);
	let t38 = t36 + t37;
	let t39 = t0 * t38;
	let t40 = t5 + t39;
	let t41 = ix_on(live, t40);
	let t42 = ld_u64(x1 as *const u8, t41, 1);
	let t43 = t0 * x2;
	let t44 = splat(3u32);
	let t45 = t43 + t44;
	let t46 = t0 * t45;
	let t47 = t5 + t46;
	let t48 = ix_on(live, t47);
	let t49 = ld_u64(x1 as *const u8, t48, 1);
	let t50: R<2> = lo(t49);
	let t51 = splat64(arg0 as usize as u64);
	let t52 = i09ae6b003498f218(l, lid0, live, t51, t50);
	let t53 = i6b77f5ac156c2257(l, lid0, live, t11, t18, t28, t35, t42, t52, x3);
	res = (t53.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `probe_of`.
pub(super) unsafe fn i92ad79eb7d7cb4d8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) -> [u8; 200] {
	let mut x4 = [0u8; 200];
	let mut live = k;
	let mut res: [u8; 200] = [0u8; 200];
	if !any(&live) { return res; }
	let t0 = ic31f852578a2f7b8(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 200); }
	((x4.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(1u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(x2 as u64);
	let t1 = words4(x3);
	let t2 = bits(&live);
	if t2 != 0 { let j = 31 - t2.leading_zeros() as usize; ((x4.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(((t1[8 + j] as u64) << 32 | t1[j] as u64) as i64); }
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 200]).read_unaligned();
	return res;
}

/// `semi_change_header_items_inner`.
pub(super) unsafe fn i92c243ddf066f15c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ie526d3dee86cc62b(l, lid0, arg0);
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
							let t24 = i975f6b0f4212e18c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i975f6b0f4212e18c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `atom_hash`.
pub(super) unsafe fn i92e04dbaf0be5e16(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 32);
	let t3 = Z2;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i65d3f2a85b7d1d24(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = t6 & t8;
		t4 = t4 & t9;
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = t10 & t12;
			if !any(&t10) { break; }
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t14 = splat(255u32);
			let t15 = t13 & t14;
			let t16: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t17 = splat(8u32);
			let t18 = t17 * t16;
			let t19: R<2> = lo(t15);
			let t20: R<2> = lo(t18);
			let t21 = shlv64(cat_w(t19, Z2), t20);
			let t22 = x2 | t21;
			x2 = bsl_w(t10, t22, x2);
			let t23: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = t10 & t25;
			{
				let t27: R<4>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = words4(x1);
					let t30 = words4(x2);
					let mut t31 = [0u32; 16];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t29[8 + j] as u64) << 32 | t29[j] as u64, (t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[8 + j] = (t34 >> 32) as u32;
					}
					t27 = regs4(t31);
				} else {
					t27 = i0a4e63736ece0b4f(l, lid0, t26, x1, x2);
				}
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t35 = t10 & live;
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = x6 - t35;
		}
	}
	let t38: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t39 = cne_r(t38, t3);
	let t40 = live & t39;
	{
		let t41: R<4>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = words4(x1);
			let t44 = words4(x2);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t43[8 + j] as u64) << 32 | t43[j] as u64, (t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = regs4(t45);
		} else {
			t41 = i0a4e63736ece0b4f(l, lid0, t40, x1, x2);
		}
		x1 = bsl_w(t40, t41, x1);
	}
	let t49 = cat_w(lo(x6), Z2);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t49);
	return res;
}

/// `wv_xval`.
pub(super) unsafe fn i937ad8f75bfabcf6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	let t3: R<2> = lo(x1);
	let t4 = t2 + cat_w(t3, Z2);
	let t5 = lda_u32(t4, live);
	let t6 = splat(2u32);
	let t7 = ceq_r(t5, t6);
	let mut t8 = Z4;
	let t9 = live & t7;
	let t10 = live & !t7;
	if any(&t9) {
		let t11 = ix_on(t9, t0);
		let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 112);
		let t13 = splat(4u32);
		let t14 = x1 + t13;
		let t15: R<2> = lo(t14);
		let t16 = t12 + cat_w(t15, Z2);
		let t17 = lda_u32(t16, t9);
		let t18 = i33dd85a4a3eddd76(l, lid0, t9, x0b, x0i, t17);
		t8 = bsl_w(t9, t18, t8);
	}
	if any(&t10) {
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 112);
		let t21: R<4>;
		let t22 = bits(&t10);
		if t22.count_ones() <= 2 {
			let t23 = words4(t20);
			let t24 = words2(x1);
			let mut t25 = [0u32; 16];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
				let t28: u64 = t27 as u64;
				t25[j] = t28 as u32;
				t25[8 + j] = (t28 >> 32) as u32;
			}
			t21 = regs4(t25);
		} else {
			t21 = i4cd05dd80ba711de(l, lid0, t10, t20, x1);
		}
		t8 = bsl_w(t10, t21, t8);
	}
	res = t8;
	return res;
}

/// `rr_child`.
pub(super) unsafe fn i93b78ff77f687597(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i9eb8b08daae6946a(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words2(x3);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i3c2be5ec5c907793(l, lid0, splat(u32::MAX), x0, t5[j]);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat64(x0 as usize as u64);
			t3 = i13b170812632ec14(l, lid0, t0, t9, x3);
		}
		let t10 = splat(x2);
		let t11 = ceq_r(t3, t10);
		let t12 = t0 & t11;
		{
			res = bsl_r(t12, x3, res);
			live = live & !t12;
		}
		let t13 = t0 & live;
		let t14: R<2>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = words2(x3);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), x0, x1, t16[j]);
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
			}
			t14 = regs2(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			let t21 = splat(x1);
			t14 = ib76dbaa90689c1a3(l, lid0, t13, t20, t21, x3);
		}
		x3 = t14;
		t0 = t0 & live;
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = bsl_r(live, t22, res);
		live = live & !live;
	}
	res
}

/// `wv_val`.
pub(super) unsafe fn i93e420f144ec6cbe(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: R<2>, x5: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x5);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = splat(2u32);
	let t3 = ceq_r(t1, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = splat(4u32);
		let t8 = x5 + t7;
		let t9 = ix_on(t5, t8);
		let t10 = ld_u32(x0 as *const u8, t9, 1);
		let t11: R<4>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = words4(x1);
			let t14 = words4(x2);
			let t15 = words2(x4);
			let t16 = words2(t10);
			let mut t17 = [0u32; 16];
			let mut t18 = t12;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f520bfce9a59f11(l, lid0, splat(u32::MAX), x0, ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, ((t14[8 + j] as u64) << 32 | t14[j] as u64) as i64, x3, t15[j], t16[j]);
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
				t17[8 + j] = vgetq_lane_u32::<0>(t19[2]);
			}
			t11 = regs4(t17);
		} else {
			t11 = ia519125b93980335(l, lid0, t5, x0, x1, x2, x3, x4, t10);
		}
		t4 = bsl_w(t5, t11, t4);
	}
	if any(&t6) {
		let t20: R<4>;
		let t21 = bits(&t6);
		if t21.count_ones() <= 2 {
			let t22 = words2(x5);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), x0, t22[j]);
				let t26: u64 = t25 as u64;
				t23[j] = t26 as u32;
				t23[8 + j] = (t26 >> 32) as u32;
			}
			t20 = regs4(t23);
		} else {
			let t27 = splat64(x0 as usize as u64);
			t20 = i4cd05dd80ba711de(l, lid0, t6, t27, x5);
		}
		t4 = bsl_w(t6, t20, t4);
	}
	res = t4;
	return res;
}

/// `layer_end`.
pub(super) unsafe fn i93fe12b46b73f42e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x2 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	x1 = x0 + t1;
	let t2 = addrs_w(x1, live);
	let t3 = x0 + splat64(444u64);
	x2 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x2, t4);
	let t6 = x0 + splat64(392u64);
	let t7 = lda_u64(t6, live);
	let t8 = eq64(t7, splat64(0u64));
	let t9 = t5 | t8;
	let t10 = t9 & live;
	if any(&t10) {
		res = iab637e69ae2fad5d(l, lid0, live, x1);
		return res;
	}
	let t11 = ied1a1717c6a5b3c8(l, lid0, live, x1);
	let t12 = x0 + splat64(392u64);
	let t13 = lda_u64(t12, live);
	let t14 = x0 + t13;
	let t15 = splat(2u32);
	let t16 = ceq_r(x2, t15);
	let mut t17 = Z2;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		let t20 = splat(4u32);
		t17 = bsl_r(t18, t20, t17);
	}
	{
		let t21 = splat(4u32);
		t17 = bsl_r(t19, t21, t17);
	}
	let t22: R<2> = lo(t17);
	let t23 = t14 + cat_w(t22, Z2);
	let t24 = lda_u32(t23, live);
	res = t11 + t24;
	return res;
}

