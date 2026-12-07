//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_holds_key`.
#[inline(never)]
pub(super) unsafe fn i109a8cd64f1ef29a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let mut x7 = [[0u8; 208]; 8];
	let mut x10: u32 = 0;
	let [mut x6, mut x8, mut x9] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 144);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = t13;
			}
			t7 = regs2(t11);
		} else {
			t7 = icbe997ebadc373c4(l, lid0, live, t6, x1);
		}
		let t14 = splat(1u32);
		x6 = t7 - t14;
		let t15 = ix_on(live, t4);
		let t16 = ld_u64(x0b as *const u8, t15, 144);
		let t17 = i4adc73ec7020fc0b(l, lid0, live, t16, x3);
		let t18 = words2(live);
		for j in 0..8 { if t18[j] != 0 { core::ptr::copy(((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		let t19 = splat(2u32);
		let t20 = clt_r(x6, t19);
		let mut t21 = Z2;
		let t22 = live & t20;
		let t23 = live & !t20;
		{
			t21 = bsl_r(t22, x6, t21);
		}
		{
			t21 = bsl_r(t23, t19, t21);
		}
		let t24 = iota(0u32);
		let t25 = words2(t24);
		stj_u32(live, t21, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t25[j] as usize * 208));
		let t26 = ix_on(live, t4);
		let t27 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t26, 144);
		let t28: R<2>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let t30 = words4(t27);
			let t31 = words2(x2);
			let mut t32 = [0u32; 8];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], 0u32);
				t32[j] = t34;
			}
			t28 = regs2(t32);
		} else {
			let t35 = Z2;
			t28 = i193d88961943e24a(l, lid0, live, t27, x2, t35);
		}
		let t36 = cgt_r(x6, t14);
		let mut t37 = Z2;
		let t38 = live & t36;
		let t39 = live & !t36;
		if any(&t38) {
			let t40 = ix_on(t38, t4);
			let t41 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t40, 144);
			let t42: R<2>;
			let t43 = bits(&t38);
			if t43.count_ones() <= 2 {
				let t44 = words4(t41);
				let t45 = words2(x2);
				let mut t46 = [0u32; 8];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 1u32);
					t46[j] = t48;
				}
				t42 = regs2(t46);
			} else {
				t42 = i193d88961943e24a(l, lid0, t38, t41, x2, t14);
			}
			t37 = bsl_r(t38, t42, t37);
		}
		{
			let t49 = Z2;
			t37 = bsl_r(t39, t49, t37);
		}
		let t50: R<2> = lo(t37);
		let t51 = shl64(cat_w(t50, Z2), 4u64 as u32);
		let t52: R<2> = lo(t28);
		let t53 = cat_w(t52, Z2) | t51;
		let t54 = words2(t24);
		stj_u64(live, t53, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t54[j] as usize * 208));
		let t55 = Z2;
		let t56 = cgt_r(x6, t55);
		let mut t57 = Z4;
		let t58 = live & t56;
		let t59 = live & !t56;
		if any(&t58) {
			let t60 = if0d8676ae7a642be(l, lid0, t58, x0b, x0i, x1, x2, x4, x5, 0u32);
			t57 = bsl_w(t58, t60, t57);
		}
		{
			let t61 = splat64(0i64 as u64);
			t57 = bsl_w(t59, t61, t57);
		}
		let t62 = words2(t24);
		stj_u64(live, t57, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t62[j] as usize * 208));
		let t63 = cgt_r(x6, t14);
		let mut t64 = Z4;
		let t65 = live & t63;
		let t66 = live & !t63;
		if any(&t65) {
			let t67 = if0d8676ae7a642be(l, lid0, t65, x0b, x0i, x1, x2, x4, x5, 1u32);
			t64 = bsl_w(t65, t67, t64);
		}
		{
			let t68 = splat64(0i64 as u64);
			t64 = bsl_w(t66, t68, t64);
		}
		let t69 = words2(t24);
		stj_u64(live, t64, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t69[j] as usize * 208));
		x8 = i57f635dfcafdb72d(l, lid0, live, x7.as_mut_ptr() as *const u8, 0u32);
		let mut t70 = live;
		loop {
			let t71 = cne_r(x8, t0);
			t70 = t70 & t71;
			if !any(&t70) { break; }
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 2u32;
			let mut t72 = t70;
			loop {
				let t73 = splat(x10);
				let t74 = clt_r(t73, x6);
				let t75 = t74 & x9;
				t72 = t72 & t75;
				if !any(&t72) { break; }
				let t76 = ix_on(t72, t4);
				let t77 = ld_u64(x0b as *const u8, t76, 144);
				let t78 = ix_on(t72, t4);
				let t79 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t78, 144);
				let t80 = splat(x10);
				let t81 = iea76f0c8991c66be(l, lid0, t72, t77, t79, x2, x3, x8, t80);
				let t82 = if0d8676ae7a642be(l, lid0, t72, x0b, x0i, x1, x2, x4, x5, x10);
				let t83 = eq64(t81, t82);
				x9 = bsl_r(t72, t83, x9);
				let t84 = t72 & live;
				let t85 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t86 = t70 & x9;
			{
				let t87 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t86, t87, res);
				live = live & !t86;
			}
			let t88 = t70 & live;
			x8 = i57f635dfcafdb72d(l, lid0, t88, x7.as_mut_ptr() as *const u8, 0u32);
			t70 = t70 & live;
		}
		if any(&live) {
			let t89 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t89, res);
			live = live & !live;
		}
	}
	res
}

/// `ukl_atomic_add`.
pub(super) unsafe fn i10f8f4ce6b9f29da(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..2 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); }
	let mut t1 = [0u32; 8];
	let mut t2 = 0u32;
	for j in 0..8 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<2> = R([vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4))]);
	let t4 = AtomicU32::from_ptr(x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	res = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(t4), t3[r], vdupq_n_u32(x1))));
	return res;
}

/// `wv_gsum`.
pub(super) unsafe fn i116a03d3368ed976(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x1;
	let t2 = splat(1u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(384u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(x0 as *const u8, t7, 1);
	let t9 = t0 * x1;
	let t10 = splat(2u32);
	let t11 = t9 + t10;
	let t12 = t0 * t11;
	let t13 = t5 + t12;
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16: R<2> = lo(t15);
	let t17 = shl64(cat_w(t16, Z2), 32u64 as u32);
	let t18: R<2> = lo(t8);
	res = cat_w(t18, Z2) | t17;
	return res;
}

/// `k0_text`.
#[inline]
pub(super) unsafe fn i1191676f798a88c6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i39548da37fca9810(l, lid0, live, x0, x1);
	res = cat_w(lo(t0), Z2);
	return res;
}

/// `own_live`.
pub(super) unsafe fn i11abd51d7b2cff34(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i57721dfc3661c2af(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = i140d7771e535e429(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ief9a5e5d927dcf60(l, lid0, t4, x0, x6);
			let t7 = i228528ab759e2ea7(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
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

/// `wv_same`.
pub(super) unsafe fn i11be06a79db41cbe(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = iff65a2ae1240dfca(l, lid0, live, t5, t4, t6);
	let t7 = i2914c18d6aa7e9aa(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8 = ceq_r(t7, x9);
	let t9 = live & t8;
	let mut t10: R<2> = t8;
	if any(&t9) {
		let t11: R<2>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = words2(x13);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i77d7cf80b0d45d07(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = i6ef72e7722b16952(l, lid0, t9, x1, x13);
		}
		let t17: R<2>;
		let t18 = bits(&t9);
		if t18.count_ones() <= 2 {
			let t19 = words2(x8);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i77d7cf80b0d45d07(l, lid0, splat(u32::MAX), x1, t19[j]);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			t17 = i6ef72e7722b16952(l, lid0, t9, x1, x8);
		}
		let t23 = ceq_r(t11, t17);
		t10 = bsl_r(t9, t23, t10);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t24 = live;
	loop {
		let t25: R<2>;
		let t26 = bits(&t24);
		if t26.count_ones() <= 2 {
			let t27 = words2(x8);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i77d7cf80b0d45d07(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = t30;
			}
			t25 = regs2(t28);
		} else {
			t25 = i6ef72e7722b16952(l, lid0, t24, x1, x8);
		}
		let t31 = splat(x15);
		let t32 = clt_r(t31, t25);
		let t33 = t32 & x14;
		t24 = t24 & t33;
		if !any(&t24) { break; }
		let t34 = splat(x15);
		let t35 = i0a233c99093c284b(l, lid0, t24, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t34);
		let t36 = splat(x15);
		let t37 = i0a233c99093c284b(l, lid0, t24, arg0, x1, x2, x3, x4, x5, x6, x10, x13, t36);
		let t38 = eq64(t35, t37);
		x14 = bsl_r(t24, t38, x14);
		let t39 = t24 & live;
		let t40 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `wave_map_write_items_n`.
#[inline]
pub(super) unsafe fn i11d50d86c899ec10(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `ch_pv_joins`.
pub(super) unsafe fn i11f367b318d5a73a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32, x3: R<2>) -> R<2> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x1 as usize as u64);
	let t1 = ib2ca9a300acb7bc1(l, lid0, live, x0, t0, x2b, x2i, x3);
	let t2 = splat64(x1 as usize as u64);
	x4 = if5b8ea083169c527(l, lid0, live, x0, t2, x2b, x2i, t1);
	let t3 = i2d811dd0d40d6ed8(l, lid0, live, x1, 26u32);
	let t4 = ne64(x4, splat64(t3 as u64));
	let t5 = live & t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7: R<4>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 16];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 25u32);
				let t12: u64 = t11 as u64;
				t9[j] = t12 as u32;
				t9[8 + j] = (t12 >> 32) as u32;
			}
			t7 = regs4(t9);
		} else {
			let t13 = i2d811dd0d40d6ed8(l, lid0, t5, x1, 25u32);
			t7 = splat64(t13 as u64);
		}
		let t14 = ne64(x4, t7);
		t6 = bsl_r(t5, t14, t6);
	}
	let t15 = live & t6;
	let mut t16: R<2> = t6;
	if any(&t15) {
		let t17: R<4>;
		let t18 = bits(&t15);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 16];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 27u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t17 = regs4(t19);
		} else {
			let t23 = i2d811dd0d40d6ed8(l, lid0, t15, x1, 27u32);
			t17 = splat64(t23 as u64);
		}
		let t24 = ne64(x4, t17);
		t16 = bsl_r(t15, t24, t16);
	}
	res = t16;
	return res;
}

