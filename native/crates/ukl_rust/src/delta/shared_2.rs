//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_passes_more`.
pub(super) unsafe fn i1976ccc21b26a796(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6_36 = Z2;
	let [mut x8, mut x7_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = iec7ee5e1367fbc14(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `text_next`.
pub(super) unsafe fn i1a4b3ee8b4ce57d1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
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
						let t91 = iad53180332cbf79f(l, lid0, t90, x0b, x0i, &mut (*x1));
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

/// `drop_part`.
pub(super) unsafe fn i1ae062e95b67cde6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: R<4>, x3: R<4>, x4: R<2>, x5: i32) -> R<2> {
	let mut x6: [R<2>; 65] = [Z2; 65];
	let mut x7: [R<2>; 65] = [Z2; 65];
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x10_0, mut x10_4] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x8 = Z2;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		let t0 = i6ff1ea9299682dd3(l, lid0, live, x0b.wrapping_add((x9 as u64).wrapping_mul(64u64) as usize), x0i, x2);
		let t1 = iota(0u32);
		let t2 = ix_on(live, t1);
		x10_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 8);
		let t3 = ix_on(live, t1);
		x10_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 8);
		let t4 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t4] = bsl_r(live, x10_0, x6[t4]);
		let t5 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x7[t5] = bsl_r(live, x10_4, x7[t5]);
		let t6 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = t7 & t8;
		if !any(&t7) { break; }
		let mut t9 = Z2;
		let t10 = splat(4294967295u32);
		x11 = t10;
		x12 = 0u32;
		loop {
			if !(x12 < x1) { break; }
			let t11 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t13 = clt_r(x6[t11], x7[t12]);
			let t14 = t7 & t13;
			let mut t15: R<2> = t13;
			if any(&t14) {
				let t16 = ceq_r(x11, t10);
				let t17 = t14 & !t16;
				let mut t18: R<2> = t16;
				if any(&t17) {
					let t19 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
					let t20 = iota(x0i);
					let t21: R<2> = R(core::array::from_fn(|r| vmulq_u32(t20[r], vdupq_n_u32(4160))));
					let t22: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t20[r], vdupq_n_u32(4160))));
					let t23 = cat_w(lo(t21), lo(t22));
					let t24 = splat64(x0b as usize as u64) + t23;
					let t25 = cat_w(lo(t24), hi(t24));
					let t26: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r])));
					let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r])));
					let t28 = cat_w(t26, t27);
					let t29 = t25 + t28;
					let t30: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
					let t31: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
					let t32 = cat_w(t30, t31);
					let t33: [u32; 8] = words2(t17);
					let t34: [u32; 8] = core::array::from_fn(|j| if t33[j] != 0 { let e = words2(lo(t32))[j] / 4; assert!(e < 65); e } else { 0 });
					let t35 = regs2(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t34[j] as usize * 8 + j)));
					let t36 = ida835d5b0b8d287c(l, lid0, t17, x0b.wrapping_add((x12 as u64).wrapping_mul(64u64) as usize), x0i, x6[t19], t29, t35);
					t18 = bsl_r(t17, t36, t18);
				}
				t15 = bsl_r(t14, t18, t15);
			}
			let t37 = t7 & t15;
			{
				let t38 = splat(x12);
				x11 = bsl_r(t37, t38, x11);
			}
			let t39 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t40 = ceq_r(x11, t10);
		let t41 = t7 & t40;
		{
			res = bsl_r(t41, x8, res);
			live = live & !t41;
		}
		let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t9[r])));
		if any(&t42) {
			let t43: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
			let t44: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
			let t45 = cat_w(t43, t44);
			let t46: [u32; 8] = words2(t42);
			let t47: [u32; 8] = core::array::from_fn(|j| if t46[j] != 0 { let e = words2(lo(t45))[j] / 4; assert!(e < 65); e } else { 0 });
			let t48 = regs2(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t47[j] as usize * 8 + j)));
			let t49 = t48;
			let t50 = splat(1u32);
			let t51 = t48 + t50;
			let t52: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
			let t53: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
			let t54 = cat_w(t52, t53);
			let t55: [u32; 8] = words2(t42);
			let t56: [u32; 8] = core::array::from_fn(|j| if t55[j] != 0 { let e = words2(lo(t54))[j] / 4; assert!(e < 65); e } else { 0 });
			let t57: [u32; 8] = words2(t42);
			let t58 = words2(t51);
			for j in 0..8 { if t57[j] != 0 { for h in 0..1 { *(x6.as_mut_ptr() as *mut u32).add(t56[j] as usize * 8 + h * 8 + j) = t58[h * 8 + j]; } } }
			x13 = t49;
			let t59 = i2e0709598e984e50(l, lid0, t42, x0b, x0i, x11, x2, x13);
			let t60 = t42 & t59;
			if any(&t60) {
				t9 = t9 | t60;
			}
			let t61: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t9[r])));
			if any(&t61) {
				let t62 = ne64(x3, splat64(0u64));
				let t63 = t62 & t61;
				if any(&t63) {
					x14 = 0u32;
					let mut t64 = t61;
					loop {
						let t65 = iota(x0i);
						let t66: R<2> = R(core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160))));
						let t67: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160))));
						let t68 = cat_w(lo(t66), lo(t67));
						let t69 = splat64(x0b as usize as u64) + t68;
						let t70 = cat_w(lo(t69), hi(t69));
						let t71: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r])));
						let t72: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r])));
						let t73 = cat_w(t71, t72);
						let t74 = t70 + t73;
						let t75 = t74 + splat64(44u64);
						let t76 = lda_u32(t75, t64);
						let t77 = splat(x14);
						let t78 = clt_r(t77, t76);
						t64 = t64 & t78;
						if !any(&t64) { break; }
						let t79 = x4 + x8;
						let t80: R<2> = R(core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160))));
						let t81: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160))));
						let t82 = cat_w(lo(t80), lo(t81));
						let t83 = splat64(x0b as usize as u64) + t82;
						let t84 = cat_w(lo(t83), hi(t83));
						let t85: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r])));
						let t86: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r])));
						let t87 = cat_w(t85, t86);
						let t88 = t84 + t87;
						let t89 = splat(x14);
						let t90 = ifc2a40900fa1a2f6(l, lid0, t64, t88, x13, t89);
						i38db9bbbc7b2a317(l, lid0, t64, x3, t79, x14, t90);
						let t91 = t64 & live;
						let t92 = x14;
						x14 = x14.wrapping_add(1u32);
					}
					let t93 = x4 + x8;
					let t94 = splat(x5 as u32);
					ieb155301f9059575(l, lid0, t61, x3, t93, t94);
				}
				let t95 = x8;
				x8 = x8 - t61;
			}
		}
		let t96 = t7 & live;
		t7 = t7 & live;
	}
	res
}

/// `merge_count_items_n`.
pub(super) unsafe fn i1af9861180c01ffd(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let [mut x7_12, mut x6_36] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_12 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12) as *const u8, t7, 64);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = x7_12;
	return res;
}

/// `span_at`.
pub(super) unsafe fn i1c43e472eaa43ec5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(!x2.wrapping_sub(1u32));
	let t1 = x1 & t0;
	let t2: R<2> = lo(x1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = t5 * splat64((x2 as i64) as u64);
	let t7: R<2> = lo(t1);
	let t8 = cat_w(t7, Z2) + t6;
	res = lo(t8);
	return res;
}

/// `runs_get`.
pub(super) unsafe fn i1c5ec8f209decd30(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(472u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7 = t6 + x2;
	let t8: R<2> = lo(t7);
	let t9 = x0 + cat_w(t8, Z2);
	let t10 = lda_u8(t9, live);
	let t11 = Z2;
	let t12 = cne_r(t10, t11);
	let mut t13 = Z4;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		let t16 = t0 * x1;
		let t17: R<2> = lo(t16);
		let t18 = x3 + cat_w(t17, Z2);
		let t19 = x0 + t18;
		let t20 = lda_u64(t19, t14);
		t13 = bsl_w(t14, t20, t13);
	}
	{
		let t21 = splat(4u32);
		let t22 = t21 * x1;
		let t23: R<2> = lo(t22);
		let t24 = x3 + cat_w(t23, Z2);
		let t25 = x0 + t24;
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = bsl_w(t15, t27, t13);
	}
	res = t13;
	return res;
}

