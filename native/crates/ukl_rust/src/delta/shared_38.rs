//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_mode`.
pub(super) unsafe fn ib7f1fe7e476a0962(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<4>, x3: R<2>) -> R<4> {
	let [mut x5, mut x6, mut x7, mut x8, mut x9] = [Z2; 5];
	let [mut x4, mut x10, mut x11] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t2 = addrs_w(x4, live);
	x5 = i64766a7a4af7cd88(l, lid0, live, x4, x3);
	x6 = i8948885df89372e9(l, lid0, live, x1);
	let t3 = Z2;
	x7 = ia1359a0fdae0f49b(l, lid0, live, x3, t3);
	let t4 = i6fc59f1b4ef46230(l, lid0, live, x4, x7);
	let t5 = live & t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7 = ifa174407eeada987(l, lid0, t5, x0b, x0i, x1, x2, x7);
		let t8 = ne64(t7, x2);
		t6 = bsl_r(t5, t8, t6);
	}
	let t9 = live & t6;
	{
		let t10 = splat64(0u64.wrapping_shl(32u64 as u32));
		res = bsl_w(t9, t10, res);
		live = live & !t9;
	}
	if any(&live) {
		let t11 = splat(6u32);
		let t12 = ceq_r(x5, t11);
		let t13 = live & t12;
		{
			let t14 = splat64(1u64.wrapping_shl(32u64 as u32));
			res = bsl_w(t13, t14, res);
			live = live & !t13;
		}
		if any(&live) {
			let t15 = splat(2u32);
			let t16 = ceq_r(x5, t15);
			let mut t17 = Z2;
			let t18 = live & t16;
			let t19 = live & !t16;
			{
				let t20 = splat(3u32);
				t17 = bsl_r(t18, t20, t17);
			}
			{
				let t21 = splat(3u32);
				let t22 = ceq_r(x5, t21);
				let mut t23 = Z2;
				let t24 = t19 & t22;
				let t25 = t19 & !t22;
				{
					t23 = bsl_r(t24, t15, t23);
				}
				{
					let t26 = splat(1u32);
					t23 = bsl_r(t25, t26, t23);
				}
				t17 = bsl_r(t19, t23, t17);
			}
			let t27: R<2>;
			let t28 = bits(&live);
			if t28.count_ones() <= 2 {
				let t29 = words2(x3);
				let t30 = words2(t17);
				let mut t31 = [0u32; 8];
				let mut t32 = t28;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = i810d499c41928af9(l, lid0, splat(u32::MAX), t29[j], t30[j]);
					t31[j] = t33;
				}
				t27 = regs2(t31);
			} else {
				t27 = ia1359a0fdae0f49b(l, lid0, live, x3, t17);
			}
			x8 = t27;
			let t34: R<2>;
			let t35 = bits(&live);
			if t35.count_ones() <= 2 {
				let t36 = words2(x3);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i810d499c41928af9(l, lid0, splat(u32::MAX), t36[j], 1u32);
					t37[j] = t39;
				}
				t34 = regs2(t37);
			} else {
				let t40 = splat(1u32);
				t34 = ia1359a0fdae0f49b(l, lid0, live, x3, t40);
			}
			x9 = t34;
			let t41: R<2>;
			let t42 = bits(&live);
			if t42.count_ones() <= 2 {
				let t43 = words4(x4);
				let t44 = words2(x8);
				let mut t45 = [0u32; 8];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j]);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t41 = regs2(t45);
			} else {
				t41 = i6fc59f1b4ef46230(l, lid0, live, x4, x8);
			}
			let t48 = live & t41;
			if any(&t48) {
				x10 = ifa174407eeada987(l, lid0, t48, x0b, x0i, x1, x2, x8);
				let t49 = lt64s(x10, splat64(0i64 as u64));
				let t50: R<2> = lo(x6);
				let t51 = ge64s(x10, cat_w(t50, Z2));
				let t52 = t49 | t51;
				let t53 = t48 & t52;
				{
					let t54 = splat64(0u64.wrapping_shl(32u64 as u32));
					res = bsl_w(t53, t54, res);
					live = live & !t53;
				}
				let t55 = t48 & live;
				if any(&t55) {
					let t56 = splat64(1u64.wrapping_shl(32u64 as u32)) | x10;
					res = bsl_w(t55, t56, res);
					live = live & !t55;
				}
			}
			if any(&live) {
				let t57 = ceq_r(x5, t15);
				let t58 = splat(3u32);
				let t59 = ceq_r(x5, t58);
				let t60 = t57 | t59;
				let t61 = live & t60;
				let mut t62: R<2> = t60;
				if any(&t61) {
					let t63: R<2>;
					let t64 = bits(&t61);
					if t64.count_ones() <= 2 {
						let t65 = words4(x4);
						let t66 = words2(x9);
						let mut t67 = [0u32; 8];
						let mut t68 = t64;
						while t68 != 0 {
							let j = t68.trailing_zeros() as usize;
							t68 &= t68 - 1;
							let t69 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j]);
							t67[j] = if t69 { u32::MAX } else { 0 };
						}
						t63 = regs2(t67);
					} else {
						t63 = i6fc59f1b4ef46230(l, lid0, t61, x4, x9);
					}
					t62 = bsl_r(t61, t63, t62);
				}
				let t70 = live & t62;
				if any(&t70) {
					x11 = ifa174407eeada987(l, lid0, t70, x0b, x0i, x1, x2, x9);
					let t71 = lt64s(x11, splat64(0i64 as u64));
					let t72: R<2> = lo(x6);
					let t73 = ge64s(x11, cat_w(t72, Z2));
					let t74 = t71 | t73;
					let t75 = t70 & t74;
					{
						let t76 = splat64(0u64.wrapping_shl(32u64 as u32));
						res = bsl_w(t75, t76, res);
						live = live & !t75;
					}
					let t77 = t70 & live;
					if any(&t77) {
						let t78 = splat64(2u64.wrapping_shl(32u64 as u32)) | x11;
						res = bsl_w(t77, t78, res);
						live = live & !t77;
					}
				}
				if any(&live) {
					let t79 = ceq_r(x6, t3);
					let mut t80 = Z2;
					let t81 = live & t79;
					let t82 = live & !t79;
					{
						t80 = bsl_r(t81, t3, t80);
					}
					{
						t80 = bsl_r(t82, t58, t80);
					}
					let t83: R<2> = lo(t80);
					let t84 = shl64(cat_w(t83, Z2), 32u64 as u32);
					res = bsl_w(live, t84, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `wv_xemit`.
pub(super) unsafe fn ib7f2e7b5b4ac997c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>, x6: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ne64(x4, splat64(0u64));
	let t1 = t0 & live;
	if any(&t1) {
		let t2 = iota(x0i);
		let t3 = ix_on(live, t2);
		let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 144);
		let t5 = ix_on(live, t2);
		let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 144);
		let t7 = x5 + x6;
		let t8 = ix_on(live, t2);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 144);
		let t10 = ic0feac778f5355a9(l, lid0, live, t9, x1);
		i3256699002eb6545(l, lid0, live, t4, t6, x4, t7, x3, t10, x2);
	}
	let t11 = splat(1u32);
	res = x6 + t11;
	return res;
}

