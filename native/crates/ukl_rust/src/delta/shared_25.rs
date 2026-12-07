//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_len`.
pub(super) unsafe fn i7290521960c4fbd7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 32);
	let t2 = Z2;
	x4 = t2;
	let mut t3 = live;
	loop {
		let t4 = i65d3f2a85b7d1d24(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5 = cne_r(t4, t2);
		let t6 = splat(4294967295u32);
		let t7 = cne_r(x3, t6);
		let t8 = t5 & t7;
		t3 = t3 & t8;
		if !any(&t3) { break; }
		let t9 = x4 + x3;
		x4 = bsl_r(t3, t9, x4);
	}
	res = x4;
	return res;
}

/// `wv_ent_next`.
#[inline]
pub(super) unsafe fn i7332e7bc956a35f8(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i13babbf6d7dbc257(l, lid0, splat(u32::MAX), x0, x1.wrapping_sub(1u32));
	res = (x0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x2.wrapping_add(1u32).wrapping_add(0u32))) as u64) as usize) as *const i64).read_unaligned() as u32;
	return res;
}

/// `delta_runs_shape_of`.
pub(super) unsafe fn i73421e08a0bddd8a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if (((x1.wrapping_add(328usize) as *const u32).read_unaligned()) == (810440018u32)) {
		t0 = 344u32;
	} else {
		t0 = 432u32;
	}
	x2 = t0;
	x3 = 0u32;
	loop {
		if !(x3 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
	}
}

/// `wave_retract_scan_inner`.
pub(super) unsafe fn i7356ff83ff3135dd(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x21: bool = false;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: bool = false;
	let mut x34: bool = false;
	let [mut x28, mut x29] = [Z2; 2];
	let mut x22 = Z4;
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
		x13 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = id97af64fc56f8a79(l, lid0, live, x12);
		if ((x14) == (4u32)) {
			let mut t11: bool = (x12.wrapping_add(352usize) as *const u32).read_unaligned() == 0u32;
			if !t11 {
				t11 = (x12.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
			}
			if t11 {
				return;
			}
			x16 = (x12.wrapping_add(364usize) as *const u32).read_unaligned();
			x17 = (x12.wrapping_add(368usize) as *const u32).read_unaligned();
			x18 = 0u32;
			loop {
				if !(x18 < x15) { break; }
				x19 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
				x20 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
				x21 = x20 != 0u32;
				let mut t12: bool = x16 == 1u32;
				if t12 {
					t12 = x19 == 1u32;
				}
				let mut t13: bool = t12;
				if t13 {
					t13 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == x17;
				}
				if t13 {
					let t14: u32;
					if !(x21) {
						t14 = 5u32;
					} else {
						let t15: u32;
						if (((4294967295u32).wrapping_sub(x20)) <= (x17)) {
							t15 = 2u32;
						} else {
							t15 = 7u32;
						}
						t14 = t15;
					}
					(x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(t14);
				} else {
					let mut t16: bool = x16 == 2u32;
					if t16 {
						t16 = x19 == 3u32;
					}
					let mut t17: bool = t16;
					if t17 {
						t17 = x21;
					}
					if t17 {
						(x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(6u32);
					}
				}
				let t18 = x18;
				x18 = x18.wrapping_add(1u32);
			}
		}
		x22 = splat64(0u64);
		x23 = 0u32;
		't19: loop {
			if !(x23 < 8u32) { break; }
			't20: {
				x24 = 0u32;
				x25 = 0u32;
				x26 = 0u32;
				't21: loop {
					if !(x26 < x15) { break; }
					't22: {
						let t23 = i8cede7595aeba7d7(l, lid0, live, x11, x12, x26, x13, x14);
						if ((t23) != (x23)) {
							break 't22;
						}
						x27 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x26).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
						let t24 = i4de9470dc72e4c0a(l, lid0, live, x27);
						let t25: u32;
						if t24 {
							t25 = 1u32;
						} else {
							t25 = 0u32;
						}
						let t26 = i0592d0bdf8f5b70c(l, lid0, live, x27);
						let t27: u32;
						if t26 {
							t27 = 1u32;
						} else {
							t27 = 0u32;
						}
						x24 = x24.wrapping_add(t25.wrapping_add(t27));
						let t28 = i0592d0bdf8f5b70c(l, lid0, live, x27);
						if t28 {
							let t29 = x25;
							x25 = x25.wrapping_add(1u32);
						}
					}
					let t30 = x26;
					x26 = x26.wrapping_add(1u32);
				}
				if ((x14) == (4u32)) {
					(x12.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x23)) as u64) as usize) as *mut u32).write_unaligned(x25);
				}
				if ((x24) == (0u32)) {
					break 't20;
				}
				let t31: u32 = (arg1.wrapping_add((2u32.wrapping_add(x23) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t32 = if760e5411abc21d8(l, lid0, live, arg0, t31);
				x28 = i365322609480ee58(l, lid0, live, t32, x24);
				let t33 = splat(4294967295u32);
				let t34 = ceq_r(x28, t33);
				let mut t35 = Z2;
				let t36 = live & t34;
				let t37 = live & !t34;
				{
					let t38 = splat(268435455u32);
					t35 = bsl_r(t36, t38, t35);
				}
				{
					t35 = bsl_r(t37, x28, t35);
				}
				x29 = t35;
				x30 = 0u32;
				't39: loop {
					if !(x30 < 2u32) { break; }
					x31 = 0u32;
					't40: loop {
						if !(x31 < x15) { break; }
						't41: {
							let t42 = i8cede7595aeba7d7(l, lid0, live, x11, x12, x31, x13, x14);
							if ((t42) != (x23)) {
								break 't41;
							}
							x32 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
							x33 = i4de9470dc72e4c0a(l, lid0, live, x32);
							x34 = i0592d0bdf8f5b70c(l, lid0, live, x32);
							let t43: i32;
							if ((x30) != (0u32)) {
								t43 = (!x34) as i32;
							} else {
								t43 = (!x33) as i32;
							}
							if ((t43) != 0) {
								break 't41;
							}
							let mut t44: bool = x30 != 0u32;
							if t44 {
								t44 = x33;
							}
							if t44 {
								let t45 = bits(&live);
								if t45 != 0 {
								    let j = 31 - t45.leading_zeros() as usize;
								    (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(6u32))) as u64) as usize) as *mut u32).write_unaligned(words2(x29)[j]);
								}
							} else {
								let t46 = bits(&live);
								if t46 != 0 {
								    let j = 31 - t46.leading_zeros() as usize;
								    (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(3u32))) as u64) as usize) as *mut u32).write_unaligned(words2(x29)[j]);
								}
							}
							let t47 = splat(268435455u32);
							let t48 = cne_r(x29, t47);
							let t49 = live & t48;
							{
								let t50 = x29;
								x29 = x29 - t49;
								let t51 = x22 + splat64(1u64);
								let t52 = x22;
								x22 = bsl_w(t49, t51, x22);
							}
						}
						let t53 = x31;
						x31 = x31.wrapping_add(1u32);
					}
					let t54 = x30;
					x30 = x30.wrapping_add(1u32);
				}
			}
			let t55 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t56 = splat64((x12.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
		let t57 = words4(t56);
		let t58 = bits(&live);
		if t58 != 0 { let j = 31 - t58.leading_zeros() as usize; (x12.wrapping_add(344usize) as *mut u64).write_unaligned((t57[8 + j] as u64) << 32 | t57[j] as u64); }
	}
}