/// `chains_aggs_items_n`.
#[inline]
pub(super) unsafe fn i11fed967f1e130ac(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `po_new_col`.
pub(super) unsafe fn i1209d5f734ad9282(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6 = Z2;
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = i294cdbfe190b890a(l, lid0, live, x0, x1b, x1i, x3, x4);
	let t1 = live & t0;
	{
		let t2 = splat(4294967295u32);
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		x5 = 0u32;
		x6 = i56fe35dc4b42b2c4(l, lid0, live, x0, x1b, x1i, x2);
		let mut t3 = live;
		loop {
			let t4 = splat(x5);
			let t5 = clt_r(t4, x6);
			t3 = t3 & t5;
			if !any(&t3) { break; }
			let t6 = i091df44beb712229(l, lid0, t3, x0, x1b, x1i, x2, x5, &mut x7);
			let t7 = splat(1u32);
			let t8 = ceq_r(t6, t7);
			let t9 = eq64(x7, x3);
			let t10 = t8 & t9;
			let t11 = t3 & t10;
			{
				let t12 = splat(x5);
				res = bsl_r(t11, t12, res);
				live = live & !t11;
			}
			let t13 = t3 & live;
			let t14 = x5;
			x5 = x5.wrapping_add(1u32);
			t3 = t3 & live;
		}
		if any(&live) {
			let t15 = splat(4294967295u32);
			res = bsl_r(live, t15, res);
			live = live & !live;
		}
	}
	res
}

/// `own_of`.
pub(super) unsafe fn i120d37b0b793a85f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 80] {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x2 = [0u8; 80];
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	let t0 = id485d043f084d5f2(l, lid0, live, 560u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x1.wrapping_add((t0 as u64) as usize));
	((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t1 = i8011cc25480912c7(l, lid0, live, x1, a0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned((t1.as_ptr().wrapping_add(60usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut bool).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32);
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u8, 48); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `clif_rel_group`.
pub(super) unsafe fn i121ee0d20bc50bf1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: u32, x3: R<4>) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z2; 21];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z4; 7];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = lo(x3);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = x10 * t2;
	let t3 = splat(x12);
	x14 = t3 + x13;
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	let t4 = splat(x16);
	x7 = x14 + t4;
	let t5 = splat(36u32);
	let t6 = x7 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z2);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
	let t10 = splat(0i32 as u32);
	let t11 = cne_r(x19, t10);
	let t12 = live & t11;
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = bsl_w(t12, t13, x8);
	}
	let t14 = live & !t11;
	{
		let t15 = splat(24u32);
		let t16 = x7 + t15;
		let t17: R<2> = lo(t16);
		let t18 = x0 + cat_w(t17, Z2);
		x22 = lda_u32(t18, t14);
		x23 = x6 & x22;
		let t19 = splat(32u32);
		let t20 = x7 + t19;
		let t21: R<2> = lo(t20);
		let t22 = x0 + cat_w(t21, Z2);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = x7 + t19;
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = x26 & t23;
		let t24 = splat(4u32);
		x28 = x25 * t24;
		x29 = x27 + x28;
		let t25: R<2>;
		if ((2u32) < (32u32)) {
			t25 = R(core::array::from_fn(|r| vshlq_u32(x23[r], vdupq_n_s32((2u32 & 31) as i32))));
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = x29 + x30;
		let t26: R<2> = lo(x31);
		let t27 = x0 + cat_w(t26, Z2);
		x32 = lda_u32(t27, t14);
		let t28 = x31 + t24;
		let t29: R<2> = lo(t28);
		let t30 = x0 + cat_w(t29, Z2);
		x33 = lda_u32(t30, t14);
		x34 = x33 - x32;
		x35 = cat_w(lo(x32), Z2);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z2);
		x38 = x36 | x37;
		x39 = x38;
		x8 = bsl_w(t14, x39, x8);
	}
	res = x8;
	return res;
}

/// `src_get`.
pub(super) unsafe fn i123aeb6c76f0102b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = splat64(a0 as usize as u64);
		res = i1c5ec8f209decd30(l, lid0, live, t0, x1, x2);
		return res;
	}
	let t1 = i34745592fda252a6(l, lid0, live, x0, x1, &mut x3, &mut x4);
	let mut t2 = Z4;
	let t3 = live & x4;
	let t4 = live & !x4;
	if any(&t3) {
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a2);
		let t7 = iae61a24e5c3a5235(l, lid0, t3, t5, t6, x3, x2);
		t2 = bsl_w(t3, t7, t2);
	}
	if any(&t4) {
		let t8 = i28cd41d04e698da9(l, lid0, t4, t1.as_ptr() as *const u8, 0u32, x3, x2);
		t2 = bsl_w(t4, t8, t2);
	}
	res = t2;
	return res;
}

/// `consolidate_encwords_items_n`.
pub(super) unsafe fn i123c91d7d355733f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_0: *const u8 = core::ptr::null();
	let mut x9_60: u32 = 0;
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

/// `fx_inputs`.
pub(super) unsafe fn i12c99d22987b5cec(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 144);
	let t3 = splat(1u32);
	let t4 = cle_r(t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t5, 144);
	let t7 = splat(2u32);
	let t8 = ceq_r(t6, t7);
	res = t4 | t8;
	return res;
}

/// `phase_place`.
pub(super) unsafe fn i12d517358c70e972(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [Z2; 11];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = splat(4u32.wrapping_mul(x3));
	let t4 = t2 + t3;
	let t5: R<2> = lo(t4);
	let t6 = t1 + cat_w(t5, Z2);
	x7 = lda_u32(t6, splat(u32::MAX));
	let t7 = ld_u64(x1b as *const u8, t0, 64);
	let t8 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t9 = splat(4u32.wrapping_mul(x3));
	let t10 = t8 + t9;
	let t11: R<2> = lo(t10);
	let t12 = t7 + cat_w(t11, Z2);
	x8 = lda_u32(t12, splat(u32::MAX));
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t13 = iota(x0i);
		let t14 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t13, 48);
		let t15 = iota(x10);
		let t16 = clt_r(t15, t14);
		let t17 = iota(x4.wrapping_add(x9));
		let t18 = splat(64u32);
		let t19 = clt_r(t17, t18);
		let t20 = t19 & t16;
		let mut t21 = Z2;
		let t22 = !t20;
		if any(&t20) {
			let t23 = ix_on(t20, t0);
			let t24 = ld_u64(x1b as *const u8, t23, 64);
			let t25 = ix_on(t20, t0);
			let t26 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t25, 64);
			let t27: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t28 = t26 + t27;
			let t29: R<2> = lo(t28);
			let t30 = t24 + cat_w(t29, Z2);
			let t31 = lda_u32(t30, t20);
			t21 = bsl_r(t20, t31, t21);
		}
		{
			let t32 = splat(0i32 as u32);
			t21 = bsl_r(t22, t32, t21);
		}
		x11 = t21;
		let t33 = splat(0i32 as u32);
		let t34 = cne_r(x11, t33);
		let mut t35 = Z2;
		let t36 = !t34;
		{
			let t37 = splat(1u32);
			t35 = bsl_r(t34, t37, t35);
		}
		{
			let t38 = Z2;
			t35 = bsl_r(t36, t38, t35);
		}
		let t39 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t35, x4, x5, arg8);
		let t40 = iota(0u32);
		x12_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 8);
		x12_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t41: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
		let mut t42 = Z2;
		let t43 = !t41;
		{
			let t44 = splat(1u32);
			t42 = bsl_r(t41, t44, t42);
		}
		{
			let t45 = Z2;
			t42 = bsl_r(t43, t45, t42);
		}
		let t46 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t42, x4, x5, arg8);
		x13_0 = ld_u32((t46.as_ptr() as *const u8) as *const u8, t40, 8);
		x13_4 = ld_u32((t46.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t47 = cne_r(x11, t33);
		if any(&t47) {
			x14 = x7 + x12_0;
			x15 = x8 + x13_0;
			let t48 = ix_on(t47, t0);
			let t49 = ld_u64(x1b as *const u8, t48, 64);
			let t50 = ix_on(t47, t0);
			let t51 = ld_u64(x1b as *const u8, t50, 64);
			let t52 = ix_on(t47, t0);
			let t53 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t52, 64);
			let t54 = ix_on(t47, t0);
			let t55 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t54, 64);
			let t56: R<2>;
			let t57 = bits(&t47);
			if t57.count_ones() <= 2 {
				let t58 = words4(t51);
				let t59 = words2(t53);
				let t60 = words2(t55);
				let mut t61 = [0u32; 8];
				let mut t62 = t57;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ice860f928a9372d0(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, 12u32, t59[j], t60[j]);
					t61[j] = t63;
				}
				t56 = regs2(t61);
			} else {
				t56 = ic7aab19cdb1ec431(l, lid0, t47, t51, 12u32, t53, t55);
			}
			let t64: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t65 = t56 + t64;
			let t66: R<2> = lo(t65);
			let t67 = t49 + cat_w(t66, Z2);
			x16 = lda_u32(t67, t47);
			let t68 = ix_on(t47, t0);
			let t69 = ld_u64(x1b as *const u8, t68, 64);
			let t70 = ix_on(t47, t0);
			let t71 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t70, 64);
			let t72 = splat(4u32);
			let t73 = t72 * x14;
			let t74 = t71 + t73;
			let t75: R<2> = lo(t74);
			let t76 = t69 + cat_w(t75, Z2);
			sta_u32(t76, t47, x16);
			let t77: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
			let mut t78 = Z2;
			let t79 = t47 & t77;
			let t80 = t47 & !t77;
			{
				let t81 = splat(1u32);
				t78 = bsl_r(t79, t81, t78);
			}
			{
				let t82 = splat(4294967295u32);
				t78 = bsl_r(t80, t82, t78);
			}
			let t83 = ix_on(t47, t0);
			let t84 = ld_u64(x1b as *const u8, t83, 64);
			let t85 = ix_on(t47, t0);
			let t86 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t85, 64);
			let t87 = t72 * x14;
			let t88 = t86 + t87;
			let t89: R<2> = lo(t88);
			let t90 = t84 + cat_w(t89, Z2);
			sta_u32(t90, t47, t78);
			let t91 = ix_on(t47, t0);
			let t92 = ld_u64(x1b as *const u8, t91, 64);
			let t93 = ix_on(t47, t0);
			let t94 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t93, 64);
			let t95 = t72 * x14;
			let t96 = t94 + t95;
			let t97: R<2> = lo(t96);
			let t98 = t92 + cat_w(t97, Z2);
			sta_u32(t98, t47, x15);
			let t99: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
			let t100 = ix_on(t47, t13);
			let t101 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t100, 48);
			let t102 = t101 + splat64(12u64);
			let t103 = lda_u32(t102, t47);
			let t104 = Z2;
			let t105 = cne_r(t103, t104);
			let t106 = t99 & t105;
			let t107 = t47 & t106;
			if any(&t107) {
				let t108 = ix_on(t107, t0);
				let t109 = ld_u64(x1b as *const u8, t108, 64);
				let t110 = ix_on(t107, t0);
				let t111 = ld_u32(x1b.wrapping_add(60u64 as usize) as *const u8, t110, 64);
				let t112 = t72 * x15;
				let t113 = t111 + t112;
				let t114: R<2> = lo(t113);
				let t115 = t109 + cat_w(t114, Z2);
				sta_u32(t115, t107, x16);
			}
			let t116 = t47 & !t106;
			if any(&t116) {
				let t117: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
				let t118 = t116 & t117;
				if any(&t118) {
					x17 = 0u32;
					let t119: R<2>;
					let t120 = bits(&t118);
					if t120.count_ones() <= 2 {
						let mut t121 = [0u32; 8];
						let mut t122 = t120;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(48)));
							t121[j] = t123;
						}
						t119 = regs2(t121);
					} else {
						t119 = i2d0516deba327b22(l, lid0, t118, x0b, x0i);
					}
					x18 = t119;
					let mut t124 = t118;
					loop {
						let t125 = splat(x17);
						let t126 = clt_r(t125, x18);
						t124 = t124 & t126;
						if !any(&t124) { break; }
						let t127: R<2>;
						let t128 = bits(&t124);
						if t128.count_ones() <= 2 {
							let mut t129 = [0u32; 8];
							let mut t130 = t128;
							while t130 != 0 {
								let j = t130.trailing_zeros() as usize;
								t130 &= t130 - 1;
								let t131 = ib9507f17ac7b4be4(l, lid0, splat(u32::MAX), x2);
								t129[j] = t131;
							}
							t127 = regs2(t129);
						} else {
							let t132 = ib9507f17ac7b4be4(l, lid0, t124, x2);
							t127 = splat(t132);
						}
						let t133 = splat(x17);
						let t134 = if5224915e3df1664(l, lid0, t124, x0b, x0i, x16, t133);
						icebc6bd4484b74ed(l, lid0, t124, x2, t127, x15, x17, t134);
						let t135 = t124 & live;
						let t136 = x17;
						x17 = x17.wrapping_add(1u32);
					}
				}
			}
		}
		x7 = x7 + x12_4;
		x8 = x8 + x13_4;
		x9 = x9.wrapping_add(x5);
	}
}