/// `text_byte`.
pub(super) unsafe fn i1d2ee7f3e1136c28(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(36u64);
	let t1 = lda_u32(t0, live);
	let t2 = x0 + splat64(32u64);
	let t3 = lda_u32(t2, live);
	let t4 = ceq_r(t1, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = x0 + splat64(24u64);
		let t7 = x0 + splat64(28u64);
		let t8 = i9e84467b374b4f2c(l, lid0, t5, x0, t6, t7);
		let t9 = x0 + splat64(32u64);
		sta_u32(t9, t5, t8);
		let t10 = x0 + splat64(36u64);
		let t11 = Z2;
		sta_u32(t10, t5, t11);
		let t12 = x0 + splat64(32u64);
		let t13 = lda_u32(t12, t5);
		let t14 = ceq_r(t13, t11);
		let t15 = t5 & t14;
		{
			let t16 = splat((-1i32) as u32);
			res = bsl_r(t15, t16, res);
			live = live & !t15;
		}
		let t17 = t5 & live;
		if any(&t17) {
			let t18 = x0 + splat64(32u64);
			let t19 = lda_u32(t18, t17);
			let t20 = splat(4294967295u32);
			let t21 = ceq_r(t19, t20);
			let t22 = t17 & t21;
			{
				let t23 = splat((-2i32) as u32);
				res = bsl_r(t22, t23, res);
				live = live & !t22;
			}
		}
	}
	if any(&live) {
		let t24 = x0 + splat64(28u64);
		let t25 = lda_u32(t24, live);
		let t26 = x0 + splat64(36u64);
		let t27 = lda_u32(t26, live);
		let t28 = t27;
		let t29 = splat(1u32);
		let t30 = t27 + t29;
		sta_u32(t26, live, t30);
		let t31 = splat(8u32);
		let t32 = t31 * t28;
		let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t32[r], vdupq_n_u32(31)))))));
		let t34 = splat(255u32);
		let t35 = t33 & t34;
		res = bsl_r(live, t35, res);
		live = live & !live;
	}
	res
}

/// `replaced_one`.
pub(super) unsafe fn i1d633d2e2e5f8f9d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: R<4>, x3: R<2>, x4: u32, x5: u32, x6: R<4>, x7: R<2>) -> R<2> {
	let mut x8 = [[0u8; 112]; 8];
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x9, mut x10, mut x11] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i3a9a1e2bf6fa96be(l, lid0, live, x2, x3);
	let t1 = splat(0i32 as u32);
	let t2: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t0[r]), vreinterpretq_s32_u32(t1[r]))));
	let t3 = live & t2;
	{
		let t4 = Z2;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = Z2;
		let t6 = i1c5ec8f209decd30(l, lid0, live, x2, x3, t5);
		let t7 = i29449ef87ecca910(l, lid0, live, arg0, x1, 0u32, t6);
		let t8 = words2(live);
		for j in 0..8 { if t8[j] != 0 { core::ptr::copy(((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
		let t9 = iota(0u32);
		let t10: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t11: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t12;
		let t14 = cat_w(lo(t13), hi(t13));
		x9 = ib1fcabc27747fb5f(l, lid0, live, t14);
		let mut t15 = live;
		loop {
			let t16 = splat(4294967295u32);
			let t17 = cne_r(x9, t16);
			t15 = t15 & t17;
			if !any(&t15) { break; }
			let t18 = i0532aadc00e7b513(l, lid0, t15, arg0, x1, x9, x2, x3, x4);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, t5, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			let t21: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
			let t22: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
			let t23 = cat_w(lo(t21), lo(t22));
			let t24 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t23;
			let t25 = cat_w(lo(t24), hi(t24));
			x9 = ib1fcabc27747fb5f(l, lid0, t20, t25);
			t15 = t15 & live;
		}
		if any(&live) {
			x10 = t5;
			if ((x5) > (0u32)) {
				let t26 = i1c5ec8f209decd30(l, lid0, live, x2, x3, t5);
				let t27 = i29449ef87ecca910(l, lid0, live, arg0, x1, 0u32, t26);
				let t28 = words2(live);
				for j in 0..8 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
				let t29: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
				let t30: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
				let t31 = cat_w(lo(t29), lo(t30));
				let t32 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t31;
				let t33 = cat_w(lo(t32), hi(t32));
				x11 = ib1fcabc27747fb5f(l, lid0, live, t33);
				let mut t34 = live;
				loop {
					let t35 = splat(4294967295u32);
					let t36 = cne_r(x11, t35);
					t34 = t34 & t36;
					if !any(&t34) { break; }
					let t37 = i0532aadc00e7b513(l, lid0, t34, arg0, x1, x11, x2, x3, x5);
					let t38 = t34 & t37;
					if any(&t38) {
						let t39 = ne64(x6, splat64(0u64));
						let t40 = t39 & t38;
						if any(&t40) {
							x12 = 0u32;
							loop {
								if !(x12 < x4) { break; }
								let t41 = x7 + x10;
								let t42 = splat64(arg0 as usize as u64);
								let t43 = splat(x1);
								let t44 = splat(x12);
								let t45 = i9d21ad827c5e558c(l, lid0, t38, t42, t43, x11, t44);
								iedffcc8985d70d1a(l, lid0, t38, x6, t41, x12, t45);
								let t46 = x12;
								x12 = x12.wrapping_add(1u32);
							}
							let t47 = x7 + x10;
							let t48 = splat((-1i32) as u32);
							ieb155301f9059575(l, lid0, t38, x6, t47, t48);
						}
						let t49 = x10;
						x10 = x10 - t38;
					}
					let t50 = t34 & live;
					let t51: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
					let t52: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
					let t53 = cat_w(lo(t51), lo(t52));
					let t54 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t53;
					let t55 = cat_w(lo(t54), hi(t54));
					x11 = ib1fcabc27747fb5f(l, lid0, t50, t55);
				}
			} else {
				x13 = 0u32;
				x14 = i161e9e68252a271d(l, lid0, live, arg0, x1);
				loop {
					if !(x13 < x14) { break; }
					let t56 = splat64(arg0 as usize as u64);
					let t57 = splat(x1);
					let t58 = splat(x13);
					let t59 = id11d11e8be10bd94(l, lid0, live, t56, t57, t58);
					let t60 = live & t59;
					if any(&t60) {
						let t61 = ne64(x6, splat64(0u64));
						let t62 = t61 & t60;
						if any(&t62) {
							x15 = 0u32;
							loop {
								if !(x15 < x4) { break; }
								let t63 = x7 + x10;
								let t64 = splat64(arg0 as usize as u64);
								let t65 = splat(x1);
								let t66 = splat(x13);
								let t67 = splat(x15);
								let t68 = i9d21ad827c5e558c(l, lid0, t60, t64, t65, t66, t67);
								iedffcc8985d70d1a(l, lid0, t60, x6, t63, x15, t68);
								let t69 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t70 = x7 + x10;
							let t71 = splat((-1i32) as u32);
							ieb155301f9059575(l, lid0, t60, x6, t70, t71);
						}
						let t72 = x10;
						x10 = x10 - t60;
					}
					let t73 = x13;
					x13 = x13.wrapping_add(1u32);
				}
			}
			let t74 = ne64(x6, splat64(0u64));
			let t75 = t74 & live;
			if any(&t75) {
				x16 = 0u32;
				loop {
					if !(x16 < x4) { break; }
					let t76 = x7 + x10;
					let t77 = splat(x16);
					let t78 = i1c5ec8f209decd30(l, lid0, live, x2, x3, t77);
					iedffcc8985d70d1a(l, lid0, live, x6, t76, x16, t78);
					let t79 = x16;
					x16 = x16.wrapping_add(1u32);
				}
				let t80 = x7 + x10;
				let t81 = splat(1i32 as u32);
				ieb155301f9059575(l, lid0, live, x6, t80, t81);
			}
			let t82 = splat(1u32);
			let t83 = x10 + t82;
			res = bsl_r(live, t83, res);
			live = live & !live;
		}
	}
	res
}

/// `merge_xpasses_items_n`.
pub(super) unsafe fn i1e28bb40dcc6fd02(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = ix_on(t14, t4);
		let t17 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t16, 64);
		let t18 = i64061235876550ca(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t19 = splat(24u32);
		let t20 = i027129817c8647d9(l, lid0, t14, t17, t19, t18);
		let t21 = ix_on(t14, t4);
		let t22 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t27 = t25 * t26;
		let t28 = splat(32u32);
		let t29 = i027129817c8647d9(l, lid0, t14, t22, t28, t27);
		let t30 = t20 + t29;
		t12 = bsl_r(t14, t30, t12);
	}
	res = t12;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i1e49b4bcc768fa57(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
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
		let t5 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		if any(&t8) {
			let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t10 = i8c4b0bf47ab15e17(l, lid0, t8, x0, x1, 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = x5 & t11;
			x7 = ic65a01c882b55ec6(l, lid0, t8, x0, x1, t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = t13 - x6;
			let t15 = t14 * t0;
			let t16: R<2> = lo(t15);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = t17 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t18 = x9 & splat64(9187201950435737471u64);
			let t19 = t18 + splat64(9187201950435737471u64);
			let t20 = t19 | x9;
			let t21 = !t20;
			x10 = t21 & splat64(9259542123273814144u64);
			let t22 = x10 & x8;
			let t23 = eq64(t22, splat64(0u64));
			let t24 = t8 & t23;
			if any(&t24) {
				let t25 = x7 & splat64(71777214294589695u64);
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = t26 & splat64(71777214294589695u64);
				let t28 = t25 + t27;
				x7 = bsl_w(t24, t28, x7);
				let t29 = x7 & splat64(281470681808895u64);
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = t30 & splat64(281470681808895u64);
				let t32 = t29 + t31;
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = lo(x7) & t33;
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = cat_w(t34, Z2) + t35;
				x7 = bsl_w(t24, t36, x7);
				let t37 = x4 + x7;
				let t38: R<2> = lo(t37);
				res = bsl_r(t24, t38, res);
				live = live & !t24;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t6;
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41 = ib0540f915d7f7f09(l, lid0, t39, x0, x1, 1u32, x12);
				let t42 = x11 + t41;
				x11 = bsl_w(t39, t42, x11);
				let t43 = t39 & live;
				let t44 = x12 + t6;
				let t45 = x12;
				x12 = t44;
			}
			let t46: R<2> = lo(x11);
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `ukl_atomic_add`.
pub(super) unsafe fn i1e5b5188ef48fa5e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0)), vld1q_u32(t2.as_ptr().add(4))]);
	return res;
}

/// `probe_open`.
pub(super) unsafe fn i1eaf96ad10a2aa68(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut x2: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x7 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = addrs_w(x0, live);
	let t1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t2 = i4f33b62979af996e(l, lid0, live, t1, x1);
	let t3 = x0 + splat64(8u64);
	let t4: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t5 = words4(t3);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), (((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8) as *mut u8, 64); } }
	let t7 = x0 + splat64(84u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(84u64 as u64 as usize));
	sta_u32(t7, live, x1);
	let t9 = iota(0u32);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t10, 64);
	let t12 = x0 + splat64(88u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(88u64 as u64 as usize));
	sta_u32(t12, live, t11);
	let t14 = ix_on(live, t9);
	let t15 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t14, 64);
	let t16 = x0 + splat64(104u64);
	let t17: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
	sta_u32(t16, live, t15);
	let t18 = ix_on(live, t9);
	let t19 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
	let t20 = x0 + splat64(108u64);
	let t21: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
	sta_u32(t20, live, t19);
	let t22 = x0 + splat64(96u64);
	let t23: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
	let t24 = splat(2u32);
	sta_u32(t22, live, t24);
	let t25 = ix_on(live, t9);
	let t26 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t25, 64);
	let t27 = ix_on(live, t9);
	let t28 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t27, 64);
	let t29 = ceq_r(t26, t28);
	let t30 = live & t29;
	{
		live = live & !t30;
	}
	if any(&live) {
		let t31 = ix_on(live, t9);
		let t32 = ld_u64((t2.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t31, 64);
		let t33 = t32 + splat64(0u64);
		let t34 = lda_u8(t33, live);
		let t35 = x0 + splat64(92u64);
		let t36: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		let t38 = ceq_r(t34, t37);
		let t39 = live & t38;
		if any(&t39) {
			let t40 = ix_on(t39, t9);
			x3 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t40, 64);
			let t41 = ix_on(t39, t9);
			x4 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t41, 64);
			let mut t42 = t39;
			loop {
				let t43 = clt_r(x3, x4);
				t42 = t42 & t43;
				if !any(&t42) { break; }
				let t44 = x3 + x4;
				x5 = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32(-1))));
				let t45 = x0 + splat64(92u64);
				let t46: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = i0caef8937fbe1bc5(l, lid0, t42, t2.as_ptr() as *const u8, 0u32, x5, t47);
				let t49 = x0 + splat64(72u64);
				let t50: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
				let t51 = ldj_u64(|j| (t50[j] as *const u8) as *const u8);
				let t52 = lt64s(t48, t51);
				let t53 = t42 & t52;
				{
					let t54 = splat(1u32);
					let t55 = x5 + t54;
					x3 = bsl_r(t53, t55, x3);
				}
				let t56 = t42 & !t52;
				{
					x4 = bsl_r(t56, x5, x4);
				}
			}
			let t57 = x0 + splat64(96u64);
			let t58: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
			let t59 = Z2;
			sta_u32(t57, t39, t59);
			let t60 = x0 + splat64(104u64);
			let t61: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
			sta_u32(t60, t39, x3);
			live = live & !t39;
		}
		if any(&live) {
			let t62 = x0 + splat64(92u64);
			let t63: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
			let t64 = ldj_u32(|j| (t63[j] as *const u8) as *const u8);
			x6 = i44bfea0578488668(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t64);
			let t65 = splat(4294967295u32);
			let t66 = ceq_r(x6, t65);
			let t67 = live & t66;
			{
				live = live & !t67;
			}
			if any(&live) {
				let t68 = ix_on(live, t9);
				let t69 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t68, 64);
				let t70 = ix_on(live, t9);
				let t71 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t70, 64);
				let t72 = x0 + splat64(72u64);
				let t73: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
				let t74 = ldj_u64(|j| (t73[j] as *const u8) as *const u8);
				let t75 = splat64(2611923443488327891u64);
				let t76 = i06d6c318889a1118(l, lid0, live, t71, 0u64, t75, t74);
				x7 = i37c083f6b0f441a1(l, lid0, live, t69, 0u64, x6, t76);
				let t77 = x0 + splat64(96u64);
				let t78: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
				let t79 = splat(1u32);
				sta_u32(t77, live, t79);
				let t80 = x0 + splat64(100u64);
				let t81: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(100u64 as u64 as usize));
				sta_u32(t80, live, x6);
				let t82 = shr64(x7, 32u64 as u32);
				let t83: R<2> = lo(t82);
				let t84 = x0 + splat64(104u64);
				let t85: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				sta_u32(t84, live, t83);
				let t86 = x0 + splat64(104u64);
				let t87: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				let t88 = ldj_u32(|j| (t87[j] as *const u8) as *const u8);
				let t89: R<2> = lo(x7);
				let t90 = t88 + t89;
				let t91 = x0 + splat64(108u64);
				let t92: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
				sta_u32(t91, live, t90);
			}
		}
	}
}