/// `refused`.
#[inline]
pub(super) unsafe fn i736016fbe3cc6873(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `wn_heap`.
pub(super) unsafe fn i73a7a1d54d197ea5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> [[u8; 8]; 8] {
	let [mut x3_0, mut x3_4] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	let t0 = i100028daf032426a(l, lid0, live, x0, 36u32);
	let t1 = splat(8u32);
	let t2 = x1 + t1;
	let t3 = i100028daf032426a(l, lid0, live, x0, 0u32);
	let t4 = splat(8u32.wrapping_mul(t3));
	let t5 = t2 + t4;
	let t6 = splat(12u32);
	let t7 = t5 + t6;
	let t8 = ix_on(live, t7);
	let t9 = ld_u32(x0 as *const u8, t8, 1);
	let t10 = splat(384u32.wrapping_add(t0));
	x3_0 = t10 + t9;
	x3_4 = x2;
	let mut t11 = [[0u8; 8]; 8];
	let t12 = words2(x3_0);
	let t13 = words2(x3_4);
	for j in 0..8 { (t11[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t12[j]); (t11[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t13[j]); }
	for j in 0..8 { { res[j] = (((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `k0_total`.
#[inline]
pub(super) unsafe fn i73aee4535311dec9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `span_len`.
#[inline]
pub(super) unsafe fn i73dce52077d13813(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_of`.
pub(super) unsafe fn i73e42819266dde6d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 80] {
	let mut x3 = [0u8; 80];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	x2 = if760e5411abc21d8(l, lid0, live, x0, x1);
	let t0 = id5db5c6602de181a(l, lid0, live, x0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(t0);
	let t1 = idd17666eae9f8eed(l, lid0, live, x2);
	if t1 {
		((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0);
		((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2);
		let t2 = ia1d39e564367d042(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t2);
		let t3 = i66b3d4aeaecfe11a(l, lid0, live, x0, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t3);
		let t4 = ib982d6185cf64269(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned().wrapping_add(t4));
		((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(344usize).wrapping_add(48usize));
		((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
		((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
		return res;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0);
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize));
	let t5 = i155e2e3d3c310fd2(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t5);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let mut t6: bool = ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32;
	if t6 {
		t6 = (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64;
	}
	let t7: *const u8;
	if t6 {
		t7 = x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize);
	} else {
		t7 = 0u64 as u64 as usize as *const u8;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(t7);
	let t8 = i6660b36bab760404(l, lid0, live, x2);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(t8);
	let t9: u32;
	if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t9 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t9 = 4294967295u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(432usize).wrapping_add(48usize));
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `k0_relation`.
pub(super) unsafe fn i73fa7489af46464e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: &mut R<4>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i52a52a764aff6ca5(l, lid0, live, t5, x1, 7u32);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x4, t6);
	let t8 = live & t7;
	if any(&t8) {
		let mut t9 = t8;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t9, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t10 = splat(3u32);
			res = bsl_r(t9, t10, res);
			live = live & !t9;
			t9 = t9 & live;
			if any(&t9) {
				let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t9 = t9 & t11;
			}
			if !any(&t9) { break; }
		}
	}
	if any(&live) {
		let t12: R<4>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words2(x4);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[8 + j] = (t18 >> 32) as u32;
			}
			t12 = regs4(t15);
		} else {
			let t19: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
			let t20: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
			let t21 = cat_w(lo(t19), lo(t20));
			let t22 = splat64(x0b as usize as u64) + t21;
			let t23 = cat_w(lo(t22), hi(t22));
			t12 = i1191676f798a88c6(l, lid0, live, t23, x4);
		}
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t12, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `po_group_walk`.
pub(super) unsafe fn i73ff8a58d28dc679(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<4>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x10: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x5, mut x6, mut x11, mut x12, mut x13, mut x14, mut x17, mut x18, mut x19, mut x20] = [Z2; 10];
	let [mut x7, mut x8, mut x9, mut x16, mut x21, mut x22, mut x23, mut x24] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = i56fe35dc4b42b2c4(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = Z2;
	x6 = t0;
	let t1 = i91cd347af45b5957(l, lid0, live, x0, x1b, x1i, x2);
	let t2 = live & t1;
	{
		let t3 = splat64(18446744073709551615u64);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4: R<2> = lo(x2);
		let t5 = shlv64(splat64(1u64), t4);
		x7 = x3 | t5;
		x8 = x4;
		let t6 = splat64(0u64);
		x9 = t6;
		x10 = 0u32;
		let mut t7 = live;
		loop {
			let t8 = iota(x1i);
			let t9 = ix_on(t7, t8);
			let t10 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t9, 128);
			let t11 = splat(x10);
			let t12 = clt_r(t11, t10);
			t7 = t7 & t12;
			if !any(&t7) { break; }
			let mut t13 = Z2;
			let t14 = splat(4294967295u32);
			x11 = t14;
			x12 = t14;
			x13 = t0;
			x14 = t0;
			let t15 = splat(x10);
			let t16 = ceq_r(t15, x2);
			let t17 = shr64(x3, (x10 as u64) as u32);
			let t18 = splat(1u32);
			let t19 = lo(t17) & t18;
			let t20 = ne64(cat_w(t19, Z2), splat64(0u64));
			let t21 = t16 | t20;
			let t22 = t7 & !t21;
			let mut t23: R<2> = t21;
			if any(&t22) {
				let t24 = splat(x10);
				let t25 = i3979a973b564007c(l, lid0, t22, x0, x1b, x1i, t24);
				let t26 = !t25;
				t23 = bsl_r(t22, t26, t23);
			}
			let t27 = t7 & !t23;
			let mut t28: R<2> = t23;
			if any(&t27) {
				let t29 = splat(x10);
				let t30 = i91cd347af45b5957(l, lid0, t27, x0, x1b, x1i, t29);
				t28 = bsl_r(t27, t30, t28);
			}
			let t31 = t7 & !t28;
			let mut t32: R<2> = t28;
			if any(&t31) {
				let t33 = splat(x10);
				let t34 = ib036520a2234e830(l, lid0, t31, x0, x1b, x1i, t33, &mut x11, &mut x12);
				let t35 = ceq_r(t34, t14);
				t32 = bsl_r(t31, t35, t32);
			}
			let t36 = t7 & t32;
			if any(&t36) {
				t13 = t13 | t36;
			}
			let t37: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t13[r])));
			if any(&t37) {
				let t38 = splat(x10);
				let t39 = i40e9a731118790d4(l, lid0, t37, x0, x1b, x1i, t38, x7, &mut x13);
				let t40 = ceq_r(x13, t0);
				let t41 = t37 & t40;
				if any(&t41) {
					t13 = t13 | t41;
				}
				let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t37[r], live[r]), t13[r])));
				if any(&t42) {
					x15 = 0u32;
					let mut t43 = t42;
					loop {
						let t44 = splat(x15);
						let t45 = clt_r(t44, x5);
						t43 = t43 & t45;
						if !any(&t43) { break; }
						x16 = splat64(0i64 as u64);
						let t46 = i091df44beb712229(l, lid0, t43, x0, x1b, x1i, x2, x15, &mut x16);
						let t47 = ceq_r(t46, t18);
						let t48 = t43 & t47;
						let mut t49: R<2> = t47;
						if any(&t48) {
							let t50 = i294cdbfe190b890a(l, lid0, t48, x0, x1b, x1i, x16, x3);
							let t51 = !t50;
							t49 = bsl_r(t48, t51, t49);
						}
						let t52 = t43 & t49;
						let mut t53: R<2> = t49;
						if any(&t52) {
							let t54 = ia8c728e64ebe2f0b(l, lid0, t52, x0, x1b, x1i, x10, x16);
							let t55 = !t54;
							t53 = bsl_r(t52, t55, t53);
						}
						let t56 = t43 & t53;
						{
							x14 = bsl_r(t56, t18, x14);
						}
						let t57 = t43 & live;
						let t58 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t59 = cne_r(x14, t0);
					let t60 = t42 & t59;
					if any(&t60) {
						t13 = t13 | t60;
					}
					let t61: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t13[r])));
					if any(&t61) {
						let t62 = cne_r(x12, t14);
						let mut t63 = Z2;
						let t64 = t61 & t62;
						let t65 = t61 & !t62;
						{
							t63 = bsl_r(t64, x12, t63);
						}
						{
							t63 = bsl_r(t65, x11, t63);
						}
						x17 = t63;
						let t66 = ceq_r(x17, t14);
						let t67 = t61 & t66;
						if any(&t67) {
							t13 = t13 | t67;
						}
						let t68: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t61[r], live[r]), t13[r])));
						if any(&t68) {
							let t69 = splat(x10);
							x18 = i40e9a731118790d4(l, lid0, t68, x0, x1b, x1i, t69, x3, &mut x13);
							let t70 = ceq_r(x18, t0);
							let t71 = t68 & t70;
							if any(&t71) {
								t13 = t13 | t71;
							}
							let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t68[r], live[r]), t13[r])));
							if any(&t72) {
								x19 = t0;
								x20 = t0;
								x21 = t6;
								let t73 = splat(x10);
								let t74 = i56fe35dc4b42b2c4(l, lid0, t72, x0, x1b, x1i, t73);
								x22 = ic6fe18415dee801c(l, lid0, t72, t74, x18, &mut x19);
								x23 = ib340fd9fe66808b6(l, lid0, t72, a0, x17, x22, x19, &mut x21);
								let t75: R<4>;
								let t76 = bits(&t72);
								if t76.count_ones() <= 2 {
									let t77 = words2(x17);
									let mut t78 = [0u32; 16];
									let mut t79 = t76;
									while t79 != 0 {
										let j = t79.trailing_zeros() as usize;
										t79 &= t79 - 1;
										let t80 = id2b0f0572c80bbc6(l, lid0, splat(u32::MAX), a0, t77[j], 0u64, 0u32);
										t78[j] = vgetq_lane_u32::<0>(t80[0]);
										t78[8 + j] = vgetq_lane_u32::<0>(t80[2]);
									}
									t75 = regs4(t78);
								} else {
									t75 = i977548d325894b7d(l, lid0, t72, a0, x17, t6, t0);
								}
								let t81 = splat(x10);
								x24 = ia24cf88ed2b3d08c(l, lid0, t72, x0, x1b, x1i, t81, x17, x18, t75, &mut x20);
								let t82 = lt64(x24, x8);
								let t83 = t72 & t82;
								{
									x8 = bsl_w(t83, x24, x8);
								}
								let t84: R<4>;
								let t85 = bits(&t72);
								if t85.count_ones() <= 2 {
									let t86 = words4(x9);
									let t87 = words4(x23);
									let mut t88 = [0u32; 16];
									let mut t89 = t85;
									while t89 != 0 {
										let j = t89.trailing_zeros() as usize;
										t89 &= t89 - 1;
										let t90 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t86[8 + j] as u64) << 32 | t86[j] as u64, (t87[8 + j] as u64) << 32 | t87[j] as u64);
										let t91: u64 = t90;
										t88[j] = t91 as u32;
										t88[8 + j] = (t91 >> 32) as u32;
									}
									t84 = regs4(t88);
								} else {
									t84 = i439aef31cc1a78b9(l, lid0, t72, x9, x23);
								}
								x9 = bsl_w(t72, t84, x9);
								x6 = bsl_r(t72, t18, x6);
							}
						}
					}
				}
			}
			let t92 = t7 & live;
			let t93 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t94 = cne_r(x6, t0);
		let mut t95 = Z4;
		let t96 = live & t94;
		let t97 = live & !t94;
		if any(&t96) {
			let t98: R<4>;
			let t99 = bits(&t96);
			if t99.count_ones() <= 2 {
				let t100 = words4(x9);
				let mut t101 = [0u32; 16];
				let mut t102 = t99;
				while t102 != 0 {
					let j = t102.trailing_zeros() as usize;
					t102 &= t102 - 1;
					let t103 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t100[8 + j] as u64) << 32 | t100[j] as u64, 65536u64);
					let t104: u64 = t103;
					t101[j] = t104 as u32;
					t101[8 + j] = (t104 >> 32) as u32;
				}
				t98 = regs4(t101);
			} else {
				let t105 = splat64(65536u64);
				t98 = ifa48334e9f5ddb03(l, lid0, t96, x9, t105);
			}
			let t106: R<4>;
			let t107 = bits(&t96);
			if t107.count_ones() <= 2 {
				let t108 = words4(x8);
				let t109 = words4(t98);
				let mut t110 = [0u32; 16];
				let mut t111 = t107;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t108[8 + j] as u64) << 32 | t108[j] as u64, (t109[8 + j] as u64) << 32 | t109[j] as u64);
					let t113: u64 = t112;
					t110[j] = t113 as u32;
					t110[8 + j] = (t113 >> 32) as u32;
				}
				t106 = regs4(t110);
			} else {
				t106 = i439aef31cc1a78b9(l, lid0, t96, x8, t98);
			}
			t95 = bsl_w(t96, t106, t95);
		}
		{
			let t114 = splat64(18446744073709551615u64);
			t95 = bsl_w(t97, t114, t95);
		}
		res = bsl_w(live, t95, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i7403ab9df5a606ff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut live = k;
	let mut res = Z4;
	x4 = i05d8562f3c727123(l, lid0, live, x0, x1, x2);
	x5 = iaeda6d3dce6dac8f(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), x3.wrapping_shr(10u32 as u32));
	x6 = i994290b359c24673(l, lid0, live, x4);
	let t0 = id24ad362ddeee67f(l, lid0, live, x0, x1, x5, (x3 & 1023u32).wrapping_mul(x4), 8u32);
	x7 = t0 & x6;
	let t1: R<4>;
	if ((x7) == (x6)) {
		let t2: R<4>;
		let t3 = bits(&live);
		let mut t4 = [0u32; 16];
		let mut t5 = t3;
		while t5 != 0 {
			let j = t5.trailing_zeros() as usize;
			t5 &= t5 - 1;
			let t6 = i9ffe2023ea0d1fe7(l, lid0, x0, x1, x2.wrapping_add(1u32), x3);
			let t7: u64 = t6;
			t4[j] = t7 as u32;
			t4[8 + j] = (t7 >> 32) as u32;
		}
		t2 = regs4(t4);
		t1 = t2;
	} else {
		t1 = splat64(x7);
	}
	res = t1;
	return res;
}

/// `docs_of_docs_of_items_inner`.
pub(super) unsafe fn i740c5120214a7304(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if71d5b67cf53d272(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if71d5b67cf53d272(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_is_statement`.
pub(super) unsafe fn i741d2d3e57ad0b95(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z2;
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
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
				let t9 = ib8e24ae35c41914d(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1.wrapping_add(j as u32));
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t5 = regs2(t7);
		} else {
			let t10 = splat64((x0.wrapping_add(8usize) as *const *const u8).read_unaligned() as usize as u64);
			let t11 = splat64(x0.wrapping_add(40usize) as usize as u64);
			t5 = i1c8cc5d5b29e0c7f(l, lid0, t3, t10, t11, t0);
		}
		let t12 = ceq_r(t5, t1);
		t4 = bsl_r(t3, t12, t4);
	}
	let t13 = live & t4;
	let mut t14: R<2> = t4;
	if any(&t13) {
		let t15: R<2>;
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let mut t17 = [0u32; 8];
			let mut t18 = t16;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = ide0b91f5240ed81a(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(j as u32));
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
			}
			t15 = regs2(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			t15 = i2ec516cdbf5d05e8(l, lid0, t13, t20, t0);
		}
		t14 = bsl_r(t13, t15, t14);
	}
	res = t14;
	return res;
}

/// `probe_outside`.
pub(super) unsafe fn i74427ceadd78a169(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, live);
		x3 = i7a129ee4ae12ad9c(l, lid0, live, x1b, x1i, x2, t7);
		let t8 = x0 + splat64(192u64);
		let t9 = lda_u64(t8, live);
		let t10 = lt64s(x3, t9);
		let t11 = x0 + splat64(200u64);
		let t12 = lda_u64(t11, live);
		let t13 = lt64s(t12, x3);
		let t14 = t10 | t13;
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `wv_xhash`.
pub(super) unsafe fn i7450a1865d6ff55d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>) -> R<2> {
	let mut x12: u32 = 0;
	let mut x11 = Z2;
	let mut x13 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2654435769u32);
	x11 = t0 ^ x10;
	x12 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x12);
		let t3 = clt_r(t2, x9);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = splat(x12);
		x13 = ied32fd544835ed36(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t4);
		let t5: R<2> = lo(x13);
		let t6 = x11 ^ t5;
		let t7 = splat(2246822519u32);
		let t8 = t6 * t7;
		x11 = bsl_r(t1, t8, x11);
		let t9 = shr64(x13, 32u64 as u32);
		let t10: R<2> = lo(t9);
		let t11 = x11 ^ t10;
		let t12 = splat(3266489917u32);
		let t13 = t11 * t12;
		x11 = bsl_r(t1, t13, x11);
		let t14 = t1 & live;
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x11[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x11 ^ t16;
	return res;
}

/// `wv_xtrace`.
pub(super) unsafe fn i747290733defbde3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 9];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = x1 & t0;
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x3 = t1 & t0;
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t3 = t2 & t0;
	let t4 = splat(253u32);
	let t5 = ceq_r(t3, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = iota(x0i);
		let t8 = ix_on(t6, t7);
		let t9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(24u64 as usize) as *const u8, t8, 144);
		let t10 = ix_on(t6, t7);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 144);
		let t12 = ix_on(t6, t7);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 144);
		let t14 = ix_on(t6, t7);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 144);
		let t16 = splat(4u32);
		let t17 = t16 + x2;
		let t18: R<2>;
		let t19 = bits(&t6);
		if t19.count_ones() <= 2 {
			let t20 = words4(t13);
			let t21 = words2(t15);
			let t22 = words2(t17);
			let mut t23 = [0u32; 8];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j]);
				t23[j] = t25;
			}
			t18 = regs2(t23);
		} else {
			t18 = i3440cf059c1b5924(l, lid0, t6, t13, t15, t17);
		}
		let t26: R<2> = lo(t18);
		let t27 = t11 + cat_w(t26, Z2);
		let t28 = lda_u32(t27, t6);
		let t29: R<4>;
		let t30 = bits(&t6);
		if t30.count_ones() <= 2 {
			let t31 = words4(t9);
			let t32 = words2(t28);
			let mut t33 = [0u32; 16];
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = ida16f58f53057246(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
				let t36: u64 = t35 as u64;
				t33[j] = t36 as u32;
				t33[8 + j] = (t36 >> 32) as u32;
			}
			t29 = regs4(t33);
		} else {
			t29 = i57c85fee6628e56a(l, lid0, t6, t9, t28);
		}
		res = bsl_w(t6, t29, res);
		live = live & !t6;
	}
	if any(&live) {
		let t37: R<2> = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
		let t38 = t37 & t0;
		let t39 = splat(252u32);
		let t40 = ceq_r(t38, t39);
		let t41 = live & t40;
		if any(&t41) {
			let t42 = iota(x0i);
			let t43 = ix_on(t41, t42);
			let t44 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t43, 144);
			let t45 = ix_on(t41, t42);
			let t46 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t45, 144);
			let t47 = ix_on(t41, t42);
			let t48 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t47, 144);
			let t49 = splat(4u32);
			let t50 = t49 + x2;
			let t51: R<2>;
			let t52 = bits(&t41);
			if t52.count_ones() <= 2 {
				let t53 = words4(t46);
				let t54 = words2(t48);
				let t55 = words2(t50);
				let mut t56 = [0u32; 8];
				let mut t57 = t52;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], t55[j]);
					t56[j] = t58;
				}
				t51 = regs2(t56);
			} else {
				t51 = i3440cf059c1b5924(l, lid0, t41, t46, t48, t50);
			}
			let t59: R<2> = lo(t51);
			let t60 = t44 + cat_w(t59, Z2);
			let t61 = lda_u32(t60, t41);
			let t62 = cat_w(lo(t61), Z2);
			res = bsl_w(t41, t62, res);
			live = live & !t41;
		}
		if any(&live) {
			let t63 = iota(x0i);
			let t64 = ix_on(live, t63);
			let t65 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t64, 144);
			let t66 = ix_on(live, t63);
			let t67 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t66, 144);
			let t68 = ix_on(live, t63);
			let t69 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t68, 144);
			let t70 = ix_on(live, t63);
			let t71 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t70, 144);
			let t72: R<2>;
			let t73 = bits(&live);
			if t73.count_ones() <= 2 {
				let t74 = words4(t69);
				let t75 = words2(t71);
				let mut t76 = [0u32; 8];
				let mut t77 = t73;
				while t77 != 0 {
					let j = t77.trailing_zeros() as usize;
					t77 &= t77 - 1;
					let t78 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, t75[j], 0u32);
					t76[j] = t78;
				}
				t72 = regs2(t76);
			} else {
				let t79 = Z2;
				t72 = i3440cf059c1b5924(l, lid0, live, t69, t71, t79);
			}
			let t80: R<2> = lo(t72);
			let t81 = t67 + cat_w(t80, Z2);
			let t82 = lda_u32(t81, live);
			let t83: R<2>;
			let t84 = bits(&live);
			if t84.count_ones() <= 2 {
				let t85 = words4(t65);
				let t86 = words2(t82);
				let t87 = words2(x2);
				let mut t88 = [0u32; 8];
				let mut t89 = t84;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90 = idda477fe00a1b0cf(l, lid0, splat(u32::MAX), ((t85[8 + j] as u64) << 32 | t85[j] as u64) as usize as *const u8, t86[j], t87[j]);
					t88[j] = t90;
				}
				t83 = regs2(t88);
			} else {
				t83 = ic49eb2124985899e(l, lid0, live, t65, t82, x2);
			}
			x4 = t83;
			let t91 = ix_on(live, t63);
			let t92 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t91, 144);
			let t93 = ix_on(live, t63);
			let t94 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t93, 144);
			let t95: R<2>;
			let t96 = bits(&live);
			if t96.count_ones() <= 2 {
				let t97 = words4(t94);
				let t98 = words2(x4);
				let mut t99 = [0u32; 8];
				let mut t100 = t96;
				while t100 != 0 {
					let j = t100.trailing_zeros() as usize;
					t100 &= t100 - 1;
					let t101 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), ((t97[8 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j]);
					t99[j] = t101;
				}
				t95 = regs2(t99);
			} else {
				t95 = id903ea0259d66032(l, lid0, live, t94, x4);
			}
			let t102: R<2>;
			let t103 = bits(&live);
			if t103.count_ones() <= 2 {
				let t104 = words4(t92);
				let t105 = words2(t95);
				let mut t106 = [0u32; 8];
				let mut t107 = t103;
				while t107 != 0 {
					let j = t107.trailing_zeros() as usize;
					t107 &= t107 - 1;
					let t108 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), ((t104[8 + j] as u64) << 32 | t104[j] as u64) as usize as *const u8, t105[j]);
					t106[j] = vgetq_lane_u32::<0>(t108[0]);
				}
				t102 = regs2(t106);
			} else {
				t102 = i1a46d011370c78c3(l, lid0, live, t92, t95);
			}
			x5 = t102;
			let t109 = ix_on(live, t63);
			let t110 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t109, 144);
			let t111: R<2>;
			let t112 = bits(&live);
			if t112.count_ones() <= 2 {
				let t113 = words4(t110);
				let t114 = words2(x4);
				let mut t115 = [0u32; 8];
				let mut t116 = t112;
				while t116 != 0 {
					let j = t116.trailing_zeros() as usize;
					t116 &= t116 - 1;
					let t117 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t113[8 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8, t114[j]);
					t115[j] = t117;
				}
				t111 = regs2(t115);
			} else {
				t111 = i781c451ddbdf025e(l, lid0, live, t110, x4);
			}
			let t118 = splat(2u32);
			let t119 = ceq_r(t111, t118);
			let mut t120 = Z2;
			let t121 = live & t119;
			let t122 = live & !t119;
			if any(&t121) {
				let t123 = ix_on(t121, t63);
				let t124 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t123, 144);
				let t125: R<2>;
				let t126 = bits(&t121);
				if t126.count_ones() <= 2 {
					let t127 = words4(t124);
					let t128 = words2(x5);
					let mut t129 = [0u32; 8];
					let mut t130 = t126;
					while t130 != 0 {
						let j = t130.trailing_zeros() as usize;
						t130 &= t130 - 1;
						let t131: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t132 = i32782b651db07a7e(l, lid0, splat(u32::MAX), ((t127[8 + j] as u64) << 32 | t127[j] as u64) as usize as *const u8, t131, t128[j]);
						t129[j] = t132;
					}
					t125 = regs2(t129);
				} else {
					t125 = i8ccf176cc15ae152(l, lid0, t121, t124, x0b.wrapping_add(40u64 as usize), x0i, x5);
				}
				t120 = bsl_r(t121, t125, t120);
			}
			{
				let t133 = splat(4294967295u32);
				t120 = bsl_r(t122, t133, t120);
			}
			x6 = t120;
			let t134 = splat(4294967295u32);
			let t135 = cne_r(x6, t134);
			let t136 = live & t135;
			if any(&t136) {
				let t137 = ix_on(t136, t63);
				let t138 = ld_u64(x0b as *const u8, t137, 144);
				let t139: R<4>;
				let t140 = bits(&t136);
				if t140.count_ones() <= 2 {
					let t141 = words4(t138);
					let t142 = words2(x6);
					let mut t143 = [0u32; 16];
					let mut t144 = t140;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t146 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t141[8 + j] as u64) << 32 | t141[j] as u64) as usize as *const u8, t145, t142[j]);
						let t147: u64 = t146 as usize as u64;
						t143[j] = t147 as u32;
						t143[8 + j] = (t147 >> 32) as u32;
					}
					t139 = regs4(t143);
				} else {
					t139 = i9931b0c52996f4ab(l, lid0, t136, t138, x0b.wrapping_add(40u64 as usize), x0i, x6);
				}
				let t148 = ix_on(t136, t63);
				let t149 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t148, 144);
				let t150 = ix_on(t136, t63);
				let t151 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t150, 144);
				let t152 = ix_on(t136, t63);
				let t153 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t152, 144);
				let t154 = splat(4u32);
				let t155 = t154 + x2;
				let t156: R<2>;
				let t157 = bits(&t136);
				if t157.count_ones() <= 2 {
					let t158 = words4(t151);
					let t159 = words2(t153);
					let t160 = words2(t155);
					let mut t161 = [0u32; 8];
					let mut t162 = t157;
					while t162 != 0 {
						let j = t162.trailing_zeros() as usize;
						t162 &= t162 - 1;
						let t163 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t158[8 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t159[j], t160[j]);
						t161[j] = t163;
					}
					t156 = regs2(t161);
				} else {
					t156 = i3440cf059c1b5924(l, lid0, t136, t151, t153, t155);
				}
				let t164: R<2> = lo(t156);
				let t165 = t149 + cat_w(t164, Z2);
				let t166 = lda_u32(t165, t136);
				let t167: R<4>;
				let t168 = bits(&t136);
				if t168.count_ones() <= 2 {
					let t169 = words4(t139);
					let t170 = words2(t166);
					let t171 = words2(x3);
					let mut t172 = [0u32; 16];
					let mut t173 = t168;
					while t173 != 0 {
						let j = t173.trailing_zeros() as usize;
						t173 &= t173 - 1;
						let t174 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t169[8 + j] as u64) << 32 | t169[j] as u64) as usize as *const u8, t170[j], t171[j]);
						let t175: u64 = t174 as u64;
						t172[j] = t175 as u32;
						t172[8 + j] = (t175 >> 32) as u32;
					}
					t167 = regs4(t172);
				} else {
					t167 = i1c5ec8f209decd30(l, lid0, t136, t139, t166, x3);
				}
				res = bsl_w(t136, t167, res);
				live = live & !t136;
			}
			if any(&live) {
				let t176 = ix_on(live, t63);
				let t177 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t176, 144);
				let t178 = ix_on(live, t63);
				let t179 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t178, 144);
				let t180 = ix_on(live, t63);
				let t181 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t180, 144);
				let t182: R<2>;
				let t183 = bits(&live);
				if t183.count_ones() <= 2 {
					let t184 = words4(t179);
					let t185 = words2(t181);
					let mut t186 = [0u32; 8];
					let mut t187 = t183;
					while t187 != 0 {
						let j = t187.trailing_zeros() as usize;
						t187 &= t187 - 1;
						let t188 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t184[8 + j] as u64) << 32 | t184[j] as u64) as usize as *const u8, t185[j], 2u32);
						t186[j] = t188;
					}
					t182 = regs2(t186);
				} else {
					t182 = i3440cf059c1b5924(l, lid0, live, t179, t181, t118);
				}
				let t189: R<2> = lo(t182);
				let t190 = t177 + cat_w(t189, Z2);
				x7 = lda_u32(t190, live);
				let t191 = ix_on(live, t63);
				let t192 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t191, 144);
				let t193: R<2>;
				let t194 = bits(&live);
				if t194.count_ones() <= 2 {
					let t195 = words4(t192);
					let t196 = words2(x4);
					let mut t197 = [0u32; 8];
					let mut t198 = t194;
					while t198 != 0 {
						let j = t198.trailing_zeros() as usize;
						t198 &= t198 - 1;
						let t199 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t195[8 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8, t196[j]);
						t197[j] = t199;
					}
					t193 = regs2(t197);
				} else {
					t193 = i781c451ddbdf025e(l, lid0, live, t192, x4);
				}
				let t200 = ceq_r(t193, t118);
				let t201 = live & t200;
				let mut t202: R<2> = t200;
				if any(&t201) {
					let t203 = ix_on(t201, t63);
					let t204 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t203, 144);
					let t205: R<2>;
					let t206 = bits(&t201);
					if t206.count_ones() <= 2 {
						let t207 = words4(t204);
						let t208 = words2(x4);
						let mut t209 = [0u32; 8];
						let mut t210 = t206;
						while t210 != 0 {
							let j = t210.trailing_zeros() as usize;
							t210 &= t210 - 1;
							let t211 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t207[8 + j] as u64) << 32 | t207[j] as u64) as usize as *const u8, t208[j]);
							t209[j] = if t211 { u32::MAX } else { 0 };
						}
						t205 = regs2(t209);
					} else {
						t205 = i263e13c2604cb973(l, lid0, t201, t204, x4);
					}
					t202 = bsl_r(t201, t205, t202);
				}
				let t212 = live & t202;
				{
					let t213: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[r])))));
					x7 = bsl_r(t212, t213, x7);
				}
				let t214 = ix_on(live, t63);
				let t215 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t214, 144);
				let t216 = ix_on(live, t63);
				let t217 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t216, 144);
				let t218 = ix_on(live, t63);
				let t219 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t218, 144);
				let t220 = splat(4u32);
				let t221 = t220 + x2;
				let t222: R<2>;
				let t223 = bits(&live);
				if t223.count_ones() <= 2 {
					let t224 = words4(t217);
					let t225 = words2(t219);
					let t226 = words2(t221);
					let mut t227 = [0u32; 8];
					let mut t228 = t223;
					while t228 != 0 {
						let j = t228.trailing_zeros() as usize;
						t228 &= t228 - 1;
						let t229 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t224[8 + j] as u64) << 32 | t224[j] as u64) as usize as *const u8, t225[j], t226[j]);
						t227[j] = t229;
					}
					t222 = regs2(t227);
				} else {
					t222 = i3440cf059c1b5924(l, lid0, live, t217, t219, t221);
				}
				let t230: R<2> = lo(t222);
				let t231 = t215 + cat_w(t230, Z2);
				x8 = lda_u32(t231, live);
				let t232 = ix_on(live, t63);
				let t233 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t232, 144);
				let t234: R<2>;
				let t235 = bits(&live);
				if t235.count_ones() <= 2 {
					let t236 = words4(t233);
					let t237 = words2(x5);
					let mut t238 = [0u32; 8];
					let mut t239 = t235;
					while t239 != 0 {
						let j = t239.trailing_zeros() as usize;
						t239 &= t239 - 1;
						let t240: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t241 = i71722801c4105559(l, lid0, splat(u32::MAX), ((t236[8 + j] as u64) << 32 | t236[j] as u64) as usize as *const u8, t240, t237[j]);
						t238[j] = t241;
					}
					t234 = regs2(t238);
				} else {
					t234 = i3c51d53918095f19(l, lid0, live, t233, x0b.wrapping_add(40u64 as usize), x0i, x5);
				}
				x9 = t234;
				let t242 = splat(2147483648u32);
				let t243 = x8 & t242;
				let t244 = Z2;
				let t245 = cne_r(t243, t244);
				let t246 = cne_r(x9, t134);
				let t247 = t245 & t246;
				let t248 = live & t247;
				if any(&t248) {
					let t249 = ix_on(t248, t63);
					let t250 = ld_u64(x0b as *const u8, t249, 144);
					let t251: R<4>;
					let t252 = bits(&t248);
					if t252.count_ones() <= 2 {
						let t253 = words4(t250);
						let t254 = words2(x9);
						let t255 = words2(x8);
						let t256 = words2(x3);
						let mut t257 = [0u32; 16];
						let mut t258 = t252;
						while t258 != 0 {
							let j = t258.trailing_zeros() as usize;
							t258 &= t258 - 1;
							let t259: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t260 = i7e4fbc0894b0a7a0(l, lid0, splat(u32::MAX), ((t253[8 + j] as u64) << 32 | t253[j] as u64) as usize as *const u8, t259, t254[j], t255[j], t256[j]);
							let t261: u64 = t260 as u64;
							t257[j] = t261 as u32;
							t257[8 + j] = (t261 >> 32) as u32;
						}
						t251 = regs4(t257);
					} else {
						t251 = icba0fc1df518e186(l, lid0, t248, t250, x0b.wrapping_add(40u64 as usize), x0i, x9, x8, x3);
					}
					res = bsl_w(t248, t251, res);
					live = live & !t248;
				}
				if any(&live) {
					let t262 = ix_on(live, t63);
					let t263 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t262, 144);
					let t264 = splat(12u32);
					let t265 = x4 + t264;
					let t266: R<2> = lo(t265);
					let t267 = t263 + cat_w(t266, Z2);
					let t268 = lda_u32(t267, live);
					let t269 = splat(536870912u32);
					let t270 = t268 & t269;
					let t271 = cne_r(t270, t244);
					let t272 = splat(1073741824u32);
					let t273 = x8 & t272;
					let t274 = cne_r(t273, t244);
					let t275 = t271 & t274;
					let t276 = live & t275;
					if any(&t276) {
						let t277 = ix_on(t276, t63);
						let t278 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t277, 144);
						let t279: R<2>;
						let t280 = bits(&t276);
						if t280.count_ones() <= 2 {
							let t281 = words4(t278);
							let t282 = words2(x4);
							let mut t283 = [0u32; 8];
							let mut t284 = t280;
							while t284 != 0 {
								let j = t284.trailing_zeros() as usize;
								t284 &= t284 - 1;
								let t285 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t281[8 + j] as u64) << 32 | t281[j] as u64) as usize as *const u8, t282[j]);
								t283[j] = t285;
							}
							t279 = regs2(t283);
						} else {
							t279 = icbe997ebadc373c4(l, lid0, t276, t278, x4);
						}
						let t286 = splat(1u32);
						let t287 = t279 - t286;
						let t288 = ceq_r(x3, t287);
						let t289 = splat(2147483647u32);
						let t290 = ceq_r(x8, t289);
						let t291 = t288 | t290;
						let t292 = t276 & t291;
						{
							let t293 = splat64(0i64 as u64);
							res = bsl_w(t292, t293, res);
							live = live & !t292;
						}
						let t294 = t276 & live;
						if any(&t294) {
							let t295: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[r])))));
							x7 = bsl_r(t294, t295, x7);
							let t296 = splat(1073741823u32);
							let t297 = x8 & t296;
							x8 = bsl_r(t294, t297, x8);
						}
					}
					if any(&live) {
						let t298 = ix_on(live, t63);
						let t299 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t298, 144);
						let t300: R<2>;
						let t301 = bits(&live);
						if t301.count_ones() <= 2 {
							let t302 = words4(t299);
							let t303 = words2(x4);
							let mut t304 = [0u32; 8];
							let mut t305 = t301;
							while t305 != 0 {
								let j = t305.trailing_zeros() as usize;
								t305 &= t305 - 1;
								let t306 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t302[8 + j] as u64) << 32 | t302[j] as u64) as usize as *const u8, t303[j]);
								t304[j] = t306;
							}
							t300 = regs2(t304);
						} else {
							t300 = i781c451ddbdf025e(l, lid0, live, t299, x4);
						}
						let t307: R<2>;
						let t308 = bits(&live);
						if t308.count_ones() <= 2 {
							let t309 = words2(x5);
							let t310 = words2(t300);
							let t311 = words2(x7);
							let mut t312 = [0u32; 8];
							let mut t313 = t308;
							while t313 != 0 {
								let j = t313.trailing_zeros() as usize;
								t313 &= t313 - 1;
								let t314 = i93b0ad20c28ad0e4(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t309[j], t310[j], t311[j] as i32);
								t312[j] = t314;
							}
							t307 = regs2(t312);
						} else {
							t307 = ic02c97219e108ff5(l, lid0, live, x0b, x0i, x5, t300, x7);
						}
						x10 = t307;
						let t315 = ix_on(live, t63);
						let t316 = ld_u64(x0b as *const u8, t315, 144);
						let t317 = ix_on(live, t63);
						let t318 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t317, 144);
						let t319 = iea76f0c8991c66be(l, lid0, live, t316, t318, x5, x10, x8, x3);
						res = bsl_w(live, t319, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `k0_doc`.
pub(super) unsafe fn i74741d781bd48d9a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>) -> [[u8; 176]; 8] {
	let mut live = k;
	let mut res: [[u8; 176]; 8] = [[0u8; 176]; 8];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x3;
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
	let t12 = t0 * x3;
	let t13 = splat(4u32);
	let t14 = t12 + t13;
	let t15 = t0 * t14;
	let t16 = t5 + t15;
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x1 as *const u8, t17, 1);
	let t19 = t0 * x3;
	let t20 = splat(2u32);
	let t21 = t19 + t20;
	let t22 = t0 * t21;
	let t23 = t5 + t22;
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x1 as *const u8, t24, 1);
	let t26: R<2> = lo(t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = i09ae6b003498f218(l, lid0, live, t27, t26);
	let t29 = t0 * x3;
	let t30 = splat(6u32);
	let t31 = t29 + t30;
	let t32 = t0 * t31;
	let t33 = t5 + t32;
	let t34 = ix_on(live, t33);
	let t35 = ld_u64(x1 as *const u8, t34, 1);
	let t36 = t0 * x3;
	let t37 = splat(7u32);
	let t38 = t36 + t37;
	let t39 = t0 * t38;
	let t40 = t5 + t39;
	let t41 = ix_on(live, t40);
	let t42 = ld_u64(x1 as *const u8, t41, 1);
	let t43 = t0 * x3;
	let t44 = splat(3u32);
	let t45 = t43 + t44;
	let t46 = t0 * t45;
	let t47 = t5 + t46;
	let t48 = ix_on(live, t47);
	let t49 = ld_u64(x1 as *const u8, t48, 1);
	let t50: R<2> = lo(t49);
	let t51 = splat64(arg0 as usize as u64);
	let t52 = i09ae6b003498f218(l, lid0, live, t51, t50);
	let t53 = splat64(x2 as usize as u64);
	let t54 = ic89e4a4bf51ddb49(l, lid0, live, t11, t18, t28, t35, t42, t52, t53);
	for j in 0..8 { { res[j] = (((t54.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)) as *const [u8; 176]).read_unaligned(); } }
	return res;
}