/// `phase_ixoffs`.
pub(super) unsafe fn i12d9a258c735a3ef(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t1, 312);
	let t3 = splat(1u32);
	let t4 = t2 + t3;
	let t5 = iota(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), t5[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t4[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t7, 312);
	let t9 = t8 + t3;
	let mut t10x = [0u32; 8];
	let mut t10y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t10x.as_mut_ptr().add(4 * r), t5[r]); vst1q_u32(t10y.as_mut_ptr().add(4 * r), t9[r]); }
	for j in 0..8 { t10x[j] = (t10x[j] as u32).checked_rem(t10y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t10x.as_ptr().add(0)), vld1q_u32(t10x.as_ptr().add(4))]);
	x7 = i2363d4b5ee35b12f(l, lid0, live, x0, x2b, x2i, x5);
	let t11 = i102e6ccedea24673(l, lid0, live, x0, x2b, x2i, x5);
	let t12 = live & t11;
	{
		live = live & !t12;
	}
	if any(&live) {
		x8 = Z2;
		let t13 = ix_on(live, t0);
		x9 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t13, 312);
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
						x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x5_j.wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(312)) as usize as u64) as u64).wrapping_add(220u64) as *const u32).read_unaligned()).wrapping_add(x10_j))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(104))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(104))) as usize as u64)) as u64)).wrapping_add(20u64) as *const u32).read_unaligned()).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(312))) as usize as u64)) as u64)).wrapping_add(228u64) as *const u32).read_unaligned()).wrapping_sub(1u32)))) < (x6_j)) {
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
			let t34 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t33, 312);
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
			let t54 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t53, 312);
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

