//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_join_scan_items_inner`.
pub(super) unsafe fn ie539675b85d1d776(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i1cd410826e794ddb(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i1cd410826e794ddb(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `state_owner`.
pub(super) unsafe fn ie583199a6936b8de(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x3 = Z2;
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
		let t3 = i225a120d0485d59d(l, lid0, t0, x0, x3);
		x4_44 = (t3.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t3.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t3.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		let t4 = splat(x4_44);
		let t5 = cge_r(x2, t4);
		let t6 = t0 & t5;
		{
			let t7 = splat(x4_48);
			let t8 = clt_r(x2, t7);
			let mut t9 = Z2;
			let t10 = t6 & t8;
			let t11 = t6 & !t8;
			{
				t9 = bsl_r(t10, x3, t9);
			}
			{
				t9 = bsl_r(t11, t1, t9);
			}
			res = bsl_r(t6, t9, res);
			live = live & !t6;
		}
		let t12 = t0 & live;
		if any(&t12) {
			x3 = splat(x4_52);
		}
		let t13 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t14 = splat(4294967295u32);
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_parent_step`.
pub(super) unsafe fn ie5a090b3fb4309f7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if ((x3) == (0u32)) {
		res = 4294967295u64;
		return res;
	}
	x4 = x3.wrapping_sub(1u32);
	x5 = iafa1a62fb97fe48c(l, lid0, live, x0, x1, x2, x4);
	if ((((x5) & (1u64))) == (0u64)) {
		res = x4 as u64;
		return res;
	}
	x6 = x5.wrapping_shr(2u64 as u32) as u32;
	if (((x6).wrapping_sub(1u32)) >= (x3)) {
		res = 4294967295u64;
		return res;
	}
	x7 = x3.wrapping_sub(x6);
	if ((((x5) & (2u64))) != (0u64)) {
		res = x7 as u64;
		return res;
	}
	if ((x7) == (0u32)) {
		res = 4294967295u64;
		return res;
	}
	res = 1u64.wrapping_shl(32u64 as u32) | (x7 as u64);
	return res;
}

/// `text_next`.
pub(super) unsafe fn ie62acdb38c0bffa5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 32);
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
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 32);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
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
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 32);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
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
						let t91 = i079cd2af0685b5cb(l, lid0, t90, x0b, x0i, &mut (*x1));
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

/// `row_before`.
pub(super) unsafe fn ie637e777811f465b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: R<2>, x3: R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(56usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < a0 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		x5 = (a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as u32;
		let t2 = splat(x5);
		x6 = i9979b73d1746b66f(l, lid0, t0, x0, x1, t2);
		let t3 = splat(x5);
		x7 = i55960337b6d63dc8(l, lid0, t0, x2b, x2i, x3, t3);
		let t4 = ne64(x6, x7);
		let t5 = t0 & t4;
		{
			let t6 = lt64s(x6, x7);
			res = bsl_r(t5, t6, res);
			live = live & !t5;
		}
		let t7 = t0 & live;
		let t8 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t9, res);
		live = live & !live;
	}
	res
}

/// `wv_map_entry`.
pub(super) unsafe fn ie65f0c67991088d1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: &mut [R<4>; 16], x5: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t1, 256);
	let t3 = t2 + splat64(360u64);
	x6 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x6, t4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, t4, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = splat(1u32);
		x7 = x6 - t7;
		let t8 = i9092d42e56992cec(l, lid0, live, x3, &mut (*x4), x5);
		x8 = t8 & x7;
		x9 = 0u32;
		let mut t9 = live;
		loop {
			let t10 = splat(x9);
			let t11 = cle_r(t10, x7);
			t9 = t9 & t11;
			if !any(&t9) { break; }
			let t12 = ix_on(t9, t0);
			let t13 = ld_u64(x2b.wrapping_add(16u64 as usize) as *const u8, t12, 256);
			let t14 = splat(4u32);
			let t15 = t14 * x8;
			let t16 = splat(328u32);
			let t17 = t16 + t15;
			let t18: R<2> = lo(t17);
			let t19 = t13 + cat_w(t18, Z2);
			x10 = lda_u32(t19, t9);
			let t20 = ceq_r(x10, t4);
			let t21 = t9 & t20;
			{
				res = bsl_r(t21, t4, res);
				live = live & !t21;
			}
			let t22 = t9 & live;
			if any(&t22) {
				let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
				let t24 = splat(7u32);
				let t25 = t23 & t24;
				let t26 = ceq_r(t25, x3);
				let t27 = t22 & t26;
				let mut t28: R<2> = t26;
				if any(&t27) {
					let t29 = i909eb172211ea119(l, lid0, t27, x0b, x0i, x1, x2b, x2i, x3, x10, &mut (*x4), x5);
					t28 = bsl_r(t27, t29, t28);
				}
				let t30 = t22 & t28;
				{
					res = bsl_r(t30, x10, res);
					live = live & !t30;
				}
				let t31 = t22 & live;
				if any(&t31) {
					let t32 = x8 + t7;
					x8 = t32 & x7;
				}
			}
			let t33 = t9 & live;
			let t34 = x9;
			x9 = x9.wrapping_add(1u32);
			t9 = t9 & live;
		}
		if any(&live) {
			res = bsl_r(live, t4, res);
			live = live & !live;
		}
	}
	res
}

/// `layer_of`.
pub(super) unsafe fn ie71f38bf8aa650ac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2 = Z4;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = i81357dfff88ca4fe(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i09ef6971ca9ea52a(l, lid0, live, x0);
	let t2 = splat64(t1 as usize as u64);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u64(live, t2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t4[j] as usize * 80));
	let t5 = idf1bf0d3e4699a50(l, lid0, live, x2);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t8 = words2(t3);
		stj_u8(t6, t7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t8[j] as usize * 80));
		let t9 = words2(t3);
		stj_u64(t6, x2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t9[j] as usize * 80));
		let t10 = words2(t3);
		stj_u64(t6, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11 = words2(t3);
		stj_u64(t6, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t11[j] as usize * 80));
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = words4(x2);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = t17;
			}
			t12 = regs2(t15);
		} else {
			t12 = i6f108149736d4ed5(l, lid0, t6, x2);
		}
		let t18 = words2(t3);
		stj_u32(t6, t12, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t18[j] as usize * 80));
		let t19 = ix_on(t6, t3);
		let t20 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t19, 80);
		let t21: R<2>;
		let t22 = bits(&t6);
		if t22.count_ones() <= 2 {
			let t23 = words2(t20);
			let mut t24 = [0u32; 8];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = ied72f917e0f65c5c(l, lid0, splat(u32::MAX), x0, t23[j]);
				t24[j] = t26;
			}
			t21 = regs2(t24);
		} else {
			t21 = i5dfde2e8c9f7f462(l, lid0, t6, x0, t20);
		}
		let t27 = words2(t3);
		stj_u32(t6, t21, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t27[j] as usize * 80));
		let t28 = ix_on(t6, t3);
		let t29 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t28, 80);
		let t30: R<2>;
		let t31 = bits(&t6);
		if t31.count_ones() <= 2 {
			let t32 = words4(x2);
			let mut t33 = [0u32; 8];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8);
				t33[j] = t35;
			}
			t30 = regs2(t33);
		} else {
			t30 = ibac6f3f262721009(l, lid0, t6, x2);
		}
		let t36 = t29 + t30;
		let t37 = words2(t3);
		stj_u32(t6, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t37[j] as usize * 80));
		let t38 = x2 + splat64(344u64);
		let t39: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t40 = ldj_u32(|j| (t39[j] as *const u8) as *const u8);
		let t41 = words2(t3);
		stj_u32(t6, t40, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t41[j] as usize * 80));
		let t42 = x2 + splat64(348u64);
		let t43: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t44 = ldj_u32(|j| (t43[j] as *const u8) as *const u8);
		let t45 = words2(t3);
		stj_u32(t6, t44, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t45[j] as usize * 80));
		let t46 = x2 + splat64(344u64);
		let t47: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t48 = t46 + splat64(48u64);
		let t49: [usize; 8] = core::array::from_fn(|j| t47[j].wrapping_add(48u64 as u64 as usize));
		let t50 = words2(t3);
		stj_u64(t6, t48, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t50[j] as usize * 80));
		let t51 = splat64(0u64);
		let t52 = words2(t3);
		stj_u64(t6, t51, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t52[j] as usize * 80));
		let t53 = Z2;
		let t54 = words2(t3);
		stj_u32(t6, t53, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t54[j] as usize * 80));
		let t55 = words2(t6);
		for j in 0..8 { if t55[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = live & !t6;
	}
	if any(&live) {
		let t56 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t57 = words2(t3);
		stj_u8(live, t56, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t57[j] as usize * 80));
		let t58 = x2 + splat64(336u64);
		let t59: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t60 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
		let t61 = x2 + t60;
		let t62 = words2(t3);
		stj_u64(live, t61, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t62[j] as usize * 80));
		let t63 = x2 + splat64(344u64);
		let t64: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t65 = ldj_u64(|j| (t64[j] as *const u8) as *const u8);
		let t66 = x2 + t65;
		let t67 = words2(t3);
		stj_u64(live, t66, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t67[j] as usize * 80));
		let t68 = x2 + splat64(352u64);
		let t69: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
		let t71 = x2 + t70;
		let t72 = words2(t3);
		stj_u64(live, t71, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t72[j] as usize * 80));
		let t73 = ix_on(live, t3);
		let t74 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t73, 80);
		let t75: R<2>;
		let t76 = bits(&live);
		if t76.count_ones() <= 2 {
			let t77 = words4(t74);
			let mut t78 = [0u32; 8];
			let mut t79 = t76;
			while t79 != 0 {
				let j = t79.trailing_zeros() as usize;
				t79 &= t79 - 1;
				let t80 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8);
				t78[j] = t80;
			}
			t75 = regs2(t78);
		} else {
			t75 = ied1a1717c6a5b3c8(l, lid0, live, t74);
		}
		let t81 = words2(t3);
		stj_u32(live, t75, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t81[j] as usize * 80));
		let t82 = x2 + splat64(444u64);
		let t83: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t84 = ldj_u32(|j| (t83[j] as *const u8) as *const u8);
		let t85 = words2(t3);
		stj_u32(live, t84, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t85[j] as usize * 80));
		let t86 = ix_on(live, t3);
		let t87 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t86, 80);
		let t88 = Z2;
		let t89 = cne_r(t87, t88);
		let t90 = x2 + splat64(392u64);
		let t91: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t92 = ldj_u64(|j| (t91[j] as *const u8) as *const u8);
		let t93 = ne64(t92, splat64(0u64));
		let t94 = t89 & t93;
		let mut t95 = Z4;
		let t96 = live & t94;
		let t97 = live & !t94;
		{
			let t98 = x2 + splat64(392u64);
			let t99: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t100 = ldj_u64(|j| (t99[j] as *const u8) as *const u8);
			let t101 = x2 + t100;
			t95 = bsl_w(t96, t101, t95);
		}
		{
			let t102 = splat64(0u64);
			t95 = bsl_w(t97, t102, t95);
		}
		let t103 = words2(t3);
		stj_u64(live, t95, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t103[j] as usize * 80));
		let t104: R<2>;
		let t105 = bits(&live);
		if t105.count_ones() <= 2 {
			let t106 = words4(x2);
			let mut t107 = [0u32; 8];
			let mut t108 = t105;
			while t108 != 0 {
				let j = t108.trailing_zeros() as usize;
				t108 &= t108 - 1;
				let t109 = ie4a30fa8b9bff03c(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8);
				t107[j] = t109;
			}
			t104 = regs2(t107);
		} else {
			t104 = i80d312a2d43f62e0(l, lid0, live, x2);
		}
		let t110 = words2(t3);
		stj_u32(live, t104, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t110[j] as usize * 80));
		let t111 = ix_on(live, t3);
		let t112 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t111, 80);
		let t113 = t112 + splat64(4u64);
		let t114 = lda_u32(t113, live);
		let t115 = splat(64u32);
		let t116 = t114 & t115;
		let t117 = cne_r(t116, t88);
		let mut t118 = Z2;
		let t119 = live & t117;
		let t120 = live & !t117;
		if any(&t119) {
			let t121 = ix_on(t119, t3);
			let t122 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t121, 80);
			let t123 = t122 + splat64(208u64);
			let t124 = lda_u32(t123, t119);
			t118 = bsl_r(t119, t124, t118);
		}
		{
			let t125 = splat(4294967295u32);
			t118 = bsl_r(t120, t125, t118);
		}
		let t126 = words2(t3);
		stj_u32(live, t118, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t126[j] as usize * 80));
		let t127 = x2 + splat64(432u64);
		let t128: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t129 = ldj_u32(|j| (t128[j] as *const u8) as *const u8);
		let t130 = words2(t3);
		stj_u32(live, t129, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t130[j] as usize * 80));
		let t131 = x2 + splat64(436u64);
		let t132: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t133 = ldj_u32(|j| (t132[j] as *const u8) as *const u8);
		let t134 = words2(t3);
		stj_u32(live, t133, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t134[j] as usize * 80));
		let t135 = x2 + splat64(432u64);
		let t136: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t137 = t135 + splat64(48u64);
		let t138: [usize; 8] = core::array::from_fn(|j| t136[j].wrapping_add(48u64 as u64 as usize));
		let t139 = words2(t3);
		stj_u64(live, t137, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t139[j] as usize * 80));
		let t140 = words2(live);
		for j in 0..8 { if t140[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `probe_none`.
pub(super) unsafe fn ie75c1d7bbd14542e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> [[u8; 352]; 8] {
	let mut x2 = [[0u8; 352]; 8];
	let mut live = k;
	let mut res: [[u8; 352]; 8] = [[0u8; 352]; 8];
	if !any(&live) { return res; }
	let t0 = words2(live);
	for j in 0..8 { if t0[j] != 0 { core::ptr::copy((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 176); } }
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(304u64 as usize) as *mut u8).add(t2[j] as usize * 352));
	let t3 = splat(4294967295u32);
	let t4 = words2(t1);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(308u64 as usize) as *mut u8).add(t4[j] as usize * 352));
	let t5 = words2(t1);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(312u64 as usize) as *mut u8).add(t5[j] as usize * 352));
	let t6 = Z2;
	let t7 = words2(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(300u64 as usize) as *mut u8).add(t7[j] as usize * 352));
	let t8 = splat(2u32);
	let t9 = words2(t1);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(316u64 as usize) as *mut u8).add(t9[j] as usize * 352));
	let t10 = words2(t1);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(320u64 as usize) as *mut u8).add(t10[j] as usize * 352));
	let t11 = words2(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(324u64 as usize) as *mut u8).add(t11[j] as usize * 352));
	let t12 = words2(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(328u64 as usize) as *mut u8).add(t12[j] as usize * 352));
	let t13 = words2(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(332u64 as usize) as *mut u8).add(t13[j] as usize * 352));
	let t14 = words2(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(336u64 as usize) as *mut u8).add(t14[j] as usize * 352));
	let t15 = splat64(0u64);
	let t16 = words2(t1);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(344u64 as usize) as *mut u8).add(t16[j] as usize * 352));
	let t17 = words2(t1);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *mut u8).add(t17[j] as usize * 352));
	let t18 = words2(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(296u64 as usize) as *mut u8).add(t18[j] as usize * 352));
	let t19 = splat64(0i64 as u64);
	let t20 = words2(t1);
	stj_u64(live, t19, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(264u64 as usize) as *mut u8).add(t20[j] as usize * 352));
	let t21 = words2(t1);
	stj_u64(live, t19, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(272u64 as usize) as *mut u8).add(t21[j] as usize * 352));
	let t22 = words2(t1);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(280u64 as usize) as *mut u8).add(t22[j] as usize * 352));
	let t23 = words2(t1);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(288u64 as usize) as *mut u8).add(t23[j] as usize * 352));
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *const [u8; 352]).read_unaligned(); } }
	return res;
}

/// `entry_col`.
#[inline]
pub(super) unsafe fn ie75e9e4cef5c6720(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = t0 + splat64(2u32.wrapping_mul(x1) as u64);
	res = lda_u16(t1, live);
	return res;
}

/// `consolidate_xpasses_inner`.
pub(super) unsafe fn ie7dda12e79571bc2(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x37 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		let t12 = i8b7ca0d1cd88d51d(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia57580007c500a69(l, lid0, live, t13, t16);
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i5935b28153691759(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ix_on(live, t14);
		let t22 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = i64061235876550ca(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		x37 = ib3fd310d2b406559(l, lid0, live, t22, 24u32, t23);
		let t24 = clt_r(t1, x37);
		let t25 = live & t24;
		if any(&t25) {
			let t26 = i4b04de308366e025(l, lid0, t25, t17.as_ptr() as *const u8, 0u32);
			let t27 = ix_on(t25, t14);
			let t28 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t27, 64);
			let t29 = ix_on(t25, t14);
			let t30 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t29, 64);
			let t31 = ix_on(t25, t14);
			let t32 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t31, 64);
			let t33 = ix_on(t25, t14);
			let t34 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t33, 64);
			let t35: R<2>;
			let t36 = bits(&t25);
			if t36.count_ones() <= 2 {
				let mut t37 = [0u32; 8];
				let mut t38 = t36;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t40 = i09079509f58307b1(l, lid0, splat(u32::MAX), t39);
					t37[j] = t40;
				}
				t35 = regs2(t37);
			} else {
				t35 = i64061235876550ca(l, lid0, t25, t17.as_ptr() as *const u8, 0u32);
			}
			let t41 = bits(&t25);
			if t41.count_ones() <= 2 {
				let t42 = words4(t28);
				let t43 = words4(t30);
				let t44 = words2(t32);
				let t45 = words2(t34);
				let t46 = words2(t35);
				let mut t47 = t41;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					i61293251d7a0c423(l, lid0, t48, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, 24u32, ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], t45[j], t46[j], x32.wrapping_add(j as u32));
				}
			} else {
				i19ab2297ca75ab39(l, lid0, t25, t26.as_ptr() as *const u8, 0u32, t28, 24u32, t30, t32, t34, t35, x32);
			}
		}
		let t49 = live & !t24;
		if any(&t49) {
			let t50 = i3bbe83a530e7703e(l, lid0, t49, t12.as_ptr() as *const u8, 0u32, x35);
			let t51 = i4fc6d37ff04e70c4(l, lid0, t49, t20.as_ptr() as *const u8, 0u32, t50.as_ptr() as *const u8, 0u32, x35);
			let t52 = ix_on(t49, t14);
			let t53 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t52, 64);
			let t54 = ix_on(t49, t14);
			let t55 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t54, 104);
			let t56 = ix_on(t49, t14);
			let t57 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t56, 104);
			let t58 = ix_on(t49, t14);
			let t59 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t58, 104);
			let t60 = if85a690812588ab6(l, lid0, t49, t12.as_ptr() as *const u8, 0u32);
			let t61 = ix_on(t49, t14);
			let t62 = ld_u32((t60.as_ptr() as *const u8) as *const u8, t61, 216);
			let t63 = if85a690812588ab6(l, lid0, t49, t12.as_ptr() as *const u8, 0u32);
			let t64 = ix_on(t49, t14);
			let t65 = ld_u32((t63.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t64, 216);
			let t66 = t62 + t65;
			let t67: R<2>;
			let t68 = bits(&t49);
			if t68.count_ones() <= 2 {
				let mut t69 = [0u32; 8];
				let mut t70 = t68;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					let t71: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t72 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t71);
					t69[j] = t72;
				}
				t67 = regs2(t69);
			} else {
				t67 = i85c279888c4e1613(l, lid0, t49, t17.as_ptr() as *const u8, 0u32);
			}
			let t73 = t66 * t67;
			let t74 = t1 - x37;
			i113a2dbbc424aa5c(l, lid0, t49, t51.as_ptr() as *const u8, 0u32, t53, 32u32, t55, t57, t59, t73, t74);
		}
	}
}

/// `wave_filter_scan_items_n`.
#[inline]
pub(super) unsafe fn ie82475259088c7b9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sort_items`.
pub(super) unsafe fn ie82d2895d196dabe(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(204usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i2d44e9a01a81552c(l, lid0, live, x0);
	if !(t0) {
		(x2.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		res = 0u32;
		return res;
	}
	((x1 as *const *const u8).read_unaligned().wrapping_add(8usize) as *mut u32).write_unaligned(0u32);
	i3493ef7f7b80f384(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 12u32);
	i3493ef7f7b80f384(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 24u32);
	i3493ef7f7b80f384(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 32u32);
	res = a0;
	return res;
}

/// `replace_rows_clear_inner`.
pub(super) unsafe fn ie85b83d4178fe4e6(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		let t12: u32;
		if ((((((arg2.wrapping_add(36usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != (0u32)) {
			let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t12 = i89f7e6ca57b9b54c(l, lid0, live, t13);
		} else {
			t12 = 0u32;
		}
		let t14 = splat(t12);
		let t15 = clt_r(t1, t14);
		let t16 = live & t15;
		{
			let t17: R<4>;
			let t18 = bits(&t16);
			if t18.count_ones() <= 2 {
				let mut t19 = [0u32; 16];
				let mut t20 = t18;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t22: u64 = t21 as usize as u64;
					t19[j] = t22 as u32;
					t19[8 + j] = (t22 >> 32) as u32;
				}
				t17 = regs4(t19);
			} else {
				let t23 = if229e26828adcf7e(l, lid0, t16, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t17 = splat64(t23 as usize as u64);
			}
			let t24: R<4>;
			let t25 = bits(&t16);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 16];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t29: u64 = t28 as usize as u64;
					t26[j] = t29 as u32;
					t26[8 + j] = (t29 >> 32) as u32;
				}
				t24 = regs4(t26);
			} else {
				let t30 = if229e26828adcf7e(l, lid0, t16, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t24 = splat64(t30 as usize as u64);
			}
			let t31 = t24 + splat64(616u64);
			let t32 = lda_u32(t31, t16);
			let t33: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t34 = t32 + t33;
			let t35: R<2> = lo(t34);
			let t36 = t17 + cat_w(t35, Z2);
			let t37 = Z2;
			sta_u32(t36, t16, t37);
		}
	}
}

/// `delta_key_next_at`.
#[inline]
pub(super) unsafe fn ie86df168e04c778f(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i0139c86ddb239e64(l, lid0, live, x0.wrapping_add(4u64.wrapping_mul((x1 as u64).wrapping_add(1u64))));
	return res;
}

/// `cache_index_one`.
pub(super) unsafe fn ie883873d3317f3e4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x5: [R<2>; 4] = [Z2; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = ia472937c579aa773(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = i94d9672ba2518313(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = bsl_r(live, t2, x5[t1]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i7c18cd262a36a9ac(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = t5 & t6;
	loop {
		let t7 = splat(4u32);
		let t8 = t7 * x7;
		let t9 = splat(x3);
		let t10 = t9 + t8;
		let t11 = ix_on(live, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		let t13 = Z2;
		let t14 = cne_r(t12, t13);
		let t15 = t14 & live;
		if !any(&t15) { break; }
		let t16 = splat(1u32);
		let t17 = x7 + t16;
		let t18 = splat(x2.wrapping_sub(1u32));
		x7 = t17 & t18;
	}
	let t19 = splat(4u32);
	let t20 = t19 * x7;
	let t21 = splat(x3);
	let t22 = t21 + t20;
	let t23 = splat(x1);
	let t24 = words2(t22);
	stj_u32(live, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `blooms_n`.
pub(super) unsafe fn ie887d30dd9d84611(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t0 = ic8b6703c8ebe9a0a(l, lid0, live, x0, x2);
		let t1: u32;
		if ((t0) == (16u32)) {
			t1 = 1u32;
		} else {
			t1 = 0u32;
		}
		x1 = x1.wrapping_add(t1);
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `house_adds`.
pub(super) unsafe fn ie89589967b21ea84(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x7, mut x10, mut x13, mut x14] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x6);
		let t3 = cgt_r(t1, t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		x7 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = t0 & x7;
			let mut t5: R<2> = x7;
			if any(&t4) {
				let t6: R<4>;
				let t7 = bits(&t4);
				if t7.count_ones() <= 2 {
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x1, x6, x8);
						let t11: u64 = t10 as u64;
						t8[j] = t11 as u32;
						t8[8 + j] = (t11 >> 32) as u32;
					}
					t6 = regs4(t8);
				} else {
					let t12 = i0c88de8a5efaa496(l, lid0, t4, x1, x6, x8);
					t6 = splat64(t12 as u64);
				}
				let t13: R<4>;
				let t14 = bits(&t4);
				if t14.count_ones() <= 2 {
					let mut t15 = [0u32; 16];
					let mut t16 = t14;
					while t16 != 0 {
						let j = t16.trailing_zeros() as usize;
						t16 &= t16 - 1;
						let t17 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x8);
						let t18: u64 = t17 as u64;
						t15[j] = t18 as u32;
						t15[8 + j] = (t18 >> 32) as u32;
					}
					t13 = regs4(t15);
				} else {
					t13 = ia800141171dd07c5(l, lid0, t4, x1, x5, x8);
				}
				let t19 = eq64(t6, t13);
				t5 = bsl_r(t4, t19, t5);
			}
			x7 = t5;
			let t20 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t21 = t0 & x7;
		{
			let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t21, t22, res);
			live = live & !t21;
		}
		let t23 = t0 & live;
		let t24 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		x9 = 0u32;
		let mut t25 = live;
		loop {
			let t26 = splat(if x9 < x3 { u32::MAX } else { 0 });
			t25 = t25 & t26;
			if !any(&t25) { break; }
			let t27: R<2>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let mut t29 = [0u32; 8];
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x2, x9);
					t29[j] = t31 as u32;
				}
				t27 = regs2(t29);
			} else {
				let t32 = i529b6981f76f2f69(l, lid0, t25, x2, x9);
				t27 = splat(t32 as u32);
			}
			let t33 = splat(0i32 as u32);
			x10 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t27[r]), vreinterpretq_s32_u32(t33[r]))));
			x11 = 0u32;
			loop {
				if !(x11 < 4u32) { break; }
				let t34 = t25 & x10;
				let mut t35: R<2> = x10;
				if any(&t34) {
					let t36: R<4>;
					let t37 = bits(&t34);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 16];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x2, x9, x11);
							let t41: u64 = t40 as u64;
							t38[j] = t41 as u32;
							t38[8 + j] = (t41 >> 32) as u32;
						}
						t36 = regs4(t38);
					} else {
						let t42 = i6f40dc79b0e1cf37(l, lid0, t34, x2, x9, x11);
						t36 = splat64(t42 as u64);
					}
					let t43: R<4>;
					let t44 = bits(&t34);
					if t44.count_ones() <= 2 {
						let mut t45 = [0u32; 16];
						let mut t46 = t44;
						while t46 != 0 {
							let j = t46.trailing_zeros() as usize;
							t46 &= t46 - 1;
							let t47 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x11);
							let t48: u64 = t47 as u64;
							t45[j] = t48 as u32;
							t45[8 + j] = (t48 >> 32) as u32;
						}
						t43 = regs4(t45);
					} else {
						t43 = ia800141171dd07c5(l, lid0, t34, x1, x5, x11);
					}
					let t49 = eq64(t36, t43);
					t35 = bsl_r(t34, t49, t35);
				}
				x10 = t35;
				let t50 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t51 = t25 & x10;
			{
				let t52 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t51, t52, res);
				live = live & !t51;
			}
			let t53 = t25 & live;
			let t54 = x9;
			x9 = x9.wrapping_add(1u32);
			t25 = t25 & live;
		}
		if any(&live) {
			if ((x4) == (4294967295u32)) {
				let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t55, res);
				live = live & !live;
			}
			if any(&live) {
				let t56: R<4>;
				let t57 = bits(&live);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 16];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), 0u32);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t56 = regs4(t58);
				} else {
					t56 = ia800141171dd07c5(l, lid0, live, x1, x5, 0u32);
				}
				let t62 = splat(x4);
				let t63 = iba0984d9d19021d1(l, lid0, live, x0, t62, 0u32, t56);
				x13 = i19f7e5894b078bf6(l, lid0, live, t63.as_ptr() as *const u8, 0u32);
				let mut t64 = live;
				loop {
					let t65 = splat(4294967295u32);
					let t66 = cne_r(x13, t65);
					t64 = t64 & t66;
					if !any(&t64) { break; }
					x14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x15 = 1u32;
					loop {
						if !(x15 < 4u32) { break; }
						let t67 = t64 & x14;
						let mut t68: R<2> = x14;
						if any(&t67) {
							let t69 = splat(x4);
							let t70 = splat(x15);
							let t71 = i2b13f9cbe198b186(l, lid0, t67, x0, t69, x13, t70);
							let t72: R<4>;
							let t73 = bits(&t67);
							if t73.count_ones() <= 2 {
								let mut t74 = [0u32; 16];
								let mut t75 = t73;
								while t75 != 0 {
									let j = t75.trailing_zeros() as usize;
									t75 &= t75 - 1;
									let t76 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x15);
									let t77: u64 = t76 as u64;
									t74[j] = t77 as u32;
									t74[8 + j] = (t77 >> 32) as u32;
								}
								t72 = regs4(t74);
							} else {
								t72 = ia800141171dd07c5(l, lid0, t67, x1, x5, x15);
							}
							let t78 = eq64(t71, t72);
							t68 = bsl_r(t67, t78, t68);
						}
						x14 = t68;
						let t79 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t80 = t64 & x14;
					{
						let t81 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t80, t81, res);
						live = live & !t80;
					}
					let t82 = t64 & live;
					x13 = i19f7e5894b078bf6(l, lid0, t82, t63.as_ptr() as *const u8, 0u32);
					t64 = t64 & live;
				}
				if any(&live) {
					let t83 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(live, t83, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `clif_f16_column`.
pub(super) unsafe fn ie8980e446555c93a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: u32, x4: R<2>) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = i95b8bc0496d49530(l, lid0, live, x0, x1, x2, 40u32);
	let t1 = x4 * t0;
	let t2 = iffaacc75258f0236(l, lid0, live, x0, x1, x2, 0u32);
	x5 = t1 + t2;
	if ((x3) == (0u32)) {
		res = x5;
		return res;
	}
	let t3 = i95b8bc0496d49530(l, lid0, live, x0, x1, x2, 4u32);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	x6 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1024u32))));
	let t6 = iffaacc75258f0236(l, lid0, live, x0, x1, x2, x3);
	let t7 = x6 * t6;
	res = x5 + t7;
	return res;
}