/// `ch_chain_reads`.
pub(super) unsafe fn i74be8e1716df262a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = x1.wrapping_add(48u32);
	x4 = 0u32;
	x5 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x4 < x5) { break; }
		let mut t1: bool = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x2;
		if t1 {
			t1 = ((x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32) == 255u32;
		}
		if t1 {
			res = 1i32 != 0;
			return res;
		}
		x3 = x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t2 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `px_at`.
#[inline]
pub(super) unsafe fn i74cc5bcae0ac2465(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4u32);
	let t1 = t0 * x0;
	let t2 = splat(328u32);
	res = t2 + t1;
	return res;
}

/// `merge_encwords_items_n`.
pub(super) unsafe fn i74dca5b7c086c34c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_0: *const u8 = core::ptr::null();
	let mut x9_60: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_0 = (t5.as_ptr() as *const *const u8).read_unaligned();
	x9_60 = (t5.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = (x9_0.wrapping_add((x9_60.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `ch_pv_rel`.
pub(super) unsafe fn i750987767732b3f1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = iota(x2i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u32(x2b.wrapping_add(24u64 as usize) as *const u8, t4, 128);
		let t6 = ix_on(t2, t3);
		let t7 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t6, 128);
		let t8: R<2>;
		let t9 = bits(&t2);
		if t9.count_ones() <= 2 {
			let t10 = words4(x1);
			let t11 = words2(t7);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 8u32);
				t12[j] = t14;
			}
			t8 = regs2(t12);
		} else {
			t8 = i1d6107b802806e0e(l, lid0, t2, x1, t7, 8u32);
		}
		let t15: R<2>;
		let t16 = bits(&t2);
		if t16.count_ones() <= 2 {
			let t17 = words2(t5);
			let t18 = words2(t8);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i71750972badcb608(l, lid0, splat(u32::MAX), t17[j], t18[j], 2u32);
				t19[j] = t21;
			}
			t15 = regs2(t19);
		} else {
			let t22 = splat(2u32);
			t15 = i2e54f17b03247c05(l, lid0, t2, t5, t8, t22);
		}
		let t23 = cat_w(lo(t15), Z2);
		res = bsl_w(t2, t23, res);
		live = live & !t2;
	}
	if any(&live) {
		x4 = i2b17f2b4acae3d9a(l, lid0, live, x0, x1, x2b, x2i, x3);
		let t24 = splat(4294967295u32);
		let t25 = cne_r(x4, t24);
		let t26 = live & t25;
		if any(&t26) {
			let t27 = iota(x2i);
			let t28 = ix_on(t26, t27);
			let t29 = ld_u32(x2b.wrapping_add(24u64 as usize) as *const u8, t28, 128);
			let t30: R<2>;
			let t31 = bits(&t26);
			if t31.count_ones() <= 2 {
				let t32 = words4(x1);
				let t33 = words2(x4);
				let mut t34 = [0u32; 8];
				let mut t35 = t31;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j], 8u32);
					t34[j] = t36;
				}
				t30 = regs2(t34);
			} else {
				t30 = i1d6107b802806e0e(l, lid0, t26, x1, x4, 8u32);
			}
			let t37: R<2>;
			let t38 = bits(&t26);
			if t38.count_ones() <= 2 {
				let t39 = words2(t29);
				let t40 = words2(t30);
				let mut t41 = [0u32; 8];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i71750972badcb608(l, lid0, splat(u32::MAX), t39[j], t40[j], 0u32);
					t41[j] = t43;
				}
				t37 = regs2(t41);
			} else {
				let t44 = Z2;
				t37 = i2e54f17b03247c05(l, lid0, t26, t29, t30, t44);
			}
			let t45 = cat_w(lo(t37), Z2);
			res = bsl_w(t26, t45, res);
			live = live & !t26;
		}
		if any(&live) {
			let t46 = splat64(a0 as usize as u64);
			let t47 = splat(a1);
			let t48 = splat(5u32);
			let t49 = ib22974c45b223b2c(l, lid0, live, t46, t47, x3, t48);
			res = bsl_w(live, t49, res);
			live = live & !live;
		}
	}
	res
}