/// `wave_join_count_items_inner`.
pub(super) unsafe fn ib80abbcf6e4aab79(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iae8215d675dc0086(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iae8215d675dc0086(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `blob_find`.
pub(super) unsafe fn ib8117bf709446754(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4 = [0u8; 208];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i5d3e5b9508453e67(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	if any(&live) { core::ptr::copy(t1.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 208); }
	x5 = ic56f4d4f12c3aa54(l, lid0, live, x4.as_mut_ptr() as *const u8);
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
			let t9 = i7af82ce024da0ea3(l, lid0, t6, x0, x1, x5, t8);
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
			let t18 = i7af82ce024da0ea3(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<2> = lo(t18);
			(*x3)[0] = bsl_r(t16, t19, (*x3)[0]);
			let t20 = splat(5u32);
			let t21 = i7af82ce024da0ea3(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<2> = lo(t21);
			(*x3)[1] = bsl_r(t16, t22, (*x3)[1]);
			let t23 = splat(6u32);
			let t24 = i7af82ce024da0ea3(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[2] = bsl_r(t16, t25, (*x3)[2]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t26, res);
			live = live & !t16;
		}
		let t27 = t2 & live;
		let t28 = ic56f4d4f12c3aa54(l, lid0, t27, x4.as_mut_ptr() as *const u8);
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

/// `probe_cmp_at`.
#[inline]
pub(super) unsafe fn ib8193e403f19066f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + splat64(16u64);
	let t1 = if3e458982472362b(l, lid0, live, x0, x1);
	res = idebf8c16cad4443a(l, lid0, live, x0, t0, t1, x2);
	return res;
}

/// `uglycl_op`.
pub(super) unsafe fn ib822cb8e5903bb85(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: u32 = match x0 { 4u32 => 0u32, 5u32 => 1u32, 6u32 => 2u32, 7u32 => 3u32, 8u32 => 4u32, 9u32 => 5u32, 10u32 => 6u32, 11u32 => 7u32, 12u32 => 8u32, 13u32 => 9u32, 14u32 => 10u32, 15u32 => 11u32, 16u32 => 12u32, 17u32 => 13u32, 18u32 => 14u32, _ => 15u32 };
	't1: {
		if t0 <= 0u32 {
			res = x1 + x2;
			return res;
		}
		if t0 <= 1u32 {
			res = x1 - x2;
			return res;
		}
		if t0 <= 2u32 {
			res = x1 * x2;
			return res;
		}
		if t0 <= 3u32 {
			let t2 = Z2;
			let t3 = ceq_r(x2, t2);
			let mut t4 = Z2;
			let t5 = live & t3;
			let t6 = live & !t3;
			{
				t4 = bsl_r(t5, t2, t4);
			}
			{
				let mut t7x = [0u32; 8];
				let mut t7y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), x2[r]); }
				for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
				let t8: R<2> = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
				t4 = bsl_r(t6, t8, t4);
			}
			res = t4;
			return res;
		}
		if t0 <= 4u32 {
			let t9 = Z2;
			let t10 = ceq_r(x2, t9);
			let mut t11 = Z2;
			let t12 = live & t10;
			let t13 = live & !t10;
			{
				t11 = bsl_r(t12, t9, t11);
			}
			{
				let mut t14x = [0u32; 8];
				let mut t14y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t14x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t14y.as_mut_ptr().add(4 * r), x2[r]); }
				for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_div(t14y[j] as u32).unwrap_or(0) as u32; }
				let t15: R<2> = R([vld1q_u32(t14x.as_ptr().add(0)), vld1q_u32(t14x.as_ptr().add(4))]);
				let mut t16x = [0u32; 8];
				let mut t16y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t16x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t16y.as_mut_ptr().add(4 * r), x2[r]); }
				for j in 0..8 { t16x[j] = (t16x[j] as u32).checked_rem(t16y[j] as u32).unwrap_or(0) as u32; }
				let t17: R<2> = R([vld1q_u32(t16x.as_ptr().add(0)), vld1q_u32(t16x.as_ptr().add(4))]);
				let t18 = cne_r(t17, t9);
				let mut t19 = Z2;
				let t20 = t13 & t18;
				let t21 = t13 & !t18;
				{
					let t22 = splat(1u32);
					t19 = bsl_r(t20, t22, t19);
				}
				{
					t19 = bsl_r(t21, t9, t19);
				}
				let t23 = t15 + t19;
				t11 = bsl_r(t13, t23, t11);
			}
			res = t11;
			return res;
		}
		if t0 <= 5u32 {
			let t24 = clt_r(x1, x2);
			let mut t25 = Z2;
			let t26 = live & t24;
			let t27 = live & !t24;
			{
				t25 = bsl_r(t26, x1, t25);
			}
			{
				t25 = bsl_r(t27, x2, t25);
			}
			res = t25;
			return res;
		}
		if t0 <= 6u32 {
			let t28 = cgt_r(x1, x2);
			let mut t29 = Z2;
			let t30 = live & t28;
			let t31 = live & !t28;
			{
				t29 = bsl_r(t30, x1, t29);
			}
			{
				t29 = bsl_r(t31, x2, t29);
			}
			res = t29;
			return res;
		}
		if t0 <= 7u32 {
			let t32 = clt_r(x1, x2);
			let mut t33 = Z2;
			let t34 = live & t32;
			let t35 = live & !t32;
			{
				let t36 = splat(1u32);
				t33 = bsl_r(t34, t36, t33);
			}
			{
				let t37 = Z2;
				t33 = bsl_r(t35, t37, t33);
			}
			res = t33;
			return res;
		}
		if t0 <= 8u32 {
			let t38 = cle_r(x1, x2);
			let mut t39 = Z2;
			let t40 = live & t38;
			let t41 = live & !t38;
			{
				let t42 = splat(1u32);
				t39 = bsl_r(t40, t42, t39);
			}
			{
				let t43 = Z2;
				t39 = bsl_r(t41, t43, t39);
			}
			res = t39;
			return res;
		}
		if t0 <= 9u32 {
			let t44 = ceq_r(x1, x2);
			let mut t45 = Z2;
			let t46 = live & t44;
			let t47 = live & !t44;
			{
				let t48 = splat(1u32);
				t45 = bsl_r(t46, t48, t45);
			}
			{
				let t49 = Z2;
				t45 = bsl_r(t47, t49, t45);
			}
			res = t45;
			return res;
		}
		if t0 <= 10u32 {
			let t50 = cne_r(x1, x2);
			let mut t51 = Z2;
			let t52 = live & t50;
			let t53 = live & !t50;
			{
				let t54 = splat(1u32);
				t51 = bsl_r(t52, t54, t51);
			}
			{
				let t55 = Z2;
				t51 = bsl_r(t53, t55, t51);
			}
			res = t51;
			return res;
		}
		if t0 <= 11u32 {
			let t56 = cgt_r(x1, x2);
			let mut t57 = Z2;
			let t58 = live & t56;
			let t59 = live & !t56;
			{
				let t60 = splat(1u32);
				t57 = bsl_r(t58, t60, t57);
			}
			{
				let t61 = Z2;
				t57 = bsl_r(t59, t61, t57);
			}
			res = t57;
			return res;
		}
		if t0 <= 12u32 {
			let t62 = cge_r(x1, x2);
			let mut t63 = Z2;
			let t64 = live & t62;
			let t65 = live & !t62;
			{
				let t66 = splat(1u32);
				t63 = bsl_r(t64, t66, t63);
			}
			{
				let t67 = Z2;
				t63 = bsl_r(t65, t67, t63);
			}
			res = t63;
			return res;
		}
		if t0 <= 13u32 {
			let t68 = Z2;
			let t69 = cne_r(x1, t68);
			let t70 = cne_r(x2, t68);
			let t71 = t69 & t70;
			let mut t72 = Z2;
			let t73 = live & t71;
			let t74 = live & !t71;
			{
				let t75 = splat(1u32);
				t72 = bsl_r(t73, t75, t72);
			}
			{
				t72 = bsl_r(t74, t68, t72);
			}
			res = t72;
			return res;
		}
		if t0 <= 14u32 {
			let t76 = Z2;
			let t77 = cne_r(x1, t76);
			let t78 = cne_r(x2, t76);
			let t79 = t77 | t78;
			let mut t80 = Z2;
			let t81 = live & t79;
			let t82 = live & !t79;
			{
				let t83 = splat(1u32);
				t80 = bsl_r(t81, t83, t80);
			}
			{
				t80 = bsl_r(t82, t76, t80);
			}
			res = t80;
			return res;
		}
		if t0 <= 15u32 {
			res = Z2;
			return res;
		}
	}
	res
}

/// `wv_down`.
#[inline]
pub(super) unsafe fn ib83cb564d102eddc(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(6u32);
	res = cne_r(x0, t0);
	return res;
}

/// `wv_px_chains`.
#[inline]
pub(super) unsafe fn ib846f7897e457be9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(552usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(560usize) as *const u32).read_unaligned());
	return res;
}

