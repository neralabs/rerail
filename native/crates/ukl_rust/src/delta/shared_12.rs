//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `drop_parts_header_inner`.
pub(super) unsafe fn i59b4d47ee293cda3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg2.wrapping_add(0usize) as *const u64).read_unaligned() as u32);
			i73421e08a0bddd8a(l, lid0, live, t11, t12);
			let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `ukl_atomic_max`.
#[inline]
pub(super) unsafe fn i59d2daca6a742d06(l: &Launch, lid0: u32, k: R<2>, arg5_x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..2 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); }
	let mut t1 = [0u32; 8];
	for j in 0..8 { if t0[j] != 0 { t1[j] = AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(x1, Relaxed); } }
	res = R([vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4))]);
	return res;
}

/// `own_len`.
pub(super) unsafe fn i59e1b4e9d550cef2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 112);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 112);
		let t9 = t8 + splat64(4u64);
		let t10 = lda_u32(t9, t5);
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = ix_on(t6, t0);
		let t12 = ld_u64(x0b as *const u8, t11, 112);
		let t13 = ix_on(t6, t0);
		let t14 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 112);
		let t15: R<2>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = words4(t12);
			let t18 = words2(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = t21;
			}
			t15 = regs2(t19);
		} else {
			t15 = if7097fcf22841b78(l, lid0, t6, t12, t14);
		}
		t4 = bsl_r(t6, t15, t4);
	}
	res = t4;
	return res;
}

/// `chains_scan_items_inner`.
pub(super) unsafe fn i59e25a6f4000a913(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4842ca45fcc05a3d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4842ca45fcc05a3d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `src_item`.
pub(super) unsafe fn i5ad35f916d811bd9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 304);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 304);
	let t5 = ief9a5e5d927dcf60(l, lid0, live, t2, t4);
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
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t22, 304);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25 = ceq_r(t24, t23);
		let t26 = t21 | t25;
		let t27 = t7 & t26;
		if any(&t27) {
			let t28 = cge_r(x1, x6);
			(*x3) = bsl_r(t27, t28, *x3);
			let mut t29 = Z2;
			let t30 = t27 & (*x3);
			let t31 = t27 & !(*x3);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<2>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = words4(t35);
					let mut t39 = [0u32; 8];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = regs2(t39);
				} else {
					t36 = ied1a1717c6a5b3c8(l, lid0, t30, t35);
				}
				let t42 = t36 + x1;
				let t43 = t42 - x6;
				let t44: R<4>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = words4(t33);
					let t47 = words2(t43);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[8 + j] = vgetq_lane_u32::<0>(t50[2]);
					}
					t44 = regs4(t48);
				} else {
					let t51 = splat(1u32);
					t44 = iafb2cfadabd7f763(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<2> = lo(t44);
				t29 = bsl_r(t30, t52, t29);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55 = t54 + x1;
				t29 = bsl_r(t31, t55, t29);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t27, t29, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t56 = words2(t27);
			for j in 0..8 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t27;
		}
		let t57 = t7 & live;
		if any(&t57) {
			let t58 = x6 + x7;
			x1 = x1 - t58;
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 304);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = ief9a5e5d927dcf60(l, lid0, t57, t60, t62);
			let t64 = words2(t57);
			for j in 0..8 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65 = t7 & live;
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = t7 & live;
	}
	res
}

/// `sk_varint`.
pub(super) unsafe fn i5ad7abb50c6bcaf2(l: &Launch, lid0: u32, x0: *const u8) -> u64 {
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut x3: u8 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x1 = 0u64;
	x2 = 0u32;
	't0: loop {
		if !(x2 < 64u32) { break; }
		x3 = i0f21845251b93e01(l, lid0, x0);
		x1 = x1 | (((x3 as u32) & 127u32) as u64).wrapping_shl((x2 as u64) as u32);
		if ((((((x3) as u32)) & (128u32))) == (0u32)) {
			res = x1;
			return res;
		}
		x2 = x2.wrapping_add(7u32);
	}
	(x0.wrapping_add(16usize) as *mut bool).write_unaligned(0i32 != 0);
	res = 0u64;
	return res;
}

/// `i128_max`.
#[inline]
pub(super) unsafe fn i5b0cce9586860a22(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	let t0 = i0992d01d30a7ee9e(l, lid0, live, x0b, x0i, x1b, x1i);
	let t1 = i9a4372d8cb3d8956(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `parts_get`.
pub(super) unsafe fn i5b44927bd5e820af(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if (8u32) == 8u32 && ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		let t3 = vld2q_u32((t1 as *const u32).add(8));
		t0 = R([t2.0, t3.0, t2.1, t3.1]);
	} else {
		let mut t4 = Z4;
		if ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t5 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t6 = (8u32 as usize) * 1;
			t4 = ldj_u64(|j| t5.add(j * t6) as *const u8);
		} else {
			let t7: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t8 = ix_on(live, t7);
			t4 = ld_u64(x0 as *const u8, t8, 1);
		}
		t0 = t4;
	}
	res = t0;
	return res;
}

/// `sk_page_at`.
pub(super) unsafe fn i5bb967b4933df6de(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64) -> u32 {
	let mut x2: i64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = x1.wrapping_sub((x0.wrapping_add(24usize) as *const i64).read_unaligned());
	let mut t0: bool = x1 >= (x0.wrapping_add(24usize) as *const i64).read_unaligned();
	if t0 {
		t0 = x2 >= 0i64;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = x2 < 4096i64;
	}
	let t2: u32;
	if t1 {
		t2 = x2 as u32;
	} else {
		t2 = 4294967295u32;
	}
	res = t2;
	return res;
}