/// `k0_pass_keep_inner`.
pub(super) unsafe fn i12f6012508926203(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: bool = false;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let [mut x19, mut x28, mut x29, mut x35, mut x36, mut x39, mut x40, mut x41, mut x42, mut x45, mut x48, mut x49, mut x50, mut x43_0, mut x44_0, mut x43_4, mut x44_4] = [Z2; 17];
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
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x15.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		return;
	}
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
		x20 = 0u32;
		't15: loop {
			if !(x20 < 9u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t16 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
		x22 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x21);
		x23 = i73aee4535311dec9(l, lid0, splat(u32::MAX), x15, x22);
		x24 = 32u32.wrapping_add(43u32 & (!7u32));
		x25 = 0u32;
		x26 = 0u32;
		loop {
			if !(x26 < x22) { break; }
			x27 = x9.wrapping_add(x26);
			let t17 = iota(x27);
			let t18 = splat(x22);
			let t19 = clt_r(t17, t18);
			let mut t20: R<2> = t19;
			if any(&t19) {
				let t21: R<4>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 16];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t26: u64 = t25 as u64;
						t23[j] = t26 as u32;
						t23[8 + j] = (t26 >> 32) as u32;
					}
					t21 = regs4(t23);
				} else {
					let t27 = splat64(x21 as usize as u64);
					t21 = ic5c2c3e00dec9560(l, lid0, t19, t27, t17);
				}
				let t28: R<2> = lo(t21);
				let t29: R<2>;
				let t30 = bits(&t19);
				if t30.count_ones() <= 2 {
					let t31 = words2(t28);
					let mut t32 = [0u32; 8];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = ie1e7791e88d68590(l, lid0, splat(u32::MAX), x16, t31[j]);
						t32[j] = t34;
					}
					t29 = regs2(t32);
				} else {
					t29 = i05850a8de96eae8d(l, lid0, t19, x16, t28);
				}
				let t35 = splat(4294967295u32);
				let t36 = ceq_r(t29, t35);
				t20 = bsl_r(t19, t36, t20);
			}
			x28 = t20;
			let mut t37 = Z2;
			let t38 = !x28;
			{
				let t39 = splat(1u32);
				t37 = bsl_r(x28, t39, t37);
			}
			{
				let t40 = Z2;
				t37 = bsl_r(t38, t40, t37);
			}
			let t41 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t37, x9, x10, arg8);
			x25 = x25.wrapping_add(t41);
			x26 = x26.wrapping_add(x10);
		}
		let t42 = splat(x25);
		x25 = ie582e0d07ffefe09(l, lid0, splat(u32::MAX), t42, x9, arg8);
		let t43 = Z2;
		x29 = t43;
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		} else {
			let t44 = iota(x9);
			let t45 = ceq_r(t44, t43);
			let t46 = live & t45;
			{
				let t47: R<2>;
				let t48 = bits(&t46);
				let mut t49 = [0u32; 8];
				let mut t50 = t48;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51 = i1423e850b4f1c39f(l, lid0, x16, x25);
					t49[j] = t51;
				}
				t47 = regs2(t49);
				x29 = bsl_r(t46, t47, x29);
			}
		}
		x30 = ie582e0d07ffefe09(l, lid0, splat(u32::MAX), x29, x9, arg8);
		x31 = ie8c4148a3aa998d1(l, lid0, splat(u32::MAX), x16, x25);
		let t52 = if6cfa2182ee8fe25(l, lid0, splat(u32::MAX), x16);
		let t53: u32;
		if ((x31) != (t52)) {
			t53 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t53 = 0u32;
		}
		x32 = t53;
		let t54: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 13u32, t54);
		let t55: u32;
		if x33 {
			t55 = 1u32;
		} else {
			t55 = 0u32;
		}
		let t56 = splat(t55);
		let t57 = i2e0b654f51d69200(l, lid0, splat(u32::MAX), t56, x9, x10, arg8);
		let t58 = splat(t57);
		let t59 = ie582e0d07ffefe09(l, lid0, splat(u32::MAX), t58, x9, arg8);
		if ((t59) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			i2aab61c1047d938d(l, lid0, splat(u32::MAX), x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t43;
		x36 = t43;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t43;
			let t60 = splat(4294967295u32);
			x40 = t60;
			x41 = t43;
			if (((x38) as u64 + 7) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 7) < ((x22) as u64) {
				let t61 = splat64(x21 as usize as u64);
				let t62 = iota(x38);
				let t63 = ic5c2c3e00dec9560(l, lid0, splat(u32::MAX), t61, t62);
				x39 = lo(t63);
				x40 = i05850a8de96eae8d(l, lid0, splat(u32::MAX), x16, x39);
				let t64: R<2>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
					let t65 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
					t64 = R(core::array::from_fn(|r| vld1q_u32((t65 as *const u32).add(4 * r))));
				} else {
					let mut t66 = Z2;
					if ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
						let t67 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
						let t68 = (4u32 as usize) * 1;
						t66 = ldj_u32(|j| t67.add(j * t68) as *const u8);
					} else {
						let t69: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(428u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
						t66 = ld_u32(x15 as *const u8, t69, 1);
					}
					t64 = t66;
				}
				x41 = t64;
			} else {
				let t70 = iota(x38);
				let t71 = splat(x22);
				let t72 = clt_r(t70, t71);
				let t73 = live & t72;
				if any(&t73) {
					let t74: R<4>;
					let t75 = bits(&t73);
					if t75.count_ones() <= 2 {
						let mut t76 = [0u32; 16];
						let mut t77 = t75;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
							let t79: u64 = t78 as u64;
							t76[j] = t79 as u32;
							t76[8 + j] = (t79 >> 32) as u32;
						}
						t74 = regs4(t76);
					} else {
						let t80 = splat64(x21 as usize as u64);
						t74 = ic5c2c3e00dec9560(l, lid0, t73, t80, t70);
					}
					let t81: R<2> = lo(t74);
					x39 = bsl_r(t73, t81, x39);
					let t82: R<2>;
					let t83 = bits(&t73);
					if t83.count_ones() <= 2 {
						let t84 = words2(x39);
						let mut t85 = [0u32; 8];
						let mut t86 = t83;
						while t86 != 0 {
							let j = t86.trailing_zeros() as usize;
							t86 &= t86 - 1;
							let t87 = ie1e7791e88d68590(l, lid0, splat(u32::MAX), x16, t84[j]);
							t85[j] = t87;
						}
						t82 = regs2(t85);
					} else {
						t82 = i05850a8de96eae8d(l, lid0, t73, x16, x39);
					}
					x40 = bsl_r(t73, t82, x40);
					let t88: R<2>;
					if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t73) {
						let t89 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
						t88 = R(core::array::from_fn(|r| vld1q_u32((t89 as *const u32).add(4 * r))));
					} else {
						let mut t90 = Z2;
						if ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t73) {
							let t91 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
							let t92 = (4u32 as usize) * 1;
							t90 = ldj_u32(|j| t91.add(j * t92) as *const u8);
						} else {
							let t93: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(428u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
							let t94 = ix_on(t73, t93);
							t90 = ld_u32(x15 as *const u8, t94, 1);
						}
						t88 = t90;
					}
					x41 = bsl_r(t73, t88, x41);
				}
			}
			let t95 = ceq_r(x40, t60);
			let t96 = iota(x38);
			let t97 = splat(x22);
			let t98 = clt_r(t96, t97);
			x42 = t98 & t95;
			let mut t99 = Z2;
			let t100 = !x42;
			{
				let t101 = splat(1u32);
				t99 = bsl_r(x42, t101, t99);
			}
			{
				t99 = bsl_r(t100, t43, t99);
			}
			let t102 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t99, x9, x10, arg8);
			let t103 = iota(0u32);
			x43_0 = ld_u32((t102.as_ptr() as *const u8) as *const u8, t103, 8);
			x43_4 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(4) as *const u8, t103, 8);
			let t104 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x41, x9, x10, arg8);
			x44_0 = ld_u32((t104.as_ptr() as *const u8) as *const u8, t103, 8);
			x44_4 = ld_u32((t104.as_ptr() as *const u8).wrapping_add(4) as *const u8, t103, 8);
			let t105 = splat(x30);
			let t106 = clt_r(x36, t105);
			let mut t107 = Z2;
			let t108 = !t106;
			{
				let t109 = splat(x30);
				let t110 = t109 - x36;
				let t111 = clt_r(t110, x43_4);
				let mut t112 = Z2;
				let t113 = t106 & t111;
				let t114 = t106 & !t111;
				{
					let t115 = splat(x30);
					let t116 = t115 - x36;
					t112 = bsl_r(t113, t116, t112);
				}
				{
					t112 = bsl_r(t114, x43_4, t112);
				}
				t107 = bsl_r(t106, t112, t107);
			}
			{
				t107 = bsl_r(t108, t43, t107);
			}
			x45 = t107;
			if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
			} else {
				let t117 = iota(x9);
				let t118 = ceq_r(t117, t43);
				let t119 = live & t118;
				{
					x46 = 0u32;
					let mut t120 = t119;
					loop {
						let t121 = splat(x46);
						let t122 = clt_r(t121, x45);
						t120 = t120 & t122;
						if !any(&t120) { break; }
						x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
						if any(&t120) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
						if any(&t120) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
						let t123 = t120 & live;
						let t124 = x46;
						x46 = x46.wrapping_add(1u32);
					}
				}
			}
			i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
			if (((x38) as u64 + 7) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 7) < ((x22) as u64) {
				x48 = x36 + x43_0;
				let t125 = cne_r(x40, t60);
				let mut t126 = Z2;
				let t127 = !t125;
				{
					t126 = bsl_r(t125, x40, t126);
				}
				if any(&t127) {
					let t128 = splat(x30);
					let t129 = clt_r(x48, t128);
					let mut t130 = Z2;
					let t131 = t127 & t129;
					let t132 = t127 & !t129;
					if any(&t131) {
						let t133 = splat(1u32);
						let t134 = t133 + x43_0;
						let t135 = ix_on(t131, t134);
						let t136 = arg8_x7 as *const u32;
						let mut t137 = Z2;
						let t138 = words2(t135);
						t137 = ldj_u32(|j| t136.add(t138[j] as usize) as *const u8);
						t130 = bsl_r(t131, t137, t130);
					}
					{
						let t139 = splat(x30);
						let t140 = x48 - t139;
						let t141 = splat(x24);
						let t142 = t140 * t141;
						let t143 = splat(x34);
						let t144 = t143 + t142;
						t130 = bsl_r(t132, t144, t130);
					}
					t126 = bsl_r(t127, t130, t126);
				}
				x49 = t126;
				x50 = x35 + x44_0;
				let t145 = splat(4u32);
				let t146 = x49 + t145;
				let t147 = words2(t146);
				stjf_u32(t43, |j| (x16 as *mut u8).add(t147[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t148 = splat(0u16 as u32);
					let t149 = words2(x49);
					stjf_u16(t148, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t149[j] as usize * 1));
					let t150 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t151 = splat(24u32);
				let t152 = x49 + t151;
				let t153 = splat(9u32);
				let t154 = words2(t152);
				stjf_u32(t153, |j| (x16 as *mut u8).add(t154[j] as usize * 1));
				let t155 = splat(28u32);
				let t156 = x49 + t155;
				let t157 = words2(t156);
				stjf_u32(t43, |j| (x16 as *mut u8).add(t157[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 9u32) { break; }
					let t158 = x50 + x41;
					let t159 = ie09770aa80847215(l, lid0, splat(u32::MAX), x15, x22, x23, t158, x52);
					let t160 = ie09770aa80847215(l, lid0, splat(u32::MAX), x15, x22, x23, x50, x52);
					let t161 = t159 - t160;
					let t162 = splat(32u32);
					let t163 = x49 + t162;
					let t164 = splat(4u32.wrapping_mul(x52));
					let t165 = t163 + t164;
					let t166 = words2(t165);
					stjf_u32(t161, |j| (x16 as *mut u8).add(t166[j] as usize * 1));
					let t167 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t168 = words2(x49);
				stjf_u32(x39, |j| (x16 as *mut u8).add(t168[j] as usize * 1));
				if any(&x42) {
					i721977ba6ac56a3d(l, lid0, x42, x16, x49);
				}
			} else {
				let t169 = splat(x22);
				let t170 = clt_r(t96, t169);
				let t171 = live & t170;
				if any(&t171) {
					x48 = x36 + x43_0;
					let t172 = cne_r(x40, t60);
					let mut t173 = Z2;
					let t174 = t171 & t172;
					let t175 = t171 & !t172;
					{
						t173 = bsl_r(t174, x40, t173);
					}
					if any(&t175) {
						let t176 = splat(x30);
						let t177 = clt_r(x48, t176);
						let mut t178 = Z2;
						let t179 = t175 & t177;
						let t180 = t175 & !t177;
						if any(&t179) {
							let t181 = splat(1u32);
							let t182 = t181 + x43_0;
							let t183 = ix_on(t179, t182);
							let t184 = arg8_x7 as *const u32;
							let mut t185 = Z2;
							let t186 = words2(t183);
							t185 = ldj_u32(|j| t184.add(t186[j] as usize) as *const u8);
							t178 = bsl_r(t179, t185, t178);
						}
						{
							let t187 = splat(x30);
							let t188 = x48 - t187;
							let t189 = splat(x24);
							let t190 = t188 * t189;
							let t191 = splat(x34);
							let t192 = t191 + t190;
							t178 = bsl_r(t180, t192, t178);
						}
						t173 = bsl_r(t175, t178, t173);
					}
					x49 = t173;
					x50 = x35 + x44_0;
					let t193 = splat(4u32);
					let t194 = x49 + t193;
					let t195 = words2(t194);
					stj_u32(t171, t43, |j| (x16 as *mut u8).add(t195[j] as usize * 1));
					x51 = 0u32;
					loop {
						if !(x51 < 4u32) { break; }
						let t196 = splat(0u16 as u32);
						let t197 = words2(x49);
						stj_u16(t171, t196, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t197[j] as usize * 1));
						let t198 = x51;
						x51 = x51.wrapping_add(1u32);
					}
					let t199 = splat(24u32);
					let t200 = x49 + t199;
					let t201 = splat(9u32);
					let t202 = words2(t200);
					stj_u32(t171, t201, |j| (x16 as *mut u8).add(t202[j] as usize * 1));
					let t203 = splat(28u32);
					let t204 = x49 + t203;
					let t205 = words2(t204);
					stj_u32(t171, t43, |j| (x16 as *mut u8).add(t205[j] as usize * 1));
					x52 = 0u32;
					loop {
						if !(x52 < 9u32) { break; }
						let t206 = x50 + x41;
						let t207: R<2>;
						let t208 = bits(&t171);
						if t208.count_ones() <= 2 {
							let t209 = words2(t206);
							let mut t210 = [0u32; 8];
							let mut t211 = t208;
							while t211 != 0 {
								let j = t211.trailing_zeros() as usize;
								t211 &= t211 - 1;
								let t212 = i199232165f3975d4(l, lid0, splat(u32::MAX), x15, x22, x23, t209[j], x52);
								t210[j] = t212;
							}
							t207 = regs2(t210);
						} else {
							t207 = ie09770aa80847215(l, lid0, t171, x15, x22, x23, t206, x52);
						}
						let t213: R<2>;
						let t214 = bits(&t171);
						if t214.count_ones() <= 2 {
							let t215 = words2(x50);
							let mut t216 = [0u32; 8];
							let mut t217 = t214;
							while t217 != 0 {
								let j = t217.trailing_zeros() as usize;
								t217 &= t217 - 1;
								let t218 = i199232165f3975d4(l, lid0, splat(u32::MAX), x15, x22, x23, t215[j], x52);
								t216[j] = t218;
							}
							t213 = regs2(t216);
						} else {
							t213 = ie09770aa80847215(l, lid0, t171, x15, x22, x23, x50, x52);
						}
						let t219 = t207 - t213;
						let t220 = splat(32u32);
						let t221 = x49 + t220;
						let t222 = splat(4u32.wrapping_mul(x52));
						let t223 = t221 + t222;
						let t224 = words2(t223);
						stj_u32(t171, t219, |j| (x16 as *mut u8).add(t224[j] as usize * 1));
						let t225 = x52;
						x52 = x52.wrapping_add(1u32);
					}
					let t226 = words2(x49);
					stj_u32(t171, x39, |j| (x16 as *mut u8).add(t226[j] as usize * 1));
					let t227 = t171 & x42;
					if any(&t227) {
						i721977ba6ac56a3d(l, lid0, t227, x16, x49);
					}
				}
			}
			x36 = x36 + x43_4;
			x35 = x35 + x44_4;
			i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
			x37 = x37.wrapping_add(x10);
		}
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		} else {
			let t228 = iota(x9);
			let t229 = ceq_r(t228, t43);
			let t230 = live & t229;
			{
				if any(&t230) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
				if ((x25) > (x30)) {
					if any(&t230) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
				}
			}
		}
	} else {
		let t231 = iota(x9);
		let t232 = Z2;
		let t233 = ceq_r(t231, t232);
		let t234 = live & t233;
		if any(&t234) {
			x18 = 0u32;
			let mut t235 = t234;
			loop {
				let t236: R<2>;
				let t237 = bits(&t235);
				let mut t238 = [0u32; 8];
				let mut t239 = t237;
				while t239 != 0 {
					let j = t239.trailing_zeros() as usize;
					t239 &= t239 - 1;
					let t240 = i2f8ba3661375c634(l, lid0, x17);
					t238[j] = t240;
				}
				t236 = regs2(t238);
				let t241 = splat(x18);
				let t242 = clt_r(t241, t236);
				t235 = t235 & t242;
				if !any(&t235) { break; }
				let mut t243 = Z2;
				let t244: R<4>;
				let t245 = bits(&t235);
				let mut t246 = [0u32; 16];
				let mut t247 = t245;
				while t247 != 0 {
					let j = t247.trailing_zeros() as usize;
					t247 &= t247 - 1;
					let t248 = ic7474d6b40a5db1b(l, lid0, x17, x18);
					let t249: u64 = t248 as u64;
					t246[j] = t249 as u32;
					t246[8 + j] = (t249 >> 32) as u32;
				}
				t244 = regs4(t246);
				let t250: R<2> = lo(t244);
				let t251: R<2>;
				let t252 = bits(&t235);
				let t253 = words2(t250);
				let mut t254 = [0u32; 8];
				let mut t255 = t252;
				while t255 != 0 {
					let j = t255.trailing_zeros() as usize;
					t255 &= t255 - 1;
					let t256 = i69825a8425b8a772(l, lid0, splat(u32::MAX), x16, t253[j]);
					t254[j] = t256;
				}
				t251 = regs2(t254);
				x19 = t251;
				let t257 = splat(4294967295u32);
				let t258 = ceq_r(x19, t257);
				let t259 = t235 & t258;
				if any(&t259) {
					t243 = t243 | t259;
				}
				let t260: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t235[r], live[r]), t243[r])));
				if any(&t260) {
					let t261 = words2(x19);
					stj_u32(t260, t257, |j| (x16 as *mut u8).add(t261[j] as usize * 1));
					let t262 = splat(8u32);
					let t263 = x19 + t262;
					let t264 = splat((x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32);
					let t265 = words2(t263);
					stj_u32(t260, t264, |j| (x16 as *mut u8).add(t265[j] as usize * 1));
					let t266 = words2(x19);
					let t267 = bits(&t260);
					if t267 != 0 { let j = 31 - t267.leading_zeros() as usize; (x16.wrapping_add(376usize) as *mut u64).write_unaligned((t266[j] as usize).wrapping_mul(1) as u64); }
				}
				let t268 = t235 & live;
				let t269 = x18;
				x18 = x18.wrapping_add(1u32);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, live);
		x20 = 0u32;
		't270: loop {
			if !(x20 < 9u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t271 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = ib13af61765e5a2b3(l, lid0, live, arg0, arg2);
		x22 = i6416d751ff0676a5(l, lid0, live, x21);
		x23 = i73aee4535311dec9(l, lid0, live, x15, x22);
		x24 = 32u32.wrapping_add(43u32 & (!7u32));
		x25 = 0u32;
		x26 = 0u32;
		loop {
			if !(x26 < x22) { break; }
			x27 = x9.wrapping_add(x26);
			let t272 = iota(x27);
			let t273 = splat(x22);
			let t274 = clt_r(t272, t273);
			let t275 = live & t274;
			let mut t276: R<2> = t274;
			if any(&t275) {
				let t277: R<4>;
				let t278 = bits(&t275);
				if t278.count_ones() <= 2 {
					let mut t279 = [0u32; 16];
					let mut t280 = t278;
					while t280 != 0 {
						let j = t280.trailing_zeros() as usize;
						t280 &= t280 - 1;
						let t281 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t282: u64 = t281 as u64;
						t279[j] = t282 as u32;
						t279[8 + j] = (t282 >> 32) as u32;
					}
					t277 = regs4(t279);
				} else {
					let t283 = splat64(x21 as usize as u64);
					t277 = ic5c2c3e00dec9560(l, lid0, t275, t283, t272);
				}
				let t284: R<2> = lo(t277);
				let t285: R<2>;
				let t286 = bits(&t275);
				if t286.count_ones() <= 2 {
					let t287 = words2(t284);
					let mut t288 = [0u32; 8];
					let mut t289 = t286;
					while t289 != 0 {
						let j = t289.trailing_zeros() as usize;
						t289 &= t289 - 1;
						let t290 = ie1e7791e88d68590(l, lid0, splat(u32::MAX), x16, t287[j]);
						t288[j] = t290;
					}
					t285 = regs2(t288);
				} else {
					t285 = i05850a8de96eae8d(l, lid0, t275, x16, t284);
				}
				let t291 = splat(4294967295u32);
				let t292 = ceq_r(t285, t291);
				t276 = bsl_r(t275, t292, t276);
			}
			x28 = t276;
			let mut t293 = Z2;
			let t294 = live & x28;
			let t295 = live & !x28;
			{
				let t296 = splat(1u32);
				t293 = bsl_r(t294, t296, t293);
			}
			{
				t293 = bsl_r(t295, t232, t293);
			}
			let t297 = i095ce40603a4dd25(l, lid0, live, t293, x9, x10, arg8);
			x25 = x25.wrapping_add(t297);
			x26 = x26.wrapping_add(x10);
		}
		let t298 = splat(x25);
		x25 = ie582e0d07ffefe09(l, lid0, live, t298, x9, arg8);
		x29 = t232;
		let t299 = ceq_r(t231, t232);
		let t300 = live & t299;
		{
			let t301: R<2>;
			let t302 = bits(&t300);
			let mut t303 = [0u32; 8];
			let mut t304 = t302;
			while t304 != 0 {
				let j = t304.trailing_zeros() as usize;
				t304 &= t304 - 1;
				let t305 = i1423e850b4f1c39f(l, lid0, x16, x25);
				t303[j] = t305;
			}
			t301 = regs2(t303);
			x29 = bsl_r(t300, t301, x29);
		}
		x30 = ie582e0d07ffefe09(l, lid0, live, x29, x9, arg8);
		x31 = ie8c4148a3aa998d1(l, lid0, live, x16, x25);
		let t306 = if6cfa2182ee8fe25(l, lid0, live, x16);
		let t307: u32;
		if ((x31) != (t306)) {
			t307 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t307 = 0u32;
		}
		x32 = t307;
		let t308: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = i8e0c80718530827d(l, lid0, live, arg5, 13u32, t308);
		let t309: u32;
		if x33 {
			t309 = 1u32;
		} else {
			t309 = 0u32;
		}
		let t310 = splat(t309);
		let t311 = i2e0b654f51d69200(l, lid0, live, t310, x9, x10, arg8);
		let t312 = splat(t311);
		let t313 = ie582e0d07ffefe09(l, lid0, live, t312, x9, arg8);
		if ((t313) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			i2aab61c1047d938d(l, lid0, live, x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t232;
		x36 = t232;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t232;
			let t314 = splat(4294967295u32);
			x40 = t314;
			x41 = t232;
			let t315 = iota(x38);
			let t316 = splat(x22);
			let t317 = clt_r(t315, t316);
			let t318 = live & t317;
			if any(&t318) {
				let t319: R<4>;
				let t320 = bits(&t318);
				if t320.count_ones() <= 2 {
					let mut t321 = [0u32; 16];
					let mut t322 = t320;
					while t322 != 0 {
						let j = t322.trailing_zeros() as usize;
						t322 &= t322 - 1;
						let t323 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
						let t324: u64 = t323 as u64;
						t321[j] = t324 as u32;
						t321[8 + j] = (t324 >> 32) as u32;
					}
					t319 = regs4(t321);
				} else {
					let t325 = splat64(x21 as usize as u64);
					t319 = ic5c2c3e00dec9560(l, lid0, t318, t325, t315);
				}
				let t326: R<2> = lo(t319);
				x39 = bsl_r(t318, t326, x39);
				let t327: R<2>;
				let t328 = bits(&t318);
				if t328.count_ones() <= 2 {
					let t329 = words2(x39);
					let mut t330 = [0u32; 8];
					let mut t331 = t328;
					while t331 != 0 {
						let j = t331.trailing_zeros() as usize;
						t331 &= t331 - 1;
						let t332 = ie1e7791e88d68590(l, lid0, splat(u32::MAX), x16, t329[j]);
						t330[j] = t332;
					}
					t327 = regs2(t330);
				} else {
					t327 = i05850a8de96eae8d(l, lid0, t318, x16, x39);
				}
				x40 = bsl_r(t318, t327, x40);
				let t333: R<2>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t318) {
					let t334 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
					t333 = R(core::array::from_fn(|r| vld1q_u32((t334 as *const u32).add(4 * r))));
				} else {
					let mut t335 = Z2;
					if ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t318) {
						let t336 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
						let t337 = (4u32 as usize) * 1;
						t335 = ldj_u32(|j| t336.add(j * t337) as *const u8);
					} else {
						let t338: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(428u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
						let t339 = ix_on(t318, t338);
						t335 = ld_u32(x15 as *const u8, t339, 1);
					}
					t333 = t335;
				}
				x41 = bsl_r(t318, t333, x41);
			}
			let t340 = ceq_r(x40, t314);
			let t341 = splat(x22);
			let t342 = clt_r(t315, t341);
			x42 = t342 & t340;
			let mut t343 = Z2;
			let t344 = live & x42;
			let t345 = live & !x42;
			{
				let t346 = splat(1u32);
				t343 = bsl_r(t344, t346, t343);
			}
			{
				t343 = bsl_r(t345, t232, t343);
			}
			let t347 = i0f499d605d2cc203(l, lid0, live, t343, x9, x10, arg8);
			let t348 = iota(0u32);
			let t349 = ix_on(live, t348);
			x43_0 = ld_u32((t347.as_ptr() as *const u8) as *const u8, t349, 8);
			let t350 = ix_on(live, t348);
			x43_4 = ld_u32((t347.as_ptr() as *const u8).wrapping_add(4) as *const u8, t350, 8);
			let t351 = i0f499d605d2cc203(l, lid0, live, x41, x9, x10, arg8);
			let t352 = ix_on(live, t348);
			x44_0 = ld_u32((t351.as_ptr() as *const u8) as *const u8, t352, 8);
			let t353 = ix_on(live, t348);
			x44_4 = ld_u32((t351.as_ptr() as *const u8).wrapping_add(4) as *const u8, t353, 8);
			let t354 = splat(x30);
			let t355 = clt_r(x36, t354);
			let mut t356 = Z2;
			let t357 = live & t355;
			let t358 = live & !t355;
			{
				let t359 = splat(x30);
				let t360 = t359 - x36;
				let t361 = clt_r(t360, x43_4);
				let mut t362 = Z2;
				let t363 = t357 & t361;
				let t364 = t357 & !t361;
				{
					let t365 = splat(x30);
					let t366 = t365 - x36;
					t362 = bsl_r(t363, t366, t362);
				}
				{
					t362 = bsl_r(t364, x43_4, t362);
				}
				t356 = bsl_r(t357, t362, t356);
			}
			{
				t356 = bsl_r(t358, t232, t356);
			}
			x45 = t356;
			let t367 = ceq_r(t231, t232);
			let t368 = live & t367;
			{
				x46 = 0u32;
				let mut t369 = t368;
				loop {
					let t370 = splat(x46);
					let t371 = clt_r(t370, x45);
					t369 = t369 & t371;
					if !any(&t369) { break; }
					x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
					if any(&t369) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
					if any(&t369) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
					let t372 = t369 & live;
					let t373 = x46;
					x46 = x46.wrapping_add(1u32);
				}
			}
			i33c4e8cd5e2c45f5(l, lid0, live);
			let t374 = splat(x22);
			let t375 = clt_r(t315, t374);
			let t376 = live & t375;
			if any(&t376) {
				x48 = x36 + x43_0;
				let t377 = cne_r(x40, t314);
				let mut t378 = Z2;
				let t379 = t376 & t377;
				let t380 = t376 & !t377;
				{
					t378 = bsl_r(t379, x40, t378);
				}
				if any(&t380) {
					let t381 = splat(x30);
					let t382 = clt_r(x48, t381);
					let mut t383 = Z2;
					let t384 = t380 & t382;
					let t385 = t380 & !t382;
					if any(&t384) {
						let t386 = splat(1u32);
						let t387 = t386 + x43_0;
						let t388 = ix_on(t384, t387);
						let t389 = arg8_x7 as *const u32;
						let mut t390 = Z2;
						let t391 = words2(t388);
						t390 = ldj_u32(|j| t389.add(t391[j] as usize) as *const u8);
						t383 = bsl_r(t384, t390, t383);
					}
					{
						let t392 = splat(x30);
						let t393 = x48 - t392;
						let t394 = splat(x24);
						let t395 = t393 * t394;
						let t396 = splat(x34);
						let t397 = t396 + t395;
						t383 = bsl_r(t385, t397, t383);
					}
					t378 = bsl_r(t380, t383, t378);
				}
				x49 = t378;
				x50 = x35 + x44_0;
				let t398 = splat(4u32);
				let t399 = x49 + t398;
				let t400 = words2(t399);
				stj_u32(t376, t232, |j| (x16 as *mut u8).add(t400[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t401 = splat(0u16 as u32);
					let t402 = words2(x49);
					stj_u16(t376, t401, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t402[j] as usize * 1));
					let t403 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t404 = splat(24u32);
				let t405 = x49 + t404;
				let t406 = splat(9u32);
				let t407 = words2(t405);
				stj_u32(t376, t406, |j| (x16 as *mut u8).add(t407[j] as usize * 1));
				let t408 = splat(28u32);
				let t409 = x49 + t408;
				let t410 = words2(t409);
				stj_u32(t376, t232, |j| (x16 as *mut u8).add(t410[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 9u32) { break; }
					let t411 = x50 + x41;
					let t412: R<2>;
					let t413 = bits(&t376);
					if t413.count_ones() <= 2 {
						let t414 = words2(t411);
						let mut t415 = [0u32; 8];
						let mut t416 = t413;
						while t416 != 0 {
							let j = t416.trailing_zeros() as usize;
							t416 &= t416 - 1;
							let t417 = i199232165f3975d4(l, lid0, splat(u32::MAX), x15, x22, x23, t414[j], x52);
							t415[j] = t417;
						}
						t412 = regs2(t415);
					} else {
						t412 = ie09770aa80847215(l, lid0, t376, x15, x22, x23, t411, x52);
					}
					let t418: R<2>;
					let t419 = bits(&t376);
					if t419.count_ones() <= 2 {
						let t420 = words2(x50);
						let mut t421 = [0u32; 8];
						let mut t422 = t419;
						while t422 != 0 {
							let j = t422.trailing_zeros() as usize;
							t422 &= t422 - 1;
							let t423 = i199232165f3975d4(l, lid0, splat(u32::MAX), x15, x22, x23, t420[j], x52);
							t421[j] = t423;
						}
						t418 = regs2(t421);
					} else {
						t418 = ie09770aa80847215(l, lid0, t376, x15, x22, x23, x50, x52);
					}
					let t424 = t412 - t418;
					let t425 = splat(32u32);
					let t426 = x49 + t425;
					let t427 = splat(4u32.wrapping_mul(x52));
					let t428 = t426 + t427;
					let t429 = words2(t428);
					stj_u32(t376, t424, |j| (x16 as *mut u8).add(t429[j] as usize * 1));
					let t430 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t431 = words2(x49);
				stj_u32(t376, x39, |j| (x16 as *mut u8).add(t431[j] as usize * 1));
				let t432 = t376 & x42;
				if any(&t432) {
					i721977ba6ac56a3d(l, lid0, t432, x16, x49);
				}
			}
			x36 = x36 + x43_4;
			x35 = x35 + x44_4;
			i33c4e8cd5e2c45f5(l, lid0, live);
			x37 = x37.wrapping_add(x10);
		}
		let t433 = ceq_r(t231, t232);
		let t434 = live & t433;
		{
			if any(&t434) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
			if ((x25) > (x30)) {
				if any(&t434) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
			}
		}
	}
}

/// `order_passes_items_inner`.
pub(super) unsafe fn i13029dde3846fd5b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie3a42947ca1a5272(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie3a42947ca1a5272(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_sk`.
pub(super) unsafe fn i13051206617fb895(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(2u32);
	res = ib22974c45b223b2c(l, lid0, live, t0, t1, x1, t2);
	return res;
}

/// `cache_order`.
#[inline]
pub(super) unsafe fn i131a5e37e2071bfb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8) -> u32 {
    let a0: u32 = (x2.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = i4cdfbbebd37ec974(l, lid0, live, x0, x1, a0, x2.wrapping_add(80usize));
	return res;
}

/// `k0_pass_scan_items_n`.
#[inline]
pub(super) unsafe fn i131cb315b1b13886(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_grp`.
pub(super) unsafe fn i134d6677b6fd3570(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32, x4: &mut R<2>, x5: &mut R<4>, x6: &mut R<2>, x7: &mut R<4>, x8: &mut R<2>) -> R<2> {
	let [mut x9, mut x10] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	(*x4) = t0;
	let t1 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	(*x6) = t1;
	let t2 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	(*x8) = t2;
	let t3 = i5b5f1786a106057f(l, lid0, live, x0, x1);
	let t4 = splat(4u32);
	let t5 = x2 + t4;
	let t6 = splat(8u32);
	let t7 = t6 * t5;
	let t8 = t3 + t7;
	let t9 = ix_on(live, t8);
	let t10 = ld_u64(x0 as *const u8, t9, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0] = bsl_w(live, t10, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
	let t11 = i5b5f1786a106057f(l, lid0, live, x0, x1);
	let t12 = splat(7u32);
	let t13 = x2 + t12;
	let t14 = t6 * t13;
	let t15 = t11 + t14;
	let t16 = ix_on(live, t15);
	let t17 = ld_u64(x0 as *const u8, t16, 1);
	(*(core::ptr::addr_of_mut!(*x7) as *mut [R<4>; 1]))[0] = bsl_w(live, t17, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<4>; 1]))[0]);
	if ((x3) == (6u32)) {
		res = Z2;
		return res;
	}
	let t18 = i5b5f1786a106057f(l, lid0, live, x0, x1);
	let t19 = Z2;
	let t20 = x2 + t19;
	let t21 = t6 * t20;
	let t22 = t18 + t21;
	let t23 = ix_on(live, t22);
	let t24 = ld_u64(x0 as *const u8, t23, 1);
	let t25 = t24 & splat64(2i64 as u64);
	x9 = ne64(t25, splat64(0i64 as u64));
	let t26 = i5b5f1786a106057f(l, lid0, live, x0, x1);
	let t27 = x2 + t6;
	let t28 = t6 * t27;
	let t29 = t26 + t28;
	let t30 = ix_on(live, t29);
	let t31 = ld_u64(x0 as *const u8, t30, 1);
	x10 = lo(t31);
	let t32 = splat(1u32);
	let t33 = ceq_r(x10, t32);
	let t34 = live & t33;
	{
		(*x4) = bsl_r(t34, x9, *x4);
	}
	let t35 = live & !t33;
	{
		let t36 = splat(2u32);
		let t37 = ceq_r(x10, t36);
		let t38 = t35 & t37;
		{
			let t39 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			(*x8) = bsl_r(t38, t39, *x8);
		}
		let t40 = t35 & !t37;
		{
			let t41 = eq64((*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<4>; 1]))[0]);
			let t42 = x9 & t41;
			let t43 = !t42;
			let t44 = t40 & t43;
			{
				(*x4) = bsl_r(t44, x9, *x4);
				let t45 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				(*x6) = bsl_r(t44, t45, *x6);
			}
		}
	}
	let mut t46 = Z2;
	let t47 = live & (*x4);
	let t48 = live & !(*x4);
	{
		t46 = bsl_r(t47, t32, t46);
	}
	{
		t46 = bsl_r(t48, t19, t46);
	}
	let mut t49 = Z2;
	let t50 = live & (*x6);
	let t51 = live & !(*x6);
	{
		t49 = bsl_r(t50, t32, t49);
	}
	{
		t49 = bsl_r(t51, t19, t49);
	}
	res = t46 + t49;
	return res;
}

/// `phase_ranges`.
pub(super) unsafe fn i135d85f188c0fbce(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut x9: u32 = 0;
	let mut x10: i64 = 0;
	let mut x11: i64 = 0;
	let mut x12: u32 = 0;
	let mut live = splat(u32::MAX);
	x4 = 0u32;
	x5 = x3;
	x6 = 0u32;
	loop {
		if !(x5 >= (x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x6 = x6.wrapping_add((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		x5 = x5.wrapping_sub((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = x6.wrapping_add(x5.wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
	x7 = 9223372036854775807i64;
	x8 = (-9223372036854775807i64).wrapping_sub(1i64);
	x9 = 0u32;
	loop {
		if !(x9 < (x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x10 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))) as u64) as usize) as *const i64).read_unaligned();
		x11 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
		let t1: i64;
		if ((x10) < (x7)) {
			t1 = x10;
		} else {
			t1 = x7;
		}
		x7 = t1;
		let t2: i64;
		if ((x11) > (x8)) {
			t2 = x11;
		} else {
			t2 = x8;
		}
		x8 = t2;
		let t3 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t4: u32 = (x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(120u32);
	x12 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t4, 8u32);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)) as u64) as usize) as *mut i64).write_unaligned(x7);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(x8);
}

/// `ch_measure`.
#[inline(never)]
pub(super) unsafe fn i1373e6eb4923f206(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x7: bool = false;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x3, mut x6, mut x8, mut x9, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x42, mut x43] = [Z2; 33];
	let [mut x4, mut x5, mut x10, mut x11, mut x14] = [Z4; 5];
	let mut live = k;
	if !any(&live) { return; }
	x3 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(24u32).wrapping_add(2560u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(24u32))));
	let t0 = Z2;
	let t1 = words2(x3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t1[j] as usize * 1));
	let t2 = splat(4u32);
	let t3 = x3 + t2;
	let t4 = words2(t3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t4[j] as usize * 1));
	let t5 = splat(8u32);
	let t6 = x3 + t5;
	let t7 = words2(t6);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(12u32);
	let t9 = x3 + t8;
	let t10 = words2(t9);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t10[j] as usize * 1));
	let t11 = iota(x2);
	let t12 = iec62c99b447070c7(l, lid0, live, x0, t11);
	let t13 = splat(4294967295u32);
	let t14 = ceq_r(t12, t13);
	let t15 = live & t14;
	{
		live = live & !t15;
	}
	if any(&live) {
		let t16 = splat64(a0 as usize as u64);
		let t17 = splat(a1);
		x4 = ib22974c45b223b2c(l, lid0, live, t16, t17, t11, t0);
		let t18 = splat(1u32);
		x5 = ib22974c45b223b2c(l, lid0, live, t16, t17, t11, t18);
		x6 = ib360deddde8ce5f7(l, lid0, live, x0, x1, x4, x5);
		x7 = 1i32 != 0;
		x8 = t0;
		x9 = t0;
		let t19 = splat64(0i64 as u64);
		x10 = t19;
		x11 = t19;
		x12 = i7dbdae0436ccd8e1(l, lid0, live, x0, x4, x5, 1i32 != 0, t19, t19);
		let mut t20 = live;
		loop {
			let t21 = cne_r(x12, t13);
			t20 = t20 & t21;
			if !any(&t20) { break; }
			let mut t22 = Z2;
			x10 = i13051206617fb895(l, lid0, t20, x0, x12);
			x11 = i01879d3765351561(l, lid0, t20, x0, x12);
			x7 = 0i32 != 0;
			x13 = icfb3d2082cf714c9(l, lid0, t20, x0, x4, x5, x10, x11);
			let t23 = splat(a2);
			x14 = ib22974c45b223b2c(l, lid0, t20, t16, t23, x12, t2);
			let t24 = x8;
			x8 = x8 - t20;
			let t25 = splat(16u32);
			let t26 = cgt_r(x13, t25);
			let t27 = ceq_r(x9, t0);
			let t28 = t26 & t27;
			let t29 = t20 & t28;
			{
				let t30 = splat(2u32);
				x9 = bsl_r(t29, t30, x9);
			}
			let t31: R<4>;
			let t32 = bits(&t20);
			if t32.count_ones() <= 2 {
				let mut t33 = [0u32; 16];
				let mut t34 = t32;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 27u32);
					let t36: u64 = t35 as u64;
					t33[j] = t36 as u32;
					t33[8 + j] = (t36 >> 32) as u32;
				}
				t31 = regs4(t33);
			} else {
				let t37 = i2d811dd0d40d6ed8(l, lid0, t20, x1, 27u32);
				t31 = splat64(t37 as u64);
			}
			let t38 = eq64(x14, t31);
			let t39 = t20 & t38;
			if any(&t39) {
				let t40 = splat(5u32);
				let t41 = ib22974c45b223b2c(l, lid0, t39, t16, t23, x12, t40);
				let t42 = ceq_r(x13, t0);
				let mut t43 = Z2;
				let t44 = t39 & t42;
				let t45 = t39 & !t42;
				{
					t43 = bsl_r(t44, t0, t43);
				}
				{
					let t46 = x13 - t18;
					t43 = bsl_r(t45, t46, t43);
				}
				let t47: R<2>;
				let t48 = bits(&t39);
				if t48.count_ones() <= 2 {
					let t49 = words4(t41);
					let t50 = words2(t43);
					let mut t51 = [0u32; 8];
					let mut t52 = t48;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i207aba98f9cea33c(l, lid0, splat(u32::MAX), x1, ((t49[8 + j] as u64) << 32 | t49[j] as u64) as i64, t50[j]);
						t51[j] = t53;
					}
					t47 = regs2(t51);
				} else {
					let t54 = splat64(x1 as usize as u64);
					t47 = i0248f7468e0d64f3(l, lid0, t39, t54, t41, t43);
				}
				let t55 = ceq_r(t47, t13);
				let t56 = ceq_r(x9, t0);
				let t57 = t55 & t56;
				let t58 = t39 & t57;
				{
					let t59 = splat(10u32);
					x9 = bsl_r(t58, t59, x9);
				}
				t22 = t22 | t39;
			}
			let t60: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t20[r], live[r]), t22[r])));
			if any(&t60) {
				let t61: R<4>;
				let t62 = bits(&t60);
				if t62.count_ones() <= 2 {
					let mut t63 = [0u32; 16];
					let mut t64 = t62;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 26u32);
						let t66: u64 = t65 as u64;
						t63[j] = t66 as u32;
						t63[8 + j] = (t66 >> 32) as u32;
					}
					t61 = regs4(t63);
				} else {
					let t67 = i2d811dd0d40d6ed8(l, lid0, t60, x1, 26u32);
					t61 = splat64(t67 as u64);
				}
				let t68 = eq64(x14, t61);
				let t69 = t60 & !t68;
				let mut t70: R<2> = t68;
				if any(&t69) {
					let t71: R<4>;
					let t72 = bits(&t69);
					if t72.count_ones() <= 2 {
						let mut t73 = [0u32; 16];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 28u32);
							let t76: u64 = t75 as u64;
							t73[j] = t76 as u32;
							t73[8 + j] = (t76 >> 32) as u32;
						}
						t71 = regs4(t73);
					} else {
						let t77 = i2d811dd0d40d6ed8(l, lid0, t69, x1, 28u32);
						t71 = splat64(t77 as u64);
					}
					let t78 = eq64(x14, t71);
					t70 = bsl_r(t69, t78, t70);
				}
				let t79 = t60 & t70;
				if any(&t79) {
					t22 = t22 | t79;
				}
				let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t60[r], live[r]), t22[r])));
				if any(&t80) {
					let t81 = splat(5u32);
					let t82 = ib22974c45b223b2c(l, lid0, t80, t16, t23, x12, t81);
					let t83: R<2>;
					let t84 = bits(&t80);
					if t84.count_ones() <= 2 {
						let t85 = words4(t82);
						let t86 = words2(x13);
						let mut t87 = [0u32; 8];
						let mut t88 = t84;
						while t88 != 0 {
							let j = t88.trailing_zeros() as usize;
							t88 &= t88 - 1;
							let t89 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t85[8 + j] as u64) << 32 | t85[j] as u64) as i64, t86[j]);
							t87[j] = t89;
						}
						t83 = regs2(t87);
					} else {
						let t90 = splat64(x1 as usize as u64);
						t83 = iec951196566f6949(l, lid0, t80, t90, t82, x13);
					}
					x15 = t83;
					let t91 = cne_r(x15, t13);
					let t92 = !x6;
					let t93 = t91 & t92;
					let t94 = splat(6u32);
					let t95 = cne_r(x15, t94);
					let t96 = t93 & t95;
					let t97 = ceq_r(x9, t0);
					let t98 = t96 & t97;
					let t99 = t80 & t98;
					{
						let t100 = splat(3u32);
						x9 = bsl_r(t99, t100, x9);
					}
				}
			}
			let t101 = t20 & live;
			let t102 = i7dbdae0436ccd8e1(l, lid0, t101, x0, x4, x5, x7, x10, x11);
			x12 = bsl_r(t101, t102, x12);
		}
		let t103 = splat64(((-1i32) as i64) as u64);
		let t104 = splat64(((-1i32) as i64) as u64);
		x16 = icfb3d2082cf714c9(l, lid0, live, x0, x4, x5, t103, t104);
		let t105 = splat(16u32);
		let t106 = x3 + t105;
		let t107 = ix_on(live, t106);
		x17 = ld_u32(x1 as *const u8, t107, 1);
		let t108 = splat(20u32);
		let t109 = x3 + t108;
		let t110 = ix_on(live, t109);
		let t111 = ld_u32(x1 as *const u8, t110, 1);
		let t112 = splat(184u32);
		let t113 = t112 * t111;
		let t114 = splat((x1.wrapping_add(584usize) as *const u32).read_unaligned());
		x18 = t114 + t113;
		let t115 = splat(64u32);
		let t116 = cgt_r(x8, t115);
		let t117 = live & t116;
		{
			x9 = bsl_r(t117, t18, x9);
		}
		let t118 = live & !t116;
		{
			let t119 = cgt_r(x16, t105);
			let t120 = ceq_r(x9, t0);
			let t121 = t119 & t120;
			let t122 = t118 & t121;
			{
				let t123 = splat(2u32);
				x9 = bsl_r(t122, t123, x9);
			}
		}
		let t124 = ceq_r(x9, t0);
		let t125 = cgt_r(x17, t0);
		let t126 = t124 & t125;
		let t127 = live & t126;
		if any(&t127) {
			let t128 = i4ad4cbb3671370ac(l, lid0, t127, x0, x1, x18, x17, x4, x5, x6);
			x9 = bsl_r(t127, t128, x9);
		}
		let t129 = cne_r(x9, t0);
		let t130 = live & t129;
		if any(&t130) {
			let t131 = x3 + t8;
			let t132 = words2(t131);
			stj_u32(t130, x9, |j| (x1 as *mut u8).add(t132[j] as usize * 1));
			live = live & !t130;
		}
		if any(&live) {
			x22 = i017886324786ec2a(l, lid0, live, x0, x1, x4, x5, 0u32, t0, x18, x17, &mut x19, &mut x20, &mut x21);
			let mut t133 = Z2;
			let t134 = live & x6;
			let t135 = live & !x6;
			{
				t133 = bsl_r(t134, t0, t133);
			}
			{
				t133 = bsl_r(t135, t18, t133);
			}
			x23 = t133;
			let t136 = x22 + x23;
			x24 = i9c0780329f40aa36(l, lid0, live, t136, x19, x16);
			let mut t137 = Z2;
			let t138 = live & x6;
			let t139 = live & !x6;
			{
				t137 = bsl_r(t138, t18, t137);
			}
			{
				let t140 = splat(2u32);
				let t141 = t140 + x21;
				t137 = bsl_r(t139, t141, t137);
			}
			x25 = t137;
			x26 = x22 + x23;
			x27 = x20;
			x28 = 0u32;
			let mut t142 = live;
			loop {
				let t143 = splat(x28);
				let t144 = clt_r(t143, x17);
				t142 = t142 & t144;
				if !any(&t142) { break; }
				let mut t145 = Z2;
				let t146 = splat(184u32.wrapping_mul(x28));
				x29 = x18 + t146;
				x30 = 1u32;
				loop {
					if !(x30 <= 2u32) { break; }
					let mut t147 = Z2;
					let t148: R<2>;
					if ((x30) == (1u32)) {
						let t149: R<2>;
						let t150 = bits(&t142);
						if t150.count_ones() <= 2 {
							let t151 = words2(x29);
							let mut t152 = [0u32; 8];
							let mut t153 = t150;
							while t153 != 0 {
								let j = t153.trailing_zeros() as usize;
								t153 &= t153 - 1;
								let t154 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t151[j], 32u32);
								t152[j] = t154;
							}
							t149 = regs2(t152);
						} else {
							let t155 = splat64(x1 as usize as u64);
							t149 = i1d6107b802806e0e(l, lid0, t142, t155, x29, 32u32);
						}
						t148 = t149;
					} else {
						let t156: R<2>;
						let t157 = bits(&t142);
						if t157.count_ones() <= 2 {
							let t158 = words2(x29);
							let mut t159 = [0u32; 8];
							let mut t160 = t157;
							while t160 != 0 {
								let j = t160.trailing_zeros() as usize;
								t160 &= t160 - 1;
								let t161 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t158[j], 36u32);
								t159[j] = t161;
							}
							t156 = regs2(t159);
						} else {
							let t162 = splat64(x1 as usize as u64);
							t156 = i1d6107b802806e0e(l, lid0, t142, t162, x29, 36u32);
						}
						t148 = t156;
					}
					x31 = t148;
					let t163: R<2>;
					if ((x30) == (1u32)) {
						let t164: R<2>;
						let t165 = bits(&t142);
						if t165.count_ones() <= 2 {
							let t166 = words2(x29);
							let mut t167 = [0u32; 8];
							let mut t168 = t165;
							while t168 != 0 {
								let j = t168.trailing_zeros() as usize;
								t168 &= t168 - 1;
								let t169 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t166[j], 16u32);
								t167[j] = t169;
							}
							t164 = regs2(t167);
						} else {
							let t170 = splat64(x1 as usize as u64);
							t164 = i1d6107b802806e0e(l, lid0, t142, t170, x29, 16u32);
						}
						let t171: R<2>;
						let t172 = bits(&t142);
						if t172.count_ones() <= 2 {
							let t173 = words2(t164);
							let mut t174 = [0u32; 8];
							let mut t175 = t172;
							while t175 != 0 {
								let j = t175.trailing_zeros() as usize;
								t175 &= t175 - 1;
								let t176 = iad66f4e48ed3ecd0(l, lid0, splat(u32::MAX), t173[j]);
								t174[j] = t176;
							}
							t171 = regs2(t174);
						} else {
							t171 = i61ffaba85f7e2bd3(l, lid0, t142, t164);
						}
						t163 = t171;
					} else {
						let t177: R<2>;
						let t178 = bits(&t142);
						if t178.count_ones() <= 2 {
							let t179 = words2(x29);
							let mut t180 = [0u32; 8];
							let mut t181 = t178;
							while t181 != 0 {
								let j = t181.trailing_zeros() as usize;
								t181 &= t181 - 1;
								let t182 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t179[j], 12u32);
								t180[j] = t182;
							}
							t177 = regs2(t180);
						} else {
							let t183 = splat64(x1 as usize as u64);
							t177 = i1d6107b802806e0e(l, lid0, t142, t183, x29, 12u32);
						}
						t163 = t177 + t18;
					}
					x32 = t163;
					let t184 = ceq_r(x31, t0);
					let t185 = t142 & t184;
					if any(&t185) {
						t147 = t147 | t185;
					}
					let t186: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t142[r], live[r]), t147[r])));
					if any(&t186) {
						x36 = i017886324786ec2a(l, lid0, t186, x0, x1, x4, x5, x30, x29, x18, x17, &mut x33, &mut x34, &mut x35);
						let t187: R<2>;
						let t188 = bits(&t186);
						if t188.count_ones() <= 2 {
							let t189 = words2(x36);
							let t190 = words2(x33);
							let t191 = words2(x32);
							let mut t192 = [0u32; 8];
							let mut t193 = t188;
							while t193 != 0 {
								let j = t193.trailing_zeros() as usize;
								t193 &= t193 - 1;
								let t194 = i8f0df5d41c39d9b6(l, lid0, splat(u32::MAX), t189[j], t190[j], t191[j]);
								t192[j] = t194;
							}
							t187 = regs2(t192);
						} else {
							t187 = i9c0780329f40aa36(l, lid0, t186, x36, x33, x32);
						}
						x37 = t187;
						let t195 = cgt_r(x37, x24);
						let t196 = t186 & t195;
						{
							x24 = bsl_r(t196, x37, x24);
						}
						let t197 = cgt_r(x36, x26);
						let t198 = t186 & t197;
						{
							x26 = bsl_r(t198, x36, x26);
						}
						let t199: R<2>;
						let t200 = bits(&t186);
						if t200.count_ones() <= 2 {
							let t201 = words2(x29);
							let mut t202 = [0u32; 8];
							let mut t203 = t200;
							while t203 != 0 {
								let j = t203.trailing_zeros() as usize;
								t203 &= t203 - 1;
								let t204 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t201[j], 4u32);
								t202[j] = t204;
							}
							t199 = regs2(t202);
						} else {
							let t205 = splat64(x1 as usize as u64);
							t199 = i1d6107b802806e0e(l, lid0, t186, t205, x29, 4u32);
						}
						x38 = t199;
						let t206 = !x6;
						let t207: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x30 == 2u32 { u32::MAX } else { 0 }), t206[r])));
						let t208 = splat(3u32);
						let t209 = ceq_r(x38, t208);
						let t210 = ceq_r(x38, t2);
						let t211 = t209 | t210;
						let t212 = t207 & t211;
						let t213 = t186 & t212;
						{
							let t214 = x36 + t18;
							let t215: R<2>;
							let t216 = bits(&t213);
							if t216.count_ones() <= 2 {
								let t217 = words2(x29);
								let mut t218 = [0u32; 8];
								let mut t219 = t216;
								while t219 != 0 {
									let j = t219.trailing_zeros() as usize;
									t219 &= t219 - 1;
									let t220 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t217[j], 12u32);
									t218[j] = t220;
								}
								t215 = regs2(t218);
							} else {
								let t221 = splat64(x1 as usize as u64);
								t215 = i1d6107b802806e0e(l, lid0, t213, t221, x29, 12u32);
							}
							let t222 = x33 + t215;
							let t223 = t222 + t18;
							let t224: R<2>;
							let t225 = bits(&t213);
							if t225.count_ones() <= 2 {
								let t226 = words2(t214);
								let t227 = words2(t223);
								let t228 = words2(x32);
								let mut t229 = [0u32; 8];
								let mut t230 = t225;
								while t230 != 0 {
									let j = t230.trailing_zeros() as usize;
									t230 &= t230 - 1;
									let t231 = i8f0df5d41c39d9b6(l, lid0, splat(u32::MAX), t226[j], t227[j], t228[j]);
									t229[j] = t231;
								}
								t224 = regs2(t229);
							} else {
								t224 = i9c0780329f40aa36(l, lid0, t213, t214, t223, x32);
							}
							x39 = t224;
							let t232 = cgt_r(x39, x24);
							let t233 = t213 & t232;
							{
								x24 = bsl_r(t233, x39, x24);
							}
							let t234 = x36 + t18;
							let t235 = cgt_r(t234, x26);
							let t236 = t213 & t235;
							{
								let t237 = x36 + t18;
								x26 = bsl_r(t236, t237, x26);
							}
						}
						let t238: R<2>;
						let t239 = bits(&t186);
						if t239.count_ones() <= 2 {
							let t240 = words2(x29);
							let mut t241 = [0u32; 8];
							let mut t242 = t239;
							while t242 != 0 {
								let j = t242.trailing_zeros() as usize;
								t242 &= t242 - 1;
								let t243 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t240[j], 44u32);
								t241[j] = t243;
							}
							t238 = regs2(t241);
						} else {
							let t244 = splat64(x1 as usize as u64);
							t238 = i1d6107b802806e0e(l, lid0, t186, t244, x29, 44u32);
						}
						x40 = t238;
						let t245 = splat(7u32);
						let t246 = x40 & t245;
						let t247 = cne_r(t246, t0);
						let t248: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x30 == 2u32 { u32::MAX } else { 0 }), t247[r])));
						let t249 = t186 & t248;
						{
							let t250: R<2>;
							let t251 = bits(&t249);
							if t251.count_ones() <= 2 {
								let t252 = words2(x29);
								let mut t253 = [0u32; 8];
								let mut t254 = t251;
								while t254 != 0 {
									let j = t254.trailing_zeros() as usize;
									t254 &= t254 - 1;
									let t255 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t252[j], 12u32);
									t253[j] = t255;
								}
								t250 = regs2(t253);
							} else {
								let t256 = splat64(x1 as usize as u64);
								t250 = i1d6107b802806e0e(l, lid0, t249, t256, x29, 12u32);
							}
							x41 = t250;
							let t257 = splat(16711680u32);
							let t258 = x40 & t257;
							let t259: R<2> = R(core::array::from_fn(|r| vshlq_u32(t258[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
							let t260: R<2>;
							let t261 = bits(&t249);
							if t261.count_ones() <= 2 {
								let t262 = words2(x36);
								let t263 = words2(x33);
								let t264 = words2(t259);
								let mut t265 = [0u32; 8];
								let mut t266 = t261;
								while t266 != 0 {
									let j = t266.trailing_zeros() as usize;
									t266 &= t266 - 1;
									let t267 = i8f0df5d41c39d9b6(l, lid0, splat(u32::MAX), t262[j], t263[j], t264[j]);
									t265[j] = t267;
								}
								t260 = regs2(t265);
							} else {
								t260 = i9c0780329f40aa36(l, lid0, t249, x36, x33, t259);
							}
							x42 = t260;
							let t268 = splat(2u32);
							let t269 = t268 * x41;
							let t270 = x41 + t18;
							let t271: R<2>;
							let t272 = bits(&t249);
							if t272.count_ones() <= 2 {
								let t273 = words2(t269);
								let t274 = words2(t270);
								let mut t275 = [0u32; 8];
								let mut t276 = t272;
								while t276 != 0 {
									let j = t276.trailing_zeros() as usize;
									t276 &= t276 - 1;
									let t277 = i8f0df5d41c39d9b6(l, lid0, splat(u32::MAX), 2u32, t273[j], t274[j]);
									t275[j] = t277;
								}
								t271 = regs2(t275);
							} else {
								t271 = i9c0780329f40aa36(l, lid0, t249, t268, t269, t270);
							}
							x43 = t271;
							let t278 = cgt_r(x42, x24);
							let t279 = t249 & t278;
							{
								x24 = bsl_r(t279, x42, x24);
							}
							let t280 = cgt_r(x43, x24);
							let t281 = t249 & t280;
							{
								x24 = bsl_r(t281, x43, x24);
							}
							let t282 = cgt_r(t268, x26);
							let t283 = t249 & t282;
							{
								x26 = bsl_r(t283, t268, x26);
							}
						}
						let t284 = cgt_r(x34, x27);
						let t285 = t186 & t284;
						{
							x27 = bsl_r(t285, x34, x27);
						}
						let t286 = x25 + x31;
						x25 = bsl_r(t186, t286, x25);
					}
					let t287 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				let t288 = t142 & live;
				let t289 = x28;
				x28 = x28.wrapping_add(1u32);
			}
			let t290 = words2(x3);
			stj_u32(live, x24, |j| (x1 as *mut u8).add(t290[j] as usize * 1));
			let t291 = x3 + t2;
			let t292 = words2(t291);
			stj_u32(live, x25, |j| (x1 as *mut u8).add(t292[j] as usize * 1));
			let t293: R<2> = R(core::array::from_fn(|r| vshlq_u32(x27[r], vdupq_n_s32((16u32 & 31) as i32))));
			let t294 = x26 | t293;
			let t295 = x3 + t5;
			let t296 = words2(t295);
			stj_u32(live, t294, |j| (x1 as *mut u8).add(t296[j] as usize * 1));
		}
	}
}