/// `chains_count_inner`.
pub(super) unsafe fn i753d455ac501f6fb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x16 = [[0u8; 208]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let [mut x13, mut x17] = [Z2; 2];
	let [mut x14, mut x15] = [Z4; 2];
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
		let t11: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_add(1u32).wrapping_mul(24u32).wrapping_add(2560u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(24u32))));
		let t12 = cat_w(lo(t11), Z2);
		let t13 = i232d6db3e563b71e(l, lid0, live, arg5, 11u32, t12);
		let t14 = !t13;
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			let t16 = i75f67c85c0cc976a(l, lid0, live, arg0, arg2);
			x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = Z2;
			x13 = t17;
			let t18 = iec62c99b447070c7(l, lid0, live, t16.as_ptr(), t0);
			let t19 = splat(4294967295u32);
			let t20 = cne_r(t18, t19);
			let t21 = live & t20;
			if any(&t21) {
				let t22 = splat64((t16.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
				let t23 = splat((t16.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned());
				x14 = ib22974c45b223b2c(l, lid0, t21, t22, t23, t0, t17);
				let t24 = splat64((t16.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
				let t25 = splat((t16.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned());
				let t26 = splat(1u32);
				x15 = ib22974c45b223b2c(l, lid0, t21, t24, t25, t0, t26);
				let t27 = ic2501c0538e846b5(l, lid0, t21, t16.as_ptr(), x14, x15);
				let t28 = words2(t21);
				for j in 0..8 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				x17 = i57f635dfcafdb72d(l, lid0, t21, x16.as_mut_ptr() as *const u8, 0u32);
				let mut t29 = t21;
				loop {
					let t30 = cne_r(x17, t19);
					t29 = t29 & t30;
					if !any(&t29) { break; }
					let t31 = splat64(x12 as usize as u64);
					let t32 = i0384e824da11eec9(l, lid0, t29, t16.as_ptr(), t31, x17);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						t33 = bsl_r(t34, t26, t33);
					}
					{
						t33 = bsl_r(t35, t17, t33);
					}
					let t36 = x13 + t33;
					x13 = bsl_r(t29, t36, x13);
					let t37 = t29 & live;
					x17 = i57f635dfcafdb72d(l, lid0, t37, x16.as_mut_ptr() as *const u8, 0u32);
				}
			}
			let t38: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(24u32).wrapping_add(2560u32).wrapping_add(16u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(24u32))));
			let t39 = words2(t38);
			stj_u32(live, x13, |j| (x12 as *mut u8).add(t39[j] as usize * 1));
		}
	}
}

