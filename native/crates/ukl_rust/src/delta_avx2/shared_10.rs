//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2aef0eb0a90c4382(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
	if any(&t2) {
		res = Z1;
		return res;
	}
	let t3 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t4 = splat(1u32);
	let t5: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	let t6 = ix_on(live, t3);
	x3 = ld_u8(a1 as *const u8, t6, 1);
	let t7 = splat(92u32);
	let t8: R<1> = R([vcneq_u32(x3[0], t7[0])]);
	let t9: R<1> = R([vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t8[0])]);
	let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
	if any(&t10) {
		let t11 = splat(128u32);
		let t12: R<1> = R([vcltq_u32(x3[0], t11[0])]);
		let mut t13 = Z1;
		let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
		let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
		{
			t13 = R([vbslq_u32(t14[0], t4[0], t13[0])]);
		}
		{
			let t16 = splat(224u32);
			let t17: R<1> = R([vcltq_u32(x3[0], t16[0])]);
			let mut t18 = Z1;
			let t19: R<1> = R([vandq_u32(t15[0], t17[0])]);
			let t20: R<1> = R([vbicq_u32(t15[0], t17[0])]);
			{
				let t21 = splat(2u32);
				t18 = R([vbslq_u32(t19[0], t21[0], t18[0])]);
			}
			{
				let t22 = splat(240u32);
				let t23: R<1> = R([vcltq_u32(x3[0], t22[0])]);
				let mut t24 = Z1;
				let t25: R<1> = R([vandq_u32(t20[0], t23[0])]);
				let t26: R<1> = R([vbicq_u32(t20[0], t23[0])]);
				{
					let t27 = splat(3u32);
					t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
				}
				{
					let t28 = splat(4u32);
					t24 = R([vbslq_u32(t26[0], t28[0], t24[0])]);
				}
				t18 = R([vbslq_u32(t20[0], t24[0], t18[0])]);
			}
			t13 = R([vbslq_u32(t15[0], t18[0], t13[0])]);
		}
		x4 = t13;
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
		x5 = 1u32;
		loop {
			let t29 = splat(x5);
			let t30: R<1> = R([vcltq_u32(t29[0], x4[0])]);
			let t31: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
			let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
			let t33: R<1> = R([vandq_u32(t32[0], live[0])]);
			if !any(&t33) { break; }
			let t34 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
			let t35: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t35[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t36 = ix_on(live, t34);
			let t37 = ld_u8(a1 as *const u8, t36, 1);
			let t38: R<1> = R([vshlq_u32(t37[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
			let t39: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t38[0])]);
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t39[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t40 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		res = x4;
		return res;
	}
	let t41: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
	let t42: R<1> = R([vandq_u32(t41[0], live[0])]);
	if any(&t42) {
		let t43 = if4a548d2324559dc(l, lid0, live, t7, &mut (*x2));
		res = splat(t43);
		return res;
	}
	let t44 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t45: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t45[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	let t46 = ix_on(live, t44);
	x6 = ld_u8(a1 as *const u8, t46, 1);
	let t47 = R([vdupq_n_u32(6)]);
	let t48: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t47[0])]);
	let t49: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t48[0])]);
	let t50: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t49[0])]);
	let t51: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t50[0])]);
	let t52: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t51[0])]);
	let t53: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t52[0])]);
	let t54 = t53;
	't55: {
		let t56: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], Z))]);
		if any(&t56) {
			let t57 = splat(34u32);
			let t58 = if4a548d2324559dc(l, lid0, t56, t57, &mut (*x2));
			let t59 = splat(t58);
			res = R([vbslq_u32(t56[0], t59[0], res[0])]);
			live = R([vbicq_u32(live[0], t56[0])]);
		}
		let t60: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(1)))]);
		if any(&t60) {
			let t61 = if4a548d2324559dc(l, lid0, t60, t7, &mut (*x2));
			let t62 = splat(t61);
			res = R([vbslq_u32(t60[0], t62[0], res[0])]);
			live = R([vbicq_u32(live[0], t60[0])]);
		}
		let t63: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(2)))]);
		if any(&t63) {
			let t64 = splat(10u32);
			let t65 = if4a548d2324559dc(l, lid0, t63, t64, &mut (*x2));
			let t66 = splat(t65);
			res = R([vbslq_u32(t63[0], t66[0], res[0])]);
			live = R([vbicq_u32(live[0], t63[0])]);
		}
		let t67: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(3)))]);
		if any(&t67) {
			let t68 = splat(9u32);
			let t69 = if4a548d2324559dc(l, lid0, t67, t68, &mut (*x2));
			let t70 = splat(t69);
			res = R([vbslq_u32(t67[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], t67[0])]);
		}
		let t71: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(4)))]);
		if any(&t71) {
			let t72 = splat(13u32);
			let t73 = if4a548d2324559dc(l, lid0, t71, t72, &mut (*x2));
			let t74 = splat(t73);
			res = R([vbslq_u32(t71[0], t74[0], res[0])]);
			live = R([vbicq_u32(live[0], t71[0])]);
		}
		let t75: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(5)))]);
		if any(&t75) {
			let t76 = i87b54bbaec926897(l, lid0, t75, x0, &mut (*x1));
			x7 = R([vbslq_u32(t75[0], t76[0], x7[0])]);
			let t77 = splat(4294967295u32);
			let t78: R<1> = R([vceqq_u32(x7[0], t77[0])]);
			let mut t79 = Z1;
			let t80: R<1> = R([vandq_u32(t75[0], t78[0])]);
			let t81: R<1> = R([vbicq_u32(t75[0], t78[0])]);
			{
				t79 = R([vbslq_u32(t80[0], t77[0], t79[0])]);
			}
			if any(&t81) {
				let t82 = if4a548d2324559dc(l, lid0, t81, x7, &mut (*x2));
				let t83 = splat(t82);
				t79 = R([vbslq_u32(t81[0], t83[0], t79[0])]);
			}
			res = R([vbslq_u32(t75[0], t79[0], res[0])]);
			live = R([vbicq_u32(live[0], t75[0])]);
		}
		let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(6)))]);
		if any(&t84) {
			let t85 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
			let t86: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t84[0], t86[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t87 = if4a548d2324559dc(l, lid0, t84, t7, &mut (*x2));
			let t88 = splat(t87);
			res = R([vbslq_u32(t84[0], t88[0], res[0])]);
			live = R([vbicq_u32(live[0], t84[0])]);
		}
	}
	res
}