/// `sk_label_slot`.
pub(super) unsafe fn i1faac4a8ce5bb07b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(48u64);
	let t1 = lda_u64(t0, live);
	let t2: R<2> = lo(t1);
	let t3 = splat(1u32);
	x2 = t2 - t3;
	let t4 = i7073a4a70e5df7c9(l, lid0, live, x1);
	let t5: R<2> = lo(t4);
	x3 = t5 & x2;
	loop {
		let t6 = x0 + splat64(18768u64);
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t9 = cat_w(t7, t8);
		let t10 = t6 + t9;
		let t11 = t10 + splat64(0u64.wrapping_mul(8u64));
		let t12 = lda_u64(t11, live);
		let t13 = ne64(t12, splat64((-1i64) as u64));
		let t14 = x0 + splat64(18768u64);
		let t15: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t16: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t17 = cat_w(t15, t16);
		let t18 = t14 + t17;
		let t19 = t18 + splat64(0u64.wrapping_mul(8u64));
		let t20 = lda_u64(t19, live);
		let t21 = ne64(t20, x1);
		let t22 = t13 & t21;
		let t23 = t22 & live;
		if !any(&t23) { break; }
		let t24 = x3 + t3;
		x3 = t24 & x2;
	}
	res = x3;
	return res;
}

/// `parts_seal`.
pub(super) unsafe fn i1fb5dd69f104877c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 1u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x2);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
		x3 = lda_u64(t3, t0);
		x4 = splat(x2);
		let mut t4 = t0;
		loop {
			let t5 = Z2;
			let t6 = cgt_r(x4, t5);
			let t7 = splat(1u32);
			let t8 = x4 - t7;
			let t9 = splat(8u32);
			let t10 = t9 * t8;
			let t11 = splat(336u32);
			let t12 = t11 + t10;
			let t13: R<2> = lo(t12);
			let t14 = x0 + cat_w(t13, Z2);
			let t15 = lda_u64(t14, t4);
			let t16 = lt64s(x3, t15);
			let t17 = t6 & t16;
			t4 = t4 & t17;
			if !any(&t4) { break; }
			let t18 = x4 - t7;
			let t19 = t9 * t18;
			let t20 = t11 + t19;
			let t21: R<2> = lo(t20);
			let t22 = x0 + cat_w(t21, Z2);
			let t23 = lda_u64(t22, t4);
			let t24 = t9 * x4;
			let t25 = t11 + t24;
			let t26: R<2> = lo(t25);
			let t27 = x0 + cat_w(t26, Z2);
			sta_u64(t27, t4, t23);
			let t28 = t4 & live;
			let t29 = x4;
			x4 = x4 + t28;
		}
		let t30 = splat(8u32);
		let t31 = t30 * x4;
		let t32 = splat(336u32);
		let t33 = t32 + t31;
		let t34: R<2> = lo(t33);
		let t35 = x0 + cat_w(t34, Z2);
		sta_u64(t35, t0, x3);
		let t36 = t0 & live;
		let t37 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t38 = Z2;
	x5 = t38;
	x6 = 0u32;
	let mut t39 = live;
	loop {
		let t40 = splat(x6);
		let t41 = clt_r(t40, x1);
		t39 = t39 & t41;
		if !any(&t39) { break; }
		let t42 = ceq_r(x5, t38);
		let t43 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64);
		let t44 = lda_u64(t43, t39);
		let t45 = splat(1u32);
		let t46 = x5 - t45;
		let t47 = splat(8u32);
		let t48 = t47 * t46;
		let t49 = splat(336u32);
		let t50 = t49 + t48;
		let t51: R<2> = lo(t50);
		let t52 = x0 + cat_w(t51, Z2);
		let t53 = lda_u64(t52, t39);
		let t54 = ne64(t44, t53);
		let t55 = t42 | t54;
		let t56 = t39 & t55;
		{
			let t57 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64);
			let t58 = lda_u64(t57, t56);
			let t59 = x5;
			x5 = x5 - t56;
			let t60 = t47 * t59;
			let t61 = t49 + t60;
			let t62: R<2> = lo(t61);
			let t63 = x0 + cat_w(t62, Z2);
			sta_u64(t63, t56, t58);
		}
		let t64 = t39 & live;
		let t65 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t66 = splat(8u32);
	let t67 = t66 * x5;
	let t68 = splat(16u32);
	let t69 = t68 + t67;
	let t70 = x0 + splat64(320u64);
	let t71 = cat_w(lo(t69), Z2);
	sta_u64(t70, live, t71);
	let t72 = x0 + splat64(328u64);
	let t73 = cat_w(lo(x5), Z2);
	sta_u64(t72, live, t73);
	res = x5;
	return res;
}