/// `delta_instance`.
pub(super) unsafe fn ib87c6892dfcb26ac(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i17446045e25d06db(l, lid0, arg5, x1);
	x3 = t0.wrapping_add(3u64.wrapping_mul(4u64) as usize);
	if ((x2) >= ((x3.wrapping_add((((a0) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
		res = 4294967295u32;
		return res;
	}
	x4 = 0u32;
	loop {
		if !((x3.wrapping_add((x4.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() <= x2) { break; }
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `wv_pcol`.
pub(super) unsafe fn ib88a51519cfe81f0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
    let a0: u32 = (x0.wrapping_add(100usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(116usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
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
				let t5 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), a1, a0);
				t3[j] = t5;
			}
			t1 = regs2(t3);
		} else {
			let t6 = i39bde8eeb991a296(l, lid0, t0, a1, a0);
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
				let t13 = i810d499c41928af9(l, lid0, splat(u32::MAX), a0, x2);
				t11[j] = t13;
			}
			t9 = regs2(t11);
		} else {
			let t14 = i810d499c41928af9(l, lid0, t0, a0, x2);
			t9 = splat(t14);
		}
		x3 = t9;
		let t15 = splat(4u32);
		let t16 = x3 + t15;
		let t17 = ix_on(t0, t16);
		x4 = ld_u32(a1 as *const u8, t17, 1);
		let t18 = ix_on(t0, x3);
		let t19 = ld_u32(a1 as *const u8, t18, 1);
		let t20 = splat(2u32);
		let t21 = ceq_r(t19, t20);
		let t22 = splat(255u32);
		let t23 = x4 & t22;
		let t24 = splat(a2);
		let t25 = ceq_r(t23, t24);
		let t26 = t21 & t25;
		let t27: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
		let t28 = t27 & t22;
		let t29 = splat(x1);
		let t30 = ceq_r(t28, t29);
		let t31 = t26 & t30;
		let t32 = t0 & t31;
		{
			let t33 = splat(x2);
			res = bsl_r(t32, t33, res);
			live = live & !t32;
		}
		let t34 = t0 & live;
		let t35 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t36 = splat(4294967295u32);
		res = bsl_r(live, t36, res);
		live = live & !live;
	}
	res
}

/// `intern_hash_items_n`.
#[inline]
pub(super) unsafe fn ib89fb683a8e2a432(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6_16: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6_16 = (x2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i020a41f1fc91f3cf(l, lid0, live, t0.wrapping_add(x6_16 as usize), 24u64);
	return res;
}

/// `st_grouped`.
pub(super) unsafe fn ib8b2640ec058dfff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1 = x1 + t0;
	let t2 = ix_on(live, t1);
	let t3 = ld_u32(x0 as *const u8, t2, 1);
	let t4 = splat(234881024u32);
	let t5 = t3 & t4;
	x2 = R(core::array::from_fn(|r| vshlq_u32(t5[r], vnegq_s32(vdupq_n_s32((25u32 & 31) as i32)))));
	let t6 = splat64(x0 as usize as u64);
	let t7 = i57573a10148c7564(l, lid0, live, t6, x1);
	let t8 = splat(6u32);
	let t9 = ceq_r(t7, t8);
	let t10 = splat(1u32);
	let t11 = ceq_r(x2, t10);
	let t12 = splat(2u32);
	let t13 = ceq_r(x2, t12);
	let t14 = t11 | t13;
	res = t9 & t14;
	return res;
}

/// `enc_slope`.
pub(super) unsafe fn ib8bc61976d86f639(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let mut x4 = Z2;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x3_0, mut x3_8] = [Z4; 9];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(2u32);
	let t1 = clt_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat64(0i64 as u64);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = i0caa3a6fe68377b0(l, lid0, live, x1);
		let t5 = i0caa3a6fe68377b0(l, lid0, live, x0);
		let t6 = i7e40a0e4af61aa62(l, lid0, live, t4.as_ptr() as *const u8, 0u32, t5.as_ptr() as *const u8, 0u32);
		let t7 = iota(0u32);
		let t8 = ix_on(live, t7);
		x3_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t8, 16);
		let t9 = ix_on(live, t7);
		x3_8 = ld_u64((t6.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 16);
		x4 = lt64s(x3_8, splat64(0i64 as u64));
		let t10 = ic5cb638050d1e405(l, lid0, live, 0i64);
		let mut t11 = [[0u8; 16]; 8];
		let t12 = words4(x3_0);
		let t13 = words4(x3_8);
		for j in 0..8 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[8 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[8 + j] as u64) << 32 | t13[j] as u64) as i64); }
		let t14 = i644e1716fd2271c0(l, lid0, live, t10.as_ptr(), t11.as_ptr() as *const u8, 0u32);
		let mut t15 = [[0u8; 16]; 8];
		let t16 = words4(x3_0);
		let t17 = words4(x3_8);
		for j in 0..8 { (t15[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t16[8 + j] as u64) << 32 | t16[j] as u64); (t15[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64); }
		let t18 = i9725f55a1aebd758(l, lid0, live, x4, t14.as_ptr() as *const u8, 0u32, t15.as_ptr() as *const u8, 0u32);
		let t19 = ix_on(live, t7);
		x3_0 = ld_u64((t18.as_ptr() as *const u8) as *const u8, t19, 16);
		let t20 = ix_on(live, t7);
		x3_8 = ld_u64((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8, t20, 16);
		let t21 = splat(1u32);
		let t22 = x2 - t21;
		x5 = cat_w(lo(t22), Z2);
		x6 = shl64(x3_0, 16u64 as u32);
		x7 = shr64(x3_0, 48u64 as u32);
		let (mut t23xl, mut t23xh, mut t23yl, mut t23yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t23xl.as_mut_ptr().add(0), x7[0]); vst1q_u32(t23xh.as_mut_ptr().add(0), x7[2]); vst1q_u32(t23yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t23yh.as_mut_ptr().add(0), x5[2]);
		vst1q_u32(t23xl.as_mut_ptr().add(4), x7[1]); vst1q_u32(t23xh.as_mut_ptr().add(4), x7[3]); vst1q_u32(t23yl.as_mut_ptr().add(4), x5[1]); vst1q_u32(t23yh.as_mut_ptr().add(4), x5[3]);
		for j in 0..8 { let q = (((t23xh[j] as u64) << 32 | t23xl[j] as u64) as u64).checked_rem(((t23yh[j] as u64) << 32 | t23yl[j] as u64) as u64).unwrap_or(0) as u64; t23xl[j] = q as u32; t23xh[j] = (q >> 32) as u32; }
		let t24: R<2> = R([vld1q_u32(t23xl.as_ptr().add(0)), vld1q_u32(t23xl.as_ptr().add(4))]);
		let t25: R<2> = R([vld1q_u32(t23xh.as_ptr().add(0)), vld1q_u32(t23xh.as_ptr().add(4))]);
		x8 = cat_w(t24, t25);
		let t26 = shl64(x8, 32u64 as u32);
		let t27 = shr64(x6, 32u64 as u32);
		x9 = t26 | t27;
		let (mut t28xl, mut t28xh, mut t28yl, mut t28yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t28xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t28xh.as_mut_ptr().add(0), x9[2]); vst1q_u32(t28yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t28yh.as_mut_ptr().add(0), x5[2]);
		vst1q_u32(t28xl.as_mut_ptr().add(4), x9[1]); vst1q_u32(t28xh.as_mut_ptr().add(4), x9[3]); vst1q_u32(t28yl.as_mut_ptr().add(4), x5[1]); vst1q_u32(t28yh.as_mut_ptr().add(4), x5[3]);
		for j in 0..8 { let q = (((t28xh[j] as u64) << 32 | t28xl[j] as u64) as u64).checked_div(((t28yh[j] as u64) << 32 | t28yl[j] as u64) as u64).unwrap_or(0) as u64; t28xl[j] = q as u32; t28xh[j] = (q >> 32) as u32; }
		let t29: R<2> = R([vld1q_u32(t28xl.as_ptr().add(0)), vld1q_u32(t28xl.as_ptr().add(4))]);
		let t30: R<2> = R([vld1q_u32(t28xh.as_ptr().add(0)), vld1q_u32(t28xh.as_ptr().add(4))]);
		x10 = cat_w(t29, t30);
		let (mut t31xl, mut t31xh, mut t31yl, mut t31yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t31xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t31xh.as_mut_ptr().add(0), x9[2]); vst1q_u32(t31yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t31yh.as_mut_ptr().add(0), x5[2]);
		vst1q_u32(t31xl.as_mut_ptr().add(4), x9[1]); vst1q_u32(t31xh.as_mut_ptr().add(4), x9[3]); vst1q_u32(t31yl.as_mut_ptr().add(4), x5[1]); vst1q_u32(t31yh.as_mut_ptr().add(4), x5[3]);
		for j in 0..8 { let q = (((t31xh[j] as u64) << 32 | t31xl[j] as u64) as u64).checked_rem(((t31yh[j] as u64) << 32 | t31yl[j] as u64) as u64).unwrap_or(0) as u64; t31xl[j] = q as u32; t31xh[j] = (q >> 32) as u32; }
		let t32: R<2> = R([vld1q_u32(t31xl.as_ptr().add(0)), vld1q_u32(t31xl.as_ptr().add(4))]);
		let t33: R<2> = R([vld1q_u32(t31xh.as_ptr().add(0)), vld1q_u32(t31xh.as_ptr().add(4))]);
		x8 = cat_w(t32, t33);
		let t34 = shl64(x8, 32u64 as u32);
		let t35 = splat(4294967295u32);
		let t36 = lo(x6) & t35;
		x9 = t34 | cat_w(t36, Z2);
		let t37 = shl64(x10, 32u64 as u32);
		let (mut t38xl, mut t38xh, mut t38yl, mut t38yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t38xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t38xh.as_mut_ptr().add(0), x9[2]); vst1q_u32(t38yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t38yh.as_mut_ptr().add(0), x5[2]);
		vst1q_u32(t38xl.as_mut_ptr().add(4), x9[1]); vst1q_u32(t38xh.as_mut_ptr().add(4), x9[3]); vst1q_u32(t38yl.as_mut_ptr().add(4), x5[1]); vst1q_u32(t38yh.as_mut_ptr().add(4), x5[3]);
		for j in 0..8 { let q = (((t38xh[j] as u64) << 32 | t38xl[j] as u64) as u64).checked_div(((t38yh[j] as u64) << 32 | t38yl[j] as u64) as u64).unwrap_or(0) as u64; t38xl[j] = q as u32; t38xh[j] = (q >> 32) as u32; }
		let t39: R<2> = R([vld1q_u32(t38xl.as_ptr().add(0)), vld1q_u32(t38xl.as_ptr().add(4))]);
		let t40: R<2> = R([vld1q_u32(t38xh.as_ptr().add(0)), vld1q_u32(t38xh.as_ptr().add(4))]);
		let t41 = cat_w(t39, t40);
		x11 = t37 | t41;
		let mut t42 = Z4;
		let t43 = live & x4;
		let t44 = live & !x4;
		{
			let t45 = splat64(0u64) - x11;
			t42 = bsl_w(t43, t45, t42);
		}
		{
			t42 = bsl_w(t44, x11, t42);
		}
		res = bsl_w(live, t42, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_parent`.
pub(super) unsafe fn ib8e24ae35c41914d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = ica222af4a3011d51(l, lid0, live, x0, x1, x2);
	let mut t0 = live;
	loop {
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2> = lo(x3);
		let t4: R<4>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = words2(t3);
			let mut t7 = [0u32; 16];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ica222af4a3011d51(l, lid0, splat(u32::MAX), x0, x1, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
				t7[8 + j] = vgetq_lane_u32::<0>(t9[2]);
			}
			t4 = regs4(t7);
		} else {
			let t10 = splat64(x0 as usize as u64);
			let t11 = splat64(x1 as usize as u64);
			t4 = i39a1122d2c39b2db(l, lid0, t0, t10, t11, t3);
		}
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `wave_head_claim_inner`.
pub(super) unsafe fn ib8e5f46c9b985a9f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x33 = [[0u8; 24]; 8];
	let mut x37 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x32: u32 = 0;
	let [mut x19, mut x20, mut x23, mut x24, mut x25, mut x26, mut x27, mut x30, mut x31, mut x34, mut x35, mut x36, mut x38, mut x39] = [Z2; 14];
	let mut x29 = Z4;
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i3440cf059c1b5924(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32(x15 as *const u8, t14, 1);
		let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(t15[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t17 = splat(6u32);
		let t18 = cne_r(t16, t17);
		let t19 = live & t18;
		{
			live = live & !t19;
		}
		if any(&live) {
			x17 = (arg2 as *const u32).read_unaligned();
			x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x19 = i6c3538c2df6a1f50(l, lid0, live, x11, x14, x15, t0, x17);
			let t20 = splat64(x15 as usize as u64);
			let t21 = Z2;
			let t22 = i3440cf059c1b5924(l, lid0, live, t20, t0, t21);
			let t23 = ix_on(live, t22);
			let t24 = ld_u32(x15 as *const u8, t23, 1);
			let t25 = splat64(x11 as usize as u64);
			let t26 = splat(x17);
			x20 = iff65a2ae1240dfca(l, lid0, live, t25, t24, t26);
			x21 = (x16.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
			let t27 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t30 = ibd9704073a446717(l, lid0, live, arg1, t27, t28, 5u32, x18, 2u32, t29);
			let t31 = splat64(x15 as usize as u64);
			let t32 = splat(2u32);
			let t33 = i3440cf059c1b5924(l, lid0, live, t31, t0, t32);
			let t34 = ix_on(live, t33);
			x23 = ld_u32(x15 as *const u8, t34, 1);
			let t35 = ifbe57e5b4724ae5a(l, lid0, live, x11, x14, x15, t0, x17);
			let t36 = splat(4294967295u32);
			x24 = cne_r(t35, t36);
			x25 = ieeba178c1462ca13(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t37 = i7fa794a9b0c89d4f(l, lid0, live, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x25);
			let t38 = splat(x21);
			x26 = t37 & t38;
			x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x28 = 0u32;
			let mut t39 = live;
			let mut t40 = Z2;
			loop {
				let t41 = splat(if x28 <= x21 { u32::MAX } else { 0 });
				t39 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t39[r], t40[r]), t41[r])));
				if !any(&t39) { break; }
				let t42 = splat(16u32);
				let t43 = t42 * x26;
				let t44: R<2> = lo(t43);
				let t45 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t44, Z2);
				x29 = cat_w(lo(t45), hi(t45));
				let t46 = addrs_w(x29, t39);
				let t47: R<2>;
				let t48 = bits(&t39);
				if t48.count_ones() <= 2 {
					let t49 = words4(x29);
					let mut t50 = [0u32; 8];
					let mut t51 = t48;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8);
						t50[j] = t52;
					}
					t47 = regs2(t50);
				} else {
					t47 = ib6e985dd9d3ad122(l, lid0, t39, x29);
				}
				x30 = t47;
				let t53 = ceq_r(x30, t21);
				let t54 = t39 & t53;
				{
					let t55 = iota(x10.wrapping_add(1u32));
					let t56 = ife9d57c6dc79fc4e(l, lid0, t54, x29, t21, t55);
					x30 = bsl_r(t54, t56, x30);
				}
				let t57 = ceq_r(x30, t21);
				let t58 = t39 & t57;
				if any(&t58) {
					let t59 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x27 = bsl_r(t58, t59, x27);
					let t60: R<2>;
					let t61 = bits(&t58);
					if t61.count_ones() <= 2 {
						let t62 = words2(x26);
						let mut t63 = [0u32; 8];
						let mut t64 = t61;
						while t64 != 0 {
							let j = t64.trailing_zeros() as usize;
							t64 &= t64 - 1;
							let t65 = i13babbf6d7dbc257(l, lid0, splat(u32::MAX), x16, t62[j]);
							t63[j] = t65;
						}
						t60 = regs2(t63);
					} else {
						t60 = i398b978bd722342d(l, lid0, t58, x16, x26);
					}
					x31 = t60;
					x32 = 0u32;
					let mut t66 = t58;
					loop {
						let t67: R<2>;
						let t68 = bits(&t66);
						if t68.count_ones() <= 2 {
							let t69 = words2(x20);
							let mut t70 = [0u32; 8];
							let mut t71 = t68;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = i77d7cf80b0d45d07(l, lid0, splat(u32::MAX), x11, t69[j]);
								t70[j] = t72;
							}
							t67 = regs2(t70);
						} else {
							t67 = i6ef72e7722b16952(l, lid0, t66, x11, x20);
						}
						let t73 = splat(x32);
						let t74 = clt_r(t73, t67);
						t66 = t66 & t74;
						if !any(&t66) { break; }
						let t75 = splat(x32);
						let t76 = i67ad9ae54794c913(l, lid0, t66, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, t75);
						let t77 = splat(8u32.wrapping_mul(x32));
						let t78 = x31 + t77;
						let t79 = words2(t78);
						stj_u64(t66, t76, |j| (x16 as *mut u8).add(t79[j] as usize * 1));
						let t80 = t66 & live;
						let t81 = x32;
						x32 = x32.wrapping_add(1u32);
					}
					t40 = t40 | t58;
				}
				let t82: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t39[r], live[r]), t40[r])));
				if any(&t82) {
					let t83 = splat(1u32);
					let t84 = x30 - t83;
					let t85 = i230cc2230894f140(l, lid0, t82, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x25, t84, x17, x18);
					let t86 = t82 & t85;
					if any(&t86) {
						t40 = t40 | t86;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t82[r], live[r]), t40[r])));
					if any(&t87) {
						let t88 = x26 + t83;
						let t89 = splat(x21);
						let t90 = t88 & t89;
						x26 = bsl_r(t87, t90, x26);
					}
				}
				let t91: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t39[r], live[r]), t40[r])));
				let t92 = x28;
				x28 = x28.wrapping_add(1u32);
			}
			let t93 = i2c4a0846d7bd5a1c(l, lid0, live, x11, x14, x15, t0, x17, x18, x33.as_mut_ptr() as *const u8, 0u32);
			let t94 = live & t93;
			if any(&t94) {
				i9772d7e46097a363(l, lid0, t94, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, x16, t0, x20, x33.as_mut_ptr() as *const u8, 0u32, x17, x18);
			}
			let t95 = ib8b2640ec058dfff(l, lid0, live, x11, x20);
			let t96 = live & t95;
			if any(&t96) {
				let t97 = splat(4u32);
				let t98 = t97 * x26;
				let t99 = splat(1u32);
				let t100 = t98 + t99;
				let t101 = t97 * t100;
				let t102 = splat(384u32);
				let t103 = t102 + t101;
				let t104 = sx64(x23);
				let t105: R<2>;
				let t106 = bits(&t96);
				if t106.count_ones() <= 2 {
					let t107 = words2(x20);
					let mut t108 = [0u32; 8];
					let mut t109 = t106;
					while t109 != 0 {
						let j = t109.trailing_zeros() as usize;
						t109 &= t109 - 1;
						let t110 = i77d7cf80b0d45d07(l, lid0, splat(u32::MAX), x11, t107[j]);
						t108[j] = t110;
					}
					t105 = regs2(t108);
				} else {
					t105 = i6ef72e7722b16952(l, lid0, t96, x11, x20);
				}
				let t111 = i67ad9ae54794c913(l, lid0, t96, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, t105);
				let t112 = t104 * t111;
				i62f2dafeb9c2e57b(l, lid0, t96, x16, t103, t112);
				x34 = bsl_r(t96, x27, x34);
			}
			let t113 = live & !t95;
			if any(&t113) {
				let t114 = t113 & !x24;
				let mut t115: R<2> = x24;
				if any(&t114) {
					let t116: R<2>;
					let t117 = bits(&t114);
					if t117.count_ones() <= 2 {
						let t118 = words2(x20);
						let mut t119 = [0u32; 8];
						let mut t120 = t117;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121 = i283980a6afa5ba60(l, lid0, splat(u32::MAX), x11, t118[j]);
							t119[j] = if t121 { u32::MAX } else { 0 };
						}
						t116 = regs2(t119);
					} else {
						t116 = i967fdf03d8304e3e(l, lid0, t114, x11, x20);
					}
					t115 = bsl_r(t114, t116, t115);
				}
				let t122 = t113 & t115;
				{
					let t123 = splat(4u32);
					let t124 = t123 * x26;
					let t125 = splat(1u32);
					let t126 = t124 + t125;
					let t127 = t123 * t126;
					let t128: R<2> = lo(t127);
					let t129 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t128, Z2);
					let t130 = cat_w(lo(t129), hi(t129));
					let t131 = i1e5b5188ef48fa5e(l, lid0, t122, t130, x23);
					x34 = bsl_r(t122, x27, x34);
				}
				let t132 = t113 & !t115;
				if any(&t132) {
					let t133 = splat(2147483647u32);
					x35 = x25 & t133;
					let t134 = splat(x18.wrapping_mul(8u32));
					let t135 = t134 + x35;
					let t136: R<2>;
					let t137 = bits(&t132);
					if t137.count_ones() <= 2 {
						let t138 = words2(t135);
						let mut t139 = [0u32; 8];
						let mut t140 = t137;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x14, t138[j]);
							t139[j] = if t141 { u32::MAX } else { 0 };
						}
						t136 = regs2(t139);
					} else {
						let t142 = splat64(x14 as usize as u64);
						t136 = i8012ae76150c141c(l, lid0, t132, t142, t135);
					}
					x36 = t136;
					let t143 = t132 & x36;
					if any(&t143) {
						let t144 = splat(4u32);
						let t145 = t144 * x26;
						let t146 = t145 + t32;
						let t147 = t144 * t146;
						let t148 = i3e7ae9bdaaea7c17(l, lid0, t143, arg0, x11, x14, t30.as_ptr(), x15, x10);
						let t149: R<2> = lo(t148);
						let t150 = t36 - t149;
						let t151: R<2> = lo(t147);
						let t152 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t151, Z2);
						let t153 = cat_w(lo(t152), hi(t152));
						let t154 = i574d8ee121029aee(l, lid0, t143, t153, t150);
					}
					let t155 = !x27;
					let t156 = t132 & t155;
					{
						let t157 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x34 = bsl_r(t156, t157, x34);
					}
					let t158 = t132 & !t155;
					if any(&t158) {
						let t159 = splat(if (t30.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
						let t160 = x36 & t159;
						let t161 = t158 & t160;
						if any(&t161) {
							x38 = i829a55b3a0fa5ab1(l, lid0, t161, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x37.as_mut_ptr() as *const u8, 0u32);
							let t162 = splat64(arg0 as usize as u64);
							let t163 = splat64(x14 as usize as u64);
							x39 = i82406cde936e562f(l, lid0, t161, t162, t163, t30.as_ptr(), x35, x37.as_mut_ptr() as *const u8, 0u32, x38);
							let t164 = splat(0i32 as u32);
							let t165: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x23[r]), vreinterpretq_s32_u32(t164[r]))));
							let t166 = t161 & t165;
							{
								let t167 = ceq_r(x39, t21);
								x34 = bsl_r(t166, t167, x34);
							}
							let t168 = t161 & !t165;
							if any(&t168) {
								let t169 = ceq_r(x39, t21);
								let t170 = t168 & t169;
								if any(&t170) {
									let t171 = ceq_r(x19, t36);
									let t172 = t170 & !t171;
									let mut t173: R<2> = t171;
									if any(&t172) {
										let t174 = i148f3f6f9b9f2cf3(l, lid0, t172, arg0, x14, x16, x26, x38, x19);
										let t175 = ceq_r(t174, t36);
										t173 = bsl_r(t172, t175, t173);
									}
									x34 = bsl_r(t170, t173, x34);
								}
								let t176 = t168 & !t169;
								if any(&t176) {
									let t177 = splat(2147483648u32);
									let t178 = x39 & t177;
									let t179 = ceq_r(t178, t21);
									let t180 = t176 & t179;
									let mut t181: R<2> = t179;
									if any(&t180) {
										let t182: R<4>;
										let t183 = bits(&t180);
										if t183.count_ones() <= 2 {
											let t184 = words2(x35);
											let mut t185 = [0u32; 16];
											let mut t186 = t183;
											while t186 != 0 {
												let j = t186.trailing_zeros() as usize;
												t186 &= t186 - 1;
												let t187 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), arg0, t30.as_ptr(), t184[j]);
												let t188: u64 = t187 as usize as u64;
												t185[j] = t188 as u32;
												t185[8 + j] = (t188 >> 32) as u32;
											}
											t182 = regs4(t185);
										} else {
											let t189 = splat64(arg0 as usize as u64);
											t182 = iff24b5ab0e9fa887(l, lid0, t180, t189, t30.as_ptr(), x35);
										}
										let t190 = splat(268435455u32);
										let t191 = x39 & t190;
										let t192 = splat(1u32);
										let t193 = t191 - t192;
										let t194: R<2>;
										let t195 = bits(&t180);
										if t195.count_ones() <= 2 {
											let t196 = words4(t182);
											let t197 = words2(t193);
											let mut t198 = [0u32; 8];
											let mut t199 = t195;
											while t199 != 0 {
												let j = t199.trailing_zeros() as usize;
												t199 &= t199 - 1;
												let t200 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t196[8 + j] as u64) << 32 | t196[j] as u64) as usize as *const u8, t197[j]);
												t198[j] = t200 as u32;
											}
											t194 = regs2(t198);
										} else {
											t194 = i3a9a1e2bf6fa96be(l, lid0, t180, t182, t193);
										}
										let t201: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t194[r]), vreinterpretq_s32_u32(t164[r]))));
										t181 = bsl_r(t180, t201, t181);
									}
									x34 = bsl_r(t176, t181, x34);
								}
							}
						}
						let t202 = t158 & !t160;
						if any(&t202) {
							let t203 = ceq_r(x19, t36);
							let t204 = t202 & !t203;
							let mut t205: R<2> = t203;
							if any(&t204) {
								let t206: R<2>;
								let t207 = bits(&t204);
								if t207.count_ones() <= 2 {
									let t208 = words2(x20);
									let mut t209 = [0u32; 8];
									let mut t210 = t207;
									while t210 != 0 {
										let j = t210.trailing_zeros() as usize;
										t210 &= t210 - 1;
										let t211 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x11, t208[j]);
										t209[j] = t211;
									}
									t206 = regs2(t209);
								} else {
									let t212 = splat64(x11 as usize as u64);
									t206 = icbe997ebadc373c4(l, lid0, t204, t212, x20);
								}
								let t213 = i148f3f6f9b9f2cf3(l, lid0, t204, arg0, x14, x16, x26, t206, x19);
								let t214 = cne_r(t213, t36);
								let t215 = splat(0i32 as u32);
								let t216: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x23[r]), vreinterpretq_s32_u32(t215[r]))));
								let t217: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t214[r])));
								let t218: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t216[r])));
								let t219 = ceq_r(t217, t218);
								t205 = bsl_r(t204, t219, t205);
							}
							x34 = bsl_r(t202, t205, x34);
						}
					}
				}
			}
			let t220 = !x34;
			let t221 = live & t220;
			{
				let t222: R<2>;
				let t223 = bits(&t221);
				if t223.count_ones() <= 2 {
					let mut t224 = [0u32; 8];
					let mut t225 = t223;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
						t224[j] = t226;
					}
					t222 = regs2(t224);
				} else {
					let t227 = splat64(x15 as usize as u64);
					t222 = i3440cf059c1b5924(l, lid0, t221, t227, t0, t12);
				}
				let t228 = splat(1879048191u32);
				let t229 = words2(t222);
				stj_u32(t221, t228, |j| (x15 as *mut u8).add(t229[j] as usize * 1));
			}
		}
	}
}

/// `ch_perm`.
pub(super) unsafe fn ib913d1ed374064b3(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: bool) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let mut t0: bool = x1;
	if t0 {
		t0 = x0 < 2u32;
	}
	let t1: u32;
	if t0 {
		t1 = 1u32.wrapping_sub(x0);
	} else {
		t1 = x0;
	}
	res = t1;
	return res;
}

/// `k0_pass_scan_items_inner`.
pub(super) unsafe fn ib916322db690fb64(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i131cb315b1b13886(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i131cb315b1b13886(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_key_next_at`.
#[inline]
pub(super) unsafe fn ib9319917d47ffa77(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x1);
	let t1 = splat64((1u64 as usize as *const u8) as usize as u64) + cat_w(t0, Z2);
	let t2 = cat_w(lo(t1), hi(t1));
	let t3 = splat64(4u64) * t2;
	let t4 = x0 + t3;
	res = i3a52d9956e9e5791(l, lid0, live, t4);
	return res;
}

/// `rows_rel`.
#[inline]
pub(super) unsafe fn ib9507f17ac7b4be4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(336usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `ch_step_next`.
#[inline]
pub(super) unsafe fn ib9586f6cc7133904(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = x1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
	return res;
}

/// `runs_len`.
pub(super) unsafe fn ib982d6185cf64269(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(336usize) as *const u32).read_unaligned();
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) < (x2)) {
		t0 = x1;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `pl_fold`.
pub(super) unsafe fn ib9978f58511d0880(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: u32 = 0;
	let mut x31: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x15, mut x21, mut x26, mut x27, mut x28, mut x29, mut x30, mut x37] = [Z2; 15];
	let [mut x13, mut x14, mut x17, mut x18, mut x19, mut x20, mut x23, mut x24, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z4; 15];
	let mut live = k;
	if !any(&live) { return; }
	x5 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(1704u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(1704u32))));
	let t0: R<2>;
	if (4u32) == 4u32 && ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(4 * r))));
	} else {
		let mut t2 = Z2;
		if ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	x6 = t0;
	let t7 = splat(416u32);
	let t8 = x5 + t7;
	let t9 = Z2;
	let t10 = words2(t8);
	stj_u32(live, t9, |j| (x3 as *mut u8).add(t10[j] as usize * 1));
	let t11 = splat(16u32);
	let t12 = x6 + t11;
	let t13 = ix_on(live, t12);
	x7 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(20u32);
	let t15 = x6 + t14;
	let t16 = ix_on(live, t15);
	x8 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(36u32);
	let t18 = x6 + t17;
	let t19 = ix_on(live, t18);
	x9 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(24u32);
	let t21 = x6 + t20;
	let t22 = ix_on(live, t21);
	x10 = ld_u32(x1 as *const u8, t22, 1);
	let t23 = i3e8b4774179482de(l, lid0, live, x8);
	let t24 = !t23;
	let t25 = t20 * x9;
	let t26 = splat(2560u32);
	let t27 = t26 + t25;
	let t28 = splat(12u32);
	let t29 = t27 + t28;
	let t30 = ix_on(live, t29);
	let t31 = ld_u32(x1 as *const u8, t30, 1);
	let t32 = cne_r(t31, t9);
	let t33 = t24 | t32;
	let t34 = live & t33;
	{
		live = live & !t34;
	}
	if any(&live) {
		let t35 = iota(x4);
		let t36 = ic9fc39afeb6b0e76(l, lid0, live, x0, x1, x2, x3, t35, x6);
		let t37 = iota(0u32);
		let t38 = ix_on(live, t37);
		let t39 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t38, 128);
		let t40 = ceq_r(t39, t9);
		let t41 = live & t40;
		{
			live = live & !t41;
		}
		if any(&live) {
			let t42 = i400d7b5e9d4f446f(l, lid0, live, x3, x5, 0u32);
			x12 = ne64(t42, splat64(0u64));
			x13 = i400d7b5e9d4f446f(l, lid0, live, x3, x5, 1u32);
			x14 = splat64(0u64);
			let t43 = splat(48u32);
			x15 = x6 + t43;
			x16 = 0u32;
			let mut t44 = live;
			loop {
				let t45 = splat(x16);
				let t46 = clt_r(t45, x10);
				let t47 = splat(if x16 < 64u32 { u32::MAX } else { 0 });
				let t48 = t46 & t47;
				t44 = t44 & t48;
				if !any(&t44) { break; }
				let t49: R<4>;
				let t50 = bits(&t44);
				if t50.count_ones() <= 2 {
					let t51 = words2(x5);
					let mut t52 = [0u32; 16];
					let mut t53 = t50;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i2d05040db15fc7f8(l, lid0, splat(u32::MAX), x3, t51[j], x16);
						let t55: u64 = t54;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t49 = regs4(t52);
				} else {
					t49 = i400d7b5e9d4f446f(l, lid0, t44, x3, x5, x16);
				}
				x17 = t49;
				let t56 = splat(680u32);
				let t57 = x5 + t56;
				let t58 = splat(4u32.wrapping_mul(x16));
				let t59 = t57 + t58;
				let t60 = ix_on(t44, t59);
				let t61 = ld_u32(x3 as *const u8, t60, 1);
				x18 = cat_w(lo(t61), Z2);
				let t62 = lt64(splat64(0u64), x17);
				let t63 = t44 & t62;
				if any(&t63) {
					let t64 = x17 + x18;
					let t65: R<4>;
					let t66 = bits(&t63);
					if t66.count_ones() <= 2 {
						let t67 = words4(x14);
						let t68 = words4(t64);
						let mut t69 = [0u32; 16];
						let mut t70 = t66;
						while t70 != 0 {
							let j = t70.trailing_zeros() as usize;
							t70 &= t70 - 1;
							let t71 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t67[8 + j] as u64) << 32 | t67[j] as u64, (t68[8 + j] as u64) << 32 | t68[j] as u64);
							let t72: u64 = t71;
							t69[j] = t72 as u32;
							t69[8 + j] = (t72 >> 32) as u32;
						}
						t65 = regs4(t69);
					} else {
						t65 = i439aef31cc1a78b9(l, lid0, t63, x14, t64);
					}
					x14 = bsl_w(t63, t65, x14);
					let t73 = x15 + t11;
					let t74 = ix_on(t63, t73);
					let t75 = ld_u32(x1 as *const u8, t74, 1);
					x19 = sx64(t75);
					let t76 = x15 + t14;
					let t77 = ix_on(t63, t76);
					let t78 = ld_u32(x1 as *const u8, t77, 1);
					x20 = sx64(t78);
					let t79 = splat(4294967295u32);
					x21 = t79;
					x22 = 0u32;
					let mut t80 = t63;
					loop {
						let t81 = ix_on(t80, t37);
						let t82 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t81, 128);
						let t83 = splat(x22);
						let t84 = clt_r(t83, t82);
						let t85 = ceq_r(x21, t79);
						let t86 = t84 & t85;
						t80 = t80 & t86;
						if !any(&t80) { break; }
						let t87 = splat64(x1 as usize as u64);
						let t88 = splat(x22);
						let t89 = i9e51a5d49d9a1b7e(l, lid0, t80, x0, t87, (t36.as_ptr() as *const u8).wrapping_add(72u64 as usize), 0u32, t88);
						let t90 = splat64(x1 as usize as u64);
						let t91 = (t36.as_ptr() as *const u8).wrapping_add(72u64 as usize);
						i808c742637b2f003(l, lid0, t80, x0, t90, t91, 0u32, t89, &mut x23, &mut x24);
						let t92 = eq64(x23, x19);
						let t93 = eq64(x24, x20);
						let t94 = t92 & t93;
						let t95 = t80 & t94;
						{
							let t96 = splat(x22);
							x21 = bsl_r(t95, t96, x21);
						}
						let t97 = t80 & live;
						let t98 = x22;
						x22 = x22.wrapping_add(1u32);
					}
					let t99 = cne_r(x21, t79);
					let t100 = t63 & t99;
					if any(&t100) {
						let t101: R<4>;
						let t102 = bits(&t100);
						if t102.count_ones() <= 2 {
							let t103 = words2(x5);
							let mut t104 = [0u32; 16];
							let mut t105 = t102;
							while t105 != 0 {
								let j = t105.trailing_zeros() as usize;
								t105 &= t105 - 1;
								let t106 = i2d05040db15fc7f8(l, lid0, splat(u32::MAX), x3, t103[j], x16.wrapping_add(1u32));
								let t107: u64 = t106;
								t104[j] = t107 as u32;
								t104[8 + j] = (t107 >> 32) as u32;
							}
							t101 = regs4(t104);
						} else {
							t101 = i400d7b5e9d4f446f(l, lid0, t100, x3, x5, x16.wrapping_add(1u32));
						}
						let t108: R<4>;
						let t109 = bits(&t100);
						if t109.count_ones() <= 2 {
							let t110 = words4(t101);
							let mut t111 = [0u32; 16];
							let mut t112 = t109;
							while t112 != 0 {
								let j = t112.trailing_zeros() as usize;
								t112 &= t112 - 1;
								let t113 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t110[8 + j] as u64) << 32 | t110[j] as u64, 65536u64);
								let t114: u64 = t113;
								t111[j] = t114 as u32;
								t111[8 + j] = (t114 >> 32) as u32;
							}
							t108 = regs4(t111);
						} else {
							let t115 = splat64(65536u64);
							t108 = ifa48334e9f5ddb03(l, lid0, t100, t101, t115);
						}
						let (mut t116xl, mut t116xh, mut t116yl, mut t116yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t116xl.as_mut_ptr().add(0), t108[0]); vst1q_u32(t116xh.as_mut_ptr().add(0), t108[2]); vst1q_u32(t116yl.as_mut_ptr().add(0), x17[0]); vst1q_u32(t116yh.as_mut_ptr().add(0), x17[2]);
						vst1q_u32(t116xl.as_mut_ptr().add(4), t108[1]); vst1q_u32(t116xh.as_mut_ptr().add(4), t108[3]); vst1q_u32(t116yl.as_mut_ptr().add(4), x17[1]); vst1q_u32(t116yh.as_mut_ptr().add(4), x17[3]);
						for j in 0..8 { let q = (((t116xh[j] as u64) << 32 | t116xl[j] as u64) as u64).checked_div(((t116yh[j] as u64) << 32 | t116yl[j] as u64) as u64).unwrap_or(0) as u64; t116xl[j] = q as u32; t116xh[j] = (q >> 32) as u32; }
						let t117: R<2> = R([vld1q_u32(t116xl.as_ptr().add(0)), vld1q_u32(t116xl.as_ptr().add(4))]);
						let t118: R<2> = R([vld1q_u32(t116xh.as_ptr().add(0)), vld1q_u32(t116xh.as_ptr().add(4))]);
						let t119 = cat_w(t117, t118);
						let t120 = splat(936u32);
						let t121 = x5 + t120;
						let t122 = splat(8u32);
						let t123 = t122 * x21;
						let t124 = t121 + t123;
						let t125 = words2(t124);
						stj_u64(t100, t119, |j| (x3 as *mut u8).add(t125[j] as usize * 1));
						let t126 = splat(28u32);
						let t127 = x15 + t126;
						let t128 = ix_on(t100, t127);
						let t129 = ld_u32(x1 as *const u8, t128, 1);
						let t130 = x15 + t28;
						let t131 = ix_on(t100, t130);
						let t132 = ld_u32(x1 as *const u8, t131, 1);
						let t133 = splat(234881024u32);
						let t134 = t132 & t133;
						let t135 = cne_r(t134, t9);
						let mut t136 = Z2;
						let t137 = t100 & t135;
						let t138 = t100 & !t135;
						{
							let t139 = splat(2147483648u32);
							t136 = bsl_r(t137, t139, t136);
						}
						{
							t136 = bsl_r(t138, t9, t136);
						}
						let t140 = t129 | t136;
						let t141 = splat(1448u32);
						let t142 = x5 + t141;
						let t143 = splat(4u32);
						let t144 = t143 * x21;
						let t145 = t142 + t144;
						let t146 = words2(t145);
						stj_u32(t100, t140, |j| (x3 as *mut u8).add(t146[j] as usize * 1));
					}
				}
				let t147 = splat(8u32);
				let t148 = x15 + t147;
				let t149 = ix_on(t44, t148);
				let t150 = ld_u32(x1 as *const u8, t149, 1);
				let t151 = splat(4u32);
				let t152 = t151 * t150;
				let t153 = t147 + t152;
				let t154 = t151 * t153;
				x15 = x15 + t154;
				let t155 = t44 & live;
				let t156 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			x25 = 0u32;
			let mut t157 = live;
			loop {
				let t158 = splat(1u32);
				let t159 = x10 + t158;
				let t160 = splat(x25);
				let t161 = clt_r(t160, t159);
				let t162 = splat(if x25 < 64u32 { u32::MAX } else { 0 });
				let t163 = t161 & t162;
				t157 = t157 & t163;
				if !any(&t157) { break; }
				let t164 = splat(424u32);
				let t165 = x5 + t164;
				let t166 = splat(4u32.wrapping_mul(x25));
				let t167 = t165 + t166;
				let t168 = words2(t167);
				stj_u32(t157, t9, |j| (x3 as *mut u8).add(t168[j] as usize * 1));
				let t169 = splat(680u32);
				let t170 = x5 + t169;
				let t171 = splat(4u32.wrapping_mul(x25));
				let t172 = t170 + t171;
				let t173 = words2(t172);
				stj_u32(t157, t9, |j| (x3 as *mut u8).add(t173[j] as usize * 1));
				let t174 = t157 & live;
				let t175 = x25;
				x25 = x25.wrapping_add(1u32);
			}
			let t176 = live & x12;
			{
				let t177: R<2> = lo(x13);
				let t178 = splat(420u32);
				let t179 = x5 + t178;
				let t180 = words2(t179);
				stj_u32(t176, t177, |j| (x3 as *mut u8).add(t180[j] as usize * 1));
				let t181 = splat(408u32);
				let t182 = x5 + t181;
				let t183 = words2(t182);
				stj_u64(t176, x14, |j| (x3 as *mut u8).add(t183[j] as usize * 1));
			}
			let t184 = x5 + t11;
			let t185 = ix_on(live, t184);
			x26 = ld_u32(x3 as *const u8, t185, 1);
			x27 = t9;
			let t186 = ceq_r(x26, t9);
			let t187 = live & t186;
			if any(&t187) {
				x28 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				let t188 = splat(4294967295u32);
				let t189 = cne_r(x7, t188);
				let t190 = t187 & t189;
				if any(&t190) {
					let t191 = t36.as_ptr() as *const u8;
					let t192 = i4579016d8ac9ffbf(l, lid0, t190, x0, t191, 0u32, x7, &mut x29, &mut x30);
					let t193 = cne_r(t192, t188);
					let t194 = cne_r(x30, t188);
					let t195 = t193 & t194;
					let t196 = cne_r(x30, x29);
					let t197 = t195 & t196;
					x28 = bsl_r(t190, t197, x28);
				}
				x31 = 0u32;
				let mut t198 = t187;
				loop {
					let t199 = ix_on(t198, t37);
					let t200 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t199, 128);
					let t201 = splat(x31);
					let t202 = clt_r(t201, t200);
					let t203 = !x28;
					let t204 = t202 & t203;
					t198 = t198 & t204;
					if !any(&t198) { break; }
					let t205 = splat(x31);
					let t206 = cne_r(t205, x7);
					let t207 = t198 & t206;
					let mut t208: R<2> = t206;
					if any(&t207) {
						let t209 = splat(x31);
						let t210 = i60f1dc78cb417d69(l, lid0, t207, x0, t36.as_ptr() as *const u8, 0u32, t209);
						t208 = bsl_r(t207, t210, t208);
					}
					let t211 = t198 & t208;
					let mut t212: R<2> = t208;
					if any(&t211) {
						let t213 = ifd16b0a137973559(l, lid0, t211, x0, t36.as_ptr() as *const u8, 0u32, x31);
						let t214 = lt64(splat64(0u64), t213);
						t212 = bsl_r(t211, t214, t212);
					}
					x28 = bsl_r(t198, t212, x28);
					let t215 = t198 & live;
					let t216 = x31;
					x31 = x31.wrapping_add(1u32);
				}
				let t217 = t187 & x28;
				{
					let t218 = splat(1u32);
					x27 = bsl_r(t217, t218, x27);
				}
			}
			let t219 = live & !t186;
			if any(&t219) {
				let t220 = splat(4u32);
				let t221 = cne_r(x26, t220);
				let t222 = t219 & t221;
				if any(&t222) {
					let t223 = splat(408u32);
					let t224 = x5 + t223;
					let t225 = ix_on(t222, t224);
					x32 = ld_u64(x3 as *const u8, t225, 1);
					let t226 = x5 + t9;
					let t227 = ix_on(t222, t226);
					x33 = ld_u64(x3 as *const u8, t227, 1);
					let t228 = splat(420u32);
					let t229 = x5 + t228;
					let t230 = ix_on(t222, t229);
					let t231 = ld_u32(x3 as *const u8, t230, 1);
					x34 = cat_w(lo(t231), Z2);
					let t232 = lt64(splat64(1u64), x34);
					let mut t233 = Z4;
					let t234 = t222 & t232;
					let t235 = t222 & !t232;
					{
						t233 = bsl_w(t234, x34, t233);
					}
					{
						let t236 = splat64(1u64);
						t233 = bsl_w(t235, t236, t233);
					}
					let t237: R<4>;
					let t238 = bits(&t222);
					if t238.count_ones() <= 2 {
						let t239 = words4(x33);
						let t240 = words4(t233);
						let mut t241 = [0u32; 16];
						let mut t242 = t238;
						while t242 != 0 {
							let j = t242.trailing_zeros() as usize;
							t242 &= t242 - 1;
							let t243 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t239[8 + j] as u64) << 32 | t239[j] as u64, (t240[8 + j] as u64) << 32 | t240[j] as u64);
							let t244: u64 = t243;
							t241[j] = t244 as u32;
							t241[8 + j] = (t244 >> 32) as u32;
						}
						t237 = regs4(t241);
					} else {
						t237 = ifa48334e9f5ddb03(l, lid0, t222, x33, t233);
					}
					x35 = t237;
					let t245 = lt64(splat64(1u64), x32);
					let mut t246 = Z4;
					let t247 = t222 & t245;
					let t248 = t222 & !t245;
					{
						t246 = bsl_w(t247, x32, t246);
					}
					{
						let t249 = splat64(1u64);
						t246 = bsl_w(t248, t249, t246);
					}
					x36 = t246;
					x37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x38 = 0u32;
					let mut t250 = t222;
					loop {
						let t251 = ix_on(t250, t37);
						let t252 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t251, 128);
						let t253 = splat(x38);
						let t254 = clt_r(t253, t252);
						t250 = t250 & t254;
						if !any(&t250) { break; }
						let mut t255 = Z2;
						let t256 = splat(x38);
						let t257 = i60f1dc78cb417d69(l, lid0, t250, x0, t36.as_ptr() as *const u8, 0u32, t256);
						let t258 = !t257;
						let t259 = t250 & t258;
						if any(&t259) {
							t255 = t255 | t259;
						}
						let t260: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t250[r], live[r]), t255[r])));
						if any(&t260) {
							let t261 = splat(152u32);
							let t262 = x5 + t261;
							let t263 = splat(4u32.wrapping_mul(x38));
							let t264 = t262 + t263;
							let t265 = ix_on(t260, t264);
							let t266 = ld_u32(x3 as *const u8, t265, 1);
							x39 = cat_w(lo(t266), Z2);
							x40 = ifd16b0a137973559(l, lid0, t260, x0, t36.as_ptr() as *const u8, 0u32, x38);
							let t267 = lt64(splat64(0u64), x39);
							let t268 = lt64(x39, x40);
							let t269 = t267 & t268;
							let t270 = t260 & t269;
							{
								let t271: R<4>;
								let t272 = bits(&t270);
								if t272.count_ones() <= 2 {
									let t273 = words4(x36);
									let t274 = words4(x40);
									let mut t275 = [0u32; 16];
									let mut t276 = t272;
									while t276 != 0 {
										let j = t276.trailing_zeros() as usize;
										t276 &= t276 - 1;
										let t277 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t273[8 + j] as u64) << 32 | t273[j] as u64, (t274[8 + j] as u64) << 32 | t274[j] as u64);
										let t278: u64 = t277;
										t275[j] = t278 as u32;
										t275[8 + j] = (t278 >> 32) as u32;
									}
									t271 = regs4(t275);
								} else {
									t271 = ifa48334e9f5ddb03(l, lid0, t270, x36, x40);
								}
								let (mut t279xl, mut t279xh, mut t279yl, mut t279yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
								vst1q_u32(t279xl.as_mut_ptr().add(0), t271[0]); vst1q_u32(t279xh.as_mut_ptr().add(0), t271[2]); vst1q_u32(t279yl.as_mut_ptr().add(0), x39[0]); vst1q_u32(t279yh.as_mut_ptr().add(0), x39[2]);
								vst1q_u32(t279xl.as_mut_ptr().add(4), t271[1]); vst1q_u32(t279xh.as_mut_ptr().add(4), t271[3]); vst1q_u32(t279yl.as_mut_ptr().add(4), x39[1]); vst1q_u32(t279yh.as_mut_ptr().add(4), x39[3]);
								for j in 0..8 { let q = (((t279xh[j] as u64) << 32 | t279xl[j] as u64) as u64).checked_div(((t279yh[j] as u64) << 32 | t279yl[j] as u64) as u64).unwrap_or(0) as u64; t279xl[j] = q as u32; t279xh[j] = (q >> 32) as u32; }
								let t280: R<2> = R([vld1q_u32(t279xl.as_ptr().add(0)), vld1q_u32(t279xl.as_ptr().add(4))]);
								let t281: R<2> = R([vld1q_u32(t279xh.as_ptr().add(0)), vld1q_u32(t279xh.as_ptr().add(4))]);
								let t282 = cat_w(t280, t281);
								x36 = bsl_w(t270, t282, x36);
							}
							let t283 = eq64(x32, splat64(0u64));
							let t284 = splat(88u32);
							let t285 = x5 + t284;
							let t286 = splat(x38);
							let t287 = t285 + t286;
							let t288 = ix_on(t260, t287);
							let t289 = ld_u8(x3 as *const u8, t288, 1);
							let t290 = cne_r(t289, t9);
							let t291 = t283 & t290;
							let t292 = lt64(splat64(1u64), x39);
							let mut t293 = Z4;
							let t294 = t260 & t292;
							let t295 = t260 & !t292;
							{
								t293 = bsl_w(t294, x39, t293);
							}
							{
								let t296 = splat64(1u64);
								t293 = bsl_w(t295, t296, t293);
							}
							let t297 = splat64(2u64) * t293;
							let t298 = ge64(x40, t297);
							let t299 = t291 & t298;
							let t300 = t260 & t299;
							{
								let t301 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x37 = bsl_r(t300, t301, x37);
							}
						}
						let t302 = t250 & live;
						let t303 = x38;
						x38 = x38.wrapping_add(1u32);
					}
					let t304 = t222 & x12;
					let mut t305: R<2> = x12;
					if any(&t304) {
						let t306 = lt64(x35, splat64(250u64));
						let t307 = ge64(x32, splat64(250u64));
						let t308 = t306 & t307;
						let t309 = t304 & !t308;
						let mut t310: R<2> = t308;
						if any(&t309) {
							let t311: R<4>;
							let t312 = bits(&t309);
							if t312.count_ones() <= 2 {
								let t313 = words4(x35);
								let mut t314 = [0u32; 16];
								let mut t315 = t312;
								while t315 != 0 {
									let j = t315.trailing_zeros() as usize;
									t315 &= t315 - 1;
									let t316 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), 8u64, (t313[8 + j] as u64) << 32 | t313[j] as u64);
									let t317: u64 = t316;
									t314[j] = t317 as u32;
									t314[8 + j] = (t317 >> 32) as u32;
								}
								t311 = regs4(t314);
							} else {
								let t318 = splat64(8u64);
								t311 = ifa48334e9f5ddb03(l, lid0, t309, t318, x35);
							}
							let t319 = lt64(t311, x32);
							t310 = bsl_r(t309, t319, t310);
						}
						t305 = bsl_r(t304, t310, t305);
					}
					let t320 = t222 & t305;
					{
						let t321 = splat(2u32);
						x27 = bsl_r(t320, t321, x27);
					}
					let t322 = t222 & !t305;
					{
						let t323 = ge64(x36, splat64(250u64));
						let t324 = t323 | x37;
						let t325 = t322 & t324;
						{
							let t326 = splat(1u32);
							x27 = bsl_r(t325, t326, x27);
						}
					}
				}
			}
			let t327 = x5 + t7;
			let t328 = words2(t327);
			stj_u32(live, x27, |j| (x3 as *mut u8).add(t328[j] as usize * 1));
		}
	}
}