/// `wv_set_row`.
#[inline]
pub(super) unsafe fn i13babbf6d7dbc257(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = 384u32.wrapping_add(16u32.wrapping_mul((x0.wrapping_add(320usize) as *const u32).read_unaligned())).wrapping_add(8u32.wrapping_mul((x0.wrapping_add(324usize) as *const u32).read_unaligned()).wrapping_mul(x1));
	return res;
}

/// `sk_few_add`.
pub(super) unsafe fn i13bfcce8758bdb49(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: i64) -> R<2> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if (x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned() { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = eq64(splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x1);
		let t3 = t0 & t2;
		if any(&t3) {
			if any(&t3) { (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2)); }
			let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t3, t4, res);
			live = live & !t3;
		}
		let t5 = t0 & live;
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		if (((x0.wrapping_add(16usize) as *const u64).read_unaligned()) == (64u64)) {
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t7, res);
			live = live & !live;
		}
		if any(&live) {
			let t8 = words4(x1);
			let t9 = bits(&live);
			if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; (x0.wrapping_add(1360usize).wrapping_add((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as i64); }
			if any(&live) { (x0.wrapping_add(1360usize).wrapping_add((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x2); }
			let t10 = (x0.wrapping_add(16usize) as *const u64).read_unaligned();
			if any(&live) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t11, res);
			live = live & !live;
		}
	}
	res
}

