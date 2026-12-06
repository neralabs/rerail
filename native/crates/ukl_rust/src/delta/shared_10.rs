//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_enckeys_items_inner`.
pub(super) unsafe fn i34cfe6c40086391f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i494c2b49e2845308(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i494c2b49e2845308(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `text_next`.
pub(super) unsafe fn i34e4134dbb25b0cc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t49: R<2> = lo(t47);
				let t50 = t46 + cat_w(t49, Z2);
				let t51 = lda_u8(t50, t38);
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t65: R<2> = lo(t63);
				let t66 = t62 + cat_w(t65, Z2);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = iccbc0c3bac0a0114(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = iccbc0c3bac0a0114(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = iccbc0c3bac0a0114(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = iccbc0c3bac0a0114(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = iccbc0c3bac0a0114(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = ic1a4fc52f02c81ab(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z2;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = iccbc0c3bac0a0114(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t101 = iccbc0c3bac0a0114(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}

/// `house_header_inner`.
pub(super) unsafe fn i34ef0ea34a6959a3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d8114d53f61549b(l, lid0, live, t11, arg2.wrapping_add(16usize), 16u32);
		if ((((((arg2.wrapping_add(144usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t12.wrapping_add(344usize) as *mut u32).write_unaligned(7u32);
			let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t13.wrapping_add(348usize) as *mut u32).write_unaligned(4294967295u32);
			let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t14.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(376usize) as *mut u32).write_unaligned(16843009u32);
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(380usize) as *mut u32).write_unaligned(65792u32);
			let t22 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(396usize) as *mut u32).write_unaligned(394500u32);
			let t26 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t27 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t28 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t30 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t32 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t33 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t34 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t35 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t36 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t37 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t38 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t39 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t40 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t41 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t42 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t43 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t44 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t45 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t44, (t45.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `rr_nodes`.
#[inline]
pub(super) unsafe fn i3564456b4c7d24f6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(40usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_first`.
#[inline]
pub(super) unsafe fn i3582eea3a10c77e6(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i17446045e25d06db(l, lid0, arg5, x1);
	res = (t0.wrapping_add(3u64.wrapping_mul(4u64) as usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `ch_pv_arity`.
pub(super) unsafe fn i35a848111d7b979d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = iota(x2i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t4, 56);
		let t6: R<2>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = words4(x1);
			let t9 = words2(t5);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j], 16u32);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = i1d6107b802806e0e(l, lid0, t2, x1, t5, 16u32);
		}
		let t13: R<2>;
		let t14 = bits(&t2);
		if t14.count_ones() <= 2 {
			let t15 = words2(t6);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = iad66f4e48ed3ecd0(l, lid0, splat(u32::MAX), t15[j]);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			t13 = i61ffaba85f7e2bd3(l, lid0, t2, t6);
		}
		res = bsl_r(t2, t13, res);
		live = live & !t2;
	}
	if any(&live) {
		x4 = ia0f9e7cde2b8dff1(l, lid0, live, x0, x1, x2b, x2i, x3);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x4, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22: R<2>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let t24 = words4(x1);
				let t25 = words2(x4);
				let mut t26 = [0u32; 8];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], 12u32);
					t26[j] = t28;
				}
				t22 = regs2(t26);
			} else {
				t22 = i1d6107b802806e0e(l, lid0, t21, x1, x4, 12u32);
			}
			let t29 = splat(1u32);
			let t30 = t22 + t29;
			res = bsl_r(t21, t30, res);
			live = live & !t21;
		}
		if any(&live) {
			let t31 = iota(x2i);
			let t32 = ix_on(live, t31);
			let t33 = ld_u64(x2b as *const u8, t32, 56);
			let t34 = ix_on(live, t31);
			let t35 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t34, 56);
			let t36 = i13051206617fb895(l, lid0, live, x0, x3);
			let t37 = i01879d3765351561(l, lid0, live, x0, x3);
			let t38 = icfb3d2082cf714c9(l, lid0, live, x0, t33, t35, t36, t37);
			res = bsl_r(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_f16_size`.
pub(super) unsafe fn i35bc10ea8643afa1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = ie00bdf17a9f084ef(l, lid0, live, x0, x1, x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<2> = lo(t6);
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words2(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i510e486e7e244b00(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			t8 = i5e81ecd502428075(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `text_same`.
pub(super) unsafe fn i35ceaaddb4ee9348(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> R<2> {
	let mut x2 = [[0u8; 40]; 8];
	let mut x3 = [[0u8; 40]; 8];
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i1f71eeb1ac36348e(l, lid0, live, x0);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let t2 = i1f71eeb1ac36348e(l, lid0, live, x1);
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(t2.as_ptr(), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10: *const u8 = ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t11 = i3f8c6069bb6b026a(l, lid0, t10);
				t8[j] = t11 as u32;
			}
			t6 = regs2(t8);
		} else {
			t6 = i19d308f22aa905f3(l, lid0, t4, x2.as_mut_ptr() as *const u8, 0u32);
		}
		x4 = t6;
		let t12: R<2>;
		let t13 = bits(&t4);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 8];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16: *const u8 = ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t17 = i3f8c6069bb6b026a(l, lid0, t16);
				t14[j] = t17 as u32;
			}
			t12 = regs2(t14);
		} else {
			t12 = i19d308f22aa905f3(l, lid0, t4, x3.as_mut_ptr() as *const u8, 0u32);
		}
		x5 = t12;
		let t18 = cne_r(x4, x5);
		let t19 = t4 & t18;
		{
			let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t19, t20, res);
			live = live & !t19;
		}
		let t21 = t4 & live;
		if any(&t21) {
			let t22 = splat(0i32 as u32);
			let t23: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t22[r]))));
			let t24 = t21 & t23;
			{
				let t25 = splat((-1i32) as u32);
				let t26 = ceq_r(x4, t25);
				res = bsl_r(t24, t26, res);
				live = live & !t24;
			}
		}
		let t27 = t4 & live;
		t4 = t4 & live;
	}
	res
}

/// `st_rel`.
#[inline]
pub(super) unsafe fn i363b06b5ed58c25c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `runs_claim`.
pub(super) unsafe fn i365322609480ee58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x3 = i10f8f4ce6b9f29da(l, lid0, live, x0.wrapping_add(336usize), x1);
	let t0 = splat(x1);
	let t1 = x3 + t0;
	let t2 = splat(x2);
	let t3 = cgt_r(t1, t2);
	let t4 = live & t3;
	if any(&t4) {
		let t5 = splat(x1);
		let t6 = x3 + t5;
		let t7 = splat(x2);
		let t8 = cgt_r(x3, t7);
		let mut t9 = Z2;
		let t10 = t4 & t8;
		let t11 = t4 & !t8;
		{
			t9 = bsl_r(t10, x3, t9);
		}
		{
			let t12 = splat(x2);
			t9 = bsl_r(t11, t12, t9);
		}
		let t13 = t6 - t9;
		let t14 = splat64(x0.wrapping_add(340usize) as usize as u64);
		let t15 = i1e5b5188ef48fa5e(l, lid0, t4, t14, t13);
		let t16 = splat(4294967295u32);
		res = bsl_r(t4, t16, res);
		live = live & !t4;
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = live & !live;
	}
	res
}

/// `cache_open_open_items_n`.
#[inline]
pub(super) unsafe fn i36c058eb18e83913(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `packed_perm`.
pub(super) unsafe fn i36d67f34075042e9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 8u32);
	let t2: R<2> = lo(t1);
	x2 = x0 + cat_w(t2, Z2);
	let t3 = addrs_w(x2, live);
	x3 = 0u32;
	let t4 = x0 + splat64(12u64);
	x4 = lda_u32(t4, live);
	let mut t5 = live;
	loop {
		let t6 = splat(x3);
		let t7 = clt_r(t6, x4);
		t5 = t5 & t7;
		if !any(&t5) { break; }
		let t8 = x2 + splat64(x3.wrapping_mul(200u32) as u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((x3.wrapping_mul(200u32) as u64) as u64 as usize));
		let t10 = t8 + splat64(0u64);
		let t11: [usize; 8] = core::array::from_fn(|j| t9[j].wrapping_add(0u64 as u64 as usize));
		let t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
		let t13 = ceq_r(t12, x1);
		let t14 = t5 & t13;
		{
			let t15 = x2 + splat64(x3.wrapping_mul(200u32) as u64);
			let t16: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((x3.wrapping_mul(200u32) as u64) as u64 as usize));
			res = bsl_w(t14, t15, res);
			live = live & !t14;
		}
		let t17 = t5 & live;
		let t18 = x3;
		x3 = x3.wrapping_add(1u32);
		t5 = t5 & live;
	}
	if any(&live) {
		let t19 = splat64(0u64);
		res = bsl_w(live, t19, res);
		live = live & !live;
	}
	res
}

/// `ch_fn_entries`.
pub(super) unsafe fn i36f2b86f912bc539(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x2, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(1u32);
	let t2 = i964e6830cbee7fa4(l, lid0, live, t0, x1, t1);
	let t3: R<2> = R(core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t4 = splat(255u32);
	x2 = t3 & t4;
	x3 = 1u32;
	loop {
		if !(x3 < 3u32) { break; }
		let t5 = splat64(x0 as usize as u64);
		let t6 = splat(1u32.wrapping_add(x3));
		x4 = i964e6830cbee7fa4(l, lid0, live, t5, x1, t6);
		let t7 = Z2;
		let t8 = cne_r(x4, t7);
		let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
		let t10 = splat(15u32);
		let t11 = t9 & t10;
		let t12 = cgt_r(t11, x2);
		let t13 = t8 & t12;
		let t14 = live & t13;
		{
			let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
			let t16 = t15 & t10;
			x2 = bsl_r(t14, t16, x2);
		}
		let t17 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2 + t1;
	return res;
}

/// `rr_of`.
pub(super) unsafe fn i36f569fabe94e15a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: *const u8, x3: u64, x4: u64, x5: *const u8, x6: *const u8) -> [u8; 176] {
	let mut x7 = [0u8; 176];
	let mut live = k;
	let mut res: [u8; 176] = [0u8; 176];
	if !any(&live) { return res; }
	((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0.wrapping_add(x1 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add(x3 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x5);
	((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x6);
	((x7.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	let t0: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	if90ce4306912dfb4(l, lid0, live, t0, x4, (x7.as_mut_ptr() as *const u8).wrapping_add(40usize));
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 176]).read_unaligned();
	return res;
}

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn i3743a8111a6dfa94(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u64 = 0;
	let mut x19: u64 = 0;
	let mut x20: u64 = 0;
	let mut x21: u32 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u64 = 0;
	let mut x26: u64 = 0;
	let mut x27: u32 = 0;
	let mut x28: u64 = 0;
	let mut x29: u64 = 0;
	let mut x30: u64 = 0;
	let mut x31: u8 = 0;
	let mut x32: u64 = 0;
	let mut x33: u8 = 0;
	let mut x34: u64 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u8 = 0;
	let mut x41: u64 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u64 = 0;
	let mut x47: u64 = 0;
	let mut x48: u64 = 0;
	let mut x49: u64 = 0;
	let mut x50: u32 = 0;
	let mut x51: u64 = 0;
	let mut x52: u64 = 0;
	let mut x53: u64 = 0;
	let mut x54: u64 = 0;
	let mut x55: u64 = 0;
	let mut x56: u8 = 0;
	let mut x57: u64 = 0;
	let mut x58: u64 = 0;
	let mut x59: u64 = 0;
	let mut x60: u64 = 0;
	let mut x61: u64 = 0;
	let mut x62: u64 = 0;
	let mut x63: u8 = 0;
	let mut x64: u64 = 0;
	let mut x65: u64 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u32 = 0;
	let mut x70: u64 = 0;
	let mut x71: u64 = 0;
	let mut x72: u64 = 0;
	let mut x73: u64 = 0;
	let mut x74: u32 = 0;
	let mut x75: u64 = 0;
	let mut x76: u64 = 0;
	let mut x77: u64 = 0;
	let mut x78: u64 = 0;
	let mut x79: u64 = 0;
	let mut x80: u64 = 0;
	let mut x81: u64 = 0;
	let mut x82: u64 = 0;
	let mut x83: u8 = 0;
	let mut x84: u32 = 0;
	let mut x85: u64 = 0;
	let mut x86: u64 = 0;
	let mut x87: u64 = 0;
	let mut x88: u8 = 0;
	let mut x89: u64 = 0;
	let mut x90: u32 = 0;
	let mut x91: u64 = 0;
	let mut x92: u32 = 0;
	let mut x93: u32 = 0;
	let mut x94: u32 = 0;
	let mut x95: u32 = 0;
	let mut x96: u32 = 0;
	let mut x97: u64 = 0;
	let mut x98: u64 = 0;
	let mut x99: u64 = 0;
	let mut x100: u8 = 0;
	let mut x101: u64 = 0;
	let mut x102: u64 = 0;
	let mut x103: u64 = 0;
	let mut x104: u32 = 0;
	let mut x105: u32 = 0;
	let mut x106: u32 = 0;
	let mut x107: u32 = 0;
	let mut x108: u64 = 0;
	let mut x109: u64 = 0;
	let mut x110: u64 = 0;
	let mut x111: u64 = 0;
	let mut x112: u32 = 0;
	let mut x113: u64 = 0;
	let mut x114: u64 = 0;
	let mut x115: u64 = 0;
	let mut x116: u8 = 0;
	let mut x117: u64 = 0;
	let mut x118: u64 = 0;
	let mut x119: u64 = 0;
	let mut x120: u64 = 0;
	let mut x121: u64 = 0;
	let mut x122: u64 = 0;
	let mut x123: u32 = 0;
	let mut x124: u32 = 0;
	let mut x125: u32 = 0;
	let mut x126: u32 = 0;
	let mut x127: u64 = 0;
	let mut x128: u64 = 0;
	let mut x129: u64 = 0;
	let mut x130: u64 = 0;
	let mut x131: u32 = 0;
	let mut x132: u64 = 0;
	let mut x133: u64 = 0;
	let mut x134: u64 = 0;
	let mut x135: u64 = 0;
	let mut x136: u64 = 0;
	let mut x137: u8 = 0;
	let mut x138: u32 = 0;
	let mut x139: u64 = 0;
	let mut x140: u64 = 0;
	let mut x141: u64 = 0;
	let mut x142: u64 = 0;
	let mut x143: u8 = 0;
	let mut x144: u64 = 0;
	let mut x145: u64 = 0;
	let mut x146: u64 = 0;
	let mut x147: u32 = 0;
	let mut x148: u32 = 0;
	let mut x149: u32 = 0;
	let mut x150: u32 = 0;
	let mut x151: u64 = 0;
	let mut x152: u64 = 0;
	let mut x153: u64 = 0;
	let mut x154: u64 = 0;
	let mut x155: u32 = 0;
	let mut x156: u64 = 0;
	let mut x157: u64 = 0;
	let mut x158: u64 = 0;
	let mut x159: u32 = 0;
	let mut x160: u32 = 0;
	let mut x161: u32 = 0;
	let mut x162: u32 = 0;
	let mut x163: u32 = 0;
	let mut x164: u32 = 0;
	let mut x165: u64 = 0;
	let mut x166: u32 = 0;
	let mut x167: u32 = 0;
	let mut x168: u32 = 0;
	let mut x169: u32 = 0;
	let mut x170: u64 = 0;
	let mut x171: u64 = 0;
	let mut x172: u64 = 0;
	let mut x173: u64 = 0;
	let mut x174: u32 = 0;
	let mut x175: u64 = 0;
	let mut x176: u64 = 0;
	let mut x177: u64 = 0;
	let mut x178: u64 = 0;
	let mut x179: u64 = 0;
	let mut x180: u32 = 0;
	let mut x181: u64 = 0;
	let mut x182: u64 = 0;
	let mut x183: u64 = 0;
	let mut x184: u64 = 0;
	let mut x185: u8 = 0;
	let mut x186: u64 = 0;
	let mut x187: u64 = 0;
	let mut x188: u32 = 0;
	let mut x189: u64 = 0;
	let mut x190: u32 = 0;
	let mut x191: u32 = 0;
	let mut x192: u32 = 0;
	let mut x193: u32 = 0;
	let mut x194: u32 = 0;
	let mut x195: u32 = 0;
	let mut x196: u64 = 0;
	let mut x197: u64 = 0;
	let mut x198: u64 = 0;
	let mut x199: u64 = 0;
	let mut x200: u64 = 0;
	let mut x201: u64 = 0;
	let mut x202: u64 = 0;
	let mut x203: u32 = 0;
	let mut x204: u32 = 0;
	let mut x205: u32 = 0;
	let mut x206: u32 = 0;
	let mut x207: u64 = 0;
	let mut x208: u64 = 0;
	let mut x209: u64 = 0;
	let mut x210: u64 = 0;
	let mut x211: u32 = 0;
	let mut x212: u64 = 0;
	let mut x213: u64 = 0;
	let mut x214: u64 = 0;
	let mut x215: u64 = 0;
	let mut x216: u64 = 0;
	let mut x217: u32 = 0;
	let mut x218: u32 = 0;
	let mut x219: u32 = 0;
	let mut x220: u32 = 0;
	let mut x221: u64 = 0;
	let mut x222: u64 = 0;
	let mut x223: u64 = 0;
	let mut x224: u64 = 0;
	let mut x225: u32 = 0;
	let mut x226: u64 = 0;
	let mut x227: u64 = 0;
	let mut x228: u64 = 0;
	let mut x229: u64 = 0;
	let mut x230: u64 = 0;
	let mut x231: u64 = 0;
	let mut x232: u64 = 0;
	let mut x233: u64 = 0;
	let mut x234: u64 = 0;
	let mut x235: u64 = 0;
	let mut x236: u64 = 0;
	let mut x237: u8 = 0;
	let mut x238: u64 = 0;
	let mut x239: u64 = 0;
	let mut x240: u32 = 0;
	let mut x241: u32 = 0;
	let mut x242: u32 = 0;
	let mut x243: u32 = 0;
	let mut x244: u64 = 0;
	let mut x245: u64 = 0;
	let mut x246: u64 = 0;
	let mut x247: u64 = 0;
	let mut x248: u32 = 0;
	let mut x249: u64 = 0;
	let mut x250: u64 = 0;
	let mut x251: u64 = 0;
	let mut x252: u64 = 0;
	let mut x253: u64 = 0;
	let mut x254: u64 = 0;
	let mut x255: u64 = 0;
	let mut x256: u64 = 0;
	let mut x257: u64 = 0;
	let mut x258: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u32;
	x5 = 0u64;
	x6 = 0u32;
	x7 = 0u64;
	x8 = 0u64;
	x9 = 0u64;
	x10 = 0u64;
	x11 = 0u32;
	x12 = 0u64;
	x13 = 0u64;
	x14 = 0u64;
	x15 = 0u64;
	x16 = 0u64;
	x17 = 0u64;
	x18 = 0u64;
	x19 = 0u64;
	x20 = 0u64;
	x21 = 0u32;
	x22 = 0u64;
	x23 = 0u64;
	x24 = 0u64;
	x25 = 0u64;
	x26 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = x4 as u64;
	x6 = (x0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
	x27 = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x7 = x27 as u64;
	x8 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u64).read_unaligned();
	x28 = 1u64;
	x29 = x28.wrapping_shl((((x7 as u32) & 63u32) as u64) as u32);
	x30 = x29.wrapping_add(18446744073709551615u64);
	x31 = (x7 >= 64u64) as u8;
	x32 = 18446744073709551615u64;
	let t0: u64;
	if ((((x31) as i32)) != (0i32)) {
		t0 = x32;
	} else {
		t0 = x30;
	}
	x9 = t0;
	x33 = (x6 == 0u32) as u8;
	if ((((x33) as i32)) != (0i32)) {
		x34 = x8;
		x10 = x34;
	} else {
		x35 = (x0.wrapping_add((x3.wrapping_add(48u32) as u64) as usize) as *const u32).read_unaligned();
		x36 = (x35 as i32) as u32;
		x37 = x3.wrapping_add(48u32);
		x38 = x37 & (18446744073709551608u64 as u32);
		x39 = x36.wrapping_mul(8u32);
		x11 = x38.wrapping_add(x39);
		x40 = (x6 == 1u32) as u8;
		if ((((x40) as i32)) != (0i32)) {
			x41 = x5.wrapping_mul(x7);
			x42 = x41.wrapping_shr(6u64 as u32) as u32;
			x43 = (x41 as u32) & 63u32;
			let t1: u32;
			if ((3u32) < (32u32)) {
				t1 = x42.wrapping_shl(3u32 as u32);
			} else {
				t1 = 0u32;
			}
			x44 = t1;
			x45 = x11.wrapping_add(x44);
			x46 = (x0.wrapping_add((x45 as u64) as usize) as *const u64).read_unaligned();
			x47 = (x0.wrapping_add((x45.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
			x48 = x46.wrapping_shr(((x43 & 63u32) as u64) as u32);
			x49 = x47.wrapping_shl(1u64 as u32);
			x50 = 63u32.wrapping_sub(x43);
			x51 = x49.wrapping_shl(((x50 & 63u32) as u64) as u32);
			x52 = x48 | x51;
			x53 = x52 & x9;
			x54 = x8.wrapping_add(x53);
			x55 = x54;
			x12 = x55;
		} else {
			x56 = (x6 == 3u32) as u8;
			if ((((x56) as i32)) != (0i32)) {
				x57 = (x0.wrapping_add((x3.wrapping_add(32u32) as u64) as usize) as *const u64).read_unaligned();
				x14 = (x0.wrapping_add((x3.wrapping_add(40u32) as u64) as usize) as *const u64).read_unaligned();
				x58 = (x57 as i64).wrapping_shr(16i64 as u32) as u64;
				x59 = x57 & 65535u64;
				x60 = x5.wrapping_mul(x58);
				x61 = x5.wrapping_mul(x59);
				x62 = x61.wrapping_shr(16u64 as u32);
				x15 = x60.wrapping_add(x62);
				x63 = (x7 == 0u64) as u8;
				x16 = x5.wrapping_mul(x7);
				if ((((x63) as i32)) != (0i32)) {
					x64 = 0u64;
					x65 = x64;
					x17 = x65;
				} else {
					x66 = x16.wrapping_shr(6u64 as u32) as u32;
					x67 = (x16 as u32) & 63u32;
					let t2: u32;
					if ((3u32) < (32u32)) {
						t2 = x66.wrapping_shl(3u32 as u32);
					} else {
						t2 = 0u32;
					}
					x68 = t2;
					x69 = x11.wrapping_add(x68);
					x70 = (x0.wrapping_add((x69 as u64) as usize) as *const u64).read_unaligned();
					x71 = (x0.wrapping_add((x69.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
					x72 = x70.wrapping_shr(((x67 & 63u32) as u64) as u32);
					x73 = x71.wrapping_shl(1u64 as u32);
					x74 = 63u32.wrapping_sub(x67);
					x75 = x73.wrapping_shl(((x74 & 63u32) as u64) as u32);
					x76 = x72 | x75;
					x77 = x76 & x9;
					x78 = x77;
					x17 = x78;
				}
				x79 = x8.wrapping_add(x15);
				x80 = x79.wrapping_add(x14);
				x81 = x80.wrapping_add(x17);
				x82 = x81;
				x13 = x82;
			} else {
				x83 = (x6 == 2u32) as u8;
				if ((((x83) as i32)) != (0i32)) {
					x84 = (x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
					x19 = x84 as u64;
					x85 = 1u64;
					x86 = x85.wrapping_shl((((x19 as u32) & 63u32) as u64) as u32);
					x87 = x86.wrapping_add(18446744073709551615u64);
					x88 = (x19 >= 64u64) as u8;
					x89 = 18446744073709551615u64;
					let t3: u64;
					if ((((x88) as i32)) != (0i32)) {
						t3 = x89;
					} else {
						t3 = x87;
					}
					x20 = t3;
					x90 = (x0.wrapping_add((x3.wrapping_add(16u32) as u64) as usize) as *const u32).read_unaligned();
					x91 = x90 as u64;
					x92 = (x0.wrapping_add((x3.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
					x93 = (x92 as i32) as u32;
					x94 = x3.wrapping_add(56u32);
					x95 = x94 & (18446744073709551608u64 as u32);
					x96 = x93.wrapping_mul(8u32);
					x21 = x95.wrapping_add(x96);
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					x22 = x98;
					x23 = x99;
					't4: loop {
						if !(1i32 != 0) { break; }
						't5: {
							x25 = x23.wrapping_sub(x22);
							x100 = (x25 > 1u64) as u8;
							if ((((x100) as i32)) != (0i32)) {
								x101 = x25.wrapping_shr(1u64 as u32);
								x102 = x22.wrapping_add(x101);
								x103 = x102.wrapping_mul(x19);
								x104 = x103.wrapping_shr(6u64 as u32) as u32;
								x105 = (x103 as u32) & 63u32;
								let t6: u32;
								if ((3u32) < (32u32)) {
									t6 = x104.wrapping_shl(3u32 as u32);
								} else {
									t6 = 0u32;
								}
								x106 = t6;
								x107 = x21.wrapping_add(x106);
								x108 = (x0.wrapping_add((x107 as u64) as usize) as *const u64).read_unaligned();
								x109 = (x0.wrapping_add((x107.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
								x110 = x108.wrapping_shr(((x105 & 63u32) as u64) as u32);
								x111 = x109.wrapping_shl(1u64 as u32);
								x112 = 63u32.wrapping_sub(x105);
								x113 = x111.wrapping_shl(((x112 & 63u32) as u64) as u32);
								x114 = x110 | x113;
								x115 = x114 & x20;
								x116 = (x115 <= x5) as u8;
								let t7: u64;
								if ((((x116) as i32)) != (0i32)) {
									t7 = x102;
								} else {
									t7 = x22;
								}
								x117 = t7;
								let t8: u64;
								if ((((x116) as i32)) != (0i32)) {
									t8 = x23;
								} else {
									t8 = x102;
								}
								x118 = t8;
								x119 = x117;
								x120 = x118;
								x22 = x119;
								x23 = x120;
								break 't5;
							} else {
								x121 = x22;
								x24 = x121;
								break 't4;
							}
						}
					}
					x122 = x24.wrapping_mul(x7);
					x123 = x122.wrapping_shr(6u64 as u32) as u32;
					x124 = (x122 as u32) & 63u32;
					let t9: u32;
					if ((3u32) < (32u32)) {
						t9 = x123.wrapping_shl(3u32 as u32);
					} else {
						t9 = 0u32;
					}
					x125 = t9;
					x126 = x11.wrapping_add(x125);
					x127 = (x0.wrapping_add((x126 as u64) as usize) as *const u64).read_unaligned();
					x128 = (x0.wrapping_add((x126.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
					x129 = x127.wrapping_shr(((x124 & 63u32) as u64) as u32);
					x130 = x128.wrapping_shl(1u64 as u32);
					x131 = 63u32.wrapping_sub(x124);
					x132 = x130.wrapping_shl(((x131 & 63u32) as u64) as u32);
					x133 = x129 | x132;
					x134 = x133 & x9;
					x135 = x8.wrapping_add(x134);
					x136 = x135;
					x18 = x136;
				} else {
					x137 = (x6 == 5u32) as u8;
					if ((((x137) as i32)) != (0i32)) {
						x138 = (x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
						x139 = x138 as u64;
						x140 = 1u64;
						x141 = x140.wrapping_shl((((x139 as u32) & 63u32) as u64) as u32);
						x142 = x141.wrapping_add(18446744073709551615u64);
						x143 = (x139 >= 64u64) as u8;
						x144 = 18446744073709551615u64;
						let t10: u64;
						if ((((x143) as i32)) != (0i32)) {
							t10 = x144;
						} else {
							t10 = x142;
						}
						x145 = t10;
						x146 = x5.wrapping_mul(x139);
						x147 = x146.wrapping_shr(6u64 as u32) as u32;
						x148 = (x146 as u32) & 63u32;
						let t11: u32;
						if ((3u32) < (32u32)) {
							t11 = x147.wrapping_shl(3u32 as u32);
						} else {
							t11 = 0u32;
						}
						x149 = t11;
						x150 = x11.wrapping_add(x149);
						x151 = (x0.wrapping_add((x150 as u64) as usize) as *const u64).read_unaligned();
						x152 = (x0.wrapping_add((x150.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
						x153 = x151.wrapping_shr(((x148 & 63u32) as u64) as u32);
						x154 = x152.wrapping_shl(1u64 as u32);
						x155 = 63u32.wrapping_sub(x148);
						x156 = x154.wrapping_shl(((x155 & 63u32) as u64) as u32);
						x157 = x153 | x156;
						x158 = x157 & x145;
						x159 = (x0.wrapping_add((x3.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
						x160 = (x159 as i32) as u32;
						x161 = x3.wrapping_add(56u32);
						x162 = x161 & (18446744073709551608u64 as u32);
						x163 = x160.wrapping_mul(8u32);
						x164 = x162.wrapping_add(x163);
						x165 = x158.wrapping_mul(x7);
						x166 = x165.wrapping_shr(6u64 as u32) as u32;
						x167 = (x165 as u32) & 63u32;
						let t12: u32;
						if ((3u32) < (32u32)) {
							t12 = x166.wrapping_shl(3u32 as u32);
						} else {
							t12 = 0u32;
						}
						x168 = t12;
						x169 = x164.wrapping_add(x168);
						x170 = (x0.wrapping_add((x169 as u64) as usize) as *const u64).read_unaligned();
						x171 = (x0.wrapping_add((x169.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
						x172 = x170.wrapping_shr(((x167 & 63u32) as u64) as u32);
						x173 = x171.wrapping_shl(1u64 as u32);
						x174 = 63u32.wrapping_sub(x167);
						x175 = x173.wrapping_shl(((x174 & 63u32) as u64) as u32);
						x176 = x172 | x175;
						x177 = x176 & x9;
						x178 = x8.wrapping_add(x177);
						x179 = x178;
						x26 = x179;
					} else {
						x180 = (x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
						x181 = x180 as u64;
						x182 = 1u64;
						x183 = x182.wrapping_shl((((x181 as u32) & 63u32) as u64) as u32);
						x184 = x183.wrapping_add(18446744073709551615u64);
						x185 = (x181 >= 64u64) as u8;
						x186 = 18446744073709551615u64;
						let t13: u64;
						if ((((x185) as i32)) != (0i32)) {
							t13 = x186;
						} else {
							t13 = x184;
						}
						x187 = t13;
						x188 = (x0.wrapping_add((x3.wrapping_add(16u32) as u64) as usize) as *const u32).read_unaligned();
						x189 = x188 as u64;
						x190 = (x0.wrapping_add((x3.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
						x191 = (x190 as i32) as u32;
						x192 = x3.wrapping_add(56u32);
						x193 = x192 & (18446744073709551608u64 as u32);
						x194 = x191.wrapping_mul(8u32);
						x195 = x193.wrapping_add(x194);
						x196 = x189.wrapping_mul(x7);
						x197 = x196.wrapping_add(63u64);
						x198 = x197.wrapping_shr(6u64 as u32);
						x199 = x198.wrapping_add(1u64);
						x200 = x199.wrapping_shl(6u64 as u32);
						x201 = x5.wrapping_shr(7u64 as u32);
						x202 = x201.wrapping_mul(x7);
						x203 = x202.wrapping_shr(6u64 as u32) as u32;
						x204 = (x202 as u32) & 63u32;
						let t14: u32;
						if ((3u32) < (32u32)) {
							t14 = x203.wrapping_shl(3u32 as u32);
						} else {
							t14 = 0u32;
						}
						x205 = t14;
						x206 = x195.wrapping_add(x205);
						x207 = (x0.wrapping_add((x206 as u64) as usize) as *const u64).read_unaligned();
						x208 = (x0.wrapping_add((x206.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
						x209 = x207.wrapping_shr(((x204 & 63u32) as u64) as u32);
						x210 = x208.wrapping_shl(1u64 as u32);
						x211 = 63u32.wrapping_sub(x204);
						x212 = x210.wrapping_shl(((x211 & 63u32) as u64) as u32);
						x213 = x209 | x212;
						x214 = x213 & x9;
						x215 = x201.wrapping_mul(x181);
						x216 = x200.wrapping_add(x215);
						x217 = x216.wrapping_shr(6u64 as u32) as u32;
						x218 = (x216 as u32) & 63u32;
						let t15: u32;
						if ((3u32) < (32u32)) {
							t15 = x217.wrapping_shl(3u32 as u32);
						} else {
							t15 = 0u32;
						}
						x219 = t15;
						x220 = x195.wrapping_add(x219);
						x221 = (x0.wrapping_add((x220 as u64) as usize) as *const u64).read_unaligned();
						x222 = (x0.wrapping_add((x220.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
						x223 = x221.wrapping_shr(((x218 & 63u32) as u64) as u32);
						x224 = x222.wrapping_shl(1u64 as u32);
						x225 = 63u32.wrapping_sub(x218);
						x226 = x224.wrapping_shl(((x225 & 63u32) as u64) as u32);
						x227 = x223 | x226;
						x228 = x227 & x187;
						x229 = x228 & 127u64;
						x230 = x228.wrapping_shr(7u64 as u32);
						x231 = x5 & 127u64;
						x232 = x231.wrapping_mul(x229);
						x233 = x230.wrapping_add(x232);
						x234 = 1u64;
						x235 = x234.wrapping_shl((((x229 as u32) & 63u32) as u64) as u32);
						x236 = x235.wrapping_add(18446744073709551615u64);
						x237 = (x229 >= 64u64) as u8;
						x238 = 18446744073709551615u64;
						let t16: u64;
						if ((((x237) as i32)) != (0i32)) {
							t16 = x238;
						} else {
							t16 = x236;
						}
						x239 = t16;
						x240 = x233.wrapping_shr(6u64 as u32) as u32;
						x241 = (x233 as u32) & 63u32;
						let t17: u32;
						if ((3u32) < (32u32)) {
							t17 = x240.wrapping_shl(3u32 as u32);
						} else {
							t17 = 0u32;
						}
						x242 = t17;
						x243 = x11.wrapping_add(x242);
						x244 = (x0.wrapping_add((x243 as u64) as usize) as *const u64).read_unaligned();
						x245 = (x0.wrapping_add((x243.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
						x246 = x244.wrapping_shr(((x241 & 63u32) as u64) as u32);
						x247 = x245.wrapping_shl(1u64 as u32);
						x248 = 63u32.wrapping_sub(x241);
						x249 = x247.wrapping_shl(((x248 & 63u32) as u64) as u32);
						x250 = x246 | x249;
						x251 = x250 & x239;
						x252 = x8.wrapping_add(x214);
						x253 = x252.wrapping_add(x251);
						x254 = x253;
						x26 = x254;
					}
					x255 = x26;
					x18 = x255;
				}
				x256 = x18;
				x13 = x256;
			}
			x257 = x13;
			x12 = x257;
		}
		x258 = x12;
		x10 = x258;
	}
	res = x10;
	return res;
}

/// `hp_pop_near`.
#[inline(never)]
pub(super) unsafe fn i37794388f244ad49(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, mut x2: u32) -> u32 {
	let mut x3: i64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: i64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = x2;
	x2 = x2.wrapping_sub(1u32);
	if ((x2) == (0u32)) {
		res = 0u32;
		return res;
	}
	x3 = (x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const i64).read_unaligned();
	x4 = 0u32;
	't1: loop {
		if !true { break; }
		x5 = 4294967295u32;
		x6 = 1u32;
		loop {
			if !(x6 <= 2u32) { break; }
			x7 = 2u32.wrapping_mul(2u32.wrapping_mul(x4).wrapping_add(x6));
			let mut t2: bool = x7 < x2;
			if t2 {
				let mut t3: bool = x5 == 4294967295u32;
				if !t3 {
					let t4: i64 = (x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *const i64).read_unaligned();
					let t5: i64 = (x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *const i64).read_unaligned();
					t3 = i088676441a878bd2(l, lid0, live, (x1.wrapping_add(4usize) as *const u32).read_unaligned(), t4, t5);
				}
				t2 = t3;
			}
			if t2 {
				x5 = x7;
			}
			let t6 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		let mut t7: bool = x5 == 4294967295u32;
		if !t7 {
			let t8: i64 = (x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *const i64).read_unaligned();
			let t9 = i088676441a878bd2(l, lid0, live, (x1.wrapping_add(4usize) as *const u32).read_unaligned(), t8, x3);
			t7 = !t9;
		}
		if t7 {
			break 't1;
		}
		(x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(2u32.wrapping_mul(x4))) as u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *const i64).read_unaligned());
		x4 = x5.checked_div(2u32).unwrap_or(0);
		let mut t10: bool = x5.wrapping_add(1u32) < x2;
		if t10 {
			let t11: i64 = (x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5.wrapping_add(1u32))) as u64) as usize) as *const i64).read_unaligned();
			t10 = i088676441a878bd2(l, lid0, live, (x1.wrapping_add(4usize) as *const u32).read_unaligned(), t11, x3);
		}
		if t10 {
			x8 = (x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5.wrapping_add(1u32))) as u64) as usize) as *const i64).read_unaligned();
			(x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5.wrapping_add(1u32))) as u64) as usize) as *mut i64).write_unaligned(x3);
			x3 = x8;
		}
	}
	(x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(2u32.wrapping_mul(x4))) as u64) as usize) as *mut i64).write_unaligned(x3);
	res = x2;
	return res;
}

/// `wave_head_window_items_inner`.
pub(super) unsafe fn i377c5b743fa1c20e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib1d2e5fb00cf7ec7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib1d2e5fb00cf7ec7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_start`.
pub(super) unsafe fn i37867a42e1c832f7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x2 = Z2;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<4>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x3);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = if760e5411abc21d8(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as usize as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = regs4(t7);
		} else {
			t3 = i3d841357b9cedabc(l, lid0, t0, x0, x3);
		}
		x4 = t3;
		let t11 = addrs_w(x4, t0);
		let t12: R<2>;
		let t13 = bits(&t0);
		if t13.count_ones() <= 2 {
			let t14 = words4(x4);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = if t17 { u32::MAX } else { 0 };
			}
			t12 = regs2(t15);
		} else {
			t12 = idf1bf0d3e4699a50(l, lid0, t0, x4);
		}
		let t18 = !t12;
		let t19 = t18 & t0;
		if any(&t19) {
			let t20: R<2>;
			let t21 = bits(&t0);
			if t21.count_ones() <= 2 {
				let t22 = words4(x4);
				let mut t23 = [0u32; 8];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i6660b36bab760404(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8);
					t23[j] = t25;
				}
				t20 = regs2(t23);
			} else {
				t20 = i93fe12b46b73f42e(l, lid0, t0, x4);
			}
			let t26 = x2 + t20;
			res = bsl_r(t0, t26, res);
			live = live & !t0;
		}
		let t27 = t0 & live;
		if any(&t27) {
			let t28: R<2>;
			let t29 = bits(&t0);
			if t29.count_ones() <= 2 {
				let t30 = words4(x4);
				let mut t31 = [0u32; 8];
				let mut t32 = t29;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
					t31[j] = t33;
				}
				t28 = regs2(t31);
			} else {
				t28 = ibac6f3f262721009(l, lid0, t0, x4);
			}
			let t34 = x2 + t28;
			x2 = bsl_r(t0, t34, x2);
			let t35: R<2>;
			let t36 = bits(&t0);
			if t36.count_ones() <= 2 {
				let t37 = words4(x4);
				let mut t38 = [0u32; 8];
				let mut t39 = t36;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8);
					t38[j] = t40;
				}
				t35 = regs2(t38);
			} else {
				t35 = i6f108149736d4ed5(l, lid0, t0, x4);
			}
			x3 = t35;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		res = bsl_r(live, x2, res);
		return res;
	}
	res
}

/// `wave_head_room_items_inner`.
pub(super) unsafe fn i37b5df97909b62a1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id76fe6fe464bdc09(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id76fe6fe464bdc09(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_share`.
pub(super) unsafe fn i37d3393ec7c5d0aa(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(40u32);
	let t1 = cgt_r(x0, t0);
	let mut t2 = Z4;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat64(0u64);
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = t0 - x0;
		let t7: R<2> = lo(t6);
		let t8 = shlv64(splat64(1u64), t7);
		t2 = bsl_w(t4, t8, t2);
	}
	res = t2;
	return res;
}

/// `clif_rel_get`.
pub(super) unsafe fn i37d8bae8a687f37a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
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
	let t6 = t5 & live;
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		let mut t7 = live;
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
		x37 = id99151583d553e8f(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t53 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t53, live);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u32);
		let t54 = splat(x41);
		x42 = id99151583d553e8f(l, lid0, live, x0, t54, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `fx_wants`.
pub(super) unsafe fn i37f8312f771a9f55(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i32, x2: bool) -> bool {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((a0) == (0u32)) {
		res = 1i32 != 0;
		return res;
	}
	if ((a0) == (1u32)) {
		let mut t0: bool = !x2;
		if !t0 {
			t0 = a1 != 1u32;
		}
		let mut t1: bool = t0;
		if !t1 {
			t1 = x1 < 0i32;
		}
		res = t1;
		return res;
	}
	let mut t2: bool = x2;
	if t2 {
		t2 = a1 == 2u32;
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = x1 > 0i32;
	}
	res = t3;
	return res;
}

/// `fx_hi`.
pub(super) unsafe fn i37f9ef6056d9171c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i88757a78aa575d89(l, lid0, live, x0, x1);
	let t1 = i7a0335b93e6afd38(l, lid0, live, x0);
	let t2: u32;
	if t1 {
		t2 = (a0.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	} else {
		t2 = 0u32;
	}
	res = t0.wrapping_sub(t2);
	return res;
}

/// `ukl_umulhi64`.
pub(super) unsafe fn i384f727807f98c14(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let (mut t0l, mut t0h) = ([0u32; 8], [0u32; 8]);
	{ let v = (((((vgetq_lane_u32::<0>(x0[2]) as u64) << 32 | vgetq_lane_u32::<0>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[2]) as u64) << 32 | vgetq_lane_u32::<0>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[0] = v as u32; t0h[0] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[2]) as u64) << 32 | vgetq_lane_u32::<1>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[2]) as u64) << 32 | vgetq_lane_u32::<1>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[1] = v as u32; t0h[1] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[2]) as u64) << 32 | vgetq_lane_u32::<2>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[2]) as u64) << 32 | vgetq_lane_u32::<2>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[2] = v as u32; t0h[2] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[2]) as u64) << 32 | vgetq_lane_u32::<3>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[2]) as u64) << 32 | vgetq_lane_u32::<3>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[3] = v as u32; t0h[3] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<0>(x0[3]) as u64) << 32 | vgetq_lane_u32::<0>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[3]) as u64) << 32 | vgetq_lane_u32::<0>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[4] = v as u32; t0h[4] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[3]) as u64) << 32 | vgetq_lane_u32::<1>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[3]) as u64) << 32 | vgetq_lane_u32::<1>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[5] = v as u32; t0h[5] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[3]) as u64) << 32 | vgetq_lane_u32::<2>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[3]) as u64) << 32 | vgetq_lane_u32::<2>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[6] = v as u32; t0h[6] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[3]) as u64) << 32 | vgetq_lane_u32::<3>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[3]) as u64) << 32 | vgetq_lane_u32::<3>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[7] = v as u32; t0h[7] = (v >> 32) as u32; }
	let t1: R<2> = R([vld1q_u32(t0l.as_ptr().add(0)), vld1q_u32(t0l.as_ptr().add(4))]);
	let t2: R<2> = R([vld1q_u32(t0h.as_ptr().add(0)), vld1q_u32(t0h.as_ptr().add(4))]);
	res = cat_w(t1, t2);
	return res;
}

/// `enc_put`.
pub(super) unsafe fn i38547f50d150f692(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>, x5: u32, x6: R<2>, x7: u32, arg5: *const u8) -> R<2> {
	let [mut x9, mut x10, mut x11] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x3i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x3b as *const u8, t1, 64);
	let t3 = Z2;
	let t4 = x2 + t3;
	let t5 = words2(t4);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x3b.wrapping_add(4u64 as usize) as *const u8, t6, 64);
	let t8 = splat(4u32);
	let t9 = x2 + t8;
	let t10 = words2(t9);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
	let t11 = ix_on(live, t0);
	let t12 = ld_u32(x3b.wrapping_add(16u64 as usize) as *const u8, t11, 64);
	let t13 = splat(8u32);
	let t14 = x2 + t13;
	let t15 = words2(t14);
	stj_u32(live, t12, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	let t16 = ix_on(live, t0);
	let t17 = ld_u32(x3b.wrapping_add(8u64 as usize) as *const u8, t16, 64);
	let t18 = splat(12u32);
	let t19 = x2 + t18;
	let t20 = words2(t19);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
	let t21 = ix_on(live, t0);
	let t22 = ld_u32(x3b.wrapping_add(12u64 as usize) as *const u8, t21, 64);
	let t23 = splat(16u32);
	let t24 = x2 + t23;
	let t25 = words2(t24);
	stj_u32(live, t22, |j| (x0 as *mut u8).add(t25[j] as usize * 1));
	let t26 = x2 + t23;
	let t27 = t26 + t8;
	let t28 = words2(t27);
	stj_u32(live, t3, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = ix_on(live, t0);
	let t30 = ld_u64(x3b.wrapping_add(24u64 as usize) as *const u8, t29, 64);
	let t31 = splat(24u32);
	let t32 = x2 + t31;
	let t33 = words2(t32);
	stj_u64(live, t30, |j| (x0 as *mut u8).add(t33[j] as usize * 1));
	let t34 = ix_on(live, t0);
	let t35 = ld_u64(x3b.wrapping_add(32u64 as usize) as *const u8, t34, 64);
	let t36 = splat(32u32);
	let t37 = x2 + t36;
	let t38 = words2(t37);
	stj_u64(live, t35, |j| (x0 as *mut u8).add(t38[j] as usize * 1));
	let t39 = ix_on(live, t0);
	let t40 = ld_u64(x3b.wrapping_add(40u64 as usize) as *const u8, t39, 64);
	let t41 = splat(40u32);
	let t42 = x2 + t41;
	let t43 = words2(t42);
	stj_u64(live, t40, |j| (x0 as *mut u8).add(t43[j] as usize * 1));
	let t44 = splat(48u32);
	let t45 = x2 + t44;
	i56bee6919b727b41(l, lid0, live, x0, t45, t3, t3, 8u32);
	let t46 = splat(56u32);
	let t47 = x2 + t46;
	i56bee6919b727b41(l, lid0, live, x0, t47, t3, t3, 8u32);
	let t48 = ix_on(live, t0);
	let t49 = ld_u32(x3b as *const u8, t48, 64);
	let t50 = ceq_r(t49, t3);
	let t51 = t50 & live;
	if any(&t51) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t52 = ix_on(live, t0);
	let t53 = ld_u64(x3b.wrapping_add(48u64 as usize) as *const u8, t52, 64);
	x9 = lo(t53);
	let t54 = ix_on(live, t0);
	let t55 = ld_u64(x3b.wrapping_add(56u64 as usize) as *const u8, t54, 64);
	x10 = lo(t55);
	let t56 = x9 + x10;
	let t57 = t13 * t56;
	x11 = i9768c76b245be2e4(l, lid0, live, arg5, 1u32, t57, t13);
	let t58 = splat(4294967295u32);
	let t59 = ceq_r(x11, t58);
	let t60 = live & t59;
	{
		let t61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t60, t61, res);
		live = live & !t60;
	}
	if any(&live) {
		let t62 = x2 + t44;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = words2(t62);
			let t65 = words2(x11);
			let t66 = words2(x9);
			let mut t67 = t63;
			while t67 != 0 {
				let j = t67.trailing_zeros() as usize;
				t67 &= t67 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t64[j], t65[j], t66[j], 8u32);
			}
		} else {
			i56bee6919b727b41(l, lid0, live, x0, t62, x11, x9, 8u32);
		}
		let t68 = bits(&live);
		if t68.count_ones() <= 2 {
			let t69 = words2(x2);
			let t70 = words2(x9);
			let t71 = words2(x4);
			let t72 = words2(x6);
			let mut t73 = t68;
			while t73 != 0 {
				let j = t73.trailing_zeros() as usize;
				t73 &= t73 - 1;
				i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, t69[j], t70[j], 0u32, t71[j], x5, t72[j], x7);
			}
		} else {
			i68732970d93581a7(l, lid0, live, x1, x2, x9, 0u32, x4, x5, x6, x7);
		}
		let t74 = ceq_r(x10, t3);
		let t75 = t74 & live;
		if any(&t75) {
			let t76 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t76, res);
			live = live & !live;
		}
		if any(&live) {
			let t77 = x2 + t46;
			let t78 = t13 * x9;
			let t79 = x11 + t78;
			let t80 = bits(&live);
			if t80.count_ones() <= 2 {
				let t81 = words2(t77);
				let t82 = words2(t79);
				let t83 = words2(x10);
				let mut t84 = t80;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t81[j], t82[j], t83[j], 8u32);
				}
			} else {
				i56bee6919b727b41(l, lid0, live, x0, t77, t79, x10, 8u32);
			}
			let t85 = bits(&live);
			if t85.count_ones() <= 2 {
				let t86 = words2(x2);
				let t87 = words2(x10);
				let t88 = words2(x4);
				let t89 = words2(x6);
				let mut t90 = t85;
				while t90 != 0 {
					let j = t90.trailing_zeros() as usize;
					t90 &= t90 - 1;
					i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, t86[j], t87[j], 1u32, t88[j], x5, t89[j], x7);
				}
			} else {
				i68732970d93581a7(l, lid0, live, x1, x2, x10, 1u32, x4, x5, x6, x7);
			}
			let t91 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t91, res);
			live = live & !live;
		}
	}
	res
}