/// `k0_lit`.
pub(super) unsafe fn i75803de1237530d7(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: &mut R<2>, x7: &mut R<2>) -> R<2> {
	let mut x8: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let [mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z2; 15];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x9 = i99a4191c8c8b927e(l, lid0, live, &mut (*x0), x5);
	let t0 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0] = bsl_r(live, t0, (*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0]);
	let t1 = splat(25u32);
	let t2 = ceq_r(x9, t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4 = (*x0)[23];
		let t5 = i77fb611ef62ff32c(l, lid0, t3, &mut (*x0), x1b, x1i, x2, x3, x4, t4, x5, &mut (*x7));
		res = bsl_r(t3, t5, res);
		live = live & !t3;
	}
	if any(&live) {
		let t6 = splat(26u32);
		let t7 = ceq_r(x9, t6);
		let t8 = live & t7;
		if any(&t8) {
			x10 = i860bfbfeb8515542(l, lid0, t8, &mut (*x0), x5, 33u32);
			let t9 = ceq_r(x10, t0);
			let t10 = t8 & t9;
			if any(&t10) {
				let mut t11 = t10;
				loop {
					(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t11, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
					let t12 = splat(9u32);
					res = bsl_r(t11, t12, res);
					live = live & !t11;
					t11 = t11 & live;
					if any(&t11) {
						let t13 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t11 = t11 & t13;
					}
					if !any(&t11) { break; }
				}
			}
			let t14 = t8 & live;
			if any(&t14) {
				let t15 = i99a4191c8c8b927e(l, lid0, t14, &mut (*x0), x10);
				let t16 = cne_r(t15, t1);
				let t17 = t14 & t16;
				if any(&t17) {
					let mut t18 = t17;
					loop {
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t18, x10, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t19 = splat(10u32);
						res = bsl_r(t18, t19, res);
						live = live & !t18;
						t18 = t18 & live;
						if any(&t18) {
							let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t18 = t18 & t20;
						}
						if !any(&t18) { break; }
					}
				}
				let t21 = t14 & live;
				if any(&t21) {
					let t22 = (*x0)[24];
					let t23 = i77fb611ef62ff32c(l, lid0, t21, &mut (*x0), x1b, x1i, x2, x3, x4, t22, x10, &mut (*x7));
					res = bsl_r(t21, t23, res);
					live = live & !t21;
				}
			}
		}
		if any(&live) {
			let t24 = splat(27u32);
			let t25 = cne_r(x9, t24);
			let t26 = live & t25;
			if any(&t26) {
				let mut t27 = t26;
				loop {
					(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t27, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
					let t28 = splat(13u32);
					res = bsl_r(t27, t28, res);
					live = live & !t27;
					t27 = t27 & live;
					if any(&t27) {
						let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t27 = t27 & t29;
					}
					if !any(&t27) { break; }
				}
			}
			if any(&live) {
				x11 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 35u32);
				let t30 = ceq_r(x11, t0);
				let t31 = live & t30;
				if any(&t31) {
					let mut t32 = t31;
					loop {
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t32, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t33 = splat(11u32);
						res = bsl_r(t32, t33, res);
						live = live & !t32;
						t32 = t32 & live;
						if any(&t32) {
							let t34 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t32 = t32 & t34;
						}
						if !any(&t32) { break; }
					}
				}
				if any(&live) {
					x12 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 34u32);
					x13 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 36u32);
					let t35 = ceq_r(x13, t0);
					let mut t36 = Z2;
					let t37 = live & t35;
					let t38 = live & !t35;
					{
						let t39 = Z2;
						t36 = bsl_r(t37, t39, t36);
					}
					if any(&t38) {
						let t40 = i99a4191c8c8b927e(l, lid0, t38, &mut (*x0), x13);
						t36 = bsl_r(t38, t40, t36);
					}
					x14 = t36;
					let t41 = ceq_r(x12, t0);
					let mut t42 = Z2;
					let t43 = live & t41;
					let t44 = live & !t41;
					{
						let t45 = Z2;
						t42 = bsl_r(t43, t45, t42);
					}
					if any(&t44) {
						let t46 = i99a4191c8c8b927e(l, lid0, t44, &mut (*x0), x12);
						t42 = bsl_r(t44, t46, t42);
					}
					x15 = t42;
					let t47 = splat(35u32);
					let t48 = ceq_r(x14, t47);
					let t49 = ceq_r(x15, t47);
					let t50 = t48 | t49;
					let t51 = live & t50;
					if any(&t51) {
						let t52 = ide7203f96e6b3b64(l, lid0, t51, &mut (*x0), x11);
						let t53 = ne64(t52, (*x0)[27]);
						let t54 = t51 & t53;
						if any(&t54) {
							let mut t55 = t54;
							loop {
								let t56 = ceq_r(x14, t47);
								let mut t57 = Z2;
								let t58 = t55 & t56;
								let t59 = t55 & !t56;
								{
									t57 = bsl_r(t58, x13, t57);
								}
								{
									t57 = bsl_r(t59, x12, t57);
								}
								(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t55, t57, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
								let t60 = splat(20u32);
								res = bsl_r(t55, t60, res);
								live = live & !t55;
								t55 = t55 & live;
								if any(&t55) {
									let t61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t55 = t55 & t61;
								}
								if !any(&t55) { break; }
							}
						}
						let t62 = t51 & live;
						if any(&t62) {
							(*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0] = bsl_r(t62, x5, (*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0]);
							res = bsl_r(t62, t0, res);
							live = live & !t62;
						}
					}
					if any(&live) {
						let t63 = splat(31u32);
						let t64 = ceq_r(x14, t63);
						let t65 = splat(32u32);
						let t66 = ceq_r(x14, t65);
						let t67 = t64 | t66;
						let t68 = live & t67;
						let mut t69: R<2> = t67;
						if any(&t68) {
							let t70 = ide7203f96e6b3b64(l, lid0, t68, &mut (*x0), x11);
							let t71 = eq64(t70, (*x0)[27]);
							t69 = bsl_r(t68, t71, t69);
						}
						let t72 = live & t69;
						if any(&t72) {
							let t73 = ceq_r(x12, t0);
							let t74 = t72 & t73;
							if any(&t74) {
								let mut t75 = t74;
								loop {
									(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t75, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
									let t76 = splat(12u32);
									res = bsl_r(t75, t76, res);
									live = live & !t75;
									t75 = t75 & live;
									if any(&t75) {
										let t77 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										t75 = t75 & t77;
									}
									if !any(&t75) { break; }
								}
							}
							let t78 = t72 & live;
							if any(&t78) {
								let t79 = ceq_r(x14, t63);
								let t80 = t78 & t79;
								if any(&t80) {
									x16 = i860bfbfeb8515542(l, lid0, t80, &mut (*x0), x13, 39u32);
									let t81 = ceq_r(x16, t0);
									let t82 = t80 & t81;
									if any(&t82) {
										let mut t83 = t82;
										loop {
											(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t83, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
											let t84 = splat(16u32);
											res = bsl_r(t83, t84, res);
											live = live & !t83;
											t83 = t83 & live;
											if any(&t83) {
												let t85 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t83 = t83 & t85;
											}
											if !any(&t83) { break; }
										}
									}
									let t86 = t80 & live;
									if any(&t86) {
										let t87 = sx64(x3);
										let t88 = sx64(x4);
										let t89 = ide7203f96e6b3b64(l, lid0, t86, &mut (*x0), x16);
										let t90 = cat_w(lo(x2), Z2);
										i291dc1c62342b9aa(l, lid0, t86, x1b, x1i, 1u32, (*x0)[22], t90, t87, t88, (*x0)[26], t89);
										x17 = i860bfbfeb8515542(l, lid0, t86, &mut (*x0), x13, 30u32);
										let t91 = cne_r(x17, t0);
										let t92 = t86 & t91;
										if any(&t92) {
											let mut t93 = t92;
											loop {
												x18 = i8e88928ebc58f560(l, lid0, t93, &mut (*x0), x1b, x1i, x2, x3, x4, x17, &mut (*x7));
												let t94 = cne_r(x18, t0);
												let t95 = t93 & t94;
												{
													res = bsl_r(t95, x18, res);
													live = live & !t95;
												}
												t93 = t93 & live;
												if any(&t93) {
													let t96 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
													t93 = t93 & t96;
												}
												if !any(&t93) { break; }
											}
										}
									}
								}
								let t97 = t78 & !t79;
								if any(&t97) {
									x19 = i860bfbfeb8515542(l, lid0, t97, &mut (*x0), x13, 35u32);
									let t98 = ceq_r(x19, t0);
									let t99 = t97 & t98;
									if any(&t99) {
										let mut t100 = t99;
										loop {
											(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t100, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
											let t101 = splat(17u32);
											res = bsl_r(t100, t101, res);
											live = live & !t100;
											t100 = t100 & live;
											if any(&t100) {
												let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t100 = t100 & t102;
											}
											if !any(&t100) { break; }
										}
									}
									let t103 = t97 & live;
									if any(&t103) {
										let t104 = sx64(x3);
										let t105 = sx64(x4);
										let t106 = ide7203f96e6b3b64(l, lid0, t103, &mut (*x0), x19);
										let t107 = cat_w(lo(x2), Z2);
										i291dc1c62342b9aa(l, lid0, t103, x1b, x1i, 1u32, (*x0)[22], t107, t104, t105, (*x0)[26], t106);
										x20 = 0u32;
										let mut t108 = t103;
										loop {
											let t109 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
											t108 = t108 & t109;
											if !any(&t108) { break; }
											let t110: u32;
											if ((x20) == (0u32)) {
												t110 = 34u32;
											} else {
												t110 = 36u32;
											}
											x21 = i860bfbfeb8515542(l, lid0, t108, &mut (*x0), x13, t110);
											let t111 = ceq_r(x21, t0);
											let t112 = t108 & t111;
											if any(&t112) {
												let mut t113 = t112;
												loop {
													(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t113, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
													let t114 = splat(18u32);
													res = bsl_r(t113, t114, res);
													live = live & !t113;
													t113 = t113 & live;
													if any(&t113) {
														let t115 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t113 = t113 & t115;
													}
													if !any(&t113) { break; }
												}
											}
											let t116 = t108 & live;
											if any(&t116) {
												let t117 = sx64(x3);
												let t118 = sx64(x4);
												let t119 = cat_w(lo(x2), Z2);
												let t120 = splat64((x20 as i64) as u64);
												let t121 = cat_w(lo(x21), Z2);
												i291dc1c62342b9aa(l, lid0, t116, x1b, x1i, 2u32, (*x0)[22], t119, t117, t118, t120, t121);
												let mut t122 = t116;
												loop {
													x22 = i31473e0e80c748a9(l, lid0, t122, &mut (*x0), x1b, x1i, x21, &mut (*x7));
													let t123 = cne_r(x22, t0);
													let t124 = t122 & t123;
													{
														res = bsl_r(t124, x22, res);
														live = live & !t124;
													}
													t122 = t122 & live;
													if any(&t122) {
														let t125 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t122 = t122 & t125;
													}
													if !any(&t122) { break; }
												}
											}
											let t126 = t108 & live;
											let t127 = x20;
											x20 = x20.wrapping_add(1u32);
											t108 = t108 & live;
										}
									}
								}
								let t128 = t78 & live;
								if any(&t128) {
									let t129 = sx64(x3);
									let t130 = sx64(x4);
									let t131 = cat_w(lo(x2), Z2);
									let t132 = splat64(((-1i32) as i64) as u64);
									let t133 = cat_w(lo(x12), Z2);
									i291dc1c62342b9aa(l, lid0, t128, x1b, x1i, 2u32, (*x0)[22], t131, t129, t130, t132, t133);
									let t134 = i31473e0e80c748a9(l, lid0, t128, &mut (*x0), x1b, x1i, x12, &mut (*x7));
									res = bsl_r(t128, t134, res);
									live = live & !t128;
								}
							}
						}
						if any(&live) {
							let t135 = sx64(x3);
							let t136 = sx64(x4);
							let t137 = ide7203f96e6b3b64(l, lid0, live, &mut (*x0), x11);
							let t138 = cat_w(lo(x2), Z2);
							i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 1u32, (*x0)[22], t138, t135, t136, (*x0)[25], t137);
							x23 = 0u32;
							let mut t139 = live;
							loop {
								let t140 = splat(if x23 < 2u32 { u32::MAX } else { 0 });
								t139 = t139 & t140;
								if !any(&t139) { break; }
								let t141: R<2>;
								if ((x23) == (0u32)) {
									t141 = x12;
								} else {
									t141 = x13;
								}
								x24 = t141;
								let t142 = ceq_r(x24, t0);
								let t143 = t139 & t142;
								if any(&t143) {
									let mut t144 = t143;
									loop {
										(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t144, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
										let t145 = splat(12u32);
										res = bsl_r(t144, t145, res);
										live = live & !t144;
										t144 = t144 & live;
										if any(&t144) {
											let t146 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t144 = t144 & t146;
										}
										if !any(&t144) { break; }
									}
								}
								let t147 = t139 & live;
								if any(&t147) {
									let t148 = sx64(x3);
									let t149 = sx64(x4);
									let t150 = cat_w(lo(x2), Z2);
									let t151 = splat64((x23 as i64) as u64);
									let t152 = cat_w(lo(x24), Z2);
									i291dc1c62342b9aa(l, lid0, t147, x1b, x1i, 2u32, (*x0)[22], t150, t148, t149, t151, t152);
									let mut t153 = t147;
									loop {
										x25 = i31473e0e80c748a9(l, lid0, t153, &mut (*x0), x1b, x1i, x24, &mut (*x7));
										let t154 = cne_r(x25, t0);
										let t155 = t153 & t154;
										{
											res = bsl_r(t155, x25, res);
											live = live & !t155;
										}
										t153 = t153 & live;
										if any(&t153) {
											let t156 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t153 = t153 & t156;
										}
										if !any(&t153) { break; }
									}
								}
								let t157 = t139 & live;
								let t158 = x23;
								x23 = x23.wrapping_add(1u32);
								t139 = t139 & live;
							}
							if any(&live) {
								res = bsl_r(live, t0, res);
								live = live & !live;
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `rel_end`.
#[inline]
pub(super) unsafe fn i75e0822080ef6781(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i155e2e3d3c310fd2(l, lid0, live, x0);
	let t1 = i30fbe18febf78706(l, lid0, live, x0, 0u32);
	res = t0.wrapping_add(t1);
	return res;
}

/// `hp_pop_near`.
#[inline(never)]
pub(super) unsafe fn i75f2702f3a48ee43(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7] = [Z2; 3];
	let [mut x3, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = x2 - t0;
	let t2 = x2;
	x2 = t1;
	let t3 = Z2;
	let t4 = ceq_r(x2, t3);
	let t5 = live & t4;
	{
		res = bsl_r(t5, t3, res);
		live = live & !t5;
	}
	if any(&live) {
		let t6 = iota(x1i);
		let t7 = ix_on(live, t6);
		let t8 = ld_u32(x1b as *const u8, t7, 8);
		let t9 = splat(8u32);
		let t10 = t9 * x2;
		let t11 = t8 + t10;
		let t12 = ix_on(live, t11);
		x3 = ld_u64(x0 as *const u8, t12, 1);
		x4 = t3;
		let mut t13 = live;
		let mut t14 = Z2;
		loop {
			let t15 = splat(if true { u32::MAX } else { 0 });
			t13 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t13[r], t14[r]), t15[r])));
			if !any(&t13) { break; }
			let t16 = splat(4294967295u32);
			x5 = t16;
			x6 = 1u32;
			loop {
				if !(x6 <= 2u32) { break; }
				let t17 = splat(2u32);
				let t18 = t17 * x4;
				let t19 = splat(x6);
				let t20 = t18 + t19;
				x7 = t17 * t20;
				let t21 = clt_r(x7, x2);
				let t22 = t13 & t21;
				let mut t23: R<2> = t21;
				if any(&t22) {
					let t24 = ceq_r(x5, t16);
					let t25 = t22 & !t24;
					let mut t26: R<2> = t24;
					if any(&t25) {
						let t27 = ix_on(t25, t6);
						let t28 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t27, 8);
						let t29 = ix_on(t25, t6);
						let t30 = ld_u32(x1b as *const u8, t29, 8);
						let t31 = t9 * x7;
						let t32 = t30 + t31;
						let t33 = ix_on(t25, t32);
						let t34 = ld_u64(x0 as *const u8, t33, 1);
						let t35 = ix_on(t25, t6);
						let t36 = ld_u32(x1b as *const u8, t35, 8);
						let t37 = t9 * x5;
						let t38 = t36 + t37;
						let t39 = ix_on(t25, t38);
						let t40 = ld_u64(x0 as *const u8, t39, 1);
						let t41: R<2>;
						let t42 = bits(&t25);
						if t42.count_ones() <= 2 {
							let t43 = words2(t28);
							let t44 = words4(t34);
							let t45 = words4(t40);
							let mut t46 = [0u32; 8];
							let mut t47 = t42;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								let t48 = i088676441a878bd2(l, lid0, splat(u32::MAX), t43[j], ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, ((t45[8 + j] as u64) << 32 | t45[j] as u64) as i64);
								t46[j] = if t48 { u32::MAX } else { 0 };
							}
							t41 = regs2(t46);
						} else {
							t41 = i1a17f54535bbaa2f(l, lid0, t25, t28, t34, t40);
						}
						t26 = bsl_r(t25, t41, t26);
					}
					t23 = bsl_r(t22, t26, t23);
				}
				let t49 = t13 & t23;
				{
					x5 = bsl_r(t49, x7, x5);
				}
				let t50 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t51 = ceq_r(x5, t16);
			let t52 = t13 & !t51;
			let mut t53: R<2> = t51;
			if any(&t52) {
				let t54 = ix_on(t52, t6);
				let t55 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t54, 8);
				let t56 = ix_on(t52, t6);
				let t57 = ld_u32(x1b as *const u8, t56, 8);
				let t58 = t9 * x5;
				let t59 = t57 + t58;
				let t60 = ix_on(t52, t59);
				let t61 = ld_u64(x0 as *const u8, t60, 1);
				let t62: R<2>;
				let t63 = bits(&t52);
				if t63.count_ones() <= 2 {
					let t64 = words2(t55);
					let t65 = words4(t61);
					let t66 = words4(x3);
					let mut t67 = [0u32; 8];
					let mut t68 = t63;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = i088676441a878bd2(l, lid0, splat(u32::MAX), t64[j], ((t65[8 + j] as u64) << 32 | t65[j] as u64) as i64, ((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64);
						t67[j] = if t69 { u32::MAX } else { 0 };
					}
					t62 = regs2(t67);
				} else {
					t62 = i1a17f54535bbaa2f(l, lid0, t52, t55, t61, x3);
				}
				let t70 = !t62;
				t53 = bsl_r(t52, t70, t53);
			}
			let t71 = t13 & t53;
			if any(&t71) {
				t14 = t14 | t71;
			}
			let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t13[r], live[r]), t14[r])));
			if any(&t72) {
				let t73 = ix_on(t72, t6);
				let t74 = ld_u32(x1b as *const u8, t73, 8);
				let t75 = t9 * x5;
				let t76 = t74 + t75;
				let t77 = ix_on(t72, t76);
				let t78 = ld_u64(x0 as *const u8, t77, 1);
				let t79 = ix_on(t72, t6);
				let t80 = ld_u32(x1b as *const u8, t79, 8);
				let t81 = splat(2u32);
				let t82 = t81 * x4;
				let t83 = t9 * t82;
				let t84 = t80 + t83;
				let t85 = words2(t84);
				stj_u64(t72, t78, |j| (x0 as *mut u8).add(t85[j] as usize * 1));
				let t86: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32(-1))));
				x4 = bsl_r(t72, t86, x4);
				let t87 = x5 + t0;
				let t88 = clt_r(t87, x2);
				let t89 = t72 & t88;
				let mut t90: R<2> = t88;
				if any(&t89) {
					let t91 = ix_on(t89, t6);
					let t92 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t91, 8);
					let t93 = ix_on(t89, t6);
					let t94 = ld_u32(x1b as *const u8, t93, 8);
					let t95 = x5 + t0;
					let t96 = t9 * t95;
					let t97 = t94 + t96;
					let t98 = ix_on(t89, t97);
					let t99 = ld_u64(x0 as *const u8, t98, 1);
					let t100: R<2>;
					let t101 = bits(&t89);
					if t101.count_ones() <= 2 {
						let t102 = words2(t92);
						let t103 = words4(t99);
						let t104 = words4(x3);
						let mut t105 = [0u32; 8];
						let mut t106 = t101;
						while t106 != 0 {
							let j = t106.trailing_zeros() as usize;
							t106 &= t106 - 1;
							let t107 = i088676441a878bd2(l, lid0, splat(u32::MAX), t102[j], ((t103[8 + j] as u64) << 32 | t103[j] as u64) as i64, ((t104[8 + j] as u64) << 32 | t104[j] as u64) as i64);
							t105[j] = if t107 { u32::MAX } else { 0 };
						}
						t100 = regs2(t105);
					} else {
						t100 = i1a17f54535bbaa2f(l, lid0, t89, t92, t99, x3);
					}
					t90 = bsl_r(t89, t100, t90);
				}
				let t108 = t72 & t90;
				if any(&t108) {
					let t109 = ix_on(t108, t6);
					let t110 = ld_u32(x1b as *const u8, t109, 8);
					let t111 = x5 + t0;
					let t112 = t9 * t111;
					let t113 = t110 + t112;
					let t114 = ix_on(t108, t113);
					x8 = ld_u64(x0 as *const u8, t114, 1);
					let t115 = ix_on(t108, t6);
					let t116 = ld_u32(x1b as *const u8, t115, 8);
					let t117 = x5 + t0;
					let t118 = t9 * t117;
					let t119 = t116 + t118;
					let t120 = words2(t119);
					stj_u64(t108, x3, |j| (x0 as *mut u8).add(t120[j] as usize * 1));
					x3 = bsl_w(t108, x8, x3);
				}
			}
			let t121: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t13[r], live[r]), t14[r])));
		}
		let t122 = ix_on(live, t6);
		let t123 = ld_u32(x1b as *const u8, t122, 8);
		let t124 = splat(2u32);
		let t125 = t124 * x4;
		let t126 = t9 * t125;
		let t127 = t123 + t126;
		let t128 = words2(t127);
		stj_u64(live, x3, |j| (x0 as *mut u8).add(t128[j] as usize * 1));
		res = bsl_r(live, x2, res);
		live = live & !live;
	}
	res
}

