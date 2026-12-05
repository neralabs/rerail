//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `anti_rows_header_items_inner`.
pub(super) unsafe fn id04ead998ed0a663(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1eaebd08e07f1f6f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1eaebd08e07f1f6f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_join_scan_items_inner`.
pub(super) unsafe fn id050ae29daf7b891(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i9e68a010a06d1685(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9e68a010a06d1685(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `po_kind`.
pub(super) unsafe fn id06cf0b47b578b64(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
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
	let t5 = if325b24a298b10d1(l, lid0, live, x0, t2, t4, x2);
	let t6 = splat64(a0 as usize as u64);
	let t7 = splat(a1);
	let t8 = splat(4u32);
	res = i6fd4fd02b9903dc0(l, lid0, live, t6, t7, t5, t8);
	return res;
}

/// `clif_col_at`.
pub(super) unsafe fn id08793eb1f8b5ee0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x14: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x12, mut x13, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33] = [Z2; 22];
	let [mut x9, mut x10, mut x11, mut x15, mut x16, mut x17, mut x18] = [Z4; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = ix_on(live, x4);
	x7 = ld_u32(x0 as *const u8, t1, 1);
	x8 = x5;
	x9 = cat_w(lo(x6), Z2);
	let t2 = splat(63u32);
	let t3 = x8 & t2;
	let t4: R<2> = lo(t3);
	x10 = shrv64(x9, t4);
	x11 = x10 + splat64(1u64);
	x12 = i0cfeab65699c236e(l, lid0, live, x11);
	x13 = t2 - x12;
	x14 = 1u64;
	let t5 = x13 & t2;
	let t6: R<2> = lo(t5);
	x15 = shlv64(splat64(x14), t6);
	x16 = x15 + splat64(18446744073709551615u64);
	let t7 = x8 & t2;
	let t8: R<2> = lo(t7);
	x17 = shlv64(x16, t8);
	x18 = x9 - x17;
	x19 = x8 + x13;
	let t9 = splat(18446744073709551614u64 as u32);
	x20 = x19 + t9;
	let t10 = x20 & t2;
	let t11: R<2> = lo(t10);
	let t12 = shrv64(x18, t11);
	x21 = lo(t12);
	let t13: R<2>;
	if ((2u32) < (32u32)) {
		t13 = R(core::array::from_fn(|r| vshlq_u32(x13[r], vdupq_n_s32((2u32 & 31) as i32))));
	} else {
		t13 = t0;
	}
	x22 = t13;
	x23 = x22 + x21;
	let t14 = x20 & t2;
	let t15 = splat(32u32);
	let t16 = clt_r(t14, t15);
	let mut t17 = Z2;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		let t20 = splat(31u32);
		let t21 = x20 & t20;
		let t22 = splat(x14 as u32);
		let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(t22[r], vreinterpretq_s32_u32(vandq_u32(t21[r], vdupq_n_u32(31))))));
		t17 = bsl_r(t18, t23, t17);
	}
	{
		t17 = bsl_r(t19, t0, t17);
	}
	x24 = t17;
	let t24 = splat(18446744073709551615u64 as u32);
	x25 = x24 + t24;
	let t25: R<2> = lo(x18);
	x26 = t25 & x25;
	let t26: R<2>;
	if ((3u32) < (32u32)) {
		t26 = R(core::array::from_fn(|r| vshlq_u32(x23[r], vdupq_n_s32((3u32 & 31) as i32))));
	} else {
		t26 = t0;
	}
	x27 = t26;
	x28 = x4 + x27;
	let t27 = splat(8u32);
	let t28 = x28 + t27;
	let t29 = ix_on(live, t28);
	x29 = ld_u32(x0 as *const u8, t29, 1);
	x30 = x4 + x29;
	x31 = x7;
	x32 = x26 * x31;
	x33 = x30 + x32;
	res = x33;
	return res;
}

/// `merge_ranks_items_n`.
pub(super) unsafe fn id0a9b459a338ba53(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6: u32 = ((t2.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t7 = i77d0fa05e70b412e(l, lid0, live, t6, t5);
		let t8 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t9 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t10 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t11: u32 = (t8.as_ptr() as *const u32).read_unaligned().wrapping_add((t9.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t10);
		t4 = i77d0fa05e70b412e(l, lid0, live, t7, t11);
	}
	res = t4;
	return res;
}

/// `merge_enckeys_items_n`.
pub(super) unsafe fn id0b6469bcced0963(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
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
	x9_76 = (t5.as_ptr().wrapping_add(76) as *const u32).read_unaligned();
	x9_92 = (t5.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = 2u32.wrapping_mul(x9_76).wrapping_mul(x9_92);
	}
	res = t7;
	return res;
}

/// `consolidate_encwords_items_inner`.
pub(super) unsafe fn id0d59c27dd792088(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i123c91d7d355733f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i123c91d7d355733f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `own_len`.
pub(super) unsafe fn id0f7700759e2e227(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = (a1.wrapping_add(4usize) as *const u32).read_unaligned();
	} else {
		t0 = iab27b13fd62717fc(l, lid0, live, a2, a3);
	}
	res = t0;
	return res;
}

/// `merge_encruns_items_n`.
pub(super) unsafe fn id1724fbced14a698(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_80: u32 = 0;
	let mut x9_88: u32 = 0;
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
	x9_80 = (t5.as_ptr().wrapping_add(80) as *const u32).read_unaligned();
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_88) > (1u32)) {
			t8 = x9_88;
		} else {
			t8 = 1u32;
		}
		t7 = x9_80.wrapping_mul(t8);
	}
	res = t7;
	return res;
}

/// `merge_count_items_inner`.
pub(super) unsafe fn id1811580928231a7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ia9308fac009e553a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia9308fac009e553a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_lower_fn`.
pub(super) unsafe fn id1dbc8c2be39cb56(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<4>, x6: R<2>, x7: &mut R<2>, x8: &mut R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x26: u32 = 0;
	let [mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x27, mut x28, mut x29, mut x30, mut x32, mut x33, mut x34] = [Z2; 21];
	let [mut x9, mut x10, mut x11, mut x31] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x9 = i1402d12c24b15e5d(l, lid0, live, x0, x6);
	x10 = ic73746ec1e691f71(l, lid0, live, x0, x6);
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(5u32);
	x11 = i6fd4fd02b9903dc0(l, lid0, live, t0, t1, x6, t2);
	x12 = i0fef4c6c6236848c(l, lid0, live, x0, x4, x5, x9, x10);
	let t3 = splat(4294967295u32);
	x15 = t3;
	let t4 = i57119e23a1124164(l, lid0, live, x0, x1, x2, x3, x4, x5, x6, x12, &mut x13, &mut x14);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	if any(&t6) {
		let t8 = splat64(x1 as usize as u64);
		let t9 = i0d420631e252521f(l, lid0, t6, t8, x11, x12, x13, x14, &mut x15);
		t5 = bsl_r(t6, t9, t5);
	}
	{
		t5 = bsl_r(t7, t3, t5);
	}
	x16 = t5;
	let t10 = ceq_r(x16, t3);
	let t11 = live & t10;
	if any(&t11) {
		let t12 = Z2;
		let t13 = ceq_r(x12, t12);
		let mut t14 = Z2;
		let t15 = t11 & t13;
		let t16 = t11 & !t13;
		{
			t14 = bsl_r(t15, t12, t14);
		}
		{
			let t17 = splat(1u32);
			let t18 = x12 - t17;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19: R<2>;
		let t20 = bits(&t11);
		if t20.count_ones() <= 2 {
			let t21 = words4(x11);
			let t22 = words2(t14);
			let mut t23 = [0u32; 8];
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i92611b1ec76e9bd8(l, lid0, splat(u32::MAX), x1, ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64, t22[j]);
				t23[j] = t25;
			}
			t19 = regs2(t23);
		} else {
			let t26 = splat64(x1 as usize as u64);
			t19 = if72a98c97f8e5843(l, lid0, t11, t26, x11, t14);
		}
		let t27 = ceq_r(t19, t3);
		let mut t28 = Z2;
		let t29 = t11 & t27;
		let t30 = t11 & !t27;
		{
			let t31 = splat(10u32);
			t28 = bsl_r(t29, t31, t28);
		}
		{
			let t32 = splat(11u32);
			t28 = bsl_r(t30, t32, t28);
		}
		res = bsl_r(t11, t28, res);
		live = live & !t11;
	}
	if any(&live) {
		let t33 = splat(1u32);
		x17 = x12 - t33;
		let t34: R<2>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = words2(x15);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = ie4851592b68287c0(l, lid0, splat(u32::MAX), x1, t36[j]);
				t37[j] = if t39 { u32::MAX } else { 0 };
			}
			t34 = regs2(t37);
		} else {
			let t40 = splat64(x1 as usize as u64);
			t34 = i7a2a502e4940f35d(l, lid0, live, t40, x15);
		}
		x18 = t34;
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words2(x15);
			let mut t44 = [0u32; 8];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i7a8b4ad1ad1316b6(l, lid0, splat(u32::MAX), x1, t43[j]);
				t44[j] = t46;
			}
			t41 = regs2(t44);
		} else {
			t41 = i3bfed2004a3b58a6(l, lid0, live, x1, x15);
		}
		x19 = t41;
		x20 = x17;
		x21 = splat(528u32);
		x22 = x17;
		let t47 = Z2;
		let t48 = cne_r(x16, t47);
		let t49 = live & t48;
		{
			let t50 = t33 + x16;
			let t51: R<2>;
			let t52 = bits(&t49);
			if t52.count_ones() <= 2 {
				let t53 = words2(x15);
				let t54 = words2(t50);
				let mut t55 = [0u32; 8];
				let mut t56 = t52;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = i657de812c9cb1233(l, lid0, splat(u32::MAX), x1, t53[j], t54[j]);
					t55[j] = t57;
				}
				t51 = regs2(t55);
			} else {
				let t58 = splat64(x1 as usize as u64);
				t51 = i0cdd3a9a31abbbbb(l, lid0, t49, t58, x15, t50);
			}
			x23 = t51;
			let t59: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
			let t60 = splat(255u32);
			let t61 = t59 & t60;
			x19 = bsl_r(t49, t61, x19);
			let t62: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
			let t63 = splat(15u32);
			let t64 = t62 & t63;
			x20 = bsl_r(t49, t64, x20);
			let t65: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((20u32 & 31) as i32)))));
			x21 = bsl_r(t49, t65, x21);
			let t66: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((4u32 & 31) as i32)))));
			let t67 = t66 & t63;
			let t68: R<2>;
			let t69 = bits(&t49);
			if t69.count_ones() <= 2 {
				let t70 = words2(t67);
				let t71 = words2(x18);
				let mut t72 = [0u32; 8];
				let mut t73 = t69;
				while t73 != 0 {
					let j = t73.trailing_zeros() as usize;
					t73 &= t73 - 1;
					let t74 = ib913d1ed374064b3(l, lid0, splat(u32::MAX), t70[j], t71[j] != 0);
					t72[j] = t74;
				}
				t68 = regs2(t72);
			} else {
				t68 = if076ab38a54b64c7(l, lid0, t49, t67, x18);
			}
			x22 = bsl_r(t49, t68, x22);
		}
		let t75 = splat(4u32);
		let t76 = t75 * x3;
		let t77 = x2 + t76;
		let t78 = splat(9u32);
		let t79 = words2(t77);
		stj_u32(live, t78, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
		let t80: R<2> = lo(x11);
		let t81 = x3 + t33;
		let t82 = t75 * t81;
		let t83 = x2 + t82;
		let t84 = words2(t83);
		stj_u32(live, t80, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85 = x20 + t33;
		let t86 = splat(2u32);
		let t87 = x3 + t86;
		let t88 = t75 * t87;
		let t89 = x2 + t88;
		let t90 = words2(t89);
		stj_u32(live, t85, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91 = splat(3u32);
		let t92 = x3 + t91;
		let t93 = t75 * t92;
		let t94 = x2 + t93;
		let t95 = words2(t94);
		stj_u32(live, x19, |j| (x1 as *mut u8).add(t95[j] as usize * 1));
		let t96: R<2> = lo(x9);
		let t97 = x3 + t75;
		let t98 = t75 * t97;
		let t99 = x2 + t98;
		let t100 = words2(t99);
		stj_u32(live, t96, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
		let t101: R<2> = lo(x10);
		let t102 = x3 + t2;
		let t103 = t75 * t102;
		let t104 = x2 + t103;
		let t105 = words2(t104);
		stj_u32(live, t101, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
		let t106 = splat(6u32);
		let t107 = x3 + t106;
		let t108 = t75 * t107;
		let t109 = x2 + t108;
		let t110 = words2(t109);
		stj_u32(live, t3, |j| (x1 as *mut u8).add(t110[j] as usize * 1));
		let t111 = splat(7u32);
		let t112 = x3 + t111;
		let t113 = t75 * t112;
		let t114 = x2 + t113;
		let t115 = words2(t114);
		stj_u32(live, t47, |j| (x1 as *mut u8).add(t115[j] as usize * 1));
		x24 = t3;
		x25 = t47;
		x26 = 0u32;
		let mut t116 = live;
		loop {
			let t117 = splat(x26);
			let t118 = cle_r(t117, x20);
			t116 = t116 & t118;
			if !any(&t116) { break; }
			let t119 = splat(8u32);
			let t120 = x3 + t119;
			let t121 = splat(4u32.wrapping_mul(x26));
			x27 = t120 + t121;
			let t122 = t75 * x27;
			let t123 = x2 + t122;
			let t124 = words2(t123);
			stj_u32(t116, t47, |j| (x1 as *mut u8).add(t124[j] as usize * 1));
			let t125 = splat(x26);
			let t126 = ceq_r(t125, x20);
			let mut t127 = Z2;
			let t128 = t116 & t126;
			let t129 = t116 & !t126;
			{
				t127 = bsl_r(t128, t3, t127);
			}
			{
				let t130: R<2> = R(core::array::from_fn(|r| vshlq_u32(x21[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x26) & 31) as i32)))));
				let t131 = splat(15u32);
				let t132 = t130 & t131;
				t127 = bsl_r(t129, t132, t127);
			}
			x28 = t127;
			x29 = t111;
			x30 = t47;
			let t133 = splat64(0i64 as u64);
			x31 = t133;
			let t134 = splat(15u32);
			let t135 = cne_r(x28, t134);
			let t136 = t116 & t135;
			if any(&t136) {
				let t137 = splat(x26);
				let t138 = ceq_r(t137, x20);
				let mut t139 = Z2;
				let t140 = t136 & t138;
				let t141 = t136 & !t138;
				{
					t139 = bsl_r(t140, x22, t139);
				}
				if any(&t141) {
					let t142 = splat(14u32);
					let t143 = ceq_r(x28, t142);
					let mut t144 = Z2;
					let t145 = t141 & t143;
					let t146 = t141 & !t143;
					{
						t144 = bsl_r(t145, x17, t144);
					}
					if any(&t146) {
						let t147: R<2>;
						let t148 = bits(&t146);
						if t148.count_ones() <= 2 {
							let t149 = words2(x28);
							let t150 = words2(x18);
							let mut t151 = [0u32; 8];
							let mut t152 = t148;
							while t152 != 0 {
								let j = t152.trailing_zeros() as usize;
								t152 &= t152 - 1;
								let t153 = ib913d1ed374064b3(l, lid0, splat(u32::MAX), t149[j], t150[j] != 0);
								t151[j] = t153;
							}
							t147 = regs2(t151);
						} else {
							t147 = if076ab38a54b64c7(l, lid0, t146, x28, x18);
						}
						t144 = bsl_r(t146, t147, t144);
					}
					t139 = bsl_r(t141, t144, t139);
				}
				x32 = t139;
				let t154 = splat64(x1 as usize as u64);
				x33 = i16d54155c91d1f36(l, lid0, t136, x0, t154, x4, x5, x6, x32);
				let t155 = ceq_r(x33, t3);
				let mut t156 = Z2;
				let t157 = t136 & t155;
				let t158 = t136 & !t155;
				{
					t156 = bsl_r(t157, t47, t156);
				}
				if any(&t158) {
					let t159 = cat_w(lo(x33), Z2);
					let t160 = idda650566f6ef327(l, lid0, t158, x0, x4, t159, &mut x31);
					t156 = bsl_r(t158, t160, t156);
				}
				x29 = bsl_r(t136, t156, x29);
				let t161 = ceq_r(x33, t3);
				let t162 = t136 & t161;
				{
					x31 = bsl_w(t162, t133, x31);
				}
			}
			let t163 = ceq_r(x29, t33);
			let t164 = t116 & t163;
			if any(&t164) {
				let t165: R<2>;
				let t166 = bits(&t164);
				if t166.count_ones() <= 2 {
					let t167 = words2(x2);
					let t168 = words2(x27);
					let t169 = words4(x31);
					let mut t170 = [0u32; 8];
					let mut t171 = t166;
					while t171 != 0 {
						let j = t171.trailing_zeros() as usize;
						t171 &= t171 - 1;
						let t172 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t167[j], t168[j], ((t169[8 + j] as u64) << 32 | t169[j] as u64) as i64);
						t170[j] = t172;
					}
					t165 = regs2(t170);
				} else {
					t165 = i54bcb1da4862f156(l, lid0, t164, x1, x2, x27, x31);
				}
				x34 = t165;
				let t173 = cne_r(x34, t3);
				let t174 = t164 & t173;
				if any(&t174) {
					x29 = bsl_r(t174, t86, x29);
					let t175 = x34 + t33;
					let t176 = t75 * t175;
					let t177 = x2 + t176;
					let t178 = ix_on(t174, t177);
					let t179 = ld_u32(x1 as *const u8, t178, 1);
					x30 = bsl_r(t174, t179, x30);
				}
				let t180 = t164 & !t173;
				if any(&t180) {
					let t181 = splat(x26);
					let t182 = ceq_r(t181, x20);
					let t183 = t180 & t182;
					if any(&t183) {
						x24 = bsl_r(t183, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0], x24);
						let t184 = (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] + t33;
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t183, t184, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t185: R<2>;
						let t186 = bits(&t183);
						if t186.count_ones() <= 2 {
							let t187 = words2(x24);
							let mut t188 = [0u32; 8];
							let mut t189 = t186;
							while t189 != 0 {
								let j = t189.trailing_zeros() as usize;
								t189 &= t189 - 1;
								let t190 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t187[j], 253u32, 0u32);
								t188[j] = t190;
							}
							t185 = regs2(t188);
						} else {
							let t191 = splat(253u32);
							t185 = ice59b9c68fba87dd(l, lid0, t183, x24, t191, 0u32);
						}
						x30 = bsl_r(t183, t185, x30);
					}
					let t192 = t180 & !t182;
					{
						let t193 = splat(11u32);
						res = bsl_r(t192, t193, res);
						live = live & !t192;
					}
				}
			}
			let t194 = t116 & !t163;
			if any(&t194) {
				let t195 = ceq_r(x29, t106);
				let t196 = t194 & t195;
				if any(&t196) {
					let t197 = splat(x26);
					let t198 = cne_r(t197, x20);
					let t199 = t196 & t198;
					{
						let t200 = splat(11u32);
						res = bsl_r(t199, t200, res);
						live = live & !t199;
					}
				}
				let t201 = t194 & !t195;
				if any(&t201) {
					let t202 = ceq_r(x29, t47);
					let t203 = t201 & t202;
					{
						res = bsl_r(t203, t119, res);
						live = live & !t203;
					}
				}
			}
			let t204 = t116 & live;
			if any(&t204) {
				let t205 = ceq_r(x29, t86);
				let t206 = ceq_r(x29, t75);
				let t207 = t205 | t206;
				let t208 = ceq_r(x29, t2);
				let t209 = t207 | t208;
				let t210 = ceq_r(x29, t111);
				let t211 = t209 | t210;
				let t212 = t204 & t211;
				{
					let t213 = splat(1u32.wrapping_shl(x26 as u32));
					let t214 = x25 | t213;
					x25 = bsl_r(t212, t214, x25);
				}
				let t215 = t75 * x27;
				let t216 = x2 + t215;
				let t217 = words2(t216);
				stj_u32(t204, x29, |j| (x1 as *mut u8).add(t217[j] as usize * 1));
				let t218 = x27 + t33;
				let t219 = t75 * t218;
				let t220 = x2 + t219;
				let t221 = words2(t220);
				stj_u32(t204, x30, |j| (x1 as *mut u8).add(t221[j] as usize * 1));
				let t222: R<2> = lo(x31);
				let t223 = x27 + t86;
				let t224 = t75 * t223;
				let t225 = x2 + t224;
				let t226 = words2(t225);
				stj_u32(t204, t222, |j| (x1 as *mut u8).add(t226[j] as usize * 1));
				let t227 = shr64(x31, 32u64 as u32);
				let t228: R<2> = lo(t227);
				let t229 = x27 + t91;
				let t230 = t75 * t229;
				let t231 = x2 + t230;
				let t232 = words2(t231);
				stj_u32(t204, t228, |j| (x1 as *mut u8).add(t232[j] as usize * 1));
			}
			let t233 = t116 & live;
			let t234 = x26;
			x26 = x26.wrapping_add(1u32);
			t116 = t116 & live;
		}
		if any(&live) {
			let t235 = x3 + t106;
			let t236 = t75 * t235;
			let t237 = x2 + t236;
			let t238 = words2(t237);
			stj_u32(live, x24, |j| (x1 as *mut u8).add(t238[j] as usize * 1));
			let t239 = x3 + t111;
			let t240 = t75 * t239;
			let t241 = x2 + t240;
			let t242 = words2(t241);
			stj_u32(live, x25, |j| (x1 as *mut u8).add(t242[j] as usize * 1));
			let t243 = splat(8u32);
			let t244 = x3 + t243;
			let t245 = x20 + t33;
			let t246 = t75 * t245;
			let t247 = t244 + t246;
			(*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0] = bsl_r(live, t247, (*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0]);
			res = bsl_r(live, t47, res);
			live = live & !live;
		}
	}
	res
}