/// `state_owner`.
pub(super) unsafe fn i38679ee84258c964(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = ief9a5e5d927dcf60(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8 = cge_r(x2, x4_44);
		let t9 = t0 & t8;
		{
			let t10 = clt_r(x2, x4_48);
			let mut t11 = Z2;
			let t12 = t9 & t10;
			let t13 = t9 & !t10;
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t9, t11, res);
			live = live & !t9;
		}
		let t14 = t0 & live;
		if any(&t14) {
			x3 = x4_52;
		}
		let t15 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		live = live & !live;
	}
	res
}

/// `wv_xv`.
pub(super) unsafe fn i38a333560578e18c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = ia1359a0fdae0f49b(l, lid0, live, x1, x2);
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3: R<2> = lo(x3);
	let t4 = t2 + cat_w(t3, Z2);
	let t5 = lda_u32(t4, live);
	let t6 = splat(1u32);
	let t7 = ceq_r(t5, t6);
	let t8 = live & t7;
	if any(&t8) {
		let t9 = ix_on(t8, t0);
		let t10 = ld_u64(x0b as *const u8, t9, 120);
		let t11 = ix_on(t8, t0);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 120);
		let t13 = ix_on(t8, t0);
		let t14 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t13, 120);
		let t15 = ix_on(t8, t0);
		let t16 = ld_u32(x0b.wrapping_add(108u64 as usize) as *const u8, t15, 120);
		let t17 = ix_on(t8, t0);
		let t18 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t17, 120);
		let t19: R<2>;
		let t20 = bits(&t8);
		if t20.count_ones() <= 2 {
			let t21 = words2(x2);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = ib88a51519cfe81f0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t21[j]);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t19 = regs2(t22);
		} else {
			t19 = i2b92a3a8783fd0a4(l, lid0, t8, x0b, x0i, x2);
		}
		let t25 = iea76f0c8991c66be(l, lid0, t8, t10, t12, t14, t16, t18, t19);
		res = bsl_w(t8, t25, res);
		live = live & !t8;
	}
	if any(&live) {
		let t26 = i2ea461279b39c9da(l, lid0, live, x0b, x0i, x3);
		res = bsl_w(live, t26, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_size`.
pub(super) unsafe fn i38c0e33d6ec6cb7e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = i6ece1af9d7a50d59(l, lid0, live, x0, x1, x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<2> = lo(t6);
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words2(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i510e486e7e244b00(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			t8 = i5e81ecd502428075(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `made_text`.
pub(super) unsafe fn i3903fbf8a47734be(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32) -> R<2> {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1 = t0 * x2;
	let t2 = splat(384u32);
	x4 = t2 + t1;
	let t3 = splat(8u32);
	let t4 = x4 + t3;
	let t5 = ix_on(live, t4);
	x5 = ld_u32(x0 as *const u8, t5, 1);
	let t6 = splat(12u32);
	let t7 = x4 + t6;
	let t8 = ix_on(live, t7);
	x6 = ld_u32(x0 as *const u8, t8, 1);
	let t9 = splat(4294967295u32);
	let t10 = ceq_r(x5, t9);
	let t11 = live & t10;
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		let t13 = splat(328u32);
		let t14 = t13 + x5;
		let t15 = t13 + x5;
		let t16 = t15 + x6;
		let t17 = if138a9e8bc7a086d(l, lid0, live, x1, t14, t16);
		let t18 = words2(live);
		for j in 0..8 { if t18[j] != 0 { core::ptr::copy(((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 24); } }
		let t19 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t19, res);
		live = live & !live;
	}
	res
}

/// `ukl_ld_window`.
pub(super) unsafe fn i392b7a25dfa273b1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<4> {
	let mut x4 = Z2;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = x0 + x1;
		res = lda_u64(t0, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t1 = x0 + x1;
		let t2 = lda_u32(t1, live);
		res = cat_w(lo(t2), Z2);
		return res;
	}
	if ((x2) == (2u32)) {
		let t3 = x0 + x1;
		let t4 = lda_u16(t3, live);
		res = cat_w(lo(t4), Z2);
		return res;
	}
	if ((x2) == (1u32)) {
		let t5 = x0 + x1;
		let t6 = lda_u8(t5, live);
		res = cat_w(lo(t6), Z2);
		return res;
	}
	let t7 = x0 + x1;
	let t8 = x0 + x1;
	let t9 = splat(7u32);
	let t10 = lo(t8) & t9;
	let t11: R<2> = lo(t10);
	x3 = t7 - cat_w(t11, Z2);
	let t12 = addrs_w(x3, live);
	let t13 = x0 + x1;
	let t14 = lo(t13) & t9;
	let t15 = splat(8u32);
	x4 = t14 * t15;
	let t16 = ldj_u64(|j| (t12[j] as *const u8) as *const u8);
	let t17: R<2> = lo(x4);
	x5 = shrv64(t16, t17);
	let t18 = Z2;
	let t19 = cne_r(x4, t18);
	let t20 = splat(x2.wrapping_mul(8u32));
	let t21 = x4 + t20;
	let t22 = splat(64u32);
	let t23 = cgt_r(t21, t22);
	let t24 = t19 & t23;
	let mut t25 = Z4;
	let t26 = live & t24;
	let t27 = live & !t24;
	{
		let t28 = x3 + splat64(1u64.wrapping_mul(8u64));
		let t29: [usize; 8] = core::array::from_fn(|j| t12[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
		let t31 = t22 - x4;
		let t32: R<2> = lo(t31);
		let t33 = shlv64(t30, t32);
		let t34 = x5 | t33;
		t25 = bsl_w(t26, t34, t25);
	}
	{
		t25 = bsl_w(t27, x5, t25);
	}
	res = t25;
	return res;
}

/// `sk_sat_add`.
#[inline]
pub(super) unsafe fn i3945503ec1602e5e(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if (((x0).wrapping_add(x1)) < (x0)) {
		t0 = 18446744073709551615u64;
	} else {
		t0 = x0.wrapping_add(x1);
	}
	res = t0;
	return res;
}

/// `rr_sym_text`.
pub(super) unsafe fn i39548da37fca9810(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = icfb064eb423a1332(l, lid0, live, x0, x1);
	let t3 = t1 + t2;
	res = lda_u32(t3, live);
	return res;
}

/// `merge_places_items_n`.
pub(super) unsafe fn i396a66fef422801c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		let t6 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i77d0fa05e70b412e(l, lid0, live, t5, t9);
		let t11 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t12 = ib06c396f4e9470e4(l, lid0, live, t0.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(228usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t14 = i77d0fa05e70b412e(l, lid0, live, t10, t13);
		let t15 = ie887d30dd9d84611(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t16 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		t4 = i77d0fa05e70b412e(l, lid0, live, t14, t15.wrapping_mul(t16));
	}
	res = t4;
	return res;
}

/// `wv_find`.
pub(super) unsafe fn i3970796e860b06a5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i4b40d37aee642f66(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
	let t1 = splat(x13);
	x14 = t0 & t1;
	x15 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x15 <= x13 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x14;
		let t6 = Z2;
		let t7 = t5 + t6;
		let t8 = t4 * t7;
		let t9 = splat(384u32);
		let t10 = t9 + t8;
		let t11 = ix_on(t2, t10);
		x16 = ld_u32(x7 as *const u8, t11, 1);
		let t12 = ceq_r(x16, t6);
		let t13 = t2 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t2 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			let t17 = x16 - t16;
			let t18 = i9e4448004aa0f442(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, x14, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			if any(&t20) {
				let t21 = x14 + t16;
				let t22 = splat(x13);
				x14 = t21 & t22;
			}
		}
		let t23 = t2 & live;
		let t24 = x15;
		x15 = x15.wrapping_add(1u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = bsl_r(live, t25, res);
		live = live & !live;
	}
	res
}

/// `stat_items`.
pub(super) unsafe fn i3985493897ff55d0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(24usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a5: u32 = (x0.wrapping_add(24usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_mul(a1).wrapping_add(a2.wrapping_mul(a3)).wrapping_add(a4.wrapping_mul(a5));
	return res;
}

/// `wv_set_row`.
#[inline]
pub(super) unsafe fn i398b978bd722342d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32.wrapping_mul((x0.wrapping_add(324usize) as *const u32).read_unaligned()));
	let t1 = t0 * x1;
	let t2 = splat(384u32.wrapping_add(16u32.wrapping_mul((x0.wrapping_add(320usize) as *const u32).read_unaligned())));
	res = t2 + t1;
	return res;
}

/// `clif_f16_parent_step`.
pub(super) unsafe fn i39a1122d2c39b2db(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let [mut x3, mut x5, mut x6] = [Z2; 3];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = x2 - t4;
		let t5: R<4>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let t9 = words2(x3);
			let mut t10 = [0u32; 16];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i6ece1af9d7a50d59(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = vgetq_lane_u32::<0>(t12[0]);
				t10[8 + j] = vgetq_lane_u32::<0>(t12[2]);
			}
			t5 = regs4(t10);
		} else {
			t5 = ie00bdf17a9f084ef(l, lid0, live, x0, x1, x3);
		}
		x4 = t5;
		let t13 = lo(x4) & t4;
		let t14 = eq64(cat_w(t13, Z2), splat64(0u64));
		let t15 = live & t14;
		{
			let t16 = cat_w(lo(x3), Z2);
			res = bsl_w(t15, t16, res);
			live = live & !t15;
		}
		if any(&live) {
			let t17 = shr64(x4, 2u64 as u32);
			x5 = lo(t17);
			let t18 = x5 - t4;
			let t19 = cge_r(t18, x2);
			let t20 = live & t19;
			{
				let t21 = splat64(4294967295u64);
				res = bsl_w(t20, t21, res);
				live = live & !t20;
			}
			if any(&live) {
				x6 = x2 - x5;
				let t22 = splat(2u32);
				let t23 = lo(x4) & t22;
				let t24 = ne64(cat_w(t23, Z2), splat64(0u64));
				let t25 = live & t24;
				{
					let t26 = cat_w(lo(x6), Z2);
					res = bsl_w(t25, t26, res);
					live = live & !t25;
				}
				if any(&live) {
					let t27 = ceq_r(x6, t0);
					let t28 = live & t27;
					{
						let t29 = splat64(4294967295u64);
						res = bsl_w(t28, t29, res);
						live = live & !t28;
					}
					if any(&live) {
						let t30: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t31 = splat(t30 as u32);
						let t32 = splat((t30 >> 32) as u32);
						let t33 = t31 | x6;
						let t34 = cat_w(t33, lo(t32));
						res = bsl_w(live, t34, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `probe_open_within`.
pub(super) unsafe fn i39accb3d71732151(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut x13: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x14, mut x16, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24] = [Z2; 19];
	let [mut x15, mut x18] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 208);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	{
		let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		x2 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t7, 208);
		let t8 = Z2;
		x3 = t8;
		let mut t9 = live;
		loop {
			let t10 = clt_r(x3, x2);
			let t11 = iota(x1i);
			let t12 = ix_on(t9, t11);
			let t13 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t12, 80);
			let t14 = clt_r(x3, t13);
			let t15 = t10 & t14;
			let t16 = t9 & t15;
			let mut t17: R<2> = t15;
			if any(&t16) {
				let t18 = ix_on(t16, t11);
				let t19 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t18, 80);
				let t20: R<2> = lo(x3);
				let t21 = t19 + cat_w(t20, Z2);
				let t22 = lda_u8(t21, t16);
				let t23: R<2>;
				let t24 = bits(&t16);
				if t24.count_ones() <= 2 {
					let t25 = words2(x3);
					let mut t26 = [0u32; 8];
					let mut t27 = t24;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t25[j]);
						t26[j] = t28;
					}
					t23 = regs2(t26);
				} else {
					let t29: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
					let t30: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
					let t31 = cat_w(lo(t29), lo(t30));
					let t32 = splat64(x0b as usize as u64) + t31;
					let t33 = cat_w(lo(t32), hi(t32));
					t23 = icf0024cbfeca44f8(l, lid0, t16, t33, x3);
				}
				let t34 = ceq_r(t22, t23);
				t17 = bsl_r(t16, t34, t17);
			}
			t9 = t9 & t17;
			if !any(&t9) { break; }
			let t35 = x3;
			x3 = x3 - t9;
		}
		let t36 = ceq_r(x3, x2);
		let t37 = iota(x1i);
		let t38 = ix_on(live, t37);
		let t39 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t38, 80);
		let t40 = clt_r(x2, t39);
		let t41 = t36 & t40;
		let t42 = ix_on(live, t37);
		let t43 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t42, 80);
		let t44: R<2> = lo(x2);
		let t45 = t43 + cat_w(t44, Z2);
		let t46 = lda_u8(t45, live);
		let t47 = ix_on(live, t0);
		let t48 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t47, 208);
		let t49 = ceq_r(t46, t48);
		let t50 = t41 & t49;
		let t51 = live & t50;
		if any(&t51) {
			let t52 = ix_on(t51, t37);
			x4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t52, 80);
			let t53 = ix_on(t51, t37);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t53, 80);
			let mut t54 = t51;
			loop {
				let t55 = clt_r(x4, x5);
				t54 = t54 & t55;
				if !any(&t54) { break; }
				let t56 = x4 + x5;
				x6 = R(core::array::from_fn(|r| vshlq_u32(t56[r], vdupq_n_s32(-1))));
				let t57: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
				let t58: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
				let t59 = cat_w(lo(t57), lo(t58));
				let t60 = splat64(x0b as usize as u64) + t59;
				let t61 = cat_w(lo(t60), hi(t60));
				let t62 = ifc126db09d5a6d0f(l, lid0, t54, t61, x1b, x1i, x6, x2);
				let t63 = splat(0i32 as u32);
				let t64: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t62[r]), vreinterpretq_s32_u32(t63[r]))));
				let t65 = t54 & t64;
				{
					let t66 = splat(1u32);
					let t67 = x6 + t66;
					x4 = bsl_r(t65, t67, x4);
				}
				let t68 = t54 & !t64;
				{
					x5 = bsl_r(t68, x6, x5);
				}
			}
			x7 = x4;
			let t69 = ix_on(t51, t37);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t69, 80);
			let mut t70 = t51;
			loop {
				let t71 = clt_r(x4, x5);
				t70 = t70 & t71;
				if !any(&t70) { break; }
				let t72 = x4 + x5;
				x8 = R(core::array::from_fn(|r| vshlq_u32(t72[r], vdupq_n_s32(-1))));
				let t73: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
				let t74: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
				let t75 = cat_w(lo(t73), lo(t74));
				let t76 = splat64(x0b as usize as u64) + t75;
				let t77 = cat_w(lo(t76), hi(t76));
				let t78 = ifc126db09d5a6d0f(l, lid0, t70, t77, x1b, x1i, x8, x2);
				let t79 = splat(0i32 as u32);
				let t80: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t78[r]), vreinterpretq_s32_u32(t79[r]))));
				let t81 = t70 & t80;
				{
					let t82 = splat(1u32);
					let t83 = x8 + t82;
					x4 = bsl_r(t81, t83, x4);
				}
				let t84 = t70 & !t80;
				{
					x5 = bsl_r(t84, x8, x5);
				}
			}
			x9 = x4;
			x4 = x7;
			x5 = x9;
			let mut t85 = t51;
			loop {
				let t86 = clt_r(x4, x5);
				t85 = t85 & t86;
				if !any(&t85) { break; }
				let t87 = x4 + x5;
				x10 = R(core::array::from_fn(|r| vshlq_u32(t87[r], vdupq_n_s32(-1))));
				let t88 = ix_on(t85, t0);
				let t89 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t88, 208);
				let t90 = i28cd41d04e698da9(l, lid0, t85, x1b, x1i, x10, t89);
				let t91 = ix_on(t85, t0);
				let t92 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t91, 208);
				let t93 = lt64s(t90, t92);
				let t94 = t85 & t93;
				{
					let t95 = splat(1u32);
					let t96 = x10 + t95;
					x4 = bsl_r(t94, t96, x4);
				}
				let t97 = t85 & !t93;
				{
					x5 = bsl_r(t97, x10, x5);
				}
			}
			x11 = x4;
			x5 = x9;
			let mut t98 = t51;
			loop {
				let t99 = clt_r(x4, x5);
				t98 = t98 & t99;
				if !any(&t98) { break; }
				let t100 = x4 + x5;
				x12 = R(core::array::from_fn(|r| vshlq_u32(t100[r], vdupq_n_s32(-1))));
				let t101 = ix_on(t98, t0);
				let t102 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t101, 208);
				let t103 = i28cd41d04e698da9(l, lid0, t98, x1b, x1i, x12, t102);
				let t104 = ix_on(t98, t0);
				let t105 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t104, 208);
				let t106 = ge64s(t105, t103);
				let t107 = t98 & t106;
				{
					let t108 = splat(1u32);
					let t109 = x12 + t108;
					x4 = bsl_r(t107, t109, x4);
				}
				let t110 = t98 & !t106;
				{
					x5 = bsl_r(t110, x12, x5);
				}
			}
			let t111 = words2(t0);
			stj_u32(t51, t8, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t111[j] as usize * 208));
			let t112 = words2(t0);
			stj_u32(t51, x2, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t112[j] as usize * 208));
			let t113 = words2(t0);
			stj_u32(t51, x11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t113[j] as usize * 208));
			let t114 = words2(t0);
			stj_u32(t51, x4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t114[j] as usize * 208));
			let t115 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t51, t115, res);
			live = live & !t51;
		}
		if any(&live) {
			x13 = 0u32;
			let t116: R<2>;
			let t117 = bits(&live);
			if t117.count_ones() <= 2 {
				let mut t118 = [0u32; 8];
				let mut t119 = t117;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t118[j] = t120;
				}
				t116 = regs2(t118);
			} else {
				t116 = if0d8b5b59f0be40f(l, lid0, live, x1b, x1i);
			}
			x14 = t116;
			let mut t121 = live;
			loop {
				let t122 = splat(x13);
				let t123 = clt_r(t122, x14);
				t121 = t121 & t123;
				if !any(&t121) { break; }
				let mut t124 = Z2;
				let t125: R<4>;
				let t126 = bits(&t121);
				if t126.count_ones() <= 2 {
					let mut t127 = [0u32; 16];
					let mut t128 = t126;
					while t128 != 0 {
						let j = t128.trailing_zeros() as usize;
						t128 &= t128 - 1;
						let t129 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x13);
						let t130: u64 = t129 as usize as u64;
						t127[j] = t130 as u32;
						t127[8 + j] = (t130 >> 32) as u32;
					}
					t125 = regs4(t127);
				} else {
					t125 = ia40b53429d39a233(l, lid0, t121, x1b, x1i, x13);
				}
				x15 = t125;
				let t131 = addrs_w(x15, t121);
				let t132 = x15 + splat64(4u64);
				let t133: [usize; 8] = core::array::from_fn(|j| t131[j].wrapping_add(4u64 as u64 as usize));
				let t134 = ldj_u32(|j| (t133[j] as *const u8) as *const u8);
				let t135 = splat(2u32);
				let t136 = ceq_r(t134, t135);
				let t137 = x15 + splat64(0u64);
				let t138: [usize; 8] = core::array::from_fn(|j| t131[j].wrapping_add(0u64 as u64 as usize));
				let t139 = ldj_u32(|j| (t138[j] as *const u8) as *const u8);
				let t140 = cgt_r(t139, x2);
				let t141 = t136 & t140;
				let t142 = t121 & t141;
				let mut t143: R<2> = t141;
				if any(&t142) {
					let t144: R<2>;
					let t145 = bits(&t142);
					if t145.count_ones() <= 2 {
						let t146 = words4(x15);
						let t147 = words2(x2);
						let mut t148 = [0u32; 8];
						let mut t149 = t145;
						while t149 != 0 {
							let j = t149.trailing_zeros() as usize;
							t149 &= t149 - 1;
							let t150 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t146[8 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8, t147[j]);
							t148[j] = t150;
						}
						t144 = regs2(t148);
					} else {
						t144 = ifb0d6a70d95b3f3a(l, lid0, t142, x15, x2);
					}
					let t151 = ix_on(t142, t0);
					let t152 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t151, 208);
					let t153 = ceq_r(t144, t152);
					t143 = bsl_r(t142, t153, t143);
				}
				x16 = t143;
				x17 = 0u32;
				let mut t154 = t121;
				loop {
					let t155 = splat(x17);
					let t156 = clt_r(t155, x2);
					let t157 = t156 & x16;
					t154 = t154 & t157;
					if !any(&t154) { break; }
					let t158: R<2>;
					let t159 = bits(&t154);
					if t159.count_ones() <= 2 {
						let t160 = words4(x15);
						let mut t161 = [0u32; 8];
						let mut t162 = t159;
						while t162 != 0 {
							let j = t162.trailing_zeros() as usize;
							t162 &= t162 - 1;
							let t163 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t160[8 + j] as u64) << 32 | t160[j] as u64) as usize as *const u8, x17);
							t161[j] = t163;
						}
						t158 = regs2(t161);
					} else {
						let t164 = splat(x17);
						t158 = ifb0d6a70d95b3f3a(l, lid0, t154, x15, t164);
					}
					let t165: R<2>;
					let t166 = bits(&t154);
					if t166.count_ones() <= 2 {
						let mut t167 = [0u32; 8];
						let mut t168 = t166;
						while t168 != 0 {
							let j = t168.trailing_zeros() as usize;
							t168 &= t168 - 1;
							let t169 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x17);
							t167[j] = t169;
						}
						t165 = regs2(t167);
					} else {
						let t170: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
						let t171: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
						let t172 = cat_w(lo(t170), lo(t171));
						let t173 = splat64(x0b as usize as u64) + t172;
						let t174 = cat_w(lo(t173), hi(t173));
						let t175 = splat(x17);
						t165 = icf0024cbfeca44f8(l, lid0, t154, t174, t175);
					}
					let t176 = ceq_r(t158, t165);
					x16 = bsl_r(t154, t176, x16);
					let t177 = t154 & live;
					let t178 = x17;
					x17 = x17.wrapping_add(1u32);
				}
				let t179 = !x16;
				let t180 = t121 & t179;
				if any(&t180) {
					t124 = t124 | t180;
				}
				let t181: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t121[r], live[r]), t124[r])));
				if any(&t181) {
					let t182 = splat(4u32);
					let t183 = words2(t0);
					stj_u32(t181, t182, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t183[j] as usize * 208));
					let t184 = cne_r(x2, t8);
					let t185 = t181 & t184;
					{
						let t186: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
						let t187: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
						let t188 = cat_w(lo(t186), lo(t187));
						let t189 = splat64(x0b as usize as u64) + t188;
						let t190 = cat_w(lo(t189), hi(t189));
						i861a343857d6449d(l, lid0, t185, t190, x15);
					}
					let t191 = t181 & !t184;
					if any(&t191) {
						let t192 = ix_on(t191, t37);
						x18 = ld_u64(x1b as *const u8, t192, 80);
						let t193 = addrs_w(x18, t191);
						let t194 = x15 - x18;
						let t195: u64 = 1i64 as u64;
						let t196 = splat(t195 as u32);
						let t197 = splat((t195 >> 32) as u32);
						let (mut t198xl, mut t198xh, mut t198yl, mut t198yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t198xl.as_mut_ptr().add(0), t194[0]); vst1q_u32(t198xh.as_mut_ptr().add(0), t194[2]); vst1q_u32(t198yl.as_mut_ptr().add(0), t196[0]); vst1q_u32(t198yh.as_mut_ptr().add(0), t197[0]);
						vst1q_u32(t198xl.as_mut_ptr().add(4), t194[1]); vst1q_u32(t198xh.as_mut_ptr().add(4), t194[3]); vst1q_u32(t198yl.as_mut_ptr().add(4), t196[1]); vst1q_u32(t198yh.as_mut_ptr().add(4), t197[1]);
						for j in 0..8 { let q = (((t198xh[j] as u64) << 32 | t198xl[j] as u64) as i64).checked_div(((t198yh[j] as u64) << 32 | t198yl[j] as u64) as i64).unwrap_or(0) as u64; t198xl[j] = q as u32; t198xh[j] = (q >> 32) as u32; }
						let t199: R<2> = R([vld1q_u32(t198xl.as_ptr().add(0)), vld1q_u32(t198xl.as_ptr().add(4))]);
						let t200: R<2> = R([vld1q_u32(t198xh.as_ptr().add(0)), vld1q_u32(t198xh.as_ptr().add(4))]);
						let t201 = cat_w(t199, t200);
						x19 = lo(t201);
						let t202 = splat(40u32);
						let t203 = x19 + t202;
						let t204: R<2>;
						let t205 = bits(&t191);
						if t205.count_ones() <= 2 {
							let t206 = words4(x18);
							let t207 = words2(t203);
							let mut t208 = [0u32; 8];
							let mut t209 = t205;
							while t209 != 0 {
								let j = t209.trailing_zeros() as usize;
								t209 &= t209 - 1;
								let t210 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), ((t206[8 + j] as u64) << 32 | t206[j] as u64) as usize as *const u8, t207[j], 4u32);
								t208[j] = t210;
							}
							t204 = regs2(t208);
						} else {
							t204 = i1c43e472eaa43ec5(l, lid0, t191, x18, t203, 4u32);
						}
						let t211 = words2(t0);
						stj_u32(t191, t204, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t211[j] as usize * 208));
						let t212 = words2(t0);
						stj_u32(t191, t8, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t212[j] as usize * 208));
						let t213 = x19 + t202;
						let t214: R<2>;
						let t215 = bits(&t191);
						if t215.count_ones() <= 2 {
							let t216 = words4(x18);
							let t217 = words2(t213);
							let mut t218 = [0u32; 8];
							let mut t219 = t215;
							while t219 != 0 {
								let j = t219.trailing_zeros() as usize;
								t219 &= t219 - 1;
								let t220 = i73dce52077d13813(l, lid0, splat(u32::MAX), ((t216[8 + j] as u64) << 32 | t216[j] as u64) as usize as *const u8, t217[j]);
								t218[j] = t220;
							}
							t214 = regs2(t218);
						} else {
							t214 = ie9d32d32f2cbad6b(l, lid0, t191, x18, t213);
						}
						let t221 = words2(t0);
						stj_u32(t191, t214, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t221[j] as usize * 208));
					}
					let t222 = ix_on(t181, t0);
					x20 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t222, 208);
					let t223 = ix_on(t181, t0);
					x21 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t223, 208);
					let t224 = ix_on(t181, t0);
					x22 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t224, 208);
					let mut t225 = t181;
					loop {
						let t226 = clt_r(x20, x21);
						t225 = t225 & t226;
						if !any(&t225) { break; }
						let t227 = x20 + x21;
						x23 = R(core::array::from_fn(|r| vshlq_u32(t227[r], vdupq_n_s32(-1))));
						let t228: R<2>;
						let t229 = bits(&t225);
						if t229.count_ones() <= 2 {
							let t230 = words2(x23);
							let mut t231 = [0u32; 8];
							let mut t232 = t229;
							while t232 != 0 {
								let j = t232.trailing_zeros() as usize;
								t232 &= t232 - 1;
								let t233 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t230[j]);
								t231[j] = t233;
							}
							t228 = regs2(t231);
						} else {
							let t234: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
							let t235: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
							let t236 = cat_w(lo(t234), lo(t235));
							let t237 = splat64(x0b as usize as u64) + t236;
							let t238 = cat_w(lo(t237), hi(t237));
							t228 = if3e458982472362b(l, lid0, t225, t238, x23);
						}
						let t239 = ix_on(t225, t0);
						let t240 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t239, 208);
						let t241 = i28cd41d04e698da9(l, lid0, t225, x1b, x1i, t228, t240);
						let t242 = ix_on(t225, t0);
						let t243 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t242, 208);
						let t244 = lt64s(t241, t243);
						let t245 = t225 & t244;
						{
							let t246 = splat(1u32);
							let t247 = x23 + t246;
							x20 = bsl_r(t245, t247, x20);
						}
						let t248 = t225 & !t244;
						{
							x21 = bsl_r(t248, x23, x21);
						}
					}
					let t249 = words2(t0);
					stj_u32(t181, x20, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t249[j] as usize * 208));
					x21 = x22;
					let mut t250 = t181;
					loop {
						let t251 = clt_r(x20, x21);
						t250 = t250 & t251;
						if !any(&t250) { break; }
						let t252 = x20 + x21;
						x24 = R(core::array::from_fn(|r| vshlq_u32(t252[r], vdupq_n_s32(-1))));
						let t253: R<2>;
						let t254 = bits(&t250);
						if t254.count_ones() <= 2 {
							let t255 = words2(x24);
							let mut t256 = [0u32; 8];
							let mut t257 = t254;
							while t257 != 0 {
								let j = t257.trailing_zeros() as usize;
								t257 &= t257 - 1;
								let t258 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t255[j]);
								t256[j] = t258;
							}
							t253 = regs2(t256);
						} else {
							let t259: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
							let t260: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
							let t261 = cat_w(lo(t259), lo(t260));
							let t262 = splat64(x0b as usize as u64) + t261;
							let t263 = cat_w(lo(t262), hi(t262));
							t253 = if3e458982472362b(l, lid0, t250, t263, x24);
						}
						let t264 = ix_on(t250, t0);
						let t265 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t264, 208);
						let t266 = i28cd41d04e698da9(l, lid0, t250, x1b, x1i, t253, t265);
						let t267 = ix_on(t250, t0);
						let t268 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t267, 208);
						let t269 = ge64s(t268, t266);
						let t270 = t250 & t269;
						{
							let t271 = splat(1u32);
							let t272 = x24 + t271;
							x20 = bsl_r(t270, t272, x20);
						}
						let t273 = t250 & !t269;
						{
							x21 = bsl_r(t273, x24, x21);
						}
					}
					let t274 = words2(t0);
					stj_u32(t181, x20, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t274[j] as usize * 208));
					let t275 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t181, t275, res);
					live = live & !t181;
				}
				let t276 = t121 & live;
				let t277 = x13;
				x13 = x13.wrapping_add(1u32);
				t121 = t121 & live;
			}
			if any(&live) {
				let t278 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t278, res);
				live = live & !live;
			}
		}
	}
	res
}