/// `ch_kf`.
pub(super) unsafe fn i75f67c85c0cc976a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8) -> [u8; 48] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
    let a2: u64 = (x1.wrapping_add(16usize) as *const u64).read_unaligned();
    let a3: u64 = (x1.wrapping_add(24usize) as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(32usize) as *const u64).read_unaligned();
    let a5: u64 = (x1.wrapping_add(40usize) as *const u64).read_unaligned();
    let a6: u64 = (x1.wrapping_add(48usize) as *const u64).read_unaligned();
    let a7: u64 = (x1.wrapping_add(56usize) as *const u64).read_unaligned();
    let a8: u64 = (x1.wrapping_add(64usize) as *const u64).read_unaligned();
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
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x2_0 = arg0;
	x2_8 = i0ae0b7a31a7cd734(l, lid0, live, a0);
	x2_12 = i0ae0b7a31a7cd734(l, lid0, live, a1);
	x2_16 = i0ae0b7a31a7cd734(l, lid0, live, a2);
	x2_20 = i0ae0b7a31a7cd734(l, lid0, live, a3);
	x2_24 = i0ae0b7a31a7cd734(l, lid0, live, a4);
	x2_28 = i0ae0b7a31a7cd734(l, lid0, live, a5);
	x2_32 = i0ae0b7a31a7cd734(l, lid0, live, a6);
	x2_36 = i0ae0b7a31a7cd734(l, lid0, live, a7);
	x2_40 = i0ae0b7a31a7cd734(l, lid0, live, a8);
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `consolidate_digests_inner`.
pub(super) unsafe fn i7628bb1e317619ac(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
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
	let t15 = i7761051ecbad1227(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = ia57580007c500a69(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = i31dbde9244ca8182(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	if42df3193fc9e619(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `merge_passes_items_n`.
pub(super) unsafe fn i767fbd2cdd00b70c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i87c56e5e4d20cdae(l, lid0, live, x7_0, 12u32, x6_44);
	return res;
}

/// `wave_filter_count_items_n`.
#[inline]
pub(super) unsafe fn i76832db87f7c5878(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `merge_passes_more`.
pub(super) unsafe fn i769624db7d0884ff(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_44);
	return res;
}

/// `ungiven_one`.
pub(super) unsafe fn i76ba62ef6f89f1f9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: *const u8, x6: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(x1);
	let t2 = iota(x2);
	let t3 = ifd16ebe0544f57d1(l, lid0, live, t0, t1, t2);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = Z2;
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		x7 = 0u32;
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x3);
				t9[j] = t11;
			}
			t7 = regs2(t9);
		} else {
			let t12 = ib982d6185cf64269(l, lid0, live, x3);
			t7 = splat(t12);
		}
		x8 = t7;
		let mut t13 = live;
		loop {
			let t14 = splat(x7);
			let t15 = clt_r(t14, x8);
			t13 = t13 & t15;
			if !any(&t13) { break; }
			let t16: R<2>;
			let t17 = bits(&t13);
			if t17.count_ones() <= 2 {
				let mut t18 = [0u32; 8];
				let mut t19 = t17;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x3, x7);
					t18[j] = t20 as u32;
				}
				t16 = regs2(t18);
			} else {
				let t21 = i529b6981f76f2f69(l, lid0, t13, x3, x7);
				t16 = splat(t21 as u32);
			}
			let t22 = splat(0i32 as u32);
			let t23: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t16[r]), vreinterpretq_s32_u32(t22[r]))));
			let t24 = t13 & t23;
			let mut t25: R<2> = t23;
			if any(&t24) {
				let t26 = splat(x7);
				let t27 = i595b1e5e251a40d0(l, lid0, t24, arg0, x1, t2, x3, t26, x4);
				t25 = bsl_r(t24, t27, t25);
			}
			let t28 = t13 & t25;
			{
				let t29 = Z2;
				res = bsl_r(t28, t29, res);
				live = live & !t28;
			}
			let t30 = t13 & live;
			let t31 = x7;
			x7 = x7.wrapping_add(1u32);
			t13 = t13 & live;
		}
		if any(&live) {
			if ((x5) != (((0u64) as u64 as usize as *const u8))) {
				x9 = 0u32;
				loop {
					if !(x9 < x4) { break; }
					let t32 = splat64(arg0 as usize as u64);
					let t33 = splat(x1);
					let t34 = splat(x9);
					let t35 = ia4c7ba2e38eb0621(l, lid0, live, t32, t33, t2, t34);
					let t36 = bits(&live);
					if t36.count_ones() <= 2 {
						let t37 = words2(x6);
						let t38 = words4(t35);
						let mut t39 = t36;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x5, t37[j], x9, ((t38[8 + j] as u64) << 32 | t38[j] as u64) as i64);
						}
					} else {
						let t40 = splat64(x5 as usize as u64);
						let t41 = splat(x9);
						i7c9459bd73b0d288(l, lid0, live, t40, x6, t41, t35);
					}
					let t42 = x9;
					x9 = x9.wrapping_add(1u32);
				}
				let t43 = splat64(x5 as usize as u64);
				let t44 = splat((-1i32) as u32);
				ifdb3816370b19eb4(l, lid0, live, t43, x6, t44);
			}
			let t45 = splat(1u32);
			res = bsl_r(live, t45, res);
			live = live & !live;
		}
	}
	res
}