/// `plan_order_order_inner`.
pub(super) unsafe fn id21306d55cb363ee(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14 = Z2;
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (x11.wrapping_add(452usize) as *const u32).read_unaligned();
		let t11: R<2>;
		if (((arg2.wrapping_add(80usize) as *const u64).read_unaligned()) != (0u64)) {
			let t12: R<2>;
			if (4u32) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add((336u32).wrapping_add((1704u32).wrapping_mul(x13)))) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
				let t13 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(336u32.wrapping_add(1704u32.wrapping_mul(x13))) as usize) * 1);
				t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(4 * r))));
			} else {
				let mut t14 = Z2;
				if ((x10.wrapping_mul(4u32).wrapping_add((336u32).wrapping_add((1704u32).wrapping_mul(x13)))) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
					let t15 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(336u32.wrapping_add(1704u32.wrapping_mul(x13))) as usize) * 1);
					let t16 = (4u32 as usize) * 1;
					t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
				} else {
					let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add(336u32.wrapping_add(1704u32.wrapping_mul(x13)))), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t18 = ix_on(live, t17);
					t14 = ld_u32(x12 as *const u8, t18, 1);
				}
				t12 = t14;
			}
			t11 = t12;
		} else {
			t11 = t0;
		}
		x14 = t11;
		let t19 = ie321e516ef3e2ad4(l, lid0, live, arg0, arg2);
		let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i99fec984885a3f23(l, lid0, live, t19.as_ptr(), x11, x12, t20, t21, x14, (arg2.wrapping_add(72usize) as *const u64).read_unaligned());
	}
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn id24ad362ddeee67f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = ie75edc22f2c4ec81(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `scan_marked`.
pub(super) unsafe fn id24ae86ab81fe725(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, mut x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	if ((x3) < ((x2).wrapping_add(2u32))) {
		res = 1i32 != 0;
		return res;
	}
	x3 = x3.wrapping_sub(x2.wrapping_add(2u32));
	let t0 = i615bbdcd81715c06(l, lid0, splat(u32::MAX), x0, x3.checked_div(2u32).unwrap_or(0));
	x4 = (x1.wrapping_add(((t0 as u32).wrapping_add(4u32.wrapping_mul(x3.checked_rem(2u32).unwrap_or(0))) as u64) as usize) as *const u32).read_unaligned();
	let t1: i32;
	if (((x3).checked_rem(2u32).unwrap_or(0)) == (1u32)) {
		t1 = (x4 == 4294967295u32) as i32;
	} else {
		let mut t2: bool = x4 == 4294967295u32;
		if !t2 {
			t2 = x4 == 4294967294u32;
		}
		t1 = t2 as i32;
	}
	res = t1 != 0;
	return res;
}

/// `sk_unzigzag`.
#[inline]
pub(super) unsafe fn id27ebf0e7ff51748(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	res = (x0.wrapping_shr(1u64 as u32) as i64) ^ ((x0 & 1u64) as i64).wrapping_neg();
	return res;
}

/// `k_arity`.
pub(super) unsafe fn id282c01f3a4089c4(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1 = [0u8; 36];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x1.as_mut_ptr() as *const u8) as *mut u8, 0, 36); }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u32).write_unaligned(6u32);
	res = ((x1.as_mut_ptr() as *const u8).wrapping_add((x0 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `named_blocks_named_blocks_inner`.
pub(super) unsafe fn id28a25d9c3a2b2b2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24 = [[0u8; 12]; 8];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
	let mut x15_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let [mut x19, mut x20, mut x25, mut x26, mut x27, mut x28, mut x32, mut x29_0, mut x30_0, mut x29_4, mut x30_4] = [Z2; 11];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	x15_32 = (arg2.wrapping_add(32) as *const u32).read_unaligned();
	x15_36 = (arg2.wrapping_add(36) as *const u32).read_unaligned();
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = x15_0 as u32;
	let t15 = Z2;
	x19 = t15;
	x20 = t15;
	x21 = 0u32;
	x22 = if8e58b7d7ca0a856(l, lid0, splat(u32::MAX), arg0, x18);
	loop {
		if !(x21 < x22) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..8 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t16 = iota(0u32);
		let t17 = words2(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t17[j] as usize * 12));
		let t18 = words2(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t18[j] as usize * 12));
		let t19 = words2(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t19[j] as usize * 12));
		x25 = t15;
		let t20 = iota(x23);
		let t21 = splat(x22);
		let t22 = clt_r(t20, t21);
		let mut t23: R<2> = t22;
		if any(&t22) {
			let t24 = splat64(arg0 as usize as u64);
			let t25 = splat(x18);
			let t26 = idccc724c4e36fe89(l, lid0, t22, t24, t25, t20);
			t23 = bsl_r(t22, t26, t23);
		}
		x26 = t23;
		if any(&x26) {
			let mut t27 = [0u8; 40];
			(t27.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t27.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t27.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t27.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t27.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t27.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t27.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t27.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t27.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t28 = i8e48d5d413d6e15f(l, lid0, x26, arg0, t27.as_ptr(), t20, x24.as_mut_ptr() as *const u8, 0u32);
			x25 = bsl_r(x26, t28, x25);
		}
		let t29 = splat(1u32);
		let t30 = x25 & t29;
		let t31: R<2> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
		let t32 = t31 & t29;
		let t33 = t30 + t32;
		let t34: R<2> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32)))));
		let t35 = t34 & t29;
		x27 = t33 + t35;
		let t36 = splat(3u32);
		let t37 = x25 & t36;
		let t38 = cne_r(t37, t36);
		x28 = x26 & t38;
		let t39 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t16, 8);
		x29_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		let mut t40 = Z2;
		let t41 = !x28;
		{
			t40 = bsl_r(x28, t29, t40);
		}
		{
			t40 = bsl_r(t41, t15, t40);
		}
		let t42 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t40, x9, x10, arg8);
		x30_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t16, 8);
		x30_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		x31 = 0u32;
		x32 = t15;
		loop {
			if !(x31 < 3u32) { break; }
			let t43: R<2> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((x31 & 31) as i32)))));
			let t44 = t43 & t29;
			let t45 = cne_r(t44, t15);
			if any(&t45) {
				let t46 = x19 + x29_0;
				let t47 = x32;
				x32 = x32 - t45;
				let t48 = t46 + t47;
				let t49 = ix_on(t45, t16);
				let t50 = ld_u32((x24.as_mut_ptr() as *const u8).wrapping_add((x31 as u64).wrapping_mul(4u64) as usize) as *const u8, t49, 12);
				let t51 = bits(&t45);
				if t51.count_ones() <= 2 {
					let t52 = words2(t48);
					let t53 = words2(t50);
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						i48e67b186993ebd1(l, lid0, splat(u32::MAX), x16, t52[j], ((t53[j] as usize).wrapping_mul(1) as u64) as i64);
					}
				} else {
					let t55 = cat_w(lo(t50), Z2);
					i4ffaa5eee5fc2c74(l, lid0, t45, x16, t48, t55);
				}
			}
			let t56 = x31;
			x31 = x31.wrapping_add(1u32);
		}
		if any(&x28) {
			let t57 = x20 + x30_0;
			let t58 = splat64(arg0 as usize as u64);
			let t59 = splat(x18);
			let t60 = splat(x15_20);
			let t61 = i6fd4fd02b9903dc0(l, lid0, x28, t58, t59, t20, t60);
			let t62 = bits(&x28);
			if t62.count_ones() <= 2 {
				let t63 = words2(t57);
				let t64 = words4(t61);
				let mut t65 = t62;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					i48e67b186993ebd1(l, lid0, splat(u32::MAX), x17, t63[j], ((t64[8 + j] as u64) << 32 | t64[j] as u64) as i64);
				}
			} else {
				i4ffaa5eee5fc2c74(l, lid0, x28, x17, t57, t61);
			}
		}
		x19 = x19 + x29_4;
		x20 = x20 + x30_4;
		x21 = x21.wrapping_add(x10);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	let t66 = i13a7d9a8602fd819(l, lid0, x16, x19, x9, x10, arg8);
	let t67 = i13a7d9a8602fd819(l, lid0, x17, x20, x9, x10, arg8);
}

