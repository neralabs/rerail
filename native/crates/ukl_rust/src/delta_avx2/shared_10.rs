//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_passes_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i439f6da715f1cebc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2e8a740feb0b898f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		let t20 = ix_on(live, t13);
		x12_20 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20) as *const u8, t20, 64);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t13);
		let t22 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t21, 40);
		i5486a958fb096564(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x12_0, 12u32, x12_0, x12_16, x12_20, t22, x10);
	}
}

/// `phase_freeze`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43b050164629515a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t1 = i7e18a80d14e51ea7(l, lid0, live, x0);
	if34c62a603e7e2dc(l, lid0, live, x1, t0, (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32, (t1.as_ptr() as *const u32).read_unaligned());
	let t2 = i51ca57f8c0a59267(l, lid0, live, x0, x1);
	let t3 = i089732c819d78a5d(l, lid0, live, t2.as_ptr());
	let t4 = i5d1e6755a9f85b05(l, lid0, live, x1);
	(x1.wrapping_add((t4.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t3);
	let t5 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t5, 0u32, 0u32);
	let t6 = i5f24ed675e925d7d(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t6, 0u32, 0u32);
}

/// `cands_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43d14417e5c076d2(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [u8; 24] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: bool = false;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [u8; 24] = [0u8; 24];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = a1;
	x4 = 0u32;
	loop {
		let mut t0: bool = x3 != 4294967295u32;
		if t0 {
			t0 = x3 != a0;
		}
		if !t0 { break; }
		let t1 = iccf92246b536d40a(l, lid0, splat(u32::MAX), arg0, x3);
		let t2 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t1.as_ptr());
		x4 = x4.wrapping_add(t2);
		x3 = (t1.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	let mut t3: bool = a0 == 4294967295u32;
	if !t3 {
		t3 = x3 != a0;
	}
	x2_20 = t3;
	let t4: u32;
	if x2_20 {
		let t5: u32;
		if ((x2_8) > (x2_12)) {
			t5 = x2_8;
		} else {
			t5 = x2_12;
		}
		t4 = t5;
	} else {
		t4 = x2_12.wrapping_sub(x2_8).wrapping_add(x4);
	}
	x2_16 = t4;
	let mut t6 = [0u8; 24];
	(t6.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t6.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t6.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t6.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t6.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t6.as_mut_ptr().add(20) as *mut bool).write_unaligned(x2_20);
	(t6.as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21);
	(t6.as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22);
	res = (t6.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `consolidate_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4401bcd2df265c9a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = i30c826419577f56a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i30c826419577f56a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_passes_more`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4464444c16b1aa87(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_36);
	return res;
}

/// `consolidate_rowsout_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i448dd56910390e41(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2e8a740feb0b898f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib593f34075ff0641(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t21: R<1> = R([vcltq_u32(t0[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			i7c09ffffac381731(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			ibb4f2519bfcb78cc(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t23 = i968918f44c0d92e5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 216);
		let t26 = i968918f44c0d92e5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t27, 216);
		let t29: R<1> = R([vaddq_u32(t25[0], t28[0])]);
		let t30 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t31: R<1> = R([vmulq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vcltq_u32(t0[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = id7d19b2a821f1be8(l, lid0, t33, t11.as_ptr() as *const u8, 0u32, x13);
			i23e93c3d74f3aeb5(l, lid0, t33, x13, t19.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x10);
		}
		let t35 = ix_on(live, t13);
		let t36 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 40);
		let t37 = idb0608be361c9111(l, lid0, live, t36);
		let t38 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t39 = i5bed1daace9e24c3(l, lid0, live, t38);
		let t40: R<1> = R([vmulq_u32(t37[0], t39[0])]);
		let t41: R<1> = R([vcltq_u32(t0[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		if any(&t42) {
			let t43 = id7d19b2a821f1be8(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = t44;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t47: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(304));
					ib772f7f6ddff1bdd(l, lid0, t46, x13, t47, x10.wrapping_add(j as u32));
				}
			} else {
				i265f59f45d26ca83(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13, t43.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `text_hex`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44b6451f94dd9343(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t1: R<1> = R([x1[0]]);
	let t2 = x0 + cat_w(t1, Z1);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = x1;
		x1 = R([vsubq_u32(x1[0], t7[0])]);
	}
	let t9: R<1> = R([vceqq_u32(x1[0], x2[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = splat(4294967295u32);
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t12 = live;
		loop {
			let t13: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			t12 = R([vandq_u32(t12[0], t13[0])]);
			if !any(&t12) { break; }
			let t14: R<1> = R([x1[0]]);
			let t15 = x0 + cat_w(t14, Z1);
			x4 = lda_u8(t15, t12);
			let t16 = splat(48u32);
			let t17: R<1> = R([vsubq_u32(x4[0], t16[0])]);
			let t18 = splat(10u32);
			let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t12[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t12[0], t19[0])]);
			{
				let t23: R<1> = R([vsubq_u32(x4[0], t16[0])]);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(32u32);
				let t25: R<1> = R([vorrq_u32(x4[0], t24[0])]);
				let t26 = splat(97u32);
				let t27: R<1> = R([vsubq_u32(t25[0], t26[0])]);
				let t28 = splat(6u32);
				let t29: R<1> = R([vcltq_u32(t27[0], t28[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t22[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t22[0], t29[0])]);
				{
					let t33: R<1> = R([vorrq_u32(x4[0], t24[0])]);
					let t34: R<1> = R([vsubq_u32(t33[0], t26[0])]);
					let t35: R<1> = R([vaddq_u32(t34[0], t18[0])]);
					t30 = R([vbslq_u32(t31[0], t35[0], t30[0])]);
				}
				{
					let t36 = splat(16u32);
					t30 = R([vbslq_u32(t32[0], t36[0], t30[0])]);
				}
				t20 = R([vbslq_u32(t22[0], t30[0], t20[0])]);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38: R<1> = R([vceqq_u32(x5[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(t12[0], t38[0])]);
			{
				let t40 = splat(4294967295u32);
				res = R([vbslq_u32(t39[0], t40[0], res[0])]);
				live = R([vbicq_u32(live[0], t39[0])]);
			}
			let t41: R<1> = R([vandq_u32(t12[0], live[0])]);
			if any(&t41) {
				let t42 = x3 * splat64(16u64);
				let t43: R<1> = R([x5[0]]);
				let t44 = t42 + cat_w(t43, Z1);
				x3 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t44[r], x3[r])));
				let t45 = lt64(splat64(4294967295u64), x3);
				let t46: R<1> = R([vandq_u32(t41[0], t45[0])]);
				{
					let t47 = splat(4294967295u32);
					res = R([vbslq_u32(t46[0], t47[0], res[0])]);
					live = R([vbicq_u32(live[0], t46[0])]);
				}
			}
			let t48: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t49 = splat(1u32);
			let t50: R<1> = R([vaddq_u32(x1[0], t49[0])]);
			let t51 = x1;
			x1 = t50;
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
		if any(&live) {
			let t52: R<1> = R([x3[0]]);
			res = R([vbslq_u32(live[0], t52[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ukl_atomic_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44b6f6fa60418a4c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let mut t2 = [0u32; 8];
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_max(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `rr_sym_text`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44f9aaa37e5201d4(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i8fda428490c5036f(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `shape_ix_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45a7f71f59c91c44(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((64u32.wrapping_add(x1.wrapping_mul(16u32)).wrapping_add(8u32).wrapping_add(x2) as u64) as usize) as *const u8).read_unaligned() as u32;
	return res;
}

/// `extra_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45ced1c6e7bab206(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t1 = i369924d78e255c9f(l, lid0, live, x0, x2);
		let mut t2: bool = t1 == 32u32;
		if t2 {
			let t3 = x1;
			x1 = x1.wrapping_sub(1u32);
			t2 = t3 == 0u32;
		}
		if t2 {
			res = (x0.wrapping_add((64u32.wrapping_add(x2.wrapping_mul(16u32)).wrapping_add(8u32) as u64) as usize) as *const u8).read_unaligned() as u32;
			return res;
		}
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `delta_work_reset`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45ec392597444c18(l: &Launch, lid0: u32, arg0: *const u8) {
	let mut x1: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x1 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), arg0);
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		(x1 as *mut u32).write_unaligned(0u32);
	}
}

/// `st_rel`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45f0b33370fd0a0b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `order_rank_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i462f6cfce40c783d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_108: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic2162f4df4cdfd21(l, lid0, live, arg0, x1, x2);
	x6_108 = (t0.as_ptr().wrapping_add(108) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = x6_108;
	}
	res = t1;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i468a533547b74c1d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia580efaaa6ebae1e(l, lid0, live, x0, x1);
	}
}

/// `order_open_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i468c0b5d5328f12c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic2162f4df4cdfd21(l, lid0, live, arg0, x1, x2);
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	res = t1;
	return res;
}

/// `wave_retract_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i469062a583e772cb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let [mut x13, mut x14, mut x15, mut x16, mut x17] = [Z1; 5];
	let mut x18 = Z2;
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i57599f15c92fd564(l, lid0, live, x11, x12, x10, (arg2.wrapping_add(12usize) as *const u32).read_unaligned());
		let t11: R<1>;
		if (4u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((4u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
			t11 = R(core::array::from_fn(|r| vld1q_u32((t12 as *const u32).add(8 * r))));
		} else {
			let mut t13 = Z1;
			if ((x10.wrapping_mul(4u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((4u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t14 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				let t15 = (4u32.wrapping_mul(4u32) as usize) * 1;
				t13 = ldj_u32(|j| t14.add(j * t15) as *const u8);
			} else {
				let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32.wrapping_mul(4u32)))]);
				let t17 = ix_on(live, t16);
				t13 = ld_u32(x12 as *const u8, t17, 1);
			}
			t11 = t13;
		}
		x14 = t11;
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vceqq_u32(x13[0], t18[0])]);
		let t20 = splat(268435455u32);
		let t21: R<1> = R([vceqq_u32(x14[0], t20[0])]);
		let t22: R<1> = R([vorrq_u32(t19[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		{
			live = R([vbicq_u32(live[0], t23[0])]);
		}
		if any(&live) {
			let t24: R<1>;
			if (4u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((4u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t25 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t24 = R(core::array::from_fn(|r| vld1q_u32((t25 as *const u32).add(8 * r))));
			} else {
				let mut t26 = Z1;
				if ((x10.wrapping_mul(4u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((4u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t27 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t28 = (4u32.wrapping_mul(4u32) as usize) * 1;
					t26 = ldj_u32(|j| t27.add(j * t28) as *const u8);
				} else {
					let t29: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32.wrapping_mul(4u32)))]);
					let t30 = ix_on(live, t29);
					t26 = ld_u32(x12 as *const u8, t30, 1);
				}
				t24 = t26;
			}
			x15 = t24;
			let t31 = splat64(x11 as usize as u64);
			x16 = i5fc9e3d704c246fd(l, lid0, live, t31, x15, 2u32);
			let t32: R<1>;
			if (4u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((4u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t33 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t32 = R(core::array::from_fn(|r| vld1q_u32((t33 as *const u32).add(8 * r))));
			} else {
				let mut t34 = Z1;
				if ((x10.wrapping_mul(4u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((4u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t35 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t36 = (4u32.wrapping_mul(4u32) as usize) * 1;
					t34 = ldj_u32(|j| t35.add(j * t36) as *const u8);
				} else {
					let t37: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32.wrapping_mul(4u32)))]);
					let t38 = ix_on(live, t37);
					t34 = ld_u32(x12 as *const u8, t38, 1);
				}
				t32 = t34;
			}
			x17 = t32;
			let t39 = splat(2u32);
			let t40: R<1> = R([vaddq_u32(t39[0], x13[0])]);
			let t41 = ix_on(live, t40);
			let t42 = arg1 as *const u32;
			let mut t43 = Z1;
			let t44 = words1(t41);
			t43 = ldj_u32(|j| t42.add(t44[j] as usize) as *const u8);
			let t45 = splat64(arg0 as usize as u64);
			x18 = i46ba30499d95dd4a(l, lid0, live, t45, t43);
			let t46 = addrs_w(x18, live);
			x19 = 0u32;
			let mut t47 = live;
			loop {
				let t48: R<1>;
				let t49 = bits(&t47);
				if t49.count_ones() <= 2 {
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
					let mut t51 = [0u32; 8];
					let mut t52 = t49;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i096e30986a79374c(l, lid0, splat(u32::MAX), x11, t50[j], 1u32);
						t51[j] = t53;
					}
					t48 = core::mem::transmute::<[u32; 8], R<1>>(t51);
				} else {
					let t54 = splat64(x11 as usize as u64);
					t48 = i5fc9e3d704c246fd(l, lid0, t47, t54, x15, 1u32);
				}
				let t55 = splat(x19);
				let t56: R<1> = R([vcltq_u32(t55[0], t48[0])]);
				t47 = R([vandq_u32(t47[0], t56[0])]);
				if !any(&t47) { break; }
				let t57 = splat64(arg0 as usize as u64);
				let t58 = splat(x19);
				let t59 = i726eb9c947aab882(l, lid0, t47, t57, x16, x17, t58);
				let t60 = bits(&t47);
				if t60.count_ones() <= 2 {
					let t61 = core::mem::transmute::<R<2>, [u32; 16]>(x18);
					let t62 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
					let t63 = core::mem::transmute::<R<2>, [u32; 16]>(t59);
					let mut t64 = t60;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t61[8 + j] as u64) << 32 | t61[j] as u64) as usize as *const u8, t62[j], x19, ((t63[8 + j] as u64) << 32 | t63[j] as u64) as i64);
					}
				} else {
					let t65 = splat(x19);
					ieada0311f9031904(l, lid0, t47, x18, x14, t65, t59);
				}
				let t66: R<1> = R([vandq_u32(t47[0], live[0])]);
				let t67 = x19;
				x19 = x19.wrapping_add(1u32);
			}
			let t68 = splat((-1i32) as u32);
			i1795bd3a2d78c4bf(l, lid0, live, x18, x14, t68);
		}
	}
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46ba30499d95dd4a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i651eefa97f099607(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `rl_head`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i470b51067f3ebedb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let mut t0: bool = x2 == 0u32;
	if !t0 {
		t0 = x2 == 4u32;
	}
	if t0 {
		res = i096e30986a79374c(l, lid0, live, x0, x1, 3u32);
		return res;
	}
	if ((x2) == (1u32)) {
		res = i096e30986a79374c(l, lid0, live, x0, x1, 2u32);
		return res;
	}
	let t1: u32;
	if ((x3) > (0i32)) {
		t1 = i096e30986a79374c(l, lid0, live, x0, x1, 3u32);
	} else {
		t1 = i096e30986a79374c(l, lid0, live, x0, x1, 2u32);
	}
	res = t1;
	return res;
}

/// `enc_slope`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i477b64830f37bf10(l: &Launch, lid0: u32, k: R<1>, x0: i64, x1: i64, x2: u32) -> i64 {
	let mut x4: bool = false;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	if ((x2) < (2u32)) {
		res = 0i64;
		return res;
	}
	let t0 = i0c3af27f6c67a55e(l, lid0, live, x1);
	let t1 = i0c3af27f6c67a55e(l, lid0, live, x0);
	let t2 = i06f9887af9339b8b(l, lid0, live, t0.as_ptr(), t1.as_ptr());
	x3_0 = (t2.as_ptr() as *const u64).read_unaligned();
	x3_8 = (t2.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x4 = x3_8 < 0i64;
	let t3 = i0c3af27f6c67a55e(l, lid0, live, 0i64);
	let mut t4 = [0u8; 16];
	(t4.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t4.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	let t5 = i06f9887af9339b8b(l, lid0, live, t3.as_ptr(), t4.as_ptr());
	let mut t6 = [0u8; 16];
	(t6.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t6.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	let t7 = i39424e0107048d74(l, lid0, live, x4, t5.as_ptr(), t6.as_ptr());
	x3_0 = (t7.as_ptr() as *const u64).read_unaligned();
	x3_8 = (t7.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x5 = x2.wrapping_sub(1u32) as u64;
	x6 = x3_0.wrapping_shl(16u64 as u32);
	x7 = x3_0.wrapping_shr(48u64 as u32);
	x8 = x7.checked_rem(x5).unwrap_or(0);
	x9 = x8.wrapping_shl(32u64 as u32) | x6.wrapping_shr(32u64 as u32);
	x10 = x9.checked_div(x5).unwrap_or(0);
	x8 = x9.checked_rem(x5).unwrap_or(0);
	x9 = x8.wrapping_shl(32u64 as u32) | (x6 & 4294967295u64);
	x11 = x10.wrapping_shl(32u64 as u32) | x9.checked_div(x5).unwrap_or(0);
	let t8: i64;
	if x4 {
		t8 = 0u64.wrapping_sub(x11) as i64;
	} else {
		t8 = x11 as i64;
	}
	res = t8;
	return res;
}

/// `row_before`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47f214bdcd4d8fcd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: R<1>, x3: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(56usize) as *const u32).read_unaligned();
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
		x6 = i5ed71a725af5884e(l, lid0, t0, x0, x1, t2);
		let t3 = splat(x5);
		x7 = i53f67c9294f978b8(l, lid0, t0, x2b, x2i, x3, t3);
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

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4804dd4dc680e9c6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iff259f092900a0ad(l, lid0, live, x0, x1, x2);
	let t1 = i8606449c724b172b(l, lid0, live, x0, t0);
	res = i40203ab05b57a920(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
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

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a277d8b419d237e(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> [[u8; 24]; 8] {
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
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	x2_8 = i5718bfe1b5c8a0ec(l, lid0, live, t3, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), x1);
	let t4 = (*x0)[1];
	x2_12 = if567056383183118(l, lid0, live, t4, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), x1);
	x2_16 = 0i32 != 0;
	let mut t5 = [[0u8; 24]; 8];
	let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); (t5[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t5[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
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

/// `chains_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ae545f91410ca3f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = i49b9bc60d0ff60ed(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i49b9bc60d0ff60ed(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `tot_a`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b515f2edafd1adb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 184);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t3, 184);
	let t5: R<1> = R([vmulq_u32(x1[0], t4[0])]);
	let t6: R<1> = R([vaddq_u32(t5[0], x2[0])]);
	let t7 = splat(6u32);
	let t8: R<1> = R([vmulq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], x3[0])]);
	let t10 = splat(128u32);
	let t11: R<1> = R([vmulq_u32(t9[0], t10[0])]);
	res = R([vaddq_u32(t2[0], t11[0])]);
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

/// `merge_digests_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b8f72cd215aa8a5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i2e8a740feb0b898f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t19 = ia88c326129157283(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = iea67eccbc5506dda(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = ib593f34075ff0641(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	i67627301c816d0a1(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bde28e73024b731(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	loop {
		if !(x4 < a0) { break; }
		let t0 = splat(x4);
		let t1 = i5ed71a725af5884e(l, lid0, live, x1, x2, t0);
		let t2 = splat64(0u64);
		x3 = i9746db4fcee249a6(l, lid0, live, t2, 0u32, x3, t1);
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4 = splat64(0u64);
	let t5 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t4, 0u32, x3, t5);
	let t6 = iota(x0i);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0b as *const u8, t7, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t8);
	let t9 = addrs_w(x5, live);
	let t10 = ix_on(live, t6);
	let t11 = ld_u64(x0b as *const u8, t10, 80);
	let t12 = t11 + splat64(632u64);
	x6 = lda_u32(t12, live);
	let t13: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t13[0], x6[0])]);
	let mut t14 = live;
	loop {
		let t15 = splat(if true { u32::MAX } else { 0 });
		t14 = R([vandq_u32(t14[0], t15[0])]);
		if !any(&t14) { break; }
		let t16: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t17: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t18 = cat_w(t16, t17);
		let t19 = x5 + t18;
		let t20: R<1>;
		let t21 = bits(&t14);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as u64 as usize as *const u8);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t20 = i37864869d0862691(l, lid0, t14, t19);
		}
		x8 = t20;
		let t26 = Z1;
		let t27: R<1> = R([vceqq_u32(x8[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t14[0], t27[0])]);
		{
			let t29 = splat(0i32 as u32);
			res = R([vbslq_u32(t28[0], t29[0], res[0])]);
			live = R([vbicq_u32(live[0], t28[0])]);
		}
		let t30: R<1> = R([vandq_u32(t14[0], live[0])]);
		if any(&t30) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t31 = t30;
			loop {
				let t32: R<1> = R([vandq_u32(vdupq_n_u32(if x10 < a0 { u32::MAX } else { 0 }), x9[0])]);
				t31 = R([vandq_u32(t31[0], t32[0])]);
				if !any(&t31) { break; }
				let t33 = ix_on(t31, t6);
				let t34 = ld_u64(x0b as *const u8, t33, 80);
				let t35 = splat(1u32);
				let t36: R<1> = R([vsubq_u32(x8[0], t35[0])]);
				let t37: R<2>;
				let t38 = bits(&t31);
				if t38.count_ones() <= 2 {
					let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
					let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t36);
					let mut t41 = [0u32; 16];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], x10);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[8 + j] = (t44 >> 32) as u32;
					}
					t37 = core::mem::transmute::<[u32; 16], R<2>>(t41);
				} else {
					let t45 = splat(x10);
					t37 = ida10d64194e4ab8c(l, lid0, t31, t34, t36, t45);
				}
				let t46 = splat(x10);
				let t47 = i5ed71a725af5884e(l, lid0, t31, x1, x2, t46);
				let t48 = eq64(t37, t47);
				x9 = R([vbslq_u32(t31[0], t48[0], x9[0])]);
				let t49: R<1> = R([vandq_u32(t31[0], live[0])]);
				let t50 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t51: R<1> = R([vandq_u32(t30[0], x9[0])]);
			if any(&t51) {
				let t52 = ix_on(t51, t6);
				let t53 = ld_u64(x0b as *const u8, t52, 80);
				let t54: R<1>;
				let t55 = bits(&t51);
				if t55.count_ones() <= 2 {
					let t56 = core::mem::transmute::<R<2>, [u32; 16]>(t53);
					let t57 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t58 = [0u32; 8];
					let mut t59 = t55;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j]);
						t58[j] = t60 as u32;
					}
					t54 = core::mem::transmute::<[u32; 8], R<1>>(t58);
				} else {
					t54 = icf1759c879d72208(l, lid0, t51, t53, x7);
				}
				res = R([vbslq_u32(t51[0], t54[0], res[0])]);
				live = R([vbicq_u32(live[0], t51[0])]);
			}
		}
		let t61: R<1> = R([vandq_u32(t14[0], live[0])]);
		let t62 = splat(1u32);
		let t63: R<1> = R([vaddq_u32(x7[0], t62[0])]);
		x7 = R([vandq_u32(t63[0], x6[0])]);
		t14 = R([vandq_u32(t14[0], live[0])]);
	}
	res
}

/// `clif_rows_width`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c0345905153113b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	x5 = icfa297f5b042d1cb(l, lid0, live, x0, x3, x4);
	x6 = (x0.wrapping_add((x5 as u64) as usize) as *const u32).read_unaligned();
	res = x6;
	return res;
}

/// `merge_enckeys_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c63e6bc559bb054(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = i8529fe52b165be2c(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_76 = (t5.as_ptr().wrapping_add(76) as *const u32).read_unaligned();
	x9_92 = (t5.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = 2u32.wrapping_mul(x9_76).wrapping_mul(x9_92);
	}
	res = t7;
	return res;
}

/// `own_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c9e20c4cdd79149(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 72]; 8] {
	let mut x2 = [[0u8; 72]; 8];
	let mut live = k;
	let mut res: [[u8; 72]; 8] = [[0u8; 72]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 72));
	let t3 = i90a502af94061c4f(l, lid0, live, 560u32);
	let t4 = splat64(x1.wrapping_add((t3 as u64) as usize) as usize as u64);
	let t5 = words1(t1);
	stj_u64(live, t4, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t5[j] as usize * 72));
	let t6 = splat((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t7 = words1(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t7[j] as usize * 72));
	let t8 = iota(x0i);
	let t9 = ix_on(live, t8);
	let t10 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t9, 40);
	let t11 = ia88c326129157283(l, lid0, live, x1, t10);
	let t12 = ix_on(live, t1);
	let t13 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(60u64 as usize) as *const u8, t12, 64);
	let t14 = words1(t1);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t14[j] as usize * 72));
	let t15 = ix_on(live, t8);
	let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 40);
	let t17 = t16 + splat64(12u64);
	let t18 = lda_u32(t17, live);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
	let t21: R<1> = R([vshrq_n_u32::<31>(t20[0])]);
	let t22 = words1(t1);
	stj_u8(live, t21, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t22[j] as usize * 72));
	let t23 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t23[j] != 0 { core::ptr::copy((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), ((x2.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(72)) as *mut u8, 40); } }
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(72)) as *const [u8; 72]).read_unaligned(); } }
	return res;
}

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce7fc3f2b7fd128(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iff269e26c8f9e34e(l, lid0, live, x0, x1, x2);
	res = iee3a3e14b9716773(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `change_rows_change_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce8aae76d67fdb1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce8cec11fe88405(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i4f52d341ecedc41c(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `i128_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d053d48d59f3043(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	let t0 = i372f517e2ef7337d(l, lid0, live, x0b, x0i, x1b, x1i);
	let t1 = i927d5541c11323ba(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `rec_a`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d3fc0f9a8c091bd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(88usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `ch_loc_src`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d7abf1f3b9c786e(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `clif_rows_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d811ae6bb673851(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [Z1; 11];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x3 = t0;
	x4 = t0;
	x3 = x1;
	x4 = x2;
	let t1 = splat(24u32);
	let t2: R<1> = R([vaddq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x0 + cat_w(t3, Z1);
	x5 = lda_u32(t4, live);
	x6 = x5;
	x7 = R([vaddq_u32(x3[0], t1[0])]);
	let t5 = splat(18446744073709551608u64 as u32);
	x8 = R([vandq_u32(x7[0], t5[0])]);
	let t6 = splat(8u32);
	x9 = R([vmulq_u32(x6[0], t6[0])]);
	x10 = R([vaddq_u32(x8[0], x9[0])]);
	x11 = x4;
	let t7 = splat(776u32);
	x12 = R([vmulq_u32(x11[0], t7[0])]);
	x13 = R([vaddq_u32(x10[0], x12[0])]);
	res = x13;
	return res;
}

/// `k0_pass_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4db5e78005996df0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = i061bd83fd2f3be87(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i061bd83fd2f3be87(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `own_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4dd30a4097cfd1d6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x3, mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [Z1; 7];
	let [mut x4, mut x7, mut x11, mut x13] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t1, 80);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t3, 80);
	let t5: R<1> = R([vceqq_u32(t2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(4294967295u32);
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x1b as *const u8, t8, 80);
		let t10 = t9 + splat64(36u64);
		let t11 = lda_u32(t10, live);
		let t12 = Z1;
		let t13: R<1> = R([vceqq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			x3 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t15, 80);
			let mut t16 = t14;
			loop {
				let t17 = ix_on(t16, t0);
				let t18 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t17, 80);
				let t19: R<1> = R([vcltq_u32(x3[0], t18[0])]);
				t16 = R([vandq_u32(t16[0], t19[0])]);
				if !any(&t16) { break; }
				let t20 = i9f4a00b5f101dfef(l, lid0, t16, x0b, x0i, x1b, x1i, x3, x2);
				let t21: R<1> = R([vandq_u32(t16[0], t20[0])]);
				{
					res = R([vbslq_u32(t21[0], x3[0], res[0])]);
					live = R([vbicq_u32(live[0], t21[0])]);
				}
				let t22: R<1> = R([vandq_u32(t16[0], live[0])]);
				let t23 = splat(1u32);
				let t24: R<1> = R([vaddq_u32(x3[0], t23[0])]);
				let t25 = x3;
				x3 = t24;
				t16 = R([vandq_u32(t16[0], live[0])]);
			}
			let t26: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t26) {
				let t27 = splat(4294967295u32);
				res = R([vbslq_u32(t26[0], t27[0], res[0])]);
				live = R([vbicq_u32(live[0], t26[0])]);
			}
		}
		if any(&live) {
			let t28 = ix_on(live, t0);
			let t29 = ld_u64(x1b as *const u8, t28, 80);
			let t30 = ix_on(live, t0);
			let t31 = ld_u64(x1b as *const u8, t30, 80);
			let t32: R<1>;
			let t33 = bits(&live);
			if t33.count_ones() <= 2 {
				let t34 = core::mem::transmute::<R<2>, [u32; 16]>(t31);
				let mut t35 = [0u32; 8];
				let mut t36 = t33;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8, 112u32, 8u32);
					t35[j] = t37;
				}
				t32 = core::mem::transmute::<[u32; 8], R<1>>(t35);
			} else {
				let t38 = splat(112u32);
				t32 = i9b1c3f4b861184ea(l, lid0, live, t31, t38, 8u32);
			}
			let t39: R<1> = R([t32[0]]);
			x4 = t29 + cat_w(t39, Z1);
			let t40 = addrs_w(x4, live);
			let t41 = x4 + splat64(0u64);
			let t42: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(0u64 as u64 as usize));
			x5 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t43 = x4 + splat64(4u64);
			let t44: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(4u64 as u64 as usize));
			let t45 = ldj_u32(|j| (t44[j] as *const u8) as *const u8);
			let t46: R<1> = R([vcneq_u32(t45[0], t12[0])]);
			let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
			if any(&t47) {
				let t48 = x4 + splat64(8u64);
				let t49: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(8u64 as u64 as usize));
				x6 = ldj_u16(|j| (t49[j] as *const u8) as *const u8);
				x7 = i218fe4c6db533ea3(l, lid0, t47, x0b, x0i, x2, x6);
				let t50 = ix_on(t47, t0);
				x8 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t50, 80);
				let t51 = ix_on(t47, t0);
				x9 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t51, 80);
				let mut t52 = t47;
				loop {
					let t53: R<1> = R([vcltq_u32(x8[0], x9[0])]);
					t52 = R([vandq_u32(t52[0], t53[0])]);
					if !any(&t52) { break; }
					let t54: R<1> = R([vaddq_u32(x8[0], x9[0])]);
					x10 = R([vshlq_u32(t54[0], vdupq_n_s32(-1))]);
					let t55 = ie6dfbb56dc12d7be(l, lid0, t52, x1b, x1i, x10, x6);
					let t56 = lt64s(t55, x7);
					let t57: R<1> = R([vandq_u32(t52[0], t56[0])]);
					{
						let t58 = splat(1u32);
						let t59: R<1> = R([vaddq_u32(x10[0], t58[0])]);
						x8 = R([vbslq_u32(t57[0], t59[0], x8[0])]);
					}
					let t60: R<1> = R([vbicq_u32(t52[0], t56[0])]);
					{
						x9 = R([vbslq_u32(t60[0], x10[0], x9[0])]);
					}
				}
				let mut t61 = t47;
				loop {
					let t62 = ix_on(t61, t0);
					let t63 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t62, 80);
					let t64: R<1> = R([vcltq_u32(x8[0], t63[0])]);
					let t65: R<1> = R([vandq_u32(t61[0], t64[0])]);
					let mut t66: R<1> = t64;
					if any(&t65) {
						let t67 = ie6dfbb56dc12d7be(l, lid0, t65, x1b, x1i, x8, x6);
						let t68 = eq64(t67, x7);
						t66 = R([vbslq_u32(t65[0], t68[0], t66[0])]);
					}
					t61 = R([vandq_u32(t61[0], t66[0])]);
					if !any(&t61) { break; }
					let t69 = i9f4a00b5f101dfef(l, lid0, t61, x0b, x0i, x1b, x1i, x8, x2);
					let t70: R<1> = R([vandq_u32(t61[0], t69[0])]);
					{
						res = R([vbslq_u32(t70[0], x8[0], res[0])]);
						live = R([vbicq_u32(live[0], t70[0])]);
					}
					let t71: R<1> = R([vandq_u32(t61[0], live[0])]);
					let t72 = splat(1u32);
					let t73: R<1> = R([vaddq_u32(x8[0], t72[0])]);
					let t74 = x8;
					x8 = t73;
					t61 = R([vandq_u32(t61[0], live[0])]);
				}
				let t75: R<1> = R([vandq_u32(t47[0], live[0])]);
				if any(&t75) {
					let t76 = splat(4294967295u32);
					res = R([vbslq_u32(t75[0], t76[0], res[0])]);
					live = R([vbicq_u32(live[0], t75[0])]);
				}
			}
			if any(&live) {
				x11 = splat64(2611923443488327891u64);
				x12 = 0u32;
				let mut t77 = live;
				loop {
					let t78 = splat(x12);
					let t79: R<1> = R([vcltq_u32(t78[0], x5[0])]);
					t77 = R([vandq_u32(t77[0], t79[0])]);
					if !any(&t77) { break; }
					let t80 = ix_on(t77, t0);
					let t81 = ld_u64(x1b as *const u8, t80, 80);
					let t82 = x4 + splat64(8u64);
					let t83: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(8u64 as u64 as usize));
					let t84 = t82 + splat64(2u32.wrapping_mul(x12) as u64);
					let t85: [usize; 8] = core::array::from_fn(|j| t83[j].wrapping_add((2u32.wrapping_mul(x12) as u64) as u64 as usize));
					let t86 = ldj_u16(|j| (t85[j] as *const u8) as *const u8);
					let t87 = i218fe4c6db533ea3(l, lid0, t77, x0b, x0i, x2, t86);
					let t88: R<2>;
					let t89 = bits(&t77);
					if t89.count_ones() <= 2 {
						let t90 = core::mem::transmute::<R<2>, [u32; 16]>(t81);
						let t91 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
						let t92 = core::mem::transmute::<R<2>, [u32; 16]>(t87);
						let mut t93 = [0u32; 16];
						let mut t94 = t89;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t90[8 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8, 0u32, (t91[8 + j] as u64) << 32 | t91[j] as u64, (t92[8 + j] as u64) << 32 | t92[j] as u64);
							let t96: u64 = t95;
							t93[j] = t96 as u32;
							t93[8 + j] = (t96 >> 32) as u32;
						}
						t88 = core::mem::transmute::<[u32; 16], R<2>>(t93);
					} else {
						t88 = i9746db4fcee249a6(l, lid0, t77, t81, 0u32, x11, t87);
					}
					x11 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t88[r], x11[r])));
					let t97: R<1> = R([vandq_u32(t77[0], live[0])]);
					let t98 = x12;
					x12 = x12.wrapping_add(1u32);
				}
				let t99 = ix_on(live, t0);
				let t100 = ld_u64(x1b as *const u8, t99, 80);
				let t101: R<2>;
				let t102 = bits(&live);
				if t102.count_ones() <= 2 {
					let t103 = core::mem::transmute::<R<2>, [u32; 16]>(t100);
					let t104 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
					let mut t105 = [0u32; 16];
					let mut t106 = t102;
					while t106 != 0 {
						let j = t106.trailing_zeros() as usize;
						t106 &= t106 - 1;
						let t107 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, 0u32, 0u32, (t104[8 + j] as u64) << 32 | t104[j] as u64);
						let t108: u64 = t107;
						t105[j] = t108 as u32;
						t105[8 + j] = (t108 >> 32) as u32;
					}
					t101 = core::mem::transmute::<[u32; 16], R<2>>(t105);
				} else {
					t101 = ic27d7adb93d375ca(l, lid0, live, t100, 0u32, 0u32, x11);
				}
				x13 = t101;
				x14 = 0u32;
				let mut t109 = live;
				loop {
					let t110: R<1> = R([x13[0]]);
					let t111 = splat(x14);
					let t112: R<1> = R([vcltq_u32(t111[0], t110[0])]);
					t109 = R([vandq_u32(t109[0], t112[0])]);
					if !any(&t109) { break; }
					let t113 = ix_on(t109, t0);
					let t114 = ld_u64(x1b as *const u8, t113, 80);
					let t115 = shr64(x13, 32u64 as u32);
					let t116: R<1> = R([t115[0]]);
					let t117 = splat(x14);
					let t118: R<1> = R([vaddq_u32(t116[0], t117[0])]);
					let t119: R<1>;
					let t120 = bits(&t109);
					if t120.count_ones() <= 2 {
						let t121 = core::mem::transmute::<R<2>, [u32; 16]>(t114);
						let t122 = core::mem::transmute::<R<1>, [u32; 8]>(t118);
						let mut t123 = [0u32; 8];
						let mut t124 = t120;
						while t124 != 0 {
							let j = t124.trailing_zeros() as usize;
							t124 &= t124 - 1;
							let t125 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, 0u32, 0u32, t122[j]);
							t123[j] = t125;
						}
						t119 = core::mem::transmute::<[u32; 8], R<1>>(t123);
					} else {
						t119 = ibaa008ab1e0cd56f(l, lid0, t109, t114, 0u32, t12, t118);
					}
					x15 = t119;
					let t126 = i9f4a00b5f101dfef(l, lid0, t109, x0b, x0i, x1b, x1i, x15, x2);
					let t127: R<1> = R([vandq_u32(t109[0], t126[0])]);
					{
						res = R([vbslq_u32(t127[0], x15[0], res[0])]);
						live = R([vbicq_u32(live[0], t127[0])]);
					}
					let t128: R<1> = R([vandq_u32(t109[0], live[0])]);
					let t129 = x14;
					x14 = x14.wrapping_add(1u32);
					t109 = R([vandq_u32(t109[0], live[0])]);
				}
				if any(&live) {
					let t130 = splat(4294967295u32);
					res = R([vbslq_u32(live[0], t130[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `house_probe_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e08250c9b31b211(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e0b300a0bb2f78c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i339977a5a530a9c8(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = i6916e5a333186ecc(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i8606449c724b172b(l, lid0, t4, x0, x6);
			let t7 = ia78093b078aa8657(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `text_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e49c56be9947465(l: &Launch, lid0: u32, x0: *const u8) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x1 = splat(a0);
	let t0 = Z1;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = i40fa696889852631(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3: R<1> = R([vcneq_u32(t2[0], t0[0])]);
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t3[0], t5[0])]);
		t1 = R([vandq_u32(t1[0], t6[0])]);
		if !any(&t1) { break; }
		let t7: R<1> = R([vaddq_u32(x4[0], x3[0])]);
		x4 = R([vbslq_u32(t1[0], t7[0], x4[0])]);
	}
	res = x4;
	return res;
}

/// `k0_pass_docs_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e4e09772ec9ec45(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i57debe07090db760(l, lid0, live, arg0, x2);
	res = iedeb8262966b3b5c(l, lid0, live, t0);
	return res;
}

/// `st_side`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e7f85ed6c92bde8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5: R<1> = R([vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t6 = splat(255u32);
	res = R([vandq_u32(t5[0], t6[0])]);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e99dd696fd2ddd3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i1f5086f597907bbb(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = iff84610868c66a6c(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<2>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		t4 = i22e1dc45614ecf98(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9: R<1> = R([vsubq_u32(x1[0], t8[0])]);
		let t10 = splat64(a4 as usize as u64);
		t4 = i87ee83fcd475e0d9(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `rel_end`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ea0ba58beddf592(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i802454d4e888592b(l, lid0, live, x0);
	let t1 = i4fc4a558b1a67e64(l, lid0, live, x0, 0u32);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `sk_end_few`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ea6c23c99a3b0f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: i64 = 0;
	let mut x4: u32 = 0;
	let mut x5: bool = false;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & (!4096i64.wrapping_sub(1i64));
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = i0811a12302195364(l, lid0, live, x1);
	x6 = i0811a12302195364(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let mut t0: bool = x5;
		if t0 {
			t0 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() >= x3;
		}
		let mut t1: bool = t0;
		if t1 {
			t1 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x3) < 4096i64;
		}
		x5 = t1;
		let mut t2: bool = x6;
		if t2 {
			let t3: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			t2 = i0811a12302195364(l, lid0, live, t3);
		}
		x6 = t2;
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	if x5 {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			(x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
			let t5 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		(x0.wrapping_add(24usize) as *mut i64).write_unaligned(x3);
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
		(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t6: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t6 = 1u32;
			} else {
				t6 = 0u32;
			}
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t6 as u64));
			(x0.wrapping_add(2384usize).wrapping_add((((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x3) as u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64)));
			let t7 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t8 = i6872a027d986fbe8(l, lid0, live, x0, x1, x2);
		(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
		(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
	} else {
		if x6 {
			i81cd153d6211179d(l, lid0, live, x0);
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t9: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t10: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i35b2ba8b658743f1(l, lid0, live, x0, t9, t10);
				let t11 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t12 = id4f92de0a7d7b1fd(l, lid0, live, x0, x1, x2);
		} else {
			i799eab891560be4c(l, lid0, live, x0);
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t13: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t14: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i5762d2261d77eb42(l, lid0, live, x0, t13, t14);
				let t15 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			i5762d2261d77eb42(l, lid0, live, x0, x1, x2);
			id69a61805849c379(l, lid0, live, x0);
		}
	}
}

/// `wv_counts`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ea844f3aceed192(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32) -> R<1> {
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = i2aa5136ac93be583(l, lid0, live, x0, x1, x2, x3, x4);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x5[0], t0[0])]);
	let t2: R<1> = R([vbicq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t7 = [0u32; 8];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x2, t6[j], 0u32);
				t7[j] = t9;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = splat64(x2 as usize as u64);
			let t11 = Z1;
			t4 = i5eb6b67aede8ef98(l, lid0, t2, t10, x3, t11);
		}
		let t12 = ix_on(t2, t4);
		let t13 = ld_u32(x2 as *const u8, t12, 1);
		let t14: R<1>;
		let t15 = bits(&t2);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = iefafc038501827ae(l, lid0, splat(u32::MAX), x0, t16[j], x4);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			t14 = i1a84fe774798b209(l, lid0, t2, t20, t13, x4);
		}
		let t21: R<1>;
		let t22 = bits(&t2);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
			let mut t24 = [0u32; 8];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), x0, t23[j]);
				t24[j] = if t26 { u32::MAX } else { 0 };
			}
			t21 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t21 = i36f19773a14b0ea0(l, lid0, t2, x0, t14);
		}
		let t27: R<1> = R([vmvnq_u32(t21[0])]);
		t3 = R([vbslq_u32(t2[0], t27[0], t3[0])]);
	}
	let t28: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		res = R([vbslq_u32(t28[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t28[0])]);
	}
	if any(&live) {
		let t29: R<1>;
		let t30 = bits(&live);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t31[j], 7u32);
				t32[j] = t34;
			}
			t29 = core::mem::transmute::<[u32; 8], R<1>>(t32);
		} else {
			let t35 = splat64(x1 as usize as u64);
			t29 = i5fc9e3d704c246fd(l, lid0, live, t35, x5, 7u32);
		}
		res = R([vbslq_u32(live[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ec86d69a5b60717(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(1u32);
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3 = splat(2u32);
		let t4: R<1> = R([vceqq_u32(x1[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
		if any(&t5) {
			let t6: R<1>;
			let t7 = bits(&t5);
			if t7.count_ones() <= 2 {
				let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t9 = [0u32; 8];
				let mut t10 = t7;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = i4340704f39043bdc(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(168)), t8[j]);
					t9[j] = vgetq_lane_u32::<0>(t11[0]);
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t9);
			} else {
				let t12 = iota(x0i);
				let t13: R<1> = R([vmulq_u32(t12[0], vdupq_n_u32(168))]);
				let t14: R<1> = R([vmulhiq_u32(t12[0], vdupq_n_u32(168))]);
				let t15 = cat_w(lo(t13), lo(t14));
				let t16 = splat64(x0b as usize as u64) + t15;
				let t17 = cat_w(lo(t16), hi(t16));
				t6 = i2089b3824962714d(l, lid0, t5, t17, x2);
			}
			res = R([vbslq_u32(t5[0], t6[0], res[0])]);
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		if any(&live) {
			let t18 = splat(3u32);
			let t19: R<1> = R([vceqq_u32(x1[0], t18[0])]);
			let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
			{
				let t21 = Z1;
				res = R([vbslq_u32(t20[0], t21[0], res[0])]);
				live = R([vbicq_u32(live[0], t20[0])]);
			}
			if any(&live) {
				let t22 = splat(4294967295u32);
				res = R([vbslq_u32(live[0], t22[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `side_b`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ecaf2ebb6448d25(l: &Launch, lid0: u32, k: R<1>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(24usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `runs_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f183bad7316eb74(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	let t0: i64;
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		t0 = (x0.wrapping_add(x3.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *const i64).read_unaligned();
	} else {
		t0 = (x0.wrapping_add(x3.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned() as i64;
	}
	res = t0;
	return res;
}

/// `consolidate_seal_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f2a48a2ea6d3d24(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = if8f9aedd80c5c525(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i69f60da5feb217b2(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t14: bool = 1i32 != 0;
		if t14 {
			t14 = ((t11.as_ptr().wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(340usize) as *const u32).read_unaligned() != 0u32;
		}
		if t14 {
			i0826f4db77f54f51(l, lid0, live, t13.as_ptr(), 5u32);
		}
		let t15 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if !(t15) {
			i43b050164629515a(l, lid0, live, t11.as_ptr(), x13);
		}
		let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i829ce516c3874bad(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t16);
		let t17 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if !(t17) {
			(arg5.wrapping_add(93u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x13.wrapping_add(320usize) as *const u64).read_unaligned() as u32);
		}
		let t18 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if t18 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