/// `named_blocks_named_blocks_items_inner`.
pub(super) unsafe fn i5bbca72723a694ea(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iea504be7be73463c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iea504be7be73463c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_first`.
pub(super) unsafe fn i5c00c37ae9f5d1f3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(1u32);
	let t1 = ceq_r(x1, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, x2, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(2u32);
		let t4 = ceq_r(x1, t3);
		let t5 = live & t4;
		if any(&t5) {
			let t6: R<2>;
			let t7 = bits(&t5);
			if t7.count_ones() <= 2 {
				let t8 = words2(x2);
				let mut t9 = [0u32; 8];
				let mut t10 = t7;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = i9eb8b08daae6946a(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(168)), t8[j]);
					t9[j] = vgetq_lane_u32::<0>(t11[0]);
				}
				t6 = regs2(t9);
			} else {
				let t12 = iota(x0i);
				let t13: R<2> = R(core::array::from_fn(|r| vmulq_u32(t12[r], vdupq_n_u32(168))));
				let t14: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t12[r], vdupq_n_u32(168))));
				let t15 = cat_w(lo(t13), lo(t14));
				let t16 = splat64(x0b as usize as u64) + t15;
				let t17 = cat_w(lo(t16), hi(t16));
				t6 = i72547d548afc46df(l, lid0, t5, t17, x2);
			}
			res = bsl_r(t5, t6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t18 = splat(3u32);
			let t19 = ceq_r(x1, t18);
			let t20 = live & t19;
			{
				let t21 = Z2;
				res = bsl_r(t20, t21, res);
				live = live & !t20;
			}
			if any(&live) {
				let t22 = splat(4294967295u32);
				res = bsl_r(live, t22, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `phase_ixoffs`.
pub(super) unsafe fn i5c274b2f7fc19dc8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t1, 304);
	let t3 = splat(1u32);
	let t4 = t2 + t3;
	let t5 = iota(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), t5[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t4[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t7, 304);
	let t9 = t8 + t3;
	let mut t10x = [0u32; 8];
	let mut t10y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t10x.as_mut_ptr().add(4 * r), t5[r]); vst1q_u32(t10y.as_mut_ptr().add(4 * r), t9[r]); }
	for j in 0..8 { t10x[j] = (t10x[j] as u32).checked_rem(t10y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t10x.as_ptr().add(0)), vld1q_u32(t10x.as_ptr().add(4))]);
	x7 = id4a696b29b2932fe(l, lid0, live, x0, x2b, x2i, x5);
	let t11 = ia47522eff0b360e3(l, lid0, live, x0, x2b, x2i, x5);
	let t12 = live & t11;
	{
		live = live & !t12;
	}
	if any(&live) {
		x8 = Z2;
		let t13 = ix_on(live, t0);
		x9 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t13, 304);
		let mut t14 = live;
		loop {
			let t15 = bits(&t14);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = words2(x3);
					let mut x3_j: u32 = t17[j];
					let t18 = words2(x5);
					let mut x5_j: u32 = t18[j];
					let t19 = words2(x6);
					let mut x6_j: u32 = t19[j];
					let t20 = words2(x8);
					let mut x8_j: u32 = t20[j];
					let t21 = words2(x9);
					let mut x9_j: u32 = t21[j];
					let t22 = words2(x10);
					let mut x10_j: u32 = t22[j];
					let t23 = words2(x11);
					let mut x11_j: u32 = t23[j];
					loop {
						if !(x8_j < x9_j) { break; }
						x10_j = x8_j.wrapping_add(x9_j).checked_div(2u32).unwrap_or(0);
						x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x5_j.wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(304)) as usize as u64) as u64).wrapping_add(220u64) as *const u32).read_unaligned()).wrapping_add(x10_j))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(104))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(104))) as usize as u64)) as u64)).wrapping_add(20u64) as *const u32).read_unaligned()).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(304))) as usize as u64)) as u64)).wrapping_add(228u64) as *const u32).read_unaligned()).wrapping_sub(1u32)))) < (x6_j)) {
							x8_j = x10_j.wrapping_add(1u32);
						} else {
							x9_j = x10_j;
						}
					}
					let mut t24 = words2(x8);
					t24[j] = x8_j as u32;
					x8 = regs2(t24);
					let mut t25 = words2(x9);
					t25[j] = x9_j as u32;
					x9 = regs2(t25);
					let mut t26 = words2(x10);
					t26[j] = x10_j as u32;
					x10 = regs2(t26);
					let mut t27 = words2(x11);
					t27[j] = x11_j as u32;
					x11 = regs2(t27);
				}
				break;
			}
			let t28 = clt_r(x8, x9);
			t14 = t14 & t28;
			if !any(&t14) { break; }
			let t29 = x8 + x9;
			x10 = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(-1))));
			let t30 = iota(x1i);
			let t31 = ix_on(t14, t30);
			let t32 = ld_u64(x1b as *const u8, t31, 104);
			let t33 = ix_on(t14, t0);
			let t34 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t33, 304);
			let t35 = x5 * t34;
			let t36 = t35 + x10;
			let t37 = splat(4u32);
			let t38 = t37 * t36;
			let t39 = x3 + t38;
			let t40: R<2> = lo(t39);
			let t41 = t32 + cat_w(t40, Z2);
			x11 = lda_u32(t41, t14);
			let t42 = ix_on(t14, t30);
			let t43 = ld_u64(x1b as *const u8, t42, 104);
			let t44 = ix_on(t14, t30);
			let t45 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t44, 104);
			let t46 = splat(8u32);
			let t47 = t46 * x11;
			let t48 = t45 + t47;
			let t49: R<2> = lo(t48);
			let t50 = t43 + cat_w(t49, Z2);
			let t51 = lda_u64(t50, t14);
			let t52: R<2> = lo(t51);
			let t53 = ix_on(t14, t0);
			let t54 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t53, 304);
			let t55 = t54 - t3;
			let t56 = t52 & t55;
			let t57 = clt_r(t56, x6);
			let t58 = t14 & t57;
			{
				let t59 = x10 + t3;
				x8 = bsl_r(t58, t59, x8);
			}
			let t60 = t14 & !t57;
			{
				x9 = bsl_r(t60, x10, x9);
			}
		}
		let t61 = splat(32u32);
		let t62 = x7 + t61;
		let t63 = splat64(x0 as usize as u64);
		let t64 = i1c43e472eaa43ec5(l, lid0, live, t63, t62, 4u32);
		let t65 = splat(4u32);
		let t66 = t65 * x6;
		let t67 = t64 + t66;
		let t68 = words2(t67);
		stj_u32(live, x8, |j| (x0 as *mut u8).add(t68[j] as usize * 1));
	}
}

/// `enc_join`.
pub(super) unsafe fn i5c2d825bff522ed4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) {
	let mut x4 = [[0u8; 88]; 8];
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8, mut x13] = [Z2; 4];
	let [mut x3, mut x9, mut x10, mut x11_0, mut x12_0, mut x11_8, mut x12_8] = [Z4; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x3 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 184);
	let t2 = addrs_w(x3, live);
	let t3 = splat64(9223372036854775807i64 as u64);
	let t4 = iota(0u32);
	let t5 = words2(t4);
	stj_u64(live, t3, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t5[j] as usize * 88));
	let t6 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t7 = words2(t4);
	stj_u64(live, t6, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t7[j] as usize * 88));
	let t8 = ix_on(live, t4);
	let t9 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t8, 88);
	let t10 = words2(t4);
	stj_u64(live, t9, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t10[j] as usize * 88));
	let t11 = i2cd832293d347ab1(l, lid0, live);
	let t12 = words2(live);
	for j in 0..8 { if t12[j] != 0 { core::ptr::copy(t11.as_ptr(), ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
	let t13 = i49603c8a2b0ca8f2(l, lid0, live);
	let t14 = words2(live);
	for j in 0..8 { if t14[j] != 0 { core::ptr::copy(t13.as_ptr(), ((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
	let t15 = splat64(0u64);
	let t16 = words2(t4);
	stj_u64(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t16[j] as usize * 88));
	let t17 = Z2;
	let t18 = words2(t4);
	stj_u32(live, t17, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t18[j] as usize * 88));
	let t19 = iota(x1i);
	let t20 = ix_on(live, t19);
	let t21 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t20, 32);
	let t22 = words2(t4);
	stj_u32(live, t21, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *mut u8).add(t22[j] as usize * 88));
	x5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x6 = 0u32;
	let mut t23 = live;
	loop {
		let t24 = ix_on(t23, t19);
		let t25 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t24, 32);
		let t26 = splat(x6.wrapping_mul(128u32));
		let t27 = clt_r(t26, t25);
		t23 = t23 & t27;
		if !any(&t23) { break; }
		let t28 = ix_on(t23, t19);
		let t29 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t28, 32);
		let t30 = ix_on(t23, t19);
		let t31 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t30, 32);
		let t32 = splat(x6);
		let t33 = t32 * t31;
		x7 = t29 + t33;
		let t34 = ix_on(t23, t19);
		let t35 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t34, 32);
		let t36 = splat(x6.wrapping_mul(128u32));
		let t37 = t35 - t36;
		let t38: R<2>;
		let t39 = bits(&t23);
		if t39.count_ones() <= 2 {
			let t40 = words2(t37);
			let mut t41 = [0u32; 8];
			let mut t42 = t39;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i5448c2ef59dd0f74(l, lid0, splat(u32::MAX), 128u32, t40[j]);
				t41[j] = t43;
			}
			t38 = regs2(t41);
		} else {
			let t44 = splat(128u32);
			t38 = i3fbb7c903d16894b(l, lid0, t23, t44, t37);
		}
		x8 = t38;
		let t45: R<2> = lo(x7);
		let t46 = x3 + cat_w(t45, Z2);
		x9 = lda_u64(t46, t23);
		let t47 = splat(8u32);
		let t48 = x7 + t47;
		let t49: R<2> = lo(t48);
		let t50 = x3 + cat_w(t49, Z2);
		x10 = lda_u64(t50, t23);
		let t51 = splat(16u32);
		let t52 = x7 + t51;
		let t53: R<2> = lo(t52);
		let t54 = x3 + cat_w(t53, Z2);
		x11_0 = lda_u64(t54, t23);
		let t55 = splat(24u32);
		let t56 = x7 + t55;
		let t57: R<2> = lo(t56);
		let t58 = x3 + cat_w(t57, Z2);
		x11_8 = lda_u64(t58, t23);
		let t59 = splat(32u32);
		let t60 = x7 + t59;
		let t61: R<2> = lo(t60);
		let t62 = x3 + cat_w(t61, Z2);
		x12_0 = lda_u64(t62, t23);
		let t63 = splat(40u32);
		let t64 = x7 + t63;
		let t65: R<2> = lo(t64);
		let t66 = x3 + cat_w(t65, Z2);
		x12_8 = lda_u64(t66, t23);
		let t67 = splat(56u32);
		let t68 = x7 + t67;
		let t69: R<2> = lo(t68);
		let t70 = x3 + cat_w(t69, Z2);
		x13 = lda_u32(t70, t23);
		let t71 = ix_on(t23, t4);
		let t72 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t71, 88);
		let t73 = splat(48u32);
		let t74 = x7 + t73;
		let t75: R<2> = lo(t74);
		let t76 = x3 + cat_w(t75, Z2);
		sta_u64(t76, t23, t72);
		let t77 = ix_on(t23, t4);
		let t78 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t77, 88);
		let t79 = splat(60u32);
		let t80 = x7 + t79;
		let t81: R<2> = lo(t80);
		let t82 = x3 + cat_w(t81, Z2);
		sta_u32(t82, t23, t78);
		let t83 = ix_on(t23, t4);
		let t84 = ld_u64((x4.as_mut_ptr() as *const u8) as *const u8, t83, 88);
		let t85 = lt64s(x9, t84);
		let mut t86 = Z4;
		let t87 = t23 & t85;
		let t88 = t23 & !t85;
		{
			t86 = bsl_w(t87, x9, t86);
		}
		if any(&t88) {
			let t89 = ix_on(t88, t4);
			let t90 = ld_u64((x4.as_mut_ptr() as *const u8) as *const u8, t89, 88);
			t86 = bsl_w(t88, t90, t86);
		}
		let t91 = words2(t4);
		stj_u64(t23, t86, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t91[j] as usize * 88));
		let t92 = ix_on(t23, t4);
		let t93 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t92, 88);
		let t94 = lt64s(t93, x10);
		let mut t95 = Z4;
		let t96 = t23 & t94;
		let t97 = t23 & !t94;
		{
			t95 = bsl_w(t96, x10, t95);
		}
		if any(&t97) {
			let t98 = ix_on(t97, t4);
			let t99 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t98, 88);
			t95 = bsl_w(t97, t99, t95);
		}
		let t100 = words2(t4);
		stj_u64(t23, t95, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t100[j] as usize * 88));
		let t101 = ix_on(t23, t4);
		let t102 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t101, 88);
		let t103 = lt64s(t102, x9);
		let mut t104 = Z4;
		let t105 = t23 & t103;
		let t106 = t23 & !t103;
		{
			t104 = bsl_w(t105, x9, t104);
		}
		if any(&t106) {
			let t107 = ix_on(t106, t4);
			let t108 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t107, 88);
			t104 = bsl_w(t106, t108, t104);
		}
		let t109 = words2(t4);
		stj_u64(t23, t104, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t109[j] as usize * 88));
		let mut t110 = [[0u8; 16]; 8];
		let t111 = words4(x11_0);
		let t112 = words4(x11_8);
		for j in 0..8 { (t110[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t111[8 + j] as u64) << 32 | t111[j] as u64); (t110[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t112[8 + j] as u64) << 32 | t112[j] as u64) as i64); }
		let t113 = if8cf5903955962d1(l, lid0, t23, (x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize), 0u32, t110.as_ptr() as *const u8, 0u32);
		let t114 = words2(t23);
		for j in 0..8 { if t114[j] != 0 { core::ptr::copy(((t113.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)), ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
		let mut t115 = [[0u8; 16]; 8];
		let t116 = words4(x12_0);
		let t117 = words4(x12_8);
		for j in 0..8 { (t115[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t116[8 + j] as u64) << 32 | t116[j] as u64); (t115[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t117[8 + j] as u64) << 32 | t117[j] as u64) as i64); }
		let t118 = i5b0cce9586860a22(l, lid0, t23, (x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize), 0u32, t115.as_ptr() as *const u8, 0u32);
		let t119 = words2(t23);
		for j in 0..8 { if t119[j] != 0 { core::ptr::copy(((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)), ((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
		let t120 = ix_on(t23, t4);
		let t121 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t120, 88);
		let t122 = splat(65535u32);
		let t123 = x13 & t122;
		let t124 = t121 + t123;
		let t125 = words2(t4);
		stj_u32(t23, t124, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t125[j] as usize * 88));
		let t126 = ix_on(t23, t4);
		let t127 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t126, 88);
		let t128 = x10 - x9;
		let t129: R<2>;
		let t130 = bits(&t23);
		if t130.count_ones() <= 2 {
			let t131 = words4(t128);
			let mut t132 = [0u32; 8];
			let mut t133 = t130;
			while t133 != 0 {
				let j = t133.trailing_zeros() as usize;
				t133 &= t133 - 1;
				let t134 = i5dff316fc1db7073(l, lid0, splat(u32::MAX), (t131[8 + j] as u64) << 32 | t131[j] as u64);
				t132[j] = t134;
			}
			t129 = regs2(t132);
		} else {
			t129 = i69949aa638a9c874(l, lid0, t23, t128);
		}
		let t135: R<2> = lo(x8);
		let t136: R<2> = lo(t129);
		let t137 = cat_w(t135, Z2) * cat_w(t136, Z2);
		let t138 = t127 + t137;
		let t139 = words2(t4);
		stj_u64(t23, t138, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t139[j] as usize * 88));
		let t140: R<2> = R(core::array::from_fn(|r| vshlq_u32(x13[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
		let t141 = cne_r(t140, t17);
		let t142 = x5 | t141;
		x5 = bsl_r(t23, t142, x5);
		let t143 = t23 & live;
		let t144 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t145 = ix_on(live, t19);
	let t146 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t145, 32);
	let t147 = ceq_r(t146, t17);
	let mut t148 = Z4;
	let t149 = live & t147;
	let t150 = live & !t147;
	{
		let t151 = splat64(0i64 as u64);
		t148 = bsl_w(t149, t151, t148);
	}
	if any(&t150) {
		let t152 = iede64ee06fa5a437(l, lid0, t150, x0b, x0i, x1b, x1i, t17);
		t148 = bsl_w(t150, t152, t148);
	}
	let t153 = words2(t4);
	stj_u64(live, t148, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t153[j] as usize * 88));
	let t154 = ix_on(live, t19);
	let t155 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t154, 32);
	let t156 = ceq_r(t155, t17);
	let mut t157 = Z4;
	let t158 = live & t156;
	let t159 = live & !t156;
	{
		let t160 = splat64(0i64 as u64);
		t157 = bsl_w(t158, t160, t157);
	}
	if any(&t159) {
		let t161 = ix_on(t159, t4);
		let t162 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t161, 88);
		let t163 = ix_on(t159, t19);
		let t164 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t163, 32);
		let t165 = splat(1u32);
		let t166 = t164 - t165;
		let t167 = iede64ee06fa5a437(l, lid0, t159, x0b, x0i, x1b, x1i, t166);
		let t168 = ix_on(t159, t19);
		let t169 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t168, 32);
		let t170: R<4>;
		let t171 = bits(&t159);
		if t171.count_ones() <= 2 {
			let t172 = words4(t162);
			let t173 = words4(t167);
			let t174 = words2(t169);
			let mut t175 = [0u32; 16];
			let mut t176 = t171;
			while t176 != 0 {
				let j = t176.trailing_zeros() as usize;
				t176 &= t176 - 1;
				let t177 = ibd7d757c3beef502(l, lid0, splat(u32::MAX), ((t172[8 + j] as u64) << 32 | t172[j] as u64) as i64, ((t173[8 + j] as u64) << 32 | t173[j] as u64) as i64, t174[j]);
				let t178: u64 = t177 as u64;
				t175[j] = t178 as u32;
				t175[8 + j] = (t178 >> 32) as u32;
			}
			t170 = regs4(t175);
		} else {
			t170 = ib8bc61976d86f639(l, lid0, t159, t162, t167, t169);
		}
		t157 = bsl_w(t159, t170, t157);
	}
	let t179 = words2(t4);
	stj_u64(live, t157, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t179[j] as usize * 88));
	let t180 = ix_on(live, t4);
	let t181 = ld_u64((x4.as_mut_ptr() as *const u8) as *const u8, t180, 88);
	let t182: R<2> = lo(x2);
	let t183 = x3 + cat_w(t182, Z2);
	sta_u64(t183, live, t181);
	let t184 = ix_on(live, t4);
	let t185 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t184, 88);
	let t186 = splat(8u32);
	let t187 = x2 + t186;
	let t188: R<2> = lo(t187);
	let t189 = x3 + cat_w(t188, Z2);
	sta_u64(t189, live, t185);
	let t190 = ix_on(live, t4);
	let t191 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t190, 88);
	let t192 = splat(16u32);
	let t193 = x2 + t192;
	let t194: R<2> = lo(t193);
	let t195 = x3 + cat_w(t194, Z2);
	sta_u64(t195, live, t191);
	let t196 = ix_on(live, t4);
	let t197 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t196, 88);
	let t198 = splat(24u32);
	let t199 = x2 + t198;
	let t200: R<2> = lo(t199);
	let t201 = x3 + cat_w(t200, Z2);
	sta_u64(t201, live, t197);
	let t202 = ix_on(live, t4);
	let t203 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t202, 88);
	let t204 = splat(32u32);
	let t205 = x2 + t204;
	let t206: R<2> = lo(t205);
	let t207 = x3 + cat_w(t206, Z2);
	sta_u64(t207, live, t203);
	let t208 = ix_on(live, t4);
	let t209 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize).wrapping_add(8u64 as usize) as *const u8, t208, 88);
	let t210 = splat(40u32);
	let t211 = x2 + t210;
	let t212: R<2> = lo(t211);
	let t213 = x3 + cat_w(t212, Z2);
	sta_u64(t213, live, t209);
	let t214 = ix_on(live, t4);
	let t215 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t214, 88);
	let t216 = splat(48u32);
	let t217 = x2 + t216;
	let t218: R<2> = lo(t217);
	let t219 = x3 + cat_w(t218, Z2);
	sta_u64(t219, live, t215);
	let t220 = ix_on(live, t4);
	let t221 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t220, 88);
	let t222 = splat(56u32);
	let t223 = x2 + t222;
	let t224: R<2> = lo(t223);
	let t225 = x3 + cat_w(t224, Z2);
	sta_u32(t225, live, t221);
	let t226 = ix_on(live, t4);
	let t227 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *const u8, t226, 88);
	let t228 = splat(60u32);
	let t229 = x2 + t228;
	let t230: R<2> = lo(t229);
	let t231 = x3 + cat_w(t230, Z2);
	sta_u32(t231, live, t227);
	let t232 = ix_on(live, t4);
	let t233 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t232, 88);
	let t234 = splat(64u32);
	let t235 = x2 + t234;
	let t236: R<2> = lo(t235);
	let t237 = x3 + cat_w(t236, Z2);
	sta_u64(t237, live, t233);
	let t238 = ix_on(live, t4);
	let t239 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t238, 88);
	let t240 = splat(72u32);
	let t241 = x2 + t240;
	let t242: R<2> = lo(t241);
	let t243 = x3 + cat_w(t242, Z2);
	sta_u64(t243, live, t239);
	let t244 = ix_on(live, t4);
	let t245 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t244, 88);
	let t246 = splat(80u32);
	let t247 = x2 + t246;
	let t248: R<2> = lo(t247);
	let t249 = x3 + cat_w(t248, Z2);
	sta_u64(t249, live, t245);
	let mut t250 = Z2;
	let t251 = live & x5;
	let t252 = live & !x5;
	{
		let t253 = splat(1u32);
		t250 = bsl_r(t251, t253, t250);
	}
	{
		t250 = bsl_r(t252, t17, t250);
	}
	let t254 = splat(88u32);
	let t255 = x2 + t254;
	let t256: R<2> = lo(t255);
	let t257 = x3 + cat_w(t256, Z2);
	sta_u32(t257, live, t250);
}

/// `clif_f16_start`.
#[inline]
pub(super) unsafe fn i5c3fec8d65256663(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ia55bd3c1762dd6cb(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = if09668606600aa7b(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 2) as *mut R<2>));
	return res;
}

/// `delta_begin_runs`.
pub(super) unsafe fn i5c7cd7c2f9ad3af6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u32 = 0;
	let mut x8: bool = false;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if90636a8eaa64427(l, lid0, live, x0, x1);
	x3 = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	(x0.wrapping_add(328usize) as *mut u32).write_unaligned(810440018u32);
	(x0.wrapping_add(332usize) as *mut u32).write_unaligned(x2);
	(x0.wrapping_add(336usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(340usize) as *mut u32).write_unaligned(0u32);
	x4 = i0139c86ddb239e64(l, lid0, live, 1032u64);
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		let t0: u64;
		if ((x5) < (x3)) {
			t0 = x4;
		} else {
			t0 = 0u64;
		}
		(x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u64).write_unaligned(t0);
		if ((x5) < (x3)) {
			let t1: u32;
			if (((((x0.wrapping_add((((376u32).wrapping_add(x5)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
				t1 = 8u32;
			} else {
				t1 = 4u32;
			}
			x4 = i0139c86ddb239e64(l, lid0, live, x4.wrapping_add((t1 as u64).wrapping_mul(x2 as u64)));
		}
		let t2 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	(x0.wrapping_add(600usize) as *mut u64).write_unaligned(x4);
	x4 = i0139c86ddb239e64(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x2 as u64)));
	(x0.wrapping_add(608usize) as *mut u64).write_unaligned(x4);
	x4 = i0139c86ddb239e64(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x2 as u64)));
	x6 = i6a8e7296763d5c50(l, lid0, live, x2 as u64);
	(x0.wrapping_add(616usize) as *mut u64).write_unaligned(x4);
	x4 = i0139c86ddb239e64(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x6)));
	(x0.wrapping_add(624usize) as *mut u64).write_unaligned(x4);
	x4 = i0139c86ddb239e64(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x6)));
	x7 = 0u32;
	loop {
		if !(x7 < 16u32) { break; }
		let mut t3: bool = x7 < x3;
		if t3 {
			t3 = ib70510015526e4e2(l, lid0, live, x0, x7);
		}
		x8 = t3;
		let t4: u64;
		if x8 {
			t4 = x4;
		} else {
			t4 = 0u64;
		}
		(x0.wrapping_add((648u32.wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *mut u64).write_unaligned(t4);
		if x8 {
			let t5 = i0139c86ddb239e64(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x6)));
			x4 = i0139c86ddb239e64(l, lid0, live, t5.wrapping_add(4u64.wrapping_mul(x2 as u64)));
		}
		let t6 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	(x0.wrapping_add(632usize) as *mut u32).write_unaligned(x6.wrapping_sub(1u64) as u32);
	x9 = 0u32;
	loop {
		if !(x9 < 16u32) { break; }
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(4294967295u32);
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(4294967295u32);
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)).wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
		let t7 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	(x0.wrapping_add(636usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(640usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(644usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(320usize) as *mut u64).write_unaligned(x4.wrapping_sub(320u64));
}

/// `layer_get`.
pub(super) unsafe fn i5cc1bed2d3229447(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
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
		res = i4fb7f6b3b6655369(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: i64;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6 = x1 - t5;
		let t7 = splat64(a4 as usize as u64);
		let t8 = ie0e2c73980546bd8(l, lid0, live, t7, t6, x2);
		let t9 = (bits(&live).trailing_zeros() as usize).min(7);
		let t10 = words4(t8);
		t4 = { let j = t9; (((t10[8 + j] as u64) << 32 | t10[j] as u64) as i64) };
	} else {
		let t11 = splat(a3);
		let t12 = x1 - t11;
		let t13 = splat64(a4 as usize as u64);
		let t14 = ide535b85c8040910(l, lid0, live, t13, t12, x2);
		let t15 = (bits(&live).trailing_zeros() as usize).min(7);
		let t16 = words4(t14);
		t4 = { let j = t15; (((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64) };
	}
	res = splat64(t4 as u64);
	return res;
}

/// `clif_rows_len`.
#[inline]
pub(super) unsafe fn i5cd2345e57cc6f38(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	x2 = x1;
	x3 = (x0.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned();
	res = x3;
	return res;
}

/// `rr_text`.
pub(super) unsafe fn i5d43f91b8a0c5eca(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> [[u8; 24]; 8] {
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
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	x2_8 = i5c3fec8d65256663(l, lid0, live, t3, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	let t4 = (*x0)[1];
	x2_12 = ifa6978d87cfeec8a(l, lid0, live, t4, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	x2_16 = 0i32 != 0;
	let mut t5 = [[0u8; 24]; 8];
	let t6 = words4(x2_0);
	let t7 = words2(x2_8);
	let t8 = words2(x2_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); (t5[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t5[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `house_hash_inner`.
pub(super) unsafe fn i5d5ab770c7e165e7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x15 = [[0u8; 32]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x13, mut x14, mut x16] = [Z2; 3];
	let mut x12 = Z4;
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
		x11 = i1985c62cc6a5e372(l, lid0, live, arg1, arg0, arg2);
		let t11 = ib982d6185cf64269(l, lid0, live, x11);
		let t12 = splat(t11);
		let t13 = cge_r(t0, t12);
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = splat64(x11 as usize as u64);
			let t16 = Z2;
			let t17 = i1c5ec8f209decd30(l, lid0, live, t15, t0, t16);
			let t18: R<2> = lo(t17);
			let t19 = splat64(arg0 as usize as u64);
			x12 = i09ae6b003498f218(l, lid0, live, t19, t18);
			let t20 = addrs_w(x12, live);
			let t21 = splat64(x11 as usize as u64);
			let t22 = splat(1u32);
			let t23 = i1c5ec8f209decd30(l, lid0, live, t21, t0, t22);
			x13 = lo(t23);
			let t24 = splat64(x11 as usize as u64);
			let t25 = splat(2u32);
			let t26 = i1c5ec8f209decd30(l, lid0, live, t24, t0, t25);
			x14 = lo(t26);
			let t27 = words2(live);
			for j in 0..8 { if t27[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
			let t28 = splat(1779033703u32);
			let t29 = iota(0u32);
			let t30 = words2(t29);
			stj_u32(live, t28, |j| ((x15.as_mut_ptr() as *const u8) as *mut u8).add(t30[j] as usize * 32));
			let t31 = splat(3144134277u32);
			let t32 = words2(t29);
			stj_u32(live, t31, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t32[j] as usize * 32));
			let t33 = splat(1013904242u32);
			let t34 = words2(t29);
			stj_u32(live, t33, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t34[j] as usize * 32));
			let t35 = splat(2773480762u32);
			let t36 = words2(t29);
			stj_u32(live, t35, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t36[j] as usize * 32));
			let t37 = splat(1359893119u32);
			let t38 = words2(t29);
			stj_u32(live, t37, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t38[j] as usize * 32));
			let t39 = splat(2600822924u32);
			let t40 = words2(t29);
			stj_u32(live, t39, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t40[j] as usize * 32));
			let t41 = splat(528734635u32);
			let t42 = words2(t29);
			stj_u32(live, t41, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t42[j] as usize * 32));
			let t43 = splat(1541459225u32);
			let t44 = words2(t29);
			stj_u32(live, t43, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t44[j] as usize * 32));
			let t45 = splat(9u32);
			let t46 = x14 + t45;
			let t47 = splat(63u32);
			let t48 = t46 + t47;
			x16 = R(core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32(-6))));
			x17 = 0u32;
			let mut t49 = live;
			loop {
				let t50 = splat(x17);
				let t51 = clt_r(t50, x16);
				t49 = t49 & t51;
				if !any(&t49) { break; }
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = words4(x12);
					let t54 = words2(x13);
					let t55 = words2(x14);
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57: *const u8 = ((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						i5ff0710f83c6c704(l, lid0, t57, ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], t55[j], x17);
					}
				} else {
					i5933b9d96239eb6e(l, lid0, t49, x15.as_mut_ptr() as *const u8, 0u32, x12, x13, x14, x17);
				}
				let t58 = t49 & live;
				let t59 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			x18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = 0u32;
			loop {
				if !(x19 < 8u32) { break; }
				x20 = 0u32;
				loop {
					if !(x20 < 4u32) { break; }
					let t60 = ix_on(live, t29);
					let t61 = ld_u32((x15.as_mut_ptr() as *const u8).wrapping_add((x19 as u64).wrapping_mul(4u64) as usize) as *const u8, t60, 32);
					let t62: R<2> = R(core::array::from_fn(|r| vshlq_u32(t61[r], vnegq_s32(vdupq_n_s32((24u32.wrapping_sub(8u32.wrapping_mul(x20)) & 31) as i32)))));
					let t63: R<2> = R(core::array::from_fn(|r| vandq_u32(t62[r], vdupq_n_u32(255))));
					let t64: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(4u32.wrapping_mul(x19)).wrapping_add(x20)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(40u32))));
					let t65 = words2(t64);
					stj_u8(live, t63, |j| (x18 as *mut u8).add(t65[j] as usize * 1));
					let t66 = x20;
					x20 = x20.wrapping_add(1u32);
				}
				let t67 = x19;
				x19 = x19.wrapping_add(1u32);
			}
		}
	}
}

/// `consolidate_enckeys_items_n`.
pub(super) unsafe fn i5d9fea6a4043207c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i2fe4c665d2f99699(l, lid0, live, t3, t0.as_ptr(), t4);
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

/// `enc_bits`.
#[inline]
pub(super) unsafe fn i5dff316fc1db7073(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i99da79998611ed9f(l, lid0, live, x0);
	res = 64u32.wrapping_sub(t0);
	return res;
}

/// `member_kill`.
pub(super) unsafe fn i5e1d6e254ab4a9e3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: bool = (x1.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(52usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if !(a0) {
		let t0 = i155e2e3d3c310fd2(l, lid0, live, a1);
		let t1 = splat(t0);
		let t2 = t1 + x2;
		let t3 = splat64(a1 as usize as u64);
		let t4 = splat(1u32);
		let t5 = iafb2cfadabd7f763(l, lid0, live, t3, t2, t4);
		res = lo(t5);
		return res;
	}
	let t6 = splat64(a2 as usize as u64);
	let t7 = ic2cfa652d24348c0(l, lid0, live, t6, x2);
	let t8 = !t7;
	let t9 = live & !t8;
	let mut t10: R<2> = t8;
	if any(&t9) {
		let t11: R<2>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ifb57c48b9450edad(l, lid0, splat(u32::MAX), a2, t13[j]);
				t14[j] = t16 as u32;
			}
			t11 = regs2(t14);
		} else {
			t11 = i3cb15ad2945a3dbc(l, lid0, t9, t6, x2);
		}
		let t17 = splat(0i32 as u32);
		let t18: R<2> = R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(t11[r]), vreinterpretq_s32_u32(t17[r]))));
		t10 = bsl_r(t9, t18, t10);
	}
	let t19 = live & t10;
	{
		let t20 = splat(4294967295u32);
		res = bsl_r(t19, t20, res);
		live = live & !t19;
	}
	if any(&live) {
		let t21 = splat(a3);
		let t22 = splat(a4);
		let t23 = ib6b46f395db7eb1f(l, lid0, live, x0, t21, t6, x2, t22);
		x4 = i54046b606003e079(l, lid0, live, t23.as_ptr() as *const u8, 0u32);
		let mut t24 = live;
		loop {
			let t25 = splat(4294967295u32);
			let t26 = cne_r(x4, t25);
			t24 = t24 & t26;
			if !any(&t24) { break; }
			x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x6 = 0u32;
			let mut t27 = t24;
			loop {
				let t28: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x6 < a4 { u32::MAX } else { 0 }), x5[r])));
				t27 = t27 & t28;
				if !any(&t27) { break; }
				let t29 = splat(x6);
				let t30 = i7cec9011636168fb(l, lid0, t27, (t23.as_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t29);
				let t31: R<4>;
				let t32 = bits(&t27);
				if t32.count_ones() <= 2 {
					let t33 = words2(x2);
					let mut t34 = [0u32; 16];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), a2, t33[j], x6);
						let t37: u64 = t36 as u64;
						t34[j] = t37 as u32;
						t34[8 + j] = (t37 >> 32) as u32;
					}
					t31 = regs4(t34);
				} else {
					let t38 = splat(x6);
					t31 = i1c5ec8f209decd30(l, lid0, t27, t6, x2, t38);
				}
				let t39 = eq64(t30, t31);
				x5 = bsl_r(t27, t39, x5);
				let t40 = t27 & live;
				let t41 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t42 = t24 & x5;
			{
				res = bsl_r(t42, x4, res);
				live = live & !t42;
			}
			let t43 = t24 & live;
			x4 = i54046b606003e079(l, lid0, t43, t23.as_ptr() as *const u8, 0u32);
			t24 = t24 & live;
		}
		if any(&live) {
			let t44 = splat(4294967295u32);
			res = bsl_r(live, t44, res);
			live = live & !live;
		}
	}
	res
}

/// `ukl_stc_u32`.
pub(super) unsafe fn i5e2abd9e06a7ee54(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u64) {
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = 1i32 != 0;
	if t0 {
		t0 = ((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) & 3u32) == 0u32;
	}
	if t0 {
		(x0.wrapping_add(x1 as usize) as *mut u32).write_unaligned(x2 as u32);
	} else {
		i4eeba803173490f2(l, lid0, live, x0, x1, x2, 32u32);
	}
}

/// `sk_label_remove`.
pub(super) unsafe fn i5e79fc73b24d01df(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<4> = t0;
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t1 = ica40f2af5d38ade3(l, lid0, live, x1);
	let t2 = !t1;
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		x3 = i286f656df1121ce3(l, lid0, live, x0, x1);
		let t4 = ix_on(live, x3);
		x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t4, 16);
		let t5 = lt64(x2_w, x4);
		let mut t6 = Z4;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			t6 = bsl_w(t7, x2_w, t6);
		}
		{
			t6 = bsl_w(t8, x4, t6);
		}
		x2_w = t6;
		let t9 = ix_on(live, x3);
		let t10 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t9, 16);
		let t11 = ne64(t10, x1);
		let t12 = eq64(x2_w, splat64(0u64));
		let t13 = t11 | t12;
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = splat64(2u64) * x4;
			let t16 = t15 * x2_w;
			let t17 = x2_w * x2_w;
			let t18 = t16 - t17;
			let t19 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) - t18;
			let t20 = words4(t19);
			let t21 = bits(&live);
			if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t20[8 + j] as u64) << 32 | t20[j] as u64); }
			let t22 = ix_on(live, x3);
			let t23 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t22, 16);
			let t24 = t23 - x2_w;
			let t25 = words2(x3);
			stj_u64(live, t24, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t25[j] as usize * 16));
			let t26 = eq64(x4, x2_w);
			let t27 = live & t26;
			{
				let t28 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
				if any(&t27) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
		}
	}
}

/// `ukl_max`.
pub(super) unsafe fn i5e81ecd502428075(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x1, t1);
	}
	{
		t1 = bsl_r(t3, x0, t1);
	}
	res = t1;
	return res;
}

/// `wave_source_count_items_n`.
#[inline]
pub(super) unsafe fn i5e985ed3fe41e709(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `wv_wave`.
pub(super) unsafe fn i5ea6efd146c1e7fe(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = i3235ebf0dfd9f4aa(l, lid0, live, t0, x1);
	let t2 = splat(20u32);
	let t3 = t1 + t2;
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `runs_same`.
pub(super) unsafe fn i5eb7d00ccccb48d8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	x3 = 0u32;
	x4 = i41f7a573c6422e95(l, lid0, live, x0);
	't0: loop {
		if !(x3 < x4) { break; }
		let t1 = i6f40dc79b0e1cf37(l, lid0, live, x0, x1, x3);
		let t2 = i6f40dc79b0e1cf37(l, lid0, live, x0, x2, x3);
		if ((t1) != (t2)) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `runs_nets`.
#[inline]
pub(super) unsafe fn i5ec5b396dcd46c47(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(624u64);
	let t1 = lda_u64(t0, live);
	res = x0 + t1;
	return res;
}

/// `ch_pattern_hash`.
#[inline]
pub(super) unsafe fn i5ed37f2b5d2ace2c(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = x0.wrapping_mul(2654435761u32) ^ x1.wrapping_mul(2246822519u32);
	res = x2 ^ x2.wrapping_shr(15u32 as u32);
	return res;
}

/// `rel_create`.
pub(super) unsafe fn i5ee4cb4d69e8beb0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 256u32.wrapping_add(x4.wrapping_add(1u32).wrapping_mul(776u32));
	x8 = i8eac44cf4742a1ab(l, lid0, live, arg5, x2, x7, 64u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x8, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			if !(x9 < x7) { break; }
			let t3 = splat(x9);
			let t4 = x8 + t3;
			let t5 = splat64(0u64);
			let t6 = words2(t4);
			stj_u64(live, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
			x9 = x9.wrapping_add(8u32);
		}
		let t7 = Z2;
		let t8 = x8 + t7;
		let t9 = splat(x4);
		let t10 = words2(t8);
		stj_u32(live, t9, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
		let t11 = splat(208u32);
		let t12 = x8 + t11;
		let t13 = words2(t12);
		stj_u32(live, t0, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
		let t14: u32;
		if ((x5) == (4294967295u32)) {
			t14 = 0u32;
		} else {
			t14 = x5;
		}
		let t15 = splat((t14 as u16) as u32);
		let t16 = words2(x8);
		stj_u16(live, t15, |j| (x0.wrapping_add(16u64 as usize) as *mut u8).add(t16[j] as usize * 1));
		let t17: u32;
		if ((x5) == (4294967295u32)) {
			t17 = 0u32;
		} else {
			t17 = 1u32;
		}
		let t18 = splat(32u32);
		let t19 = x8 + t18;
		let t20 = splat(t17);
		let t21 = words2(t19);
		stj_u32(live, t20, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22 = splat(40u32);
		let t23 = x8 + t22;
		let t24 = splat(256u32);
		let t25 = x8 + t24;
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 8];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i423a09ceaa830246(l, lid0, splat(u32::MAX), x6);
				t28[j] = t30;
			}
			t26 = regs2(t28);
		} else {
			let t31 = i423a09ceaa830246(l, lid0, live, x6);
			t26 = splat(t31);
		}
		let t32 = bits(&live);
		if t32.count_ones() <= 2 {
			let t33 = words2(t23);
			let t34 = words2(t25);
			let t35 = words2(t26);
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ib1aa4692930c7f40(l, lid0, splat(u32::MAX), x0, t33[j], t34[j], x3, x4, t35[j]);
			}
		} else {
			i1e129e640230e06e(l, lid0, live, x0, t23, t25, x3, x4, t26);
		}
		x10 = t7;
		x10 = splat(4u32);
		let t37 = splat(72u32);
		let t38 = x8 + t37;
		let t39 = x8 + t24;
		let t40 = splat(x4.wrapping_mul(776u32));
		let t41 = t39 + t40;
		let t42 = splat(6u32);
		i65137e85482f52db(l, lid0, live, x0, t38, t41, &mut x10, 1u32, t42);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `rr_lang_names`.
#[inline]
pub(super) unsafe fn i5f254c85d9d175fc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	return res;
}

/// `text_ascii`.
pub(super) unsafe fn i5f70eb002443962f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = x1 + t0;
	x4 = if09668606600aa7b(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x4);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4: R<2> = lo(x5);
		let t5 = x0 + cat_w(t4, Z2);
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = t8 & t2;
		if any(&t9) {
			let t10 = splat(4294967295u32);
			res = bsl_r(t2, t10, res);
			live = live & !t2;
		}
		let t11 = t2 & live;
		let t12 = splat(1u32);
		let t13 = x5 + t12;
		let t14 = x5;
		x5 = t13;
		t2 = t2 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		return res;
	}
	res
}

/// `sha_block`.
pub(super) unsafe fn i5ff0710f83c6c704(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5 = [0u8; 256];
	let mut x6: [R<2>; 64] = [Z2; 64];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x24: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z2; 15];
	let mut live = splat(u32::MAX);
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 256); }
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
		x8 = 0u32;
		x9 = 0u32;
		loop {
			if !(x9 < 4u32) { break; }
			x10 = 64u32.wrapping_mul(x4).wrapping_add(4u32.wrapping_mul(x7)).wrapping_add(x9);
			if ((x10) < (x3)) {
				x11 = (x1.wrapping_add((x2.wrapping_add(x10) as u64) as usize) as *const u8).read_unaligned() as u32;
			} else {
				if ((x10) == (x3)) {
					x11 = 128u32;
				} else {
					x11 = 0u32;
				}
			}
			x8 = x8.wrapping_shl(8u32 as u32) | x11;
			let t0 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t1 = (x7 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(x8);
		x6[t1] = t2;
		let t3 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x12 = x3.wrapping_add(9u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
	if (((x4).wrapping_add(1u32)) == (x12)) {
		let t4 = 14u64.wrapping_mul(4u64) as usize / 4;
		let t5 = splat(x3.wrapping_shr(29u32 as u32));
		x6[t4] = t5;
		let t6 = 15u64.wrapping_mul(4u64) as usize / 4;
		let t7 = splat(x3.wrapping_shl(3u32 as u32));
		x6[t6] = t7;
	}
	x13 = 16u32;
	loop {
		if !(x13 < 64u32) { break; }
		let t8 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t8], 7u32);
		let t10 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t11 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t10], 18u32);
		let t12 = t9 ^ t11;
		let t13 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t14: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[t13][r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
		x14 = t12 ^ t14;
		let t15 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t16 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t15], 17u32);
		let t17 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t18 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t17], 19u32);
		let t19 = t16 ^ t18;
		let t20 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t21: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[t20][r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
		x15 = t19 ^ t21;
		let t22 = (x13.wrapping_sub(16u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t23 = x6[t22] + x14;
		let t24 = (x13.wrapping_sub(7u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t25 = t23 + x6[t24];
		let t26 = t25 + x15;
		let t27 = (x13 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t27] = t26;
		let t28 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	x16 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x20 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x21 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x22 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x23 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x24 = 0u32;
	loop {
		if !(x24 < 64u32) { break; }
		let t29 = ib41799186c05285a(l, lid0, splat(u32::MAX), x20, 6u32);
		let t30 = ib41799186c05285a(l, lid0, splat(u32::MAX), x20, 11u32);
		let t31 = t29 ^ t30;
		let t32 = ib41799186c05285a(l, lid0, splat(u32::MAX), x20, 25u32);
		x25 = t31 ^ t32;
		let t33 = x20 & x21;
		let t34 = !x20;
		let t35 = t34 & x22;
		x26 = t33 ^ t35;
		let t36 = x23 + x25;
		let t37 = t36 + x26;
		let t38 = splat(((x5.as_mut_ptr() as *const u8).wrapping_add((x24 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t39 = t37 + t38;
		let t40 = (x24 as u64).wrapping_mul(4u64) as usize / 4;
		x27 = t39 + x6[t40];
		let t41 = ib41799186c05285a(l, lid0, splat(u32::MAX), x16, 2u32);
		let t42 = ib41799186c05285a(l, lid0, splat(u32::MAX), x16, 13u32);
		let t43 = t41 ^ t42;
		let t44 = ib41799186c05285a(l, lid0, splat(u32::MAX), x16, 22u32);
		x28 = t43 ^ t44;
		let t45 = x16 & x17;
		let t46 = x16 & x18;
		let t47 = t45 ^ t46;
		let t48 = x17 & x18;
		x29 = t47 ^ t48;
		x23 = x22;
		x22 = x21;
		x21 = x20;
		x20 = x19 + x27;
		x19 = x18;
		x18 = x17;
		x17 = x16;
		let t49 = x27 + x28;
		x16 = t49 + x29;
		let t50 = x24;
		x24 = x24.wrapping_add(1u32);
	}
	let t51 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t52 = t51 + x16;
	(x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t52[1]));
	let t53 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t54 = t53 + x17;
	(x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t54[1]));
	let t55 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t56 = t55 + x18;
	(x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t56[1]));
	let t57 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t58 = t57 + x19;
	(x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t58[1]));
	let t59 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t60 = t59 + x20;
	(x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t60[1]));
	let t61 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t62 = t61 + x21;
	(x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t62[1]));
	let t63 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t64 = t63 + x22;
	(x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t64[1]));
	let t65 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t66 = t65 + x23;
	(x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t66[1]));
}

/// `layer_get`.
pub(super) unsafe fn i60386ca2b95bb2bc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 184);
	ieed7a9f8320a919b(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 184);
	let t5 = tst_r(t4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 184);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 184);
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
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 184);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 184);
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
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 184);
			let t37 = splat(2u32);
			let t38 = ceq_r(t36, t37);
			let mut t39 = Z4;
			let t40 = live & t38;
			let t41 = live & !t38;
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 184);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 184);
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
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 184);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 184);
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

/// `room_of_room_of_items_n`.
#[inline]
pub(super) unsafe fn i6043c0ce46caf38a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_bloom_clear`.
pub(super) unsafe fn i604982a30a931dde(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = iota(x2i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t4, 304);
	let t6 = id6a5a87afdb46d2f(l, lid0, live, t5);
	let t7 = iota(x3);
	let t8 = i90030c83b6b4079c(l, lid0, live, x1, t2, t6, t7);
	let t9 = splat64(0u64);
	let t10 = words2(t8);
	stj_u64(live, t9, |j| (x1 as *mut u8).add(t10[j] as usize * 1));
}

/// `kill_rank`.
pub(super) unsafe fn i60602e4611bc1d82(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = x2 & (!63u32);
	let t0: u32;
	if (((x3).wrapping_add(64u32)) < (x1)) {
		t0 = x3.wrapping_add(64u32);
	} else {
		t0 = x1;
	}
	x4 = t0;
	x5 = x3;
	x6 = x3;
	loop {
		if !(x6 < x4) { break; }
		let mut t1: bool = x6 != x2;
		if t1 {
			t1 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), x0, x6, x2);
		}
		let t2: u32;
		if t1 {
			t2 = 1u32;
		} else {
			t2 = 0u32;
		}
		x5 = x5.wrapping_add(t2);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `consolidate_places_inner`.
pub(super) unsafe fn i6074909417a21f33(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15 = Z2;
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
		let t11 = i2d77f76d95ae4c9c(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i7ecc7e43b0d5e686(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = ix_on(live, t13);
		let t23 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t22, 104);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t24, 104);
		x15 = ic7aab19cdb1ec431(l, lid0, live, t21, 32u32, t23, t25);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 40);
		let t28 = ie97465fd132fcc5e(l, lid0, live, t27);
		let t29 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = clt_r(t0, t30);
		let t32 = live & t31;
		if any(&t32) {
			let t33 = ib168dc9bf30b59ac(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13);
			i8d95ab4040a03559(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13, t33.as_ptr() as *const u8, 0u32, x10);
		}
		let t34 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t35 = clt_r(t0, t34);
		let t36 = live & t35;
		if any(&t36) {
			ie1a7e3ac719fe62c(l, lid0, t36, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t37 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(live, t13);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 216);
		let t40 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t41 = ix_on(live, t13);
		let t42 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t41, 216);
		let t43 = t39 + t42;
		let t44 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t45 = t43 * t44;
		let t46 = clt_r(t0, t45);
		let t47 = live & t46;
		if any(&t47) {
			let t48 = ib168dc9bf30b59ac(l, lid0, t47, t11.as_ptr() as *const u8, 0u32, x13);
			icb6c87a6c5c4c942(l, lid0, t47, x13, t19.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x15, x10);
		}
		let t49 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t13);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 216);
		let t52 = ib168dc9bf30b59ac(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x13);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t53, 304);
		let t55 = splat(1u32);
		let t56 = t54 + t55;
		let t57 = t51 * t56;
		let t58 = clt_r(t0, t57);
		let t59 = live & t58;
		if any(&t59) {
			let t60 = ib168dc9bf30b59ac(l, lid0, t59, t11.as_ptr() as *const u8, 0u32, x13);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = words2(x15);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(304));
					i8ed4fdab4c5b9d61(l, lid0, x13, t64, t65, t62[j], x10.wrapping_add(j as u32));
				}
			} else {
				i5c274b2f7fc19dc8(l, lid0, t59, x13, t19.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
	}
}