/// `src_item`.
pub(super) unsafe fn id297d311c1e8d014(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 312);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 312);
	let t5 = ic82fd22c545d7b01(l, lid0, live, t2, t4);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = t7 & t8;
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = t11 - t13;
		let t14: R<2>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 8];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = i90ec3571dd8c45c9(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = regs2(t16);
		} else {
			t14 = i20da1b892bfed53a(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20 = x6 + x7;
		let t21 = clt_r(x1, t20);
		let t22 = t7 & !t21;
		let mut t23: R<2> = t21;
		if any(&t22) {
			let t24 = ix_on(t22, t0);
			let t25 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t24, 312);
			let t26 = splat(x5.wrapping_add(1u32));
			let t27 = ceq_r(t26, t25);
			t23 = bsl_r(t22, t27, t23);
		}
		let t28 = t7 & t23;
		if any(&t28) {
			let t29 = cge_r(x1, x6);
			(*x3) = bsl_r(t28, t29, *x3);
			let mut t30 = Z2;
			let t31 = t28 & (*x3);
			let t32 = t28 & !(*x3);
			if any(&t31) {
				let t33 = ix_on(t31, t9);
				let t34 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t33, 80);
				let t35 = ix_on(t31, t9);
				let t36 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 80);
				let t37: R<2>;
				let t38 = bits(&t31);
				if t38.count_ones() <= 2 {
					let t39 = words4(t36);
					let mut t40 = [0u32; 8];
					let mut t41 = t38;
					while t41 != 0 {
						let j = t41.trailing_zeros() as usize;
						t41 &= t41 - 1;
						let t42 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8);
						t40[j] = t42;
					}
					t37 = regs2(t40);
				} else {
					t37 = ied1a1717c6a5b3c8(l, lid0, t31, t36);
				}
				let t43 = t37 + x1;
				let t44 = t43 - x6;
				let t45: R<4>;
				let t46 = bits(&t31);
				if t46.count_ones() <= 2 {
					let t47 = words4(t34);
					let t48 = words2(t44);
					let mut t49 = [0u32; 16];
					let mut t50 = t46;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j], 1u32);
						t49[j] = vgetq_lane_u32::<0>(t51[0]);
						t49[8 + j] = vgetq_lane_u32::<0>(t51[2]);
					}
					t45 = regs4(t49);
				} else {
					let t52 = splat(1u32);
					t45 = iafb2cfadabd7f763(l, lid0, t31, t34, t44, t52);
				}
				let t53: R<2> = lo(t45);
				t30 = bsl_r(t31, t53, t30);
			}
			if any(&t32) {
				let t54 = ix_on(t32, t9);
				let t55 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t54, 80);
				let t56 = t55 + x1;
				t30 = bsl_r(t32, t56, t30);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t28, t30, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t57 = words2(t28);
			for j in 0..8 { if t57[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t28;
		}
		let t58 = t7 & live;
		if any(&t58) {
			let t59 = x6 + x7;
			x1 = x1 - t59;
			let t60 = ix_on(t58, t0);
			let t61 = ld_u64(x0b as *const u8, t60, 312);
			let t62 = ix_on(t58, t9);
			let t63 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t62, 80);
			let t64 = ic82fd22c545d7b01(l, lid0, t58, t61, t63);
			let t65 = words2(t58);
			for j in 0..8 { if t65[j] != 0 { core::ptr::copy(((t64.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t66 = t7 & live;
		let t67 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = t7 & live;
	}
	res
}

/// `chains_count_items_n`.
#[inline]
pub(super) unsafe fn id298b33f7019bc12(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i96dd00cb5a01aa24(l, lid0, live, arg0, x2);
	return res;
}

/// `consolidate_open_items_n`.
#[inline]
pub(super) unsafe fn id299990b2b7877f5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_own_set_chain`.
pub(super) unsafe fn id2a254000957c756(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(40usize).wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, a0, a1, 0u32);
	x1 = (a0.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let t1 = i62155d9512bf46fa(l, lid0, live, a2, x1);
	let t2: u32 = (a2.wrapping_add((t1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x2 = ice037572c33bfb1c(l, lid0, live, a2, x1, t2);
	let t3 = if0a5a4c89b79c623(l, lid0, live, a2, x2);
	let mut t4: bool = t3 != 6u32;
	if !t4 {
		t4 = i6e4935fbf878fea9(l, lid0, live, a2, x2);
	}
	if t4 {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t5 = i363b06b5ed58c25c(l, lid0, live, a2, x2);
	x3 = i2b9699e1792e407b(l, lid0, live, a3, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		t8 = bsl_r(t9, t6, t8);
	}
	if any(&t10) {
		let t11: R<2>;
		let t12 = bits(&t10);
		if t12.count_ones() <= 2 {
			let t13 = words2(x3);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i32782b651db07a7e(l, lid0, splat(u32::MAX), a3, x0.wrapping_add(40usize), t13[j]);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			let t17 = splat64(a3 as usize as u64);
			t11 = i2d64cac5f5fe05c4(l, lid0, t10, t17, x0.wrapping_add(40usize), x3);
		}
		t8 = bsl_r(t10, t11, t8);
	}
	x4 = t8;
	let t18 = cne_r(x4, t6);
	let t19 = live & t18;
	let mut t20: R<2> = t18;
	if any(&t19) {
		let t21 = splat(a4.wrapping_mul(8u32));
		let t22 = t21 + x4;
		let t23: R<2>;
		let t24 = bits(&t19);
		if t24.count_ones() <= 2 {
			let t25 = words2(t22);
			let mut t26 = [0u32; 8];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), a3, t25[j]);
				t26[j] = if t28 { u32::MAX } else { 0 };
			}
			t23 = regs2(t26);
		} else {
			let t29 = splat64(a3 as usize as u64);
			t23 = i8012ae76150c141c(l, lid0, t19, t29, t22);
		}
		t20 = bsl_r(t19, t23, t20);
	}
	res = t20;
	return res;
}

/// `wave_head_size_items_inner`.
pub(super) unsafe fn id2ac22a8a2c9ecf9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i2235be93eb46b82f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2235be93eb46b82f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_atomic_store`.
#[inline]
pub(super) unsafe fn id2b74a05461dc3bb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if !any(&live) { return; }
	(x0 as *mut u32).write_unaligned(x1);
}

/// `state_count`.
pub(super) unsafe fn id2cce97ea4b626d5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: R<4>, x4: &mut R<4>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x5, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = ic82fd22c545d7b01(l, lid0, t0, t3, x5);
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		let t7 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t6, 80);
		let t8: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t7[r])));
		let t9 = t0 & t8;
		if any(&t9) {
			let t10 = t4.as_ptr() as *const u8;
			let t11 = i95b7b1a4dba09098(l, lid0, t9, t10, 0u32, x2, &mut x7, &mut x8);
			let t12 = t9 & t11;
			let mut t13: R<2> = t11;
			if any(&t12) {
				let t14 = ix_on(t12, t5);
				let t15 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t14, 80);
				let t16 = ie99917931920e144(l, lid0, t12, t15, x7, x8, x3, &mut (*x4));
				t13 = bsl_r(t12, t16, t13);
			}
			res = bsl_r(t9, t13, res);
			live = live & !t9;
		}
		let t17 = t0 & live;
		if any(&t17) {
			let t18 = ix_on(t17, t5);
			x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		}
		let t19 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t20, res);
		live = live & !live;
	}
	res
}