/// `layer_part_of`.
pub(super) unsafe fn i140d7771e535e429(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 208);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0i64 as u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 208);
		let t11 = i7a129ee4ae12ad9c(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `ukl_atomic_cas`.
#[inline]
pub(super) unsafe fn i141511a9b46e88c6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let t2 = words2(x2);
	let mut t3 = [0u32; 8];
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `k0_free_count`.
pub(super) unsafe fn i1423e850b4f1c39f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u32;
	x3 = (x0.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
	loop {
		let mut t0: bool = x3 != 0u32;
		if t0 {
			t0 = x2 < x1;
		}
		let mut t1: bool = t0;
		if t1 {
			t1 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned() == 9u32;
		}
		if !t1 { break; }
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
		x3 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	}
	res = x2;
	return res;
}

/// `wave_source_scan_items_n`.
#[inline]
pub(super) unsafe fn i142b16e2015acf60(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wave_join_count_inner`.
pub(super) unsafe fn i1453680e35697e13(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z2; 2];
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
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = ia355a669d712128c(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 2u32, (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
		let t12 = splat(4294967295u32);
		let t13 = ceq_r(x13, t12);
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = ibd9704073a446717(l, lid0, live, arg1, t15, t16, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t17);
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i35ef366ba1eefbdc(l, lid0, live, arg0, x11, t19, t20, t21, t22, t18.as_ptr(), x12, x10, x13, 2u32);
			let t23 = splat(536870912u32);
			let t24 = t23 | x15;
			let t25 = splat64(x12 as usize as u64);
			let t26 = splat(3u32);
			let t27 = i3440cf059c1b5924(l, lid0, live, t25, t0, t26);
			let t28 = words2(t27);
			stj_u32(live, t24, |j| (x12 as *mut u8).add(t28[j] as usize * 1));
		}
	}
}

/// `refuse`.
#[inline]
pub(super) unsafe fn i146bee5e3689b34e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = Z2;
	let t5 = splat(x1);
	let t6 = i141511a9b46e88c6(l, lid0, live, t3, t4, t5);
}