/// `consolidate_encplan_items_inner`.
pub(super) unsafe fn i60b3068f654f3070(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ia61986b628d5315f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia61986b628d5315f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `pcol_whole`.
pub(super) unsafe fn i60f50eb3de826f5d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = i858d8ff0e83197a8(l, lid0, live, x0.wrapping_add(8usize), x1);
	let t0: i64;
	if ((x2) == (0u32)) {
		t0 = x3;
	} else {
		let t1 = i858d8ff0e83197a8(l, lid0, live, x0.wrapping_add(72usize), x1);
		t0 = ((x3 as u64).wrapping_shl((x2 as u64) as u32) | (t1 as u64)) as i64;
	}
	res = t0;
	return res;
}

/// `runs_arity`.
#[inline]
pub(super) unsafe fn i61236e0dd72aa90f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(344u64);
	res = lda_u32(t0, live);
	return res;
}

/// `kill_place_pass`.
#[inline]
pub(super) unsafe fn i61293251d7a0c423(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ice860f928a9372d0(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	x9 = ic69443f126937187(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	let t0 = ifea1c13c539d0861(l, lid0, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	(x3.wrapping_add((x9.wrapping_add(4u32.wrapping_mul(t0)) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned());
}

/// `rr_sym_at`.
#[inline]
pub(super) unsafe fn i615bbdcd81715c06(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 328u32.wrapping_add(8u32.wrapping_mul(x1)) as u64;
	return res;
}

/// `rl_find`.
pub(super) unsafe fn i61711fbaa439b341(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if ((x1) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<2>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let mut t3 = [0u32; 8];
			let mut t4 = t2;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), x0);
				t3[j] = t5;
			}
			t1 = regs2(t3);
		} else {
			let t6 = i5970ec8cf571d498(l, lid0, t0, x0);
			t1 = splat(t6);
		}
		let t7 = splat(x2);
		let t8 = clt_r(t7, t1);
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9: R<2>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x0, x2, 0u32);
				t11[j] = t13;
			}
			t9 = regs2(t11);
		} else {
			let t14 = i4e5e03d51a50f3d7(l, lid0, t0, x0, x2, 0u32);
			t9 = splat(t14);
		}
		let t15 = splat(x1);
		let t16 = ceq_r(t9, t15);
		let t17 = t16 & t0;
		if any(&t17) {
			let t18 = splat(x2);
			res = bsl_r(t0, t18, res);
			live = live & !t0;
		}
		let t19 = t0 & live;
		let t20 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t21 = splat(4294967295u32);
		res = bsl_r(live, t21, res);
		return res;
	}
	res
}