/// `wv_doc`.
pub(super) unsafe fn id31ae073052d1cae(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8, x4: *const u8) -> [u8; 176] {
	let mut x5 = [0u8; 176];
	let mut live = k;
	let mut res: [u8; 176] = [0u8; 176];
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
	let t11 = ie202a0027e2fa3ee(l, lid0, live, t10, t9);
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
	let t28 = ie202a0027e2fa3ee(l, lid0, live, t27, t26);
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
	let t52 = ie202a0027e2fa3ee(l, lid0, live, t51, t50);
	let t53 = i238a7e931521c78f(l, lid0, live, t11, t18, t28, t35, t42, t52, x3);
	if any(&live) { core::ptr::copy(t53.as_ptr(), (x5.as_mut_ptr() as *const u8) as *mut u8, 176); }
	((x5.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(x4);
	res = ((x5.as_mut_ptr() as *const u8) as *const [u8; 176]).read_unaligned();
	return res;
}

/// `layer_get`.
pub(super) unsafe fn id32b86ce211559fa(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 80);
	i44c231b308580042(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 80);
	let t5 = tst_r(t4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = words4(t8);
			let t15 = words2(t11);
			let t16 = words2(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = regs4(t17);
		} else {
			t12 = i1c5ec8f209decd30(l, lid0, t6, t8, t11, x2);
		}
		res = bsl_w(t6, t12, res);
		live = live & !t6;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 80);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 80);
			let t27: R<4>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = words4(t26);
				let t30 = words2(x1);
				let t31 = words2(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
				}
				t27 = regs4(t32);
			} else {
				t27 = iafb2cfadabd7f763(l, lid0, t24, t26, x1, x2);
			}
			res = bsl_w(t24, t27, res);
			live = live & !t24;
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 80);
			let t37 = splat(2u32);
			let t38 = ceq_r(t36, t37);
			let mut t39 = Z4;
			let t40 = live & t38;
			let t41 = live & !t38;
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 80);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 80);
				let t46 = x1 - t45;
				let t47: R<4>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = words4(t43);
					let t50 = words2(t46);
					let t51 = words2(x2);
					let mut t52 = [0u32; 16];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t47 = regs4(t52);
				} else {
					t47 = i80d994ca27dbd6c7(l, lid0, t40, t43, t46, x2);
				}
				t39 = bsl_w(t40, t47, t39);
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 80);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 80);
				let t60 = x1 - t59;
				let t61: R<4>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = words4(t57);
					let t64 = words2(t60);
					let t65 = words2(x2);
					let mut t66 = [0u32; 16];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[8 + j] = (t69 >> 32) as u32;
					}
					t61 = regs4(t66);
				} else {
					t61 = i65892bd76409583f(l, lid0, t41, t57, t60, x2);
				}
				t39 = bsl_w(t41, t61, t39);
			}
			res = bsl_w(live, t39, res);
			live = live & !live;
		}
	}
	res
}