/// `consolidate_place_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2af165c9e03079c0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 1i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_204);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `wave_join_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b5da51b85d64145(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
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
							let t25 = i9cc9885668548012(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i9cc9885668548012(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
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

/// `wave_gate_lowest_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b62190d6fc53a44(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let mut t0: bool = (x6.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
	if t0 {
		t0 = (x6.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = (x6.wrapping_add(364usize) as *const u32).read_unaligned() == 1u32;
	}
	x7 = t1;
	let mut t2: bool = (x2.wrapping_add(8usize) as *const u32).read_unaligned() == 4u32;
	if t2 {
		t2 = x7;
	}
	let t3: u32;
	if t2 {
		t3 = i95883d5f5c3defea(l, lid0, live, x6);
	} else {
		t3 = 0u32;
	}
	res = t3;
	return res;
}

/// `enc_join`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b669faa02f7207b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) {
	let mut x4 = [[0u8; 88]; 8];
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8, mut x13] = [Z1; 4];
	let [mut x3, mut x9, mut x10, mut x11_0, mut x12_0, mut x11_8, mut x12_8] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x3 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t1, 352);
	let t2 = addrs_w(x3, live);
	let t3 = splat64(9223372036854775807i64 as u64);
	let t4 = iota(0u32);
	let t5 = words1(t4);
	stj_u64(live, t3, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t5[j] as usize * 88));
	let t6 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t7 = words1(t4);
	stj_u64(live, t6, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t7[j] as usize * 88));
	let t8 = ix_on(live, t4);
	let t9 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t8, 88);
	let t10 = words1(t4);
	stj_u64(live, t9, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t10[j] as usize * 88));
	let t11 = i657546445d0f8f16(l, lid0, live);
	let t12 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t12[j] != 0 { core::ptr::copy(t11.as_ptr(), ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
	let t13 = i80c55c8148687ae7(l, lid0, live);
	let t14 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t14[j] != 0 { core::ptr::copy(t13.as_ptr(), ((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
	let t15 = splat64(0u64);
	let t16 = words1(t4);
	stj_u64(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t16[j] as usize * 88));
	let t17 = Z1;
	let t18 = words1(t4);
	stj_u32(live, t17, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t18[j] as usize * 88));
	let t19 = iota(x1i);
	let t20 = ix_on(live, t19);
	let t21 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t20, 32);
	let t22 = words1(t4);
	stj_u32(live, t21, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *mut u8).add(t22[j] as usize * 88));
	x5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x6 = 0u32;
	let mut t23 = live;
	loop {
		let t24 = ix_on(t23, t19);
		let t25 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t24, 32);
		let t26 = splat(x6.wrapping_mul(128u32));
		let t27: R<1> = R([vcltq_u32(t26[0], t25[0])]);
		t23 = R([vandq_u32(t23[0], t27[0])]);
		if !any(&t23) { break; }
		let t28 = ix_on(t23, t19);
		let t29 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t28, 32);
		let t30 = ix_on(t23, t19);
		let t31 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t30, 32);
		let t32 = splat(x6);
		let t33: R<1> = R([vmulq_u32(t32[0], t31[0])]);
		x7 = R([vaddq_u32(t29[0], t33[0])]);
		let t34 = ix_on(t23, t19);
		let t35 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t34, 32);
		let t36 = splat(x6.wrapping_mul(128u32));
		let t37: R<1> = R([vsubq_u32(t35[0], t36[0])]);
		let t38: R<1>;
		let t39 = bits(&t23);
		if t39.count_ones() <= 2 {
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t37);
			let mut t41 = [0u32; 8];
			let mut t42 = t39;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), 128u32, t40[j]);
				t41[j] = t43;
			}
			t38 = core::mem::transmute::<[u32; 8], R<1>>(t41);
		} else {
			let t44 = splat(128u32);
			t38 = i64966da535ac2d9c(l, lid0, t23, t44, t37);
		}
		x8 = t38;
		let t45: R<1> = R([x7[0]]);
		let t46 = x3 + cat_w(t45, Z1);
		x9 = lda_u64(t46, t23);
		let t47 = splat(8u32);
		let t48: R<1> = R([vaddq_u32(x7[0], t47[0])]);
		let t49: R<1> = R([t48[0]]);
		let t50 = x3 + cat_w(t49, Z1);
		x10 = lda_u64(t50, t23);
		let t51 = splat(16u32);
		let t52: R<1> = R([vaddq_u32(x7[0], t51[0])]);
		let t53: R<1> = R([t52[0]]);
		let t54 = x3 + cat_w(t53, Z1);
		x11_0 = lda_u64(t54, t23);
		let t55 = splat(24u32);
		let t56: R<1> = R([vaddq_u32(x7[0], t55[0])]);
		let t57: R<1> = R([t56[0]]);
		let t58 = x3 + cat_w(t57, Z1);
		x11_8 = lda_u64(t58, t23);
		let t59 = splat(32u32);
		let t60: R<1> = R([vaddq_u32(x7[0], t59[0])]);
		let t61: R<1> = R([t60[0]]);
		let t62 = x3 + cat_w(t61, Z1);
		x12_0 = lda_u64(t62, t23);
		let t63 = splat(40u32);
		let t64: R<1> = R([vaddq_u32(x7[0], t63[0])]);
		let t65: R<1> = R([t64[0]]);
		let t66 = x3 + cat_w(t65, Z1);
		x12_8 = lda_u64(t66, t23);
		let t67 = splat(56u32);
		let t68: R<1> = R([vaddq_u32(x7[0], t67[0])]);
		let t69: R<1> = R([t68[0]]);
		let t70 = x3 + cat_w(t69, Z1);
		x13 = lda_u32(t70, t23);
		let t71 = ix_on(t23, t4);
		let t72 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t71, 88);
		let t73 = splat(48u32);
		let t74: R<1> = R([vaddq_u32(x7[0], t73[0])]);
		let t75: R<1> = R([t74[0]]);
		let t76 = x3 + cat_w(t75, Z1);
		sta_u64(t76, t23, t72);
		let t77 = ix_on(t23, t4);
		let t78 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t77, 88);
		let t79 = splat(60u32);
		let t80: R<1> = R([vaddq_u32(x7[0], t79[0])]);
		let t81: R<1> = R([t80[0]]);
		let t82 = x3 + cat_w(t81, Z1);
		sta_u32(t82, t23, t78);
		let t83 = ix_on(t23, t4);
		let t84 = ld_u64((x4.as_mut_ptr() as *const u8) as *const u8, t83, 88);
		let t85 = lt64s(x9, t84);
		let mut t86 = Z2;
		let t87: R<1> = R([vandq_u32(t23[0], t85[0])]);
		let t88: R<1> = R([vbicq_u32(t23[0], t85[0])]);
		{
			t86 = R(core::array::from_fn(|r| vbslq_u32(t87[0], x9[r], t86[r])));
		}
		if any(&t88) {
			let t89 = ix_on(t88, t4);
			let t90 = ld_u64((x4.as_mut_ptr() as *const u8) as *const u8, t89, 88);
			t86 = R(core::array::from_fn(|r| vbslq_u32(t88[0], t90[r], t86[r])));
		}
		let t91 = words1(t4);
		stj_u64(t23, t86, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t91[j] as usize * 88));
		let t92 = ix_on(t23, t4);
		let t93 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t92, 88);
		let t94 = lt64s(t93, x10);
		let mut t95 = Z2;
		let t96: R<1> = R([vandq_u32(t23[0], t94[0])]);
		let t97: R<1> = R([vbicq_u32(t23[0], t94[0])]);
		{
			t95 = R(core::array::from_fn(|r| vbslq_u32(t96[0], x10[r], t95[r])));
		}
		if any(&t97) {
			let t98 = ix_on(t97, t4);
			let t99 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t98, 88);
			t95 = R(core::array::from_fn(|r| vbslq_u32(t97[0], t99[r], t95[r])));
		}
		let t100 = words1(t4);
		stj_u64(t23, t95, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t100[j] as usize * 88));
		let t101 = ix_on(t23, t4);
		let t102 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t101, 88);
		let t103 = lt64s(t102, x9);
		let mut t104 = Z2;
		let t105: R<1> = R([vandq_u32(t23[0], t103[0])]);
		let t106: R<1> = R([vbicq_u32(t23[0], t103[0])]);
		{
			t104 = R(core::array::from_fn(|r| vbslq_u32(t105[0], x9[r], t104[r])));
		}
		if any(&t106) {
			let t107 = ix_on(t106, t4);
			let t108 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t107, 88);
			t104 = R(core::array::from_fn(|r| vbslq_u32(t106[0], t108[r], t104[r])));
		}
		let t109 = words1(t4);
		stj_u64(t23, t104, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t109[j] as usize * 88));
		let mut t110 = [[0u8; 16]; 8];
		let t111 = core::mem::transmute::<R<2>, [u32; 16]>(x11_0);
		let t112 = core::mem::transmute::<R<2>, [u32; 16]>(x11_8);
		for j in 0..8 { (t110[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t111[8 + j] as u64) << 32 | t111[j] as u64); (t110[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t112[8 + j] as u64) << 32 | t112[j] as u64) as i64); }
		let t113 = i20286234fd402273(l, lid0, t23, (x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize), 0u32, t110.as_ptr() as *const u8, 0u32);
		let t114 = core::mem::transmute::<R<1>, [u32; 8]>(t23);
		for j in 0..8 { if t114[j] != 0 { core::ptr::copy(((t113.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)), ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
		let mut t115 = [[0u8; 16]; 8];
		let t116 = core::mem::transmute::<R<2>, [u32; 16]>(x12_0);
		let t117 = core::mem::transmute::<R<2>, [u32; 16]>(x12_8);
		for j in 0..8 { (t115[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t116[8 + j] as u64) << 32 | t116[j] as u64); (t115[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t117[8 + j] as u64) << 32 | t117[j] as u64) as i64); }
		let t118 = i022b08e9e2b9742c(l, lid0, t23, (x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize), 0u32, t115.as_ptr() as *const u8, 0u32);
		let t119 = core::mem::transmute::<R<1>, [u32; 8]>(t23);
		for j in 0..8 { if t119[j] != 0 { core::ptr::copy(((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)), ((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
		let t120 = ix_on(t23, t4);
		let t121 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t120, 88);
		let t122 = splat(65535u32);
		let t123: R<1> = R([vandq_u32(x13[0], t122[0])]);
		let t124: R<1> = R([vaddq_u32(t121[0], t123[0])]);
		let t125 = words1(t4);
		stj_u32(t23, t124, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t125[j] as usize * 88));
		let t126 = ix_on(t23, t4);
		let t127 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t126, 88);
		let t128 = x10 - x9;
		let t129: R<1>;
		let t130 = bits(&t23);
		if t130.count_ones() <= 2 {
			let t131 = core::mem::transmute::<R<2>, [u32; 16]>(t128);
			let mut t132 = [0u32; 8];
			let mut t133 = t130;
			while t133 != 0 {
				let j = t133.trailing_zeros() as usize;
				t133 &= t133 - 1;
				let t134 = i60fc57ab1b385695(l, lid0, splat(u32::MAX), (t131[8 + j] as u64) << 32 | t131[j] as u64);
				t132[j] = t134;
			}
			t129 = core::mem::transmute::<[u32; 8], R<1>>(t132);
		} else {
			t129 = id25c9971eb252216(l, lid0, t23, t128);
		}
		let t135: R<1> = R([x8[0]]);
		let t136: R<1> = R([t129[0]]);
		let t137 = cat_w(t135, Z1) * cat_w(t136, Z1);
		let t138 = t127 + t137;
		let t139 = words1(t4);
		stj_u64(t23, t138, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t139[j] as usize * 88));
		let t140: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
		let t141: R<1> = R([vcneq_u32(t140[0], t17[0])]);
		let t142: R<1> = R([vorrq_u32(x5[0], t141[0])]);
		x5 = R([vbslq_u32(t23[0], t142[0], x5[0])]);
		let t143: R<1> = R([vandq_u32(t23[0], live[0])]);
		let t144 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t145 = ix_on(live, t19);
	let t146 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t145, 32);
	let t147: R<1> = R([vceqq_u32(t146[0], t17[0])]);
	let mut t148 = Z2;
	let t149: R<1> = R([vandq_u32(live[0], t147[0])]);
	let t150: R<1> = R([vbicq_u32(live[0], t147[0])]);
	{
		let t151 = splat64(0i64 as u64);
		t148 = R(core::array::from_fn(|r| vbslq_u32(t149[0], t151[r], t148[r])));
	}
	if any(&t150) {
		let t152 = i67f919bc67d3b07b(l, lid0, t150, x0b, x0i, x1b, x1i, t17);
		t148 = R(core::array::from_fn(|r| vbslq_u32(t150[0], t152[r], t148[r])));
	}
	let t153 = words1(t4);
	stj_u64(live, t148, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t153[j] as usize * 88));
	let t154 = ix_on(live, t19);
	let t155 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t154, 32);
	let t156: R<1> = R([vceqq_u32(t155[0], t17[0])]);
	let mut t157 = Z2;
	let t158: R<1> = R([vandq_u32(live[0], t156[0])]);
	let t159: R<1> = R([vbicq_u32(live[0], t156[0])]);
	{
		let t160 = splat64(0i64 as u64);
		t157 = R(core::array::from_fn(|r| vbslq_u32(t158[0], t160[r], t157[r])));
	}
	if any(&t159) {
		let t161 = ix_on(t159, t4);
		let t162 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t161, 88);
		let t163 = ix_on(t159, t19);
		let t164 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t163, 32);
		let t165 = splat(1u32);
		let t166: R<1> = R([vsubq_u32(t164[0], t165[0])]);
		let t167 = i67f919bc67d3b07b(l, lid0, t159, x0b, x0i, x1b, x1i, t166);
		let t168 = ix_on(t159, t19);
		let t169 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t168, 32);
		let t170: R<2>;
		let t171 = bits(&t159);
		if t171.count_ones() <= 2 {
			let t172 = core::mem::transmute::<R<2>, [u32; 16]>(t162);
			let t173 = core::mem::transmute::<R<2>, [u32; 16]>(t167);
			let t174 = core::mem::transmute::<R<1>, [u32; 8]>(t169);
			let mut t175 = [0u32; 16];
			let mut t176 = t171;
			while t176 != 0 {
				let j = t176.trailing_zeros() as usize;
				t176 &= t176 - 1;
				let t177 = i477b64830f37bf10(l, lid0, splat(u32::MAX), ((t172[8 + j] as u64) << 32 | t172[j] as u64) as i64, ((t173[8 + j] as u64) << 32 | t173[j] as u64) as i64, t174[j]);
				let t178: u64 = t177 as u64;
				t175[j] = t178 as u32;
				t175[8 + j] = (t178 >> 32) as u32;
			}
			t170 = core::mem::transmute::<[u32; 16], R<2>>(t175);
		} else {
			t170 = i8173a8c2b63de0e2(l, lid0, t159, t162, t167, t169);
		}
		t157 = R(core::array::from_fn(|r| vbslq_u32(t159[0], t170[r], t157[r])));
	}
	let t179 = words1(t4);
	stj_u64(live, t157, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t179[j] as usize * 88));
	let t180 = ix_on(live, t4);
	let t181 = ld_u64((x4.as_mut_ptr() as *const u8) as *const u8, t180, 88);
	let t182: R<1> = R([x2[0]]);
	let t183 = x3 + cat_w(t182, Z1);
	sta_u64(t183, live, t181);
	let t184 = ix_on(live, t4);
	let t185 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t184, 88);
	let t186 = splat(8u32);
	let t187: R<1> = R([vaddq_u32(x2[0], t186[0])]);
	let t188: R<1> = R([t187[0]]);
	let t189 = x3 + cat_w(t188, Z1);
	sta_u64(t189, live, t185);
	let t190 = ix_on(live, t4);
	let t191 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t190, 88);
	let t192 = splat(16u32);
	let t193: R<1> = R([vaddq_u32(x2[0], t192[0])]);
	let t194: R<1> = R([t193[0]]);
	let t195 = x3 + cat_w(t194, Z1);
	sta_u64(t195, live, t191);
	let t196 = ix_on(live, t4);
	let t197 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t196, 88);
	let t198 = splat(24u32);
	let t199: R<1> = R([vaddq_u32(x2[0], t198[0])]);
	let t200: R<1> = R([t199[0]]);
	let t201 = x3 + cat_w(t200, Z1);
	sta_u64(t201, live, t197);
	let t202 = ix_on(live, t4);
	let t203 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t202, 88);
	let t204 = splat(32u32);
	let t205: R<1> = R([vaddq_u32(x2[0], t204[0])]);
	let t206: R<1> = R([t205[0]]);
	let t207 = x3 + cat_w(t206, Z1);
	sta_u64(t207, live, t203);
	let t208 = ix_on(live, t4);
	let t209 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize).wrapping_add(8u64 as usize) as *const u8, t208, 88);
	let t210 = splat(40u32);
	let t211: R<1> = R([vaddq_u32(x2[0], t210[0])]);
	let t212: R<1> = R([t211[0]]);
	let t213 = x3 + cat_w(t212, Z1);
	sta_u64(t213, live, t209);
	let t214 = ix_on(live, t4);
	let t215 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t214, 88);
	let t216 = splat(48u32);
	let t217: R<1> = R([vaddq_u32(x2[0], t216[0])]);
	let t218: R<1> = R([t217[0]]);
	let t219 = x3 + cat_w(t218, Z1);
	sta_u64(t219, live, t215);
	let t220 = ix_on(live, t4);
	let t221 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t220, 88);
	let t222 = splat(56u32);
	let t223: R<1> = R([vaddq_u32(x2[0], t222[0])]);
	let t224: R<1> = R([t223[0]]);
	let t225 = x3 + cat_w(t224, Z1);
	sta_u32(t225, live, t221);
	let t226 = ix_on(live, t4);
	let t227 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *const u8, t226, 88);
	let t228 = splat(60u32);
	let t229: R<1> = R([vaddq_u32(x2[0], t228[0])]);
	let t230: R<1> = R([t229[0]]);
	let t231 = x3 + cat_w(t230, Z1);
	sta_u32(t231, live, t227);
	let t232 = ix_on(live, t4);
	let t233 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t232, 88);
	let t234 = splat(64u32);
	let t235: R<1> = R([vaddq_u32(x2[0], t234[0])]);
	let t236: R<1> = R([t235[0]]);
	let t237 = x3 + cat_w(t236, Z1);
	sta_u64(t237, live, t233);
	let t238 = ix_on(live, t4);
	let t239 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t238, 88);
	let t240 = splat(72u32);
	let t241: R<1> = R([vaddq_u32(x2[0], t240[0])]);
	let t242: R<1> = R([t241[0]]);
	let t243 = x3 + cat_w(t242, Z1);
	sta_u64(t243, live, t239);
	let t244 = ix_on(live, t4);
	let t245 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t244, 88);
	let t246 = splat(80u32);
	let t247: R<1> = R([vaddq_u32(x2[0], t246[0])]);
	let t248: R<1> = R([t247[0]]);
	let t249 = x3 + cat_w(t248, Z1);
	sta_u64(t249, live, t245);
	let mut t250 = Z1;
	let t251: R<1> = R([vandq_u32(live[0], x5[0])]);
	let t252: R<1> = R([vbicq_u32(live[0], x5[0])]);
	{
		let t253 = splat(1u32);
		t250 = R([vbslq_u32(t251[0], t253[0], t250[0])]);
	}
	{
		t250 = R([vbslq_u32(t252[0], t17[0], t250[0])]);
	}
	let t254 = splat(88u32);
	let t255: R<1> = R([vaddq_u32(x2[0], t254[0])]);
	let t256: R<1> = R([t255[0]]);
	let t257 = x3 + cat_w(t256, Z1);
	sta_u32(t257, live, t250);
}