/// `text_byte`.
pub(super) unsafe fn ie89ec2652a5774db(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	if (((x0.wrapping_add(36usize) as *const u32).read_unaligned()) == ((x0.wrapping_add(32usize) as *const u32).read_unaligned())) {
		let t0 = ia0f9cb3cdefeafbd(l, lid0, live, x0, x0.wrapping_add(24usize), x0.wrapping_add(28usize));
		(x0.wrapping_add(32usize) as *mut u32).write_unaligned(t0);
		(x0.wrapping_add(36usize) as *mut u32).write_unaligned(0u32);
		if (((x0.wrapping_add(32usize) as *const u32).read_unaligned()) == (0u32)) {
			res = -1i32;
			return res;
		}
		if (((x0.wrapping_add(32usize) as *const u32).read_unaligned()) == (4294967295u32)) {
			res = -2i32;
			return res;
		}
	}
	let t1 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	(x0.wrapping_add(36usize) as *mut u32).write_unaligned((x0.wrapping_add(36usize) as *const u32).read_unaligned().wrapping_add(1u32));
	res = ((x0.wrapping_add(28usize) as *const u32).read_unaligned().wrapping_shr(8u32.wrapping_mul(t1) as u32) & 255u32) as i32;
	return res;
}

/// `src_get`.
pub(super) unsafe fn ie8aa92b2d5053cf7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(176usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(192usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i6f40dc79b0e1cf37(l, lid0, live, a0, x1, x2);
		res = splat64(t0 as u64);
		return res;
	}
	let t1 = splat(x1);
	let t2 = i04d179a1f67d071d(l, lid0, live, x0, t1, &mut x3, &mut x4);
	let mut t3 = Z4;
	let t4 = live & x4;
	let t5 = live & !x4;
	if any(&t4) {
		let t6 = splat(a1);
		let t7 = splat(x2);
		let t8 = i0c6e1894267199c5(l, lid0, t4, x0, t6, x3, t7);
		t3 = bsl_w(t4, t8, t3);
	}
	if any(&t5) {
		let t9 = splat(x2);
		let t10 = ica03df3bf1651481(l, lid0, t5, t2.as_ptr(), x3, t9);
		t3 = bsl_w(t5, t10, t3);
	}
	res = t3;
	return res;
}