/// `ch_insert_patterns`.
pub(super) unsafe fn i76db0178215a612e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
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
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let [mut x26, mut x27, mut x28] = [Z2; 3];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(516usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(512usize) as *const u32).read_unaligned();
	x4 = (x0.wrapping_add(520usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	't0: loop {
		if !(x6 < x1) { break; }
		't1: {
			x7 = 2560u32.wrapping_add(24u32.wrapping_mul(x6));
			x8 = (x0.wrapping_add((x7 as u64) as usize) as *const u32).read_unaligned();
			x9 = (x0.wrapping_add((x7.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			if (((x0.wrapping_add((((x7).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
				break 't1;
			}
			x10 = i66ef5801d7cb51ee(l, lid0, live, x0, x1, x4, x6);
			x11 = idf71b49ab0a8f5b6(l, lid0, live, x0, x4, x6);
			x12 = 0u32;
			't2: loop {
				if !(x12 < x9) { break; }
				't3: {
					x13 = (x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x8.wrapping_add(x12))) as u64) as usize) as *const u32).read_unaligned();
					x14 = (x0.wrapping_add((x13.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
					x15 = x13.wrapping_add(48u32);
					let mut t4: bool = x10;
					if t4 {
						let t5 = i822e866d542a8541(l, lid0, live, x0, x13);
						t4 = t5 == 3u32;
					}
					if t4 {
						break 't3;
					}
					if7b2cc68aa8be8ba(l, lid0, live, x0, x1, x4, x11, x13);
					i9d3cf762b0b59a8f(l, lid0, live, x0, x13);
					x16 = 0u32;
					't6: loop {
						if !(x16 < x14) { break; }
						x17 = (x0.wrapping_add((x15 as u64) as usize) as *const u32).read_unaligned();
						x18 = (x0.wrapping_add((x15.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
						x19 = (x0.wrapping_add((x15.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x20 = (x0.wrapping_add((x15.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
						x21 = (x0.wrapping_add((x15.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						let mut t7: bool = x17 == 2u32;
						if t7 {
							t7 = (x20 & 33423360u32) != 0u32;
						}
						if t7 {
							x22 = (x0.wrapping_add((x15.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
							x23 = ib9586f6cc7133904(l, lid0, live, x0, x15);
							x24 = 0u32;
							't8: loop {
								if !(x24 < 8u32) { break; }
								if (((((x20).wrapping_shr(((17u32).wrapping_add(x24)) as u32)) & (1u32))) != (0u32)) {
									let t9 = ic0f7c4606b1d1be4(l, lid0, live, x0, x23, x22, 1u32);
									x25 = (x0.wrapping_add((x23.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned() & (!t9);
									let mut t10: bool = x25 != 0u32;
									if t10 {
										let t11: u32 = (x0.wrapping_add((x23.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | x25.wrapping_shl(16u32 as u32);
										t10 = ia5b9de273040220f(l, lid0, live, x0, x2, x3, (x0.wrapping_add((x23.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned(), t11);
									}
									if t10 {
										let t12 = x5;
										x5 = x5.wrapping_add(1u32);
									}
								}
								if (((((x20) & (33423360u32))).wrapping_shr((((17u32).wrapping_add(x24)).wrapping_add(1u32)) as u32)) == (0u32)) {
									break 't8;
								}
								x23 = ib9586f6cc7133904(l, lid0, live, x0, x23);
								let t13 = x24;
								x24 = x24.wrapping_add(1u32);
							}
						}
						let t14 = splat64(x0 as usize as u64);
						let t15 = splat(x15);
						let t16 = i60edf7a29f8d7168(l, lid0, live, t14, t15, &mut x26, &mut x27, &mut x28);
						let t17: u32;
						if t16 {
							let t18 = splat(1u32);
							let t19 = x28 + t18;
							let t20 = (bits(&live).trailing_zeros() as usize).min(7);
							let t21 = words2(t19);
							t17 = { let j = t20; t21[j] };
						} else {
							t17 = 0u32;
						}
						x29 = t17;
						let mut t22: bool = x17 != 5u32;
						if t22 {
							t22 = x17 != 7u32;
						}
						let mut t23: bool = t22;
						if t23 {
							t23 = x17 != 9u32;
						}
						let mut t24: bool = t23;
						if t24 {
							t24 = x17 != 10u32;
						}
						let mut t25: bool = t24;
						if t25 {
							t25 = (x20 & 255u32) == 255u32;
						}
						let mut t26: bool = t25;
						if t26 {
							let mut t27: bool = x21 != 0u32;
							if !t27 {
								t27 = x29 != 0u32;
							}
							t26 = t27;
						}
						let mut t28: bool = t26;
						if t28 {
							t28 = ia5b9de273040220f(l, lid0, live, x0, x2, x3, x18, (x19 | x29.wrapping_shl(8u32 as u32)) | x21.wrapping_shl(16u32 as u32));
						}
						if t28 {
							let t29 = x5;
							x5 = x5.wrapping_add(1u32);
						}
						x30 = 0u32;
						x31 = 0u32;
						loop {
							if !(x31 < x19) { break; }
							x32 = (x0.wrapping_add((x15.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x31)))) as u64) as usize) as *const u32).read_unaligned();
							let mut t30: bool = x32 == 1u32;
							if !t30 {
								t30 = x32 == 4u32;
							}
							let mut t31: bool = t30;
							if !t31 {
								t31 = x32 == 5u32;
							}
							if t31 {
								x30 = x30 | 1u32.wrapping_shl(x31 as u32);
							}
							let t32 = x31;
							x31 = x31.wrapping_add(1u32);
						}
						let mut t33: bool = x17 == 1u32;
						if t33 {
							t33 = (x20.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
						}
						let mut t34: bool = t33;
						if t34 {
							t34 = (x20 & 255u32) == 255u32;
						}
						let mut t35: bool = t34;
						if t35 {
							t35 = x30 != 0u32;
						}
						let mut t36: bool = t35;
						if t36 {
							t36 = ia5b9de273040220f(l, lid0, live, x0, x2, x3, x18, x19 | x30.wrapping_shl(16u32 as u32));
						}
						if t36 {
							let t37 = x5;
							x5 = x5.wrapping_add(1u32);
						}
						x15 = x15.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x19))));
						let t38 = x16;
						x16 = x16.wrapping_add(1u32);
					}
				}
				let t39 = x12;
				x12 = x12.wrapping_add(1u32);
			}
		}
		let t40 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `ix_entry`.
#[inline]
pub(super) unsafe fn i7742afe5b101574c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, a0.wrapping_add(112u32), 8u32);
	res = t0.wrapping_add(x2.wrapping_mul(120u32));
	return res;
}

/// `src_of`.
pub(super) unsafe fn i7761051ecbad1227(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 48]; 8] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x4_8: *const u8 = core::ptr::null();
	let mut x5_8: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: *const u8 = core::ptr::null();
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let [mut x6, mut x4_44] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 48]; 8] = [[0u8; 48]; 8];
	if !any(&live) { return res; }
	x4_0 = arg0;
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4_16 = t0.wrapping_add(432usize);
	if x3 {
		x4_8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_24 = x4_8.wrapping_add(344usize);
		x4_40 = (x2 as *const u32).read_unaligned();
		let t1 = ib982d6185cf64269(l, lid0, live, x4_8);
		x4_44 = splat(t1);
		x4_32 = 4294967295u32;
		x4_36 = 0u32;
		let mut t2 = [[0u8; 48]; 8];
		let t3 = words2(x4_44);
		for j in 0..8 { (t2[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t2[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t2[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t2[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24); (t2[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t2[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36); (t2[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40); (t2[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..8 { { res[j] = (((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = 0u64 as u64 as usize as *const u8;
	x4_32 = x5_0;
	x4_36 = x5_4;
	x4_40 = x5_8;
	let t4 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t5 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t6 = idd17666eae9f8eed(l, lid0, live, t5);
	let t7: u32;
	if t6 {
		t7 = 344u32;
	} else {
		t7 = 432u32;
	}
	x4_24 = t4.wrapping_add((t7 as u64) as usize);
	x4_44 = Z2;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t8 = splat64(arg0 as usize as u64);
		let t9 = ief9a5e5d927dcf60(l, lid0, live, t8, x6);
		let t10 = iota(0u32);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(live, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		let t15 = t12 - t14;
		let t16 = i20da1b892bfed53a(l, lid0, live, t9.as_ptr() as *const u8, 0u32);
		let t17 = t15 + t16;
		x4_44 = x4_44 + t17;
		let t18 = ix_on(live, t10);
		x6 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		let t19 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t20 = [[0u8; 48]; 8];
	let t21 = words2(x4_44);
	for j in 0..8 { (t20[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t20[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t20[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t20[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24); (t20[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t20[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36); (t20[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40); (t20[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t21[j]); }
	for j in 0..8 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
	return res;
}

/// `merge_enc_items_n`.
pub(super) unsafe fn i77af2356d3756bb7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `umax`.
#[inline]
pub(super) unsafe fn i77d0fa05e70b412e(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) > (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