/// `wave_semi_write_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b724b3310b36735(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `order_passes_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b7452a8daffc41e(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: *const u8 = core::ptr::null();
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
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i343b31b92c7b376a(l, lid0, live, t0.as_ptr(), arg1, arg2);
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ibb116806632ad0f2(l, lid0, live, t12.as_ptr());
		let t14 = i5251d5b53e91f8ab(l, lid0, live, t12.as_ptr());
		idee86a27dbc0e319(l, lid0, live, t12.as_ptr(), x34, (t12.as_ptr().wrapping_add(128usize) as *const u32).read_unaligned(), x34, t13, t14, (t12.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x32);
	}
}

/// `merge_xpasses_more`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bbf983c6479bc4c(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i841aecc0a15585cd(l, lid0, splat(u32::MAX), x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = idd89a2e4db34e5d8(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = idd89a2e4db34e5d8(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t7 = ibb398414e703c345(l, lid0, splat(u32::MAX), t2.as_ptr());
	let t8: u32 = (t5.as_ptr() as *const u32).read_unaligned().wrapping_add((t6.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t7);
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t8);
	let mut t9: bool = x9;
	if !t9 {
		t9 = x10;
	}
	res = t9;
	return res;
}

/// `wave_semi_count_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bd7fce4ae1c4a5d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `consolidate_ranges_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c0fa45510d8f77f(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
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
							let t25 = i41c4d40cb86b5704(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i41c4d40cb86b5704(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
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

/// `wave_semi_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c29d696ce36800f(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let [mut x35, mut x37] = [Z1; 2];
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
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = idaeb36ce825586b0(l, lid0, live, x33, t12, x34, x32, (arg2 as *const u32).read_unaligned(), 3u32);
		let t13 = splat(4294967295u32);
		let t14: R<1> = R([vceqq_u32(x35[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t16 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = i556270d6317fc0ac(l, lid0, live, arg1, t16, t17, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t19 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t23 = splat64(0u64);
			let t24 = Z1;
			x37 = ie2bcc577c6cb018a(l, lid0, live, t0.as_ptr(), x33, t19, t20, t21, t22, t18.as_ptr(), x34, x32, x35, 3u32, t23, t24);
			let t25 = splat(805306368u32);
			let t26: R<1> = R([vorrq_u32(t25[0], x37[0])]);
			let t27 = splat64(x34 as usize as u64);
			let t28 = splat(3u32);
			let t29 = i5eb6b67aede8ef98(l, lid0, live, t27, t1, t28);
			let t30 = words1(t29);
			stj_u32(live, t26, |j| (x34 as *mut u8).add(t30[j] as usize * 1));
		}
	}
}

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c473966dc57ad45(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 24);
		let t15: R<1> = R([vceqzq_u32(t14[0])]);
		let t16 = splat(92u32);
		let t17: R<1> = R([vcneq_u32(x3[0], t16[0])]);
		let t18: R<1> = R([vorrq_u32(t15[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21: R<1> = R([vcltq_u32(x3[0], t20[0])]);
			let mut t22 = Z1;
			let t23: R<1> = R([vandq_u32(t19[0], t21[0])]);
			let t24: R<1> = R([vbicq_u32(t19[0], t21[0])]);
			{
				t22 = R([vbslq_u32(t23[0], t9[0], t22[0])]);
			}
			{
				let t25 = splat(224u32);
				let t26: R<1> = R([vcltq_u32(x3[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(t24[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(t24[0], t26[0])]);
				{
					let t30 = splat(2u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					let t31 = splat(240u32);
					let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						let t36 = splat(3u32);
						t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
					}
					{
						let t37 = splat(4u32);
						t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
					}
					t27 = R([vbslq_u32(t29[0], t33[0], t27[0])]);
				}
				t22 = R([vbslq_u32(t24[0], t27[0], t22[0])]);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40: R<1> = R([vcltq_u32(t39[0], x4[0])]);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 24);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 24);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t48: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t48[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t49: R<1> = R([t47[0]]);
				let t50 = t46 + cat_w(t49, Z1);
				let t51 = lda_u8(t50, t38);
				let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t53: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t52[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t53[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t54: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 24);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 24);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t64: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t64[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t65: R<1> = R([t63[0]]);
				let t66 = t62 + cat_w(t65, Z1);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6)]);
				let t68: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[0])]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t72[0])]);
				let t74 = t73;
				't75: {
					let t76: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], Z))]);
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i7d881ea48724f194(l, lid0, t76, t77, &mut (*x2));
						res = R([vbslq_u32(t76[0], t78[0], res[0])]);
						live = R([vbicq_u32(live[0], t76[0])]);
					}
					let t79: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(1)))]);
					if any(&t79) {
						let t80 = i7d881ea48724f194(l, lid0, t79, t16, &mut (*x2));
						res = R([vbslq_u32(t79[0], t80[0], res[0])]);
						live = R([vbicq_u32(live[0], t79[0])]);
					}
					let t81: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(2)))]);
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i7d881ea48724f194(l, lid0, t81, t82, &mut (*x2));
						res = R([vbslq_u32(t81[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t81[0])]);
					}
					let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(3)))]);
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i7d881ea48724f194(l, lid0, t84, t85, &mut (*x2));
						res = R([vbslq_u32(t84[0], t86[0], res[0])]);
						live = R([vbicq_u32(live[0], t84[0])]);
					}
					let t87: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(4)))]);
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i7d881ea48724f194(l, lid0, t87, t88, &mut (*x2));
						res = R([vbslq_u32(t87[0], t89[0], res[0])]);
						live = R([vbicq_u32(live[0], t87[0])]);
					}
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(5)))]);
					if any(&t90) {
						let t91 = i3b303a0a6ca2ab1d(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t90[0], t91[0], x7[0])]);
						let t92 = splat(4294967295u32);
						let t93: R<1> = R([vceqq_u32(x7[0], t92[0])]);
						let mut t94 = Z1;
						let t95: R<1> = R([vandq_u32(t90[0], t93[0])]);
						let t96: R<1> = R([vbicq_u32(t90[0], t93[0])]);
						{
							t94 = R([vbslq_u32(t95[0], t92[0], t94[0])]);
						}
						if any(&t96) {
							let t97 = i7d881ea48724f194(l, lid0, t96, x7, &mut (*x2));
							t94 = R([vbslq_u32(t96[0], t97[0], t94[0])]);
						}
						res = R([vbslq_u32(t90[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(6)))]);
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t100: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t98[0], t100[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t101 = i7d881ea48724f194(l, lid0, t98, t16, &mut (*x2));
						res = R([vbslq_u32(t98[0], t101[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
				}
			}
		}
	}
	res
}