/// `ord_rank`.
pub(super) unsafe fn i1ff39fd918434bd3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(!63u32);
	x3 = x2 & t0;
	let t1 = splat(64u32);
	let t2 = x3 + t1;
	let t3 = clt_r(t2, x1);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = x3 + t1;
		t4 = bsl_r(t5, t7, t4);
	}
	{
		t4 = bsl_r(t6, x1, t4);
	}
	x4 = t4;
	x5 = x3;
	x6 = x3;
	let mut t8 = live;
	loop {
		let t9 = clt_r(x6, x4);
		t8 = t8 & t9;
		if !any(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = t8 & t10;
		let mut t12: R<2> = t10;
		if any(&t11) {
			let t13 = i3d58adeeb7b4f218(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = Z2;
		let t15 = t8 & t12;
		let t16 = t8 & !t12;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = Z2;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = x5 + t14;
		x5 = bsl_r(t8, t19, x5);
		let t20 = t8 & live;
		let t21 = splat(1u32);
		let t22 = x6 + t21;
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `merge_passes_again_inner`.
pub(super) unsafe fn i20235c84f5d8ac6e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = ia64281cdbdba3f28(l, lid0, live, x9);
					}
					if t6 {
						i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = i2ca0e1315c88f938(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = Z2;
					let t12 = live & x10;
					let t13 = live & !x10;
					{
						let t14 = splat(1u32);
						t11 = bsl_r(t12, t14, t11);
					}
					{
						t11 = bsl_r(t13, t1, t11);
					}
					let t15 = bits(&live);
					if t15 != 0 {
					    let j = 31 - t15.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
					}
					let t16 = x10 & live;
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = Z2;
					let t18 = live & x10;
					let t19 = live & !x10;
					if any(&t18) {
						let t20: R<2>;
						let t21 = bits(&t18);
						if t21.count_ones() <= 2 {
							let mut t22 = [0u32; 8];
							let mut t23 = t21;
							while t23 != 0 {
								let j = t23.trailing_zeros() as usize;
								t23 &= t23 - 1;
								let t24: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t25: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t26: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t28 = i7a7854501f667186(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs2(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i7a7854501f667186(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_size`.
pub(super) unsafe fn i20c1c2f647fdbb8d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = i271331aeda7ab320(l, lid0, live, x0, x1, x2);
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
				let t13 = splat(t10[j]);
				let t14 = i5e81ecd502428075(l, lid0, splat(u32::MAX), t13, t0);
				t11[j] = vgetq_lane_u32::<0>(t14[0]);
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

/// `src_arity`.
#[inline]
pub(super) unsafe fn i20fd5c7dce12d036(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_pass_place_items_n`.
pub(super) unsafe fn i21435ef6c41af668(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x9 = Z2;
	let [mut x6, mut x7, mut x8] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i85bc70d2d1fc67db(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i70be7940f727e75f(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i42e747b7a081e899(l, lid0, live, x7);
	let t7 = x6 + splat64(320u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(320u64 as u64 as usize));
	let t9 = ldj_u64(|j| (t8[j] as *const u8) as *const u8);
	let t10 = ne64(t9, splat64(18446744073709551615u64));
	let mut t11 = Z2;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z2;
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15: R<2>;
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let t17 = words4(x6);
			let t18 = words2(x9);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = splat64((((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8) as usize as u64);
				let t22 = splat(t18[j]);
				let t23 = i3f99d7c884144aec(l, lid0, splat(u32::MAX), t21, t22);
				t19[j] = vgetq_lane_u32::<0>(t23[0]);
			}
			t15 = regs2(t19);
		} else {
			t15 = i3f99d7c884144aec(l, lid0, t13, x6, x9);
		}
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `part_of`.
pub(super) unsafe fn i218c989061feeee2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9 = splat64(0i64 as u64);
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16 = t15 * x2;
		let t17 = t14 + t16;
		let t18: R<2> = lo(t17);
		let t19 = t12 + cat_w(t18, Z2);
		let t20 = lda_u32(t19, t8);
		let t21 = ide5574e1d2661e82(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `phase_ixopen`.
pub(super) unsafe fn i21dcbf5c5cd9afd0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, arg5: *const u8) {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b as *const u8, t2, 200);
		let t4 = splat(x3);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let mut t6 = Z2;
		let t7 = splat(x3);
		x4 = i6055575a4875edd9(l, lid0, t0, x0, x1b, x1i, t7);
		let t8 = ix_on(t0, t1);
		x5 = ld_u32(x1b.wrapping_add(4u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t8, 200);
		let t9 = Z2;
		let t10 = x4 + t9;
		let t11: R<2> = lo(t10);
		let t12 = x0 + cat_w(t11, Z2);
		sta_u32(t12, t0, x5);
		x6 = 0u32;
		loop {
			let t13 = splat(x6);
			let t14 = clt_r(t13, x5);
			let t15 = t14 & t0;
			if !any(&t15) { break; }
			let t16 = ix_on(t0, t1);
			let t17 = ld_u32(x1b.wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t16, 200);
			let t18: R<2> = R(core::array::from_fn(|r| vandq_u32(t17[r], vdupq_n_u32(65535))));
			let t19: R<2> = lo(x4);
			let t20 = x0 + cat_w(t19, Z2);
			let t21 = t20 + splat64(8u64);
			let t22 = t21 + splat64(2u32.wrapping_mul(x6) as u64);
			sta_u16(t22, t0, t18);
			let t23 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		let t24 = splat(1u32);
		let t25 = ceq_r(x5, t24);
		let t26 = ix_on(t0, t1);
		let t27 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t26, 200);
		let t28 = splat(32u32);
		let t29 = t27 + t28;
		let t30: R<2> = lo(t29);
		let t31 = x0 + cat_w(t30, Z2);
		let t32 = lda_u32(t31, t0);
		let t33 = ceq_r(t32, t24);
		let t34 = t25 & t33;
		let t35 = ix_on(t0, t1);
		let t36 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t35, 200);
		let t37: R<2> = lo(t36);
		let t38 = x0 + cat_w(t37, Z2);
		let t39 = t38 + splat64(16u64);
		let t40 = lda_u16(t39, t0);
		let t41 = ix_on(t0, t1);
		let t42 = ld_u32(x1b.wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t41, 200);
		let t43 = ceq_r(t40, t42);
		let t44 = t34 & t43;
		let t45 = t44 & t0;
		if any(&t45) {
			let t46 = splat(4u32);
			let t47 = x4 + t46;
			let t48: R<2> = lo(t47);
			let t49 = x0 + cat_w(t48, Z2);
			sta_u32(t49, t0, t24);
			t6 = t6 | t0;
		}
		let t50: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r])));
		if any(&t50) {
			let t51 = ix_on(t0, t1);
			let t52 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t51, 200);
			let t53 = t52 + t24;
			let t54 = splat(4u32);
			let t55 = t54 * t53;
			let t56 = splat(8u32);
			x7 = i9768c76b245be2e4(l, lid0, t0, arg5, 1u32, t55, t56);
			let t57 = ix_on(t0, t1);
			let t58 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t57, 200);
			let t59 = cgt_r(t58, t24);
			let mut t60 = Z2;
			let t61 = t0 & t59;
			let t62 = t0 & !t59;
			if any(&t61) {
				let t63 = ix_on(t61, t1);
				let t64 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t63, 200);
				t60 = bsl_r(t61, t64, t60);
			}
			{
				t60 = bsl_r(t62, t24, t60);
			}
			let t65 = t56 * t60;
			x8 = i9768c76b245be2e4(l, lid0, t0, arg5, 1u32, t65, t56);
			let t66 = splat(4294967295u32);
			let t67 = ceq_r(x7, t66);
			let t68 = ceq_r(x8, t66);
			let t69 = t67 | t68;
			let t70 = t0 & t69;
			{
				live = live & !t70;
			}
			let t71: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r])));
			if any(&t71) {
				let t72 = ix_on(t71, t1);
				let t73 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t72, 200);
				let t74 = t73 - t24;
				let t75 = splat(24u32);
				let t76 = x4 + t75;
				let t77: R<2> = lo(t76);
				let t78 = x0 + cat_w(t77, Z2);
				let t79 = cat_w(lo(t74), Z2);
				sta_u64(t78, t71, t79);
				let t80 = x4 + t28;
				let t81 = ix_on(t71, t1);
				let t82 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t81, 200);
				let t83 = t82 + t24;
				i50b1cfffbbf9ec63(l, lid0, t71, x0, t80, x7, t83, 4u32);
				let t84 = splat(40u32);
				let t85 = x4 + t84;
				let t86 = ix_on(t71, t1);
				let t87 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t86, 200);
				i50b1cfffbbf9ec63(l, lid0, t71, x0, t85, x8, t87, 4u32);
				let t88 = splat(48u32);
				let t89 = x4 + t88;
				let t90 = ix_on(t71, t1);
				let t91 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t90, 200);
				let t92 = t54 * t91;
				let t93 = x8 + t92;
				let t94 = ix_on(t71, t1);
				let t95 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t94, 200);
				i50b1cfffbbf9ec63(l, lid0, t71, x0, t89, t93, t95, 4u32);
			}
		}
		let t96 = t0 & live;
		let t97 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
}