/// `atoms_of`.
pub(super) unsafe fn i617288eb7810a06e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> [[u8; 16]; 8] {
	let mut x1_12: u32 = 0;
	let mut x1_8 = Z2;
	let mut x1_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = Z2;
	x1_12 = 0u32;
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u32(t2, live);
	let mut t3 = [[0u8; 16]; 8];
	let t4 = words4(x1_0);
	let t5 = words2(x1_8);
	for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12); }
	for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `anti_rows_anti_items_n`.
#[inline]
pub(super) unsafe fn i6174a72d52e355fc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `state_live`.
pub(super) unsafe fn i61af8727c4f7cec6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = ifa46a9c4b99a643c(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = splat64(x0 as usize as u64);
		let t5 = ief9a5e5d927dcf60(l, lid0, t2, t4, x3);
		let t6 = splat64(x0 as usize as u64);
		let t7 = splat(x1);
		let t8 = splat(x2);
		let t9 = i8f21f7a4087aa8cf(l, lid0, t2, t6, t7, x3, t5.as_ptr() as *const u8, 0u32, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	res = t3;
	return res;
}

/// `wave_semi_write_items_n`.
#[inline]
pub(super) unsafe fn i61be20f1050b4d30(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `blob_find`.
pub(super) unsafe fn i61fc3e5f307d7ad7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i7638995851f19fba(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i54046b606003e079(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x5, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let mut t5 = Z2;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t6 = t6 & t7;
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = ib22974c45b223b2c(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = bsl_r(t6, t11, x6);
			let t12 = t6 & live;
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14 = !x6;
		let t15 = t2 & t14;
		if any(&t15) {
			t5 = t5 | t15;
		}
		let t16: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r])));
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = ib22974c45b223b2c(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<2> = lo(t18);
			(*x3)[0] = bsl_r(t16, t19, (*x3)[0]);
			let t20 = splat(5u32);
			let t21 = ib22974c45b223b2c(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<2> = lo(t21);
			(*x3)[1] = bsl_r(t16, t22, (*x3)[1]);
			let t23 = splat(6u32);
			let t24 = ib22974c45b223b2c(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[2] = bsl_r(t16, t25, (*x3)[2]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t26, res);
			live = live & !t16;
		}
		let t27 = t2 & live;
		let t28 = i54046b606003e079(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = bsl_r(t27, t28, x5);
		t2 = t2 & live;
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t29, res);
		live = live & !live;
	}
	res
}

/// `phase_encruns`.
pub(super) unsafe fn i62129e61fed0caea(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12] = [Z2; 9];
	let [mut x11, mut x13] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 184);
	let t3 = splat(1u32);
	let t4 = cgt_r(t2, t3);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(88u64 as usize) as *const u8, t8, 184);
		t5 = bsl_r(t6, t9, t5);
	}
	{
		t5 = bsl_r(t7, t3, t5);
	}
	x2 = t5;
	let t10 = iota(x1);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), t10[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), x2[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4))]);
	let mut t12x = [0u32; 8];
	let mut t12y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t12x.as_mut_ptr().add(4 * r), t10[r]); vst1q_u32(t12y.as_mut_ptr().add(4 * r), x2[r]); }
	for j in 0..8 { t12x[j] = (t12x[j] as u32).checked_rem(t12y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t12x.as_ptr().add(0)), vld1q_u32(t12x.as_ptr().add(4))]);
	let t13 = ix_on(live, t0);
	let t14 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(68u64 as usize) as *const u8, t13, 184);
	let t15 = t14 + x3;
	let t16 = Z2;
	let t17 = ic63f7646e8e2e8e9(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, t15, t16, t16);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(52u64 as usize) as *const u8, t18, 184);
	let t20 = splat(4u32);
	let t21 = t20 * x3;
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t22, 184);
	let t24 = t23 + t3;
	let t25 = t21 * t24;
	x6 = t19 + t25;
	let t26 = ix_on(live, t0);
	let t27 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(56u64 as usize) as *const u8, t26, 184);
	let t28 = splat(8u32);
	let t29 = t28 * x3;
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t30, 184);
	let t32 = t29 * t31;
	x7 = t27 + t32;
	let t33 = ceq_r(x4, t16);
	let t34 = live & t33;
	if any(&t34) {
		let t35 = ix_on(t34, t0);
		let t36 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t35, 184);
		let t37 = ix_on(t34, t0);
		let t38 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t37, 184);
		let t39 = ix_on(t34, t0);
		let t40 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t39, 184);
		let t41 = ix_on(t34, t0);
		let t42 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(68u64 as usize) as *const u8, t41, 184);
		let t43 = t42 + x3;
		let t44: R<2>;
		let t45 = bits(&t34);
		if t45.count_ones() <= 2 {
			let t46 = words2(t43);
			let mut t47 = [0u32; 8];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = (x0b.wrapping_add(72u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184));
				let t50 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), t49, t46[j], 0u32, 0u32);
				t47[j] = t50;
			}
			t44 = regs2(t47);
		} else {
			t44 = i94b5b4f08aee76ac(l, lid0, t34, x0b.wrapping_add(72u64 as usize), x0i, t43, t16, t16);
		}
		let t51 = splat(56u32);
		let t52 = t44 + t51;
		let t53: R<2> = lo(t52);
		let t54 = t40 + cat_w(t53, Z2);
		let t55 = lda_u32(t54, t34);
		let t56 = t20 * t55;
		let t57 = x6 + t56;
		let t58: R<2> = lo(t57);
		let t59 = t38 + cat_w(t58, Z2);
		sta_u32(t59, t34, t36);
	}
	let t60 = splat(128u32);
	x8 = x4 * t60;
	let t61 = ix_on(live, t0);
	let t62 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t61, 184);
	let t63 = x8 + t60;
	x9 = i3fbb7c903d16894b(l, lid0, live, t62, t63);
	let t64 = cge_r(x8, x9);
	let t65 = live & t64;
	{
		live = live & !t65;
	}
	if any(&live) {
		let t66 = ix_on(live, t0);
		let t67 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t66, 184);
		let t68 = ix_on(live, t0);
		let t69 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(68u64 as usize) as *const u8, t68, 184);
		let t70 = t69 + x3;
		let t71 = i9dc3d0eee19dc4fc(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, t70, x4, t16);
		let t72 = splat(60u32);
		let t73 = t71 + t72;
		let t74: R<2> = lo(t73);
		let t75 = t67 + cat_w(t74, Z2);
		x10 = lda_u32(t75, live);
		let t76 = cgt_r(x8, t16);
		let mut t77 = Z4;
		let t78 = live & t76;
		let t79 = live & !t76;
		if any(&t78) {
			let t80 = x8 - t3;
			let t81 = i0f556075f428d754(l, lid0, t78, x0b, x0i, t17.as_ptr() as *const u8, 0u32, t80);
			t77 = bsl_w(t78, t81, t77);
		}
		{
			let t82 = splat64(0i64 as u64);
			t77 = bsl_w(t79, t82, t77);
		}
		x11 = t77;
		x12 = x8;
		let mut t83 = live;
		loop {
			let t84 = clt_r(x12, x9);
			t83 = t83 & t84;
			if !any(&t83) { break; }
			x13 = i0f556075f428d754(l, lid0, t83, x0b, x0i, t17.as_ptr() as *const u8, 0u32, x12);
			let t85 = ceq_r(x12, t16);
			let t86 = ne64(x13, x11);
			let t87 = t85 | t86;
			let t88 = t83 & t87;
			if any(&t88) {
				let t89 = ix_on(t88, t0);
				let t90 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t89, 184);
				let t91 = t20 * x10;
				let t92 = x6 + t91;
				let t93: R<2> = lo(t92);
				let t94 = t90 + cat_w(t93, Z2);
				sta_u32(t94, t88, x12);
				let t95 = ix_on(t88, t0);
				let t96 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t95, 184);
				let t97 = t28 * x10;
				let t98 = x7 + t97;
				let t99: R<2> = lo(t98);
				let t100 = t96 + cat_w(t99, Z2);
				sta_u64(t100, t88, x13);
				let t101 = x10;
				x10 = x10 - t88;
			}
			x11 = x13;
			let t102 = t83 & live;
			let t103 = x12 + t3;
			let t104 = x12;
			x12 = t103;
		}
	}
}

/// `wv_chain_at`.
#[inline]
pub(super) unsafe fn i62155d9512bf46fa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add(488usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