/// `layer_of`.
pub(super) unsafe fn ib9ad02f920ed03d6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [u8; 80] {
	let mut x3 = [0u8; 80];
	let mut x2 = Z4;
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	x2 = i3d841357b9cedabc(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i2f5f39f1efc582e8(l, lid0, live, x0);
	let t2 = words4(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); }
	let t4 = idf1bf0d3e4699a50(l, lid0, live, x2);
	let t5 = t4 & live;
	if any(&t5) {
		((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0);
		let t6 = words4(x2);
		let t7 = bits(&live);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
		let t8 = words4(x2);
		let t9 = bits(&live);
		if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); }
		let t10 = words4(x2);
		let t11 = bits(&live);
		if t11 != 0 { let j = 31 - t11.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); }
		let t12 = i6f108149736d4ed5(l, lid0, live, x2);
		let t13 = bits(&live);
		if t13 != 0 {
		    let j = 31 - t13.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(words2(t12)[j]);
		}
		let t14 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		let t15 = i37867a42e1c832f7(l, lid0, live, x0, t14);
		let t16 = bits(&live);
		if t16 != 0 {
		    let j = 31 - t16.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(words2(t15)[j]);
		}
		let t17 = ibac6f3f262721009(l, lid0, live, x2);
		let t18 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t19 = t18 + t17;
		let t20 = bits(&live);
		if t20 != 0 {
		    let j = 31 - t20.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(words2(t19)[j]);
		}
		let t21 = x2 + splat64(344u64);
		let t22: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t23 = ldj_u32(|j| (t22[j] as *const u8) as *const u8);
		let t24 = bits(&live);
		if t24 != 0 {
		    let j = 31 - t24.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(words2(t23)[j]);
		}
		let t25 = x2 + splat64(348u64);
		let t26: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t27 = ldj_u32(|j| (t26[j] as *const u8) as *const u8);
		let t28 = bits(&live);
		if t28 != 0 {
		    let j = 31 - t28.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(words2(t27)[j]);
		}
		let t29 = x2 + splat64(344u64);
		let t30: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t31 = t29 + splat64(48u64);
		let t32: [usize; 8] = core::array::from_fn(|j| t30[j].wrapping_add(48u64 as u64 as usize));
		let t33 = words4(t31);
		let t34 = bits(&live);
		if t34 != 0 { let j = 31 - t34.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t33[8 + j] as u64) << 32 | t33[j] as u64) as u64 as usize as *const u8); }
		((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
		((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
		return res;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0);
	let t35 = x2 + splat64(336u64);
	let t36: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t37 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t38 = x2 + t37;
	let t39 = words4(t38);
	let t40 = bits(&live);
	if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8); }
	let t41 = x2 + splat64(344u64);
	let t42: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t43 = ldj_u64(|j| (t42[j] as *const u8) as *const u8);
	let t44 = x2 + t43;
	let t45 = words4(t44);
	let t46 = bits(&live);
	if t46 != 0 { let j = 31 - t46.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t45[8 + j] as u64) << 32 | t45[j] as u64) as u64 as usize as *const u8); }
	let t47 = x2 + splat64(352u64);
	let t48: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
	let t50 = x2 + t49;
	let t51 = words4(t50);
	let t52 = bits(&live);
	if t52 != 0 { let j = 31 - t52.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t51[8 + j] as u64) << 32 | t51[j] as u64) as u64 as usize as *const u8); }
	let t53 = i155e2e3d3c310fd2(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t53);
	let t54 = x2 + splat64(444u64);
	let t55: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
	let t56 = ldj_u32(|j| (t55[j] as *const u8) as *const u8);
	let t57 = bits(&live);
	if t57 != 0 {
	    let j = 31 - t57.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(words2(t56)[j]);
	}
	let mut t58 = splat(if ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
	if (((((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned()) != (0u32))) {
		let t59 = x2 + splat64(392u64);
		let t60: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t61 = ldj_u64(|j| (t60[j] as *const u8) as *const u8);
		t58 = ne64(t61, splat64(0u64));
	}
	let mut t62 = Z4;
	let t63 = live & t58;
	let t64 = live & !t58;
	{
		let t65 = x2 + splat64(392u64);
		let t66: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t67 = ldj_u64(|j| (t66[j] as *const u8) as *const u8);
		let t68 = x2 + t67;
		t62 = bsl_w(t63, t68, t62);
	}
	{
		let t69 = splat64(0u64);
		t62 = bsl_w(t64, t69, t62);
	}
	let t70 = words4(t62);
	let t71 = bits(&live);
	if t71 != 0 { let j = 31 - t71.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(((t70[8 + j] as u64) << 32 | t70[j] as u64) as usize as *const u8); }
	let t72 = i93fe12b46b73f42e(l, lid0, live, x2);
	let t73 = bits(&live);
	if t73 != 0 {
	    let j = 31 - t73.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(words2(t72)[j]);
	}
	let t74: u32;
	if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t74 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t74 = 4294967295u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t74);
	let t75 = x2 + splat64(432u64);
	let t76: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
	let t78 = bits(&live);
	if t78 != 0 {
	    let j = 31 - t78.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(words2(t77)[j]);
	}
	let t79 = x2 + splat64(436u64);
	let t80: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
	let t81 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
	let t82 = bits(&live);
	if t82 != 0 {
	    let j = 31 - t82.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(words2(t81)[j]);
	}
	let t83 = x2 + splat64(432u64);
	let t84: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t85 = t83 + splat64(48u64);
	let t86: [usize; 8] = core::array::from_fn(|j| t84[j].wrapping_add(48u64 as u64 as usize));
	let t87 = words4(t85);
	let t88 = bits(&live);
	if t88 != 0 { let j = 31 - t88.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t87[8 + j] as u64) << 32 | t87[j] as u64) as u64 as usize as *const u8); }
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `probe_none`.
pub(super) unsafe fn ib9cfc5f245b6f12e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [u8; 208] {
	let mut x2 = [0u8; 208];
	let mut live = k;
	let mut res: [u8; 208] = [0u8; 208];
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = bits(&live);
	if t1 != 0 { let j = 31 - t1.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8); }
	let t2 = bits(&live);
	if t2 != 0 {
	    let j = 31 - t2.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(140usize) as *mut u32).write_unaligned(words2(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut u32).write_unaligned(4294967295u32);
	let t3 = bits(&live);
	if t3 != 0 {
	    let j = 31 - t3.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(148usize) as *mut u32).write_unaligned(words2(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(156usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
	return res;
}

/// `state_owner`.
pub(super) unsafe fn iba0bd80d9d113f35(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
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
		let t3 = ib9ad02f920ed03d6(l, lid0, t0, x0, x3);
		x4_44 = (t3.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t3.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t3.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		let t4 = splat(x4_44);
		let t5 = cge_r(x2, t4);
		let t6 = t5 & t0;
		if any(&t6) {
			let t7 = splat(x4_48);
			let t8 = clt_r(x2, t7);
			let mut t9 = Z2;
			let t10 = t0 & t8;
			let t11 = t0 & !t8;
			{
				t9 = bsl_r(t10, x3, t9);
			}
			{
				t9 = bsl_r(t11, t1, t9);
			}
			res = bsl_r(t0, t9, res);
			live = live & !t0;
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
		return res;
	}
	res
}

/// `clif_f16_column`.
pub(super) unsafe fn iba19b19f5dfeb818(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 31], x2: u32, x3: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = ib3dd82f6f068e20d(l, lid0, live, x0, &mut (*x1), 40u32);
	let t1 = x3 * t0;
	let t2 = ie019d050ed49093b(l, lid0, live, x0, &mut (*x1), 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = ib3dd82f6f068e20d(l, lid0, live, x0, &mut (*x1), 4u32);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	let t6 = splat(1024u32);
	x5 = if09668606600aa7b(l, lid0, live, t5, t6);
	let t7 = ie019d050ed49093b(l, lid0, live, x0, &mut (*x1), x2);
	let t8 = x5 * t7;
	res = x4 + t8;
	return res;
}

/// `order_fences_items_inner`.
pub(super) unsafe fn iba5f7fcf77338cd2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i0ade1cf382c99876(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i0ade1cf382c99876(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