/// `cache_grows`.
pub(super) unsafe fn i22096ba073fa4f71(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(368u64);
	let t1 = lda_u64(t0, live);
	let t2: R<2> = lo(t1);
	let t3 = splat(1u32);
	let t4 = t2 + t3;
	let t5 = splat(2u32);
	let t6 = t5 * t4;
	let t7 = i664deaf38b72b8fe(l, lid0, live, x0);
	res = cgt_r(t6, t7);
	return res;
}

/// `cache_hash`.
pub(super) unsafe fn i22de05caadc2fc73(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: R<4>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words2(x1);
				let mut x1_j: u32 = t3[j];
				let t4 = words4(x2);
				let mut x2_j: *const u8 = ((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8;
				let t5 = words4(x3);
				let mut x3_j: u64 = (t5[8 + j] as u64) << 32 | t5[j] as u64;
				let mut x4_j: u32 = x4;
				loop {
					if !(x4_j < x1_j) { break; }
					x3_j = x3_j | ((x2_j.wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4_j) as u64) as u32);
					let t6 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t7 = words4(x3);
				t7[j] = x3_j as u32;
				t7[8 + j] = (x3_j as u64 >> 32) as u32;
				x3 = regs4(t7);
			}
			break;
		}
		let t8 = splat(x4);
		let t9 = clt_r(t8, x1);
		t0 = t0 & t9;
		if !any(&t0) { break; }
		let t10 = x2 + splat64((x4 as u64).wrapping_mul(4u64));
		let t11 = lda_u32(t10, t0);
		let t12: R<2> = lo(t11);
		let t13 = shl64(cat_w(t12, Z2), (16u32.wrapping_mul(x4) as u64) as u32);
		let t14 = x3 | t13;
		x3 = bsl_w(t0, t14, x3);
		let t15 = t0 & live;
		let t16 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t17: R<2> = lo(x1);
	let t18 = shl64(cat_w(t17, Z2), 40u64 as u32);
	let t19: R<2> = lo(x0);
	let t20 = cat_w(t19, Z2) ^ t18;
	x5 = t20 * splat64(11400714819323198485u64);
	let t21 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t21;
	let t22 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t22;
	let t23 = shr64(x5, 32u64 as u32);
	res = lo(t23);
	return res;
}

/// `semi_change_semi_inner`.
pub(super) unsafe fn i22ef87fefa346454(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let [mut x11, mut x13] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z2;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t16, t17);
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t19, t20);
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t24 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t22, t23);
	i8c4640ef6d5b0cbe(l, lid0, arg0, arg2, 1i32 != 0, t18, t21, t24, x9, x10, arg8, arg8_x7);
}

/// `k0_text`.
#[inline]
pub(super) unsafe fn i232802f0db455027(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ifcc8e73c2f3f0142(l, lid0, live, &mut (*x0), x1);
	res = cat_w(lo(t0), Z2);
	return res;
}

/// `reach`.
pub(super) unsafe fn i232d6db3e563b71e(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1 = live & t0;
	{
		let t2 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		let t3 = lt64(splat64(4294967295u64), x2);
		let mut t4 = Z2;
		let t5 = live & t3;
		let t6 = live & !t3;
		{
			let t7 = splat(4294967295u32);
			t4 = bsl_r(t5, t7, t4);
		}
		{
			let t8: R<2> = lo(x2);
			t4 = bsl_r(t6, t8, t4);
		}
		let t9 = id4dc394187a5c3ac(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t4);
		if any(&live) { (arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `atom_hash`.
pub(super) unsafe fn i23ffb3a93369f9ca(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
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
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 56);
	let t3 = Z2;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = ia89d061b1b891f53(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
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
				let t27 = i0a4e63736ece0b4f(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = t10 & live;
			let t29 = x7;
			x7 = x7.wrapping_add(1u32);
			let t30 = x6;
			x6 = x6 - t28;
		}
	}
	let t31: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t32 = cne_r(t31, t3);
	let t33 = live & t32;
	{
		let t34 = i0a4e63736ece0b4f(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), Z2);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t35);
	return res;
}

/// `change_rows_change_items_inner`.
pub(super) unsafe fn i241b5fc5f6cc75d5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					t6 = i3beb80533c0f0d14(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `consolidate_places_inner`.
pub(super) unsafe fn i242ab149a704ef9a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [Z2; 3];
	let mut x12 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = ia64281cdbdba3f28(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia3e80698c8502d14(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = ie013b1464237841f(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ia3e80698c8502d14(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = iabc79fb61febd41e(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = ix_on(live, t14);
		let t35 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t34, 40);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t36, 40);
		let t38 = splat(32u32);
		x14 = i7b686d80dd133358(l, lid0, live, t33, t38, t35, t37);
		let t39 = i64061235876550ca(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t40 = clt_r(x9, t39);
		let t41 = live & t40;
		if any(&t41) {
			i01f0c41fb42b23bd(l, lid0, t41, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t42 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t43 = ix_on(live, t14);
		let t44 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t43, 184);
		let t45 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t46 = t44 * t45;
		let t47 = clt_r(x9, t46);
		let t48 = live & t47;
		if any(&t48) {
			let t49 = if095d4b4a46fb21a(l, lid0, t48, t10.as_ptr() as *const u8, 0u32, x12);
			i74c9ca4d95b8b2f3(l, lid0, t48, x12, t31.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x14, x9);
		}
		let t50 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t51 = ix_on(live, t14);
		let t52 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t51, 184);
		let t53 = if095d4b4a46fb21a(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x12);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t54, 200);
		let t56 = splat(1u32);
		let t57 = t55 + t56;
		let t58 = t52 * t57;
		let t59 = clt_r(x9, t58);
		let t60 = live & t59;
		if any(&t60) {
			let t61 = if095d4b4a46fb21a(l, lid0, t60, t10.as_ptr() as *const u8, 0u32, x12);
			ib14df1659986a7f1(l, lid0, t60, x12, t31.as_ptr() as *const u8, 0u32, t61.as_ptr() as *const u8, 0u32, x14, x9);
		}
	}
}

/// `kill_less`.
pub(super) unsafe fn i242d02716d9b09dc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = splat(4u32);
	let t6 = t5 * x1;
	let t7 = t4 + t6;
	let t8: R<2> = lo(t7);
	let t9 = t2 + cat_w(t8, Z2);
	x3 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 16);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 16);
	let t14 = t5 * x2;
	let t15 = t13 + t14;
	let t16: R<2> = lo(t15);
	let t17 = t11 + cat_w(t16, Z2);
	x4 = lda_u32(t17, live);
	let t18 = cne_r(x3, x4);
	let t19 = live & t18;
	{
		let t20 = clt_r(x3, x4);
		res = bsl_r(t19, t20, res);
		live = live & !t19;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b as *const u8, t21, 16);
		let t23 = ix_on(live, t0);
		let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 16);
		let t25 = t5 * x1;
		let t26 = t24 + t25;
		let t27: R<2> = lo(t26);
		let t28 = t22 + cat_w(t27, Z2);
		x5 = lda_u32(t28, live);
		let t29 = ix_on(live, t0);
		let t30 = ld_u64(x0b as *const u8, t29, 16);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t31, 16);
		let t33 = t5 * x2;
		let t34 = t32 + t33;
		let t35: R<2> = lo(t34);
		let t36 = t30 + cat_w(t35, Z2);
		x6 = lda_u32(t36, live);
		let t37 = cne_r(x5, x6);
		let t38 = live & t37;
		{
			let t39 = clt_r(x5, x6);
			res = bsl_r(t38, t39, res);
			live = live & !t38;
		}
		if any(&live) {
			let t40 = clt_r(x1, x2);
			res = bsl_r(live, t40, res);
			live = live & !live;
		}
	}
	res
}