/// `merge_enckeys_items_n`.
pub(super) unsafe fn ie8b457c5b8a5e9a5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = ic5c5ee0475732fa7(l, lid0, live, t3, t0.as_ptr(), t4);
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

/// `wave_retract_write_inner`.
pub(super) unsafe fn ie8b4a6858676b213(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x46: [R<4>; 16] = [Z4; 16];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x47: u32 = 0;
	let mut x49: u32 = 0;
	let [mut x37, mut x38, mut x39, mut x40, mut x41, mut x42, mut x43, mut x44] = [Z2; 8];
	let [mut x45, mut x48] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		x33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x36 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x37 = i0e289582c36cbcee(l, lid0, live, x33, x34, x32, x35, x36);
		let t12: R<2>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t13 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
			t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(4 * r))));
		} else {
			let mut t14 = Z2;
			if ((x32.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t15 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				let t16 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
			} else {
				let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t18 = ix_on(live, t17);
				t14 = ld_u32(x34 as *const u8, t18, 1);
			}
			t12 = t14;
		}
		x38 = t12;
		let t19 = splat(4294967295u32);
		let t20 = ceq_r(x37, t19);
		let t21 = splat(268435455u32);
		let t22 = ceq_r(x38, t21);
		let t23 = t20 | t22;
		let t24 = live & t23;
		{
			live = live & !t24;
		}
		if any(&live) {
			let t25: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t26 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t25 = R(core::array::from_fn(|r| vld1q_u32((t26 as *const u32).add(4 * r))));
			} else {
				let mut t27 = Z2;
				if ((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t28 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t29 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t27 = ldj_u32(|j| t28.add(j * t29) as *const u8);
				} else {
					let t30: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t31 = ix_on(live, t30);
					t27 = ld_u32(x34 as *const u8, t31, 1);
				}
				t25 = t27;
			}
			x39 = t25;
			let t32: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t33 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t32 = R(core::array::from_fn(|r| vld1q_u32((t33 as *const u32).add(4 * r))));
			} else {
				let mut t34 = Z2;
				if ((x32.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t35 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t36 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t34 = ldj_u32(|j| t35.add(j * t36) as *const u8);
				} else {
					let t37: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t38 = ix_on(live, t37);
					t34 = ld_u32(x34 as *const u8, t38, 1);
				}
				t32 = t34;
			}
			x40 = t32;
			let t39 = splat64(x33 as usize as u64);
			x41 = iac98e9ce7091c25a(l, lid0, live, t39, x40, 2u32);
			let t40: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t41 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t40 = R(core::array::from_fn(|r| vld1q_u32((t41 as *const u32).add(4 * r))));
			} else {
				let mut t42 = Z2;
				if ((x32.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t43 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t44 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t42 = ldj_u32(|j| t43.add(j * t44) as *const u8);
				} else {
					let t45: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t46 = ix_on(live, t45);
					t42 = ld_u32(x34 as *const u8, t46, 1);
				}
				t40 = t42;
			}
			x42 = t40;
			let t47 = splat64(x33 as usize as u64);
			x43 = iac98e9ce7091c25a(l, lid0, live, t47, x40, 1u32);
			let t48 = splat(6u32);
			let t49 = ceq_r(x39, t48);
			let mut t50 = Z2;
			let t51 = live & t49;
			let t52 = live & !t49;
			{
				let t53 = splat(1i32 as u32);
				t50 = bsl_r(t51, t53, t50);
			}
			{
				let t54 = splat((-1i32) as u32);
				t50 = bsl_r(t52, t54, t50);
			}
			x44 = t50;
			let t55 = splat(2u32);
			let t56 = t55 + x37;
			let t57 = ix_on(live, t56);
			let t58 = arg1 as *const u32;
			let mut t59 = Z2;
			let t60 = words2(t57);
			t59 = ldj_u32(|j| t58.add(t60[j] as usize) as *const u8);
			x45 = i81357dfff88ca4fe(l, lid0, live, t0.as_ptr(), t59);
			let t61 = addrs_w(x45, live);
			x47 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = splat(x47);
				let t64 = clt_r(t63, x43);
				t62 = t62 & t64;
				if !any(&t62) { break; }
				let t65 = splat(x47);
				x48 = i2b13f9cbe198b186(l, lid0, t62, t0.as_ptr(), x41, x42, t65);
				let t66 = splat(x47.wrapping_add(1u32));
				let t67 = clt_r(t66, x43);
				let t68 = t62 & t67;
				{
					let t69 = (x47 as u64).wrapping_mul(8u64) as usize / 8;
					x46[t69] = bsl_w(t68, x48, x46[t69]);
				}
				let t70 = splat(0i32 as u32);
				let t71: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x44[r]), vreinterpretq_s32_u32(t70[r]))));
				let t72 = splat(x47.wrapping_add(1u32));
				let t73 = ceq_r(t72, x43);
				let t74 = t71 & t73;
				let t75 = t62 & t74;
				if any(&t75) {
					let t76: R<2>;
					if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t75) {
						let t77 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
						t76 = R(core::array::from_fn(|r| vld1q_u32((t77 as *const u32).add(4 * r))));
					} else {
						let mut t78 = Z2;
						if ((x32.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t75) {
							let t79 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
							let t80 = (8u32.wrapping_mul(4u32) as usize) * 1;
							t78 = ldj_u32(|j| t79.add(j * t80) as *const u8);
						} else {
							let t81: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
							let t82 = ix_on(t75, t81);
							t78 = ld_u32(x34 as *const u8, t82, 1);
						}
						t76 = t78;
					}
					let t83 = t19 - t76;
					let t84 = cat_w(lo(t83), Z2);
					x48 = bsl_w(t75, t84, x48);
				}
				let t85 = bits(&t62);
				if t85.count_ones() <= 2 {
					let t86 = words4(x45);
					let t87 = words2(x38);
					let t88 = words4(x48);
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t87[j], x47, ((t88[8 + j] as u64) << 32 | t88[j] as u64) as i64);
					}
				} else {
					let t90 = splat(x47);
					i7c9459bd73b0d288(l, lid0, t62, x45, x38, t90, x48);
				}
				let t91 = t62 & live;
				let t92 = x47;
				x47 = x47.wrapping_add(1u32);
			}
			ifdeb45ecfaea103e(l, lid0, live, x45, x38, x44);
			if ((x36) != (4u32)) {
				return;
			}
			let t93 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t94 = i3155d5f1660c1e67(l, lid0, live, arg1, x34, t93, 2u32, x35, x36);
			let t95 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t96 = splat(1u32);
			let t97 = x43 - t96;
			let t98: R<2> = R(core::array::from_fn(|r| vshlq_u32(x37[r], vdupq_n_s32((28u32 & 31) as i32))));
			let t99 = x38 + t96;
			let t100 = t98 | t99;
			let t101 = splat64(t95 as usize as u64);
			let t102 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			let t103 = t0.as_ptr();
			let t104 = t94.as_ptr();
			i1e334faa55298fff(l, lid0, live, t103, x33, t104, t101, x37, &mut x46, t97, t102, t100);
			let t105 = splat(0i32 as u32);
			let t106: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x44[r]), vreinterpretq_s32_u32(t105[r]))));
			let mut t107 = Z2;
			let t108 = live & t106;
			let t109 = live & !t106;
			{
				let t110 = splat(3u32);
				t107 = bsl_r(t108, t110, t107);
			}
			{
				let t111 = splat(4u32);
				t107 = bsl_r(t109, t111, t107);
			}
			let t112: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t113 = words2(t112);
			stj_u32(live, t107, |j| (x34 as *mut u8).add(t113[j] as usize * 1));
			let t114: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x44[r]), vreinterpretq_s32_u32(t105[r]))));
			let t115 = live & t114;
			{
				let t116: R<4>;
				let t117 = bits(&t115);
				if t117.count_ones() <= 2 {
					let mut t118 = [0u32; 16];
					let mut t119 = t117;
					while t119 != 0 {
						let j = t119.trailing_zeros() as usize;
						t119 &= t119 - 1;
						let t120 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t121: u64 = t120 as usize as u64;
						t118[j] = t121 as u32;
						t118[8 + j] = (t121 >> 32) as u32;
					}
					t116 = regs4(t118);
				} else {
					let t122 = if229e26828adcf7e(l, lid0, t115, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t116 = splat64(t122 as usize as u64);
				}
				let t123 = splat((x34.wrapping_add(360usize) as *const u32).read_unaligned());
				i85193d83ae7cc128(l, lid0, t115, t116, t123, x37, x45, x38);
			}
		}
	}
}