/// `ukl_sg_shuffle`.
pub(super) unsafe fn id32fa7f0a36c2bff(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(7u32);
	let t1 = x1 & t0;
	let t2 = bits(&live);
	let t3 = words2(x0);
	let t4 = words2(t1);
	let mut t5 = [0u32; 8];
	for j in 0..8 { let v: u32 = match Some(t4[j] as usize & 7) { Some(s) if (t2 >> s) & 1 != 0 => t3[s], Some(_) if !false => 0, _ => 0 }; t5[j] = v; }
	res = regs2(t5);
	return res;
}

/// `rl_head`.
pub(super) unsafe fn id36ce466eb85d1b0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: i32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let mut t0: bool = x2 == 0u32;
	if !t0 {
		t0 = x2 == 4u32;
	}
	if t0 {
		res = i4e5e03d51a50f3d7(l, lid0, live, x0, x1, 3u32);
		return res;
	}
	if ((x2) == (1u32)) {
		res = i4e5e03d51a50f3d7(l, lid0, live, x0, x1, 2u32);
		return res;
	}
	let t1: u32;
	if ((x3) > (0i32)) {
		t1 = i4e5e03d51a50f3d7(l, lid0, live, x0, x1, 3u32);
	} else {
		t1 = i4e5e03d51a50f3d7(l, lid0, live, x0, x1, 2u32);
	}
	res = t1;
	return res;
}

/// `sk_reg`.
#[inline]
pub(super) unsafe fn id3920262b53e903a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shr64(x0, 56u64 as u32);
	res = lo(t0);
	return res;
}