/// `order_open_inner`.
pub(super) unsafe fn i24974309ad6751e3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x11 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = ia64281cdbdba3f28(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = i42e1195c32c9c696(l, lid0, live, arg0, arg1, arg2);
		let t11 = words2(live);
		for j in 0..8 { if t11[j] != 0 { core::ptr::copy(((t10.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 128); } }
		let t12 = splat64(arg0 as usize as u64);
		let t13 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ia3e80698c8502d14(l, lid0, live, t12, t13);
		let t14 = addrs_w(x11, live);
		let t15 = iota(0u32);
		let t16 = ix_on(live, t15);
		let t17 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *const u8, t16, 128);
		let t18 = ix_on(live, t15);
		let t19 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t18, 128);
		let t20 = splat(4u32);
		let t21 = t20 * t19;
		let t22 = t17 + t21;
		let t23 = i4c80674e5f009fa1(l, lid0, live, x11);
		let t24 = t22 + t23;
		let t25 = cat_w(lo(t24), Z2);
		let t26 = i232d6db3e563b71e(l, lid0, live, arg5, 1u32, t25);
		let t27 = !t26;
		let t28 = live & t27;
		{
			live = live & !t28;
		}
		if any(&live) {
			i5c59cac7b692df7b(l, lid0, live, x11);
			let t29 = i42e1195c32c9c696(l, lid0, live, arg0, arg1, arg2);
			let t30 = words2(live);
			for j in 0..8 { if t30[j] != 0 { core::ptr::copy(((t29.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 128); } }
			let t31 = ix_on(live, t15);
			let t32 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *const u8, t31, 128);
			let t33 = ix_on(live, t15);
			let t34 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t33, 128);
			let t35: R<2> = lo(t34);
			let t36 = x11 + cat_w(t35, Z2);
			sta_u32(t36, live, t32);
			let t37 = ix_on(live, t15);
			let t38 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t37, 128);
			let t39 = ix_on(live, t15);
			let t40 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t39, 128);
			let t41 = t40 + t20;
			let t42: R<2> = lo(t41);
			let t43 = x11 + cat_w(t42, Z2);
			sta_u32(t43, live, t38);
			x12 = 0u32;
			loop {
				if !(x12 < 4u32) { break; }
				let t44 = ix_on(live, t15);
				let t45 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x12 as u64).wrapping_mul(4u64) as usize) as *const u8, t44, 128);
				let t46: R<2> = R(core::array::from_fn(|r| vandq_u32(t45[r], vdupq_n_u32(65535))));
				let t47 = ix_on(live, t15);
				let t48 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t47, 128);
				let t49: R<2> = lo(t48);
				let t50 = x11 + cat_w(t49, Z2);
				let t51 = t50 + splat64(8u64);
				let t52 = t51 + splat64(2u32.wrapping_mul(x12) as u64);
				sta_u16(t52, live, t46);
				let t53 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t54 = ix_on(live, t15);
			let t55 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t54, 128);
			let t56 = ix_on(live, t15);
			let t57 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t56, 128);
			let t58 = splat(24u32);
			let t59 = t57 + t58;
			let t60: R<2> = lo(t59);
			let t61 = x11 + cat_w(t60, Z2);
			sta_u32(t61, live, t55);
			let t62 = ix_on(live, t15);
			let t63 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t62, 128);
			let t64 = ix_on(live, t15);
			let t65 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t64, 128);
			let t66 = splat(28u32);
			let t67 = t65 + t66;
			let t68: R<2> = lo(t67);
			let t69 = x11 + cat_w(t68, Z2);
			sta_u32(t69, live, t63);
			let t70 = ix_on(live, t15);
			let t71 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t70, 128);
			iaf4556555507fd86(l, lid0, live, x11, t71);
		}
	}
}

/// `phase_scan`.
pub(super) unsafe fn i24c40516e951543a(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: u32, x2: u32, arg8: *const u8) {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let t0 = iota(x0i);
	let t1 = ld_u64(x0b as *const u8, t0, 64);
	let t2 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t0, 64);
	x4 = ic11b45f2b46008a3(l, lid0, t1, t2, t3, x1, x2, arg8);
	let t4 = ld_u64(x0b as *const u8, t0, 64);
	let t5 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t6 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t0, 64);
	x5 = ic11b45f2b46008a3(l, lid0, t4, t5, t6, x1, x2, arg8);
	if (((x1) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x1) as u64) || ((0u32) as u64) > ((x1) as u64 + 7))) {
		return;
	} else {
		let t7 = iota(x1);
		let t8 = Z2;
		let t9 = cne_r(t7, t8);
		let t10 = live & t9;
		{
			live = live & !t10;
		}
		if any(&live) {
			let t11 = ix_on(live, t0);
			let t12 = ld_u64(x0b as *const u8, t11, 64);
			let t13 = ix_on(live, t0);
			let t14 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t13, 64);
			let t15 = ix_on(live, t0);
			let t16 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t15, 64);
			let t17 = splat(4u32);
			let t18 = t17 * t16;
			let t19 = t14 + t18;
			let t20: R<2> = lo(t19);
			let t21 = t12 + cat_w(t20, Z2);
			sta_u32(t21, live, x4);
			let t22 = ix_on(live, t0);
			let t23 = ld_u64(x0b as *const u8, t22, 64);
			let t24 = ix_on(live, t0);
			let t25 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t24, 64);
			let t26 = ix_on(live, t0);
			let t27 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t26, 64);
			let t28 = t17 * t27;
			let t29 = t25 + t28;
			let t30: R<2> = lo(t29);
			let t31 = t23 + cat_w(t30, Z2);
			sta_u32(t31, live, x5);
			let t32 = ix_on(live, t0);
			let t33 = ld_u64(x0b as *const u8, t32, 64);
			let t34 = t33 + splat64(0u64);
			sta_u32(t34, live, x4);
			let t35 = ix_on(live, t0);
			let t36 = ld_u64(x0b as *const u8, t35, 64);
			let t37 = t36 + splat64(4u64);
			sta_u32(t37, live, x5);
			let t38 = ix_on(live, t0);
			let t39 = ld_u64(x0b as *const u8, t38, 64);
			let t40 = ix_on(live, t0);
			let t41 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t40, 64);
			let t42 = t17 * x4;
			let t43 = t41 + t42;
			let t44: R<2> = lo(t43);
			let t45 = t39 + cat_w(t44, Z2);
			sta_u32(t45, live, x5);
		}
	}
}

/// `change_rows_change_inner`.
pub(super) unsafe fn i24e28a275d00d82e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let [mut x11, mut x13] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z2;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t16, t17);
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t19, t20);
	let t22 = splat64(0u64);
	i8c4640ef6d5b0cbe(l, lid0, arg0, arg2, 0i32 != 0, t18, t21, t22, x9, x10, arg8, arg8_x7);
}

/// `ukl_sg_inclusive_sum_total`.
pub(super) unsafe fn i24f139d26e4ebc99(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: &mut R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i6febb20068fdc779(l, lid0, live, x0, x1);
	let t0 = splat(7u32);
	let t1 = id32fa7f0a36c2bff(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
	res = x3;
	return res;
}

/// `ukl_tg_exclusive_sum_u64`.
pub(super) unsafe fn i24f7515e5b43807d(l: &Launch, lid0: u32, x0: R<4>, x1: u32, x2: u32, arg8_x3: *const u8) -> [[u8; 16]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		x9 = i149db4536e109112(l, lid0, x7, x8);
		if ((x4) as u64 + 7) < ((x8) as u64) {
		} else if (((x4) as u64 + 7) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = x7 + x9;
		} else {
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2 = cge_r(t0, t1);
			let t3 = live & t2;
			{
				let t4 = x7 + x9;
				x7 = bsl_w(t3, t4, x7);
			}
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((7u32) as u64) < ((x4) as u64) || ((7u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t5 = iota(x4);
		let t6 = splat(7u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			let t9: R<2> = lo(x7);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t9)[j]);
			}
			let t11 = shr64(x7, 32u64 as u32);
			let t12: R<2> = lo(t11);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t12)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		if !(x12 < x6) { break; }
		x13 = ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t14: u64;
		if ((x12) < (x5)) {
			t14 = x13;
		} else {
			t14 = 0u64;
		}
		x10 = x10.wrapping_add(t14);
		x11 = x11.wrapping_add(x13);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	let t16 = splat64(x10) + x7;
	x14_0 = t16 - x0;
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 8];
	let t18 = words4(x14_0);
	for j in 0..8 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t18[8 + j] as u64) << 32 | t18[j] as u64); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..8 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `clif_rel_len`.