/// `k0_index_for`.
pub(super) unsafe fn ie8c4148a3aa998d1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = (x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = x1 == 0u32;
	if !t0 {
		t0 = 2u32.wrapping_mul(x3.wrapping_add(x1)) <= x2;
	}
	if t0 {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) > ((16u32).checked_div(2u32).unwrap_or(0))) {
		t1 = 2u32.wrapping_mul(x2);
	} else {
		t1 = 16u32;
	}
	x2 = t1;
	loop {
		if !(2u32.wrapping_mul(x3.wrapping_add(x1)) > x2) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn ie8e3c64f64f3d5a7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 352);
	i1138100ff4ca0f4d(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 352);
	let t5 = tst_r(t4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 352);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 352);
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
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 352);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 352);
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
					let t34 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					let t35: u64 = t34 as u64;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t27 = regs4(t32);
			} else {
				t27 = i70f3ea17705bc53e(l, lid0, t24, t26, x1, x2);
			}
			res = bsl_w(t24, t27, res);
			live = live & !t24;
		}
		if any(&live) {
			let t36 = ix_on(live, t0);
			let t37 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t36, 352);
			let t38 = splat(2u32);
			let t39 = ceq_r(t37, t38);
			let mut t40 = Z4;
			let t41 = live & t39;
			let t42 = live & !t39;
			if any(&t41) {
				let t43 = ix_on(t41, t0);
				let t44 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t43, 352);
				let t45 = ix_on(t41, t0);
				let t46 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t45, 352);
				let t47 = x1 - t46;
				let t48: R<4>;
				let t49 = bits(&t41);
				if t49.count_ones() <= 2 {
					let t50 = words4(t44);
					let t51 = words2(t47);
					let t52 = words2(x2);
					let mut t53 = [0u32; 16];
					let mut t54 = t49;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						let t55 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, t51[j], t52[j]);
						let t56: u64 = t55 as u64;
						t53[j] = t56 as u32;
						t53[8 + j] = (t56 >> 32) as u32;
					}
					t48 = regs4(t53);
				} else {
					t48 = i80d994ca27dbd6c7(l, lid0, t41, t44, t47, x2);
				}
				t40 = bsl_w(t41, t48, t40);
			}
			if any(&t42) {
				let t57 = ix_on(t42, t0);
				let t58 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t57, 352);
				let t59 = ix_on(t42, t0);
				let t60 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t59, 352);
				let t61 = x1 - t60;
				let t62: R<4>;
				let t63 = bits(&t42);
				if t63.count_ones() <= 2 {
					let t64 = words4(t58);
					let t65 = words2(t61);
					let t66 = words2(x2);
					let mut t67 = [0u32; 16];
					let mut t68 = t63;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
						let t70: u64 = t69 as u64;
						t67[j] = t70 as u32;
						t67[8 + j] = (t70 >> 32) as u32;
					}
					t62 = regs4(t67);
				} else {
					t62 = i65892bd76409583f(l, lid0, t42, t58, t61, x2);
				}
				t40 = bsl_w(t42, t62, t40);
			}
			res = bsl_w(live, t40, res);
			live = live & !live;
		}
	}
	res
}