/// `layer_entry`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c591d154bbbacce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, a0, 112u32, 8u32);
	res = a0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(120u32) as u64) as usize);
	return res;
}

/// `fx_runs`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c7db2cdd5a0dede(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> *const u8 {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0: u32 = (a0.wrapping_add((a1.wrapping_add(x2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	res = i3263a9b19f7c8ac8(l, lid0, live, x0, t0);
	return res;
}

/// `clif_f17_side`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c7fe93312eff8a4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: u32, x4: R<1>) -> R<1> {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12] = [Z1; 8];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (24u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1 = splat(8u32.wrapping_mul(x3));
	x5 = R([vaddq_u32((*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut R<1>)).0[0], t1[0])]);
	let t2 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x6 = R([t2[0]]);
	let t3 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x7 = R([t3[0]]);
	x8 = R([vshlq_u32(x4[0], vdupq_n_s32(-10))]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vmulq_u32(t4[0], x8[0])]);
	let t6 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x6)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x9 = R([t6[0]]);
	let t7: R<1> = R([vmulq_u32(t4[0], x8[0])]);
	let t8: R<1> = R([vaddq_u32(t7[0], t4[0])]);
	let t9 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x6)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t8)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x10 = R([t9[0]]);
	x11 = x10;
	let mut t10 = live;
	loop {
		let t11: R<1> = R([vcltq_u32(x9[0], x10[0])]);
		t10 = R([vandq_u32(t10[0], t11[0])]);
		if !any(&t10) { break; }
		let t12: R<1> = R([vaddq_u32(x9[0], x10[0])]);
		x12 = R([vshlq_u32(t12[0], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))]);
		let t13 = splat(8u32);
		let t14: R<1> = R([vmulq_u32(t13[0], x12[0])]);
		let t15 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t10)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x7)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t14)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
		let t16: R<1> = R([t15[0]]);
		let t17: R<1> = R([vcltq_u32(t16[0], x4[0])]);
		let t18: R<1> = R([vandq_u32(t10[0], t17[0])]);
		{
			let t19 = splat(1u32);
			let t20: R<1> = R([vaddq_u32(x12[0], t19[0])]);
			x9 = R([vbslq_u32(t18[0], t20[0], x9[0])]);
		}
		let t21: R<1> = R([vbicq_u32(t10[0], t17[0])]);
		{
			x10 = R([vbslq_u32(t21[0], x12[0], x10[0])]);
		}
	}
	let t22: R<1> = R([vcltq_u32(x9[0], x11[0])]);
	let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
	let mut t24: R<1> = t22;
	if any(&t23) {
		let t25 = splat(8u32);
		let t26: R<1> = R([vmulq_u32(t25[0], x9[0])]);
		let t27 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t23)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x7)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t26)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
		let t28: R<1> = R([t27[0]]);
		let t29: R<1> = R([vceqq_u32(t28[0], x4[0])]);
		t24 = R([vbslq_u32(t23[0], t29[0], t24[0])]);
	}
	let t30: R<1> = R([vandq_u32(live[0], t24[0])]);
	if any(&t30) {
		let t31 = splat(8u32);
		let t32: R<1> = R([vmulq_u32(t31[0], x9[0])]);
		let t33: R<1> = R([vaddq_u32(t32[0], t4[0])]);
		let t34 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t30)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x7)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t33)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
		let t35: R<1> = R([t34[0]]);
		res = R([vbslq_u32(t30[0], t35[0], res[0])]);
		live = R([vbicq_u32(live[0], t30[0])]);
	}
	if any(&live) {
		let t36 = Z1;
		res = R([vbslq_u32(live[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ic_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cab3e7538638aa3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x11, mut x15] = [Z1; 8];
	let [mut x5, mut x9, mut x10, mut x12, mut x13, mut x14, mut x16, mut x17] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(4u64);
	x3 = lda_u32(t1, live);
	let t2 = x0 + splat64(12u64);
	x4 = lda_u32(t2, live);
	let t3 = x0 + splat64(24u64);
	x5 = lda_u64(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], x5[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7 = splat(1u32);
		let t8: R<1> = R([vceqq_u32(x2[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
		if any(&t9) {
			let t10: R<2>;
			let t11 = bits(&t9);
			if t11.count_ones() <= 2 {
				let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t13 = [0u32; 16];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8);
					let t16: u64 = t15 as usize as u64;
					t13[j] = t16 as u32;
					t13[8 + j] = (t16 >> 32) as u32;
				}
				t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
			} else {
				t10 = iebac7ddb61a85bb8(l, lid0, t9, x0);
			}
			let t17: R<1> = R([x1[0]]);
			let t18: R<1> = R([x3[0]]);
			let t19 = cat_w(t17, Z1) * cat_w(t18, Z1);
			let t20: R<2>;
			let t21 = bits(&t9);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t23 = [0u32; 16];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t22[j]);
					let t26: u64 = t25;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t20 = core::mem::transmute::<[u32; 16], R<2>>(t23);
			} else {
				t20 = i5ea57dfc800e1234(l, lid0, t9, x3);
			}
			let t27: R<2>;
			let t28 = bits(&t9);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 16]>(t10);
				let t30 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
				let t31 = core::mem::transmute::<R<2>, [u32; 16]>(t20);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, (t30[8 + j] as u64) << 32 | t30[j] as u64, (t31[8 + j] as u64) << 32 | t31[j] as u64);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t27 = core::mem::transmute::<[u32; 16], R<2>>(t32);
			} else {
				t27 = i800022d4b7c7e079(l, lid0, t9, t10, t19, t20);
			}
			let t36 = x5 + t27;
			res = R(core::array::from_fn(|r| vbslq_u32(t9[0], t36[r], res[r])));
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		if any(&live) {
			let t37 = splat(2u32);
			let t38: R<1> = R([vceqq_u32(x2[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
			if any(&t39) {
				x6 = t4;
				let t40 = x0 + splat64(16u64);
				x7 = lda_u32(t40, t39);
				let mut t41 = t39;
				loop {
					let t42: R<1> = R([vsubq_u32(x7[0], x6[0])]);
					let t43: R<1> = R([vcgtq_u32(t42[0], t7[0])]);
					t41 = R([vandq_u32(t41[0], t43[0])]);
					if !any(&t41) { break; }
					let t44: R<1> = R([vaddq_u32(x6[0], x7[0])]);
					x8 = R([vshlq_u32(t44[0], vdupq_n_s32(-1))]);
					let t45: R<1>;
					let t46 = bits(&t41);
					if t46.count_ones() <= 2 {
						let t47 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
						let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
						let mut t49 = [0u32; 8];
						let mut t50 = t46;
						while t50 != 0 {
							let j = t50.trailing_zeros() as usize;
							t50 &= t50 - 1;
							let t51 = i17b04bd68410dd2f(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j]);
							t49[j] = t51;
						}
						t45 = core::mem::transmute::<[u32; 8], R<1>>(t49);
					} else {
						t45 = i8975444dc3212fe9(l, lid0, t41, x0, x8);
					}
					let t52: R<1> = R([vcleq_u32(t45[0], x1[0])]);
					let t53: R<1> = R([vandq_u32(t41[0], t52[0])]);
					{
						x6 = R([vbslq_u32(t53[0], x8[0], x6[0])]);
					}
					let t54: R<1> = R([vbicq_u32(t41[0], t52[0])]);
					{
						x7 = R([vbslq_u32(t54[0], x8[0], x7[0])]);
					}
				}
				let t55: R<2>;
				let t56 = bits(&t39);
				if t56.count_ones() <= 2 {
					let t57 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let mut t58 = [0u32; 16];
					let mut t59 = t56;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8);
						let t61: u64 = t60 as usize as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t55 = core::mem::transmute::<[u32; 16], R<2>>(t58);
				} else {
					t55 = iebac7ddb61a85bb8(l, lid0, t39, x0);
				}
				let t62: R<1> = R([x6[0]]);
				let t63: R<1> = R([x3[0]]);
				let t64 = cat_w(t62, Z1) * cat_w(t63, Z1);
				let t65: R<2>;
				let t66 = bits(&t39);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut t68 = [0u32; 16];
					let mut t69 = t66;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t67[j]);
						let t71: u64 = t70;
						t68[j] = t71 as u32;
						t68[8 + j] = (t71 >> 32) as u32;
					}
					t65 = core::mem::transmute::<[u32; 16], R<2>>(t68);
				} else {
					t65 = i5ea57dfc800e1234(l, lid0, t39, x3);
				}
				let t72: R<2>;
				let t73 = bits(&t39);
				if t73.count_ones() <= 2 {
					let t74 = core::mem::transmute::<R<2>, [u32; 16]>(t55);
					let t75 = core::mem::transmute::<R<2>, [u32; 16]>(t64);
					let t76 = core::mem::transmute::<R<2>, [u32; 16]>(t65);
					let mut t77 = [0u32; 16];
					let mut t78 = t73;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, (t75[8 + j] as u64) << 32 | t75[j] as u64, (t76[8 + j] as u64) << 32 | t76[j] as u64);
						let t80: u64 = t79;
						t77[j] = t80 as u32;
						t77[8 + j] = (t80 >> 32) as u32;
					}
					t72 = core::mem::transmute::<[u32; 16], R<2>>(t77);
				} else {
					t72 = i800022d4b7c7e079(l, lid0, t39, t55, t64, t65);
				}
				let t81 = x5 + t72;
				res = R(core::array::from_fn(|r| vbslq_u32(t39[0], t81[r], res[r])));
				live = R([vbicq_u32(live[0], t39[0])]);
			}
			if any(&live) {
				let t82 = splat(3u32);
				let t83: R<1> = R([vceqq_u32(x2[0], t82[0])]);
				let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
				if any(&t84) {
					let t85: R<1> = R([vceqq_u32(x3[0], t4[0])]);
					let mut t86 = Z2;
					let t87: R<1> = R([vandq_u32(t84[0], t85[0])]);
					let t88: R<1> = R([vbicq_u32(t84[0], t85[0])]);
					{
						let t89 = splat64(0u64);
						t86 = R(core::array::from_fn(|r| vbslq_u32(t87[0], t89[r], t86[r])));
					}
					if any(&t88) {
						let t90: R<2>;
						let t91 = bits(&t88);
						if t91.count_ones() <= 2 {
							let t92 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
							let mut t93 = [0u32; 16];
							let mut t94 = t91;
							while t94 != 0 {
								let j = t94.trailing_zeros() as usize;
								t94 &= t94 - 1;
								let t95 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8);
								let t96: u64 = t95 as usize as u64;
								t93[j] = t96 as u32;
								t93[8 + j] = (t96 >> 32) as u32;
							}
							t90 = core::mem::transmute::<[u32; 16], R<2>>(t93);
						} else {
							t90 = iebac7ddb61a85bb8(l, lid0, t88, x0);
						}
						let t97: R<1> = R([x1[0]]);
						let t98: R<1> = R([x3[0]]);
						let t99 = cat_w(t97, Z1) * cat_w(t98, Z1);
						let t100: R<2>;
						let t101 = bits(&t88);
						if t101.count_ones() <= 2 {
							let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
							let mut t103 = [0u32; 16];
							let mut t104 = t101;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t102[j]);
								let t106: u64 = t105;
								t103[j] = t106 as u32;
								t103[8 + j] = (t106 >> 32) as u32;
							}
							t100 = core::mem::transmute::<[u32; 16], R<2>>(t103);
						} else {
							t100 = i5ea57dfc800e1234(l, lid0, t88, x3);
						}
						let t107: R<2>;
						let t108 = bits(&t88);
						if t108.count_ones() <= 2 {
							let t109 = core::mem::transmute::<R<2>, [u32; 16]>(t90);
							let t110 = core::mem::transmute::<R<2>, [u32; 16]>(t99);
							let t111 = core::mem::transmute::<R<2>, [u32; 16]>(t100);
							let mut t112 = [0u32; 16];
							let mut t113 = t108;
							while t113 != 0 {
								let j = t113.trailing_zeros() as usize;
								t113 &= t113 - 1;
								let t114 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, (t110[8 + j] as u64) << 32 | t110[j] as u64, (t111[8 + j] as u64) << 32 | t111[j] as u64);
								let t115: u64 = t114;
								t112[j] = t115 as u32;
								t112[8 + j] = (t115 >> 32) as u32;
							}
							t107 = core::mem::transmute::<[u32; 16], R<2>>(t112);
						} else {
							t107 = i800022d4b7c7e079(l, lid0, t88, t90, t99, t100);
						}
						t86 = R(core::array::from_fn(|r| vbslq_u32(t88[0], t107[r], t86[r])));
					}
					x9 = t86;
					let t116 = x0 + splat64(32u64);
					let t117 = lda_u64(t116, t84);
					let t118: R<2>;
					let t119 = bits(&t84);
					if t119.count_ones() <= 2 {
						let t120 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let t121 = core::mem::transmute::<R<2>, [u32; 16]>(t117);
						let mut t122 = [0u32; 16];
						let mut t123 = t119;
						while t123 != 0 {
							let j = t123.trailing_zeros() as usize;
							t123 &= t123 - 1;
							let t124 = ib8e16e74bc527b71(l, lid0, splat(u32::MAX), t120[j], ((t121[8 + j] as u64) << 32 | t121[j] as u64) as i64);
							let t125: u64 = t124 as u64;
							t122[j] = t125 as u32;
							t122[8 + j] = (t125 >> 32) as u32;
						}
						t118 = core::mem::transmute::<[u32; 16], R<2>>(t122);
					} else {
						t118 = ic6522407b9f492f1(l, lid0, t84, x1, t117);
					}
					let t126 = x5 + t118;
					let t127 = x0 + splat64(40u64);
					let t128 = lda_u64(t127, t84);
					let t129 = t126 + t128;
					let t130 = t129 + x9;
					res = R(core::array::from_fn(|r| vbslq_u32(t84[0], t130[r], res[r])));
					live = R([vbicq_u32(live[0], t84[0])]);
				}
				if any(&live) {
					let t131 = splat(4u32);
					let t132: R<1> = R([vceqq_u32(x2[0], t131[0])]);
					let t133: R<1> = R([vandq_u32(live[0], t132[0])]);
					if any(&t133) {
						let t134: R<2>;
						let t135 = bits(&t133);
						if t135.count_ones() <= 2 {
							let t136 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
							let mut t137 = [0u32; 16];
							let mut t138 = t135;
							while t138 != 0 {
								let j = t138.trailing_zeros() as usize;
								t138 &= t138 - 1;
								let t139 = ibe3b12774145c74b(l, lid0, splat(u32::MAX), ((t136[8 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8);
								let t140: u64 = t139 as usize as u64;
								t137[j] = t140 as u32;
								t137[8 + j] = (t140 >> 32) as u32;
							}
							t134 = core::mem::transmute::<[u32; 16], R<2>>(t137);
						} else {
							t134 = ibb3056cac68f2731(l, lid0, t133, x0);
						}
						x10 = t134;
						let t141 = addrs_w(x10, t133);
						x11 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
						let t142 = x0 + splat64(16u64);
						let t143 = lda_u32(t142, t133);
						let t144: R<2>;
						let t145 = bits(&t133);
						if t145.count_ones() <= 2 {
							let t146 = core::mem::transmute::<R<1>, [u32; 8]>(t143);
							let t147 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
							let mut t148 = [0u32; 16];
							let mut t149 = t145;
							while t149 != 0 {
								let j = t149.trailing_zeros() as usize;
								t149 &= t149 - 1;
								let t150 = i0923fb02808295b1(l, lid0, splat(u32::MAX), (t146[j] as usize).wrapping_mul(1) as u64, t147[j]);
								let t151: u64 = t150;
								t148[j] = t151 as u32;
								t148[8 + j] = (t151 >> 32) as u32;
							}
							t144 = core::mem::transmute::<[u32; 16], R<2>>(t148);
						} else {
							let t152 = cat_w(lo(t143), Z1);
							t144 = if6dd6dcdac8c3b8a(l, lid0, t133, t152, x3);
						}
						x12 = t144 * splat64(64u64);
						let t153: R<1> = R([x11[0]]);
						let t154: R<1> = R([x3[0]]);
						let t155 = cat_w(t153, Z1) * cat_w(t154, Z1);
						let t156: R<2>;
						let t157 = bits(&t133);
						if t157.count_ones() <= 2 {
							let t158 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
							let mut t159 = [0u32; 16];
							let mut t160 = t157;
							while t160 != 0 {
								let j = t160.trailing_zeros() as usize;
								t160 &= t160 - 1;
								let t161 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t158[j]);
								let t162: u64 = t161;
								t159[j] = t162 as u32;
								t159[8 + j] = (t162 >> 32) as u32;
							}
							t156 = core::mem::transmute::<[u32; 16], R<2>>(t159);
						} else {
							t156 = i5ea57dfc800e1234(l, lid0, t133, x3);
						}
						let t163: R<2>;
						let t164 = bits(&t133);
						if t164.count_ones() <= 2 {
							let t165 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t166 = core::mem::transmute::<R<2>, [u32; 16]>(t155);
							let t167 = core::mem::transmute::<R<2>, [u32; 16]>(t156);
							let mut t168 = [0u32; 16];
							let mut t169 = t164;
							while t169 != 0 {
								let j = t169.trailing_zeros() as usize;
								t169 &= t169 - 1;
								let t170 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t165[8 + j] as u64) << 32 | t165[j] as u64) as usize as *const u8, (t166[8 + j] as u64) << 32 | t166[j] as u64, (t167[8 + j] as u64) << 32 | t167[j] as u64);
								let t171: u64 = t170;
								t168[j] = t171 as u32;
								t168[8 + j] = (t171 >> 32) as u32;
							}
							t163 = core::mem::transmute::<[u32; 16], R<2>>(t168);
						} else {
							t163 = i800022d4b7c7e079(l, lid0, t133, x10, t155, t156);
						}
						x13 = t163;
						let t172: R<1> = R([x11[0]]);
						let t173: R<1> = R([x4[0]]);
						let t174 = cat_w(t172, Z1) * cat_w(t173, Z1);
						let t175 = x12 + t174;
						let t176: R<2>;
						let t177 = bits(&t133);
						if t177.count_ones() <= 2 {
							let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let mut t179 = [0u32; 16];
							let mut t180 = t177;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t178[j]);
								let t182: u64 = t181;
								t179[j] = t182 as u32;
								t179[8 + j] = (t182 >> 32) as u32;
							}
							t176 = core::mem::transmute::<[u32; 16], R<2>>(t179);
						} else {
							t176 = i5ea57dfc800e1234(l, lid0, t133, x4);
						}
						let t183: R<2>;
						let t184 = bits(&t133);
						if t184.count_ones() <= 2 {
							let t185 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t186 = core::mem::transmute::<R<2>, [u32; 16]>(t175);
							let t187 = core::mem::transmute::<R<2>, [u32; 16]>(t176);
							let mut t188 = [0u32; 16];
							let mut t189 = t184;
							while t189 != 0 {
								let j = t189.trailing_zeros() as usize;
								t189 &= t189 - 1;
								let t190 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t185[8 + j] as u64) << 32 | t185[j] as u64) as usize as *const u8, (t186[8 + j] as u64) << 32 | t186[j] as u64, (t187[8 + j] as u64) << 32 | t187[j] as u64);
								let t191: u64 = t190;
								t188[j] = t191 as u32;
								t188[8 + j] = (t191 >> 32) as u32;
							}
							t183 = core::mem::transmute::<[u32; 16], R<2>>(t188);
						} else {
							t183 = i800022d4b7c7e079(l, lid0, t133, x10, t175, t176);
						}
						x14 = t183;
						let t192 = splat(127u32);
						x15 = R([vandq_u32(x14[0], t192[0])]);
						let t193: R<2>;
						let t194 = bits(&t133);
						if t194.count_ones() <= 2 {
							let t195 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
							let mut t196 = [0u32; 16];
							let mut t197 = t194;
							while t197 != 0 {
								let j = t197.trailing_zeros() as usize;
								t197 &= t197 - 1;
								let t198 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t195[8 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8);
								let t199: u64 = t198 as usize as u64;
								t196[j] = t199 as u32;
								t196[8 + j] = (t199 >> 32) as u32;
							}
							t193 = core::mem::transmute::<[u32; 16], R<2>>(t196);
						} else {
							t193 = iebac7ddb61a85bb8(l, lid0, t133, x0);
						}
						let t200 = shr64(x14, 7u64 as u32);
						let t201: R<1> = R([vandq_u32(x1[0], t192[0])]);
						let t202: R<1> = R([t201[0]]);
						let t203: R<1> = R([x15[0]]);
						let t204 = cat_w(t202, Z1) * cat_w(t203, Z1);
						let t205 = t200 + t204;
						let t206: R<2>;
						let t207 = bits(&t133);
						if t207.count_ones() <= 2 {
							let t208 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
							let mut t209 = [0u32; 16];
							let mut t210 = t207;
							while t210 != 0 {
								let j = t210.trailing_zeros() as usize;
								t210 &= t210 - 1;
								let t211 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t208[j]);
								let t212: u64 = t211;
								t209[j] = t212 as u32;
								t209[8 + j] = (t212 >> 32) as u32;
							}
							t206 = core::mem::transmute::<[u32; 16], R<2>>(t209);
						} else {
							t206 = i5ea57dfc800e1234(l, lid0, t133, x15);
						}
						let t213: R<2>;
						let t214 = bits(&t133);
						if t214.count_ones() <= 2 {
							let t215 = core::mem::transmute::<R<2>, [u32; 16]>(t193);
							let t216 = core::mem::transmute::<R<2>, [u32; 16]>(t205);
							let t217 = core::mem::transmute::<R<2>, [u32; 16]>(t206);
							let mut t218 = [0u32; 16];
							let mut t219 = t214;
							while t219 != 0 {
								let j = t219.trailing_zeros() as usize;
								t219 &= t219 - 1;
								let t220 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t215[8 + j] as u64) << 32 | t215[j] as u64) as usize as *const u8, (t216[8 + j] as u64) << 32 | t216[j] as u64, (t217[8 + j] as u64) << 32 | t217[j] as u64);
								let t221: u64 = t220;
								t218[j] = t221 as u32;
								t218[8 + j] = (t221 >> 32) as u32;
							}
							t213 = core::mem::transmute::<[u32; 16], R<2>>(t218);
						} else {
							t213 = i800022d4b7c7e079(l, lid0, t133, t193, t205, t206);
						}
						x16 = t213;
						let t222 = x5 + x13;
						let t223 = t222 + x16;
						res = R(core::array::from_fn(|r| vbslq_u32(t133[0], t223[r], res[r])));
						live = R([vbicq_u32(live[0], t133[0])]);
					}
					if any(&live) {
						let t224: R<2>;
						let t225 = bits(&live);
						if t225.count_ones() <= 2 {
							let t226 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
							let mut t227 = [0u32; 16];
							let mut t228 = t225;
							while t228 != 0 {
								let j = t228.trailing_zeros() as usize;
								t228 &= t228 - 1;
								let t229 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t226[8 + j] as u64) << 32 | t226[j] as u64) as usize as *const u8);
								let t230: u64 = t229 as usize as u64;
								t227[j] = t230 as u32;
								t227[8 + j] = (t230 >> 32) as u32;
							}
							t224 = core::mem::transmute::<[u32; 16], R<2>>(t227);
						} else {
							t224 = iebac7ddb61a85bb8(l, lid0, live, x0);
						}
						let t231: R<1> = R([x1[0]]);
						let t232: R<1> = R([x4[0]]);
						let t233 = cat_w(t231, Z1) * cat_w(t232, Z1);
						let t234: R<2>;
						let t235 = bits(&live);
						if t235.count_ones() <= 2 {
							let t236 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let mut t237 = [0u32; 16];
							let mut t238 = t235;
							while t238 != 0 {
								let j = t238.trailing_zeros() as usize;
								t238 &= t238 - 1;
								let t239 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t236[j]);
								let t240: u64 = t239;
								t237[j] = t240 as u32;
								t237[8 + j] = (t240 >> 32) as u32;
							}
							t234 = core::mem::transmute::<[u32; 16], R<2>>(t237);
						} else {
							t234 = i5ea57dfc800e1234(l, lid0, live, x4);
						}
						let t241: R<2>;
						let t242 = bits(&live);
						if t242.count_ones() <= 2 {
							let t243 = core::mem::transmute::<R<2>, [u32; 16]>(t224);
							let t244 = core::mem::transmute::<R<2>, [u32; 16]>(t233);
							let t245 = core::mem::transmute::<R<2>, [u32; 16]>(t234);
							let mut t246 = [0u32; 16];
							let mut t247 = t242;
							while t247 != 0 {
								let j = t247.trailing_zeros() as usize;
								t247 &= t247 - 1;
								let t248 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t243[8 + j] as u64) << 32 | t243[j] as u64) as usize as *const u8, (t244[8 + j] as u64) << 32 | t244[j] as u64, (t245[8 + j] as u64) << 32 | t245[j] as u64);
								let t249: u64 = t248;
								t246[j] = t249 as u32;
								t246[8 + j] = (t249 >> 32) as u32;
							}
							t241 = core::mem::transmute::<[u32; 16], R<2>>(t246);
						} else {
							t241 = i800022d4b7c7e079(l, lid0, live, t224, t233, t234);
						}
						x17 = t241;
						let t250: R<2>;
						let t251 = bits(&live);
						if t251.count_ones() <= 2 {
							let t252 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
							let mut t253 = [0u32; 16];
							let mut t254 = t251;
							while t254 != 0 {
								let j = t254.trailing_zeros() as usize;
								t254 &= t254 - 1;
								let t255 = ibe3b12774145c74b(l, lid0, splat(u32::MAX), ((t252[8 + j] as u64) << 32 | t252[j] as u64) as usize as *const u8);
								let t256: u64 = t255 as usize as u64;
								t253[j] = t256 as u32;
								t253[8 + j] = (t256 >> 32) as u32;
							}
							t250 = core::mem::transmute::<[u32; 16], R<2>>(t253);
						} else {
							t250 = ibb3056cac68f2731(l, lid0, live, x0);
						}
						let t257: R<1> = R([x3[0]]);
						let t258 = x17 * cat_w(t257, Z1);
						let t259: R<2>;
						let t260 = bits(&live);
						if t260.count_ones() <= 2 {
							let t261 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
							let mut t262 = [0u32; 16];
							let mut t263 = t260;
							while t263 != 0 {
								let j = t263.trailing_zeros() as usize;
								t263 &= t263 - 1;
								let t264 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t261[j]);
								let t265: u64 = t264;
								t262[j] = t265 as u32;
								t262[8 + j] = (t265 >> 32) as u32;
							}
							t259 = core::mem::transmute::<[u32; 16], R<2>>(t262);
						} else {
							t259 = i5ea57dfc800e1234(l, lid0, live, x3);
						}
						let t266: R<2>;
						let t267 = bits(&live);
						if t267.count_ones() <= 2 {
							let t268 = core::mem::transmute::<R<2>, [u32; 16]>(t250);
							let t269 = core::mem::transmute::<R<2>, [u32; 16]>(t258);
							let t270 = core::mem::transmute::<R<2>, [u32; 16]>(t259);
							let mut t271 = [0u32; 16];
							let mut t272 = t267;
							while t272 != 0 {
								let j = t272.trailing_zeros() as usize;
								t272 &= t272 - 1;
								let t273 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t268[8 + j] as u64) << 32 | t268[j] as u64) as usize as *const u8, (t269[8 + j] as u64) << 32 | t269[j] as u64, (t270[8 + j] as u64) << 32 | t270[j] as u64);
								let t274: u64 = t273;
								t271[j] = t274 as u32;
								t271[8 + j] = (t274 >> 32) as u32;
							}
							t266 = core::mem::transmute::<[u32; 16], R<2>>(t271);
						} else {
							t266 = i800022d4b7c7e079(l, lid0, live, t250, t258, t259);
						}
						let t275 = x5 + t266;
						res = R(core::array::from_fn(|r| vbslq_u32(live[0], t275[r], res[r])));
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `text_ascii`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ce81107d99e1347(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: u32) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	x4 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x2)))));
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3: R<1> = R([vcltq_u32(x5[0], x4[0])]);
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4: R<1> = R([x5[0]]);
		let t5 = x0 + cat_w(t4, Z1);
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8: R<1> = R([vcgeq_u32(t6[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t8[0], t2[0])]);
		if any(&t9) {
			let t10 = splat(4294967295u32);
			res = R([vbslq_u32(t2[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t2[0])]);
		}
		let t11: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t12 = splat(1u32);
		let t13: R<1> = R([vaddq_u32(x5[0], t12[0])]);
		let t14 = x5;
		x5 = t13;
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x4[0], res[0])]);
		return res;
	}
	res
}