pub(super) unsafe fn i250c2f09619b5fdb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64) -> R<2> {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = 0u64;
	x2 = x1;
	x3 = x2.wrapping_add(40u64);
	x4 = i41f0833f903b59dc(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `clif_f16_side`.
pub(super) unsafe fn i2520c6723b5c2b72(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32, x3: R<2>) -> R<4> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z2; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	let t0 = 44u32.wrapping_add(4u32.wrapping_mul(x2));
	x4 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = 60u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), t1);
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t2 = splat(4u32);
	let t3 = x6 * t2;
	let t4 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = lo(t4);
	let t5 = x6 * t2;
	let t6 = t5 + t2;
	let t7 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = lo(t7);
	let t8 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10 = t8 + t9;
	x9 = R(core::array::from_fn(|r| vshlq_u32(t10[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t11 = x6 * t2;
	let t12 = x9 - t11;
	x10 = if09668606600aa7b(l, lid0, live, t2, t12);
	let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t14 = splat(3u32);
	x11 = t13 & t14;
	let t15 = Z2;
	let t16 = ceq_r(x11, t15);
	let mut t17 = Z2;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		t17 = bsl_r(t18, t15, t17);
	}
	if any(&t19) {
		let t20 = splat(1u32);
		let t21 = x11 - t20;
		let t22 = splat(2u32);
		let t23 = t22 * t21;
		let t24 = x7 + t23;
		let t25 = if09668606600aa7b(l, lid0, t19, t24, x8);
		let t26 = i7156d73922a7b8ca(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t27: R<2> = lo(t26);
		t17 = bsl_r(t19, t27, t17);
	}
	x12 = t17;
	let t28 = splat(2u32);
	let t29 = t28 * x11;
	let t30 = x7 + t29;
	let t31 = if09668606600aa7b(l, lid0, live, t30, x8);
	let t32 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, t31, 2u32);
	x13 = lo(t32);
	let t33 = t28 * x10;
	x14 = x7 + t33;
	x15 = x3 & t9;
	x16 = 9259542123273814144u64;
	let t34: R<2> = lo(x15);
	x17 = cat_w(t34, Z2) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t35 = live;
	loop {
		let t36 = clt_r(x19, x13);
		t35 = t35 & t36;
		if !any(&t35) { break; }
		let t37 = x14 + x19;
		let t38 = if09668606600aa7b(l, lid0, t35, t37, x8);
		x20 = i7156d73922a7b8ca(l, lid0, t35, x0, &mut (*x1), x4, t38, 8u32);
		let t39 = x20 | splat64(x16);
		let t40 = x17 & splat64(!x16);
		x21 = t39 - t40;
		let t41: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t42 = t41 & x17;
		let t43 = x20 ^ x17;
		let t44 = !t43;
		let t45 = !x21;
		let t46 = t44 & t45;
		let t47 = t42 | t46;
		x22 = splat64(x16) & t47;
		x23 = x13 - x19;
		let t48 = splat(8u32);
		let t49 = cge_r(x23, t48);
		let mut t50 = Z4;
		let t51 = t35 & t49;
		let t52 = t35 & !t49;
		{
			t50 = bsl_w(t51, x22, t50);
		}
		{
			let t53 = t48 * x23;
			let t54: R<2> = lo(t53);
			let t55 = shlv64(splat64(1u64), t54);
			let t56 = t55 - splat64(1u64);
			let t57 = x22 & t56;
			t50 = bsl_w(t52, t57, t50);
		}
		let t58 = i4b09f1674e15d1ae(l, lid0, t35, t50);
		let t59 = x18 + t58;
		x18 = bsl_r(t35, t59, x18);
		let t60 = t35 & live;
		x19 = x19 + t48;
	}
	x12 = x18;
	let t61 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 16u32);
	let t62: R<2> = R(core::array::from_fn(|r| vshlq_u32(t61[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))));
	let t63 = splat(15u32);
	x24 = t62 & t63;
	let t64 = splat(1u32);
	let t65 = x10 - t64;
	let t66 = t28 * t65;
	let t67 = x7 + t66;
	let t68 = if09668606600aa7b(l, lid0, live, t67, x8);
	let t69 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, t68, 2u32);
	x25 = lo(t69);
	let t70 = x14 + x25;
	let t71 = x12 * x24;
	let t72 = t70 + t71;
	x26 = if09668606600aa7b(l, lid0, live, t72, x8);
	let t73 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t74 = icaf6156530ff21ea(l, lid0, live, x24);
	res = t73 & t74;
	return res;
}

/// `stat_items`.
pub(super) unsafe fn i2536748b5c1d2bee(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t1, 36);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t3, 36);
	let t5 = t2 * t4;
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x0b.wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t6, 36);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x0b.wrapping_add(24u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t8, 36);
	let t10 = t7 * t9;
	let t11 = t5 + t10;
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t12, 36);
	let t14 = ix_on(live, t0);
	let t15 = ld_u32(x0b.wrapping_add(24u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t14, 36);
	let t16 = t13 * t15;
	res = t11 + t16;
	return res;
}

/// `drop_parts_drop_items_inner`.
pub(super) unsafe fn i2549f9352dd10381(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					t6 = i47ee47e1a735a2b7(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `sk_label_put`.
pub(super) unsafe fn i255d4ad9ce79d6e5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = eq64(x2, splat64(0u64));
	let t1 = t0 & live;
	if any(&t1) {
		return;
	}
	i188178ebc98745e2(l, lid0, live, x0);
	x3 = i1faac4a8ce5bb07b(l, lid0, live, x0, x1);
	let t2 = x0 + splat64(18768u64);
	let t3: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t4: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t5 = cat_w(t3, t4);
	let t6 = t2 + t5;
	let t7 = t6 + splat64(0u64.wrapping_mul(8u64));
	let t8 = lda_u64(t7, live);
	let t9 = eq64(t8, splat64((-1i64) as u64));
	let t10 = t9 & live;
	if any(&t10) {
		let t11 = x0 + splat64(56u64);
		let t12 = lda_u64(t11, live);
		let t13 = t12;
		let t14 = t12 + splat64(1u64);
		sta_u64(t11, live, t14);
	}
	let t15 = x0 + splat64(18768u64);
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t17: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t18 = cat_w(t16, t17);
	let t19 = t15 + t18;
	let t20 = t19 + splat64(0u64.wrapping_mul(8u64));
	sta_u64(t20, live, x1);
	let t21 = x0 + splat64(18768u64);
	let t22: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t23: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t24 = cat_w(t22, t23);
	let t25 = t21 + t24;
	let t26 = t25 + splat64(1u64.wrapping_mul(8u64));
	sta_u64(t26, live, x2);
	let t27 = x0 + splat64(64u64);
	let t28 = lda_u64(t27, live);
	let t29 = x2 * x2;
	let t30 = t28 + t29;
	sta_u64(t27, live, t30);
}

/// `phase_ranges`.
pub(super) unsafe fn i25d0fbc36e59ad03(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>) {
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x7, mut x8, mut x10, mut x11] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z2;
	x4 = t0;
	x5 = x3;
	x6 = t0;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words2(x4);
				let mut x4_j: u32 = t4[j];
				let t5 = words2(x5);
				let mut x5_j: u32 = t5[j];
				let t6 = words2(x6);
				let mut x6_j: u32 = t6[j];
				loop {
					if !(x5_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x6_j = x6_j.wrapping_add(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					x5_j = x5_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned());
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words2(x4);
				t8[j] = x4_j as u32;
				x4 = regs2(t8);
				let mut t9 = words2(x5);
				t9[j] = x5_j as u32;
				x5 = regs2(t9);
				let mut t10 = words2(x6);
				t10[j] = x6_j as u32;
				x6 = regs2(t10);
			}
			break;
		}
		let t11 = iota(x2i);
		let t12: R<2> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t13: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t14 = cat_w(lo(t12), lo(t13));
		let t15 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t14;
		let t16 = cat_w(lo(t15), hi(t15));
		let t17: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t18: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t19 = cat_w(t17, t18);
		let t20 = t16 + t19;
		let t21 = lda_u32(t20, t1);
		let t22 = cge_r(x5, t21);
		t1 = t1 & t22;
		if !any(&t1) { break; }
		let t23: R<2> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t24: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t25 = cat_w(lo(t23), lo(t24));
		let t26 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t25;
		let t27 = cat_w(lo(t26), hi(t26));
		let t28: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t29: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t30 = cat_w(t28, t29);
		let t31 = t27 + t30;
		let t32 = lda_u32(t31, t1);
		let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t39: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t1);
		let t43 = t32 * t42;
		let t44 = x6 + t43;
		x6 = bsl_r(t1, t44, x6);
		let t45: R<2> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t46: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t47 = cat_w(lo(t45), lo(t46));
		let t48 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t47;
		let t49 = cat_w(lo(t48), hi(t48));
		let t50: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t51: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t52 = cat_w(t50, t51);
		let t53 = t49 + t52;
		let t54 = lda_u32(t53, t1);
		let t55 = x5 - t54;
		x5 = bsl_r(t1, t55, x5);
		let t56 = x4;
		x4 = x4 - t1;
	}
	let t57 = iota(x2i);
	let t58: R<2> = R(core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36))));
	let t59: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36))));
	let t60 = cat_w(lo(t58), lo(t59));
	let t61 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t60;
	let t62 = cat_w(lo(t61), hi(t61));
	let t63: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
	let t64: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
	let t65 = cat_w(t63, t64);
	let t66 = t62 + t65;
	let t67 = lda_u32(t66, live);
	let t68 = x5 * t67;
	x6 = x6 + t68;
	x7 = splat64(9223372036854775807i64 as u64);
	x8 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	x9 = 0u32;
	let mut t69 = live;
	loop {
		let t70 = bits(&t69);
		if t70.count_ones() <= 2 {
			let mut t71 = t70;
			while t71 != 0 {
				let j = t71.trailing_zeros() as usize;
				t71 &= t71 - 1;
				let t72 = words2(x4);
				let mut x4_j: u32 = t72[j];
				let t73 = words2(x6);
				let mut x6_j: u32 = t73[j];
				let t74 = words4(x7);
				let mut x7_j: i64 = ((t74[8 + j] as u64) << 32 | t74[j] as u64) as i64;
				let t75 = words4(x8);
				let mut x8_j: i64 = ((t75[8 + j] as u64) << 32 | t75[j] as u64) as i64;
				let mut x9_j: u32 = x9;
				let t76 = words4(x10);
				let mut x10_j: i64 = ((t76[8 + j] as u64) << 32 | t76[j] as u64) as i64;
				let t77 = words4(x11);
				let mut x11_j: i64 = ((t77[8 + j] as u64) << 32 | t77[j] as u64) as i64;
				loop {
					if !(x9_j < ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x10_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
					let t78: i64;
					if ((x10_j) < (x7_j)) {
						t78 = x10_j;
					} else {
						t78 = x7_j;
					}
					x7_j = t78;
					let t79: i64;
					if ((x11_j) > (x8_j)) {
						t79 = x11_j;
					} else {
						t79 = x8_j;
					}
					x8_j = t79;
					let t80 = x9_j;
					x9_j = x9_j.wrapping_add(1u32);
				}
				let mut t81 = words4(x7);
				t81[j] = x7_j as u32;
				t81[8 + j] = (x7_j as u64 >> 32) as u32;
				x7 = regs4(t81);
				let mut t82 = words4(x8);
				t82[j] = x8_j as u32;
				t82[8 + j] = (x8_j as u64 >> 32) as u32;
				x8 = regs4(t82);
				let mut t83 = words4(x10);
				t83[j] = x10_j as u32;
				t83[8 + j] = (x10_j as u64 >> 32) as u32;
				x10 = regs4(t83);
				let mut t84 = words4(x11);
				t84[j] = x11_j as u32;
				t84[8 + j] = (x11_j as u64 >> 32) as u32;
				x11 = regs4(t84);
			}
			break;
		}
		let t85: R<2> = R(core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36))));
		let t86: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36))));
		let t87 = cat_w(lo(t85), lo(t86));
		let t88 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t87;
		let t89 = cat_w(lo(t88), hi(t88));
		let t90: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t91: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t92 = cat_w(t90, t91);
		let t93 = t89 + t92;
		let t94 = lda_u32(t93, t69);
		let t95 = splat(x9);
		let t96 = clt_r(t95, t94);
		t69 = t69 & t96;
		if !any(&t69) { break; }
		let t97 = iota(x1i);
		let t98 = ix_on(t69, t97);
		let t99 = ld_u64(x1b as *const u8, t98, 40);
		let t100 = ix_on(t69, t97);
		let t101 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t100, 40);
		let t102 = splat(x9);
		let t103 = x6 + t102;
		let t104 = splat(16u32);
		let t105 = t104 * t103;
		let t106 = t101 + t105;
		let t107: R<2> = lo(t106);
		let t108 = t99 + cat_w(t107, Z2);
		x10 = lda_u64(t108, t69);
		let t109 = ix_on(t69, t97);
		let t110 = ld_u64(x1b as *const u8, t109, 40);
		let t111 = ix_on(t69, t97);
		let t112 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t111, 40);
		let t113 = splat(x9);
		let t114 = x6 + t113;
		let t115 = t104 * t114;
		let t116 = t112 + t115;
		let t117 = splat(8u32);
		let t118 = t116 + t117;
		let t119: R<2> = lo(t118);
		let t120 = t110 + cat_w(t119, Z2);
		x11 = lda_u64(t120, t69);
		let t121 = lt64s(x10, x7);
		let mut t122 = Z4;
		let t123 = t69 & t121;
		let t124 = t69 & !t121;
		{
			t122 = bsl_w(t123, x10, t122);
		}
		{
			t122 = bsl_w(t124, x7, t122);
		}
		x7 = bsl_w(t69, t122, x7);
		let t125 = lt64s(x8, x11);
		let mut t126 = Z4;
		let t127 = t69 & t125;
		let t128 = t69 & !t125;
		{
			t126 = bsl_w(t127, x11, t126);
		}
		{
			t126 = bsl_w(t128, x8, t126);
		}
		x8 = bsl_w(t69, t126, x8);
		let t129 = t69 & live;
		let t130 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t131: R<2> = R(core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36))));
	let t132: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36))));
	let t133 = cat_w(lo(t131), lo(t132));
	let t134 = splat64(x2b as usize as u64) + t133;
	let t135 = cat_w(lo(t134), hi(t134));
	let t136: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
	let t137: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
	let t138 = cat_w(t136, t137);
	let t139 = t135 + t138;
	let t140 = lda_u32(t139, live);
	let t141 = splat(120u32);
	let t142 = t140 + t141;
	x12 = i1c43e472eaa43ec5(l, lid0, live, x0, t142, 8u32);
	let t143 = splat(16u32);
	let t144 = t143 * x5;
	let t145 = x12 + t144;
	let t146: R<2> = lo(t145);
	let t147 = x0 + cat_w(t146, Z2);
	sta_u64(t147, live, x7);
	let t148 = t143 * x5;
	let t149 = x12 + t148;
	let t150 = splat(8u32);
	let t151 = t149 + t150;
	let t152: R<2> = lo(t151);
	let t153 = x0 + cat_w(t152, Z2);
	sta_u64(t153, live, x8);
}