/// `ch_reaches`.
pub(super) unsafe fn id3a6612197063f44(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x5 = 0u32;
	loop {
		if !(x5 < x1) { break; }
		let t0 = i514f7b79d3336876(l, lid0, live, x0, x5);
		(x0.wrapping_add((2592u32.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t0 & (!4u32));
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	x6 = 1i32 != 0;
	't2: loop {
		if !x6 { break; }
		x6 = 0i32 != 0;
		x7 = 0u32;
		't3: loop {
			if !(x7 < x1) { break; }
			't4: {
				let t5 = i4e1fef94810b16ec(l, lid0, live, x0, x7);
				let mut t6: bool = !t5;
				if !t6 {
					let t7 = i514f7b79d3336876(l, lid0, live, x0, x7);
					t6 = (t7 & 4u32) != 0u32;
				}
				if t6 {
					break 't4;
				}
				x8 = i197ec2fc47711bd0(l, lid0, live, x0, x2, x7);
				x9 = 0u32;
				't8: loop {
					if !(x9 < x1) { break; }
					't9: {
						let t10 = i4e1fef94810b16ec(l, lid0, live, x0, x9);
						let mut t11: bool = !t10;
						if !t11 {
							let t12 = i197ec2fc47711bd0(l, lid0, live, x0, x2, x9);
							let mut t13: bool = t12 != x3;
							if t13 {
								let t14 = i514f7b79d3336876(l, lid0, live, x0, x9);
								t13 = (t14 & 4u32) == 0u32;
							}
							t11 = t13;
						}
						let mut t15: bool = t11;
						if !t15 {
							let t16 = ifdb6d66a478e3793(l, lid0, live, x0, x2, x9, x8);
							t15 = !t16;
						}
						if t15 {
							break 't9;
						}
						let t17 = i514f7b79d3336876(l, lid0, live, x0, x7);
						(x0.wrapping_add((2592u32.wrapping_add(16u32.wrapping_mul(x7)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t17 | 4u32);
						x6 = 1i32 != 0;
						break 't8;
					}
					let t18 = x9;
					x9 = x9.wrapping_add(1u32);
				}
			}
			let t19 = x7;
			x7 = x7.wrapping_add(1u32);
		}
	}
	x10 = 0i32 != 0;
	x11 = 0u32;
	loop {
		if !(x11 < x1) { break; }
		let t20 = i514f7b79d3336876(l, lid0, live, x0, x11);
		let mut t21: bool = (t20 & 4u32) != 0u32;
		if t21 {
			let t22 = i197ec2fc47711bd0(l, lid0, live, x0, x2, x11);
			t21 = t22 == x4;
		}
		if t21 {
			x10 = 1i32 != 0;
		}
		let t23 = i514f7b79d3336876(l, lid0, live, x0, x11);
		(x0.wrapping_add((2592u32.wrapping_add(16u32.wrapping_mul(x11)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t23 & (!4u32));
		let t24 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `ic_run_start`.
pub(super) unsafe fn id3dcf45f96c227e1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(12u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(16u64);
	let t2 = lda_u32(t1, live);
	let t3 = cge_r(x1, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7: R<2>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words4(x0);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i3f7528a7f65c4592(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = ia91eaf7b013fae08(l, lid0, t5, x0);
		}
		t4 = bsl_r(t5, t7, t4);
	}
	if any(&t6) {
		let t13: R<4>;
		let t14 = bits(&t6);
		if t14.count_ones() <= 2 {
			let t15 = words4(x0);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i29b115a976c7bf8e(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8);
				let t19: u64 = t18 as usize as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t13 = regs4(t16);
		} else {
			t13 = i33587c85458ef7c7(l, lid0, t6, x0);
		}
		let t20: R<2> = lo(x1);
		let t21: R<2> = lo(x2);
		let t22 = cat_w(t20, Z2) * cat_w(t21, Z2);
		let t23: R<4>;
		let t24 = bits(&t6);
		if t24.count_ones() <= 2 {
			let t25 = words2(x2);
			let mut t26 = [0u32; 16];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t25[j]);
				let t29: u64 = t28;
				t26[j] = t29 as u32;
				t26[8 + j] = (t29 >> 32) as u32;
			}
			t23 = regs4(t26);
		} else {
			t23 = i8f3062660cf2841b(l, lid0, t6, x2);
		}
		let t30: R<4>;
		let t31 = bits(&t6);
		if t31.count_ones() <= 2 {
			let t32 = words4(t13);
			let t33 = words4(t22);
			let t34 = words4(t23);
			let mut t35 = [0u32; 16];
			let mut t36 = t31;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, (t33[8 + j] as u64) << 32 | t33[j] as u64, (t34[8 + j] as u64) << 32 | t34[j] as u64);
				let t38: u64 = t37;
				t35[j] = t38 as u32;
				t35[8 + j] = (t38 >> 32) as u32;
			}
			t30 = regs4(t35);
		} else {
			t30 = if686c342a652ee2a(l, lid0, t6, t13, t22, t23);
		}
		let t39: R<2> = lo(t30);
		t4 = bsl_r(t6, t39, t4);
	}
	res = t4;
	return res;
}

/// `wv_level`.
pub(super) unsafe fn id403b3a9f7d6f9dc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3b: *const u8, x3i: u32, x4: *const u8, x5: u32) -> R<4> {
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x11, mut x12, mut x13, mut x14] = [Z2; 6];
	let [mut x9, mut x15, mut x16] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(x4 as usize as u64);
	let t1 = iota(x5);
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	x6 = ld_u32(x4 as *const u8, t4, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = i3235ebf0dfd9f4aa(l, lid0, live, t5, x6);
	let t7 = splat(24u32);
	let t8 = t6 + t7;
	let t9 = ix_on(live, t8);
	x7 = ld_u32(x1 as *const u8, t9, 1);
	let t10 = splat64(x2 as usize as u64);
	let t11 = ic2cecc68645f5f82(l, lid0, live, arg0, x1, t10, x4, t1, x3b, x3i);
	x9 = splat64(0i64 as u64);
	x10 = 0u32;
	let mut t12 = live;
	let mut t13 = Z2;
	loop {
		let t14 = splat(x10);
		let t15 = clt_r(t14, x7);
		t12 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t12[r], t13[r]), t15[r])));
		if !any(&t12) { break; }
		let mut t16 = Z2;
		let t17: R<2>;
		let t18 = bits(&t12);
		if t18.count_ones() <= 2 {
			let t19 = words2(x6);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x1, t19[j], x10);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			let t23 = splat64(x1 as usize as u64);
			let t24 = splat(x10);
			t17 = i72803df6c5acb82f(l, lid0, t12, t23, x6, t24);
		}
		x11 = t17;
		let t25: R<2>;
		let t26 = bits(&t12);
		if t26.count_ones() <= 2 {
			let t27 = words2(x11);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = t30;
			}
			t25 = regs2(t28);
		} else {
			let t31 = splat64(x1 as usize as u64);
			t25 = i57573a10148c7564(l, lid0, t12, t31, x11);
		}
		let t32: R<2>;
		let t33 = bits(&t12);
		if t33.count_ones() <= 2 {
			let t34 = words2(t25);
			let mut t35 = [0u32; 8];
			let mut t36 = t33;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i3abc32d4dd4c7f9e(l, lid0, splat(u32::MAX), t34[j]);
				t35[j] = if t37 { u32::MAX } else { 0 };
			}
			t32 = regs2(t35);
		} else {
			t32 = i9bf1d2051ef4eca5(l, lid0, t12, t25);
		}
		let t38 = t12 & t32;
		if any(&t38) {
			t13 = t13 | t38;
		}
		let t39: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t12[r], live[r]), t13[r]), t16[r])));
		if any(&t39) {
			let t40: R<2>;
			let t41 = bits(&t39);
			if t41.count_ones() <= 2 {
				let t42 = words2(x11);
				let mut t43 = [0u32; 8];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t42[j]);
					t43[j] = t45;
				}
				t40 = regs2(t43);
			} else {
				let t46 = splat64(x1 as usize as u64);
				t40 = ic0feac778f5355a9(l, lid0, t39, t46, x11);
			}
			let t47 = splat(4294967295u32);
			let t48 = ceq_r(t40, t47);
			let t49 = t39 & !t48;
			let mut t50: R<2> = t48;
			if any(&t49) {
				let t51: R<2>;
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = words2(x11);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = t56;
					}
					t51 = regs2(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = i64766a7a4af7cd88(l, lid0, t49, t57, x11);
				}
				let t58 = splat(255u32);
				let t59 = cne_r(t51, t58);
				t50 = bsl_r(t49, t59, t50);
			}
			let t60 = t39 & !t50;
			let mut t61: R<2> = t50;
			if any(&t60) {
				let t62: R<2>;
				let t63 = bits(&t60);
				if t63.count_ones() <= 2 {
					let t64 = words2(x11);
					let mut t65 = [0u32; 8];
					let mut t66 = t63;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x1, t64[j]);
						t65[j] = t67;
					}
					t62 = regs2(t65);
				} else {
					let t68 = splat64(x1 as usize as u64);
					t62 = i57573a10148c7564(l, lid0, t60, t68, x11);
				}
				let t69 = splat(7u32);
				let t70 = ceq_r(t62, t69);
				t61 = bsl_r(t60, t70, t61);
			}
			let t71 = t39 & t61;
			if any(&t71) {
				t16 = t16 | t71;
			}
			let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t39[r], live[r]), t13[r]), t16[r])));
			if any(&t72) {
				let t73: R<2>;
				let t74 = bits(&t72);
				if t74.count_ones() <= 2 {
					let t75 = words2(x11);
					let mut t76 = [0u32; 8];
					let mut t77 = t74;
					while t77 != 0 {
						let j = t77.trailing_zeros() as usize;
						t77 &= t77 - 1;
						let t78 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), x1, t75[j]);
						t76[j] = t78;
					}
					t73 = regs2(t76);
				} else {
					let t79 = splat64(x1 as usize as u64);
					t73 = id903ea0259d66032(l, lid0, t72, t79, x11);
				}
				let t80: R<2>;
				let t81 = bits(&t72);
				if t81.count_ones() <= 2 {
					let t82 = words2(t73);
					let mut t83 = [0u32; 8];
					let mut t84 = t81;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), x2, t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t85[0]);
					}
					t80 = regs2(t83);
				} else {
					let t86 = splat64(x2 as usize as u64);
					t80 = i1a46d011370c78c3(l, lid0, t72, t86, t73);
				}
				x12 = t80;
				let t87 = ceq_r(x12, t47);
				let t88 = t72 & !t87;
				let mut t89: R<2> = t87;
				if any(&t88) {
					let t90: R<2>;
					let t91 = bits(&t88);
					if t91.count_ones() <= 2 {
						let t92 = words2(x12);
						let mut t93 = [0u32; 8];
						let mut t94 = t91;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t92[j], 4u32);
							t93[j] = t95;
						}
						t90 = regs2(t93);
					} else {
						let t96 = splat64(x2 as usize as u64);
						t90 = iac98e9ce7091c25a(l, lid0, t88, t96, x12, 4u32);
					}
					let t97 = ceq_r(t90, t47);
					t89 = bsl_r(t88, t97, t89);
				}
				let t98 = t72 & !t89;
				let mut t99: R<2> = t89;
				if any(&t98) {
					let t100: R<2>;
					let t101 = bits(&t98);
					if t101.count_ones() <= 2 {
						let t102 = words2(x12);
						let mut t103 = [0u32; 8];
						let mut t104 = t101;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t102[j], 4u32);
							t103[j] = t105;
						}
						t100 = regs2(t103);
					} else {
						let t106 = splat64(x2 as usize as u64);
						t100 = iac98e9ce7091c25a(l, lid0, t98, t106, x12, 4u32);
					}
					let t107: R<2>;
					let t108 = bits(&t98);
					if t108.count_ones() <= 2 {
						let t109 = words2(t100);
						let mut t110 = [0u32; 8];
						let mut t111 = t108;
						while t111 != 0 {
							let j = t111.trailing_zeros() as usize;
							t111 &= t111 - 1;
							let t112 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x2, t109[j]);
							t110[j] = if t112 { u32::MAX } else { 0 };
						}
						t107 = regs2(t110);
					} else {
						let t113 = splat64(x2 as usize as u64);
						t107 = i8012ae76150c141c(l, lid0, t98, t113, t100);
					}
					let t114 = !t107;
					t99 = bsl_r(t98, t114, t99);
				}
				let t115 = t72 & t99;
				if any(&t115) {
					t16 = t16 | t115;
				}
				let t116: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t72[r], live[r]), t13[r]), t16[r])));
				if any(&t116) {
					let t117: R<2>;
					let t118 = bits(&t116);
					if t118.count_ones() <= 2 {
						let t119 = words2(x11);
						let mut t120 = [0u32; 8];
						let mut t121 = t118;
						while t121 != 0 {
							let j = t121.trailing_zeros() as usize;
							t121 &= t121 - 1;
							let t122 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t119[j]);
							t120[j] = t122;
						}
						t117 = regs2(t120);
					} else {
						let t123 = splat64(x1 as usize as u64);
						t117 = ic0feac778f5355a9(l, lid0, t116, t123, x11);
					}
					let t124 = splat(4u32);
					let t125 = t124 + t117;
					let t126: R<2>;
					let t127 = bits(&t116);
					if t127.count_ones() <= 2 {
						let t128 = words2(t125);
						let mut t129 = [0u32; 8];
						let mut t130 = t127;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), t128[j]);
							t129[j] = t131;
						}
						t126 = regs2(t129);
					} else {
						let t132 = splat64(x4 as usize as u64);
						t126 = i3440cf059c1b5924(l, lid0, t116, t132, t1, t125);
					}
					let t133 = ix_on(t116, t126);
					x13 = ld_u32(x4 as *const u8, t133, 1);
					let t134: R<2>;
					let t135 = bits(&t116);
					if t135.count_ones() <= 2 {
						let t136 = words2(x11);
						let mut t137 = [0u32; 8];
						let mut t138 = t135;
						while t138 != 0 {
							let j = t138.trailing_zeros() as usize;
							t138 &= t138 - 1;
							let t139 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t136[j]);
							t137[j] = t139;
						}
						t134 = regs2(t137);
					} else {
						let t140 = splat64(x1 as usize as u64);
						t134 = i781c451ddbdf025e(l, lid0, t116, t140, x11);
					}
					let t141 = splat(2u32);
					let t142 = ceq_r(t134, t141);
					let mut t143 = Z2;
					let t144 = t116 & t142;
					let t145 = t116 & !t142;
					if any(&t144) {
						let t146: R<2>;
						let t147 = bits(&t144);
						if t147.count_ones() <= 2 {
							let t148 = words2(x12);
							let mut t149 = [0u32; 8];
							let mut t150 = t147;
							while t150 != 0 {
								let j = t150.trailing_zeros() as usize;
								t150 &= t150 - 1;
								let t151 = i32782b651db07a7e(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t148[j]);
								t149[j] = t151;
							}
							t146 = regs2(t149);
						} else {
							let t152 = splat64(x2 as usize as u64);
							t146 = i7c39eae2be8cedfd(l, lid0, t144, t152, x3b, x3i, x12);
						}
						t143 = bsl_r(t144, t146, t143);
					}
					{
						t143 = bsl_r(t145, t47, t143);
					}
					x14 = t143;
					let t153 = ceq_r(x14, t47);
					let t154 = splat(2147483648u32);
					let t155 = x13 & t154;
					let t156 = cne_r(t155, t2);
					let t157 = t153 & t156;
					let t158 = t116 & t157;
					let mut t159: R<2> = t157;
					if any(&t158) {
						let t160: R<2>;
						let t161 = bits(&t158);
						if t161.count_ones() <= 2 {
							let t162 = words2(x12);
							let mut t163 = [0u32; 8];
							let mut t164 = t161;
							while t164 != 0 {
								let j = t164.trailing_zeros() as usize;
								t164 &= t164 - 1;
								let t165 = i71722801c4105559(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t162[j]);
								t163[j] = t165;
							}
							t160 = regs2(t163);
						} else {
							let t166 = splat64(x2 as usize as u64);
							t160 = i4d9554465195c778(l, lid0, t158, t166, x3b, x3i, x12);
						}
						let t167 = cne_r(t160, t47);
						t159 = bsl_r(t158, t167, t159);
					}
					let t168 = t116 & t159;
					if any(&t168) {
						let t169: R<2>;
						let t170 = bits(&t168);
						if t170.count_ones() <= 2 {
							let t171 = words2(x12);
							let mut t172 = [0u32; 8];
							let mut t173 = t170;
							while t173 != 0 {
								let j = t173.trailing_zeros() as usize;
								t173 &= t173 - 1;
								let t174 = i71722801c4105559(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t171[j]);
								t172[j] = t174;
							}
							t169 = regs2(t172);
						} else {
							let t175 = splat64(x2 as usize as u64);
							t169 = i4d9554465195c778(l, lid0, t168, t175, x3b, x3i, x12);
						}
						let t176: R<2>;
						let t177 = bits(&t168);
						if t177.count_ones() <= 2 {
							let t178 = words2(x12);
							let mut t179 = [0u32; 8];
							let mut t180 = t177;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181 = i71722801c4105559(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t178[j]);
								t179[j] = t181;
							}
							t176 = regs2(t179);
						} else {
							let t182 = splat64(x2 as usize as u64);
							t176 = i4d9554465195c778(l, lid0, t168, t182, x3b, x3i, x12);
						}
						let t183: R<4>;
						let t184 = bits(&t168);
						if t184.count_ones() <= 2 {
							let t185 = words2(t176);
							let mut t186 = [0u32; 16];
							let mut t187 = t184;
							while t187 != 0 {
								let j = t187.trailing_zeros() as usize;
								t187 &= t187 - 1;
								let t188 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), arg0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t185[j]);
								let t189: u64 = t188 as usize as u64;
								t186[j] = t189 as u32;
								t186[8 + j] = (t189 >> 32) as u32;
							}
							t183 = regs4(t186);
						} else {
							let t190 = splat64(arg0 as usize as u64);
							t183 = if598d890363ca533(l, lid0, t168, t190, x3b, x3i, t176);
						}
						let t191: R<2>;
						let t192 = bits(&t168);
						if t192.count_ones() <= 2 {
							let t193 = words4(t183);
							let mut t194 = [0u32; 8];
							let mut t195 = t192;
							while t195 != 0 {
								let j = t195.trailing_zeros() as usize;
								t195 &= t195 - 1;
								let t196 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t193[8 + j] as u64) << 32 | t193[j] as u64) as usize as *const u8);
								t194[j] = t196;
							}
							t191 = regs2(t194);
						} else {
							t191 = i61236e0dd72aa90f(l, lid0, t168, t183);
						}
						let t197 = splat(1u32);
						let t198 = t191 - t197;
						let t199: R<4>;
						let t200 = bits(&t168);
						if t200.count_ones() <= 2 {
							let t201 = words2(t169);
							let t202 = words2(x13);
							let t203 = words2(t198);
							let mut t204 = [0u32; 16];
							let mut t205 = t200;
							while t205 != 0 {
								let j = t205.trailing_zeros() as usize;
								t205 &= t205 - 1;
								let t206 = i7e4fbc0894b0a7a0(l, lid0, splat(u32::MAX), arg0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t201[j], t202[j], t203[j]);
								let t207: u64 = t206 as u64;
								t204[j] = t207 as u32;
								t204[8 + j] = (t207 >> 32) as u32;
							}
							t199 = regs4(t204);
						} else {
							let t208 = splat64(arg0 as usize as u64);
							t199 = i5263852c5b9c8a75(l, lid0, t168, t208, x3b, x3i, t169, x13, t198);
						}
						x15 = bsl_w(t168, t199, x15);
					}
					let t209 = t116 & !t159;
					if any(&t209) {
						let t210 = cne_r(x14, t47);
						let t211 = t209 & t210;
						if any(&t211) {
							let t212: R<4>;
							let t213 = bits(&t211);
							if t213.count_ones() <= 2 {
								let t214 = words2(x14);
								let mut t215 = [0u32; 16];
								let mut t216 = t213;
								while t216 != 0 {
									let j = t216.trailing_zeros() as usize;
									t216 &= t216 - 1;
									let t217 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), arg0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t214[j]);
									let t218: u64 = t217 as usize as u64;
									t215[j] = t218 as u32;
									t215[8 + j] = (t218 >> 32) as u32;
								}
								t212 = regs4(t215);
							} else {
								let t219 = splat64(arg0 as usize as u64);
								t212 = if598d890363ca533(l, lid0, t211, t219, x3b, x3i, x14);
							}
							x16 = t212;
							let t220 = addrs_w(x16, t211);
							let t221: R<2>;
							let t222 = bits(&t211);
							if t222.count_ones() <= 2 {
								let t223 = words4(x16);
								let mut t224 = [0u32; 8];
								let mut t225 = t222;
								while t225 != 0 {
									let j = t225.trailing_zeros() as usize;
									t225 &= t225 - 1;
									let t226 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t223[8 + j] as u64) << 32 | t223[j] as u64) as usize as *const u8);
									t224[j] = t226;
								}
								t221 = regs2(t224);
							} else {
								t221 = i61236e0dd72aa90f(l, lid0, t211, x16);
							}
							let t227 = splat(1u32);
							let t228 = t221 - t227;
							let t229: R<4>;
							let t230 = bits(&t211);
							if t230.count_ones() <= 2 {
								let t231 = words4(x16);
								let t232 = words2(x13);
								let t233 = words2(t228);
								let mut t234 = [0u32; 16];
								let mut t235 = t230;
								while t235 != 0 {
									let j = t235.trailing_zeros() as usize;
									t235 &= t235 - 1;
									let t236 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t231[8 + j] as u64) << 32 | t231[j] as u64) as usize as *const u8, t232[j], t233[j]);
									let t237: u64 = t236 as u64;
									t234[j] = t237 as u32;
									t234[8 + j] = (t237 >> 32) as u32;
								}
								t229 = regs4(t234);
							} else {
								t229 = i1c5ec8f209decd30(l, lid0, t211, x16, x13, t228);
							}
							x15 = bsl_w(t211, t229, x15);
						}
						let t238 = t209 & !t210;
						if any(&t238) {
							let t239: R<2>;
							let t240 = bits(&t238);
							if t240.count_ones() <= 2 {
								let t241 = words2(x11);
								let mut t242 = [0u32; 8];
								let mut t243 = t240;
								while t243 != 0 {
									let j = t243.trailing_zeros() as usize;
									t243 &= t243 - 1;
									let t244 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t241[j]);
									t242[j] = t244;
								}
								t239 = regs2(t242);
							} else {
								let t245 = splat64(x1 as usize as u64);
								t239 = i781c451ddbdf025e(l, lid0, t238, t245, x11);
							}
							let t246: R<2>;
							let t247 = bits(&t238);
							if t247.count_ones() <= 2 {
								let mut t248 = [0u32; 8];
								let mut t249 = t247;
								while t249 != 0 {
									let j = t249.trailing_zeros() as usize;
									t249 &= t249 - 1;
									let t250 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 2u32);
									t248[j] = t250;
								}
								t246 = regs2(t248);
							} else {
								let t251 = splat64(x4 as usize as u64);
								t246 = i3440cf059c1b5924(l, lid0, t238, t251, t1, t141);
							}
							let t252 = ix_on(t238, t246);
							let t253 = ld_u32(x4 as *const u8, t252, 1);
							let t254: R<2>;
							let t255 = bits(&t238);
							if t255.count_ones() <= 2 {
								let t256 = words2(x12);
								let t257 = words2(t239);
								let t258 = words2(t253);
								let mut t259 = [0u32; 8];
								let mut t260 = t255;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120));
									let t262 = i93b0ad20c28ad0e4(l, lid0, splat(u32::MAX), t261, t256[j], t257[j], t258[j] as i32);
									t259[j] = t262;
								}
								t254 = regs2(t259);
							} else {
								t254 = i48d43dbb69230dc9(l, lid0, t238, t11.as_ptr() as *const u8, 0u32, x12, t239, t253);
							}
							let t263: R<2>;
							let t264 = bits(&t238);
							if t264.count_ones() <= 2 {
								let t265 = words2(x12);
								let mut t266 = [0u32; 8];
								let mut t267 = t264;
								while t267 != 0 {
									let j = t267.trailing_zeros() as usize;
									t267 &= t267 - 1;
									let t268 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t265[j], 1u32);
									t266[j] = t268;
								}
								t263 = regs2(t266);
							} else {
								let t269 = splat64(x2 as usize as u64);
								t263 = iac98e9ce7091c25a(l, lid0, t238, t269, x12, 1u32);
							}
							let t270 = splat(1u32);
							let t271 = t263 - t270;
							let t272 = splat64(arg0 as usize as u64);
							let t273 = i6fd4fd02b9903dc0(l, lid0, t238, t272, t254, x13, t271);
							x15 = bsl_w(t238, t273, x15);
						}
					}
					let t274 = lt64s(x9, x15);
					let t275 = t116 & t274;
					{
						x9 = bsl_w(t275, x15, x9);
					}
				}
			}
		}
		let t276: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t12[r], live[r]), t13[r])));
		let t277 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	res = x9 + splat64(1i64 as u64);
	return res;
}