/// `consolidate_ranks_items_n`.
pub(super) unsafe fn ie9045a2cdf6433ce(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6: u32 = ((t2.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t7 = i77d0fa05e70b412e(l, lid0, live, t6, t5);
		let t8 = if17a590662572542(l, lid0, live, t0.as_ptr());
		let t9 = if17a590662572542(l, lid0, live, t0.as_ptr());
		let t10 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t11: u32 = (t8.as_ptr() as *const u32).read_unaligned().wrapping_add((t9.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t10);
		t4 = i77d0fa05e70b412e(l, lid0, live, t7, t11);
	}
	res = t4;
	return res;
}

/// `blooms_n`.
pub(super) unsafe fn ie97465fd132fcc5e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x1 = t0;
	x2 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = x0 + splat64(24u64);
		let t3 = lda_u32(t2, t1);
		let t4 = splat(x2);
		let t5 = clt_r(t4, t3);
		t1 = t1 & t5;
		if !any(&t1) { break; }
		let t6: R<2>;
		let t7 = bits(&t1);
		if t7.count_ones() <= 2 {
			let t8 = words4(x0);
			let mut t9 = [0u32; 8];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ic8b6703c8ebe9a0a(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, x2);
				t9[j] = t11;
			}
			t6 = regs2(t9);
		} else {
			t6 = ie9863a6d6cb49d5e(l, lid0, t1, x0, x2);
		}
		let t12 = splat(16u32);
		let t13 = ceq_r(t6, t12);
		let mut t14 = Z2;
		let t15 = t1 & t13;
		let t16 = t1 & !t13;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			t14 = bsl_r(t16, t0, t14);
		}
		let t18 = x1 + t14;
		x1 = bsl_r(t1, t18, x1);
		let t19 = t1 & live;
		let t20 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `k0_pass_header_items_n`.