/// `names_of`.
pub(super) unsafe fn i267fe48157189c52(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 56]; 8] {
	let mut x3 = [[0u8; 56]; 8];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 56]; 8] = [[0u8; 56]; 8];
	if !any(&live) { return res; }
	x2 = i3cf1675c2f2643a6(l, lid0, live, x0, x1);
	let t0 = iebcc70526bc6c21e(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t2 = splat(41u32);
	let t3 = ceq_r(x2, t2);
	let t4 = splat(42u32);
	let t5 = ceq_r(x2, t4);
	let t6 = t3 | t5;
	let t7: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r])));
	let t8 = iota(0u32);
	let t9 = words2(t8);
	stj_u8(live, t7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t9[j] as usize * 56));
	let t10 = ix_on(live, t8);
	let t11 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t10, 56);
	let t12 = tst_r(t11, t11);
	let t13 = live & !t12;
	let mut t14: R<2> = t12;
	if any(&t13) {
		let t15 = splat(51u32);
		let t16 = cge_r(x2, t15);
		let t17 = t13 & t16;
		let mut t18: R<2> = t16;
		if any(&t17) {
			let t19 = i898261363f153483(l, lid0, t17, x0, x1);
			t18 = bsl_r(t17, t19, t18);
		}
		t14 = bsl_r(t13, t18, t14);
	}
	let t20: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r])));
	let t21 = words2(t8);
	stj_u8(live, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t21[j] as usize * 56));
	let t22 = i8bf1b7ddf9acd3a8(l, lid0, live, x0, x1, (x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
	let t23: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t22[r])));
	let t24 = words2(t8);
	stj_u8(live, t23, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t24[j] as usize * 56));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `sk_zigzag`.
#[inline]
pub(super) unsafe fn i26baeda43a1752b9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn i271331aeda7ab320(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ib0540f915d7f7f09(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `clif_f16_column`.
pub(super) unsafe fn i27659de0b5698625(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32, x3: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 40u32);
	let t1 = x3 * t0;
	let t2 = i04a02a0bfd8b94c1(l, lid0, live, x0, &mut (*x1), 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 4u32);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	let t6 = splat(1024u32);
	x5 = if09668606600aa7b(l, lid0, live, t5, t6);
	let t7 = i04a02a0bfd8b94c1(l, lid0, live, x0, &mut (*x1), x2);
	let t8 = x5 * t7;
	res = x4 + t8;
	return res;
}

/// `k0_doc`.
pub(super) unsafe fn i276c53702ee3d741(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: R<4>, x2: R<4>, x3: R<2>) -> [[u8; 168]; 8] {
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x3;
	let t2 = splat(1u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7: R<2> = lo(t6);
	let t8 = x1 + cat_w(t7, Z2);
	let t9 = lda_u64(t8, live);
	let t10: R<2> = lo(t9);
	let t11 = splat64(arg0 as usize as u64);
	let t12 = ia3e80698c8502d14(l, lid0, live, t11, t10);
	let t13 = t0 * x3;
	let t14 = splat(4u32);
	let t15 = t13 + t14;
	let t16 = t0 * t15;
	let t17 = t5 + t16;
	let t18: R<2> = lo(t17);
	let t19 = x1 + cat_w(t18, Z2);
	let t20 = lda_u64(t19, live);
	let t21 = t0 * x3;
	let t22 = splat(2u32);
	let t23 = t21 + t22;
	let t24 = t0 * t23;
	let t25 = t5 + t24;
	let t26: R<2> = lo(t25);
	let t27 = x1 + cat_w(t26, Z2);
	let t28 = lda_u64(t27, live);
	let t29: R<2> = lo(t28);
	let t30 = splat64(arg0 as usize as u64);
	let t31 = ia3e80698c8502d14(l, lid0, live, t30, t29);
	let t32 = t0 * x3;
	let t33 = splat(6u32);
	let t34 = t32 + t33;
	let t35 = t0 * t34;
	let t36 = t5 + t35;
	let t37: R<2> = lo(t36);
	let t38 = x1 + cat_w(t37, Z2);
	let t39 = lda_u64(t38, live);
	let t40 = t0 * x3;
	let t41 = splat(3u32);
	let t42 = t40 + t41;
	let t43 = t0 * t42;
	let t44 = t5 + t43;
	let t45: R<2> = lo(t44);
	let t46 = x1 + cat_w(t45, Z2);
	let t47 = lda_u64(t46, live);
	let t48: R<2> = lo(t47);
	let t49 = splat64(arg0 as usize as u64);
	let t50 = ia3e80698c8502d14(l, lid0, live, t49, t48);
	let t51 = i4c8fadfa41542ed9(l, lid0, live, t12, t20, t31, t39, t50, x2);
	for j in 0..8 { { res[j] = (((t51.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i28072e6f0fb5bd6e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i4c5515736cf5a08c(l, lid0, live, x0, x1, x2);
	let t1 = i4f33b62979af996e(l, lid0, live, x0, t0);
	res = ie9711a7bc2548ad6(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