/// `clif_f16_start`.
pub(super) unsafe fn id421588afdbe737e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ia179677e1ebaf64a(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `k0_pass_place_inner`.
pub(super) unsafe fn id45ad92e11e11c89(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [[0u8; 272]; 8];
	let mut x19 = [[0u8; 152]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x12, mut x13, mut x14] = [Z2; 3];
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
		x13 = splat(4294967295u32);
		let t11 = x11.as_mut_ptr() as *const u8;
		x14 = ie8220cbb8e205a50(l, lid0, live, arg0, arg1, arg2, t0, t11, 0u32, &mut x12);
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = ib13af61765e5a2b3(l, lid0, live, arg0, arg2);
		x17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = i6416d751ff0676a5(l, lid0, live, x16);
		let t12 = words2(live);
		for j in 0..8 { if t12[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 152); } }
		let t13 = words2(live);
		for j in 0..8 { if t13[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
		let t14 = Z2;
		let t15 = iota(0u32);
		let t16 = words2(t15);
		stj_u32(live, t14, |j| ((x19.as_mut_ptr() as *const u8) as *mut u8).add(t16[j] as usize * 152));
		let t17 = words2(live);
		for j in 0..8 { if t17[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8).wrapping_add(36) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
		let t18 = words2(t15);
		stj_u32(live, t14, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u8).add(t18[j] as usize * 152));
		let t19 = words2(live);
		for j in 0..8 { if t19[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8).wrapping_add(72) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 72); } }
		let t20 = splat64(0u64);
		let t21 = words2(t15);
		stj_u64(live, t20, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u8).add(t21[j] as usize * 152));
		let t22 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t23 = words2(t15);
		stj_u8(live, t22, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u8).add(t23[j] as usize * 152));
		let t24 = splat(((arg2.wrapping_add(8usize) as *const i64).read_unaligned() as i32) as u32);
		let t25 = words2(t15);
		stj_u32(live, t24, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u8).add(t25[j] as usize * 152));
		x20 = 0u32;
		loop {
			if !(x20 < 9u32) { break; }
			let t26 = i70452d9e111f4238(l, lid0, live, x18);
			let t27: R<2>;
			if (9u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)) as u64) + 7 * ((9u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t28 = (x15 as *const u8).add((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(4 * r))));
			} else {
				let mut t29 = Z2;
				if ((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)) as u64) + 7 * ((9u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t30 = (x15 as *const u8).add((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26) as usize) * 1);
					let t31 = (9u32.wrapping_mul(4u32) as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))));
					let t33 = ix_on(live, t32);
					t29 = ld_u32(x15 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			let t34 = words2(t15);
			stj_u32(live, t27, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize).wrapping_add((x20 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t34[j] as usize * 152));
			let t35: u32 = (arg1.wrapping_add((4u32.wrapping_add(x20) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t36 = if760e5411abc21d8(l, lid0, live, arg0, t35);
			let t37 = splat64(t36 as usize as u64);
			let t38 = words2(t15);
			stj_u64(live, t37, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize).wrapping_add((x20 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t38[j] as usize * 152));
			let t39 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t40 = x11.as_mut_ptr() as *const u8;
		let t41 = x19.as_mut_ptr() as *const u8;
		let t42 = idcf0dabcc22214d5(l, lid0, live, t40, 0u32, t41, 0u32, x14, &mut x13);
	}
}

/// `clif_f16_first_child`.
pub(super) unsafe fn id46a7ffd555bfdc0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 29], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i19197649012a9a06(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = x2 + t1;
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `r64`.
#[inline]
pub(super) unsafe fn id485d043f084d5f2(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(63u32) & (!63u32);
	return res;
}