#[inline]
pub(super) unsafe fn ie978fcd8e2ebfd5c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `shape_ix_kind`.
#[inline]
pub(super) unsafe fn ie9863a6d6cb49d5e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64);
	res = lda_u32(t0, live);
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn ie9a9dfeca4d97e52(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i8b9fbeadca8e991c(l, lid0, live, x0, x1, x2, x3);
	let t1: u32;
	if ((t0) > (1u32)) {
		t1 = x3.wrapping_add(1u32);
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `text_len`.
pub(super) unsafe fn ie9c8d1cbae7a6b96(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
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
		let t4 = ie62acdb38c0bffa5(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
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

/// `span_len`.
pub(super) unsafe fn ie9d32d32f2cbad6b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	res = lda_u32(t3, live);
	return res;
}

/// `merge_sketch_inner`.
pub(super) unsafe fn ie9fd95a731ad32d4(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = ie27c81ffc5e4013b(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	let t17 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i6d1c72e83d40b0c2(l, lid0, t16.as_ptr(), x39, t19, x35, x30, x31, shared, shared_x28, arg5);
}

/// `sk_clear`.
pub(super) unsafe fn iea1a89895a6ffe6b(l: &Launch, lid0: u32, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
	(x0 as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(0u64);
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(0u8);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		if !(x2 < 256u32) { break; }
		(x0.wrapping_add(336usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(0i32);
		let t1 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `text_unicode`.
pub(super) unsafe fn iea36a17cccf159c5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 24);
	let t6: R<2> = lo(x2);
	let t7 = t5 + cat_w(t6, Z2);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = t3 & t10;
	let t12 = live & t11;
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = x2 + t13;
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = ix_on(t15, t0);
			let t17 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t16, 24);
			let t18 = clt_r(x4, t17);
			let t19 = ix_on(t15, t0);
			let t20 = ld_u64(x0b as *const u8, t19, 24);
			let t21: R<2> = lo(x4);
			let t22 = t20 + cat_w(t21, Z2);
			let t23 = lda_u8(t22, t15);
			let t24 = splat(125i32 as u32);
			let t25 = cne_r(t23, t24);
			let t26 = t18 & t25;
			t15 = t15 & t26;
			if !any(&t15) { break; }
			let t27 = bits(&t15);
			if t27.count_ones() <= 2 {
				let mut t28 = t27;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = words2(x4);
					let mut x4_j: u32 = t29[j];
					loop {
						let mut t30: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t30 {
							t30 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t30 { break; }
						let t31 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t32 = words2(x4);
					t32[j] = x4_j as u32;
					x4 = regs2(t32);
				}
				break;
			}
			let t33 = t15 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 24);
		let t37 = clt_r(x4, t36);
		let mut t38 = Z2;
		let t39 = t12 & t37;
		let t40 = t12 & !t37;
		{
			let t41 = x4 + t13;
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = live & !t11;
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 24);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 24);
		let t47: R<2>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = words4(t44);
			let t50 = words2(x2);
			let t51 = words2(t46);
			let mut t52 = [0u32; 8];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i7931f2f52c8e6078(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = regs2(t52);
		} else {
			t47 = i365c990c4cb435b6(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t55 = splat(4294967295u32);
		let t56 = ceq_r(x4, t55);
		let t57 = t42 & t56;
		{
			res = bsl_r(t57, t55, res);
			live = live & !t57;
		}
	}
	if any(&live) {
		let t58 = ix_on(live, t0);
		let t59 = ld_u64(x0b as *const u8, t58, 24);
		let t60: R<2>;
		let t61 = bits(&live);
		if t61.count_ones() <= 2 {
			let t62 = words4(t59);
			let t63 = words2(x3);
			let t64 = words2(x4);
			let mut t65 = [0u32; 8];
			let mut t66 = t61;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
				t65[j] = t67;
			}
			t60 = regs2(t65);
		} else {
			t60 = i3e28a35b8784092f(l, lid0, live, t59, x3, x4);
		}
		x6 = t60;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t68 = splat(4294967295u32);
		let t69 = ceq_r(x6, t68);
		let t70 = live & t69;
		{
			res = bsl_r(t70, t68, res);
			live = live & !t70;
		}
		if any(&live) {
			let t71 = splat(55296u32);
			let t72 = cge_r(x6, t71);
			let t73 = splat(56320u32);
			let t74 = clt_r(x6, t73);
			let t75 = t72 & t74;
			let t76 = splat(1u32);
			let t77 = x5 + t76;
			let t78 = ix_on(live, t0);
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 24);
			let t80 = clt_r(t77, t79);
			let t81 = t75 & t80;
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 24);
			let t84: R<2> = lo(x5);
			let t85 = t83 + cat_w(t84, Z2);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88 = ceq_r(t86, t87);
			let t89 = t81 & t88;
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 24);
			let t92 = x5 + t76;
			let t93: R<2> = lo(t92);
			let t94 = t91 + cat_w(t93, Z2);
			let t95 = lda_u8(t94, live);
			let t96 = splat(117i32 as u32);
			let t97 = ceq_r(t95, t96);
			let t98 = t89 & t97;
			let t99 = live & t98;
			if any(&t99) {
				let t100 = ix_on(t99, t0);
				let t101 = ld_u64(x0b as *const u8, t100, 24);
				let t102 = splat(2u32);
				let t103 = x5 + t102;
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 24);
				let t106: R<2>;
				let t107 = bits(&t99);
				if t107.count_ones() <= 2 {
					let t108 = words4(t101);
					let t109 = words2(t103);
					let t110 = words2(t105);
					let mut t111 = [0u32; 8];
					let mut t112 = t107;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i7931f2f52c8e6078(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = regs2(t111);
				} else {
					t106 = i365c990c4cb435b6(l, lid0, t99, t101, t103, t105, 4u32);
				}
				x7 = t106;
				let t114 = ceq_r(x7, t68);
				let mut t115 = Z2;
				let t116 = t99 & t114;
				let t117 = t99 & !t114;
				{
					t115 = bsl_r(t116, t68, t115);
				}
				if any(&t117) {
					let t118 = ix_on(t117, t0);
					let t119 = ld_u64(x0b as *const u8, t118, 24);
					let t120 = x5 + t102;
					let t121: R<2>;
					let t122 = bits(&t117);
					if t122.count_ones() <= 2 {
						let t123 = words4(t119);
						let t124 = words2(t120);
						let t125 = words2(x7);
						let mut t126 = [0u32; 8];
						let mut t127 = t122;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], t125[j]);
							t126[j] = t128;
						}
						t121 = regs2(t126);
					} else {
						t121 = i3e28a35b8784092f(l, lid0, t117, t119, t120, x7);
					}
					t115 = bsl_r(t117, t121, t115);
				}
				x8 = t115;
				let t129 = cge_r(x8, t73);
				let t130 = splat(57344u32);
				let t131 = clt_r(x8, t130);
				let t132 = t129 & t131;
				let t133 = t99 & t132;
				if any(&t133) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t133, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t134 = x6 - t71;
					let t135: R<2> = R(core::array::from_fn(|r| vshlq_u32(t134[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t136 = splat(65536u32);
					let t137 = t136 + t135;
					let t138 = x8 - t73;
					let t139 = t137 + t138;
					res = bsl_r(t133, t139, res);
					live = live & !t133;
				}
			}
			if any(&live) {
				let t140: R<2>;
				let t141 = bits(&live);
				if t141.count_ones() <= 2 {
					let t142 = words2(x6);
					let mut t143 = [0u32; 8];
					let mut t144 = t141;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = i7a843731b7f7d17b(l, lid0, splat(u32::MAX), t142[j]);
						t143[j] = if t145 { u32::MAX } else { 0 };
					}
					t140 = regs2(t143);
				} else {
					t140 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t146 = Z2;
				let t147 = live & t140;
				let t148 = live & !t140;
				{
					t146 = bsl_r(t147, x6, t146);
				}
				{
					t146 = bsl_r(t148, t68, t146);
				}
				res = bsl_r(live, t146, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `consolidate_sketch_items_inner`.
pub(super) unsafe fn iea388a80736d4626(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i0f414a7c2a1b770d(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i0f414a7c2a1b770d(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `text_utf8`.
pub(super) unsafe fn iea4ea46c36fcc1b9(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x0) < (128u32)) {
		(x1 as *mut u32).write_unaligned(x0);
		res = 1u32;
		return res;
	}
	if ((x0) < (2048u32)) {
		(x1 as *mut u32).write_unaligned((192u32 | x0.wrapping_shr(6u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(8u32 as u32));
		res = 2u32;
		return res;
	}
	if ((x0) < (65536u32)) {
		(x1 as *mut u32).write_unaligned(((224u32 | x0.wrapping_shr(12u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(16u32 as u32));
		res = 3u32;
		return res;
	}
	(x1 as *mut u32).write_unaligned((((240u32 | x0.wrapping_shr(18u32 as u32)) | (128u32 | (x0.wrapping_shr(12u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(16u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(24u32 as u32));
	res = 4u32;
	return res;
}

/// `stat_max`.
#[inline]
pub(super) unsafe fn iea78971b3326b1b8(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-10))));
	let t1 = splat(1u32);
	let t2 = t0 + t1;
	let t3 = splat(24u32);
	res = t3 * t2;
	return res;
}

/// `atom_is`.
pub(super) unsafe fn iea8438308a680491(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: *const u8) -> R<2> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8789064763663711(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = i85189773dee835a0(l, lid0, t4, x0, t6);
		}
		t2 = bsl_r(t4, t7, t2);
	}
	x4 = t2;
	x5 = i85189773dee835a0(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = id782e752fc29e051(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = bsl_r(t13, t14, x8);
		let t15 = cne_r(t14, t0);
		let t16 = splat(4294967295u32);
		let t17 = cne_r(x8, t16);
		let t18 = t15 & t17;
		t13 = t13 & t18;
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t19 = t13;
		loop {
			let t20 = splat(x9);
			let t21 = clt_r(t20, x8);
			t19 = t19 & t21;
			if !any(&t19) { break; }
			let t22 = cge_r(x4, x5);
			let t23 = splat(x3);
			let t24 = t23 + x4;
			let t25 = ix_on(t19, t24);
			let t26 = ld_u8(a1 as *const u8, t25, 1);
			let t27: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t28 = splat(255u32);
			let t29 = t27 & t28;
			let t30 = cne_r(t26, t29);
			let t31 = t22 | t30;
			let t32 = t31 & t19;
			if any(&t32) {
				let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t19, t33, res);
				live = live & !t19;
			}
			let t34 = t19 & live;
			let t35 = x9;
			x9 = x9.wrapping_add(1u32);
			let t36 = x4;
			x4 = x4 - t34;
			t19 = t19 & live;
		}
		t13 = t13 & live;
	}
	if any(&live) {
		let t37 = ceq_r(x8, t0);
		let t38 = ceq_r(x4, x5);
		let t39 = t37 & t38;
		res = bsl_r(live, t39, res);
		return res;
	}
	res
}

/// `member_kills`.
pub(super) unsafe fn iea949a071a5ba73c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ib5d0e83ece061d1d(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = i41f1cc4cc1655881(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn ieac324e7c38ee1e7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = idbab05c47e20a12b(l, lid0, live, x0, &mut (*x1), x2, x3);
	res = i23aaab161648d3ce(l, lid0, live, x0, &mut (*x1), x2, x3, t0);
	return res;
}

/// `probe_id`.
pub(super) unsafe fn iead50c466dcb0957(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(336u64);
	let t3 = lda_u32(t2, live);
	let t4 = splat(4u32);
	let t5 = t4 * x1;
	let t6 = t3 + t5;
	let t7: R<2> = lo(t6);
	let t8 = t1 + cat_w(t7, Z2);
	res = lda_u32(t8, live);
	return res;
}

/// `gone_rel`.
#[inline]
pub(super) unsafe fn ieae8c45a690e4b58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `wv_adder`.
pub(super) unsafe fn ieaf6e97408467cb1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i3235ebf0dfd9f4aa(l, lid0, live, x0, x1);
	let t1 = splat(24u32);
	let t2 = t0 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x0 + cat_w(t3, Z2);
	x3 = lda_u32(t4, live);
	x4 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = splat(x4);
		let t7 = cle_r(t6, x3);
		t5 = t5 & t7;
		if !any(&t5) { break; }
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words4(x0);
			let t11 = words2(x1);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], x4);
				t12[j] = t14;
			}
			t8 = regs2(t12);
		} else {
			let t15 = splat(x4);
			t8 = i5ad524bd31389b49(l, lid0, t5, x0, x1, t15);
		}
		x5 = t8;
		let t16: R<2>;
		let t17 = bits(&t5);
		if t17.count_ones() <= 2 {
			let t18 = words4(x0);
			let t19 = words2(x5);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			t16 = ic0feac778f5355a9(l, lid0, t5, x0, x5);
		}
		let t23 = ceq_r(t16, x2);
		let t24 = t5 & t23;
		{
			res = bsl_r(t24, x5, res);
			live = live & !t24;
		}
		let t25 = t5 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t5 = t5 & live;
	}
	if any(&live) {
		let t27 = splat(4294967295u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `src_item`.
pub(super) unsafe fn ieb24f410bb980201(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t1, 352);
	let t3 = i8483f4b2d2507d56(l, lid0, live, x0b, x0i, t2);
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = splat(if true { u32::MAX } else { 0 });
		t5 = t5 & t6;
		if !any(&t5) { break; }
		let t7 = iota(0u32);
		let t8 = ix_on(t5, t7);
		let t9 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		let t10 = ix_on(t5, t7);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
		x6 = t9 - t11;
		let t12: R<2>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 8];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t17 = ieecd9ab7ae8a9fe1(l, lid0, splat(u32::MAX), t16);
				t14[j] = t17;
			}
			t12 = regs2(t14);
		} else {
			t12 = idb6fef0efbaffe0b(l, lid0, t5, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t12;
		let t18 = x6 + x7;
		let t19 = clt_r(x1, t18);
		let t20 = ix_on(t5, t0);
		let t21 = ld_u32(x0b.wrapping_add(196u64 as usize) as *const u8, t20, 352);
		let t22 = splat(x5.wrapping_add(1u32));
		let t23 = ceq_r(t22, t21);
		let t24 = t19 | t23;
		let t25 = t5 & t24;
		if any(&t25) {
			let t26 = cge_r(x1, x6);
			(*x3) = bsl_r(t25, t26, *x3);
			let mut t27 = Z2;
			let t28 = t25 & (*x3);
			let t29 = t25 & !(*x3);
			if any(&t28) {
				let t30 = ix_on(t28, t7);
				let t31 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 80);
				let t32 = ix_on(t28, t7);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34: R<2>;
				let t35 = bits(&t28);
				if t35.count_ones() <= 2 {
					let t36 = words4(t33);
					let mut t37 = [0u32; 8];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
						t37[j] = t39;
					}
					t34 = regs2(t37);
				} else {
					t34 = ied1a1717c6a5b3c8(l, lid0, t28, t33);
				}
				let t40 = t34 + x1;
				let t41 = t40 - x6;
				let t42: R<4>;
				let t43 = bits(&t28);
				if t43.count_ones() <= 2 {
					let t44 = words4(t31);
					let t45 = words2(t41);
					let mut t46 = [0u32; 16];
					let mut t47 = t43;
					while t47 != 0 {
						let j = t47.trailing_zeros() as usize;
						t47 &= t47 - 1;
						let t48 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 1u32);
						let t49: u64 = t48 as u64;
						t46[j] = t49 as u32;
						t46[8 + j] = (t49 >> 32) as u32;
					}
					t42 = regs4(t46);
				} else {
					let t50 = splat(1u32);
					t42 = i70f3ea17705bc53e(l, lid0, t28, t31, t41, t50);
				}
				let t51: R<2> = lo(t42);
				t27 = bsl_r(t28, t51, t27);
			}
			if any(&t29) {
				let t52 = ix_on(t29, t7);
				let t53 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t52, 80);
				let t54 = t53 + x1;
				t27 = bsl_r(t29, t54, t27);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t25, t27, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t55 = words2(t25);
			for j in 0..8 { if t55[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t25;
		}
		let t56 = t5 & live;
		if any(&t56) {
			let t57 = x6 + x7;
			x1 = x1 - t57;
			let t58 = ix_on(t56, t7);
			let t59 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t58, 80);
			let t60 = i8483f4b2d2507d56(l, lid0, t56, x0b, x0i, t59);
			let t61 = words2(t56);
			for j in 0..8 { if t61[j] != 0 { core::ptr::copy(((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t62 = t5 & live;
		let t63 = x5;
		x5 = x5.wrapping_add(1u32);
		t5 = t5 & live;
	}
	res
}