/// `delta_runs_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d39d3493fc836ce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = i6d83eb77cf3ec40b(l, lid0, live, 1032u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0: u32;
		if (((((x0.wrapping_add((((376u32).wrapping_add(x4)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
			t0 = 8u32;
		} else {
			t0 = 4u32;
		}
		x3 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add((t0 as u64).wrapping_mul(x2)));
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t2 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x2)));
	x3 = i6d83eb77cf3ec40b(l, lid0, live, t2.wrapping_add(4u64.wrapping_mul(x2)));
	x5 = i146fdf561b41165f(l, lid0, live, x2);
	let t3 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x5)));
	x3 = i6d83eb77cf3ec40b(l, lid0, live, t3.wrapping_add(4u64.wrapping_mul(x5)));
	x6 = 0u32;
	loop {
		if !(x6 < x1) { break; }
		let t4 = i67207689baed5b99(l, lid0, live, x0, x6);
		if t4 {
			let t5 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x5)));
			x3 = i6d83eb77cf3ec40b(l, lid0, live, t5.wrapping_add(4u64.wrapping_mul(x2)));
		}
		let t6 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x3;
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d4d1bab780a93b3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 352);
	i3e3235967d463520(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 352);
	let t5: R<1> = R([vtstq_u32(t4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 352);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 352);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 16], R<2>>(t17);
		} else {
			t12 = ida10d64194e4ab8c(l, lid0, t6, t8, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 352);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 352);
			let t27: R<2>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 16]>(t26);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					let t35: u64 = t34 as u64;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t27 = core::mem::transmute::<[u32; 16], R<2>>(t32);
			} else {
				t27 = i5f3bdfadb926e537(l, lid0, t24, t26, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t27[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t36 = ix_on(live, t0);
			let t37 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t36, 352);
			let t38 = splat(2u32);
			let t39: R<1> = R([vceqq_u32(t37[0], t38[0])]);
			let mut t40 = Z2;
			let t41: R<1> = R([vandq_u32(live[0], t39[0])]);
			let t42: R<1> = R([vbicq_u32(live[0], t39[0])]);
			if any(&t41) {
				let t43 = ix_on(t41, t0);
				let t44 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t43, 352);
				let t45 = ix_on(t41, t0);
				let t46 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t45, 352);
				let t47: R<1> = R([vsubq_u32(x1[0], t46[0])]);
				let t48: R<2>;
				let t49 = bits(&t41);
				if t49.count_ones() <= 2 {
					let t50 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
					let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
					let t52 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t53 = [0u32; 16];
					let mut t54 = t49;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						let t55 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, t51[j], t52[j]);
						let t56: u64 = t55 as u64;
						t53[j] = t56 as u32;
						t53[8 + j] = (t56 >> 32) as u32;
					}
					t48 = core::mem::transmute::<[u32; 16], R<2>>(t53);
				} else {
					t48 = i22e1dc45614ecf98(l, lid0, t41, t44, t47, x2);
				}
				t40 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t48[r], t40[r])));
			}
			if any(&t42) {
				let t57 = ix_on(t42, t0);
				let t58 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t57, 352);
				let t59 = ix_on(t42, t0);
				let t60 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t59, 352);
				let t61: R<1> = R([vsubq_u32(x1[0], t60[0])]);
				let t62: R<2>;
				let t63 = bits(&t42);
				if t63.count_ones() <= 2 {
					let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t58);
					let t65 = core::mem::transmute::<R<1>, [u32; 8]>(t61);
					let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t67 = [0u32; 16];
					let mut t68 = t63;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
						let t70: u64 = t69 as u64;
						t67[j] = t70 as u32;
						t67[8 + j] = (t70 >> 32) as u32;
					}
					t62 = core::mem::transmute::<[u32; 16], R<2>>(t67);
				} else {
					t62 = i87ee83fcd475e0d9(l, lid0, t42, t58, t61, x2);
				}
				t40 = R(core::array::from_fn(|r| vbslq_u32(t42[0], t62[r], t40[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t40[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_f17_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d5a0ddb69daaaa8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i63ed8832dd160369(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(*((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 1) as *mut R<1>))))));
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d6301b76fd7f2b1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = iefa20c4423c68bef(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8: R<1> = R([vcgeq_u32(x2[0], x4_44[0])]);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10: R<1> = R([vcltq_u32(x2[0], x4_48[0])]);
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t9[0], t10[0])]);
			let t13: R<1> = R([vbicq_u32(t9[0], t10[0])]);
			{
				t11 = R([vbslq_u32(t12[0], x3[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
			}
			res = R([vbslq_u32(t9[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			x3 = x4_52;
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_passes_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2db1b69d711d171c(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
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
							let t25 = i298c6c0e0da46d99(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i298c6c0e0da46d99(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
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

/// `sk_hash`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dcb77793f8ac41e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_bloom_hash(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)))));
	return res;
}

/// `ic_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e9b44fd035b876b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `rr_counted`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ed67d2d22053cbd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iaf06b1955351c079(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i8756c6ce6d86c79e(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			t4 = i8756c6ce6d86c79e(l, lid0, t2, x0, x1);
		}
		let t9 = splat(51u32);
		let t10: R<1> = R([vcltq_u32(t4[0], t9[0])]);
		t3 = R([vbslq_u32(t2[0], t10[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `st_view`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2eefbc2c77567abc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32;
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f1354ab2cfe5233(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 80);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8 = splat64(0i64 as u64);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t5[r])));
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 80);
		let t11 = i883bff4aeaa58933(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `ch_single`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f46a30204957e2b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(180usize) as *const u32).read_unaligned();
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
	let t1 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x10 = i815d2541ed14d357(l, lid0, live, x0, x2, x3, t1, t0, t0);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x10[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		x7 = ibe0425f2631d71c8(l, lid0, t2, x0, x10);
		x8 = i37da0f39837951a2(l, lid0, t2, x0, x10);
		x5 = 0i32 != 0;
		let t6 = splat(a0);
		let t7 = splat(4u32);
		let t8 = ic1a56cf9cc48f4da(l, lid0, t2, x0, t6, x10, t7);
		let t9: R<2>;
		let t10 = bits(&t2);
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
			let t15 = i33c18fc931fb820f(l, lid0, t2, x1, 23u32);
			t9 = splat64(t15 as u64);
		}
		let t16 = eq64(t8, t9);
		let t17: R<1> = R([vandq_u32(t2[0], t16[0])]);
		if any(&t17) {
			t5 = R([vorrq_u32(t5[0], t17[0])]);
		}
		let t18: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t18) {
			let t19 = splat(5u32);
			let t20 = ic1a56cf9cc48f4da(l, lid0, t18, x0, t6, x10, t19);
			let t21 = i880e8f0894358d2a(l, lid0, t18, x0, x2, x3, x7, x8);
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
				t22 = i21085499b6ed55be(l, lid0, t18, x1, t20, t21);
			}
			let t29: R<1> = R([vceqq_u32(t22[0], t3[0])]);
			let t30: R<1> = R([vandq_u32(t18[0], t29[0])]);
			{
				let t31 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t30[0], t31[0], res[0])]);
				live = R([vbicq_u32(live[0], t30[0])]);
			}
			let t32: R<1> = R([vbicq_u32(vandq_u32(t18[0], live[0]), t5[0])]);
			if any(&t32) {
				let t33 = Z1;
				x11 = icfb1efb1c5c51427(l, lid0, t32, x0, x2, x3, x7, x8, t33);
				let t34: R<1> = R([vceqq_u32(x11[0], t3[0])]);
				let t35: R<1> = R([vandq_u32(t32[0], t34[0])]);
				{
					let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t35[0], t36[0], res[0])]);
					live = R([vbicq_u32(live[0], t35[0])]);
				}
				let t37: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t5[0])]);
				if any(&t37) {
					let t38 = cat_w(lo(x11), Z1);
					let t39 = i995e20939b5c3c3c(l, lid0, t37, x0, x2, t38, &mut x12);
					let t40 = splat(1u32);
					let t41: R<1> = R([vcneq_u32(t39[0], t40[0])]);
					let t42: R<1> = R([vandq_u32(t37[0], t41[0])]);
					{
						let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t42[0], t43[0], res[0])]);
						live = R([vbicq_u32(live[0], t42[0])]);
					}
					let t44: R<1> = R([vbicq_u32(vandq_u32(t37[0], live[0]), t5[0])]);
					if any(&t44) {
						let t45 = ne64(x9, x12);
						let t46: R<1> = R([vandq_u32(x6[0], t45[0])]);
						let t47: R<1> = R([vandq_u32(t44[0], t46[0])]);
						{
							let t48 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = R([vbslq_u32(t47[0], t48[0], res[0])]);
							live = R([vbicq_u32(live[0], t47[0])]);
						}
						let t49: R<1> = R([vbicq_u32(vandq_u32(t44[0], live[0]), t5[0])]);
						if any(&t49) {
							let t50 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x4 = R([vbslq_u32(t49[0], t50[0], x4[0])]);
							let t51 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x6 = R([vbslq_u32(t49[0], t51[0], x6[0])]);
							x9 = R(core::array::from_fn(|r| vbslq_u32(t49[0], x12[r], x9[r])));
						}
					}
				}
			}
		}
		let t52: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t53 = splat(if x5 { u32::MAX } else { 0 });
		let t54 = i815d2541ed14d357(l, lid0, t52, x0, x2, x3, t53, x7, x8);
		x10 = R([vbslq_u32(t52[0], t54[0], x10[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x4[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_register`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f6b5b8a9d68cfaf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u8 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u8 = 0;
	if !any(&live) { return res; }
	x2 = 32u32;
	't0: loop {
		if !(x2 > 0u32) { break; }
		if (((x0.wrapping_add(51536usize).wrapping_add(((((((x1).wrapping_mul(32u32)).wrapping_add(x2)).wrapping_sub(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) > (0u32)) {
			res = x2 as u8;
			return res;
		}
		let t1 = x2;
		x2 = x2.wrapping_sub(1u32);
	}
	res = 0u8;
	return res;
}

/// `parts_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f8ba3661375c634(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `docs_of_docs_of_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fabe0533ea1cbe1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `span_set`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fda202160dbcb07(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>, x4: u32) {
	let mut x5 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!x4.wrapping_sub(1u32));
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	x5 = cat_w(lo(t1), Z1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x3[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = splat(0i32 as u32);
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	{
		let t8: R<1> = R([x2[0]]);
		let t9 = cat_w(t8, Z1) - x5;
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat(t10 as u32);
		let t12 = splat((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[1]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		for j in 0..8 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: R<1> = R([vld1q_u32(t13xl.as_ptr().add(0))]);
		let t15: R<1> = R([vld1q_u32(t13xh.as_ptr().add(0))]);
		let t16 = cat_w(t14, t15);
		let t17: R<1> = R([t16[0]]);
		t4 = R([vbslq_u32(t6[0], t17[0], t4[0])]);
	}
	let t18 = words1(x1);
	stj_u32(live, t4, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
	let t19 = splat(4u32);
	let t20: R<1> = R([vaddq_u32(x1[0], t19[0])]);
	let t21 = words1(t20);
	stj_u32(live, x3, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
}

/// `rr_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i302ad46e54c61af9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i092f1bf7bb3c0580(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1);
	let t1 = splat(4u32);
	let t2: R<1> = R([vmulq_u32(t1[0], t0[0])]);
	let t3 = splat(336u32);
	let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
	let t5 = ix_on(live, t4);
	res = ld_u32((x0.wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t5, 1);
	return res;
}

/// `layer_kills_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30d6acc8b2717d64(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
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
	{
		let t7 = Z1;
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t8, 80);
		let t10: R<1>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ie017ed5be37861dc(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t10 = i668d16a14ac304b0(l, lid0, t6, t9);
		}
		let t16 = ix_on(t6, t0);
		let t17 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t16, 80);
		let t18: R<1>;
		let t19 = bits(&t6);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(t17);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			t18 = i802454d4e888592b(l, lid0, t6, t17);
		}
		let t24: R<1> = R([vsubq_u32(t10[0], t18[0])]);
		t4 = R([vbslq_u32(t6[0], t24[0], t4[0])]);
	}
	res = t4;
	return res;
}

